//! Colors, sizes and materials shared by all widgets.

use crate::color::Color;
use crate::finish::Finish;
use crate::geometry::{Corners, Vec2};
use crate::material::Material;
use crate::spring::Motion;
use crate::text::{TextStyle, Weight};
use crate::words::Words;

/// The look of the whole window.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Theme {
    /// Dark content. Small glass decides for itself from what lies behind it.
    pub dark: bool,
    /// Color of the main button, links and the keyboard focus.
    pub accent: Color,
    /// Color of what is good to know.
    pub info: Color,
    /// Color of what worked, and of switches that are on.
    pub success: Color,
    /// Color of what needs care.
    pub warning: Color,
    /// Color of what failed, and of what cannot be undone.
    pub danger: Color,
    /// How round buttons, fields, cards and menus are. 1 is the usual, 0 has square corners. What is
    /// a circle by its nature, such as a radio button or a thumb, stays one.
    pub roundness: f32,
    /// Font family of all text. `None` is the one of the system. A font that is not installed comes
    /// from its file, see [`TextEngine::add_font`](crate::TextEngine::add_font), and does nothing
    /// before.
    pub font: Option<String>,
    /// Font family of code.
    pub mono_font: Option<String>,
    /// What widgets say by themselves.
    pub words: &'static Words,
    /// 0 is the clearest glass, 1 is fully tinted.
    pub glass_tint: f32,
    /// Small glass switches between light and dark with its backdrop.
    pub adaptive: bool,
    /// Denser surfaces.
    pub reduce_transparency: bool,
    /// Short motion without overshoot or deformation.
    pub reduce_motion: bool,
    /// How fast everything moves. 1 is the usual speed, 2 is twice as fast. What the user drags
    /// always stays with the pointer.
    pub motion_speed: f32,
    /// How much motion overshoots. 1 is the usual amount, 0 stops without any.
    pub motion_bounce: f32,
    /// Stronger edges, lines and text.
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
            info: Color::BLUE,
            success: Color::GREEN,
            warning: Color::ORANGE,
            danger: Color::RED,
            roundness: 1.0,
            font: None,
            mono_font: None,
            words: &Words::ENGLISH,
            glass_tint: Self::DEFAULT_GLASS_TINT,
            adaptive: true,
            reduce_transparency: false,
            reduce_motion: false,
            motion_speed: 1.0,
            motion_bounce: 1.0,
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

    /// The corners to use instead of these for a shape of `size`, as round as the theme wants.
    pub fn corners(&self, corners: impl Into<Corners>, size: Vec2) -> Corners {
        let (corners, k) = (corners.into(), self.roundness);
        if k == 1.0 || !k.is_finite() {
            return corners;
        }
        let k = k.max(0.0);
        match corners {
            Corners::Sharp => Corners::Sharp,
            Corners::Round(r) => Corners::Round(r * k),
            Corners::Smooth(r) => Corners::Smooth(r * k),
            Corners::Capsule if k > 1.0 => Corners::Capsule,
            Corners::Capsule => Corners::Smooth(corners.radius(size) * k),
        }
    }

    /// The motion to use instead of this one, with the speed and the bounce of the theme, and calm
    /// with [`Theme::reduce_motion`].
    pub fn motion(&self, m: Motion) -> Motion {
        let mut damping = m.damping;
        if damping < 1.0 && self.motion_bounce != 1.0 && self.motion_bounce.is_finite() {
            // Less than this would swing for many seconds.
            damping = (1.0 - (1.0 - damping) * self.motion_bounce.max(0.0)).max(damping.min(0.2));
        }
        let m = Motion::new(m.response / self.speed(), damping);
        if self.reduce_motion { m.calm() } else { m }
    }

    /// [`Theme::motion_speed`] without the numbers that would stop everything.
    pub(crate) fn speed(&self) -> f32 {
        if self.motion_speed.is_nan() { 1.0 } else { self.motion_speed.clamp(0.1, 10.0) }
    }

    /// What widgets lie on when the surface has this finish.
    pub fn surface_of(&self, finish: &Finish) -> Surface {
        Surface { glass: finish.is_glass(), ..self.content() }
    }

    /// Surface of content without glass.
    pub fn content(&self) -> Surface {
        let darkness = if self.dark { 1.0 } else { 0.0 };
        Surface { glass: false, darkness, contrast: self.increase_contrast }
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
#[non_exhaustive]
pub struct Surface {
    /// Whether it is glass.
    pub glass: bool,
    /// 0 is light, 1 is dark.
    pub darkness: f32,
    /// Colors that stand out more. Every [`Ui`](crate::Ui) takes it from
    /// [`Theme::increase_contrast`].
    pub contrast: bool,
}

impl Surface {
    /// Something that one cannot see through, of some darkness.
    pub const fn solid(darkness: f32) -> Self {
        Self { glass: false, darkness, contrast: false }
    }

    /// Glass of some darkness.
    pub const fn glass(darkness: f32) -> Self {
        Self { glass: true, darkness, contrast: false }
    }

    fn pick(self, light: Color, dark: Color) -> Color {
        light.lerp(dark, self.darkness.clamp(0.0, 1.0))
    }

    /// Black on light and white on dark, as strong as given for each, or as the last number with
    /// more contrast.
    fn ink(self, light: f32, dark: f32, strong: f32) -> Color {
        let (light, dark) = if self.contrast { (strong, strong) } else { (light, dark) };
        self.pick(Color::BLACK.alpha(light), Color::WHITE.alpha(dark))
    }

    /// Color of text.
    pub fn text(self) -> Color {
        if self.contrast {
            return self.pick(Color::BLACK, Color::WHITE);
        }
        self.pick(Color::gray(0.04), Color::gray(0.99))
    }

    /// Color of less important text.
    pub fn secondary(self) -> Color {
        self.ink(0.52, 0.62, 0.8)
    }

    /// Color of hints.
    pub fn tertiary(self) -> Color {
        self.ink(0.30, 0.36, 0.62)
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
    fn motion_follows_the_speed_and_the_bounce() {
        let theme =
            |motion_speed, motion_bounce| Theme { motion_speed, motion_bounce, ..Theme::default() };
        let all = [Motion::SNAP, Motion::SMOOTH, Motion::PRESS, Motion::BOUNCY];
        for m in all {
            assert_eq!(theme(2.0, 1.0).motion(m).response, m.response / 2.0);
            assert!((theme(1.0, 1.0).motion(m).damping - m.damping).abs() < 1e-6);
            assert_eq!(theme(1.0, 0.0).motion(m).damping, 1.0);
            let calm = Theme { reduce_motion: true, ..theme(0.5, 3.0) }.motion(m);
            assert!(calm.damping == 1.0 && calm.response <= 0.25);
            for odd in [0.0, -1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
                let m = theme(odd, odd).motion(m);
                assert!(m.response.is_finite() && m.response > 0.0, "{odd} {m:?}");
                assert!((0.2..=1.0).contains(&m.damping), "{odd} {m:?}");
            }
        }
        assert!(theme(1.0, 1.5).motion(Motion::BOUNCY).damping < Motion::BOUNCY.damping);
        let loose = Motion::new(0.3, 0.05);
        assert_eq!(theme(1.0, 9.0).motion(loose).damping, 0.05, "not stiffer than it was");
    }

    #[test]
    fn corners_follow_the_roundness() {
        let of = |roundness, c| {
            Theme { roundness, ..Theme::default() }.corners(c, Vec2::new(100.0, 40.0))
        };
        for c in [Corners::Sharp, Corners::Round(8.0), Corners::Smooth(8.0), Corners::Capsule] {
            assert_eq!(of(1.0, c), c);
            assert_eq!(of(f32::NAN, c), c);
            assert_eq!(of(0.0, c).radius(Vec2::new(100.0, 40.0)), 0.0);
            assert_eq!(of(-1.0, c).radius(Vec2::new(100.0, 40.0)), 0.0);
        }
        assert_eq!(of(0.5, Corners::Capsule), Corners::Smooth(10.0));
        assert_eq!(of(2.0, Corners::Capsule), Corners::Capsule);
        assert_eq!(of(2.0, Corners::Round(8.0)), Corners::Round(16.0));
    }

    #[test]
    fn text_contrasts_with_its_surface() {
        for (darkness, paper) in [(0.0, Color::gray(0.95)), (1.0, Color::gray(0.1))] {
            let s = Surface { glass: false, darkness, contrast: false };
            assert!(s.text().contrast(paper) > 12.0);
        }
    }

    #[test]
    fn more_contrast_makes_everything_readable() {
        // What a translucent color looks like on paper.
        let on = |c: Color, paper: Color| paper.lerp(c.alpha(1.0), c.a);
        for dark in [false, true] {
            let theme = Theme { dark, increase_contrast: true, ..Theme::default() };
            let (s, paper) = (theme.content(), Color::gray(if dark { 0.1 } else { 0.95 }));
            let usual = Surface { contrast: false, ..s };
            let contrast = |c: Color| on(c, paper).contrast(paper);
            // The numbers that WCAG asks of small text and of what is not text.
            assert!(contrast(s.secondary()) >= 7.0, "{}", contrast(s.secondary()));
            assert!(contrast(s.tertiary()) >= 4.5, "{}", contrast(s.tertiary()));
            assert!(contrast(s.separator()) >= 3.0, "{}", contrast(s.separator()));
            for f in [Surface::text, Surface::fill, Surface::strong_fill] {
                assert!(contrast(f(s)) > contrast(f(usual)));
            }
        }
    }
}
