//! Names that appear when the pointer rests on a control.

use std::time::Duration;

use alovira_core::{Corners, Id, Order, Rect, Response, Surface, Ui, vec2};

use crate::util::{glass, keep_inside, medium, smoothstep, with};

const WAIT: f64 = 0.45;
const FADE: f64 = 0.16;
/// Longer texts take more lines.
const WIDEST: f32 = 320.0;
/// Distance from the edge of the window.
const MARGIN: f32 = 6.0;

#[derive(Clone, Copy)]
struct Rest {
    since: f64,
    frame: u64,
}

/// How far a tip can be seen, once the pointer rested long enough. A press starts that anew.
fn appears(ui: &mut Ui, id: Id, held: bool) -> Option<f32> {
    let (now, frame) = (ui.ctx.time(), ui.ctx.frame());
    let kept = ui.ctx.try_get::<Rest>(id).filter(|t| t.frame + 1 >= frame && !held);
    let since = kept.map_or(now, |t| t.since);
    ui.ctx.set(id, Rest { since, frame });
    if held {
        return None;
    }
    let t = now - since - WAIT;
    if t < 0.0 {
        ui.ctx.request_repaint_after(Duration::from_secs_f64(-t));
        return None;
    }
    if t < FADE {
        ui.ctx.request_repaint();
    }
    Some(smoothstep(0.0, 1.0, (t / FADE) as f32))
}

/// Shows a bubble above a widget once the pointer rested on it.
pub(crate) fn tooltip(ui: &mut Ui, r: &Response, text: &str) {
    // Who does not see it hears it with the widget.
    // It was described just now, or not at all.
    let since = ui.ctx.described().saturating_sub(8);
    let node = ui.ctx.described_since(since).iter_mut().rfind(|n| n.id == r.id);
    if let Some(n) = node.filter(|n| n.name != text && !text.is_empty()) {
        n.hint = Some(text.into());
    }
    if !r.hovered || text.is_empty() || ui.ctx.is_hidden() {
        return;
    }
    let id = r.id.with("tooltip");
    let Some(t) = appears(ui, id, r.held) else { return };

    let screen = ui.ctx.safe_area().shrink(MARGIN);
    let padding = vec2(22.0, 13.0);
    let widest = WIDEST.min(screen.width() - padding.x).max(10.0);
    let layout = ui.layout_text(text, &medium(12.0), Some(widest));
    let size = layout.size + padding;
    let center = r.rect.center();
    let mut y = r.rect.min.y - 8.0 - size.y * 0.5;
    if y - size.y * 0.5 < screen.min.y {
        y = r.rect.max.y + 8.0 + size.y * 0.5;
    }
    let place = Rect::from_center_size(vec2(center.x, y), size);
    let place = keep_inside(place, screen);
    let scale = 0.9 + 0.1 * t;
    let bubble = Rect::from_center_size(place.center(), size * scale);
    let material = with(ui.ctx.theme.thick, |m| {
        m.shadow_radius = 14.0;
        m.shadow_offset = 5.0;
    });
    ui.layer(Order::Tooltip, id, place, Surface::glass(0.0), |ui| {
        // Round ends would cut off the corners of several lines.
        let corners = if layout.lines.len() > 1 {
            Corners::Smooth(14.0)
        } else {
            ui.ctx.theme.pill(place.size())
        };
        let mut g = glass(bubble, ui.ctx.theme.corners(corners, bubble.size()), material);
        g.presence = t;
        let ink = ui.glass(id, g, false).text();
        ui.painter().text_centered(bubble, &layout, ink.fade(t), scale);
    });
}
