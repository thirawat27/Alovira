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

    /// The same `k` times as round for a shape of `size`.
    pub(crate) fn rounded(self, k: f32, size: Vec2) -> Self {
        if k == 1.0 || !k.is_finite() {
            return self;
        }
        let k = k.max(0.0);
        match self {
            Self::Sharp => Self::Sharp,
            Self::Round(r) => Self::Round(r * k),
            Self::Smooth(r) => Self::Smooth(r * k),
            Self::Capsule if k > 1.0 => Self::Capsule,
            Self::Capsule => Self::Smooth(self.radius(size) * k),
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
