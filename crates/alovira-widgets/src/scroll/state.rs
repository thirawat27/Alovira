//! Where an area is scrolled to, and how it gets there.

use alovira_core::spring::{Spring, SpringVec2};
use alovira_core::{Id, Motion, Rect, Ui, Vec2, vec2};

use super::{part, part_mut};
use crate::press::rubber;

#[derive(Clone, Copy, Default)]
pub(super) struct State {
    pub(super) target: Vec2,
    pub(super) shown: SpringVec2,
    /// What `shown` cannot hold. Far down in a long list its steps are half a point, and without
    /// this the last ones would never be made.
    pub(super) rest: Vec2,
    pub(super) content: Vec2,
    pub(super) moved: Option<f64>,
    pub(super) to_end: bool,
    /// The farthest it could be scrolled down in the last frame, once it was shown.
    pub(super) end: Option<f32>,
    /// No items were added, so a change of the end only is a better measure of it.
    pub(super) steady: bool,
    /// Where on each thumb it was grabbed.
    pub(super) grab: Vec2,
}

impl State {
    /// How far the content is drawn from its start, in whole pixels.
    pub(super) fn offset(&self, ui: &Ui) -> Vec2 {
        let ppp = ui.ctx.pixels_per_point();
        let snap = |v: f32| (v * ppp).round() / ppp;
        vec2(snap(self.shown.x.value), snap(self.shown.y.value))
    }

    /// Is at once at another place along an axis. Returns whether that is another one.
    pub(super) fn jump(&mut self, axis: usize, to: f32) -> bool {
        *part_mut(&mut self.target, axis) = to;
        let spring = if axis == 0 { &mut self.shown.x } else { &mut self.shown.y };
        let moves = spring.value != to;
        if moves {
            *spring = Spring::new(to);
        }
        moves
    }

    /// Notes the size of the content. Returns whether that is another one than before.
    pub(super) fn resize(&mut self, content: Vec2) -> bool {
        let d = (content - self.content).abs();
        // The last digits of a very large size differ from frame to frame, which is no change.
        let least = (self.content * (4.0 * f32::EPSILON)).max(Vec2::splat(0.5));
        let changes = d.x > least.x || d.y > least.y;
        if changes {
            self.content = content;
        }
        changes
    }

    /// Follows content that got longer above what is visible.
    pub(super) fn shift(&mut self, by: f32) {
        self.target.y += by;
        self.shown.y.value += by;
        self.end = self.end.map(|end| end + by);
    }

    /// Goes to the end when somebody asked for that, and when it was `at_end` before that moved.
    pub(super) fn stay_at_end(
        &mut self,
        ui: &mut Ui,
        at_end: bool,
        scrolls: [bool; 2],
        most: Vec2,
    ) {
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
    pub(super) fn most(&self, view: Rect) -> Vec2 {
        (self.content - view.size()).max(Vec2::ZERO)
    }

    /// Goes with the wheel along the axes on which it `scrolls`, and of which it `moves` some.
    pub(super) fn take_wheel(
        &mut self,
        ui: &mut Ui,
        id: Id,
        view: Rect,
        (scrolls, moves): ([bool; 2], [bool; 2]),
        around: super::Around,
    ) {
        // One whose content fits only gives way like rubber, and leaves the wheel to an area
        // around it that can go somewhere. Content behind the area gets what is left.
        let [x, y] = [0, 1].map(|axis| scrolls[axis] && (moves[axis] || !around.0[axis]));
        self.target -= ui.ctx.wheel(id, view.intersect(ui.clip()), x, y);
    }

    /// Moves toward the target. Past an end it pulls back like rubber.
    pub(super) fn glide(&mut self, ui: &mut Ui, id: Id, scrolls: [bool; 2], most: Vec2) {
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
