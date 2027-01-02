//! Placing widgets.

mod arrange;
mod divide;
mod limit;
mod list;
mod respond;
mod transform;

pub use divide::Length;
pub use respond::{Breakpoints, Room};

use std::hash::Hash;
use std::sync::Arc;

use crate::access::{AccessNode, Role};
use crate::color::Color;
use crate::context::{Context, Order, Response, Sense};
use crate::geometry::{Corners, Rect, Vec2, vec2};
use crate::id::{Id, Names};
use crate::paint::{Glass, Limits, Painter};
use crate::text::{Span, TextLayout, TextStyle};
use crate::theme::Surface;

/// Something that can be added to a [`Ui`].
///
/// Widgets are short-lived: build one, show it, read the [`Response`].
pub trait Widget {
    /// Places, draws and runs the widget.
    fn show(self, ui: &mut Ui) -> Response;
}

/// Where widgets go along the direction that the layout does not use.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Align {
    #[default]
    Start,
    Center,
    End,
}

impl Align {
    /// How far in something starts that leaves this much `room`.
    fn offset(self, room: f32) -> f32 {
        match self {
            Self::Start => 0.0,
            Self::Center => (room * 0.5).max(0.0),
            Self::End => room.max(0.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    Down,
    Right,
}

impl Direction {
    /// The part of a size or a place that goes this way.
    fn along(self, v: Vec2) -> f32 {
        match self {
            Self::Down => v.y,
            Self::Right => v.x,
        }
    }

    /// The part that goes across it.
    fn across(self, v: Vec2) -> f32 {
        match self {
            Self::Down => v.x,
            Self::Right => v.y,
        }
    }

    /// A size or a place, from its parts along this way and across it.
    fn vec2(self, along: f32, across: f32) -> Vec2 {
        match self {
            Self::Down => vec2(across, along),
            Self::Right => vec2(along, across),
        }
    }
}

/// Result of a layout: what the code returned and the area it took.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct Placed<R> {
    /// What the code returned.
    pub inner: R,
    /// Area it took.
    pub rect: Rect,
}

/// Size something had in the last frame, for alignment that has to know it beforehand.
#[derive(Clone, Copy)]
struct Remembered(Vec2);

/// A part of the window that hands out space to widgets.
pub struct Ui<'a> {
    /// Everything that is shared by the window: theme, input, fonts, animation.
    pub ctx: &'a mut Context,
    /// Gap between widgets from here on.
    pub spacing: f32,
    /// How widgets of a vertical layout are aligned.
    pub align: Align,
    /// What the widgets are drawn on.
    pub surface: Surface,
    id: Id,
    area: Rect,
    cursor: Vec2,
    used: Vec2,
    direction: Direction,
    /// The row goes on past the end of the area, because it can be scrolled sideways.
    endless: bool,
    row_height: f32,
    first: bool,
    limits: Limits,
    enabled: bool,
    names: Names,
}

impl<'a> Ui<'a> {
    /// Runs code that places widgets into the window, except where the system covers it.
    pub fn root<R>(ctx: &'a mut Context, f: impl FnOnce(&mut Ui) -> R) -> R {
        let area = ctx.safe_area();
        let surface = ctx.theme.content();
        let id = Id::new("root");
        f(&mut Self::new(ctx, id, area, surface, Limits::default(), true))
    }

    fn new(
        ctx: &'a mut Context,
        id: Id,
        area: Rect,
        mut surface: Surface,
        limits: Limits,
        enabled: bool,
    ) -> Self {
        let spacing = ctx.theme.spacing;
        surface.contrast |= ctx.theme.increase_contrast;
        surface.ink = surface.ink.or(ctx.theme.ink);
        Self {
            ctx,
            spacing,
            align: Align::Start,
            surface,
            id,
            area,
            cursor: area.min,
            used: area.min,
            direction: Direction::Down,
            endless: false,
            row_height: 0.0,
            first: true,
            limits,
            enabled,
            names: Names::default(),
        }
    }

    /// Runs code in a part of the window, on the same layer, without taking space.
    pub fn at<R>(&mut self, id: Id, area: Rect, f: impl FnOnce(&mut Ui) -> R) -> Placed<R> {
        // They are lent, and come back as they were: whatever limits a part more takes that away.
        let limits = std::mem::take(&mut self.limits);
        let mut ui = Ui::new(self.ctx, id, area, self.surface, limits, self.enabled);
        ui.spacing = self.spacing;
        let inner = f(&mut ui);
        let rect = Rect::from_min_max(area.min, ui.used);
        self.limits = ui.limits;
        Placed { inner, rect }
    }

    /// Runs code on a layer of its own, above or below the others. Clips, masks and opacity
    /// of this region do not apply there.
    pub fn layer<R>(
        &mut self,
        order: Order,
        id: Id,
        area: Rect,
        surface: Surface,
        f: impl FnOnce(&mut Ui) -> R,
    ) -> Placed<R> {
        let limits = Limits { hidden: self.limits.hidden, ..Default::default() };
        let enabled = self.enabled;
        self.ctx.with_layer(order, id, |ctx| {
            let mut ui = Ui::new(ctx, id, area, surface, limits, enabled);
            let inner = f(&mut ui);
            let rect = Rect::from_min_max(area.min, ui.used);
            Placed { inner, rect }
        })
    }

    // ---- Identity ----

    /// Identity of this region.
    pub fn id(&self) -> Id {
        self.id
    }

    /// An id for a widget with this name. It only depends on the name and on how often the
    /// name was used in this region before, so widgets that come and go do not disturb
    /// the state of others.
    pub fn name(&mut self, name: impl Hash) -> Id {
        let id = self.id.with(name);
        let n = self.names.count(id);
        if n == 0 { id } else { id.with(n) }
    }

    // ---- Space ----

    /// The whole region.
    pub fn area(&self) -> Rect {
        self.area
    }

    /// Where the next widget goes.
    pub fn cursor(&self) -> Vec2 {
        self.cursor
    }

    /// Width that is left. In an [`Ui::endless_row`] every widget has the whole width.
    pub fn available_width(&self) -> f32 {
        if self.endless {
            return self.area.width();
        }
        (self.area.max.x - self.cursor.x).max(0.0)
    }

    /// Height that is left.
    pub fn available_height(&self) -> f32 {
        (self.area.max.y - self.cursor.y).max(0.0)
    }

    /// Space that is left, as a rectangle.
    pub fn available(&self) -> Rect {
        let mut end = self.area.max.max(self.cursor);
        if self.endless {
            end.x = self.cursor.x + self.area.width();
        }
        Rect::from_min_max(self.cursor, end)
    }

    /// Whether widgets go side by side.
    pub fn is_horizontal(&self) -> bool {
        self.direction == Direction::Right
    }

    /// Height of the row, as far as it is known. Zero outside of rows.
    pub fn row_height(&self) -> f32 {
        self.row_height
    }

    /// Moves the place of the next widget, such as after placing something with
    /// [`Ui::at`], and counts everything before it as used.
    pub fn advance_to(&mut self, cursor: Vec2, used: Vec2) {
        self.cursor = cursor;
        self.used = self.used.max(used);
        self.first = false;
    }

    /// Takes space for something of this size and returns where it goes.
    pub fn allocate(&mut self, size: Vec2) -> Rect {
        /// Nothing on a page is larger, not even a list of millions of rows.
        const ENDLESS: f32 = 1e12;
        let mut size = size.max(Vec2::ZERO);
        // What would go on without an end leaves no place for what comes after it.
        if size.x > ENDLESS {
            size.x = self.available_width();
        }
        if size.y > ENDLESS {
            size.y = self.available_height();
        }
        let r = match self.direction {
            Direction::Down => {
                let x = self.align.offset(self.available_width() - size.x);
                let r = Rect::from_min_size(self.cursor + vec2(x, 0.0), size);
                self.cursor.y = r.max.y + self.spacing;
                r
            }
            Direction::Right => {
                let y = self.down_in_row(size.y);
                let r = Rect::from_min_size(self.cursor + vec2(0.0, y), size);
                self.cursor.x = r.max.x + self.spacing;
                r
            }
        };
        self.first = false;
        self.used = self.used.max(r.max);
        r.snap(self.ctx.pixels_per_point())
    }

    /// Takes space and registers a widget in it.
    pub fn allocate_response(&mut self, id: Id, size: Vec2, sense: Sense) -> Response {
        let r = self.allocate(size);
        self.interact(id, r, sense)
    }

    /// Adds empty space to the usual gap.
    pub fn space(&mut self, amount: f32) {
        match self.direction {
            Direction::Down => self.cursor.y += amount,
            Direction::Right => self.cursor.x += amount,
        }
        self.used = self.used.max(match self.direction {
            Direction::Down => vec2(self.used.x, self.cursor.y - self.gap()),
            Direction::Right => vec2(self.cursor.x - self.gap(), self.used.y),
        });
    }

    fn gap(&self) -> f32 {
        if self.first { 0.0 } else { self.spacing }
    }

    /// Makes the region at least this large.
    pub fn reserve(&mut self, size: Vec2) {
        self.used = self.used.max(self.area.min + size);
    }

    // ---- Layouts ----

    /// How far down something of this height starts that is in the middle of the row. Outside of
    /// rows, it starts at the top.
    fn down_in_row(&self, height: f32) -> f32 {
        match self.direction {
            Direction::Down => 0.0,
            Direction::Right => ((self.row_height - height) * 0.5).max(0.0),
        }
    }

    fn nested<R>(
        &mut self,
        id: Id,
        area: Rect,
        direction: Direction,
        row_height: f32,
        f: impl FnOnce(&mut Ui) -> R,
    ) -> (R, Vec2) {
        let endless = self.endless && direction == Direction::Right;
        let placed = self.at(id, area, |ui| {
            (ui.direction, ui.endless) = (direction, endless);
            ui.row_height = row_height;
            f(ui)
        });
        (placed.inner, placed.rect.size())
    }

    /// Like [`Ui::nested`], for a part whose widgets are aligned like those around it.
    fn nested_alike<R>(
        &mut self,
        id: Id,
        area: Rect,
        direction: Direction,
        row_height: f32,
        f: impl FnOnce(&mut Ui) -> R,
    ) -> (R, Vec2) {
        let align = self.align;
        self.nested(id, area, direction, row_height, |ui| {
            ui.align = align;
            f(ui)
        })
    }

    /// The room that is left for a part which describes its content before it takes its space. In
    /// a row such a part lies in the middle like any other widget, so its height of the last frame
    /// tells where it starts. [`Ui::take_part`] takes the space.
    fn part(&mut self, id: Id) -> Rect {
        let mut area = self.available();
        if self.is_horizontal() {
            let height = self.remembered(id).unwrap_or_default().y;
            area.min.y += self.down_in_row(height);
        }
        area
    }

    /// Takes the space of a part, right where [`Ui::part`] let it start.
    fn take_part(&mut self, id: Id, size: Vec2) -> Rect {
        if self.is_horizontal() {
            self.remember(id, size);
        }
        self.allocate_at_start(size)
    }

    /// Takes space for something that was aligned already.
    fn allocate_at_start(&mut self, size: Vec2) -> Rect {
        let align = std::mem::replace(&mut self.align, Align::Start);
        let rect = self.allocate(size);
        self.align = align;
        rect
    }

    /// Reads the size something had in the last frame.
    fn remembered(&mut self, id: Id) -> Option<Vec2> {
        self.ctx.try_get::<Remembered>(id).map(|r| r.0)
    }

    /// Stores the size, and repeats the layout when a wrong one was used.
    fn remember(&mut self, id: Id, size: Vec2) {
        let old = self.remembered(id);
        if old.is_none_or(|o| (o - size).abs().x > 0.25 || (o - size).abs().y > 0.25) {
            self.ctx.set(id, Remembered(size));
            self.ctx.request_relayout();
        }
    }

    /// Groups widgets under a key, so that the items of a list keep their state when the
    /// list changes.
    pub fn keyed<R>(&mut self, key: impl Hash, f: impl FnOnce(&mut Ui) -> R) -> Placed<R> {
        let id = self.name(("key", Id::new(key)));
        let (area, direction, row) = (self.available(), self.direction, self.row_height);
        let (inner, size) = self.nested_alike(id, area, direction, row, f);
        // The children were already centered in the row.
        let rect = Rect::from_min_size(area.min, size);
        match self.direction {
            Direction::Down => self.cursor.y = rect.max.y + self.spacing,
            Direction::Right => self.cursor.x = rect.max.x + self.spacing,
        }
        self.first = false;
        self.used = self.used.max(rect.max);
        Placed { inner, rect }
    }

    // ---- For widgets ----

    /// Adds a widget.
    pub fn add(&mut self, widget: impl Widget) -> Response {
        widget.show(self)
    }

    /// Registers a widget in a rectangle and tells what happened to it.
    pub fn interact(&mut self, id: Id, rect: Rect, sense: Sense) -> Response {
        self.ctx.interact(id, rect, self.limits.clip, sense, self.enabled)
    }

    /// Edges, masks and opacity that apply to drawings in this region.
    pub fn limits(&self) -> &Limits {
        &self.limits
    }

    /// Part of the window that shows this region.
    pub fn clip(&self) -> Rect {
        self.limits.clip
    }

    /// Draws into this region.
    pub fn painter(&mut self) -> Painter<'_> {
        Painter::within(self.ctx.draw_list(), &self.limits)
    }

    /// Lays out text.
    pub fn layout_text(
        &mut self,
        text: &str,
        style: &TextStyle,
        width: Option<f32>,
    ) -> Arc<TextLayout> {
        self.ctx.text.layout(text, style, width)
    }

    /// Lays out text of which some parts look different.
    pub fn layout_marked(
        &mut self,
        text: &str,
        spans: &[Span],
        style: &TextStyle,
        width: Option<f32>,
    ) -> Arc<TextLayout> {
        self.ctx.text.layout_marked(text, spans, style, width)
    }

    /// Places text that wraps at the region, and returns where it went.
    pub fn text(&mut self, text: &str, style: &TextStyle, color: Color) -> Rect {
        self.text_as(text, style, color, Role::Label)
    }

    /// Like [`Ui::text`], for text with another role, such as a heading.
    pub fn text_as(&mut self, text: &str, style: &TextStyle, color: Color, role: Role) -> Rect {
        self.named_text(text, style, color, role).1
    }

    /// Like [`Ui::text_as`], and also returns the id by which screen readers know it.
    #[doc(hidden)]
    pub fn named_text(
        &mut self,
        text: &str,
        style: &TextStyle,
        color: Color,
        role: Role,
    ) -> (Id, Rect) {
        let width = (!self.is_horizontal()).then(|| self.available_width().max(10.0));
        let layout = self.layout_text(text, style, width);
        let r = self.allocate(layout.size);
        self.painter().text(r.min, &layout, color);
        self.readable(r.min, &layout);
        let id = self.name(text);
        self.describe(|| AccessNode::new(id, role, r, text));
        (id, r)
    }

    /// Tells that there is a text at this place, for a widget that draws one that the user may select in a region
    /// where that is possible. Every label does this.
    pub fn readable(&mut self, origin: Vec2, text: &Arc<TextLayout>) {
        self.ctx.add_text(origin, text);
    }

    /// Draws glass and returns the surface for what goes on top. Adaptive glass turns light
    /// or dark with what lies behind it.
    pub fn glass(&mut self, id: Id, mut glass: Glass, adaptive: bool) -> Surface {
        let surface = self.ctx.prepare_glass(id, &mut glass, adaptive);
        self.painter().glass(glass);
        surface
    }

    /// Adds a widget to the order of the Tab key, unless it is disabled.
    pub fn focusable(&mut self, r: &Response) {
        if self.enabled {
            self.ctx.focusable(r.id, r.rect);
        }
    }

    /// Draws a ring around a widget that got the focus from the keyboard.
    pub fn focus_ring(&mut self, id: Id, r: Rect, corners: impl Into<Corners>) {
        if self.ctx.shows_focus(id) {
            /// Between the widget and the middle of the ring.
            const GAP: f32 = 3.5;
            let corners = corners.into().concentric(-GAP);
            let strong = self.ctx.theme.increase_contrast;
            let color = self.ctx.theme.accent.alpha(if strong { 1.0 } else { 0.85 });
            let width = if strong { 3.5 } else { 2.5 };
            self.painter().stroke(r.expand(GAP), corners, width, color);
        }
    }

    /// Describes a widget to screen readers. The code only runs while one listens.
    pub fn describe(&mut self, node: impl FnOnce() -> AccessNode) {
        let disabled = !self.enabled;
        self.ctx.describe(|| {
            let mut node = node();
            node.disabled |= disabled;
            node
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::{FrameOutput, Viewport};
    use crate::geometry::{Insets, rect};
    use crate::input::{Event, Key};
    use crate::text::TextEngine;

    struct Bench {
        ctx: Context,
        frame: u32,
    }

    impl Bench {
        fn new() -> Self {
            Self { ctx: Context::new(TextEngine::from_fonts([])), frame: 0 }
        }

        fn run(&mut self, events: &[Event], mut f: impl FnMut(&mut Ui)) -> FrameOutput {
            self.frame += 1;
            let view = Viewport::new(vec2(400.0, 300.0), 1.0);
            let t = self.frame as f64 / 60.0;
            self.ctx.run(view, t, events.iter().cloned(), |ctx| Ui::root(ctx, &mut f))
        }
    }

    fn boxed(ui: &mut Ui, name: &str, w: f32, h: f32) -> Response {
        let id = ui.name(name);
        let r = ui.allocate_response(id, vec2(w, h), Sense::Click);
        ui.focusable(&r);
        r
    }

    #[test]
    fn stacks_and_rows() {
        let mut b = Bench::new();
        let mut got = Vec::new();
        b.run(&[], |ui| {
            got.clear();
            got.push(boxed(ui, "a", 50.0, 20.0).rect);
            ui.row(|ui| {
                got.push(boxed(ui, "b", 30.0, 10.0).rect);
                got.push(boxed(ui, "c", 30.0, 40.0).rect);
            });
            got.push(boxed(ui, "d", 50.0, 20.0).rect);
            ui.row_right(|ui| got.push(boxed(ui, "e", 50.0, 20.0).rect));
        });
        assert_eq!(got[0], rect(0.0, 0.0, 50.0, 20.0));
        assert_eq!(got[1], rect(0.0, 45.0, 30.0, 10.0), "centered in the first frame");
        assert_eq!(got[2], rect(40.0, 30.0, 30.0, 40.0));
        assert_eq!(got[3], rect(0.0, 80.0, 50.0, 20.0));
        assert_eq!(got[4], rect(350.0, 110.0, 50.0, 20.0));
    }

    #[test]
    fn rows_on_the_right_and_in_the_middle_leave_room_to_their_contents() {
        for (align, left) in [(Align::Start, 60.0), (Align::Center, 130.0), (Align::End, 200.0)] {
            let mut b = Bench::new();
            let mut got = Vec::new();
            for _ in 0..3 {
                b.run(&[], |ui| {
                    got.clear();
                    ui.row(|ui| {
                        boxed(ui, "title", 50.0, 20.0);
                        ui.row_aligned(align, |ui| {
                            let room = ui.available_width();
                            got.push(boxed(ui, "as wide as it can be", room.min(150.0), 20.0).rect);
                            let room = ui.available_width();
                            got.push(boxed(ui, "the next", room.min(40.0), 20.0).rect);
                        });
                    });
                });
                assert_eq!(got[0], rect(left, 0.0, 150.0, 20.0), "{align:?}");
                assert_eq!(got[1], rect(left + 160.0, 0.0, 40.0, 20.0), "{align:?}");
            }
        }
    }

    #[test]
    fn everything_in_an_endless_row_has_the_room_of_the_region() {
        let mut b = Bench::new();
        let mut got = Vec::new();
        for _ in 0..3 {
            b.run(&[], |ui| {
                got.clear();
                ui.endless_row(|ui| {
                    for i in 0..3 {
                        got.push(ui.available_width());
                        boxed(ui, "a", 300.0, 20.0);
                        ui.keyed(i, |ui| {
                            boxed(ui, "b", 300.0, 20.0);
                            got.push(ui.available_width());
                        });
                        ui.row(|ui| {
                            boxed(ui, "c", 300.0, 20.0);
                            got.push(ui.available().width());
                        });
                    }
                    // A column in it has an end of its own.
                    ui.column(120.0, |ui| got.push(ui.available_width()));
                });
            });
        }
        assert_eq!(got.pop(), Some(120.0));
        assert_eq!(got, [400.0; 9]);
    }

    #[test]
    fn grid_and_padding() {
        let mut b = Bench::new();
        let mut got = Vec::new();
        b.run(&[], |ui| {
            got.clear();
            ui.padded(20.0, |ui| {
                ui.grid(3, 30.0, |ui, i| {
                    got.push(boxed(ui, "x", 10.0, 10.0 * (i + 1) as f32).rect);
                });
                got.push(boxed(ui, "y", 10.0, 10.0).rect);
            });
            got.push(boxed(ui, "z", 10.0, 10.0).rect);
        });
        assert_eq!(got[1].min, vec2(150.0, 20.0));
        assert_eq!(got[3].min, vec2(20.0, 60.0));
        assert_eq!(got[4].min, vec2(0.0, 100.0));
    }

    #[test]
    fn identity_survives_neighbours_that_come_and_go() {
        let mut b = Bench::new();
        let mut ids = Vec::new();
        for extra in [false, true] {
            b.run(&[], |ui| {
                if extra {
                    boxed(ui, "new", 10.0, 10.0);
                }
                ids.push(boxed(ui, "kept", 10.0, 10.0).id);
            });
        }
        assert_eq!(ids.first(), ids.last());
    }

    #[test]
    fn click_needs_press_and_release_on_the_widget() {
        let mut b = Bench::new();
        let click = |b: &mut Bench, from: Vec2, to: Vec2| {
            let mut n = 0;
            let steps = [
                Event::PointerMoved(from),
                Event::PointerDown,
                Event::PointerMoved(to),
                Event::PointerUp,
            ];
            for e in steps {
                b.run(&[e], |ui| n += boxed(ui, "a", 50.0, 20.0).clicked() as i32);
            }
            n
        };
        assert_eq!(click(&mut b, vec2(5.0, 5.0), vec2(6.0, 6.0)), 1);
        assert_eq!(click(&mut b, vec2(5.0, 5.0), vec2(200.0, 6.0)), 0);
        assert_eq!(click(&mut b, vec2(200.0, 5.0), vec2(5.0, 6.0)), 0);
    }

    #[test]
    fn a_whole_click_in_one_batch_is_not_lost() {
        let mut b = Bench::new();
        b.run(&[], |ui| _ = boxed(ui, "a", 50.0, 20.0));
        let mut n = 0;
        let all = [Event::PointerMoved(vec2(5.0, 5.0)), Event::PointerDown, Event::PointerUp];
        b.run(&all, |ui| n += boxed(ui, "a", 50.0, 20.0).clicked() as i32);
        b.run(&[], |ui| n += boxed(ui, "a", 50.0, 20.0).clicked() as i32);
        assert_eq!(n, 1);
    }

    #[test]
    fn upper_layers_cover_lower_ones() {
        let mut b = Bench::new();
        let (mut low, mut high) = (false, false);
        for _ in 0..2 {
            b.run(&[Event::PointerMoved(vec2(5.0, 5.0))], |ui| {
                let area = ui.area();
                ui.layer(Order::Popup, Id::new("top"), area, Surface::glass(0.0), |ui| {
                    high = boxed(ui, "high", 20.0, 20.0).hovered();
                });
                low = boxed(ui, "low", 50.0, 50.0).hovered();
            });
        }
        assert!(high && !low);
    }

    #[test]
    fn tab_moves_and_wraps() {
        let mut b = Bench::new();
        let mut seen = Vec::new();
        for _ in 0..4 {
            b.run(&[Event::Key(Key::Tab)], |ui| {
                for n in ["a", "b"] {
                    if boxed(ui, n, 10.0, 10.0).focused {
                        seen.push(n);
                    }
                }
            });
        }
        assert_eq!(seen, ["a", "b", "a"], "the first frame has nothing to focus yet");
        let mut clicked = false;
        b.run(&[Event::Key(Key::Enter)], |ui| {
            clicked = boxed(ui, "a", 10.0, 10.0).clicked();
            boxed(ui, "b", 10.0, 10.0);
        });
        assert!(clicked);
    }

    #[test]
    fn the_focus_goes_to_a_widget_that_comes_with_the_next_frame() {
        let mut b = Bench::new();
        let mut id = None;
        b.run(&[], |ui| id = Some(ui.name("field")));
        b.run(&[], |ui| ui.ctx.move_focus_to(id.expect("a name")));
        let mut shown = false;
        b.run(&[], |ui| {
            boxed(ui, "field", 10.0, 10.0);
            shown = ui.ctx.scroll_target().is_some();
        });
        assert_eq!(b.ctx.focus(), id);
        assert!(shown, "it scrolls into view");
        b.run(&[], |_| {});
        assert_eq!(b.ctx.focus(), None, "it is gone");
    }

    #[test]
    fn the_ring_of_the_focus_is_parallel_to_all_corners() {
        use crate::paint::Op;

        let all = [Corners::Cut(8.0), Corners::Each([0.0, 4.0, 8.0, 12.0]), Corners::Round(6.0)];
        for corners in all {
            let mut b = Bench::new();
            let ring = |ui: &mut Ui| {
                let r = boxed(ui, "a", 60.0, 40.0);
                ui.focus_ring(r.id, r.rect, corners);
            };
            b.run(&[], ring);
            let out = b.run(&[Event::Key(Key::Tab)], ring);
            let rings = out.draws.draws.iter().filter_map(|d| match &d.op {
                Op::Stroke { outline, .. } => Some(outline.corners),
                _ => None,
            });
            assert_eq!(rings.collect::<Vec<_>>(), [corners.concentric(-3.5)]);
        }
    }

    #[test]
    fn a_finish_grows_with_what_is_made_of_it() {
        use crate::paint::{Op, Outline};
        use crate::{Finish, Material, Transform};

        let mut b = Bench::new();
        let out = b.run(&[], |ui| {
            ui.transformed(Transform::default().scaled(2.0), |ui| {
                let id = ui.name("cloth");
                let place = ui.allocate(vec2(60.0, 40.0));
                let cloth = Material::REGULAR.made_of(Finish::FABRIC);
                ui.glass(id, Glass::new(Outline::new(place, 6.0), cloth), false);
            });
        });
        let glass = out.draws.draws.iter().find_map(|d| match &d.op {
            Op::Glass(g) => Some(g.material.finish),
            _ => None,
        });
        let glass = glass.expect("it is drawn");
        assert_eq!(glass.weave_size, 2.0 * Finish::FABRIC.weave_size);
        assert_eq!(glass.bevel_width, 2.0 * Finish::FABRIC.bevel_width);
    }

    #[test]
    fn disabled_and_hidden_widgets_do_not_react() {
        let mut b = Bench::new();
        let mut hovered = false;
        for _ in 0..3 {
            let out = b.run(&[Event::PointerMoved(vec2(5.0, 5.0))], |ui| {
                ui.enabled(false, |ui| hovered |= boxed(ui, "a", 20.0, 20.0).hovered());
                ui.hidden(|ui| {
                    hovered |= boxed(ui, "b", 20.0, 20.0).hovered();
                    let r = ui.area();
                    ui.painter().fill(r, 0.0, Color::RED);
                    ui.ctx.request_repaint();
                });
            });
            assert!(out.draws.draws.is_empty());
        }
        assert!(!hovered);
    }

    #[test]
    fn a_track_plays_once_and_the_window_sleeps_while_it_waits() {
        use crate::context::Repaint;
        use crate::track::{Easing, Track};
        let track = Track::new(0.0).to(1.0, 0.1, Easing::LINEAR).wait(1.0).to(0.0, 0.1, Easing::IN);
        let id = Id::new("track");
        let mut b = Bench::new();
        let show = |b: &mut Bench| {
            let mut v = 0.0;
            let out = b.run(&[], |ui| {
                v = ui.ctx.play(id, &track);
                // Asking twice in a frame does not make it faster.
                assert_eq!(ui.ctx.play(id, &track), v);
            });
            (v, out.repaint)
        };
        assert_eq!(show(&mut b), (0.0, Repaint::Now));
        let (v, _) = show(&mut b);
        assert!((v - 1.0 / 6.0).abs() < 1e-3, "{v}");
        for _ in 0..6 {
            show(&mut b);
        }
        let (v, repaint) = show(&mut b);
        let Repaint::After(wait) = repaint else { panic!("{repaint:?}") };
        assert!(v == 1.0 && (0.9..1.0).contains(&wait.as_secs_f32()), "{wait:?}");
        // The time that it slept counts.
        b.frame += (wait.as_secs_f32() * 60.0) as u32;
        let (v, repaint) = show(&mut b);
        assert!(v > 0.9 && repaint == Repaint::Now, "{v} {repaint:?}");
        assert!(b.ctx.is_playing(id));
        for _ in 0..8 {
            show(&mut b);
        }
        assert_eq!(show(&mut b), (0.0, Repaint::Wait));
        assert!(!b.ctx.is_playing(id));
        b.ctx.replay(id);
        show(&mut b);
        assert!(show(&mut b).0 > 0.1, "it plays again");
        for _ in 0..2 {
            b.run(&[], |_| {});
        }
        assert!(!b.ctx.is_playing(id));
        assert_eq!(show(&mut b), (0.0, Repaint::Now), "it starts anew when it comes back");
    }

    #[test]
    fn tracks_follow_the_speed_and_the_wish_for_calm() {
        use crate::context::Repaint;
        use crate::track::{Easing, Track};
        let track = Track::new(0.0).to(1.0, 0.2, Easing::LINEAR);
        let mut b = Bench::new();
        let show = |b: &mut Bench, track: &Track<f32>| {
            let mut v = 0.0;
            let out = b.run(&[], |ui| v = ui.ctx.play(Id::new("track"), track));
            (v, out.repaint)
        };
        b.ctx.theme.motion_speed = 3.0;
        show(&mut b, &track);
        assert!((show(&mut b, &track).0 - 0.25).abs() < 1e-3);
        b.ctx.theme.reduce_motion = true;
        assert_eq!(show(&mut b, &track), (1.0, Repaint::Wait));
        assert_eq!(show(&mut b, &track.clone().forever()), (1.0, Repaint::Wait));
        b.ctx.theme.reduce_motion = false;
        assert_eq!(show(&mut b, &track), (1.0, Repaint::Wait), "it was over");
    }

    #[test]
    fn colors_and_rectangles_follow_their_target() {
        use crate::context::Repaint;
        use crate::spring::Motion;
        let mut b = Bench::new();
        let mut show = |c: Color, r: Rect| {
            let mut now = (c, r);
            let out = b.run(&[], |ui| {
                now.0 = ui.ctx.animate_color(Id::new("c"), c, Motion::SMOOTH);
                now.1 = ui.ctx.animate_rect(Id::new("r"), r, Motion::SMOOTH);
            });
            (now, out.repaint)
        };
        let (a, b) = (rect(0.0, 0.0, 10.0, 10.0), rect(100.0, 50.0, 40.0, 0.0));
        let (red, clear) = (Color::RED, Color::BLUE.alpha(0.0));
        assert_eq!(show(red, a), ((red, a), Repaint::Wait));
        for _ in 0..6 {
            let ((c, r), repaint) = show(clear, b);
            assert_eq!(repaint, Repaint::Now);
            assert!(c.r > 0.99 && c.b < 0.2 && c.a < 1.0, "no blue on the way: {c:?}");
            assert!(r.min.x > 0.0 && r.width() < 41.0, "{r:?}");
        }
        for _ in 0..200 {
            show(clear, b);
        }
        assert_eq!(show(clear, b), ((clear, b), Repaint::Wait));
    }

    #[test]
    fn an_idle_window_asks_for_nothing() {
        use crate::context::Repaint;
        let mut b = Bench::new();
        for _ in 0..3 {
            b.run(&[], |ui| _ = boxed(ui, "a", 20.0, 20.0));
        }
        let out = b.run(&[], |ui| {
            ui.row(|ui| _ = boxed(ui, "a", 20.0, 20.0));
        });
        assert_eq!(out.repaint, Repaint::Wait);
    }

    /// Such as a card on a page that is longer than the window.
    #[test]
    fn padding_stays_where_no_room_is_left() {
        let pad = Insets { left: 7.0, top: 16.0, right: 9.0, bottom: 5.0 };
        for direction in [Direction::Down, Direction::Right] {
            for before in [0.0, 290.0, 395.0, 2000.0] {
                let mut b = Bench::new();
                let (mut inner, mut outer) = (Rect::ZERO, Rect::ZERO);
                b.run(&[], |ui| {
                    ui.direction = direction;
                    ui.space(before);
                    let placed = ui.padded(pad, |ui| ui.allocate(vec2(30.0, 20.0)));
                    (inner, outer) = (placed.inner, placed.rect);
                });
                assert_eq!(inner.min - outer.min, vec2(7.0, 16.0), "{direction:?} {before}");
                assert_eq!(outer.max.y - inner.max.y, 5.0, "{direction:?} {before}");
            }
        }
    }
}
