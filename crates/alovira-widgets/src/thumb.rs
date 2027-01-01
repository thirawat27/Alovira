//! The thumb of sliders, switches, segments and tabs.
//!
//! At rest it is a small opaque knob. While it is held it lifts into a clear lens, and while
//! it speeds up or slows down it deforms like a drop. The deformation comes from the
//! acceleration, so a thumb at constant speed has its normal shape.

use alovira_core::spring::Spring;
use alovira_core::{
    Color, Context, Glass, Id, Motion, Rect, Response, Shadow, Theme, Ui, Vec2, vec2,
};

use crate::press::rubber;
use crate::util::{by_hand, glass, mix, with};

/// How a thumb deforms.
#[derive(Clone, Copy)]
pub(crate) struct Flex {
    chase: Motion,
    /// Largest change of the height.
    amount: f32,
    /// Acceleration, in 1000 points per second squared, that reaches most of it.
    at: f32,
    /// Motion back to the resting size.
    settle: Motion,
}

impl Flex {
    /// The selection of a tab bar.
    pub const BLOB: Self = Self {
        chase: Motion::new(0.42, 0.90),
        amount: 0.16,
        at: 2.3,
        settle: Motion::new(0.20, 0.95),
    };

    /// Thumbs, which are stiffer the larger they are.
    pub fn thumb(rest_height: f32) -> Self {
        Self {
            chase: Motion::new(0.628, 0.5),
            amount: 0.159,
            at: 2.4 * (rest_height / 24.0).clamp(1.0, 3.0),
            settle: Motion::new(0.36, 0.76),
        }
    }

    /// Adjusts it from rigid (0) to very liquid (1). 0.5 changes nothing.
    pub fn liquid(mut self, liquidity: f32) -> Self {
        if liquidity <= 0.5 {
            let t = (liquidity / 0.5).max(0.0);
            self.amount *= t;
            self.chase.response = mix(0.25, self.chase.response, t);
            self.chase.damping = mix(1.0, self.chase.damping, t);
        } else {
            let t = ((liquidity - 0.5) / 0.5).min(1.0);
            self.amount *= 1.0 + 0.6 * t;
            self.chase.response *= 1.0 + 1.4 * t;
            self.chase.damping *= 1.0 - 0.35 * t;
        }
        self
    }
}

/// Where a thumb should go in this frame.
pub(crate) struct Goal {
    /// Center along the track.
    pub target: f32,
    pub follow: Motion,
    pub raised: bool,
    pub rest: Vec2,
    pub lifted: Vec2,
    pub flex: Flex,
}

/// Motion of a thumb. Positions are relative to the widget, so moving the widget never moves
/// the thumb in it.
#[derive(Clone, Copy)]
pub(crate) struct Thumb {
    position: Spring,
    target: f32,
    lift: Spring,
    chase: Spring,
    pub size: Vec2,
    /// Size without the deformation.
    pub base: Vec2,
    /// Turns the highlights, in radians.
    pub angle: f32,
    pub resting: bool,
    grab: f32,
}

impl Thumb {
    /// From this lift on it stays up until it has arrived.
    const FLIES: f32 = 0.3;

    pub fn new(position: f32) -> Self {
        Self {
            position: Spring::new(position),
            target: position,
            lift: Spring::new(0.0),
            chase: Spring::new(0.0),
            size: Vec2::ZERO,
            base: Vec2::ZERO,
            angle: 0.0,
            resting: true,
            grab: 0.0,
        }
    }

    pub fn load(ctx: &mut Context, id: Id, position: f32) -> Self {
        ctx.try_get(id.with("thumb")).unwrap_or(Self::new(position))
    }

    /// Lets it begin where it belongs the next time, without moving there.
    pub fn forget(ctx: &mut Context, id: Id) {
        _ = ctx.take::<Self>(id.with("thumb"));
    }

    pub fn save(self, ctx: &mut Context, id: Id) {
        if !self.resting {
            ctx.request_repaint();
        }
        ctx.set(id.with("thumb"), self);
    }

    /// Center along the track.
    pub fn position(&self) -> f32 {
        self.position.value
    }

    /// Distance from the center at which it was grabbed.
    pub fn grab(&self) -> f32 {
        self.grab
    }

    /// 0 at rest, 1 when it is a lens.
    pub fn lift(&self) -> f32 {
        self.lift.value
    }

    /// Lets the thumb travel as a lens when the value changes without a drag.
    pub fn hop(&mut self) {
        if self.lift.value < Self::FLIES {
            self.lift.value = Self::FLIES + 0.01;
        }
    }

    /// Moves along when the target shifts a little, without getting faster. Otherwise a thumb
    /// that shows the progress of something would never rest, and the window would draw all
    /// the time.
    pub fn nudge(&mut self, target: f32) {
        let shift = target - self.target;
        if shift.abs() <= 3.0 {
            self.position.value += shift;
        }
    }

    /// Where a drag wants the thumb. `left` is the origin of the positions, `ends` the first
    /// and last position. Past them it gives up to `limit`.
    pub fn drag(&mut self, r: &Response, left: f32, ends: (f32, f32), limit: f32) -> Option<f32> {
        let x = r.pointer?.x - left;
        if r.pressed {
            let offset = x - self.position.value;
            self.grab = if offset.abs() <= 2.5 * limit { offset } else { 0.0 };
        }
        if !r.held {
            return None;
        }
        let x = x - self.grab;
        let inside = x.clamp(ends.0, ends.1.max(ends.0));
        Some(inside + rubber(x - inside, limit))
    }

    pub fn step(&mut self, g: &Goal, theme: &Theme, dt: f32) {
        self.target = g.target;
        // Without glass there is no lens that could grow, and nothing that flows.
        let flat = theme.is_flat();
        let calm = theme.reduce_motion || flat;
        let lifted = if flat { g.rest * 1.08 } else { g.lifted };
        let follow = if g.raised { by_hand(theme, g.follow) } else { theme.motion(g.follow) };
        let mut moving = self.position.step_within(g.target, follow, dt, 0.01);
        let far = (self.position.value - g.target).abs() > 0.18 * g.rest.x;
        let up = g.raised || (far && self.lift.value > Self::FLIES);
        let (target, tuning) =
            if up { (1.0, Motion::new(0.27, 0.72)) } else { (0.0, g.flex.settle) };
        moving |= self.lift.step(target, theme.motion(tuning), dt);

        self.base = g.rest.lerp(lifted, self.lift.value.max(0.0));
        // Motion left that would change the size by less than a hundredth of a point.
        let c = g.flex.chase;
        let smallest = 10.0 * g.flex.at / (g.flex.amount.max(1e-3) * g.lifted.x.max(1.0));
        let precision = smallest * c.response / (std::f32::consts::TAU * c.damping.max(0.1));
        moving |= self.chase.step_within(self.position.velocity, c, dt, precision);
        let amount = if calm { 0.0 } else { g.flex.amount };
        let s = amount * (self.chase.velocity / 1000.0 / g.flex.at).tanh();
        let w = 1.0 + s * (0.2 + 0.8 * self.lift.value.clamp(0.0, 1.0));
        self.size = vec2(self.base.x * w, self.base.y / w);
        self.angle = (self.position.velocity / 1800.0).clamp(-0.35, 0.35);
        self.resting = !moving && !g.raised;
    }

    /// Where to draw it. `left` is the origin of the positions.
    pub fn rect(&self, left: f32, y: f32, pixels_per_point: f32) -> Rect {
        let r = Rect::from_center_size(vec2(left + self.position.value, y), self.size);
        if self.resting { r.snap(pixels_per_point) } else { r }
    }
}

/// Glass of a thumb: a knob of a color that turns into a lens as it lifts. `k` is the size
/// of the widget compared to the usual one.
pub(crate) fn thumb_glass(ui: &Ui, t: &Thumb, r: Rect, k: f32, knob: Color) -> Glass {
    let theme = &ui.ctx.theme;
    if theme.is_flat() {
        let m = with(theme.regular, |m| {
            m.tint = knob;
            // The light on one side would shine over the track.
            if m.finish.shadows[1] != Shadow::NONE {
                m.finish.shadows[0] = Shadow::NONE;
            }
            // A knob throws no shadow as large as that of a button.
            for shadow in &mut m.finish.shadows {
                (shadow.offset, shadow.radius) = (shadow.offset * 0.5, shadow.radius * 0.5);
            }
        });
        let mut g = glass(r, theme.pill(r.size()), m);
        g.darkness = ui.surface.darkness;
        return g;
    }
    let base = theme.lens.scaled(k);
    let veil = 0.75 * theme.extra_tint();
    let lens = with(base, |m| {
        m.light_range = (mix(base.light_range.0, 0.62, veil), base.light_range.1);
        m.dark_range = (mix(base.dark_range.0, 0.30, veil), base.dark_range.1);
        m.refraction = base.refraction * (1.0 - 0.35 * veil);
        m.dispersion = base.dispersion * (1.0 - 0.6 * veil);
    });
    let rest = with(base, |m| {
        m.refraction = 0.0;
        m.outer_refraction = 0.0;
        m.dispersion = 0.0;
        m.inner_glow = 0.0;
        m.inner_shadow = 0.0;
        m.dark_edge = 0.0;
        m.light_spill = 0.0;
        m.blur = 9.0;
        m.rim = 1.0;
        m.rim_base = 0.3;
        m.rim_width = 0.6 * k.max(1.0).sqrt();
        m.shadow = 0.15;
        m.shadow_radius = 9.0 * k;
        m.shadow_offset = 2.5 * k;
        m.shadow_tint = 0.0;
    });
    let lift = t.lift().clamp(0.0, 1.0);
    let mut m = rest.lerp(lens, lift);
    m.blur = mix(9.0, lens.blur, (1.1 * lift).min(1.0));
    m.tint = knob.alpha((1.0 - 1.35 * lift).max(0.0).powf(1.2) * knob.a);
    m.tint_follow = 0.0;
    let mut g = glass(r, alovira_core::Corners::Capsule, m);
    g.darkness = theme.content().darkness;
    g.highlight_angle = t.angle;
    g
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn goal(target: f32, raised: bool) -> Goal {
        Goal {
            target,
            raised,
            follow: Motion::new(0.085, 0.95),
            rest: vec2(37.0, 24.0),
            lifted: vec2(50.0, 34.0),
            flex: Flex::thumb(24.0),
        }
    }

    #[test]
    fn a_held_thumb_stays_with_the_pointer_in_a_slow_window() {
        let goal = |target, raised| Goal {
            target,
            follow: Motion::new(0.14, 0.9),
            raised,
            rest: vec2(36.0, 23.0),
            lifted: vec2(52.0, 35.0),
            flex: Flex::thumb(23.0),
        };
        let slow = with(Theme::default(), |t| t.motion_speed = 0.2);
        let after = |theme: &Theme, raised| {
            let mut t = Thumb::new(0.0);
            (0..5).for_each(|_| t.step(&goal(100.0, raised), theme, 1.0 / 60.0));
            t.position()
        };
        assert_eq!(after(&slow, true), after(&Theme::default(), true));
        assert!(after(&slow, false) < 0.5 * after(&Theme::default(), false));
    }

    #[test]
    fn a_lifted_thumb_keeps_its_area_and_bounds() {
        let mut t = Thumb::new(200.0);
        let (mut widest, mut narrowest) = (0.0f32, 1e9f32);
        for i in 0..240 {
            let x = 200.0 + 120.0 * (6.0 * i as f32 * DT).sin();
            t.step(&goal(x, true), &Theme::default(), DT);
            if i > 60 {
                let area = t.size.x * t.size.y;
                assert!((area / (50.0 * 34.0) - 1.0).abs() < 0.02, "area {area}");
                widest = widest.max(t.size.x);
                narrowest = narrowest.min(t.size.x);
            }
        }
        assert!(widest > 52.0 && widest < 50.0 * 1.17, "widest {widest}");
        assert!(narrowest < 48.0 && narrowest > 50.0 * 0.83, "narrowest {narrowest}");
    }

    #[test]
    fn the_blob_stretches_and_settles_without_a_wobble() {
        let mut t = Thumb::new(200.0);
        let lifted = vec2(116.0, 82.0);
        let mut g = Goal {
            follow: Motion::new(0.14, 0.88),
            rest: vec2(86.0, 54.0),
            lifted,
            flex: Flex::BLOB,
            ..goal(200.0, true)
        };
        let (mut widest, mut narrowest) = (0.0f32, 1e9f32);
        for i in 0..120 {
            g.target = 200.0 + 150.0 * (6.0 * i as f32 * DT).sin();
            t.step(&g, &Theme::default(), DT);
            if i > 40 {
                let area = t.size.x * t.size.y;
                assert!((area / (lifted.x * lifted.y) - 1.0).abs() < 0.02);
                widest = widest.max(t.size.x);
                narrowest = narrowest.min(t.size.x);
                assert!(t.size.x < 1.25 * lifted.x && t.size.y > 0.8 * lifted.y);
            }
        }
        assert!(widest - narrowest > 10.0, "{narrowest} to {widest}");
        let off = |t: &Thumb| (t.size - lifted).abs();
        let settled = (0..24).any(|_| {
            t.step(&g, &Theme::default(), DT);
            off(&t).x.max(off(&t).y) < 1.0
        });
        assert!(settled, "still off by {:?}", off(&t));
    }

    #[test]
    fn a_rigid_thumb_does_not_deform() {
        let mut t = Thumb::new(0.0);
        let g = Goal { flex: Flex::thumb(24.0).liquid(0.0), ..goal(300.0, true) };
        for i in 0..60 {
            t.step(&g, &Theme::default(), DT);
            assert_eq!(t.size, t.base, "frame {i}");
        }
    }
}
