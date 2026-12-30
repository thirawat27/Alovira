//! What a surface is made of when it is not only glass.

use crate::color::Color;
use crate::geometry::{Vec2, vec2};

/// The stuff of a surface: paper, rubber, ceramic and so on.
///
/// A [`Material`](crate::Material) is glass until it gets a finish. The shape, the shadow and
/// the way it reacts to a press stay the same, so every widget can be made of everything:
///
/// ```
/// use alovira_core::{Finish, Material, Theme};
/// const FOIL: Material = Material::REGULAR.made_of(Finish::HOLOGRAM);
/// let everything = Theme::dark().made_of(Finish::PAPER);
/// ```
///
/// Lengths are in points. Nothing is copied or blurred for finishes that hide what is behind
/// them, so most are cheaper to draw than glass.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Finish {
    /// How much of the glass it covers. 0 is only glass, 1 hides what lies behind.
    pub cover: f32,
    /// Color in light surroundings.
    pub light: Color,
    /// Color in dark surroundings.
    pub dark: Color,
    /// Strength of woven threads.
    pub weave: f32,
    /// Width of a thread.
    pub weave_size: f32,
    /// Strength of the reflection on a smooth coat.
    pub gloss: f32,
    /// Light and shade on the edge that make it look raised.
    pub bevel: f32,
    /// Width of that edge.
    pub bevel_width: f32,
    /// Strength of rainbow colors that wander with the light.
    pub rainbow: f32,
    /// Draws nothing but its color, its border and its shadows, without light, gloss and edges. That is
    /// what a [`Style`](crate::Style) without glass is made of, and the cheapest of all.
    pub flat: bool,
    /// Width of the line around it. Shapes of glass that flow into each other have none.
    pub border: f32,
    /// Color of that line in light and in dark surroundings.
    pub border_colors: [Color; 2],
    /// The shadows of something flat, from back to front.
    pub shadows: [Shadow; 2],
}

/// A shadow of something flat, see [`Finish::shadows`]. It is hard with a radius of 0, and one that is bright
/// looks like light.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Shadow {
    /// How far it falls to the right and down.
    pub offset: Vec2,
    /// How soft it is.
    pub radius: f32,
    /// Its color in light and in dark surroundings.
    pub colors: [Color; 2],
}

impl Shadow {
    /// Nothing.
    pub const NONE: Self = Self::new(vec2(0.0, 0.0), 0.0, [Color::TRANSPARENT; 2]);

    /// A shadow that falls to the right and down, with its color in light and in dark surroundings.
    pub const fn new(offset: Vec2, radius: f32, colors: [Color; 2]) -> Self {
        Self { offset, radius, colors }
    }

    /// Its color between light (0) and dark (1) surroundings.
    pub fn color(&self, darkness: f32) -> Color {
        self.colors[0].lerp(self.colors[1], darkness.clamp(0.0, 1.0))
    }
}

impl Default for Finish {
    fn default() -> Self {
        Self::GLASS
    }
}

impl Finish {
    /// Nothing but glass.
    pub const GLASS: Self = Self {
        cover: 0.0,
        light: Color::gray(0.95),
        dark: Color::gray(0.14),
        weave: 0.0,
        weave_size: 2.5,
        gloss: 0.0,
        bevel: 0.0,
        bevel_width: 1.5,
        rainbow: 0.0,
        flat: false,
        border: 0.0,
        border_colors: [Color::TRANSPARENT; 2],
        shadows: [Shadow::NONE; 2],
    };

    /// Any color without a pattern.
    pub const fn plain(light: Color, dark: Color) -> Self {
        Self { cover: 1.0, light, dark, bevel: 0.3, ..Self::GLASS }
    }

    /// A color and nothing else, for light and for dark surroundings.
    pub const fn flat(light: Color, dark: Color) -> Self {
        Self { cover: 1.0, light, dark, flat: true, ..Self::GLASS }
    }

    /// The same with a line around it, with its color in light and in dark surroundings.
    pub const fn bordered(self, width: f32, light: Color, dark: Color) -> Self {
        Self { border: width, border_colors: [light, dark], ..self }
    }

    /// The same with shadows, the lowest first. Only what is [`Finish::flat`] shows them.
    pub const fn shadowed(self, shadows: [Shadow; 2]) -> Self {
        Self { shadows, ..self }
    }

    /// Uncoated paper.
    pub const PAPER: Self = Self {
        bevel: 0.16,
        bevel_width: 1.0,
        ..Self::plain(Color::rgb(0.965, 0.95, 0.915), Color::rgb(0.175, 0.17, 0.16))
    };

    /// Soft rubber without shine.
    pub const RUBBER: Self = Self {
        gloss: 0.16,
        bevel: 0.45,
        bevel_width: 5.0,
        ..Self::plain(Color::rgb(0.87, 0.87, 0.875), Color::rgb(0.14, 0.14, 0.145))
    };

    /// Milky acrylic. The only one of these that still lets some light through.
    pub const ACRYLIC: Self = Self {
        cover: 0.62,
        bevel: 0.25,
        bevel_width: 1.0,
        ..Self::plain(Color::rgb(0.95, 0.96, 0.98), Color::rgb(0.14, 0.15, 0.17))
    };

    /// Foil that shows another color from every side.
    pub const HOLOGRAM: Self = Self {
        gloss: 0.35,
        bevel: 0.6,
        rainbow: 1.0,
        ..Self::plain(Color::rgb(0.90, 0.905, 0.92), Color::rgb(0.17, 0.17, 0.19))
    };

    /// Glazed ceramic.
    pub const CERAMIC: Self = Self {
        gloss: 0.9,
        bevel: 0.5,
        bevel_width: 6.0,
        ..Self::plain(Color::rgb(0.965, 0.96, 0.945), Color::rgb(0.11, 0.125, 0.15))
    };

    /// Woven fabric.
    pub const FABRIC: Self = Self {
        weave: 0.14,
        weave_size: 2.0,
        bevel: 0.2,
        bevel_width: 2.0,
        ..Self::plain(Color::rgb(0.87, 0.86, 0.83), Color::rgb(0.21, 0.22, 0.25))
    };

    /// All of them, with their names.
    pub const ALL: [(&'static str, Self); 7] = [
        ("Glass", Self::GLASS),
        ("Paper", Self::PAPER),
        ("Rubber", Self::RUBBER),
        ("Acrylic", Self::ACRYLIC),
        ("Hologram", Self::HOLOGRAM),
        ("Ceramic", Self::CERAMIC),
        ("Fabric", Self::FABRIC),
    ];

    /// The same stuff in other colors.
    pub const fn colored(self, light: Color, dark: Color) -> Self {
        Self { light, dark, ..self }
    }

    /// Whether nothing behind it can be seen.
    pub fn is_opaque(&self) -> bool {
        self.cover >= 0.999
    }

    /// Whether it looks like glass more than like something else. Such surfaces may turn light
    /// or dark with their backdrop, and widgets on them do without a surface of their own.
    pub fn is_glass(&self) -> bool {
        self.cover < 0.5
    }

    /// Its color between light (0) and dark (1) surroundings.
    pub fn color(&self, darkness: f32) -> Color {
        self.light.lerp(self.dark, darkness.clamp(0.0, 1.0))
    }

    /// The finish of what is held on something made of this. It is a lens only where there is glass.
    pub(crate) fn of_lens(self) -> Self {
        if self.flat { self } else { Self::GLASS }
    }

    /// Color of its border between light (0) and dark (1) surroundings.
    pub fn border_color(&self, darkness: f32) -> Color {
        self.border_colors[0].lerp(self.border_colors[1], darkness.clamp(0.0, 1.0))
    }

    /// Linear blend towards another finish.
    pub fn lerp(self, o: Self, t: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Self {
            cover: mix(self.cover, o.cover),
            light: self.light.lerp(o.light, t),
            dark: self.dark.lerp(o.dark, t),
            weave: mix(self.weave, o.weave),
            weave_size: mix(self.weave_size, o.weave_size),
            gloss: mix(self.gloss, o.gloss),
            bevel: mix(self.bevel, o.bevel),
            bevel_width: mix(self.bevel_width, o.bevel_width),
            rainbow: mix(self.rainbow, o.rainbow),
            flat: if t < 0.5 { self.flat } else { o.flat },
            border: mix(self.border, o.border),
            border_colors: [0, 1].map(|i| self.border_colors[i].lerp(o.border_colors[i], t)),
            shadows: [0, 1].map(|i| {
                let (a, b) = (self.shadows[i], o.shadows[i]);
                Shadow {
                    offset: a.offset.lerp(b.offset, t),
                    radius: mix(a.radius, b.radius),
                    colors: [0, 1].map(|n| a.colors[n].lerp(b.colors[n], t)),
                }
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Surface;

    #[test]
    fn labels_are_readable_on_every_finish() {
        for (name, f) in Finish::ALL.iter().skip(1) {
            for darkness in [0.0, 1.0] {
                let ink = Surface::glass(darkness).text();
                let contrast = ink.contrast(f.color(darkness));
                assert!(contrast > 7.0, "{name} at {darkness} has {contrast}");
            }
        }
    }

    #[test]
    fn blending_ends_on_both() {
        let (a, b) = (Finish::CERAMIC, Finish::PAPER);
        assert_eq!(a.lerp(b, 0.0), a);
        assert_eq!(a.lerp(a, 0.5), a);
        assert!((a.lerp(b, 1.0).bevel_width - b.bevel_width).abs() < 1e-5);
    }
}
