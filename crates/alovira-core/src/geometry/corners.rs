//! The corners of shapes.

use super::{Rect, Vec2, vec2};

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
    /// Cut off straight, this far from the corner on both sides.
    Cut(f32),
    /// Quarter circles that go into the shape, as on a ticket.
    Scoop(f32),
    /// Every corner with its own radius, as with [`Corners::Smooth`]: top left, top right, bottom right and
    /// bottom left.
    Each([f32; 4]),
}

/// How the corners of everything are made, for [`Theme::corner_shape`](crate::Theme::corner_shape).
/// [`Theme::roundness`](crate::Theme::roundness) says how large they are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CornerShape {
    /// Curves that begin softly, like [`Corners::Smooth`].
    #[default]
    Smooth,
    /// Quarter circles, like [`Corners::Round`].
    Round,
    /// Straight cuts, like [`Corners::Cut`].
    Cut,
    /// Curves that go inwards, like [`Corners::Scoop`].
    Scoop,
}

impl Corners {
    /// Radius that fits inside a shape of `size`.
    pub fn radius(self, size: Vec2) -> f32 {
        let most = (size.x.min(size.y) * 0.5).max(0.0);
        match self {
            Self::Sharp => 0.0,
            Self::Round(r) | Self::Smooth(r) | Self::Cut(r) | Self::Scoop(r) => r.clamp(0.0, most),
            Self::Each(all) => all.into_iter().fold(0.0, f32::max).min(most),
            Self::Capsule => most,
        }
    }

    /// The same `k` times as round for a shape of `size`.
    pub(crate) fn rounded(self, k: f32, size: Vec2) -> Self {
        if k == 1.0 || !k.is_finite() {
            return self;
        }
        let k = k.max(0.0);
        match self {
            Self::Sharp => Self::Sharp,
            Self::Capsule if k > 1.0 => Self::Capsule,
            Self::Capsule => Self::Smooth(self.radius(size) * k),
            other => other.scaled(k),
        }
    }

    /// All lengths `k` times as long.
    pub(crate) fn scaled(self, k: f32) -> Self {
        match self {
            Self::Sharp | Self::Capsule => self,
            Self::Round(r) => Self::Round(r * k),
            Self::Smooth(r) => Self::Smooth(r * k),
            Self::Cut(r) => Self::Cut(r * k),
            Self::Scoop(r) => Self::Scoop(r * k),
            Self::Each(all) => Self::Each(all.map(|r| r * k)),
        }
    }

    /// These corners made in another way, for a shape of `size`. Those that somebody has cut or given their
    /// own radii stay.
    pub(crate) fn shaped(self, shape: CornerShape, size: Vec2) -> Self {
        let r = match self {
            Self::Round(r) | Self::Smooth(r) => r,
            Self::Capsule => f32::MAX,
            _ => return self,
        };
        // More would make a round button a diamond.
        let most = |part: f32| r.min(size.x.min(size.y).max(0.0) * part);
        match shape {
            CornerShape::Smooth => self,
            CornerShape::Round if self == Self::Capsule => self,
            CornerShape::Round => Self::Round(r),
            CornerShape::Cut => Self::Cut(most(0.3)),
            CornerShape::Scoop => Self::Scoop(most(0.25)),
        }
    }

    /// The curve of the corners for a shape of `size`: `(x / r.x)^n + (y / r.y)^n = 1`.
    /// Returns `r` and `n`, which is 1 for a cut and 0 for a scoop. Of [`Corners::Each`] it is the largest.
    pub fn curve(self, size: Vec2) -> (Vec2, f32) {
        let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let half = (size.x.min(size.y) * 0.5).max(0.0);
        match self {
            Self::Sharp | Self::Round(_) => (Vec2::splat(self.radius(size)), 2.0),
            Self::Cut(_) => (Vec2::splat(self.radius(size)), 1.0),
            Self::Scoop(_) => (Vec2::splat(self.radius(size)), 0.0),
            Self::Each(_) => Self::Smooth(self.radius(size)).curve(size),
            // A smooth corner starts earlier than a circle that looks the same. Where there
            // is no room for that it becomes the circle.
            Self::Smooth(r) => {
                // More than all of it changes nothing, and the sums below need a number.
                let r = r.min(2.0 * half);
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

    /// The curve of every corner when they differ: the radii in the order of [`Corners::Each`], and the
    /// exponent of all.
    pub fn each(self, size: Vec2) -> Option<([f32; 4], f32)> {
        let Self::Each(all) = self else { return None };
        let half = (size.x.min(size.y) * 0.5).max(0.0);
        let (largest, exponent) = self.curve(size);
        let k = largest.x / self.radius(size).max(1e-6);
        Some((all.map(|r| (r.clamp(0.0, half) * k).min(half)), exponent))
    }

    /// Corners that stay parallel to these when the shape is inset by `padding`, or grown by a negative one.
    pub fn concentric(self, padding: f32) -> Self {
        match self {
            Self::Round(r) => Self::Round((r - padding).max(0.0)),
            Self::Smooth(r) => Self::Smooth((r - padding).max(0.0)),
            // A cut gets shorter by less than the shape does.
            Self::Cut(r) => Self::Cut((r - padding * (2.0 - std::f32::consts::SQRT_2)).max(0.0)),
            Self::Each(all) => Self::Each(all.map(|r| (r - padding).max(0.0))),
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
    let (mut radii, mut n) = corners.curve(r.size());
    if let Corners::Scoop(_) = corners {
        let d = (p - r.center()).abs() - half;
        // The circle around the corner is taken away.
        return d.x.max(d.y).max(radii.x - d.length());
    }
    if let Some((all, exponent)) = corners.each(r.size()) {
        let (right, below) = (p.x >= r.center().x, p.y >= r.center().y);
        let i = if below { 3 - usize::from(right) } else { usize::from(right) };
        (radii, n) = (Vec2::splat(all[i]), exponent);
    }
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
