//! How glass and everything else looks.

use crate::color::Color;
use crate::finish::Finish;

/// Every setting of a piece of glass. Lengths are in points.
///
/// Start from a preset and change what you need:
///
/// ```
/// use alovira_core::Material;
/// const ICE: Material = {
///     let mut ice = Material::CLEAR;
///     ice.blur = 1.5;
///     ice.refraction = 30.0;
///     ice
/// };
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Material {
    /// How far the edge bends what lies behind towards the middle.
    pub refraction: f32,
    /// Width of the bent edge.
    pub depth: f32,
    /// How far a thin ring at the outline pulls in what lies outside.
    pub outer_refraction: f32,
    /// Width of that ring.
    pub outer_depth: f32,
    /// Outward bend in a wide zone further in, like the shoulder of a drop.
    pub pinch: f32,
    /// Width of that zone.
    pub pinch_width: f32,
    /// 0 bends all around, 1 bends the left and right sides only.
    pub sideways: f32,
    /// Color fringes, as a fraction of the bend.
    pub dispersion: f32,
    /// 0 spreads the fringes around the outline, 1 keeps them in the corners.
    pub corner_dispersion: f32,
    /// Blur radius of what lies behind.
    pub blur: f32,
    /// Enlarges what lies behind. 1 is the real size.
    pub magnify: f32,
    /// Darkest and brightest value the backdrop is squeezed into on light glass.
    pub light_range: (f32, f32),
    /// The same for dark glass.
    pub dark_range: (f32, f32),
    /// Saturation of the backdrop. 1 leaves it as it is.
    pub saturation: f32,
    /// Strength of the bright edge.
    pub rim: f32,
    /// Width of the bright edge.
    pub rim_width: f32,
    /// Part of the bright edge that shows on every side, whatever the light.
    pub rim_base: f32,
    /// Strength of the thin dark line inside the outline.
    pub dark_edge: f32,
    /// Light from the surroundings that falls onto the edge.
    pub light_spill: f32,
    /// Brightening of the side facing away from the light.
    pub inner_glow: f32,
    /// Darkening of the side facing the light.
    pub inner_shadow: f32,
    /// Opacity of the shadow.
    pub shadow: f32,
    /// Softness of the shadow.
    pub shadow_radius: f32,
    /// How far down the shadow falls.
    pub shadow_offset: f32,
    /// How much the shadow takes the color of the light passing through.
    pub shadow_tint: f32,
    /// Colored glass. The alpha is the strength, a transparent color means none.
    pub tint: Color,
    /// 0 is a flat tint, 1 lets its brightness follow the backdrop.
    pub tint_follow: f32,
    /// How much the theme settings for transparency apply.
    pub responds_to_theme: f32,
    /// How liquid moving glass feels, from rigid (0) to very liquid (1).
    pub liquidity: f32,
    /// What it is made of, if not only of glass.
    pub finish: Finish,
}

impl Default for Material {
    fn default() -> Self {
        Self::REGULAR
    }
}

impl Material {
    /// For controls and bars. Labels stay readable over anything.
    pub const REGULAR: Self = Self {
        refraction: 17.0,
        depth: 13.0,
        outer_refraction: 3.0,
        outer_depth: 4.0,
        pinch: 0.0,
        pinch_width: 20.0,
        sideways: 0.0,
        dispersion: 0.10,
        corner_dispersion: 0.0,
        blur: 4.2,
        magnify: 1.0,
        light_range: (0.62, 1.0),
        dark_range: (0.06, 0.52),
        saturation: 1.45,
        rim: 0.75,
        rim_width: 0.8,
        rim_base: 0.34,
        dark_edge: 0.22,
        light_spill: 0.18,
        inner_glow: 0.16,
        inner_shadow: 0.05,
        shadow: 0.16,
        shadow_radius: 16.0,
        shadow_offset: 6.0,
        shadow_tint: 0.35,
        tint: Color::TRANSPARENT,
        tint_follow: 1.0,
        responds_to_theme: 1.0,
        liquidity: 0.5,
        finish: Finish::GLASS,
    };

    /// For controls over photos and video.
    pub const CLEAR: Self = Self {
        refraction: 24.0,
        depth: 18.0,
        outer_refraction: 4.0,
        dispersion: 0.20,
        blur: 0.5,
        light_range: (0.10, 1.0),
        dark_range: (0.04, 0.92),
        saturation: 1.25,
        rim: 0.85,
        inner_glow: 0.12,
        inner_shadow: 0.07,
        ..Self::REGULAR
    };

    /// For menus, dialogs and panels.
    pub const THICK: Self = Self {
        refraction: 34.0,
        depth: 26.0,
        outer_refraction: 4.0,
        outer_depth: 5.0,
        blur: 11.0,
        light_range: (0.68, 1.0),
        dark_range: (0.09, 0.44),
        saturation: 1.6,
        light_spill: 0.26,
        inner_glow: 0.10,
        shadow: 0.26,
        shadow_radius: 34.0,
        shadow_offset: 14.0,
        ..Self::REGULAR
    };

    /// What the thumb of a slider or switch turns into while it is held.
    pub const LENS: Self = Self {
        refraction: 20.0,
        depth: 9.4,
        outer_refraction: 6.0,
        outer_depth: 1.6,
        dispersion: 0.17,
        blur: 0.0,
        light_range: (0.15, 1.0),
        dark_range: (0.06, 1.0),
        saturation: 1.06,
        rim: 1.0,
        rim_width: 0.75,
        rim_base: 0.06,
        dark_edge: 0.92,
        light_spill: 0.0,
        inner_glow: 0.20,
        inner_shadow: 0.09,
        shadow: 0.17,
        shadow_radius: 9.0,
        shadow_offset: 5.0,
        shadow_tint: 0.95,
        responds_to_theme: 0.0,
        ..Self::REGULAR
    };

    /// The lifted selection of a tab bar.
    pub const BLOB: Self = Self {
        refraction: 24.0,
        depth: 8.0,
        outer_refraction: 0.0,
        outer_depth: 2.0,
        pinch: 6.0,
        pinch_width: 26.0,
        dispersion: 1.2,
        corner_dispersion: 0.3,
        light_range: (0.0, 1.0),
        dark_range: (0.0, 1.0),
        saturation: 1.05,
        rim: 0.55,
        rim_width: 0.6,
        rim_base: 0.12,
        dark_edge: 0.0,
        inner_glow: 0.05,
        inner_shadow: 0.0,
        shadow: 0.13,
        shadow_radius: 11.0,
        shadow_tint: 0.2,
        ..Self::LENS
    };

    /// Bends the labels under [`Material::BLOB`].
    pub const BLOB_LABELS: Self = Self {
        refraction: 23.0,
        depth: 16.0,
        pinch: 0.0,
        sideways: 0.5,
        dispersion: 0.18,
        corner_dispersion: 0.0,
        saturation: 1.0,
        inner_glow: 0.0,
        shadow: 0.0,
        ..Self::BLOB
    };

    /// Glass that only blurs.
    pub const fn blurred(radius: f32) -> Self {
        Self {
            refraction: 0.0,
            depth: 0.1,
            outer_refraction: 0.0,
            outer_depth: 0.1,
            dispersion: 0.0,
            blur: radius,
            light_range: (0.0, 1.0),
            dark_range: (0.0, 1.0),
            saturation: 1.0,
            rim: 0.0,
            rim_base: 0.0,
            dark_edge: 0.0,
            light_spill: 0.0,
            inner_glow: 0.0,
            inner_shadow: 0.0,
            shadow: 0.0,
            shadow_radius: 0.0,
            shadow_offset: 0.0,
            shadow_tint: 0.0,
            responds_to_theme: 0.0,
            ..Self::REGULAR
        }
    }

    /// The same glass in a color. The alpha is the strength.
    pub const fn tinted(self, tint: Color) -> Self {
        Self { tint, ..self }
    }

    /// The same shape and shadow, made of something else.
    pub const fn made_of(self, finish: Finish) -> Self {
        Self { finish, ..self }
    }

    /// Glass that looks the same on something `k` times as large.
    pub fn scaled(self, k: f32) -> Self {
        Self {
            refraction: self.refraction * k,
            depth: self.depth * k,
            outer_refraction: self.outer_refraction * k,
            outer_depth: self.outer_depth * k,
            pinch: self.pinch * k,
            pinch_width: self.pinch_width * k,
            shadow_radius: self.shadow_radius * k,
            shadow_offset: self.shadow_offset * k,
            rim_width: self.rim_width * k.max(1.0).sqrt(),
            ..self
        }
    }

    /// Linear blend towards another material.
    pub fn lerp(self, o: Self, t: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        let pair = |a: (f32, f32), b: (f32, f32)| (mix(a.0, b.0), mix(a.1, b.1));
        Self {
            refraction: mix(self.refraction, o.refraction),
            depth: mix(self.depth, o.depth),
            outer_refraction: mix(self.outer_refraction, o.outer_refraction),
            outer_depth: mix(self.outer_depth, o.outer_depth),
            pinch: mix(self.pinch, o.pinch),
            pinch_width: mix(self.pinch_width, o.pinch_width),
            sideways: mix(self.sideways, o.sideways),
            dispersion: mix(self.dispersion, o.dispersion),
            corner_dispersion: mix(self.corner_dispersion, o.corner_dispersion),
            blur: mix(self.blur, o.blur),
            magnify: mix(self.magnify, o.magnify),
            light_range: pair(self.light_range, o.light_range),
            dark_range: pair(self.dark_range, o.dark_range),
            saturation: mix(self.saturation, o.saturation),
            rim: mix(self.rim, o.rim),
            rim_width: mix(self.rim_width, o.rim_width),
            rim_base: mix(self.rim_base, o.rim_base),
            dark_edge: mix(self.dark_edge, o.dark_edge),
            light_spill: mix(self.light_spill, o.light_spill),
            inner_glow: mix(self.inner_glow, o.inner_glow),
            inner_shadow: mix(self.inner_shadow, o.inner_shadow),
            shadow: mix(self.shadow, o.shadow),
            shadow_radius: mix(self.shadow_radius, o.shadow_radius),
            shadow_offset: mix(self.shadow_offset, o.shadow_offset),
            shadow_tint: mix(self.shadow_tint, o.shadow_tint),
            tint: self.tint.lerp(o.tint, t),
            tint_follow: mix(self.tint_follow, o.tint_follow),
            responds_to_theme: mix(self.responds_to_theme, o.responds_to_theme),
            liquidity: mix(self.liquidity, o.liquidity),
            finish: self.finish.lerp(o.finish, t),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blending_ends_on_both_materials() {
        let (a, b) = (Material::REGULAR, Material::THICK.tinted(Color::RED));
        assert_eq!(a.lerp(b, 0.0), Material { tint: a.lerp(b, 0.0).tint, ..a });
        assert_eq!(a.lerp(b, 0.0).tint.a, 0.0);
        assert!((a.lerp(b, 1.0).refraction - b.refraction).abs() < 1e-4);
        let half = a.lerp(b, 0.5).tint;
        assert_eq!((half.r, half.a), (Color::RED.r, 0.5), "fading in a tint keeps its color");
    }
}
