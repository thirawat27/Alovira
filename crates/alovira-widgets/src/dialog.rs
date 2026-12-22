//! Panels that cover the window: dialogs and sheets.

use std::hash::Hash;

use alovira_core::spring::Spring;
use alovira_core::{
    Align, Color, Corners, Cursor, Id, Insets, Motion, Order, Rect, Sense, TextStyle, Ui, Vec2,
    vec2,
};

use crate::button::Button;
use crate::press::rubber;
use crate::scroll::fitted;
use crate::util::{follow, glass, mix, on_glass, scale_about, semibold, smoothstep};

/// Distance from the edge of the window.
const MARGIN: f32 = 14.0;

/// Shows a panel in the middle of the window that has to be dealt with first. Returns what
/// the content returned while it is visible.
pub(crate) fn modal<R>(
    ui: &mut Ui,
    key: impl Hash,
    open: &mut bool,
    width: f32,
    content: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    const CORNERS: f32 = 30.0;
    const PADDING: f32 = 20.0;
    if ui.ctx.is_hidden() {
        return None;
    }
    let id = Id::new(("modal", Id::new(key)));
    let (goal, motion) =
        if *open { (1.0, Motion::new(0.42, 0.72)) } else { (0.0, Motion::new(0.28, 1.0)) };
    let motion = ui.ctx.motion(motion);
    let t = follow(ui.ctx, id, 0.0, goal, motion, Spring::PRECISION);
    if !*open && t < 0.004 {
        return None;
    }
    let k = t.clamp(0.0, 1.0);
    let seen = smoothstep(0.35, 1.0, k);
    let screen = ui.ctx.screen();
    let height_id = id.with("height");
    let height: f32 = ui.ctx.try_get(height_id).unwrap_or(80.0);
    let most = screen.shrink(MARGIN).size().max(Vec2::splat(3.0 * PADDING));
    let place = Rect::from_center_size(screen.center(), vec2(width, height).min(most));
    let place = place.snap(ui.ctx.pixels_per_point());
    let surface = on_glass(&ui.ctx.theme);
    let usable = *open;
    let result = ui.layer(Order::Dialog, id, screen, surface, |ui| {
        ui.interact(id.with("dim"), screen, Sense::Click);
        if usable {
            ui.ctx.hold_focus();
        }
        ui.painter().fill(screen.expand(64.0), Corners::Sharp, Color::BLACK.alpha(0.28 * k));
        let panel = scale_about(place, screen.center(), mix(1.16, 1.0, t));
        let mut m = ui.ctx.theme.thick;
        m.blur *= 1.4;
        let corners = ui.ctx.theme.corners(CORNERS, panel.size());
        let mut g = glass(panel, corners, m);
        let corners = corners.concentric(2.0);
        g.presence = k;
        ui.surface = ui.glass(id, g, false);
        let area = (place.shrink(PADDING), PADDING);
        let content = |ui: &mut Ui| fitted(ui, id.with("content"), place, area, content);
        let (inner, new) = ui.faded(seen, |ui| ui.enabled(usable, content));
        ui.painter().blur(panel.shrink(2.0), corners, 10.0 * (1.0 - seen), k);
        if (new - height).abs() > 0.5 {
            ui.ctx.set(height_id, new);
            ui.ctx.request_relayout();
        }
        if *open && ui.ctx.take_escape() {
            *open = false;
            ui.ctx.request_repaint();
        }
        inner
    });
    Some(result.inner)
}

/// Shows a question with buttons. Returns the button that was clicked.
pub(crate) fn alert(
    ui: &mut Ui,
    open: &mut bool,
    title: &str,
    message: &str,
    buttons: &[&str],
) -> Option<usize> {
    const GAP: f32 = 10.0;
    let clicked = modal(ui, ("alert", title), open, 300.0, |ui| {
        ui.align = Align::Center;
        let s = ui.surface;
        ui.text(title, &semibold(17.0), s.text());
        let body = TextStyle::new(ui.ctx.theme.body_size);
        centered_text(ui, message, &body, s.secondary());
        ui.space(8.0);
        ui.spacing = GAP;
        let n = buttons.len().max(1) as f32;
        let whole = ui.available_width();
        let share = (whole - GAP * (n - 1.0)) / n;
        // Long answers go below each other, where all of their words can be read.
        let long = |b: &&str| ui.layout_text(b, &semibold(14.0), None).size.x + 24.0 > share;
        let stacked = buttons.iter().any(long);
        let width = if stacked { whole } else { share };
        let mut clicked = None;
        let mut answers = |ui: &mut Ui| {
            for (i, label) in buttons.iter().enumerate() {
                let b = Button::new(*label).width(width).id(i);
                let b = if i + 1 == buttons.len() { b.prominent() } else { b };
                if ui.add(b).clicked {
                    clicked = Some(i);
                }
            }
        };
        if stacked {
            answers(ui)
        } else {
            ui.row(answers).inner
        }
        clicked
    });
    let clicked = clicked.flatten()?;
    *open = false;
    Some(clicked)
}

/// Text whose lines are all in the middle.
fn centered_text(ui: &mut Ui, text: &str, style: &TextStyle, color: Color) {
    let layout = ui.layout_text(text, style, Some(ui.available_width().max(10.0)));
    let r = ui.allocate(vec2(ui.available_width(), layout.size.y));
    for line in &layout.lines {
        let part = ui.layout_text(text[line.start..line.end].trim_end(), style, None);
        let at = vec2(r.center().x - part.size.x * 0.5, r.min.y + line.rect.min.y);
        ui.painter().text(at, &part, color);
    }
    let id = ui.name(text);
    ui.describe(|| alovira_core::AccessNode::new(id, alovira_core::access::Role::Label, r, text));
}

/// Lets the user pull a sheet down by its upper edge, which closes it after a part of its height.
/// Returns whether it is held.
fn pull_down(ui: &mut Ui, id: Id, body: Rect, height: f32, open: &mut bool) -> bool {
    let pull_id = id.with("pull");
    let strip = Rect::from_min_size(body.min, vec2(body.width(), 34.0));
    let grip = ui.interact(id.with("grip"), strip, Sense::Drag);
    if grip.hovered || grip.held {
        ui.ctx.set_cursor(Cursor::Grab);
    }
    let mut pull: f32 = ui.ctx.get(pull_id);
    if grip.held {
        let d = grip.pointer.map_or(0.0, |p| p.y - ui.ctx.input.press_origin.y);
        pull = if d < 0.0 { rubber(d, 24.0) } else { d };
    }
    if grip.released && pull > 0.28 * height && !ui.ctx.input.canceled {
        *open = false;
    }
    if !grip.held {
        pull = 0.0;
    }
    ui.ctx.set(pull_id, pull);
    ui.ctx.set(pull_id, grip.held);
    if grip.held || grip.released {
        ui.ctx.request_repaint();
    }
    grip.held
}

/// Shows a panel that rises from the bottom of the window. It can be pulled down to close it.
pub(crate) fn sheet<R>(
    ui: &mut Ui,
    key: impl Hash,
    open: &mut bool,
    size: Vec2,
    content: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    const CORNERS: f32 = 34.0;
    const PADDING: Insets = Insets { left: 24.0, top: 34.0, right: 24.0, bottom: 20.0 };
    /// Height of the part with the mark that it is held by. Nothing scrolls into it.
    const HANDLE: f32 = 22.0;
    if ui.ctx.is_hidden() {
        return None;
    }
    let screen = ui.ctx.screen();
    let size = size.min(screen.shrink(MARGIN).size()).max(Vec2::splat(80.0));
    let id = Id::new(("sheet", Id::new(key)));
    let pull_id = id.with("pull");
    let (pull, dragging): (f32, bool) = (ui.ctx.get(pull_id), ui.ctx.get(pull_id));
    let travel = size.y + 40.0;
    let motion =
        if dragging { Motion::new(0.08, 1.0) } else { ui.ctx.motion(Motion::new(0.42, 0.82)) };
    let goal = if *open { pull / travel } else { 1.0 };
    let y = follow(ui.ctx, id, 1.0, goal, motion, 0.0005);
    if !*open && y > 0.998 {
        // It may have been held until it was gone.
        ui.ctx.take::<f32>(pull_id);
        ui.ctx.take::<bool>(pull_id);
        return None;
    }
    let k = (1.0 - y).clamp(0.0, 1.0);
    let top = screen.max.y - size.y - MARGIN + y * travel;
    let place = Rect::from_min_size(vec2(screen.center().x - size.x * 0.5, top), size);
    // Pulled up, it stretches instead of leaving the edge.
    let body =
        Rect::from_min_max(place.min, vec2(place.max.x, place.max.y - (y * travel).min(0.0)));
    let surface = on_glass(&ui.ctx.theme);
    let usable = *open;
    let result = ui.layer(Order::Dialog, id, screen, surface, |ui| {
        let dim = ui.interact(id.with("dim"), screen, Sense::Click);
        if usable {
            ui.ctx.hold_focus();
        }
        ui.painter().fill(screen.expand(64.0), Corners::Sharp, Color::BLACK.alpha(0.22 * k));
        ui.interact(id.with("body"), body, Sense::Hover);
        let held = pull_down(ui, id, body, size.y, open);
        if dim.clicked {
            *open = false;
        }
        let corners = ui.ctx.theme.corners(CORNERS, body.size());
        let mut g = glass(body, corners, ui.ctx.theme.thick);
        let corners = corners.concentric(2.0);
        g.presence = k.max(0.4);
        ui.surface = ui.glass(id, g, false);
        let mark =
            Rect::from_center_size(vec2(body.center().x, body.min.y + 12.0), vec2(40.0, 5.0));
        let ink = ui.surface.tertiary();
        ui.painter().fill(mark, Corners::Capsule, ink);
        let panel = place.inset(Insets { top: HANDLE, ..Insets::default() });
        let area = (place.inset(PADDING), PADDING.bottom);
        let content = |ui: &mut Ui| fitted(ui, id.with("content"), panel, area, content).0;
        let inner = ui.clipped(body, |ui| ui.reachable(usable, content));
        if !held {
            let soft = 10.0 * (1.0 - smoothstep(0.5, 1.0, k));
            ui.painter().blur(body.shrink(2.0), corners, soft, k);
        }
        if usable && ui.ctx.take_escape() {
            *open = false;
        }
        inner
    });
    if usable && !*open {
        ui.ctx.request_repaint();
    }
    Some(result.inner)
}
