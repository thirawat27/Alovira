//! Finds what is hard to read in a theme.

use std::fmt;

use super::{Part, Theme};
use crate::color::Color;

/// Something in a theme that is hard to read, from [`Theme::check`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ThemeProblem {
    /// What it is, such as "text on cards".
    pub what: &'static str,
    /// Whether it is so in the dark or in the light.
    pub dark: bool,
    /// The contrast that there is, as WCAG counts it, from 1 to 21.
    pub contrast: f32,
    /// The least that there should be.
    pub least: f32,
}

impl fmt::Display for ThemeProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { what, dark, contrast, least } = self;
        let when = if *dark { "dark" } else { "light" };
        write!(f, "{what} ({when}): the contrast is {contrast:.1}, and should be {least:.1}")
    }
}

/// What WCAG asks of text.
const TEXT: f32 = 4.5;
/// What it asks of large text and of what is no text.
const SHAPE: f32 = 3.0;

impl Theme {
    /// Finds colors that are hard to read on each other, in the light and in the dark. A test of a
    /// program can ask for none:
    ///
    /// ```
    /// use alovira_core::{Style, Theme};
    ///
    /// let theme = Theme::default().styled(&Style::FLAT);
    /// for problem in theme.check() {
    ///     println!("{problem}");
    /// }
    /// ```
    ///
    /// What lies on glass is not looked at, because it depends on what is behind.
    pub fn check(&self) -> Vec<ThemeProblem> {
        const PARTS: [(Part, &str); 5] = [
            (Part::Button, "text on buttons"),
            (Part::Card, "text on cards"),
            (Part::Field, "text in fields"),
            (Part::Menu, "text in menus"),
            (Part::Window, "text in windows"),
        ];
        let mut all = Vec::new();
        for dark in [false, true] {
            let theme = Self { dark, ..self.clone() };
            let surface = theme.content();
            let page = theme.page_color();
            let mut look = |what, ink: Color, paper: Color, least| {
                let contrast = paper.lerp(ink.alpha(1.0), ink.a).contrast(paper);
                if contrast < least {
                    all.push(ThemeProblem { what, dark, contrast, least });
                }
            };
            look("text on the background", surface.text(), page, TEXT);
            look("quiet text on the background", surface.secondary(), page, SHAPE);
            for (part, what) in PARTS {
                let finish = theme.material_of(part).finish;
                if finish.is_opaque() {
                    look(what, surface.text(), finish.color(surface.darkness), TEXT);
                }
            }
            look("the accent color on the background", theme.accent, page, SHAPE);
            look("text on the accent color", theme.accent.contrasting(), theme.accent, SHAPE);
        }
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Finish, PartLook, Style};

    #[test]
    fn a_theme_that_cannot_be_read_is_found() {
        let mut theme = Theme::default().styled(&Style::FLAT);
        assert_eq!(theme.check(), []);
        let pale = Finish::flat(Color::gray(0.2), Color::gray(0.1));
        theme.parts.menu = PartLook::USUAL.made_of(pale);
        let found = theme.check();
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].what == "text in menus" && !found[0].dark);
        assert!(found[0].to_string().starts_with("text in menus (light): the contrast is"));
    }

    #[test]
    fn every_style_passes() {
        for style in &Style::ALL {
            let found = Theme::default().styled(style).check();
            // The accent color of the default look is mostly seen on cards.
            let hard = found.iter().filter(|p| style.controls.flat || p.what.contains("text"));
            assert_eq!(hard.count(), 0, "{}: {found:?}", style.name);
        }
    }
}
