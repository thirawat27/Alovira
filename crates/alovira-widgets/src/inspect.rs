//! Tells developers what the pointer is on.

use alovira_core::access::AccessNode;
use alovira_core::{Color, Corners, Id, Order, Rect, Surface, TextStyle, Ui, rect, vec2};

/// Outlines what the pointer is on, and writes down what it is and how long the last frame took.
///
/// It works with what screen readers get, so a widget that is missing here is missing there.
pub(crate) fn show(ui: &mut Ui) {
    if !ui.ctx.inspecting() {
        return;
    }
    let (screen, pointer) = (ui.ctx.screen(), ui.ctx.input.pointer);
    let node = pointer.and_then(|p| {
        let below = ui.ctx.access_nodes().iter().filter(|n| n.rect.contains(p));
        let area = |n: &AccessNode| n.rect.width() * n.rect.height();
        // What is on top, and then the smallest: a button rather than the group it is in.
        below.min_by(|a, b| b.layer.0.cmp(&a.layer.0).then(area(a).total_cmp(&area(b)))).cloned()
    });
    let mut lines = Vec::new();
    if let Some(n) = &node {
        lines.push(format!("{:?} {:?}", n.role, short(&n.name)));
        let r = n.rect;
        let (w, h) = (r.width(), r.height());
        lines.push(format!("{w:.1} \u{d7} {h:.1} at {:.1}, {:.1}", r.min.x, r.min.y));
        lines.push(format!("{:?} layer, id {:x}", n.layer.0, n.id.value()));
        if let Some(v) = &n.value {
            lines.push(format!("value {:?}", short(v)));
        }
        let states = [
            (n.toggled == Some(true), "on"),
            (n.selected == Some(true), "selected"),
            (n.expanded == Some(true), "open"),
            (n.disabled, "disabled"),
            (n.focusable, "takes the focus"),
            (ui.ctx.focus() == Some(n.id), "has the focus"),
        ];
        let states: Vec<_> = states.iter().filter(|s| s.0).map(|s| s.1).collect();
        if !states.is_empty() {
            lines.push(states.join(", "));
        }
    } else {
        lines.push("Nothing that is described".into());
    }
    let p = ui.ctx.performance;
    let gpu = p.gpu_ms.map_or("-".into(), |v| format!("{v:.1}"));
    lines.push(format!("code {:.1}, encoding {:.1}, card {gpu} ms", p.ui_ms, p.encode_ms));
    lines.push(format!("{} shapes, {} glass, {} passes", p.shapes, p.glass, p.passes));

    let style = TextStyle::new(11.5).monospace();
    let layout = ui.layout_text(&lines.join("\n"), &style, Some(340.0));
    let size = layout.size + vec2(20.0, 16.0);
    // It keeps out of the way: in the corner that the pointer is not in.
    let middle = screen.center();
    let left = pointer.is_some_and(|p| p.x > middle.x);
    let upper = pointer.is_some_and(|p| p.y > middle.y);
    let x = if left { screen.min.x + 12.0 } else { screen.max.x - 12.0 - size.x };
    let y = if upper { screen.min.y + 12.0 } else { screen.max.y - 12.0 - size.y };
    let place = rect(x, y, size.x, size.y);
    ui.layer(Order::Tooltip, Id::new("inspector"), screen, Surface::glass(1.0), |ui| {
        let mut painter = ui.painter();
        if let Some(n) = &node {
            let blue = Color::hex(0x1E9BFF);
            painter.fill(n.rect, Corners::Sharp, blue.alpha(0.16));
            painter.stroke(n.rect, Corners::Sharp, 1.5, blue);
        }
        let card: Rect = place;
        painter.fill(card, 8.0, Color::gray(0.09).alpha(0.94));
        painter.stroke(card, 8.0, 1.0, Color::WHITE.alpha(0.2));
        painter.text(card.min + vec2(10.0, 8.0), &layout, Color::gray(0.95));
    });
}

fn short(text: &str) -> String {
    let mut short: String = text.chars().take(40).collect();
    if short.len() < text.len() {
        short.push('\u{2026}');
    }
    short
}
