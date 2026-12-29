//! Values that a program adds to the theme.

use std::collections::BTreeMap;

use super::Theme;
use crate::color::Color;

/// A color that a program adds to the theme, such as the second color of a brand. It has a name, so
/// that another theme can change it.
///
/// ```
/// use alovira_core::{Color, OwnColor, Ui};
///
/// const PAID: OwnColor = OwnColor::new("paid", Color::hex(0x1B7F4B), Color::hex(0x6FDDA5));
///
/// fn state(ui: &mut Ui) {
///     let style = ui.ctx.theme.body();
///     let color = ui.ctx.theme.color(&PAID);
///     ui.text("Paid", &style, color);
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OwnColor {
    name: &'static str,
    usual: [Color; 2],
}

impl OwnColor {
    /// A color for light and for dark themes that say nothing about it.
    pub const fn new(name: &'static str, light: Color, dark: Color) -> Self {
        Self { name, usual: [light, dark] }
    }

    /// Its name.
    pub const fn name(&self) -> &'static str {
        self.name
    }
}

/// A number that a program adds to the theme, such as the width of its side bar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OwnNumber {
    name: &'static str,
    usual: f32,
}

impl OwnNumber {
    /// A number for themes that say nothing about it.
    pub const fn new(name: &'static str, usual: f32) -> Self {
        Self { name, usual }
    }

    /// Its name.
    pub const fn name(&self) -> &'static str {
        self.name
    }
}

/// What a theme says about the values of the program.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Own {
    colors: BTreeMap<String, [Color; 2]>,
    numbers: BTreeMap<String, f32>,
}

impl Own {
    /// The names of the colors that the theme changes.
    pub fn color_names(&self) -> impl Iterator<Item = &str> {
        self.colors.keys().map(String::as_str)
    }

    /// The names of the numbers that the theme changes.
    pub fn number_names(&self) -> impl Iterator<Item = &str> {
        self.numbers.keys().map(String::as_str)
    }
}

impl Theme {
    /// A color of the program, light or dark like the theme.
    pub fn color(&self, own: &OwnColor) -> Color {
        let [light, dark] = self.own.colors.get(own.name).copied().unwrap_or(own.usual);
        if self.dark { dark } else { light }
    }

    /// A number of the program.
    pub fn number(&self, own: &OwnNumber) -> f32 {
        self.own.numbers.get(own.name).copied().unwrap_or(own.usual)
    }

    /// Changes a color of the program for light and for dark.
    pub fn set_color(&mut self, name: impl Into<String>, light: Color, dark: Color) {
        self.own.colors.insert(name.into(), [light, dark]);
    }

    /// Changes a number of the program. What is not a number changes nothing.
    pub fn set_number(&mut self, name: impl Into<String>, value: f32) {
        if value.is_finite() {
            self.own.numbers.insert(name.into(), value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_theme_can_change_the_values_of_a_program() {
        const LINK: OwnColor = OwnColor::new("link", Color::BLUE, Color::TEAL);
        const SIDE: OwnNumber = OwnNumber::new("side", 220.0);
        let mut t = Theme::default();
        assert_eq!((t.color(&LINK), t.number(&SIDE)), (Color::BLUE, 220.0));
        t.dark = true;
        assert_eq!(t.color(&LINK), Color::TEAL);
        t.set_color("link", Color::RED, Color::PINK);
        t.set_number("side", 180.0);
        t.set_number("side", f32::NAN);
        assert_eq!((t.color(&LINK), t.number(&SIDE)), (Color::PINK, 180.0));
        assert!(t.own.color_names().eq(["link"]) && t.own.number_names().eq(["side"]));
    }
}
