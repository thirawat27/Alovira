//! A round button that comes apart into several.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    Color, Glass, Icon, Id, Motion, Outline, Part, Rect, Response, Sense, Spring, Ui, Vec2, vec2,
};

use crate::press::{brighter, press, pressed_light};
use crate::util::{follow, offer_hand, smoothstep};

/// How far the pieces of a split button reach out to each other.
pub(super) fn fuse(lead: f32, tail: f32) -> f32 {
    22.0 * smoothstep(0.0, 0.25, lead) * (1.0 - smoothstep(0.55, 0.96, tail))
}

/// One of the drops that a split button lets go.
struct Drop {
    /// How far it is on its way, which may go a little too far, and the same between 0 and 1.
    t: f32,
    c: f32,
    hovered: bool,
    press: crate::Press,
}

impl Drop {
    /// Moves a drop to where it belongs. `place` tells where that is on the way. Returns whether
    /// it was clicked too.
    fn show(
        ui: &mut Ui,
        (id, index): (Id, usize),
        icon: Icon,
        open: bool,
        place: impl Fn(f32, f32) -> Rect,
    ) -> (Self, bool) {
        let target = if open { 1.0 } else { 0.0 };
        let motion = ui.ctx.motion(Motion::new(0.40 + 0.055 * index as f32, 0.72));
        let id = id.with(index);
        let t = follow(ui.ctx, id, 0.0, target, motion, Spring::PRECISION);
        let c = t.clamp(0.0, 1.0);
        let r = if open {
            let r = ui.interact(id, place(t, c), Sense::Click);
            ui.focusable(&r);
            ui.describe(|| AccessNode::new(id, Role::Button, r.rect, icon.label()));
            r
        } else {
            Response::idle(id, place(t, c))
        };
        offer_hand(ui, &r);
        (Self { t, c, hovered: r.hovered, press: press(ui, &r, target) }, r.clicked)
    }
}

/// The icon of a split button. A plus turns into a cross.
fn draw_split_icon(ui: &mut Ui, icon: Icon, p: &crate::Press, turn: f32, ink: Color) {
    let center = p.rect.center();
    let mut painter = ui.painter();
    if icon == Icon::Plus {
        let (s, c) = (turn * std::f32::consts::FRAC_PI_4).sin_cos();
        for arm in [vec2(c, s), vec2(-s, c)] {
            let arm = arm * (8.5 * p.scale);
            painter.line(center - arm, center + arm, 2.4, ink);
        }
    } else {
        painter.icon(center, 22.0 * p.scale, icon, ink);
    }
}

/// Draws the button and its drops, which melt into each other. Returns the color for what is on it.
fn draw_glass(
    ui: &mut Ui,
    id: Id,
    p: &crate::Press,
    drops: &[Drop],
    items: &[(Icon, Color)],
) -> Color {
    let lead = drops.iter().fold(0.0f32, |a, d| a.max(d.c));
    let tail = drops.iter().fold(1.0f32, |a, d| a.min(d.c));
    let mut shapes =
        vec![(Outline::new(p.rect, ui.ctx.theme.pill(p.rect.size())), Color::TRANSPARENT)];
    let mut glow = p.glow;
    // Without glass nothing melts, and drops in the button would be seen in it.
    let flat = ui.ctx.theme.is_flat();
    for (d, (_, color)) in drops.iter().zip(items).filter(|d| !flat || d.0.t > 0.02) {
        shapes.push((
            Outline::new(d.press.rect, ui.ctx.theme.pill(d.press.rect.size())),
            color.alpha(0.62 * d.c),
        ));
        glow = brighter(glow, d.press.glow);
    }
    let mut g = Glass::group(shapes, ui.ctx.theme.material_of(Part::Button));
    g.fuse = fuse(lead, tail);
    g.brightness = pressed_light(p.amount);
    g.glow = glow;
    ui.glass(id, g, true).text()
}

fn draw_icons(ui: &mut Ui, drops: &[Drop], items: &[(Icon, Color)]) {
    let mut painter = ui.painter();
    for (d, (icon, color)) in drops.iter().zip(items) {
        let q = ((d.t - 0.35) / 0.5).clamp(0.0, 1.0);
        let size = 22.0 * d.press.scale * (0.6 + 0.4 * q);
        painter.icon(d.press.rect.center(), size, *icon, color.contrasting().alpha(q));
    }
}

/// Shows a round button that splits into colored drops. Returns the drop that was clicked.
pub(crate) fn split_button(ui: &mut Ui, icon: Icon, items: &[(Icon, Color)]) -> Option<usize> {
    const SIZE: f32 = 52.0;
    const PITCH: f32 = 64.0;
    let id = ui.name(("split", icon));
    let place = ui.allocate(vec2(SIZE + PITCH * items.len() as f32, SIZE));
    let place = Rect::from_min_size(place.min, Vec2::splat(SIZE));
    let mut open: bool = ui.ctx.get(id);
    let was_open = open;
    let mut clicked = None;

    let mut drops = Vec::with_capacity(items.len());
    for (i, (icon, _)) in items.iter().enumerate() {
        let center = |t: f32| place.center() + vec2(PITCH * (i + 1) as f32 * t, 0.0);
        let (drop, hit) = Drop::show(ui, (id, i), *icon, was_open, |t, c| {
            Rect::from_center_size(center(t), Vec2::splat(SIZE * (0.45 + 0.55 * c)))
        });
        if hit {
            clicked = Some(i);
            open = false;
        }
        drops.push(drop);
    }
    let main = ui.interact(id, place, Sense::Click);
    ui.focusable(&main);
    ui.describe(|| AccessNode::new(id, Role::Button, place, icon.label()).expanded(was_open));
    offer_hand(ui, &main);
    open ^= main.clicked;
    if was_open {
        let over = main.hovered || drops.iter().any(|d| d.hovered);
        open &= !(ui.ctx.input.pressed && !over || ui.ctx.take_escape());
    }
    ui.ctx.set(id, open);
    let p = press(ui, &main, 1.0);

    let ink = draw_glass(ui, id, &p, &drops, items);

    let turn = ui.ctx.animate(id.with("turn"), if open { 1.0 } else { 0.0 }, Motion::BOUNCY);
    draw_split_icon(ui, icon, &p, turn, ink);
    draw_icons(ui, &drops, items);
    ui.focus_ring(id, p.rect, ui.ctx.theme.pill(p.rect.size()));
    if was_open {
        for (i, d) in drops.iter().enumerate() {
            ui.focus_ring(id.with(i), d.press.rect, ui.ctx.theme.pill(d.press.rect.size()));
        }
    }
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_only_pull_while_they_part() {
        assert_eq!(fuse(0.0, 0.0), 0.0);
        assert!(fuse(0.6, 0.3) > 10.0);
        assert_eq!(fuse(1.0, 1.0), 0.0);
    }
}
