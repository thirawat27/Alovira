//! Two parts of a region with a line between them that can be dragged.

use std::hash::Hash;
use std::ops::RangeInclusive;

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::{Corners, Cursor, Id, Motion, Sense, Ui, Vec2, rect};

use crate::util::{fade, mix};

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

    /// Shows both panes in all the space that is left. `content` runs for each pane that can be
    /// seen. Returns whether the size changed, or the pane closed.
    pub fn show(self, ui: &mut Ui, mut content: impl FnMut(&mut Ui, Pane)) -> bool {
        let id = ui.name(("split", self.name));
        let area = ui.allocate(ui.available().size());
        let along = |v: Vec2| if self.stacked { v.y } else { v.x };
        let total = along(area.size());
        let (low, high) = (*self.range.start(), *self.range.end());
        // A small window wins over the range.
        let high = high.min(total - Self::REST).max(low).min(total.max(0.0));
        let low = low.clamp(0.0, high);
        let own = if self.size.is_finite() { *self.size } else { low };
        let mut shown = own.clamp(low, high);
        let mut s = ui.ctx.try_get(id).unwrap_or(State { first_size: own, grab: 0.0 });
        let was_open = self.open.as_ref().is_none_or(|o| **o);
        let goal = if was_open { 1.0 } else { 0.0 };
        let t = ui.ctx.animate(id.with("open"), goal, Motion::new(0.34, 1.0)).clamp(0.0, 1.0);

        // Place of the line for a size, and the other way round.
        let turn = |v: f32| if self.sized == Pane::First { v } else { total - v };
        let strip = |from: f32, to: f32| {
            if self.stacked {
                rect(area.min.x, area.min.y + from, area.width(), to - from)
            } else {
                rect(area.min.x + from, area.min.y, to - from, area.height())
            }
        };
        let line_id = id.with("line");
        let (mut is_open, mut moved, mut strong) = (was_open, false, false);
        let middle = turn(shown * t);
        if t > 0.0 {
            let r = ui.interact(line_id, strip(middle - 5.0, middle + 5.0), Sense::Drag);
            ui.focusable(&r);
            strong = r.hovered || r.held || ui.ctx.shows_focus(line_id);
            let mut wanted = shown;
            if let Some(p) = r.pointer.filter(|_| r.held) {
                let p = along(p - area.min);
                if r.pressed {
                    s.grab = p - middle;
                } else if was_open {
                    wanted = turn(p - s.grab);
                    is_open = self.open.is_none() || wanted > low * 0.5;
                }
            }
            if r.double_clicked {
                wanted = s.first_size;
            }
            if r.focused {
                let keys = match self.stacked {
                    true => [(Key::Up, -16.0), (Key::Down, 16.0)],
                    false => [(Key::Left, -16.0), (Key::Right, 16.0)],
                };
                for (key, by) in keys {
                    while ui.ctx.input.take_key(key) {
                        wanted = turn(turn(wanted) + by);
                    }
                }
            }
            let wanted = wanted.clamp(low, high);
            if is_open && (wanted - shown).abs() > 0.01 {
                (shown, moved) = (wanted, true);
                *self.size = wanted;
                ui.ctx.request_repaint();
            }
        }
        let closed = was_open && !is_open;
        if let Some(open) = self.open.filter(|_| closed) {
            *open = false;
            ui.ctx.request_repaint();
        }
        ui.ctx.set(id, s);

        let ppp = ui.ctx.pixels_per_point();
        let edge = (turn(shown * t) * ppp).round() / ppp;
        for (pane, seen) in [(Pane::First, strip(0.0, edge)), (Pane::Second, strip(edge, total))] {
            if seen.is_empty() {
                continue;
            }
            // A pane that slides in or out keeps its size, so nothing in it is laid out anew.
            let whole = match (pane == self.sized, pane) {
                (false, _) => seen,
                (true, Pane::First) => strip(edge - shown, edge),
                (true, Pane::Second) => strip(edge, edge + shown),
            };
            ui.clipped(seen, |ui| ui.at(id.with(pane), whole, |ui| content(ui, pane)));
        }
        if t <= 0.0 {
            return moved || closed;
        }

        // Once more above the panes, or their content would cover half of the line.
        let place = strip(edge - 5.0, edge + 5.0);
        ui.interact(line_id, place, Sense::Hover);
        if strong {
            ui.ctx.set_cursor(match self.stacked {
                true => Cursor::ResizeVertical,
                false => Cursor::ResizeHorizontal,
            });
        }
        let strong = fade(ui.ctx, line_id.with("hover"), strong);
        let half = mix(0.5, 1.5, strong);
        let line = strip(edge - half, edge + half);
        let line = if strong > 0.0 { line } else { line.snap(ppp) };
        let color = ui.surface.separator().lerp(ui.ctx.theme.accent, strong).fade(t);
        ui.painter().fill(line, Corners::Sharp, color);
        ui.describe(|| {
            let node = AccessNode::new(line_id, Role::Slider, place, "Divider");
            node.number(shown.into(), low.into(), high.into(), 16.0)
        });
        moved || closed
    }
}
