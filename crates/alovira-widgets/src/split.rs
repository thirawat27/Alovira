//! Two parts of a region with a line between them that can be dragged.

use std::hash::Hash;
use std::ops::RangeInclusive;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Corners, Cursor, Id, Motion, Rect, Response, Sense, Ui, Vec2, rect};

use crate::numbers::Asked;
use crate::util::{changed, fade, line_steps, mix};

/// One of the two parts of a [`Split`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pane {
    /// On the left, or at the top.
    First,
    /// On the right, or at the bottom.
    Second,
}

/// Divides what is left of a region into two panes, such as a side bar and a page. The line
/// between them can be dragged, and moved with the arrow keys. A double click brings back the
/// size it had first.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Pane, Split, Widgets};
///
/// fn mail(ui: &mut Ui, side: &mut f32, show_side: &mut bool) {
///     Split::new("mail", side).range(160.0..=360.0).open(show_side).show(ui, |ui, pane| {
///         match pane {
///             Pane::First => ui.label("Folders"),
///             Pane::Second => ui.label("Letters"),
///         };
///     });
/// }
/// ```
#[derive(Debug)]
#[must_use = "a split only appears with `show`"]
pub struct Split<'a> {
    name: Id,
    size: &'a mut f32,
    range: RangeInclusive<f32>,
    open: Option<&'a mut bool>,
    stacked: bool,
    sized: Pane,
}

#[derive(Clone, Copy)]
struct State {
    first_size: f32,
    grab: f32,
}

impl<'a> Split<'a> {
    /// Least space for the pane that takes what the other one leaves.
    const REST: f32 = 80.0;

    /// Two panes side by side. `size` is the width of the first one in points, and is yours, so
    /// you can store it.
    pub fn new(name: impl Hash, size: &'a mut f32) -> Self {
        Self {
            name: Id::new(name),
            size,
            range: 120.0..=f32::MAX,
            open: None,
            stacked: false,
            sized: Pane::First,
        }
    }

    /// One above the other. The size is a height then.
    pub fn stacked(mut self) -> Self {
        self.stacked = true;
        self
    }

    /// The size belongs to the second pane, for an inspector on the right or a log at the bottom.
    pub fn size_of_second(mut self) -> Self {
        self.sized = Pane::Second;
        self
    }

    /// Smallest and largest size.
    pub fn range(mut self, range: RangeInclusive<f32>) -> Self {
        self.range = range;
        self
    }

    /// Whether the pane with the size shows at all. Dragging it far below its smallest size closes
    /// it.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// The smallest and the largest size of the pane that has one, in a space of this length.
    fn limits(&self, total: f32) -> (f32, f32) {
        let (low, high) = (*self.range.start(), *self.range.end());
        // A small window wins over the range.
        let high = high.min(total - Self::REST).max(low).max(0.0).min(total.max(0.0));
        // Not `clamp`, which leaves what is no number.
        (low.max(0.0).min(high), high)
    }

    /// Shows both panes in all the space that is left. `content` runs for each pane that can be
    /// seen. The response tells whether the size changed, or the pane closed.
    pub fn show(mut self, ui: &mut Ui, mut content: impl FnMut(&mut Ui, Pane)) -> Response {
        let id = ui.name(("split", self.name));
        let area = ui.allocate(ui.available().size());
        let frame = Frame { area, stacked: self.stacked, sized: self.sized };
        let (low, high) = self.limits(frame.along(area.size()));
        let own = if self.size.is_finite() { *self.size } else { low };
        let before = own.clamp(low, high);
        let was_open = self.open.as_ref().is_none_or(|o| **o);
        let goal = if was_open { 1.0 } else { 0.0 };
        let t = ui.ctx.animate(id.with("open"), goal, Motion::new(0.34, 1.0)).clamp(0.0, 1.0);

        let line_id = id.with("line");
        let mut s = ui.ctx.try_get(id).unwrap_or(State { first_size: own, grab: 0.0 });
        let (mut shown, mut is_open, mut strong) = (before, was_open, false);
        if t > 0.0 {
            let middle = frame.turn(before * t);
            let r = ui.interact(line_id, frame.strip(middle - REACH, middle + REACH), Sense::Drag);
            ui.focusable(&r);
            strong = r.hovered || r.held || ui.ctx.shows_focus(line_id);
            let dragged = frame.drag(&mut s, &r, middle).filter(|_| was_open);
            is_open = was_open && (self.open.is_none() || dragged.is_none_or(|w| w > low * 0.5));
            let usual = dragged.unwrap_or(before);
            let wanted = frame.wanted(ui, &mut s, &r, middle, (low, high), usual);
            if is_open && (wanted - before).abs() > 0.01 {
                shown = wanted;
                *self.size = wanted;
                ui.ctx.request_repaint();
            }
        }
        let closed = was_open && !is_open;
        if let Some(open) = self.open.as_mut().filter(|_| closed) {
            **open = false;
            ui.ctx.request_repaint();
        }
        ui.ctx.set(id, s);

        let ppp = ui.ctx.pixels_per_point();
        let edge = (frame.turn(shown * t) * ppp).round() / ppp;
        for pane in [Pane::First, Pane::Second] {
            let (seen, whole) = frame.places(pane, edge, shown);
            if !seen.is_empty() {
                ui.clipped(seen, |ui| ui.at(id.with(pane), whole, |ui| content(ui, pane)));
            }
        }
        if t > 0.0 {
            show_line(ui, line_id, &frame, edge, (strong, t), [shown, low, high]);
        }
        changed(Response::idle(id, area), shown != before || closed)
    }
}

/// Distance from the line at which the pointer takes hold of it.
const REACH: f32 = 5.0;

/// How far an arrow key moves the line.
pub(crate) const KEY_STEP: f32 = 16.0;

/// The space of both panes, and how they share it.
struct Frame {
    area: Rect,
    stacked: bool,
    sized: Pane,
}

impl Frame {
    /// The part of a vector along which the panes follow each other.
    fn along(&self, v: Vec2) -> f32 {
        if self.stacked { v.y } else { v.x }
    }

    /// Place of the line for a size, and the other way round.
    fn turn(&self, v: f32) -> f32 {
        if self.sized == Pane::First { v } else { self.along(self.area.size()) - v }
    }

    /// The space from one distance to another, all the way across.
    fn strip(&self, from: f32, to: f32) -> Rect {
        let area = self.area;
        if self.stacked {
            rect(area.min.x, area.min.y + from, area.width(), to - from)
        } else {
            rect(area.min.x + from, area.min.y, to - from, area.height())
        }
    }

    /// What can be seen of a pane, and its whole place. A pane that slides in or out keeps its
    /// size, so nothing in it is laid out anew.
    fn places(&self, pane: Pane, edge: f32, size: f32) -> (Rect, Rect) {
        let total = self.along(self.area.size());
        let seen = match pane {
            Pane::First => self.strip(0.0, edge),
            Pane::Second => self.strip(edge, total),
        };
        let whole = match (pane == self.sized, pane) {
            (false, _) => seen,
            (true, Pane::First) => self.strip(edge - size, edge),
            (true, Pane::Second) => self.strip(edge, edge + size),
        };
        (seen, whole)
    }

    /// The size that the pointer asks for while it holds the line at `middle`.
    fn drag(&self, s: &mut State, r: &Response, middle: f32) -> Option<f32> {
        let p = self.along(r.pointer.filter(|_| r.held)? - self.area.min);
        if r.pressed {
            s.grab = p - middle;
            return None;
        }
        Some(self.turn(p - s.grab))
    }

    /// The size after a double click, the keys and a screen reader, or else the `usual` one. The
    /// line is at `middle`.
    fn wanted(
        &self,
        ui: &mut Ui,
        s: &mut State,
        r: &Response,
        middle: f32,
        (low, high): (f32, f32),
        usual: f32,
    ) -> f32 {
        let wanted = if r.double_clicked {
            // The line jumps, and the pointer holds it where it is then.
            s.grab += middle - self.turn(s.first_size.clamp(low, high));
            s.first_size
        } else {
            usual
        };
        let wanted = self.use_keys(ui, r, wanted);
        let wanted = Asked::take(ui, r.id).apply(wanted.into(), KEY_STEP.into());
        (wanted as f32).clamp(low, high)
    }

    /// Moves the line with the arrow keys.
    fn use_keys(&self, ui: &mut Ui, r: &Response, size: f32) -> f32 {
        if !r.focused {
            return size;
        }
        self.turn(self.turn(size) + line_steps(ui, self.stacked) * KEY_STEP)
    }
}

/// Draws the line, and describes it with the size of the first pane and its limits.
fn show_line(
    ui: &mut Ui,
    id: Id,
    frame: &Frame,
    edge: f32,
    look: (bool, f32),
    [size, low, high]: [f32; 3],
) {
    let place = frame.strip(edge - REACH, edge + REACH);
    draw_line(ui, id, frame, edge, look);
    let name = ui.ctx.theme.words.divider;
    ui.describe(|| {
        let node = AccessNode::new(id, Role::Slider, place, name);
        node.number(size.into(), low.into(), high.into(), KEY_STEP.into())
    });
}

/// Draws the line between the panes, and keeps the pointer to itself there: once more above the
/// panes, or their content would cover half of the line.
fn draw_line(ui: &mut Ui, id: Id, frame: &Frame, edge: f32, (strong, seen): (bool, f32)) {
    ui.interact(id, frame.strip(edge - REACH, edge + REACH), Sense::Hover);
    if strong {
        ui.ctx.set_cursor(match frame.stacked {
            true => Cursor::ResizeVertical,
            false => Cursor::ResizeHorizontal,
        });
    }
    let strong = fade(ui.ctx, id.with("hover"), strong);
    let half = mix(0.5, 1.5, strong);
    let line = frame.strip(edge - half, edge + half);
    let line = if strong > 0.0 { line } else { line.snap(ui.ctx.pixels_per_point()) };
    let color = ui.surface.separator().lerp(ui.ctx.theme.accent, strong).fade(seen);
    ui.painter().fill(line, Corners::Sharp, color);
}
