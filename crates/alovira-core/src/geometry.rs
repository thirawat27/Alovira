//! Points, rectangles and corner shapes. All lengths are in logical points.

use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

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

/// Distances from the four sides of a rectangle.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Insets {
    /// Distance from the left side.
    pub left: f32,
    /// Distance from the top side.
    pub top: f32,
    /// Distance from the right side.
    pub right: f32,
    /// Distance from the bottom side.
    pub bottom: f32,
}

impl Insets {
    /// The same distance on every side.
    pub const fn all(v: f32) -> Self {
        Self { left: v, top: v, right: v, bottom: v }
    }

    /// `x` on the left and right, `y` at the top and bottom.
    pub const fn symmetric(x: f32, y: f32) -> Self {
        Self { left: x, top: y, right: x, bottom: y }
    }

    /// Space taken on both axes together.
    pub fn size(self) -> Vec2 {
        vec2(self.left + self.right, self.top + self.bottom)
    }
}

impl From<f32> for Insets {
    fn from(v: f32) -> Self {
        Self::all(v)
    }
}
impl From<(f32, f32)> for Insets {
    fn from((x, y): (f32, f32)) -> Self {
        Self::symmetric(x, y)
    }
}

/// An axis aligned rectangle.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    /// Top left corner.
    pub min: Vec2,
    /// Bottom right corner.
    pub max: Vec2,
}

/// A rectangle from its top left corner and size.
pub const fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect { min: vec2(x, y), max: vec2(x + width, y + height) }
}

impl Rect {
    /// An empty rectangle at the origin.
    pub const ZERO: Self = rect(0.0, 0.0, 0.0, 0.0);

    /// A rectangle that contains every point.
    pub const EVERYTHING: Self = Self { min: Vec2::splat(-1e9), max: Vec2::splat(1e9) };

    /// Creates a rectangle from two corners.
    pub const fn from_min_max(min: Vec2, max: Vec2) -> Self {
        Self { min, max }
    }

    /// Creates a rectangle from its top left corner and size.
    pub fn from_min_size(min: Vec2, size: Vec2) -> Self {
        Self { min, max: min + size }
    }

    /// Creates a rectangle around a point.
    pub fn from_center_size(center: Vec2, size: Vec2) -> Self {
        Self::from_min_size(center - size * 0.5, size)
    }

    /// Distance from left to right.
    pub fn width(self) -> f32 {
        self.max.x - self.min.x
    }

    /// Distance from top to bottom.
    pub fn height(self) -> f32 {
        self.max.y - self.min.y
    }

    /// Width and height.
    pub fn size(self) -> Vec2 {
        self.max - self.min
    }

    /// Point in the middle.
    pub fn center(self) -> Vec2 {
        (self.min + self.max) * 0.5
    }

    /// Covered area, zero when the rectangle is empty.
    pub fn area(self) -> f32 {
        if self.is_empty() { 0.0 } else { self.width() * self.height() }
    }

    /// Whether nothing fits inside. Also true when a side is not a number.
    pub fn is_empty(self) -> bool {
        !(self.width() > 0.0 && self.height() > 0.0)
    }

    /// Whether the point is inside. The right and bottom sides are outside, so touching
    /// rectangles never both contain a point.
    pub fn contains(self, p: Vec2) -> bool {
        p.x >= self.min.x && p.x < self.max.x && p.y >= self.min.y && p.y < self.max.y
    }

    /// Whether `other` lies fully inside.
    pub fn contains_rect(self, other: Self) -> bool {
        other.min.x >= self.min.x
            && other.min.y >= self.min.y
            && other.max.x <= self.max.x
            && other.max.y <= self.max.y
    }

    /// Whether the two rectangles share some area.
    pub fn intersects(self, other: Self) -> bool {
        !self.intersect(other).is_empty()
    }

    /// The shared part. It is empty, never inverted, when nothing is shared.
    pub fn intersect(self, other: Self) -> Self {
        let min = self.min.max(other.min);
        Self { min, max: self.max.min(other.max).max(min) }
    }

    /// The smallest rectangle around both. Empty rectangles do not count.
    pub fn union(self, other: Self) -> Self {
        if self.is_empty() {
            other
        } else if other.is_empty() {
            self
        } else {
            Self { min: self.min.min(other.min), max: self.max.max(other.max) }
        }
    }

    /// Grows every side by `d`.
    pub fn expand(self, d: f32) -> Self {
        self.expand2(Vec2::splat(d))
    }

    /// Grows the sides by a different amount per axis.
    pub fn expand2(self, d: Vec2) -> Self {
        Self { min: self.min - d, max: self.max + d }
    }

    /// Shrinks every side by `d`, stopping at the center.
    pub fn shrink(self, d: f32) -> Self {
        self.inset(Insets::all(d))
    }

    /// Shrinks by a distance per side, stopping at the center instead of turning inside out.
    pub fn inset(self, i: Insets) -> Self {
        let center = self.center();
        let mut r =
            Self { min: self.min + vec2(i.left, i.top), max: self.max - vec2(i.right, i.bottom) };
        if r.min.x > r.max.x {
            (r.min.x, r.max.x) = (center.x, center.x);
        }
        if r.min.y > r.max.y {
            (r.min.y, r.max.y) = (center.y, center.y);
        }
        r
    }

    /// Moves the rectangle.
    pub fn translate(self, d: Vec2) -> Self {
        Self { min: self.min + d, max: self.max + d }
    }

    /// Scales around the center.
    pub fn scale(self, k: f32) -> Self {
        Self::from_center_size(self.center(), self.size() * k)
    }

    /// Linear blend towards `other`.
    pub fn lerp(self, other: Self, t: f32) -> Self {
        Self { min: self.min.lerp(other.min, t), max: self.max.lerp(other.max, t) }
    }

    /// The closest point inside the rectangle.
    pub fn clamp(self, p: Vec2) -> Vec2 {
        p.max(self.min).min(self.max)
    }

    /// Snaps the top left corner and the size to whole pixels.
    pub fn snap(self, pixels_per_point: f32) -> Self {
        let s = |v: f32| (v * pixels_per_point).round() / pixels_per_point;
        let min = vec2(s(self.min.x), s(self.min.y));
        Self::from_min_size(min, vec2(s(self.width()), s(self.height())))
    }
}

/// How the corners of a shape are rounded.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Corners {
    /// Square corners.
    Sharp,
    /// Quarter circles of this radius.
    Round(f32),
    /// Corners of this radius whose curvature grows gradually, like a superellipse.
    Smooth(f32),
    /// Fully rounded short sides.
    Capsule,
}

impl Corners {
    /// Radius that fits inside a shape of `size`.
    pub fn radius(self, size: Vec2) -> f32 {
        let most = (size.x.min(size.y) * 0.5).max(0.0);
        match self {
            Self::Sharp => 0.0,
            Self::Round(r) | Self::Smooth(r) => r.clamp(0.0, most),
            Self::Capsule => most,
        }
    }

    /// The curve of the corners for a shape of `size`: `(x / r.x)^n + (y / r.y)^n = 1`.
    /// Returns `r` and `n`.
    pub fn curve(self, size: Vec2) -> (Vec2, f32) {
        let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let half = (size.x.min(size.y) * 0.5).max(0.0);
        match self {
            Self::Sharp | Self::Round(_) => (Vec2::splat(self.radius(size)), 2.0),
            // A smooth corner starts earlier than a circle that looks the same. Where there
            // is no room for that it becomes the circle.
            Self::Smooth(r) => {
                let want = 1.35 * r;
                let room = ((half - r).max(0.0) / (want - r).max(0.01)).clamp(0.0, 1.0);
                (Vec2::splat(mix(r.min(half), want, room).max(0.0)), mix(2.0, 2.83, room))
            }
            Self::Capsule => {
                let aspect = size.x.max(size.y) / size.x.min(size.y).max(0.1);
                let t = (aspect - 1.0).clamp(0.0, 0.3) / 0.3;
                let round = Vec2::splat(half);
                (round.lerp((round * 1.16).min(size * 0.5), t), mix(2.0, 2.18, t))
            }
        }
    }

    /// Corners that stay parallel to these when the shape is inset by `padding`.
    pub fn concentric(self, padding: f32) -> Self {
        match self {
            Self::Round(r) => Self::Round((r - padding).max(0.0)),
            Self::Smooth(r) => Self::Smooth((r - padding).max(0.0)),
            other => other,
        }
    }
}

impl From<f32> for Corners {
    fn from(radius: f32) -> Self {
        Self::Smooth(radius)
    }
}

/// Signed distance from `p` to the outline of a rounded rectangle, negative inside.
pub fn rounded_distance(r: Rect, corners: Corners, p: Vec2) -> f32 {
    let half = r.size() * 0.5;
    let (radii, n) = corners.curve(r.size());
    let radii = radii.min(half).max(Vec2::splat(1e-3));
    let q = (p - r.center()).abs() - half + radii;
    if q.x <= 0.0 || q.y <= 0.0 {
        return (q.x - radii.x).max(q.y - radii.y);
    }
    let u = vec2(q.x / radii.x, q.y / radii.y);
    let norm = (u.x.powf(n) + u.y.powf(n)).powf(1.0 / n);
    let slope = vec2(u.x.powf(n - 1.0) / radii.x, u.y.powf(n - 1.0) / radii.y);
    (norm - 1.0) / (slope.length() * norm.powf(1.0 - n)).max(1e-9)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inset_never_turns_inside_out() {
        let r = rect(0.0, 0.0, 10.0, 40.0).shrink(8.0);
        assert_eq!(r.width(), 0.0);
        assert_eq!(r.height(), 24.0);
        assert_eq!(r.center(), vec2(5.0, 20.0));
    }

    #[test]
    fn union_ignores_empty() {
        let a = rect(5.0, 5.0, 2.0, 2.0);
        assert_eq!(Rect::ZERO.union(a), a);
        assert_eq!(a.union(Rect::ZERO), a);
    }

    #[test]
    fn not_a_number_is_empty() {
        assert!(rect(0.0, 0.0, f32::NAN, 5.0).is_empty());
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
