//! The bars of an area that scrolls.

use std::time::Duration;

use alovira_core::spring::Spring;
use alovira_core::{Color, Corners, Id, Motion, Rect, Sense, Ui, rect};

use super::{Scroll, State, part, part_mut};
use crate::util::{fade, mix};

/// The way a scroll bar can go, along one axis.
#[derive(Clone, Copy)]
pub(super) struct Track {
    axis: usize,
    from: f32,
    to: f32,
}

impl Scroll {
    /// The way a scroll bar can go. `crossed` keeps it clear of the other one.
    pub(super) fn track(&self, view: Rect, axis: usize, crossed: bool) -> Track {
        let (from, to) = if axis == 1 {
            let (top, bottom) = (self.insets.top.max(6.0), self.insets.bottom.max(6.0));
            (view.min.y + top, view.max.y - bottom)
        } else {
            (view.min.x + 6.0, view.max.x - if crossed { 14.0 } else { 6.0 })
        };
        Track { axis, from, to }
    }

    pub(super) fn bar(&self, ui: &mut Ui, id: Id, view: Rect, s: &mut State, track: Track) {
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
