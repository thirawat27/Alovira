//! Turning and scaling a part of the window.

use crate::geometry::{Rect, Vec2, vec2};

/// How [`Ui::transformed`](crate::Ui::transformed) shows its content: turned, scaled and moved. The
/// layout does not know about it, so nothing around makes room.
///
/// ```
/// use alovira_core::{Transform, vec2};
///
/// let tilted = Transform::turn(0.1).scaled(1.2);
/// // Opens like a door from its left edge.
/// let door = Transform::scale(0.5).around(vec2(0.0, 0.5));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Transform {
    /// Turns clockwise, in radians.
    pub angle: f32,
    /// 1 is the usual size. Nothing is left at 0.
    pub scale: f32,
    /// Moves it at the end, in points.
    pub shift: Vec2,
    /// The point that stays where it is, in fractions of the content. The middle at first.
    pub pivot: Vec2,
}

impl Default for Transform {
    fn default() -> Self {
        Self { angle: 0.0, scale: 1.0, shift: Vec2::ZERO, pivot: Vec2::splat(0.5) }
    }
}

impl Transform {
    /// Turned clockwise by an angle in radians.
    pub fn turn(angle: f32) -> Self {
        Self { angle, ..Self::default() }
    }

    /// Larger or smaller.
    pub fn scale(scale: f32) -> Self {
        Self { scale, ..Self::default() }
    }

    /// Moved by some points.
    pub fn shift(by: impl Into<Vec2>) -> Self {
        Self { shift: by.into(), ..Self::default() }
    }

    /// Also turned.
    pub fn turned(mut self, angle: f32) -> Self {
        self.angle += angle;
        self
    }

    /// Also larger or smaller.
    pub fn scaled(mut self, scale: f32) -> Self {
        self.scale *= scale;
        self
    }

    /// Also moved.
    pub fn shifted(mut self, by: impl Into<Vec2>) -> Self {
        self.shift += by.into();
        self
    }

    /// Turns and scales around this point, in fractions of the content.
    pub fn around(mut self, pivot: impl Into<Vec2>) -> Self {
        self.pivot = pivot.into();
        self
    }

    /// The smallest scale at which anything is shown.
    pub(crate) const LEAST: f32 = 1e-3;

    /// Where it puts the points of content in a rectangle.
    pub(crate) fn place(&self, content: Rect) -> Placement {
        let or = |v: f32, other: f32| if v.is_finite() { v } else { other };
        let pivot = vec2(or(self.pivot.x, 0.5), or(self.pivot.y, 0.5));
        let pivot = content.min + vec2(content.width() * pivot.x, content.height() * pivot.y);
        let shift = vec2(or(self.shift.x, 0.0), or(self.shift.y, 0.0));
        let scale = or(self.scale, 1.0).clamp(Self::LEAST, 1e3);
        let mut p = Placement::new(or(self.angle, 0.0), scale, Vec2::ZERO);
        p.shift = pivot + shift - p.apply(pivot);
        p
    }
}

/// Mirrors left and right if it is to, then turns and scales around the origin, and then moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Placement {
    pub angle: f32,
    pub scale: f32,
    pub shift: Vec2,
    /// Left and right change places.
    pub flip: bool,
    sin: f32,
    cos: f32,
}

impl Placement {
    pub fn new(angle: f32, scale: f32, shift: Vec2) -> Self {
        let (sin, cos) = angle.sin_cos();
        Self { angle, scale, shift, flip: false, sin, cos }
    }

    /// Lets the left and the right of a rectangle change places.
    pub fn mirror(r: Rect) -> Self {
        Self { flip: true, ..Self::new(0.0, 1.0, vec2(r.min.x + r.max.x, 0.0)) }
    }

    pub fn is_nothing(&self) -> bool {
        !self.flip && self.angle == 0.0 && self.scale == 1.0 && self.shift.length() < 1e-4
    }

    fn flipped(&self, v: Vec2) -> Vec2 {
        if self.flip { vec2(-v.x, v.y) } else { v }
    }

    /// Turns and scales a way.
    pub fn along(&self, v: Vec2) -> Vec2 {
        let v = self.flipped(v);
        vec2(v.x * self.cos - v.y * self.sin, v.x * self.sin + v.y * self.cos) * self.scale
    }

    pub fn apply(&self, p: Vec2) -> Vec2 {
        self.along(p) + self.shift
    }

    /// The opposite of [`Placement::along`].
    pub fn back_along(&self, v: Vec2) -> Vec2 {
        let v = vec2(v.x * self.cos + v.y * self.sin, v.y * self.cos - v.x * self.sin);
        self.flipped(v) / self.scale
    }

    /// The point that is put here.
    pub fn undo(&self, p: Vec2) -> Vec2 {
        self.back_along(p - self.shift)
    }

    /// This one first, then the other.
    pub fn then(&self, o: &Self) -> Self {
        let angle = o.angle + o.turned(self.angle);
        let both = Self::new(angle, self.scale * o.scale, o.apply(self.shift));
        Self { flip: self.flip != o.flip, ..both }
    }

    /// An angle as it is seen in a mirror.
    pub fn turned(&self, angle: f32) -> f32 {
        if self.flip { -angle } else { angle }
    }

    /// The upright rectangle around a rectangle that was put somewhere.
    pub fn area(&self, r: Rect) -> Rect {
        around(r, |p| self.apply(p))
    }

    /// The upright rectangle around everything that is put into a rectangle.
    pub fn undo_area(&self, r: Rect) -> Rect {
        around(r, |p| self.undo(p))
    }
}

fn around(r: Rect, to: impl Fn(Vec2) -> Vec2) -> Rect {
    let corners = [r.min, vec2(r.max.x, r.min.y), r.max, vec2(r.min.x, r.max.y)].map(to);
    let [a, b, c, d] = corners;
    Rect::from_min_max(a.min(b).min(c).min(d), a.max(b).max(c).max(d))
}

/// The upright rectangle around one that is turned around its center.
pub(crate) fn turned(r: Rect, angle: f32) -> Rect {
    if angle == 0.0 {
        return r;
    }
    let c = r.center();
    let p = Placement::new(angle, 1.0, Vec2::ZERO);
    around(r, |v| c + p.along(v - c))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::rect;
    use std::f32::consts::FRAC_PI_2;

    fn near(a: Vec2, b: Vec2) -> bool {
        a.distance(b) < 1e-3
    }

    #[test]
    fn places_turn_around_their_pivot() {
        let r = rect(100.0, 50.0, 40.0, 20.0);
        let p = Transform::turn(FRAC_PI_2).scaled(2.0).place(r);
        assert!(near(p.apply(r.center()), r.center()));
        // The upper left corner goes to the upper right, twice as far away.
        assert!(near(p.apply(r.min), vec2(140.0, 20.0)), "{:?}", p.apply(r.min));
        assert!(near(p.area(r).size(), vec2(40.0, 80.0)));
        let p = Transform::scale(3.0).around(vec2(0.0, 1.0)).shifted(vec2(5.0, 6.0)).place(r);
        assert!(near(p.apply(vec2(100.0, 70.0)), vec2(105.0, 76.0)));
    }

    #[test]
    fn every_place_can_be_undone() {
        let r = rect(-30.0, 10.0, 200.0, 90.0);
        let a = Transform::turn(0.7).scaled(0.3).shifted(vec2(9.0, -4.0)).place(r);
        let b = Transform::turn(-2.1).scaled(4.0).place(r);
        let mirror = Placement::mirror(r);
        assert!(near(mirror.apply(r.min), vec2(r.max.x, r.min.y)) && mirror.area(r) == r);
        for (a, b) in [(a, b), (a, mirror), (mirror, a), (a.then(&mirror), b), (mirror, mirror)] {
            for p in [r.min, r.max, vec2(12.0, 400.0)] {
                assert!(near(a.undo(a.apply(p)), p));
                assert!(near(a.then(&b).apply(p), b.apply(a.apply(p))));
            }
        }
        assert!(mirror.then(&mirror).is_nothing() && !mirror.is_nothing());
    }

    #[test]
    fn odd_numbers_stay_finite() {
        let r = rect(0.0, 0.0, 10.0, 10.0);
        for v in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 0.0, -1.0] {
            let t = Transform { angle: v, scale: v, shift: vec2(v, v), pivot: vec2(v, v) };
            let p = t.place(r);
            assert!(p.apply(r.max).is_finite() && p.undo(r.max).is_finite(), "{v}");
        }
        assert!(Transform::default().place(r).is_nothing());
    }
}
