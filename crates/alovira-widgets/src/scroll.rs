//! Areas that scroll.

mod bar;
mod fitted;
mod items;
mod state;

use std::hash::Hash;

use alovira_core::context::Movable;
use alovira_core::spring::SpringVec2;
use alovira_core::{Corners, Id, Insets, Mask, Outline, Rect, Ui, Vec2, rect, vec2};

pub(crate) use self::fitted::{fitted, start_at};
use self::state::State;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Axes {
    Vertical,
    Horizontal,
    Both,
}

impl Axes {
    /// Whether it scrolls sideways, and up and down.
    fn each(self) -> [bool; 2] {
        [self != Self::Vertical, self != Self::Horizontal]
    }
}

/// An area that scrolls what does not fit.
#[derive(Clone, Debug)]
#[must_use = "a scroll area only appears with `show`"]
pub struct Scroll {
    axes: Axes,
    id: Id,
    size: (Option<f32>, Option<f32>),
    content_width: Option<f32>,
    bar_inset: f32,
    fade: Insets,
    insets: Insets,
    stick: bool,
}

/// Shows something in areas that can go somewhere, and then leaves things as they were `before`.
fn around_what<R>(
    ui: &mut Ui,
    (before, areas): (Around, Around),
    show: impl FnOnce(&mut Ui) -> R,
) -> R {
    ui.ctx.set(around_key(), areas);
    let result = show(ui);
    ui.ctx.set(around_key(), before);
    result
}

fn part(v: Vec2, axis: usize) -> f32 {
    if axis == 0 { v.x } else { v.y }
}

fn part_mut(v: &mut Vec2, axis: usize) -> &mut f32 {
    if axis == 0 { &mut v.x } else { &mut v.y }
}

impl Default for Scroll {
    fn default() -> Self {
        Self::vertical()
    }
}

impl Scroll {
    /// Content that goes down.
    pub fn vertical() -> Self {
        Self {
            axes: Axes::Vertical,
            id: Id::new("scroll"),
            size: (None, None),
            content_width: None,
            bar_inset: 4.0,
            fade: Insets::default(),
            insets: Insets::default(),
            stick: false,
        }
    }

    /// Content side by side.
    pub fn horizontal() -> Self {
        Self { axes: Axes::Horizontal, ..Self::vertical() }
    }

    /// Content that is larger than the area in both directions.
    pub fn both() -> Self {
        Self { axes: Axes::Both, ..Self::vertical() }
    }

    /// Name of the area, for regions with several of them.
    pub fn id(mut self, id: impl Hash) -> Self {
        self.id = Id::new("scroll").with(id);
        self
    }

    /// Height in points. Otherwise it takes what is left.
    pub fn height(mut self, height: f32) -> Self {
        self.size.1 = Some(height);
        self
    }

    /// Width in points. Otherwise it takes what is left.
    pub fn width(mut self, width: f32) -> Self {
        self.size.0 = Some(width);
        self
    }

    /// Keeps the content at most this wide, in the middle of the area.
    pub fn content_width(mut self, width: f32) -> Self {
        self.content_width = Some(width);
        self
    }

    /// Distance of the scroll bars from the edge.
    pub fn bar_inset(mut self, inset: f32) -> Self {
        self.bar_inset = inset.max(0.0);
        self
    }

    /// Distance over which content dissolves at the top and bottom.
    pub fn fade(mut self, top: f32, bottom: f32) -> Self {
        (self.fade.top, self.fade.bottom) = (top, bottom);
        self
    }

    /// Distance over which content dissolves at the left and right.
    pub fn fade_sides(mut self, left: f32, right: f32) -> Self {
        (self.fade.left, self.fade.right) = (left, right);
        self
    }

    /// Keeps space free at the top and bottom, for bars that float over the content.
    pub fn insets(mut self, top: f32, bottom: f32) -> Self {
        (self.insets.top, self.insets.bottom) = (top, bottom);
        self
    }

    /// Starts at the end, and stays there when more is added below, such as in a chat or a log.
    /// Once the user scrolls up it stays where it is, until they return to the end.
    pub fn stick_to_end(mut self) -> Self {
        self.stick = true;
        self
    }

    /// How far the area in this region is scrolled.
    pub fn offset(&self, ui: &mut Ui) -> Vec2 {
        ui.ctx.get::<State>(ui.id().with(self.id)).target
    }

    /// How far the content is drawn from its start, also while it still glides to its place.
    pub(crate) fn shown(&self, ui: &mut Ui) -> Vec2 {
        ui.ctx.get::<State>(ui.id().with(self.id)).offset(ui)
    }

    /// How much content lies below what was seen in the last frame.
    pub(crate) fn below(&self, ui: &mut Ui) -> f32 {
        let s: State = ui.ctx.get(ui.id().with(self.id));
        s.end.map_or(0.0, |end| end - s.shown.y.value)
    }

    /// Scrolls at once. Call it before the area is shown.
    pub fn scroll_to(&self, ui: &mut Ui, offset: Vec2) {
        let id = ui.id().with(self.id);
        let mut s: State = ui.ctx.get(id);
        s.target = offset.max(Vec2::ZERO);
        s.shown = SpringVec2::new(s.target);
        ui.ctx.set(id, s);
        ui.ctx.request_repaint();
    }

    /// Like [`Scroll::scroll_to`], for content of a size that is known before it is shown. Otherwise an
    /// area that is new would not go farther than what it had before, which is nothing.
    pub(crate) fn scroll_in(&self, ui: &mut Ui, content: Vec2, offset: Vec2) {
        let id = ui.id().with(self.id);
        let mut s: State = ui.ctx.get(id);
        s.content = content;
        ui.ctx.set(id, s);
        self.scroll_to(ui, offset);
    }

    /// Glides to the end of the content, also when that only grows in this frame. Call it
    /// before the area is shown.
    pub fn scroll_to_end(&self, ui: &mut Ui) {
        let id = ui.id().with(self.id);
        let mut s: State = ui.ctx.get(id);
        s.to_end = true;
        ui.ctx.set(id, s);
        ui.ctx.request_repaint();
    }

    /// Shows the area.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
        self.show_view(ui, |ui, _, _| (content(ui), 0.0))
    }

    /// Like [`Scroll::show`], and tells the place of the area and how far it is scrolled. The
    /// content also returns by how much it got longer above what is visible.
    fn show_view<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui, Rect, Vec2) -> (R, f32)) -> R {
        let id = ui.id().with(self.id);
        let size = vec2(
            self.size.0.unwrap_or(ui.available_width()),
            self.size.1.unwrap_or(ui.available_height()),
        );
        let view = ui.allocate(size);
        let scrolls = self.axes.each();
        let mut s: State = ui.ctx.get(id);
        let mut before = (s.target, s.shown.value());

        let most = s.most(view);
        let around: Around = ui.ctx.get(around_key());
        let moves = [0, 1].map(|axis| scrolls[axis] && part(most, axis) > 0.0);
        ui.ctx.describe_movable(Movable::new(view, moves));
        if ui.is_enabled() {
            s.take_wheel(ui, id, view, (scrolls, moves), around);
        }
        let at_end = self.stick && s.end.is_none_or(|end| s.target.y >= end - 1.0);
        s.glide(ui, id, scrolls, most);

        let offset = s.offset(ui);
        let area = self.content_area(view, offset, s.content.y);
        // Room for shadows and swelling where nothing is cut off by scrolling.
        let room = vec2(if scrolls[0] { 0.0 } else { 30.0 }, if scrolls[1] { 0.0 } else { 30.0 });
        let clip = view.expand2(room);
        let mask = self.mask(clip, offset, most);

        let revealed = ui.ctx.scroll_target();
        let inside = |ui: &mut Ui| {
            ui.at(id, area, |ui| {
                if self.axes == Axes::Horizontal {
                    ui.endless_row(|ui| content(ui, view, offset)).inner
                } else {
                    content(ui, view, offset)
                }
            })
        };
        let inner = Around([0, 1].map(|axis| moves[axis] || around.0[axis]));
        let placed = around_what(ui, (around, inner), |ui| {
            ui.clipped(clip, |ui| match mask {
                Some(m) => ui.masked(m, inside),
                None => inside(ui),
            })
        });

        let (content, shift) = placed.inner;
        let mut content_size = placed.rect.size();
        if scrolls[1] {
            content_size.y += self.insets.top + self.insets.bottom;
        }
        if s.resize(content_size) {
            ui.ctx.request_repaint();
        }
        let most = s.most(view);
        if shift != 0.0 {
            s.shift(shift);
            before = (before.0 + vec2(0.0, shift), before.1 + vec2(0.0, shift));
            ui.ctx.request_relayout();
        }
        s.stay_at_end(ui, at_end, scrolls, most);
        // A widget in this area got the focus from the keyboard.
        if revealed.is_none()
            && let Some(r) = ui.ctx.scroll_target()
        {
            self.reveal(ui, &mut s, r, view, offset + vec2(0.0, shift));
        }
        self.start_where_sought(ui, &mut s, view, offset);

        if (s.target, s.shown.value()) != before {
            s.moved = Some(ui.ctx.time());
        }
        self.bars(ui, id, view, &mut s);
        ui.ctx.set(id, s);
        content
    }

    /// Shows a bar for each axis along which there is more.
    fn bars(&self, ui: &mut Ui, id: Id, view: Rect, s: &mut State) {
        let (scrolls, most) = (self.axes.each(), s.most(view));
        for (axis, on) in scrolls.into_iter().enumerate() {
            if on && part(most, axis) > 1.0 {
                let crossed = axis == 0 && scrolls[1] && most.y > 1.0;
                let track = self.track(view, axis, crossed);
                self.bar(ui, id.with(("bar", axis)), view, s, track);
            }
        }
    }

    /// Is at once where something in the area asked it to start.
    fn start_where_sought(&self, ui: &mut Ui, s: &mut State, view: Rect, offset: Vec2) {
        let Some(Sought(place)) = ui.ctx.take(sought_key()) else { return };
        self.reveal(ui, s, place, view, offset);
        if s.shown.value() != s.target {
            s.shown = SpringVec2::new(s.target);
            ui.ctx.request_relayout();
        }
    }

    /// Where the content is laid out while it is scrolled by `offset`.
    fn content_area(&self, view: Rect, offset: Vec2, content_height: f32) -> Rect {
        let mut width = view.width();
        let mut start = view.min - offset + vec2(0.0, self.insets.top);
        match (self.axes, self.content_width) {
            (Axes::Vertical, Some(w)) if w < width => {
                start.x += ((width - w) * 0.5).floor();
                width = w;
            }
            (Axes::Both, w) => width = w.unwrap_or(width),
            // Children of a row are in the middle of the area.
            (Axes::Horizontal, _) => {
                start.y += ((view.height() - content_height) * 0.5).max(0.0);
            }
            _ => {}
        }
        let height = (view.height() - self.insets.top - self.insets.bottom).max(0.0);
        rect(start.x, start.y, width, height)
    }

    /// Dissolves the edges behind which there is more.
    fn mask(&self, clip: Rect, offset: Vec2, most: Vec2) -> Option<Mask> {
        let feather = |edge: f32, hidden: f32, axis: usize| {
            if part(most, axis) > 0.5 { edge * (hidden / 24.0).clamp(0.0, 1.0) } else { 0.0 }
        };
        let f = self.fade;
        (f != Insets::default()).then(|| {
            Mask::inside(Outline::new(clip, Corners::Sharp)).feather(Insets {
                left: feather(f.left, offset.x, 0),
                right: feather(f.right, most.x - offset.x, 0),
                top: feather(f.top, offset.y, 1),
                bottom: feather(f.bottom, most.y - offset.y, 1),
            })
        })
    }

    /// Scrolls just enough to show a place in the content.
    fn reveal(&self, ui: &mut Ui, s: &mut State, r: Rect, view: Rect, offset: Vec2) {
        let lo = view.min + vec2(12.0, 12.0 + self.insets.top);
        let hi = view.max - vec2(12.0, 12.0 + self.insets.bottom);
        let most = s.most(view);
        for (axis, on) in self.axes.each().into_iter().enumerate() {
            let before = part(r.min, axis) < part(lo, axis);
            let too_large = part(r.size(), axis) > part(hi - lo, axis);
            let by = if before || too_large {
                part(r.min - lo, axis)
            } else {
                part(r.max - hi, axis).max(0.0)
            };
            if on && by != 0.0 {
                let to = part(offset, axis) + by;
                *part_mut(&mut s.target, axis) = to.clamp(0.0, part(most, axis));
                ui.ctx.request_repaint();
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Sought(Rect);

fn sought_key() -> Id {
    Id::new("place that a scroll area starts at")
}

/// Along which axes an area around the one that is being shown can scroll.
#[derive(Clone, Copy, Default)]
struct Around([bool; 2]);

fn around_key() -> Id {
    Id::new("scroll areas around")
}
