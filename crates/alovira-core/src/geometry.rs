//! Points, rectangles and corner shapes. All lengths are in logical points.

mod corners;
mod rect;

use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

pub use self::corners::{CornerShape, Corners, rounded_distance};
pub use self::rect::{Insets, Rect, rect};

/// A point or a size.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    /// Horizontal part, growing to the right.
    pub x: f32,
    /// Vertical part, growing downwards.
    pub y: f32,
}

/// Shorthand for [`Vec2::new`].
pub const fn vec2(x: f32, y: f32) -> Vec2 {
    Vec2 { x, y }
}

impl Vec2 {
    /// The origin.
    pub const ZERO: Self = vec2(0.0, 0.0);

    /// Creates a vector from its parts.
    pub const fn new(x: f32, y: f32) -> Self {
        vec2(x, y)
    }

    /// A vector with both parts equal.
    pub const fn splat(v: f32) -> Self {
        vec2(v, v)
    }

    /// Euclidean length.
    pub fn length(self) -> f32 {
        self.x.hypot(self.y)
    }

    /// Distance to another point.
    pub fn distance(self, other: Self) -> f32 {
        (self - other).length()
    }

    /// The smaller of each part.
    pub fn min(self, other: Self) -> Self {
        vec2(self.x.min(other.x), self.y.min(other.y))
    }

    /// The larger of each part.
    pub fn max(self, other: Self) -> Self {
        vec2(self.x.max(other.x), self.y.max(other.y))
    }

    /// Absolute value of each part.
    pub fn abs(self) -> Self {
        vec2(self.x.abs(), self.y.abs())
    }

    /// Linear blend towards `other`.
    pub fn lerp(self, other: Self, t: f32) -> Self {
        self + (other - self) * t
    }

    /// Whether both parts are finite numbers.
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

impl Add for Vec2 {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        vec2(self.x + o.x, self.y + o.y)
    }
}
impl Sub for Vec2 {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        vec2(self.x - o.x, self.y - o.y)
    }
}
impl Mul<f32> for Vec2 {
    type Output = Self;
    fn mul(self, k: f32) -> Self {
        vec2(self.x * k, self.y * k)
    }
}
impl Div<f32> for Vec2 {
    type Output = Self;
    fn div(self, k: f32) -> Self {
        vec2(self.x / k, self.y / k)
    }
}
impl Neg for Vec2 {
    type Output = Self;
    fn neg(self) -> Self {
        vec2(-self.x, -self.y)
    }
}
impl AddAssign for Vec2 {
    fn add_assign(&mut self, o: Self) {
        *self = *self + o;
    }
}
impl SubAssign for Vec2 {
    fn sub_assign(&mut self, o: Self) {
        *self = *self - o;
    }
}
impl From<(f32, f32)> for Vec2 {
    fn from((x, y): (f32, f32)) -> Self {
        vec2(x, y)
    }
}

#[cfg(test)]
mod tests {
    use super::rect::rect;
    use super::*;

    #[test]
    fn inset_never_turns_inside_out() {
        let r = rect(0.0, 0.0, 10.0, 40.0).shrink(8.0);
        assert_eq!(r.width(), 0.0);
        assert_eq!(r.height(), 24.0);
        assert_eq!(r.center(), vec2(5.0, 20.0));
    }

    #[test]
    fn neighbours_do_not_share_an_edge() {
        let (a, b) = (rect(0.0, 0.0, 10.0, 10.0), rect(10.0, 0.0, 10.0, 10.0));
        let p = vec2(10.0, 5.0);
        assert!(!a.contains(p) && b.contains(p));
        assert!(!a.intersects(b));
    }

    #[test]
    fn distance_on_the_outline_is_zero() {
        let r = rect(0.0, 0.0, 100.0, 40.0);
        for c in [Corners::Sharp, Corners::Round(12.0), Corners::Smooth(12.0), Corners::Capsule] {
            assert!(rounded_distance(r, c, vec2(50.0, 0.0)).abs() < 1e-4, "{c:?}");
            assert!((rounded_distance(r, c, vec2(50.0, 20.0)) + 20.0).abs() < 1e-3, "{c:?}");
            assert!(rounded_distance(r, c, vec2(-5.0, 20.0)) > 4.9, "{c:?}");
        }
        assert!(rounded_distance(r, Corners::Capsule, vec2(0.5, 0.5)) > 0.0);
    }

    #[test]
    fn cut_scooped_and_different_corners_have_their_distance() {
        let r = rect(0.0, 0.0, 100.0, 40.0);
        let at = |c, x, y| rounded_distance(r, c, vec2(x, y));
        // On the middle of the cut, and on the middle of the curve.
        assert!(at(Corners::Cut(10.0), 5.0, 5.0).abs() < 1e-4);
        assert!((at(Corners::Cut(10.0), 0.0, 0.0) - 50.0_f32.sqrt()).abs() < 1e-3);
        let middle = 10.0 * std::f32::consts::FRAC_1_SQRT_2;
        assert!(at(Corners::Scoop(10.0), 100.0 - middle, 40.0 - middle).abs() < 1e-3);
        assert!(at(Corners::Scoop(10.0), 5.0, 5.0) > 2.9);
        assert!((at(Corners::Scoop(10.0), 50.0, 5.0) + 5.0).abs() < 1e-3);
        for (i, p) in [(1.0, 1.0), (99.0, 1.0), (99.0, 39.0), (1.0, 39.0)].into_iter().enumerate() {
            let mut all = [0.0; 4];
            all[i] = 12.0;
            assert!(at(Corners::Each(all), p.0, p.1) > 0.0, "{i}");
            assert!(at(Corners::Each([0.0; 4]), p.0, p.1) < 0.0, "{i}");
        }
        assert_eq!(
            Corners::Each([1.0, 2.0, 3.0, 4.0]).concentric(2.0),
            Corners::Each([0.0, 0.0, 1.0, 2.0])
        );
        assert_eq!(Corners::Each([9.0; 4]).each(vec2(8.0, 40.0)).expect("all").0, [4.0; 4]);
    }

    #[test]
    fn corners_of_any_length_are_as_round_as_can_be() {
        let size = vec2(60.0, 40.0);
        for r in [40.0, 1e6, f32::MAX, f32::INFINITY] {
            assert_eq!(Corners::Smooth(r).curve(size), (Vec2::splat(20.0), 2.0), "{r}");
        }
        assert_eq!(Corners::Smooth(f32::INFINITY).curve(Vec2::ZERO).0, Vec2::ZERO);
    }

    #[test]
    fn corners_without_room_are_circles() {
        let square = Vec2::splat(40.0);
        assert_eq!(Corners::Capsule.curve(square), (Vec2::splat(20.0), 2.0));
        assert_eq!(Corners::Smooth(20.0).curve(square), (Vec2::splat(20.0), 2.0));
        assert_eq!(Corners::Smooth(10.0).curve(square), (Vec2::splat(13.5), 2.83));
    }

    #[test]
    fn radius_fits_the_shape() {
        assert_eq!(Corners::Round(50.0).radius(vec2(100.0, 20.0)), 10.0);
        assert_eq!(Corners::Capsule.radius(vec2(-4.0, 20.0)), 0.0);
        assert_eq!(Corners::Smooth(20.0).concentric(8.0), Corners::Smooth(12.0));
    }
}
