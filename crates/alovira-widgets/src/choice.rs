//! Switches, check boxes, radio buttons and segments.

mod segmented;
mod toggle;

use alovira_core::access::{AccessNode, AccessRequest, Role};
use alovira_core::input::Key;
use alovira_core::spring::Spring;
use alovira_core::{Corners, Id, Motion, Rect, Response, Sense, Ui, Vec2, vec2};

pub use self::segmented::Segmented;
pub use self::toggle::Toggle;
use crate::press::{Press, press, pressed_light};
use crate::thumb::Thumb;
use crate::util::{asked, glass, is_unseen, offer_hand, unmirrored, with, wrap_width};

/// Farthest movement of a press that still counts as a tap.
const TAP: f32 = 4.0;

/// How far the pointer moved sideways since the button went down.
fn pulled(ui: &Ui, r: &Response) -> f32 {
    r.pointer.map_or(0.0, |p| (p.x - ui.ctx.input.press_origin.x).abs())
}

/// Decides which of `count` options in a row is selected, where `before` was until now. A thumb that
/// is dragged and let go settles at the option that is `nearest` to it, and a tap chooses the one
/// that it is `on`. Both are told how far from the left that is. The arrow keys move the selection,
/// and a screen reader can ask for one.
pub(crate) fn choose(
    ui: &mut Ui,
    r: &mut Response,
    (before, count): (usize, usize),
    thumb: &mut Thumb,
    nearest: impl Fn(f32) -> usize,
    on: impl Fn(f32) -> usize,
) -> usize {
    let mut now = before;
    if r.released && !ui.ctx.input.canceled {
        if pulled(ui, r) > TAP {
            now = nearest(thumb.position());
        } else if let Some(p) = r.pointer.filter(|_| r.clicked) {
            now = on(p.x - r.rect.min.x);
        }
    }
    if r.focused {
        while ui.ctx.input.take_key(Key::Right) {
            now = (now + 1).min(count.saturating_sub(1));
        }
        while ui.ctx.input.take_key(Key::Left) {
            now = now.saturating_sub(1);
        }
    }
    let wanted = |i: &usize| asked(ui, r.id.with(*i), |q| *q == AccessRequest::Click).is_some();
    now = (0..count).find(wanted).unwrap_or(now);
    r.changed = now != before;
    if r.changed {
        thumb.hop();
    }
    now
}

/// Draws the place of a mark that has come in as far as `t`.
fn draw_well(ui: &mut Ui, id: Id, (well, corners): (Rect, Corners), p: &Press, t: f32) {
    let (accent, seen) = (ui.ctx.theme.accent, t.clamp(0.0, 1.0));
    if ui.surface.glass {
        let fill = ui.surface.strong_fill().lerp(accent, seen);
        ui.painter().fill(well, corners, fill);
    } else {
        let m = ui.ctx.theme.regular;
        let m = with(m, |new| {
            new.refraction = 8.0;
            new.depth = 7.0;
            new.shadow = 0.8 * m.shadow;
            new.shadow_radius = 6.0;
            new.shadow_offset = 2.0;
            new.dark_edge = 0.24;
            new.tint = accent.alpha(0.92 * seen);
        });
        let mut g = glass(well, corners, m);
        g.brightness = pressed_light(p.amount);
        g.glow = p.glow;
        ui.glass(id, g, true);
    }
}

/// Row of a check box or radio button. Draws the well and the label, and returns the place of
/// the well and how far its mark is visible.
fn marked(ui: &mut Ui, role: Role, label: &str, on: bool) -> (Response, Rect, f32) {
    const SIDE: f32 = 22.0;
    const GAP: f32 = 9.0;
    const LINE: f32 = 28.0;
    let radio = role == Role::Radio;
    let id = ui.name((if radio { "radio" } else { "check" }, label));
    let (style, wrap) = (ui.ctx.theme.body(), wrap_width(ui, SIDE + GAP));
    let layout = ui.layout_text(label, &style, wrap);
    let line = layout.lines.first().map_or(0.0, |l| l.rect.height());
    let size = vec2(SIDE + GAP + layout.size.x, LINE + layout.size.y - line);
    let r = ui.allocate_response(id, size, Sense::Click);
    ui.focusable(&r);
    if is_unseen(ui, &r) {
        // When it comes into sight, its mark is there already and does not move in.
        _ = ui.ctx.take::<Spring>(id.with("mark"));
        ui.describe(|| AccessNode::new(id, role, r.rect, label).toggled(on));
        return (r, r.rect, if on { 1.0 } else { 0.0 });
    }
    offer_hand(ui, &r);
    let on = if radio { on || r.clicked } else { on ^ r.clicked };
    let p = press(ui, &r, 0.8);
    let motion = if radio { Motion::new(0.34, 0.55) } else { Motion::new(0.32, 0.62) };
    let t = ui.ctx.animate(id.with("mark"), if on { 1.0 } else { 0.0 }, motion);

    // The mark stands beside the first line.
    let y = r.rect.min.y + LINE * 0.5;
    let center = vec2(r.rect.min.x + SIDE * 0.5, y);
    let well = Rect::from_center_size(center, Vec2::splat(SIDE * (1.0 + 0.12 * p.amount)));
    let corners = if radio {
        Corners::Capsule
    } else {
        ui.ctx.theme.corners(Corners::Smooth(7.0), well.size())
    };
    draw_well(ui, id, (well, corners), &p, t);
    let ink = ui.surface.text();
    let origin = vec2(r.rect.min.x + SIDE + GAP, y - line * 0.5);
    ui.painter().text(origin, &layout, ink);
    ui.focus_ring(id, well, corners);
    ui.describe(|| AccessNode::new(id, role, r.rect, label).toggled(on));
    (r, well, t)
}

/// Shows a box that is checked or not.
pub(crate) fn checkbox(ui: &mut Ui, label: &str, on: &mut bool) -> Response {
    let (mut r, well, t) = marked(ui, Role::CheckBox, label, *on);
    *on ^= r.clicked;
    r.changed = r.clicked;
    let q = (1.1 * t).clamp(0.0, 1.0);
    if q > 0.02 {
        let c = well.center();
        let [a, b, d] = [vec2(-5.0, 0.4), vec2(-1.5, 4.0), vec2(5.2, -4.0)];
        let [a, b, d] = [a, b, d].map(|p| c + unmirrored(ui.ctx, p));
        let ink = ui.ctx.theme.accent.contrasting();
        let mut painter = ui.painter();
        painter.line(a, a.lerp(b, (q / 0.4).min(1.0)), 2.3, ink);
        let second = ((q - 0.4) / 0.6).clamp(0.0, 1.0);
        if second > 0.0 {
            painter.line(b, b.lerp(d, second), 2.3, ink);
        }
    }
    r
}

/// Shows one choice of a group.
pub(crate) fn radio(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let (r, well, t) = marked(ui, Role::Radio, label, selected);
    let dot = Rect::from_center_size(well.center(), Vec2::splat((8.5 * t).max(0.0)));
    let ink = ui.ctx.theme.accent.contrasting();
    ui.painter().fill(dot, Corners::Capsule, ink.alpha(t.clamp(0.0, 1.0)));
    r
}
