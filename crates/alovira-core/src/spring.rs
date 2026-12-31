//! Spring motion that can be interrupted at any time.
//!
//! Springs are solved exactly rather than stepped, so a motion looks the same at every frame
//! rate and never becomes unstable after a long frame.

use crate::geometry::{Rect, Vec2, vec2};

/// How a spring moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    /// Seconds of one swing without damping. Smaller is faster.
    pub response: f32,
    /// 1 stops without overshoot, less wobbles, more creeps.
    pub damping: f32,
}

impl Motion {
    /// Fast, without overshoot.
    pub const SNAP: Self = Self::new(0.22, 1.0);
    /// Calm, with a barely visible overshoot.
    pub const SMOOTH: Self = Self::new(0.38, 0.86);
    /// For surfaces that react to a press.
    pub const PRESS: Self = Self::new(0.36, 0.62);
    /// With a clear overshoot.
    pub const BOUNCY: Self = Self::new(0.48, 0.68);

    /// Creates a motion from its response in seconds and its damping ratio.
    pub const fn new(response: f32, damping: f32) -> Self {
        Self { response, damping }
    }

    /// Short and without overshoot, for reduced motion.
    pub fn calm(self) -> Self {
        Self { response: self.response.min(0.25), damping: 1.0 }
    }
}

/// A number that follows a target.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spring {
    /// Current value.
    pub value: f32,
    /// Change per second.
    pub velocity: f32,
}

impl Spring {
    /// Remaining motion that nobody can see for values between 0 and 1.
    pub const PRECISION: f32 = 0.002;

    /// A spring at rest.
    pub const fn new(value: f32) -> Self {
        Self { value, velocity: 0.0 }
    }

    /// Moves towards `target` for `dt` seconds. Returns whether it still moves.
    pub fn step(&mut self, target: f32, motion: Motion, dt: f32) -> bool {
        self.step_within(target, motion, dt, Self::PRECISION)
    }

    /// Like [`Spring::step`], and comes to rest once the remaining motion stays within
    /// `precision` of the target.
    pub fn step_within(&mut self, target: f32, motion: Motion, dt: f32, precision: f32) -> bool {
        if !target.is_finite() {
            return false;
        }
        if !self.value.is_finite() || !self.velocity.is_finite() {
            *self = Self::new(target);
            return false;
        }
        // Almost every spring of a window rests, so this comes before all that takes time.
        if self.value == target && self.velocity == 0.0 && precision >= 0.0 {
            self.value = target;
            return false;
        }
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        // A spring that takes longer, or has more damping, hardly moves. What is computed from both
        // has to stay a number.
        let or = |x: f32, usual: f32| if x.is_nan() { usual } else { x };
        let w = std::f32::consts::TAU / or(motion.response, 1e-3).clamp(1e-3, 1e4);
        let z = or(motion.damping, 1.0).clamp(0.0, 100.0);
        let (x, v) = (self.value - target, self.velocity);

        let (nx, nv) = if (z - 1.0).abs() < 1e-3 {
            let c = v + w * x;
            let e = (-w * dt).exp();
            ((x + c * dt) * e, (v - w * c * dt) * e)
        } else if z < 1.0 {
            let wd = w * (1.0 - z * z).sqrt();
            let b = (v + z * w * x) / wd;
            let e = (-z * w * dt).exp();
            let (s, c) = (wd * dt).sin_cos();
            let nx = e * (x * c + b * s);
            (nx, e * wd * (b * c - x * s) - z * w * nx)
        } else {
            let root = w * (z * z - 1.0).sqrt();
            let (p, q) = (-z * w + root, -z * w - root);
            let b = (v - p * x) / (q - p);
            let a = x - b;
            let (ep, eq) = ((p * dt).exp(), (q * dt).exp());
            (a * ep + b * eq, a * p * ep + b * q * eq)
        };
        self.value = target + nx;
        self.velocity = nv;

        // Near a large number, what is left moves by less in a frame than the number can tell apart. There
        // it would stand still beside the target for ever.
        let slowest = if z > 1.0 { w / (z + (z * z - 1.0).sqrt()) } else { w * z.max(0.1) };
        let part = (slowest * dt.max(1e-3)).min(1.0);
        let precision = precision.max(2.0 * f32::EPSILON * target.abs() / part);
        // Bounds everything still to come, so a spring that swings through the target with
        // speed left does not count as resting.
        if nx.abs() + nv.abs() / (w * z.max(0.1)) <= precision {
            *self = Self::new(target);
            return false;
        }
        true
    }
}

/// Two springs for a point.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpringVec2 {
    /// Horizontal spring.
    pub x: Spring,
    /// Vertical spring.
    pub y: Spring,
}

impl SpringVec2 {
    /// Springs at rest.
    pub const fn new(v: Vec2) -> Self {
        Self { x: Spring::new(v.x), y: Spring::new(v.y) }
    }

    /// Current point.
    pub fn value(&self) -> Vec2 {
        vec2(self.x.value, self.y.value)
    }

    /// Change per second.
    pub fn velocity(&self) -> Vec2 {
        vec2(self.x.velocity, self.y.velocity)
    }

    /// Moves towards `target`, a position in points. Returns whether it still moves.
    pub fn step(&mut self, target: Vec2, motion: Motion, dt: f32) -> bool {
        self.step_within(target, motion, dt, 0.01)
    }

    /// Like [`Spring::step_within`] for both parts.
    pub fn step_within(&mut self, target: Vec2, motion: Motion, dt: f32, precision: f32) -> bool {
        let x = self.x.step_within(target.x, motion, dt, precision);
        let y = self.y.step_within(target.y, motion, dt, precision);
        x || y
    }
}

/// Springs for the center and the size of a rectangle.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpringRect {
    /// Center.
    pub center: SpringVec2,
    /// Width and height.
    pub size: SpringVec2,
}

impl SpringRect {
    /// Springs at rest.
    pub fn new(r: Rect) -> Self {
        Self { center: SpringVec2::new(r.center()), size: SpringVec2::new(r.size()) }
    }

    /// Current rectangle.
    pub fn value(&self) -> Rect {
        Rect::from_center_size(self.center.value(), self.size.value().max(Vec2::splat(1.0)))
    }

    /// Moves towards `target`. A livelier motion for the center than for the size makes a
    /// surface look liquid. Returns whether it still moves.
    pub fn step(&mut self, target: Rect, center: Motion, size: Motion, dt: f32) -> bool {
        let a = self.center.step(target.center(), center, dt);
        let b = self.size.step(target.size(), size, dt);
        a || b
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Motion; 5] =
        [Motion::SNAP, Motion::SMOOTH, Motion::PRESS, Motion::BOUNCY, Motion::new(0.3, 1.8)];

    #[test]
    fn same_motion_at_any_frame_rate() {
        for m in ALL {
            let run = |n: u32| {
                let mut s = Spring { value: 0.0, velocity: 3.0 };
                for _ in 0..n {
                    s.step_within(1.0, m, 0.12 / n as f32, 0.0);
                }
                s
            };
            let (a, b) = (run(1), run(60));
            assert!((a.value - b.value).abs() < 1e-3, "{m:?} {a:?} {b:?}");
            assert!((a.velocity - b.velocity).abs() < 2e-2, "{m:?} {a:?} {b:?}");
        }
    }

    #[test]
    fn comes_to_rest_exactly_on_target() {
        for m in ALL {
            let mut s = Spring::new(0.0);
            let frames = (1..).find(|_| !s.step(1.0, m, 1.0 / 60.0)).unwrap();
            assert_eq!(s, Spring::new(1.0));
            assert!(frames < 180, "{m:?} took {frames}");
        }
    }

    #[test]
    fn it_comes_to_rest_at_large_numbers_too() {
        for m in ALL {
            for (hz, target) in [(60.0, 20_000.0), (144.0, -1e6), (240.0, 1e7), (240.0, 3000.0)] {
                let mut s = Spring::new(0.0);
                let rests = (0..4000).any(|_| !s.step(target, m, 1.0 / hz));
                assert!(rests, "{m:?} to {target} at {hz}: {s:?}");
                assert_eq!(s, Spring::new(target));
            }
        }
    }

    #[test]
    fn nothing_visible_is_left_when_it_rests() {
        for m in ALL {
            let mut s = Spring::new(0.0);
            let mut shadow = s;
            while s.step(1.0, m, 1.0 / 240.0) {
                shadow = s;
            }
            shadow.step_within(1.0, m, 1.0 / 240.0, 0.0);
            for _ in 0..2000 {
                shadow.step_within(1.0, m, 1.0 / 240.0, 0.0);
                assert!((shadow.value - 1.0).abs() < 1.1 * Spring::PRECISION, "{m:?}");
            }
        }
    }

    #[test]
    fn calm_motion_does_not_overshoot() {
        let mut s = Spring::new(0.0);
        while s.step(1.0, Motion::BOUNCY.calm(), 1.0 / 120.0) {
            assert!(s.value <= 1.0);
        }
    }

    #[test]
    fn survives_bad_numbers() {
        let mut s = Spring { value: f32::NAN, velocity: 0.0 };
        assert!(!s.step(2.0, Motion::SNAP, 0.1));
        assert_eq!(s.value, 2.0);
        assert!(!s.step(f32::INFINITY, Motion::SNAP, 0.1));
        s.step(5.0, Motion::SNAP, f32::NAN);
        assert_eq!(s.value, 2.0);
        s.step(5.0, Motion::new(0.0, 0.5), 1e9);
        assert_eq!(s.value, 5.0);
    }
}
