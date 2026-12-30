//! What lies below text, which decides the colors that can be read on it.

use crate::color::Color;

/// What widgets are drawn on. It decides their colors, and whether they bring their own
/// glass: glass on glass would muddy both.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Surface {
    /// Whether it is glass.
    pub glass: bool,
    /// 0 is light, 1 is dark.
    pub darkness: f32,
    /// Colors that stand out more. Every [`Ui`](crate::Ui) takes it from
    /// [`Theme::increase_contrast`](crate::Theme::increase_contrast).
    pub contrast: bool,
    /// Color of text on light and on dark, instead of nearly black and white. Every [`Ui`](crate::Ui)
    /// takes it from [`Theme::ink`](crate::Theme::ink).
    pub ink: Option<[Color; 2]>,
}

impl Surface {
    /// Something that one cannot see through, of some darkness.
    pub const fn solid(darkness: f32) -> Self {
        Self { glass: false, darkness, contrast: false, ink: None }
    }

    /// Glass of some darkness.
    pub const fn glass(darkness: f32) -> Self {
        Self { glass: true, darkness, contrast: false, ink: None }
    }

    fn pick(self, light: Color, dark: Color) -> Color {
        light.lerp(dark, self.darkness.clamp(0.0, 1.0))
    }

    /// Black on light and white on dark, as strong as given for each, or as the last number with
    /// more contrast.
    fn ink(self, light: f32, dark: f32, strong: f32) -> Color {
        let (light, dark) = if self.contrast { (strong, strong) } else { (light, dark) };
        let [black, white] = self.ink.unwrap_or([Color::BLACK, Color::WHITE]);
        self.pick(black.alpha(light), white.alpha(dark))
    }

    /// Color of text.
    pub fn text(self) -> Color {
        if self.contrast {
            return self.pick(Color::BLACK, Color::WHITE);
        }
        let [black, white] = self.ink.unwrap_or([Color::gray(0.04), Color::gray(0.99)]);
        self.pick(black, white)
    }

    /// Color of less important text.
    pub fn secondary(self) -> Color {
        self.ink(0.52, 0.62, 0.8)
    }

    /// Color of hints.
    pub fn tertiary(self) -> Color {
        self.ink(0.46, 0.44, 0.62)
    }

    /// Color of tracks, wells and hovered rows.
    pub fn fill(self) -> Color {
        self.ink(0.085, 0.13, 0.17)
    }

    /// Color of selections and of a switch that is off.
    pub fn strong_fill(self) -> Color {
        self.ink(0.15, 0.22, 0.42)
    }

    /// Color of thin lines between things.
    pub fn separator(self) -> Color {
        self.ink(0.10, 0.14, 0.5)
    }

    /// Color of a thumb at rest.
    pub fn thumb(self) -> Color {
        self.pick(Color::WHITE, Color::gray(0.96))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_contrasts_with_its_surface() {
        for (darkness, paper) in [(0.0, Color::gray(0.95)), (1.0, Color::gray(0.1))] {
            let s = Surface::solid(darkness);
            assert!(s.text().contrast(paper) > 12.0);
            let on_paper = |c: Color| paper.lerp(c.alpha(1.0), c.a).contrast(paper);
            assert!(on_paper(s.secondary()) >= 3.8, "{}", on_paper(s.secondary()));
            assert!(on_paper(s.tertiary()) >= 3.0, "{}", on_paper(s.tertiary()));
            assert!(on_paper(s.tertiary()) < on_paper(s.secondary()));
        }
    }
}
