//! Small helpers shared by the widgets.

use std::borrow::Cow;

use alovira_core::input::Key;
use alovira_core::spring::Spring;
use alovira_core::{
    Color, Context, Corners, Glass, Id, Material, Motion, Outline, Painter, Rect, Response,
    TextStyle, Theme, Ui, Vec2, Weight, vec2,
};

/// Text of a widget: `"text"`, a `String` or a `&String`.
pub type Text<'a> = Cow<'a, str>;

/// A number that follows a target from a given start, with the exact motion it is given.
pub(crate) fn follow(
    ctx: &mut Context,
    id: Id,
    start: f32,
    target: f32,
    motion: Motion,
    precision: f32,
) -> f32 {
    let mut s = ctx.try_get::<Spring>(id).unwrap_or(Spring::new(start));
    if s.step_within(target, motion, ctx.dt(), precision) {
        ctx.request_repaint();
    }
    ctx.set(id, s);
    s.value
}

/// Follows 1 while `on` and 0 otherwise, fast and without overshoot.
pub(crate) fn fade(ctx: &mut Context, id: Id, on: bool) -> f32 {
    let target = if on { 1.0 } else { 0.0 };
    let motion = ctx.motion(Motion::SNAP);
    follow(ctx, id, target, target, motion, Spring::PRECISION).clamp(0.0, 1.0)
}

/// Whether Enter or Space was pressed on a widget that is dragged, which does not get them as a
/// click.
pub(crate) fn entered(ui: &mut Ui, r: &Response) -> bool {
    let keys = &[Key::Enter, Key::Space];
    ui.ctx.shows_focus(r.id) && r.focused && keys.iter().any(|k| ui.ctx.input.take_key(*k))
}

/// The motion of what the user holds. The speed of the theme would let it fall behind the pointer.
pub(crate) fn by_hand(theme: &Theme, m: Motion) -> Motion {
    if theme.reduce_motion { m.calm() } else { m }
}

pub(crate) fn smoothstep(from: f32, to: f32, v: f32) -> f32 {
    let t = ((v - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub(crate) fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub(crate) fn glass(r: Rect, corners: impl Into<Corners>, material: Material) -> Glass {
    Glass::new(Outline::new(r, corners), material)
}

pub(crate) fn medium(size: f32) -> TextStyle {
    TextStyle::new(size).weight(Weight::Medium)
}

/// The arrow of something that opens. It points down when `turned` is one.
pub(crate) fn turning_arrow(painter: &mut Painter<'_>, center: Vec2, turned: f32, color: Color) {
    let (sin, cos) = (turned * std::f32::consts::TAU * 0.25).sin_cos();
    let turn = |v: Vec2| center + vec2(v.x * cos - v.y * sin, v.x * sin + v.y * cos);
    for end in [vec2(-2.0, -4.0), vec2(-2.0, 4.0)] {
        painter.line(turn(end), turn(vec2(2.0, 0.0)), 1.8, color);
    }
}

pub(crate) fn semibold(size: f32) -> TextStyle {
    TextStyle::new(size).weight(Weight::Semibold)
}

/// Grows or shrinks a rectangle around a point.
pub(crate) fn scale_about(r: Rect, center: Vec2, k: f32) -> Rect {
    Rect::from_center_size(center + (r.center() - center) * k, r.size() * k)
}

/// Moves a rectangle into another one. The left and top edges win when it is too large.
pub(crate) fn keep_inside(r: Rect, area: Rect) -> Rect {
    let min = r.min.min(area.max - r.size()).max(area.min);
    Rect::from_min_size(min, r.size())
}
