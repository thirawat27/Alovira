//! Short messages at the top of the window.

use std::time::Duration;

use alovira_core::access::{AccessNode, Role};
use alovira_core::spring::Spring;
use alovira_core::{
    Color, Context, Corners, Glass, Icon, Id, Material, Motion, Order, Outline, Rect, Surface, Ui,
    vec2,
};

use crate::util::{mix, semibold, smoothstep};

#[derive(Clone)]
struct Toast {
    icon: Option<Icon>,
    text: String,
    number: u64,
    born: Option<f64>,
    p: Spring,
    y: Spring,
}

#[derive(Clone, Default)]
struct Queue {
    toasts: Vec<Toast>,
    count: u64,
}

fn key() -> Id {
    Id::new("toasts")
}

/// Shows a message at the top of the window for a moment.
pub fn toast(ctx: &mut Context, icon: Option<Icon>, text: impl Into<String>) {
    let mut q: Queue = ctx.take(key()).unwrap_or_default();
    q.count += 1;
    q.toasts.push(Toast {
        icon,
        text: text.into(),
        number: q.count,
        born: None,
        p: Spring::new(0.0),
        y: Spring::new(0.0),
    });
    ctx.set(key(), q);
    ctx.request_repaint();
}

/// Draws the messages. The window does this after the program.
pub(crate) fn show(ui: &mut Ui) {
    const STAY: f64 = 2.6;
    const MOST: usize = 3;
    let Some(mut q) = ui.ctx.take::<Queue>(key()) else { return };
    if q.toasts.is_empty() {
        return;
    }
    let (now, dt) = (ui.ctx.time(), ui.ctx.dt());
    let (screen, n) = (ui.ctx.screen(), q.toasts.len());
    let motions = [Motion::new(0.46, 0.70), Motion::new(0.30, 1.0), Motion::SMOOTH];
    let [enter, leave, slide] = motions.map(|m| ui.ctx.motion(m));
    let (mut moving, mut next, mut slot) = (false, f64::INFINITY, 0);
    let mut pieces = Vec::new();
    for (i, t) in q.toasts.iter_mut().enumerate() {
        let born = *t.born.get_or_insert(now);
        let shown = now - born < STAY && i + MOST >= n;
        let y = 24.0 + 54.0 * slot as f32;
        if t.p.value == 0.0 {
            t.y = Spring::new(y);
        }
        if shown {
            slot += 1;
            next = next.min(born + STAY - now);
            moving |= t.y.step_within(y, slide, dt, 0.01);
        }
        let (goal, motion) = if shown { (1.0, enter) } else { (0.0, leave) };
        moving |= t.p.step(goal, motion, dt) || (shown && t.p.value < 0.5);

        let layout = ui.layout_text(&t.text, &semibold(14.0), None);
        let icon = if t.icon.is_some() { 28.0 } else { 0.0 };
        let p = t.p.value;
        let full = layout.size.x + 40.0 + icon;
        let size = vec2(mix(46.0, full, p), mix(34.0, 46.0, p.min(1.1))).max(vec2(8.0, 8.0));
        let center = vec2(screen.center().x, mix(-30.0, t.y.value + 23.0, p));
        pieces.push((Rect::from_center_size(center, size), layout, icon, t.icon, p, t.number));
    }
    let material = Material { shadow_radius: 22.0, blur: 6.0, ..ui.ctx.theme.thick };
    ui.layer(Order::Toast, key(), screen, Surface::glass(0.0), |ui| {
        let theme = ui.ctx.theme.clone();
        let outline = |r: Rect| Outline::new(r, theme.corners(Corners::Capsule, r.size()));
        let shapes = pieces.iter().map(|(r, ..)| (outline(*r), Color::TRANSPARENT)).collect();
        let mut g = Glass::group(shapes, material);
        g.fuse = 5.0;
        let ink = ui.glass(key(), g, false).text();
        for (r, layout, space, icon, p, number) in &pieces {
            let ink = ink.fade(smoothstep(0.45, 0.95, *p));
            let left = r.center().x - (layout.size.x + space) * 0.5;
            let y = r.center().y;
            let mut painter = ui.painter().inside(outline(*r));
            if let Some(i) = icon {
                painter.icon(vec2(left + 9.0, y), 19.0, *i, ink);
            }
            painter.text(vec2(left + space, y - layout.size.y * 0.5), layout, ink);
            let id = key().with(number);
            ui.describe(|| AccessNode::new(id, Role::Label, *r, layout.text()));
        }
    });
    if moving {
        ui.ctx.request_repaint();
    } else if next.is_finite() {
        ui.ctx.request_repaint_after(Duration::from_secs_f64(next.max(0.0)));
    }
    q.toasts.retain(|t| t.born.is_some_and(|b| now - b < STAY) || t.p.value > 0.01);
    ui.ctx.set(key(), q);
}
