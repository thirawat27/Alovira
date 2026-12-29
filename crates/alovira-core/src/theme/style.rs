//! Whole looks for a window.

use super::{Parts, Theme};
use crate::color::Color;
use crate::finish::{Finish, Shadow};
use crate::geometry::{CornerShape, vec2};
use crate::material::Material;

/// How text fields look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FieldForm {
    /// A box, made of the same as buttons.
    #[default]
    Box,
    /// Only a line below the text.
    Line,
}

/// A whole look: what everything is made of, how round, tight and lively it is, and its colors in light
/// and in dark.
///
/// ```
/// use alovira_core::{Color, Style, Theme};
///
/// const OURS: Style = {
///     let mut style = Style::BOLD;
///     style.name = "Ours";
///     style.accent = Some(Color::hex(0x7A3BFF));
///     style.roundness = 1.0;
///     style
/// };
/// let theme = Theme::default().styled(&OURS);
/// ```
///
/// Give it to [`Theme::styled`] at the start or at any time later. A field of the theme that is set
/// afterwards changes only that.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Style {
    /// Its name, for a list to choose from.
    pub name: &'static str,
    /// What controls and cards are made of.
    pub controls: Finish,
    /// What menus, dialogs and panels are made of.
    pub panels: Finish,
    /// [`Theme::background`].
    pub background: Option<[Color; 2]>,
    /// [`Theme::ink`].
    pub ink: Option<[Color; 2]>,
    /// [`Theme::accent`]. `None` leaves the one of the program.
    pub accent: Option<Color>,
    /// [`Theme::roundness`].
    pub roundness: f32,
    /// [`Theme::pill_roundness`].
    pub pill_roundness: f32,
    /// [`Theme::corner_shape`].
    pub corner_shape: CornerShape,
    /// [`Theme::density`].
    pub density: f32,
    /// [`Theme::fields`].
    pub fields: FieldForm,
    /// [`Theme::parts`].
    pub parts: Parts,
    /// Colors of the program, light and dark, as with [`Theme::set_color`].
    pub colors: &'static [(&'static str, [Color; 2])],
    /// Numbers of the program, as with [`Theme::set_number`].
    pub numbers: &'static [(&'static str, f32)],
    /// [`Theme::font`], such as `"Georgia, Charter"`. `None` is the one of the system.
    pub font: Option<&'static str>,
    /// [`Theme::title_font`].
    pub title_font: Option<&'static str>,
    /// [`Theme::control_height`].
    pub control_height: f32,
    /// [`Theme::spacing`].
    pub spacing: f32,
    /// [`Theme::body_size`].
    pub body_size: f32,
    /// [`Theme::caption_size`].
    pub caption_size: f32,
    /// [`Theme::title_size`].
    pub title_size: f32,
    /// [`Theme::motion_speed`].
    pub motion_speed: f32,
    /// [`Theme::motion_bounce`].
    pub motion_bounce: f32,
}

const fn gray(light: f32, dark: f32) -> [Color; 2] {
    [Color::gray(light), Color::gray(dark)]
}

const fn hex(light: u32, dark: u32) -> [Color; 2] {
    [Color::hex(light), Color::hex(dark)]
}

const fn flat([light, dark]: [Color; 2], width: f32, border: [Color; 2]) -> Finish {
    Finish::flat(light, dark).bordered(width, border[0], border[1])
}

const fn shade(down: f32, radius: f32, light: f32, dark: f32) -> Shadow {
    Shadow::new(vec2(0.0, down), radius, [Color::BLACK.alpha(light), Color::BLACK.alpha(dark)])
}

impl Style {
    /// Glass, as every window has it that says nothing.
    pub const GLASS: Self = Self {
        name: "Glass",
        controls: Finish::GLASS,
        panels: Finish::GLASS,
        background: None,
        ink: None,
        accent: None,
        roundness: 1.0,
        pill_roundness: 1.0,
        corner_shape: CornerShape::Smooth,
        density: 1.0,
        fields: FieldForm::Box,
        parts: Parts::USUAL,
        colors: &[],
        numbers: &[],
        font: None,
        title_font: None,
        control_height: 36.0,
        spacing: 10.0,
        body_size: 14.0,
        caption_size: 12.0,
        title_size: 24.0,
        motion_speed: 1.0,
        motion_bounce: 1.0,
    };

    /// Quiet surfaces with thin borders, for programs that people work with all day.
    pub const FLAT: Self = {
        let border = hex(0xD5D9DE, 0x363B42);
        let low = [shade(1.0, 2.0, 0.05, 0.2), Shadow::NONE];
        let high = [shade(8.0, 24.0, 0.14, 0.5), Shadow::NONE];
        Self {
            name: "Flat",
            controls: flat(hex(0xFFFFFF, 0x20242A), 1.0, border).shadowed(low),
            panels: flat(hex(0xFFFFFF, 0x24282F), 1.0, border).shadowed(high),
            background: Some(hex(0xF4F6F8, 0x15181C)),
            ink: Some(hex(0x1B2026, 0xEDF0F3)),
            roundness: 0.42,
            motion_bounce: 0.0,
            motion_speed: 1.4,
            ..Self::GLASS
        }
    };

    /// Little room and small text, for tools and large tables.
    pub const COMPACT: Self = {
        let border = gray(0.78, 0.29);
        let high = [shade(4.0, 14.0, 0.18, 0.5), Shadow::NONE];
        Self {
            name: "Compact",
            controls: flat(gray(0.985, 0.19), 1.0, border),
            panels: flat(gray(0.985, 0.17), 1.0, border).shadowed(high),
            background: Some(gray(0.93, 0.125)),
            ink: Some(gray(0.1, 0.9)),
            roundness: 0.2,
            pill_roundness: 0.4,
            density: 0.74,
            control_height: 26.0,
            spacing: 6.0,
            body_size: 12.5,
            caption_size: 11.0,
            title_size: 18.0,
            motion_bounce: 0.0,
            motion_speed: 2.0,
            ..Self::GLASS
        }
    };

    /// Thick lines, hard shadows and strong colors.
    pub const BOLD: Self = {
        let line = hex(0x17130F, 0xF6EFE2);
        const fn hard(by: f32) -> [Shadow; 2] {
            [Shadow::NONE, Shadow::new(vec2(by, by), 0.0, hex(0x17130F, 0x8D7BFF))]
        }
        Self {
            name: "Bold",
            controls: flat(hex(0xFFFDF7, 0x262130), 2.0, line).shadowed(hard(3.0)),
            panels: flat(hex(0xFFFDF7, 0x262130), 2.5, line).shadowed(hard(6.0)),
            background: Some(hex(0xFFE9A8, 0x17131F)),
            ink: Some(line),
            accent: Some(Color::hex(0xE0401C)),
            roundness: 0.35,
            control_height: 40.0,
            spacing: 14.0,
            body_size: 15.0,
            title_size: 30.0,
            motion_bounce: 1.4,
            motion_speed: 1.2,
            ..Self::GLASS
        }
    };

    /// Everything is pressed out of one soft surface, with light from the upper left.
    pub const SOFT: Self = {
        const PAPER: [Color; 2] = hex(0xE6EAF0, 0x2A2E35);
        const fn raised(by: f32, light: f32) -> [Shadow; 2] {
            let light = [Color::WHITE.alpha(light), Color::WHITE.alpha(0.055)];
            let dark = [Color::hex(0xA9B4C6).alpha(0.62), Color::BLACK.alpha(0.5)];
            [
                Shadow::new(vec2(-by, -by), 2.0 * by, light),
                Shadow::new(vec2(by, by), 2.0 * by, dark),
            ]
        }
        Self {
            name: "Soft",
            controls: Finish::flat(PAPER[0], PAPER[1]).shadowed(raised(4.0, 0.95)),
            panels: Finish::flat(PAPER[0], PAPER[1]).shadowed(raised(8.0, 0.45)),
            background: Some(PAPER),
            ink: Some(hex(0x141A22, 0xE4E8EE)),
            roundness: 1.3,
            density: 1.12,
            control_height: 42.0,
            spacing: 18.0,
            motion_speed: 0.85,
            motion_bounce: 0.6,
            ..Self::GLASS
        }
    };

    /// Letters and room do the work, as on a printed page.
    pub const EDITORIAL: Self = {
        let line = hex(0x1F1B16, 0xEDE6DA);
        let high = [shade(10.0, 30.0, 0.12, 0.5), Shadow::NONE];
        Self {
            name: "Editorial",
            controls: flat(hex(0xFBF8F2, 0x1A1815), 1.0, line),
            panels: flat(hex(0xFFFDF9, 0x211E1A), 1.0, line).shadowed(high),
            background: Some(hex(0xFBF8F2, 0x1A1815)),
            ink: Some(line),
            accent: Some(Color::hex(0xC0513A)),
            roundness: 0.0,
            pill_roundness: 0.0,
            density: 1.2,
            fields: FieldForm::Line,
            font: Some("Georgia, Charter, Noto Serif, DejaVu Serif"),
            title_font: Some("Georgia, Charter, Noto Serif, DejaVu Serif"),
            control_height: 40.0,
            spacing: 16.0,
            body_size: 15.5,
            caption_size: 12.5,
            title_size: 38.0,
            motion_speed: 0.9,
            motion_bounce: 0.0,
            ..Self::GLASS
        }
    };

    /// Letters of one width, sharp corners and one color.
    pub const TERMINAL: Self = {
        let line = hex(0x9DB8A4, 0x2E5A3C);
        Self {
            name: "Terminal",
            controls: flat(hex(0xF3F8F2, 0x0B140E), 1.0, line),
            panels: flat(hex(0xF3F8F2, 0x0E1A12), 1.0, hex(0x2A6B41, 0x4BD37B)),
            background: Some(hex(0xE9F1E8, 0x070C09)),
            ink: Some(hex(0x06200F, 0xA9F5BF)),
            accent: Some(Color::hex(0x279150)),
            roundness: 0.0,
            pill_roundness: 0.0,
            density: 0.86,
            font: Some(
                "Cascadia Mono, Consolas, Menlo, SF Mono, DejaVu Sans Mono, Liberation Mono",
            ),
            control_height: 30.0,
            spacing: 8.0,
            body_size: 13.0,
            caption_size: 11.5,
            title_size: 20.0,
            motion_speed: 3.0,
            motion_bounce: 0.0,
            ..Self::GLASS
        }
    };

    /// All of them.
    pub const ALL: [Self; 7] = [
        Self::GLASS,
        Self::FLAT,
        Self::COMPACT,
        Self::BOLD,
        Self::SOFT,
        Self::EDITORIAL,
        Self::TERMINAL,
    ];

    pub(super) fn apply(&self, t: &mut Theme) {
        for (m, usual) in [(&mut t.regular, Material::REGULAR), (&mut t.clear, Material::CLEAR)] {
            *m = usual.made_of(self.controls);
        }
        t.thick = Material::THICK.made_of(self.panels);
        // What is held is a lens only where there is glass.
        let lens = if self.controls.flat { self.controls } else { Finish::GLASS };
        t.lens = Material::LENS.made_of(lens);
        t.background = self.background;
        t.ink = self.ink;
        if let Some(accent) = self.accent {
            t.accent = accent;
        }
        t.parts = self.parts;
        for (name, [light, dark]) in self.colors {
            t.set_color(*name, *light, *dark);
        }
        for (name, value) in self.numbers {
            t.set_number(*name, *value);
        }
        t.font = self.font.map(str::to_owned);
        t.title_font = self.title_font.map(str::to_owned);
        (t.roundness, t.pill_roundness) = (self.roundness, self.pill_roundness);
        t.corner_shape = self.corner_shape;
        (t.density, t.fields) = (self.density, self.fields);
        (t.control_height, t.spacing) = (self.control_height, self.spacing);
        (t.body_size, t.caption_size) = (self.body_size, self.caption_size);
        t.title_size = self.title_size;
        (t.motion_speed, t.motion_bounce) = (self.motion_speed, self.motion_bounce);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_style_can_be_read() {
        for style in Style::ALL.iter().filter(|s| s.controls.flat) {
            for dark in [false, true] {
                let theme = Theme { dark, ..Theme::default() }.styled(style);
                let s = theme.content();
                let [light, black] = style.background.unwrap();
                let page = if dark { black } else { light };
                for paper in
                    [page, style.controls.color(s.darkness), style.panels.color(s.darkness)]
                {
                    let contrast = s.text().contrast(paper);
                    assert!(contrast >= 7.0, "{} {dark}: {contrast}", style.name);
                    let soft = s.secondary();
                    let contrast = paper.lerp(soft.alpha(1.0), soft.a).contrast(paper);
                    assert!(contrast >= 3.0, "{} {dark}: {contrast} secondary", style.name);
                }
            }
        }
    }

    #[test]
    fn a_style_can_be_taken_back() {
        let usual = Theme::default();
        for style in &Style::ALL {
            let back = usual.clone().styled(style).styled(&Style::GLASS);
            assert_eq!(Theme { accent: usual.accent, ..back }, usual, "{}", style.name);
        }
    }

    #[test]
    fn what_the_user_chose_stays() {
        let mut theme = Theme::dark();
        (theme.reduce_motion, theme.increase_contrast) = (true, true);
        let theme = theme.styled(&Style::BOLD);
        assert!(theme.dark && theme.reduce_motion && theme.increase_contrast && theme.is_flat());
    }
}
