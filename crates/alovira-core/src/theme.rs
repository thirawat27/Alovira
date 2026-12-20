//! Colors, sizes and materials shared by all widgets.

use crate::color::Color;
use crate::finish::Finish;
use crate::material::Material;
use crate::text::{TextStyle, Weight};

/// The look of the whole window.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    /// Dark content. Small glass decides for itself from what lies behind it.
    pub dark: bool,
    /// Color of the main button, links and the keyboard focus.
    pub accent: Color,
    /// 0 is the clearest glass, 1 is fully tinted.
    pub glass_tint: f32,
    /// Small glass switches between light and dark with its backdrop.
    pub adaptive: bool,
    /// Denser surfaces.
    pub reduce_transparency: bool,
    /// Short motion without overshoot or deformation.
    pub reduce_motion: bool,
    /// Stronger edges.
    pub increase_contrast: bool,
    /// Glass of controls and bars.
    pub regular: Material,
    /// Glass of controls over photos.
    pub clear: Material,
    /// Glass of menus, dialogs and panels.
    pub thick: Material,
    /// Glass of lifted thumbs.
    pub lens: Material,
    /// Glass of the lifted selection of a tab bar.
    pub blob: Material,
    /// Glass that bends the labels under that selection.
    pub blob_labels: Material,
    /// Height of a button.
    pub control_height: f32,
    /// Gap between widgets.
    pub spacing: f32,
    /// Font size of text.
    pub body_size: f32,
    /// Font size of captions.
    pub caption_size: f32,
    /// Font size of headings.
    pub title_size: f32,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            dark: false,
            accent: Color::BLUE,
            glass_tint: Self::DEFAULT_GLASS_TINT,
            adaptive: true,
            reduce_transparency: false,
            reduce_motion: false,
            increase_contrast: false,
            regular: Material::REGULAR,
            clear: Material::CLEAR,
            thick: Material::THICK,
            lens: Material::LENS,
            blob: Material::BLOB,
            blob_labels: Material::BLOB_LABELS,
            control_height: 36.0,
            spacing: 10.0,
            body_size: 14.0,
            caption_size: 12.0,
            title_size: 24.0,
        }
    }
}

impl Theme {
    /// The tint that the materials are made for.
    pub const DEFAULT_GLASS_TINT: f32 = 0.35;

    /// The default look on dark content.
    pub fn dark() -> Self {
        Self { dark: true, ..Self::default() }
    }

    /// Makes all widgets of something else than glass. What lifts off while it is held, such as
    /// the thumb of a slider, stays a lens.
    pub fn made_of(mut self, finish: Finish) -> Self {
        for m in [&mut self.regular, &mut self.clear, &mut self.thick] {
            m.finish = finish;
        }
        self
    }

    /// Style of text.
    pub fn body(&self) -> TextStyle {
        TextStyle::new(self.body_size)
    }

    /// Style of small text.
    pub fn caption(&self) -> TextStyle {
        TextStyle::new(self.caption_size)
    }

    /// Style of headings.
    pub fn title(&self) -> TextStyle {
        TextStyle::new(self.title_size).weight(Weight::Bold)
    }

    /// What widgets lie on when the surface has this finish.
    pub fn surface_of(&self, finish: &Finish) -> Surface {
        Surface { glass: finish.is_glass(), darkness: if self.dark { 1.0 } else { 0.0 } }
    }

    /// Surface of content without glass.
    pub fn content(&self) -> Surface {
        Surface { glass: false, darkness: if self.dark { 1.0 } else { 0.0 } }
    }

    /// How far the tint setting lies above its default, 0 to 1.
    pub fn extra_tint(&self) -> f32 {
        if self.reduce_transparency {
            return 1.0;
        }
        let d = Self::DEFAULT_GLASS_TINT;
        ((self.glass_tint - d) / (1.0 - d)).clamp(0.0, 1.0)
    }
}

/// What widgets are drawn on. It decides their colors, and whether they bring their own
/// glass: glass on glass would muddy both.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    /// Whether it is glass.
    pub glass: bool,
    /// 0 is light, 1 is dark.
    pub darkness: f32,
}

impl Surface {
    /// Glass of some darkness.
    pub const fn glass(darkness: f32) -> Self {
        Self { glass: true, darkness }
    }

    fn pick(self, light: Color, dark: Color) -> Color {
        light.lerp(dark, self.darkness.clamp(0.0, 1.0))
    }

    /// Color of text.
    pub fn text(self) -> Color {
        self.pick(Color::gray(0.04), Color::gray(0.99))
    }

    /// Color of less important text.
    pub fn secondary(self) -> Color {
        self.pick(Color::BLACK.alpha(0.52), Color::WHITE.alpha(0.62))
    }

    /// Color of hints.
    pub fn tertiary(self) -> Color {
        self.pick(Color::BLACK.alpha(0.30), Color::WHITE.alpha(0.36))
    }

    /// Color of tracks, wells and hovered rows.
    pub fn fill(self) -> Color {
        self.pick(Color::BLACK.alpha(0.085), Color::WHITE.alpha(0.13))
    }

    /// Color of selections and of a switch that is off.
    pub fn strong_fill(self) -> Color {
        self.pick(Color::BLACK.alpha(0.15), Color::WHITE.alpha(0.22))
    }

    /// Color of thin lines between things.
    pub fn separator(self) -> Color {
        self.pick(Color::BLACK.alpha(0.10), Color::WHITE.alpha(0.14))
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
            let s = Surface { glass: false, darkness };
            assert!(s.text().contrast(paper) > 12.0);
        }
    }
}
