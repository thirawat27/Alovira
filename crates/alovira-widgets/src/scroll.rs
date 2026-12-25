//! Areas that scroll.

use std::hash::Hash;
use std::ops::Range;
use std::time::Duration;

use alovira_core::spring::{Spring, SpringVec2};
use alovira_core::{
    Color, Corners, Id, Insets, Mask, Motion, Outline, Rect, Sense, Ui, Vec2, rect, vec2,
};

use crate::heights::Heights;
use crate::press::rubber;
use crate::util::{fade, mix};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Axes {
    Vertical,
    Horizontal,
    Both,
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

#[derive(Clone, Copy, Default)]
struct State {
    target: Vec2,
    shown: SpringVec2,
    /// What `shown` cannot hold. Far down in a long list its steps are half a point, and without
    /// this the last ones would never be made.
    rest: Vec2,
    content: Vec2,
    moved: Option<f64>,
    to_end: bool,
    /// The farthest it could be scrolled down in the last frame, once it was shown.
    end: Option<f32>,
    /// No items were added, so a change of the end only is a better measure of it.
    steady: bool,
    /// Where on each thumb it was grabbed.
    grab: Vec2,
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
        let v = ui.ctx.get::<State>(ui.id().with(self.id)).shown.value();
        let ppp = ui.ctx.pixels_per_point();
        vec2((v.x * ppp).round() / ppp, (v.y * ppp).round() / ppp)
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

    /// Glides to the end of the content, also when that only grows in this frame. Call it
    /// before the area is shown.
    pub fn scroll_to_end(&self, ui: &mut Ui) {
        let id = ui.id().with(self.id);
        let mut s: State = ui.ctx.get(id);
        s.to_end = true;
        ui.ctx.set(id, s);
        ui.ctx.request_repaint();
    }

    /// Shows rows of equal height. Only the visible ones are asked for, so the list can have
    /// any length.
    pub fn show_rows<R>(
        self,
        ui: &mut Ui,
        row_height: f32,
        count: usize,
        rows: impl FnOnce(&mut Ui, Range<usize>) -> R,
    ) -> R {
        let stride = (row_height + ui.spacing).max(1.0);
        let total = (count as f32 * stride - ui.spacing).max(0.0);
        let inset = self.insets.top;
        // The size is known before the rows are shown, so `scroll_to` also reaches new ones.
        let id = ui.id().with(self.id);
        let mut s: State = ui.ctx.get(id);
        s.content.y = total + inset + self.insets.bottom;
        ui.ctx.set(id, s);
        self.show_view(ui, |ui, view, offset| {
            let first = (f64::from(offset.y - inset).max(0.0) / f64::from(stride)) as usize;
            let first = first.min(count);
            let seen = (view.height() / stride).ceil() as usize;
            let last = first.saturating_add(seen).saturating_add(2).min(count);
            let start = ui.cursor();
            // Far down in a long list, only the way from the edge of the area is a precise number.
            let hidden = f64::from(offset.y - inset) - first as f64 * f64::from(stride);
            ui.advance_to(vec2(start.x, view.min.y - hidden as f32), start);
            let result = rows(ui, first..last);
            ui.reserve(vec2(0.0, start.y - ui.area().min.y + total));
            (result, 0.0)
        })
    }

    /// Shows items of any height, one below the other. Only the visible ones are asked for, so
    /// there can be hundreds of thousands.
    ///
    /// `guess` is about how high an item is, and counts until it is shown for the first time. The
    /// key of an item stays the same when its index changes. What the user looks at then stays
    /// where it is while items are added or removed above it, except at the very start.
    ///
    /// ```
    /// use alovira_core::Ui;
    /// use alovira_widgets::{Scroll, Widgets};
    ///
    /// struct Message { id: u64, text: String }
    ///
    /// fn chat(ui: &mut Ui, messages: &[Message]) {
    ///     let area = Scroll::vertical().stick_to_end();
    ///     area.show_items(ui, 40.0, messages.len(), |i| messages[i].id, |ui, i| {
    ///         ui.label(messages[i].text.as_str());
    ///     });
    /// }
    /// ```
    pub fn show_items<K: Hash>(
        self,
        ui: &mut Ui,
        guess: f32,
        count: usize,
        key: impl Fn(usize) -> K,
        mut item: impl FnMut(&mut Ui, usize),
    ) {
        let id = ui.id().with(self.id);
        let key = |i: usize| id.with(("item", Id::new(key(i))));
        let mut h: Heights = ui.ctx.take(id).unwrap_or_default();
        let mut s: State = ui.ctx.get(id);
        s.steady = h.len() == count;
        let moved = h.update(count, (guess, ui.spacing), key) as f32;
        // At the very start new items come into view instead of pushing it away.
        if s.shown.y.value > 1.0 {
            s.shift(moved);
        } else {
            h.anchor = 0;
        }
        let inset = f64::from(self.insets.top);
        s.content.y = h.total() as f32 + self.insets.top + self.insets.bottom;
        if let Some(i) = ui.ctx.take::<ToItem>(id) {
            let height = self.size.1.unwrap_or(ui.available_height());
            let most = (s.content.y - height).max(0.0);
            s.target.y = (h.top(i.0) as f32).min(most);
            s.shown.y = Spring::new(s.target.y);
            // It is what has to stay in its place while the ones around it are measured.
            (h.anchor, h.visible) = (i.0.min(count.saturating_sub(1)), 1);
        }
        ui.ctx.set(id, s);
        self.show_view(ui, |ui, view, offset| {
            // In numbers that are precise enough at the end of a long list.
            let from = f64::from(offset.y) - inset;
            let to = from + f64::from(view.height());
            let first = h.at(from);
            // One more at each end, so that the focus can go there.
            let start = first.saturating_sub(1);
            let (mut i, mut top, mut shift, mut seen) = (start, h.top(start), 0.0, 0);
            let (x, width) = (ui.cursor().x, ui.available_width());
            let mut after = 0;
            while i < count && after < 2 {
                let y = view.min.y + (top - from) as f32;
                let key = key(i);
                let area = rect(x, y, width, view.height());
                let size = ui.at(key, area, |ui| item(ui, i)).rect.size();
                let change = h.measured(i, key, size.y);
                if i < h.anchor {
                    shift += change;
                }
                top += f64::from(size.y + ui.spacing);
                if top > to {
                    after += 1;
                } else {
                    seen += 1;
                }
                i += 1;
            }
            // What is above the visible ones was higher or lower than guessed.
            if !h.is_anchor_in(&(start..i)) || shift == 0.0 {
                (h.anchor, h.visible, shift) = (first, seen.max(1), 0.0);
            }
            ui.reserve(vec2(0.0, h.total() as f32));
            ui.ctx.set(id, h);
            ((), shift as f32)
        });
    }

    /// Goes to an item of [`Scroll::show_items`] at once. Call it before the area is shown.
    pub fn scroll_to_item(&self, ui: &mut Ui, index: usize) {
        let id = ui.id().with(self.id);
        ui.ctx.set(id, ToItem(index));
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
        let scrolls = [self.axes != Axes::Vertical, self.axes != Axes::Horizontal];
        let mut s: State = ui.ctx.get(id);
        let mut before = (s.target, s.shown.value());

        // Content behind the area gets the wheel where this one cannot use it.
        let seen = view.intersect(ui.clip());
        let most = s.most(view);
        // One whose content fits only gives way like rubber, and leaves the wheel to an area around
        // it that can go somewhere.
        let around: Around = ui.ctx.get(around_key());
        let moves = [0, 1].map(|axis| scrolls[axis] && part(most, axis) > 0.0);
        let [x, y] = [0, 1].map(|axis| scrolls[axis] && (moves[axis] || !around.0[axis]));
        if ui.is_enabled() {
            s.target -= ui.ctx.wheel(id, seen, x, y);
        }
        let at_end = self.stick && s.end.is_none_or(|end| s.target.y >= end - 1.0);
        s.glide(ui, id, scrolls, most);

        let ppp = ui.ctx.pixels_per_point();
        let snap = |v: f32| (v * ppp).round() / ppp;
        let offset = vec2(snap(s.shown.x.value), snap(s.shown.y.value));
        let area = self.content_area(view, offset, s.content.y);
        // Room for shadows and swelling where nothing is cut off by scrolling.
        let room = vec2(if scrolls[0] { 0.0 } else { 30.0 }, if scrolls[1] { 0.0 } else { 30.0 });
        let clip = view.expand2(room);
        let mask = self.mask(clip, offset, most);

        let revealed = ui.ctx.reveal();
        let inside = |ui: &mut Ui| {
            ui.at(id, area, |ui| {
                if self.axes == Axes::Horizontal {
                    ui.endless_row(|ui| content(ui, view, offset)).inner
                } else {
                    content(ui, view, offset)
                }
            })
        };
        ui.ctx.set(around_key(), Around([0, 1].map(|axis| moves[axis] || around.0[axis])));
        let placed = ui.clipped(clip, |ui| match mask {
            Some(m) => ui.masked(m, inside),
            None => inside(ui),
        });
        ui.ctx.set(around_key(), around);

        let (content, shift) = placed.inner;
        let mut content_size = placed.rect.size();
        if scrolls[1] {
            content_size.y += self.insets.top + self.insets.bottom;
        }
        let d = (content_size - s.content).abs();
        // The last digits of a very large size differ from frame to frame, which is no change.
        let least = (s.content * (4.0 * f32::EPSILON)).max(Vec2::splat(0.5));
        if d.x > least.x || d.y > least.y {
            s.content = content_size;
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
            && let Some(r) = ui.ctx.reveal()
        {
            self.reveal(ui, &mut s, r, view, offset + vec2(0.0, shift));
        }
        if let Some(Sought(place)) = ui.ctx.take(sought_key()) {
            self.reveal(ui, &mut s, place, view, offset);
            if s.shown.value() != s.target {
                s.shown = SpringVec2::new(s.target);
                ui.ctx.request_relayout();
            }
        }

        if (s.target, s.shown.value()) != before {
            s.moved = Some(ui.ctx.time());
        }
        for (axis, on) in scrolls.into_iter().enumerate() {
            if on && part(most, axis) > 1.0 {
                let crossed = axis == 0 && scrolls[1] && most.y > 1.0;
                let track = self.track(view, axis, crossed);
                self.bar(ui, id.with(("bar", axis)), view, &mut s, track);
            }
        }
        ui.ctx.set(id, s);
        content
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
        (f != Insets::default()).then(|| Mask {
            outline: Outline::new(clip, Corners::Sharp),
            feather: Insets {
                left: feather(f.left, offset.x, 0),
                right: feather(f.right, most.x - offset.x, 0),
                top: feather(f.top, offset.y, 1),
                bottom: feather(f.bottom, most.y - offset.y, 1),
            },
            outside: false,
        })
    }

    /// Scrolls just enough to show a place in the content.
    fn reveal(&self, ui: &mut Ui, s: &mut State, r: Rect, view: Rect, offset: Vec2) {
        let lo = view.min + vec2(12.0, 12.0 + self.insets.top);
        let hi = view.max - vec2(12.0, 12.0 + self.insets.bottom);
        let scrolls = [self.axes != Axes::Vertical, self.axes != Axes::Horizontal];
        let most = s.most(view);
        for (axis, on) in scrolls.into_iter().enumerate() {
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

    /// The way a scroll bar can go. `crossed` keeps it clear of the other one.
    fn track(&self, view: Rect, axis: usize, crossed: bool) -> Track {
        let (from, to) = if axis == 1 {
            let (top, bottom) = (self.insets.top.max(6.0), self.insets.bottom.max(6.0));
            (view.min.y + top, view.max.y - bottom)
        } else {
            (view.min.x + 6.0, view.max.x - if crossed { 14.0 } else { 6.0 })
        };
        Track { axis, from, to }
    }

    fn bar(&self, ui: &mut Ui, id: Id, view: Rect, s: &mut State, track: Track) {
        let Track { axis, from, to } = track;
        let track = to - from;
        if track < 8.0 {
            return;
        }
        let end = part(s.most(view), axis);
        let shown = part(s.shown.value(), axis);
        let over = (shown - shown.clamp(0.0, end)).abs();
        let length = part(view.size(), axis) / part(s.content, axis).max(1.0) * track;
        let length = length.clamp(track.min(28.0), track);
        let length = (length - 0.6 * over).max(length.min(12.0));
        let place = |offset: f32| from + (track - length) * (offset / end).clamp(0.0, 1.0);

        // A strip of the bar, this far from the edge of the area and this thick.
        let strip = |at: f32, inset: f32, thick: f32| {
            if axis == 1 {
                rect(view.max.x - inset - thick, at, thick, length)
            } else {
                rect(at, view.max.y - inset - thick, length, thick)
            }
        };
        let at = place(shown);
        // A finger scrolls the content itself, and would only get caught by the bar.
        let sense = if ui.ctx.input.touch { Sense::Hover } else { Sense::Drag };
        let reach = if ui.ctx.input.touch { 0.0 } else { 10.0 + self.bar_inset };
        let r = ui.interact(id, strip(at, 0.0, reach), sense);
        if let Some(p) = r.pointer.filter(|_| r.held && track > length) {
            let p = part(p, axis);
            if r.pressed {
                *part_mut(&mut s.grab, axis) = p - at;
            }
            let t = (p - part(s.grab, axis) - from) / (track - length);
            let to = t.clamp(0.0, 1.0) * end;
            *part_mut(&mut s.target, axis) = to;
            let spring = if axis == 0 { &mut s.shown.x } else { &mut s.shown.y };
            if spring.value != to {
                *spring = Spring::new(to);
                ui.ctx.request_repaint();
            }
        }

        const STAY: f64 = 0.9;
        let active = r.hovered || r.held;
        let left = s.moved.map_or(0.0, |t| STAY - (ui.ctx.time() - t));
        let on = active || left > 0.0;
        if on && !active {
            ui.ctx.request_repaint_after(Duration::from_secs_f64(left.max(0.001)));
        }
        let goal = if on { 1.0 } else { 0.0 };
        let seen = ui.ctx.animate(id.with("seen"), goal, Motion::new(0.3, 1.0));
        let thick = mix(4.0, 7.0, fade(ui.ctx, id.with("thick"), active));
        let thumb = strip(place(part(s.shown.value(), axis)), self.bar_inset, thick);
        let dark = ui.surface.darkness;
        let color = Color::BLACK.alpha(0.38).lerp(Color::WHITE.alpha(0.45), dark);
        ui.painter().fill(thumb, Corners::Capsule, color.fade(seen));
    }
}

/// Shows content in a panel, and lets it scroll where the panel is not high enough for it. `area`
/// is where the content begins, and all it may use while it can be seen as a whole. `bottom` is the
/// space below it. Returns the result, and how high the panel has to be to show everything.
pub(crate) fn fitted<R>(
    ui: &mut Ui,
    id: Id,
    panel: Rect,
    (area, bottom): (Rect, f32),
    content: impl FnOnce(&mut Ui) -> R,
) -> (R, f32) {
    const FADE: f32 = 16.0;
    // A panel on whole pixels may be a little smaller than what it was made for.
    const ROUNDED: f32 = 1.5;
    let top = area.min.y - panel.min.y;
    let scroll = Scroll::vertical().insets(top, bottom).content_width(area.width());
    let scroll = scroll.fade(FADE, FADE);
    // Widgets keep their state when it starts to scroll, because the region is the same.
    let region = id.with(scroll.id);
    let fits = |height: f32| height <= panel.height() + ROUNDED;
    if !fits(ui.ctx.get::<State>(region).content.y) {
        let result = ui.at(id, panel, |ui| scroll.show(ui, content)).inner;
        return (result, ui.ctx.get::<State>(region).content.y);
    }
    let placed = ui.at(region, area, content);
    let height = top + placed.rect.height() + bottom;
    ui.ctx.set(region, State { content: vec2(area.width(), height), ..State::default() });
    if !fits(height) {
        ui.ctx.request_relayout();
    }
    // Nothing has to move to show it.
    ui.ctx.take::<Sought>(sought_key());
    (placed.inner, height)
}

/// Lets the area around show a place from the start, such as what is chosen in a long menu.
pub(crate) fn start_at(ui: &mut Ui, place: Rect) {
    ui.ctx.set(sought_key(), Sought(place));
}

#[derive(Clone, Copy)]
struct Sought(Rect);

fn sought_key() -> Id {
    Id::new("place that a scroll area starts at")
}

/// The way a scroll bar can go, along one axis.
#[derive(Clone, Copy)]
struct Track {
    axis: usize,
    from: f32,
    to: f32,
}

/// Along which axes an area around the one that is being shown can scroll.
#[derive(Clone, Copy, Default)]
struct Around([bool; 2]);

fn around_key() -> Id {
    Id::new("scroll areas around")
}

/// The item to go to in the next frame.
#[derive(Clone, Copy)]
struct ToItem(usize);

impl State {
    /// Follows content that got longer above what is visible.
    fn shift(&mut self, by: f32) {
        self.target.y += by;
        self.shown.y.value += by;
        self.end = self.end.map(|end| end + by);
    }

    /// Goes to the end when somebody asked for that, and when it was `at_end` before that moved.
    fn stay_at_end(&mut self, ui: &mut Ui, at_end: bool, scrolls: [bool; 2], most: Vec2) {
        if at_end && self.end != Some(most.y) {
            let near = |end: f32| (self.shown.y.value - end).abs() < 0.5;
            let rests = self.end.is_none_or(|end| self.steady && near(end));
            self.target.y = most.y;
            if rests {
                self.shown.y = Spring::new(most.y);
                ui.ctx.request_relayout();
            }
            ui.ctx.request_repaint();
        }
        self.end = Some(most.y);
        if std::mem::take(&mut self.to_end) {
            let end = |axis: usize| if scrolls[axis] { part(most, axis) } else { 0.0 };
            self.target = vec2(end(0), end(1));
            ui.ctx.request_repaint();
        }
    }

    /// The farthest it can be scrolled.
    fn most(&self, view: Rect) -> Vec2 {
        (self.content - view.size()).max(Vec2::ZERO)
    }

    /// Moves toward the target. Past an end it pulls back like rubber.
    fn glide(&mut self, ui: &mut Ui, id: Id, scrolls: [bool; 2], most: Vec2) {
        let (dt, calm) = (ui.ctx.dt(), ui.ctx.theme.reduce_motion);
        let limit = if calm { 0.5 } else { 46.0 };
        let (held, thrown) = (ui.ctx.is_held_by_finger(id), ui.ctx.is_gliding(id));
        let mut shown = self.target;
        for (axis, on) in scrolls.into_iter().enumerate() {
            let end = if on { part(most, axis) } else { 0.0 };
            let target = part_mut(&mut self.target, axis);
            let inside = target.clamp(0.0, end);
            let mut over = *target - inside;
            if held {
                // The band gives way under the finger, and pulls once it is lifted.
                over = over.clamp(-4.0 * limit, 4.0 * limit);
                *part_mut(&mut shown, axis) = inside + rubber(over, limit);
                *target = inside + over;
                continue;
            }
            if over != 0.0 {
                if thrown {
                    ui.ctx.brake();
                }
                over = rubber(over, limit) * (-11.0 * dt).exp();
                over = if over.abs() < 0.4 { 0.0 } else { over };
                ui.ctx.request_repaint();
            }
            *target = inside + over;
            *part_mut(&mut shown, axis) = *target;
        }
        if held || thrown {
            // It stays under the finger instead of following it.
            if self.shown.value() != shown {
                self.shown = SpringVec2::new(shown);
                ui.ctx.request_repaint();
            }
            return;
        }
        // The way that is left is a small number, and precise.
        let mut way = self.shown;
        way.x.value = (way.x.value - self.target.x) + self.rest.x;
        way.y.value = (way.y.value - self.target.y) + self.rest.y;
        if way.step(Vec2::ZERO, Motion::new(0.17, 1.0), dt) {
            ui.ctx.request_repaint();
        }
        let left = way.value();
        (way.x.value, way.y.value) = (self.target.x + left.x, self.target.y + left.y);
        self.rest = left - (way.value() - self.target);
        self.shown = way;
    }
}
