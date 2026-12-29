//! A piece of glass, as it is given to the renderer.

use super::outline::Outline;
use crate::color::Color;
use crate::geometry::{Rect, Vec2};
use crate::id::Id;
use crate::material::Material;

/// Glass made of one or more shapes that flow into each other.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Glass {
    /// The shapes, each with its own tint. A transparent tint uses the one of the material.
    pub shapes: Vec<(Outline, Color)>,
    /// How the glass looks.
    pub material: Material,
    /// How far shapes reach out to each other, in points.
    pub fuse: f32,
    /// 0 for light glass, 1 for dark glass.
    pub darkness: f32,
    /// Fades the whole element, 0 to 1.
    pub presence: f32,
    /// Light added evenly to the body.
    pub brightness: f32,
    /// Turns the highlights, in radians.
    pub highlight_angle: f32,
    /// Light where a finger or pointer presses: its place and strength.
    pub glow: Option<(Vec2, f32)>,
    /// Extra shadow over a busy backdrop, 0 to 1.
    pub shadow_boost: f32,
    /// Name under which the renderer reports what lies behind the glass.
    pub measure: Option<Id>,
}

impl Glass {
    /// Glass of one shape.
    pub fn new(outline: Outline, material: Material) -> Self {
        Self::group(vec![(outline, Color::TRANSPARENT)], material)
    }

    /// Glass of several shapes.
    pub fn group(shapes: Vec<(Outline, Color)>, material: Material) -> Self {
        Self {
            shapes,
            material,
            fuse: 12.0,
            darkness: 0.0,
            presence: 1.0,
            brightness: 0.0,
            highlight_angle: 0.0,
            glow: None,
            shadow_boost: 0.0,
            measure: None,
        }
    }

    /// Area of the body, without the shadow.
    pub fn body(&self) -> Rect {
        self.shapes.iter().fold(Rect::ZERO, |r, (s, _)| r.union(s.bounds()))
    }

    /// Area the element can change, including its shadow.
    pub fn reach(&self) -> Rect {
        let m = &self.material;
        let shadow = 2.0 * m.shadow_radius + m.shadow_offset.abs();
        let shadow = if m.shadow > 0.0 { shadow } else { 0.0 };
        self.body().expand(shadow + 3.0 + 0.3 * self.fuse)
    }
}
