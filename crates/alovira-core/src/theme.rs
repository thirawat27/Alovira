//! Colors, sizes and materials shared by all widgets.

mod check;
#[cfg(feature = "theme-files")]
mod file;
mod own;
mod parts;
mod style;
mod surface;

pub use self::check::ThemeProblem;
#[cfg(feature = "theme-files")]
pub use self::file::{ThemeError, ThemeFile};
pub use self::own::{Own, OwnColor, OwnNumber};
pub use self::parts::{Part, PartLook, Parts};
pub use self::style::{FieldForm, Style};
pub use self::surface::Surface;
use crate::color::Color;
use crate::finish::Finish;
use crate::geometry::{CornerShape, Corners, Vec2};
use crate::material::Material;
use crate::spring::Motion;
use crate::text::{Font, TextStyle, Weight};
use crate::ui::Breakpoints;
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
    /// How round switches, sliders, chips and badges are, which stay round whatever
    /// [`Theme::roundness`] says. 1 is a half circle at the end, 0 has square corners.
    pub pill_roundness: f32,
    /// How corners are made: rounded, cut off or curved inwards. Circles by nature stay circles.
    pub corner_shape: CornerShape,
    /// Room inside of rows, cards and controls, as a multiple of the usual. Less shows more at once.
    pub density: f32,
    /// How text fields look.
    pub fields: FieldForm,
    /// Looks of single kinds of widgets, such as cards with other corners than buttons.
    pub parts: Parts,
    /// What the theme says about the values of the program, see [`OwnColor`]. [`Theme::set_color`] adds
    /// to it.
    pub own: Own,
    /// Color of the window behind everything, light and dark. `None` is a gray one.
    pub background: Option<[Color; 2]>,
    /// Color of text on light and on dark. `None` is nearly black and nearly white.
    pub ink: Option<[Color; 2]>,
    /// Font family of all text. Several can be named with commas between them, and the first that is
    /// installed counts. `None` is the one of the system. A font that is not installed comes
    /// from its file, see [`TextEngine::add_font`](crate::TextEngine::add_font), and does nothing
    /// before.
    pub font: Option<String>,
    /// Font family of code.
    pub mono_font: Option<String>,
    /// Font family of headings, instead of [`Theme::font`].
    pub title_font: Option<String>,
    /// Font families for letters that the font of a text does not have, the best first, such as one for
    /// Thai beside one that only has Latin letters. After them come those of the system.
    pub fallback_fonts: Vec<String>,
    /// What widgets say by themselves.
    pub words: &'static Words,
    /// The window is read from the right, as in Arabic and Hebrew. Everything changes sides then, and only
    /// what reads the same everywhere does not, such as text, pictures, maps, charts and code. See
    /// [`Ui::left_to_right`](crate::Ui::left_to_right) for parts of your own.
    pub right_to_left: bool,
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
    /// Height of a line of text, captions and headings, as a multiple of the font size. Some fonts need
    /// more than the usual 1.28.
    pub line_height: f32,
    /// The widths at which layouts that follow their room change.
    pub breakpoints: Breakpoints,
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
            pill_roundness: 1.0,
            corner_shape: CornerShape::Smooth,
            density: 1.0,
            fields: FieldForm::Box,
            parts: Parts::USUAL,
            own: Own::default(),
            background: None,
            ink: None,
            font: None,
            mono_font: None,
            title_font: None,
            fallback_fonts: Vec::new(),
            words: &Words::ENGLISH,
            right_to_left: false,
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
            line_height: TextStyle::LINE_HEIGHT,
            breakpoints: Breakpoints::new(600.0, 960.0),
        }
    }
}

impl Theme {
    /// The tint that the materials are made for.
    pub const DEFAULT_GLASS_TINT: f32 = 0.35;

    /// Color of the window behind everything, light and dark, without a background. Both leave glass
    /// room to be brighter and darker than they are.
    pub(crate) const PAGE: [Color; 2] = [Color::gray(0.85), Color::gray(0.11)];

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

    /// Puts a line around all widgets, with its color in light and in dark surroundings, whatever they are made
    /// of. 0 takes it away. [`Theme::made_of`] brings the line of the finish back.
    pub fn bordered(mut self, width: f32, light: Color, dark: Color) -> Self {
        for m in [&mut self.regular, &mut self.clear, &mut self.thick] {
            m.finish = m.finish.bordered(width, light, dark);
        }
        self
    }

    /// Changes the whole look: shapes, colors, borders, shadows, room and motion. What belongs to the
    /// user stays, such as light or dark, the language and what makes things easier to read.
    ///
    /// ```
    /// use alovira_core::{Style, Theme};
    /// let theme = Theme::dark().styled(&Style::TERMINAL);
    /// assert!(theme.dark && theme.roundness == 0.0);
    /// ```
    pub fn styled(mut self, style: &Style) -> Self {
        style.apply(&mut self);
        self
    }

    /// Color of the window behind everything, light or dark like the theme.
    pub fn page_color(&self) -> Color {
        let [light, dark] = self.background.unwrap_or(Self::PAGE);
        if self.dark { dark } else { light }
    }

    /// Whether widgets are drawn without glass, light and edges, as with a [`Finish::flat`].
    pub fn is_flat(&self) -> bool {
        self.regular.finish.flat
    }

    /// The corners of something that is round at both ends, such as a switch, as far as
    /// [`Theme::pill_roundness`] lets it.
    pub fn pill(&self, size: Vec2) -> Corners {
        let k = self.pill_roundness;
        if !(0.0..1.0).contains(&k) {
            let c = if k < 0.0 { Corners::Sharp } else { Corners::Capsule };
            return c.shaped(self.corner_shape, size);
        }
        Corners::Round(0.5 * size.x.min(size.y).max(0.0) * k).shaped(self.corner_shape, size)
    }

    /// A length inside of a widget with the [`Theme::density`].
    pub fn dense(&self, length: f32) -> f32 {
        if self.density == 1.0 || !self.density.is_finite() {
            return length;
        }
        (length * self.density.clamp(0.5, 2.0)).round()
    }

    /// Style of text.
    pub fn body(&self) -> TextStyle {
        TextStyle::new(self.body_size).line_height(self.line_height)
    }

    /// Style of small text.
    pub fn caption(&self) -> TextStyle {
        TextStyle::new(self.caption_size).line_height(self.line_height)
    }

    /// Style of headings.
    pub fn title(&self) -> TextStyle {
        self.heading(self.title_size)
    }

    /// Style of a heading of another size, in the font of headings.
    pub fn heading(&self, size: f32) -> TextStyle {
        let font = self.title_font.as_deref().map(Font::named);
        let style = TextStyle::new(size).weight(Weight::Bold).line_height(self.line_height);
        TextStyle { font, ..style }
    }

    /// The corners to use instead of these for a shape of `size`, as round as the theme wants.
    pub fn corners(&self, corners: impl Into<Corners>, size: Vec2) -> Corners {
        corners.into().rounded(self.roundness, size).shaped(self.corner_shape, size)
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
        Surface { contrast: self.increase_contrast, ink: self.ink, ..Surface::solid(darkness) }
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
    fn a_line_goes_around_all_widgets() {
        let t = Theme::default().bordered(2.0, Color::RED, Color::BLUE);
        assert!([t.regular, t.clear, t.thick].iter().all(|m| m.finish.border == 2.0));
        assert!(t.regular.finish.is_glass());
        assert_eq!(t.made_of(Finish::GLASS), Theme::default());
    }

    #[test]
    fn corners_are_made_in_the_shape_of_the_theme() {
        let size = Vec2::new(100.0, 40.0);
        let of = |corner_shape| Theme { corner_shape, ..Theme::default() };
        assert_eq!(of(CornerShape::Round).corners(8.0, size), Corners::Round(8.0));
        assert_eq!(of(CornerShape::Round).pill(size), Corners::Capsule);
        let cut = of(CornerShape::Cut);
        assert_eq!(cut.corners(8.0, size), Corners::Cut(8.0));
        assert_eq!(cut.pill(size), Corners::Cut(12.0), "no diamond");
        assert_eq!(of(CornerShape::Scoop).corners(30.0, size), Corners::Scoop(10.0));
        // What somebody chose stays.
        let own = Corners::Each([8.0, 0.0, 8.0, 0.0]);
        assert_eq!(cut.corners(own, size), own);
        assert_eq!(cut.corners(Corners::Sharp, size), Corners::Sharp);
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
