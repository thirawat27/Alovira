//! Names that appear when the pointer rests on a control.

use std::time::Duration;

use alovira_core::{Corners, Material, Order, Rect, Response, Surface, Ui, vec2};

use crate::util::{glass, keep_inside, medium, smoothstep};

const WAIT: f64 = 0.45;
const FADE: f64 = 0.16;

#[derive(Clone, Copy)]
struct Rest {
    since: f64,
    frame: u64,
}

/// Shows a bubble above a widget once the pointer rested on it.
pub(crate) fn tooltip(ui: &mut Ui, r: &Response, text: &str) {
    if !r.hovered || text.is_empty() || ui.ctx.is_hidden() {
        return;
    }
    let id = r.id.with("tooltip");
    let (now, frame) = (ui.ctx.time(), ui.ctx.frame());
    let mut rest = ui
        .ctx
        .try_get::<Rest>(id)
        .filter(|t| t.frame + 1 >= frame && !r.held)
        .unwrap_or(Rest { since: now, frame });
    rest.frame = frame;
    ui.ctx.set(id, rest);
    if r.held {
        return;
    }
    let t = now - rest.since - WAIT;
    if t < 0.0 {
        ui.ctx.request_repaint_after(Duration::from_secs_f64(-t));
        return;
    }
    if t < FADE {
        ui.ctx.request_repaint();
    }
    let t = smoothstep(0.0, 1.0, (t / FADE) as f32);

    let layout = ui.layout_text(text, &medium(12.0), None);
    let size = layout.size + vec2(22.0, 13.0);
    let center = r.rect.center();
    let mut y = r.rect.min.y - 8.0 - size.y * 0.5;
    if y - size.y * 0.5 < 6.0 {
        y = r.rect.max.y + 8.0 + size.y * 0.5;
    }
    let place = Rect::from_center_size(vec2(center.x, y), size);
    let place = keep_inside(place, ui.ctx.screen().shrink(6.0));
    let scale = 0.9 + 0.1 * t;
    let bubble = Rect::from_center_size(place.center(), size * scale);
    let material = Material { shadow_radius: 14.0, shadow_offset: 5.0, ..ui.ctx.theme.thick };
    ui.layer(Order::Tooltip, id, place, Surface::glass(0.0), |ui| {
        let mut g = glass(bubble, ui.ctx.theme.corners(Corners::Capsule, bubble.size()), material);
        g.presence = t;
        let ink = ui.glass(id, g, false).text();
        ui.painter().text_centered(bubble, &layout, ink.fade(t), scale);
    });
}
