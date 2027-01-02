//! Short messages at the top of the window.

use std::sync::Arc;
use std::time::Duration;

use alovira_core::access::{AccessNode, Role};
use alovira_core::spring::Spring;
use alovira_core::{
    Color, Context, Corners, Glass, Icon, Id, Motion, Order, Outline, Rect, Surface, TextLayout,
    Ui, vec2,
};

use crate::util::{mix, semibold, smoothstep, with};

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

/// Seconds that a message stays.
const STAY: f64 = 2.6;
/// Most messages that are shown at once.
const MOST: usize = 3;
/// How much is still seen of one that counts as gone, from 0 to 1.
const GONE: f32 = 0.01;
/// Height of a message of one line, and what is above and below the text of a longer one.
const HEIGHT: f32 = 46.0;
const PADDING: f32 = 26.0;
/// Longer texts take more lines.
const WIDEST: f32 = 460.0;

/// What a message looks like in this frame.
struct Piece {
    place: Rect,
    layout: Arc<TextLayout>,
    /// Room for the icon.
    space: f32,
    icon: Option<Icon>,
    /// How far it has come in.
    p: f32,
    number: u64,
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
    let Some(mut q) = ui.ctx.take::<Queue>(key()) else { return };
    if q.toasts.is_empty() {
        return;
    }
    let pieces = step(&mut q, ui);
    if !pieces.is_empty() {
        draw(ui, &pieces);
    }
    let now = ui.ctx.time();
    q.toasts.retain(|t| t.born.is_some_and(|b| now - b < STAY) || t.p.value > GONE);
    ui.ctx.set(key(), q);
}

/// Moves the messages, and returns how they look in this frame.
fn step(q: &mut Queue, ui: &mut Ui) -> Vec<Piece> {
    let (now, dt) = (ui.ctx.time(), ui.ctx.dt());
    let (screen, n) = (ui.ctx.safe_area(), q.toasts.len());
    let motions = [Motion::new(0.46, 0.70), Motion::new(0.30, 1.0), Motion::SMOOTH];
    let [enter, leave, slide] = motions.map(|m| ui.ctx.motion(m));
    let (mut moving, mut next, mut top) = (false, f64::INFINITY, screen.min.y + 24.0);
    let mut pieces = Vec::new();
    for (i, t) in q.toasts.iter_mut().enumerate() {
        let born = *t.born.get_or_insert(now);
        let shown = now - born < STAY && i + MOST >= n;
        let icon = if t.icon.is_some() { 28.0 } else { 0.0 };
        let widest = WIDEST.min(screen.width() - 16.0) - 40.0 - icon;
        let layout = ui.layout_text(&t.text, &semibold(14.0), Some(widest.max(10.0)));
        let height = HEIGHT.max(layout.size.y + PADDING);
        if t.p.value == 0.0 {
            t.y = Spring::new(top);
        }
        if shown {
            next = next.min(born + STAY - now);
            moving |= t.y.step_within(top, slide, dt, 0.01);
            top += height + 8.0;
        }
        let (goal, motion) = if shown { (1.0, enter) } else { (0.0, leave) };
        moving |= t.p.step(goal, motion, dt) || (shown && t.p.value < 0.5);

        let p = t.p.value;
        if !shown && p <= GONE {
            continue;
        }
        let full = layout.size.x + 40.0 + icon;
        let size = vec2(mix(HEIGHT, full, p), mix(34.0, height, p.min(1.1))).max(vec2(8.0, 8.0));
        let center = vec2(screen.center().x, mix(screen.min.y - 30.0, t.y.value + 0.5 * height, p));
        let place = Rect::from_center_size(center, size);
        pieces.push(Piece { place, layout, space: icon, icon: t.icon, p, number: t.number });
    }
    if moving {
        ui.ctx.request_repaint();
    } else if next.is_finite() {
        ui.ctx.request_repaint_after(Duration::from_secs_f64(next.max(0.0)));
    }
    pieces
}

fn draw(ui: &mut Ui, pieces: &[Piece]) {
    let screen = ui.ctx.safe_area();
    let material = with(ui.ctx.theme.thick, |m| {
        m.shadow_radius = 22.0;
        m.blur = 6.0;
    });
    ui.layer(Order::Toast, key(), screen, Surface::glass(0.0), |ui| {
        let theme = ui.ctx.theme.clone();
        // As round as one line would be.
        let round = |r: Rect| (0.5 * HEIGHT.min(r.height()).min(r.width())).max(1.0);
        let pill = ui.ctx.theme.pill(vec2(HEIGHT, HEIGHT));
        let outline = |r: Rect| {
            let long = r.height() > 1.2 * HEIGHT;
            let corners = if long { Corners::Smooth(round(r)) } else { pill };
            Outline::new(r, theme.corners(corners, r.size()))
        };
        let shapes = pieces.iter().map(|p| (outline(p.place), Color::TRANSPARENT)).collect();
        let mut g = Glass::group(shapes, material);
        g.fuse = 5.0;
        let ink = ui.glass(key(), g, false).text();
        for Piece { place: r, layout, space, icon, p, number } in pieces {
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
}
