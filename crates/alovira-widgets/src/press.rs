//! What a surface does while it is pressed: it swells, stretches towards the pointer and
//! lights up where it was touched.

use alovira_core::spring::{Spring, SpringVec2};
use alovira_core::{Glass, Motion, Rect, Response, Ui, Vec2, vec2};

use crate::util::{by_hand, catch_up};

/// Look of a pressed surface in this frame.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct Press {
    /// Where to draw the surface. Exactly the place of the widget while nothing moves.
    pub rect: Rect,
    /// Enlarges the content along with the surface.
    pub scale: f32,
    /// How far it is pressed, 0 to about 1.
    pub amount: f32,
    /// How far it is hovered, 0 to 1.
    pub hover: f32,
    /// Turns the highlights while it is pulled sideways, in radians.
    pub bend: f32,
    /// Light where the pointer pressed: its place and strength.
    pub glow: Option<(Vec2, f32)>,
}

/// How much light is added to glass that is pressed by an `amount`.
pub(crate) fn pressed_light(amount: f32) -> f32 {
    0.02 * amount.max(0.0)
}

impl Press {
    /// Makes glass react. Its shape has to be [`Press::rect`] already.
    pub fn apply(&self, glass: &mut Glass) {
        let a = self.amount.max(0.0);
        glass.brightness = pressed_light(a);
        glass.glow = self.glow;
        glass.highlight_angle = self.bend;
        glass.material.refraction *= 1.0 + 0.25 * a;
        glass.material.shadow *= 1.0 + 0.35 * a;
    }
}

/// Resistance of a band that is pulled by `d` and gives at most `limit`.
pub fn rubber(d: f32, limit: f32) -> f32 {
    if limit <= 0.0 {
        return 0.0;
    }
    d.signum() * limit * (1.0 - 1.0 / (0.55 * d.abs() / limit + 1.0))
}

#[derive(Clone, Copy, Default)]
struct State {
    amount: Spring,
    pull: SpringVec2,
    hover: Spring,
    glow: Spring,
    glow_at: Vec2,
}

/// Runs the reaction for a widget. `strength` goes from 0, no reaction, to 1.
pub fn press(ui: &mut Ui, r: &Response, strength: f32) -> Press {
    let id = r.id.with("press");
    let mut s: State = ui.ctx.get(id);
    if s.step(ui, r) {
        ui.ctx.request_repaint();
    }
    ui.ctx.set(id, s);
    s.look(r.rect, strength, ui.ctx.theme.reduce_motion)
}

impl State {
    /// Follows the pointer. Returns whether something still moves.
    fn step(&mut self, ui: &mut Ui, r: &Response) -> bool {
        let (rest, dt) = (r.rect, ui.ctx.dt());
        let pointer = r.pointer.unwrap_or(rest.center());

        let (target, motion) = match r.held {
            true if rest.contains(pointer) => (1.0, Motion::new(0.24, 0.78)),
            true => (0.55, Motion::new(0.24, 0.78)),
            false => (0.0, Motion::new(0.40, 0.80)),
        };
        let mut moving = self.amount.step(target, ui.ctx.motion(motion), dt);

        let limit = (0.42 * rest.height()).clamp(8.0, 18.0);
        let (pull, motion) = if r.held {
            let d = pointer - ui.ctx.input.press_origin;
            (
                vec2(rubber(d.x, limit), rubber(d.y, limit)),
                by_hand(&ui.ctx.theme, Motion::new(0.16, 0.62)),
            )
        } else {
            (Vec2::ZERO, ui.ctx.motion(Motion::new(0.42, 0.62)))
        };
        moving |= self.pull.step(pull, motion, dt);
        let hover = if r.hovered { 1.0 } else { 0.0 };
        moving |= self.hover.step(hover, ui.ctx.motion(Motion::SNAP), dt);

        let (light, response) = if r.held { (1.0, 0.16) } else { (0.0, 0.55) };
        if r.pressed || self.glow.value < 0.05 {
            self.glow_at = pointer - rest.center();
        } else if r.held {
            let at = rest.clamp(pointer) - rest.center();
            self.glow_at = self.glow_at.lerp(at, catch_up(dt, 0.058));
        }
        self.glow.step(light, Motion::new(response, 1.0), dt) | moving
    }

    /// The look of a surface that is at `rest` there. A `calm` one only lights up.
    fn look(&self, rest: Rect, strength: f32, calm: bool) -> Press {
        let m = if calm { 0.0 } else { strength };
        let grow = (0.16 * rest.height()).min(7.0) * self.amount.value * m;
        let p = self.pull.value() * m;
        let (mut rect, mut scale) = (rest, 1.0);
        if grow != 0.0 || p != Vec2::ZERO {
            let (x, y) = (p.x.abs(), p.y.abs());
            let stretch = vec2(0.55 * x - 0.22 * y, 0.55 * y - 0.22 * x);
            scale += 0.45 * grow.max(0.0) / rest.height().max(1.0);
            let size = (rest.size() + Vec2::splat(grow) + stretch).max(Vec2::splat(4.0));
            rect = Rect::from_center_size(rest.center() + p * 0.5, size);
        }
        let glow = (self.glow.value > 0.003 && strength > 0.0).then(|| {
            let k = rect.width() / rest.width().max(1.0);
            (rect.center() + self.glow_at * k, self.glow.value.clamp(0.0, 1.0))
        });
        let (amount, hover) = (self.amount.value, self.hover.value);
        Press { rect, scale, amount, hover, bend: 0.018 * p.x, glow }
    }
}

/// The brighter of two lights.
pub(crate) fn brighter(a: Option<(Vec2, f32)>, b: Option<(Vec2, f32)>) -> Option<(Vec2, f32)> {
    match (a, b) {
        (Some(x), Some(y)) => Some(if y.1 > x.1 { y } else { x }),
        (a, b) => a.or(b),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_band_never_gives_more_than_its_limit() {
        for d in (-10_000..100_000).step_by(37) {
            let v = rubber(d as f32, 18.0);
            assert!(v.abs() <= 18.0 && v * d as f32 >= 0.0, "{d} gave {v}");
        }
    }
}
