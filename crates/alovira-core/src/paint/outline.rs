//! Where something is drawn: its outline, and the parts that are cut off.

use crate::geometry::{Corners, Insets, Rect, Vec2, vec2};
use crate::transform::{Placement, turned};

/// Outline of a shape.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Outline {
    /// Place and size.
    pub rect: Rect,
    /// Corner shape.
    pub corners: Corners,
    /// When set, the corners are made for this size and then stretched to the rectangle, so
    /// a squeezed capsule deforms as a whole. The number is the exponent of its curve.
    pub stretched: Option<(Vec2, f32)>,
    /// Turns the shape clockwise around its center, in radians.
    pub angle: f32,
}

impl Outline {
    /// A shape with corners.
    pub fn new(rect: Rect, corners: impl Into<Corners>) -> Self {
        Self { rect, corners: corners.into(), stretched: None, angle: 0.0 }
    }

    /// Radii and exponent of the corner curve, see [`Corners::curve`].
    pub fn curve(&self) -> (Vec2, f32) {
        let Some((base, exponent)) = self.stretched else {
            return self.corners.curve(self.rect.size());
        };
        let (r, _) = self.corners.curve(base);
        let k = self.rect.size();
        (vec2(r.x * k.x / base.x.max(0.1), r.y * k.y / base.y.max(0.1)), exponent)
    }

    /// Moves the shape.
    pub fn translate(self, by: Vec2) -> Self {
        Self { rect: self.rect.translate(by), ..self }
    }

    /// The upright rectangle around the shape.
    pub fn bounds(&self) -> Rect {
        turned(self.rect, self.angle)
    }

    pub(super) fn place(self, to: &Placement) -> Self {
        let k = to.scale;
        Self {
            rect: Rect::from_center_size(to.apply(self.rect.center()), self.rect.size() * k),
            corners: match self.corners.scaled(k) {
                Corners::Each([a, b, c, d]) if to.flip => Corners::Each([b, a, d, c]),
                corners => corners,
            },
            stretched: self.stretched.map(|(base, exponent)| (base * k, exponent)),
            angle: to.turned(self.angle) + to.angle,
        }
    }

    /// Turns it clockwise around its center, in radians.
    pub const fn turned(mut self, angle: f32) -> Self {
        self.angle += angle;
        self
    }

    /// A capsule made for `base` and stretched to `rect`.
    pub const fn stretched_capsule(rect: Rect, base: Vec2, exponent: f32) -> Self {
        Self { rect, corners: Corners::Capsule, stretched: Some((base, exponent)), angle: 0.0 }
    }
}

/// Limits drawing to a shape, or to everything outside of it.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Mask {
    /// The shape.
    pub outline: Outline,
    /// Distance over which each side dissolves.
    pub feather: Insets,
    /// Keep the outside instead of the inside.
    pub outside: bool,
}

impl Mask {
    /// Keeps what is inside of a shape.
    pub fn inside(outline: Outline) -> Self {
        Self { outline, feather: Insets::default(), outside: false }
    }

    /// Keeps what is outside of a shape.
    pub fn outside(outline: Outline) -> Self {
        Self { outside: true, ..Self::inside(outline) }
    }

    /// Dissolves each side over a distance.
    pub fn feather(mut self, feather: impl Into<Insets>) -> Self {
        self.feather = feather.into();
        self
    }

    pub(super) fn place(self, to: &Placement) -> Self {
        let f = self.feather;
        let k = to.scale;
        let (left, right) = if to.flip { (f.right, f.left) } else { (f.left, f.right) };
        let feather =
            Insets { left: left * k, top: f.top * k, right: right * k, bottom: f.bottom * k };
        Self { outline: self.outline.place(to), feather, ..self }
    }
}
