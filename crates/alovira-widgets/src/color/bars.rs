//! The bars that choose the hue and the opacity of a color.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    Color, Corners, Id, Insets, Outline, Paint, Rect, Response, Sense, Ui, Vec2, rect, vec2,
};

use super::{BAR, END, lift, turned};
use crate::util::{glass, line_steps};

/// A bar with a knob for a part of a color.
pub(super) struct Bar {
    r: Response,
    /// How far the knob is, from 0 to 1.
    pub(super) at: f32,
}

impl Bar {
    /// Lets the user move `at` with the pointer, the keys and a screen reader. `most` is the number
    /// at its end, and `step` that of a key.
    pub(super) fn take(
        ui: &mut Ui,
        id: Id,
        width: f32,
        at: f32,
        name: &str,
        (most, step): (f64, f64),
    ) -> Self {
        let r = ui.allocate_response(id, vec2(width, BAR), Sense::Drag);
        ui.focusable(&r);
        let mut at = at;
        if let Some(p) = r.pointer.filter(|_| r.held) {
            at = (p.x - r.rect.min.x - END) / (r.rect.width() - 2.0 * END);
        }
        let by = if r.focused { line_steps(ui, false) - line_steps(ui, true) } else { 0.0 };
        let at = turned(ui, id, at, by, (most, step));
        ui.describe(|| {
            let node = AccessNode::new(id, Role::Slider, r.rect, name);
            node.number(f64::from(at) * most, 0.0, most, step)
        });
        Self { r, at }
    }

    /// Where its colors are.
    pub(super) fn track(&self) -> Rect {
        self.r.rect.inset(Insets::symmetric(0.0, 6.0))
    }

    pub(super) fn draw_knob(&self, ui: &mut Ui) {
        let lift = lift(ui, &self.r);
        let x = self.r.rect.min.x + END + (self.r.rect.width() - 2.0 * END) * self.at;
        let size = vec2(26.0, 20.0) + Vec2::splat(8.0 * lift);
        let knob = Rect::from_center_size(vec2(x, self.r.rect.center().y), size);
        let lens = ui.ctx.theme.lens;
        ui.painter().glass(glass(knob, Corners::Capsule, lens));
        ui.focus_ring(self.r.id, knob, Corners::Capsule);
    }
}

/// Draws all hues from left to right.
pub(super) fn draw_hues(ui: &mut Ui, track: Rect) {
    const PARTS: usize = 6;
    let painter = ui.painter();
    let mut colors = painter.inside(Outline::new(track, Corners::Capsule));
    let tone = |n: usize| Color::from_hsv(n as f32 / PARTS as f32, 0.95, 1.0);
    let x = |n: usize| track.min.x + track.width() * n as f32 / PARTS as f32;
    for i in 0..PARTS {
        let part = Rect::from_min_max(vec2(x(i), track.min.y), vec2(x(i + 1), track.max.y));
        colors.fill(part, Corners::Sharp, Paint::horizontal(tone(i), tone(i + 1)));
    }
}

/// Draws a color from clear to solid, over squares that shine through.
pub(super) fn draw_opacity(ui: &mut Ui, track: Rect, color: Color) {
    const LINES: usize = 2;
    let side = track.height() / LINES as f32;
    let (paper, square) = (Color::WHITE, Color::gray(0.75));
    let painter = ui.painter();
    let mut inside = painter.inside(Outline::new(track, Corners::Capsule));
    inside.fill(track, Corners::Sharp, paper);
    for i in 0..(track.width() / side).ceil() as usize {
        let at = track.min + vec2(i as f32, (i % LINES) as f32) * side;
        inside.fill(rect(at.x, at.y, side, side), Corners::Sharp, square);
    }
    inside.fill(track, Corners::Sharp, Paint::horizontal(color.alpha(0.0), color));
}
