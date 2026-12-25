//! Placing widgets.

mod divide;
mod list;

pub use divide::Length;

use std::hash::Hash;
use std::sync::Arc;

use crate::access::{AccessNode, Role};
use crate::color::Color;
use crate::context::{Context, Order, Response, Sense};
use crate::finish::Finish;
use crate::geometry::{Corners, Insets, Rect, Vec2, vec2};
use crate::id::{Id, Names};
use crate::paint::{Glass, Limits, Mask, Painter};
use crate::text::{Span, TextLayout, TextStyle};
use crate::theme::Surface;
use crate::transform::Transform;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    Down,
    Right,
}

/// Result of a layout: what the code returned and the area it took.
#[derive(Clone, Copy, Debug)]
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
    /// Runs code that places widgets into the whole window.
    pub fn root<R>(ctx: &'a mut Context, f: impl FnOnce(&mut Ui) -> R) -> R {
        let area = ctx.screen();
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
                let room = self.available_width() - size.x;
                let x = match self.align {
                    Align::Start => 0.0,
                    Align::Center => (room * 0.5).max(0.0),
                    Align::End => room.max(0.0),
                };
                let r = Rect::from_min_size(self.cursor + vec2(x, 0.0), size);
                self.cursor.y = r.max.y + self.spacing;
                r
            }
            Direction::Right => {
                let y = ((self.row_height - size.y) * 0.5).max(0.0);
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

    /// The room that is left for a part which describes its content before it takes its space. In
    /// a row such a part lies in the middle like any other widget, so its height of the last frame
    /// tells where it starts. [`Ui::take_part`] takes the space.
    fn part(&mut self, id: Id) -> Rect {
        let mut area = self.available();
        if self.is_horizontal() {
            let height = self.remembered(id).unwrap_or_default().y;
            area.min.y += ((self.row_height - height) * 0.5).max(0.0);
        }
        area
    }

    /// Takes the space of a part, right where [`Ui::part`] let it start.
    fn take_part(&mut self, id: Id, size: Vec2) -> Rect {
        if self.is_horizontal() {
            self.remember(id, size);
        }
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

    fn row_aligned<R>(&mut self, align: Align, f: impl FnOnce(&mut Ui) -> R) -> Placed<R> {
        let id = self.name("row");
        let before = self.remembered(id).unwrap_or_default();
        let room = (self.available_width() - before.x).max(0.0);
        let offset = match align {
            Align::Start => 0.0,
            Align::Center => room * 0.5,
            Align::End => room,
        };
        // Inside of a row, a row is centered like any other widget.
        let y = match self.direction {
            Direction::Down => 0.0,
            Direction::Right => ((self.row_height - before.y) * 0.5).max(0.0),
        };
        // The contents may take all of the width, wherever the row starts. With only what is right
        // of its start, something that adapts to its space would stay as small as it was at first.
        let end = self.available().max + vec2(offset, 0.0);
        let area = Rect::from_min_max(self.cursor + vec2(offset, y), end);
        let (inner, size) = self.nested(id, area, Direction::Right, before.y, f);
        self.remember(id, size);
        let (old_align, spacing) = (self.align, self.spacing);
        self.align = Align::Start;
        let taken = self.allocate(vec2(offset + size.x, size.y));
        (self.align, self.spacing) = (old_align, spacing);
        Placed { inner, rect: Rect::from_min_size(taken.min + vec2(offset, 0.0), size) }
    }

    /// Places widgets side by side, centered on each other.
    pub fn row<R>(&mut self, f: impl FnOnce(&mut Ui) -> R) -> Placed<R> {
        let align = if self.is_horizontal() { Align::Start } else { self.align };
        self.row_aligned(align, f)
    }

    /// Like [`Ui::row`], for something that scrolls sideways. The row goes on past the edge of the
    /// region, so each widget may be as wide as the region, wherever it starts.
    pub fn endless_row<R>(&mut self, f: impl FnOnce(&mut Ui) -> R) -> Placed<R> {
        self.row(|ui| {
            ui.endless = true;
            f(ui)
        })
    }

    /// Places widgets side by side in the middle.
    pub fn row_centered<R>(&mut self, f: impl FnOnce(&mut Ui) -> R) -> Placed<R> {
        self.row_aligned(Align::Center, f)
    }

    /// Places widgets side by side at the right edge.
    pub fn row_right<R>(&mut self, f: impl FnOnce(&mut Ui) -> R) -> Placed<R> {
        self.row_aligned(Align::End, f)
    }

    /// Places widgets below each other in a column of this width.
    pub fn column<R>(&mut self, width: f32, f: impl FnOnce(&mut Ui) -> R) -> Placed<R> {
        let id = self.name("column");
        let before = self.remembered(id).unwrap_or_default();
        let y = match self.direction {
            Direction::Down => 0.0,
            Direction::Right => ((self.row_height - before.y) * 0.5).max(0.0),
        };
        let mut area = self.available();
        area.min.y += y;
        area.max.x = area.min.x + width;
        let align = self.align;
        let (inner, size) = self.nested(id, area, Direction::Down, 0.0, |ui| {
            ui.align = align;
            f(ui)
        });
        if self.is_horizontal() {
            self.remember(id, size);
        }
        self.align = Align::Start;
        let rect = self.allocate(vec2(width, size.y));
        self.align = align;
        Placed { inner, rect }
    }

    /// Places widgets in a column that is at most this wide, in the middle of the region.
    pub fn centered<R>(&mut self, max_width: f32, f: impl FnOnce(&mut Ui) -> R) -> Placed<R> {
        let room = self.available_width();
        let width = room.min(max_width);
        let side = (room - width) * 0.5;
        self.padded(Insets { left: side, right: side, ..Default::default() }, f)
    }

    /// Places widgets in equal columns. The code runs once per column. For columns of different
    /// widths there is [`Ui::columns`].
    pub fn grid(&mut self, columns: usize, gap: f32, mut f: impl FnMut(&mut Ui, usize)) -> Rect {
        let n = columns.max(1);
        let id = self.name("grid");
        let area = self.part(id);
        let width = ((area.width() - gap * (n - 1) as f32) / n as f32).max(0.0);
        let mut height = 0.0f32;
        for i in 0..n {
            let x = area.min.x + (width + gap) * i as f32;
            let min = vec2(x, area.min.y);
            let cell = Rect::from_min_max(min, vec2(x + width, area.max.y));
            let ((), size) = self.nested(id.with(i), cell, Direction::Down, 0.0, |ui| f(ui, i));
            height = height.max(size.y);
        }
        self.take_part(id, vec2(area.width(), height))
    }

    /// Places widgets with some space around them.
    pub fn padded<R>(
        &mut self,
        padding: impl Into<Insets>,
        f: impl FnOnce(&mut Ui) -> R,
    ) -> Placed<R> {
        let p = padding.into();
        let id = self.name("padded");
        let area = self.part(id).inset(p);
        let align = self.align;
        let (inner, size) = self.nested(id, area, Direction::Down, 0.0, |ui| {
            ui.align = align;
            f(ui)
        });
        let width = if self.is_horizontal() { size.x } else { area.width().max(size.x) };
        let rect = self.take_part(id, vec2(width, size.y) + p.size());
        Placed { inner, rect }
    }

    /// Shows widgets turned, scaled or moved, below each other in a region of their own. They work as
    /// usual, and what opens from them, such as a menu, is transformed as well. The layout takes the
    /// space they would have without it, so a card can grow or tilt without moving its neighbors.
    ///
    /// ```
    /// use alovira_core::{Motion, Transform, Ui};
    ///
    /// fn card(ui: &mut Ui, up: bool, show: impl FnOnce(&mut Ui)) {
    ///     let id = ui.id().with("lift");
    ///     let t = ui.ctx.animate(id, if up { 1.0 } else { 0.0 }, Motion::BOUNCY);
    ///     ui.transformed(Transform::turn(-0.05 * t).scaled(1.0 + 0.1 * t), show);
    /// }
    /// ```
    pub fn transformed<R>(
        &mut self,
        transform: Transform,
        f: impl FnOnce(&mut Ui) -> R,
    ) -> Placed<R> {
        let id = self.name("transformed");
        let before = self.remembered(id).unwrap_or_default();
        let offset = match self.direction {
            Direction::Down => {
                let room = (self.available_width() - before.x).max(0.0);
                match self.align {
                    Align::Start => Vec2::ZERO,
                    Align::Center => vec2(room * 0.5, 0.0),
                    Align::End => vec2(room, 0.0),
                }
            }
            Direction::Right => vec2(0.0, ((self.row_height - before.y) * 0.5).max(0.0)),
        };
        // As in a row, the contents may take all of the width.
        let end = self.available().max + vec2(offset.x, 0.0);
        let area = Rect::from_min_max(self.cursor + offset, end);
        let to = transform.place(Rect::from_min_size(area.min, before));
        let (inner, size) = if to.is_nothing() {
            self.nested(id, area, Direction::Down, 0.0, f)
        } else {
            let clip = self.limits.clip;
            let inside = if clip == Rect::EVERYTHING { clip } else { to.undo_area(clip) };
            let there = to.scale > Transform::LEAST;
            let opacity = if there { self.limits.opacity } else { 0.0 };
            let new = Limits { clip: inside, masks: Vec::new(), opacity, ..self.limits };
            let limits = std::mem::replace(&mut self.limits, new);
            let from = self.ctx.draw_list().draws.len();
            // Nothing is hovered or clicked at no size.
            let turned = self.ctx.turn(&to, if there { clip } else { Rect::ZERO });
            let result = self.nested(id, area, Direction::Down, 0.0, f);
            self.ctx.turn_back(&to, turned);
            self.ctx.draw_list().place(from, &to, inside, &limits);
            self.limits = limits;
            result
        };
        self.remember(id, size);
        let (align, spacing) = (self.align, self.spacing);
        self.align = Align::Start;
        let taken = self.allocate(vec2(offset.x + size.x, size.y));
        (self.align, self.spacing) = (align, spacing);
        Placed { inner, rect: Rect::from_min_size(taken.min + vec2(offset.x, 0.0), size) }
    }

    /// Groups widgets under a key, so that the items of a list keep their state when the
    /// list changes.
    pub fn keyed<R>(&mut self, key: impl Hash, f: impl FnOnce(&mut Ui) -> R) -> Placed<R> {
        let id = self.name(("key", Id::new(key)));
        let (area, direction, row) = (self.available(), self.direction, self.row_height);
        let align = self.align;
        let (inner, size) = self.nested(id, area, direction, row, |ui| {
            ui.align = align;
            f(ui)
        });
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

    // ---- Conditions ----

    /// Whether widgets react to input.
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Dims widgets and takes away their input while the condition is false.
    pub fn enabled<R>(&mut self, on: bool, f: impl FnOnce(&mut Ui) -> R) -> R {
        let opacity = self.limits.opacity;
        if !on && self.enabled {
            self.limits.opacity *= 0.4;
        }
        let result = self.reachable(on, f);
        self.limits.opacity = opacity;
        result
    }

    /// Takes away the input of widgets while the condition is false, and does not dim them. For
    /// things that are on their way out.
    pub fn reachable<R>(&mut self, on: bool, f: impl FnOnce(&mut Ui) -> R) -> R {
        let before = self.enabled;
        self.enabled &= on;
        let result = f(self);
        self.enabled = before;
        result
    }

    /// Runs code without showing it. Text is shaped and sizes are measured, so a page is
    /// ready when it appears.
    pub fn hidden<R>(&mut self, f: impl FnOnce(&mut Ui) -> R) -> R {
        let before = std::mem::replace(&mut self.limits.hidden, true);
        self.ctx.set_hidden(true);
        let place = (self.cursor, self.used, self.first);
        let result = f(self);
        (self.cursor, self.used, self.first) = place;
        self.ctx.set_hidden(false);
        self.limits.hidden = before;
        result
    }

    /// Draws widgets with less opacity.
    pub fn faded<R>(&mut self, opacity: f32, f: impl FnOnce(&mut Ui) -> R) -> R {
        let before = self.limits.opacity;
        self.limits.opacity *= opacity.clamp(0.0, 1.0);
        let result = f(self);
        self.limits.opacity = before;
        result
    }

    /// Draws widgets only inside of a rectangle.
    pub fn clipped<R>(&mut self, clip: Rect, f: impl FnOnce(&mut Ui) -> R) -> R {
        let before = self.limits.clip;
        self.limits.clip = before.intersect(clip);
        let result = f(self);
        self.limits.clip = before;
        result
    }

    /// Draws widgets only where a mask lets them through.
    pub fn masked<R>(&mut self, mask: Mask, f: impl FnOnce(&mut Ui) -> R) -> R {
        self.limits.masks.push(mask);
        let result = f(self);
        self.limits.masks.pop();
        result
    }

    /// Runs code for widgets that lie on another surface.
    pub fn on_surface<R>(&mut self, surface: Surface, f: impl FnOnce(&mut Ui) -> R) -> R {
        let before = std::mem::replace(&mut self.surface, surface);
        let result = f(self);
        self.surface = before;
        result
    }

    /// Runs code for widgets that are made of something else than the rest of the window. What
    /// opens above them, such as a menu, is made of it as well.
    pub fn made_of<R>(&mut self, finish: Finish, f: impl FnOnce(&mut Ui) -> R) -> R {
        let t = &mut self.ctx.theme;
        let before = [t.regular.finish, t.clear.finish, t.thick.finish];
        (t.regular.finish, t.clear.finish, t.thick.finish) = (finish, finish, finish);
        let result = f(self);
        let t = &mut self.ctx.theme;
        [t.regular.finish, t.clear.finish, t.thick.finish] = before;
        result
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
        let width = (!self.is_horizontal()).then(|| self.available_width().max(10.0));
        let layout = self.layout_text(text, style, width);
        let r = self.allocate(layout.size);
        self.painter().text(r.min, &layout, color);
        let id = self.name(text);
        self.describe(|| AccessNode::new(id, role, r, text));
        r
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
            let corners = match corners.into() {
                Corners::Round(c) => Corners::Round(c + 3.5),
                Corners::Smooth(c) => Corners::Smooth(c + 3.5),
                other => other,
            };
            let strong = self.ctx.theme.increase_contrast;
            let color = self.ctx.theme.accent.alpha(if strong { 1.0 } else { 0.85 });
            let width = if strong { 3.5 } else { 2.5 };
            self.painter().stroke(r.expand(3.5), corners, width, color);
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
    use crate::geometry::rect;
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
            let view = Viewport { size: vec2(400.0, 300.0), pixels_per_point: 1.0 };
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
}
