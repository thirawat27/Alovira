//! Themes that are written in a file.

mod read;
mod watch;

use std::fmt;

pub use self::watch::ThemeFile;
use super::Theme;

/// What is wrong in the file of a theme.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ThemeError {
    /// Where it is, such as `parts.card.roundness`, or empty for the whole file.
    pub place: String,
    /// What is wrong there.
    pub what: String,
}

impl ThemeError {
    fn new(place: impl Into<String>, what: impl Into<String>) -> Self {
        Self { place: place.into(), what: what.into() }
    }
}

impl fmt::Display for ThemeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.place.is_empty() {
            return write!(f, "{}", self.what);
        }
        write!(f, "{}: {}", self.place, self.what)
    }
}

impl std::error::Error for ThemeError {}

impl Theme {
    /// A theme from the text of a TOML file. What the file does not say is as in
    /// [`Theme::default`]. A name that means nothing is an error, so that a slip is not overlooked.
    ///
    /// ```
    /// use alovira_core::{Color, OwnColor, Theme};
    ///
    /// const PAID: OwnColor = OwnColor::new("paid", Color::GREEN, Color::GREEN);
    /// let theme = Theme::from_toml(
    ///     r##"
    ///     style = "Flat"
    ///     accent = "#7A3BFF"
    ///     background = ["#F7F5FF", "#15121F"]
    ///
    ///     [parts.card]
    ///     roundness = 0.0
    ///
    ///     [colors]
    ///     paid = ["#1B7F4B", "#6FDDA5"]
    ///     "##,
    /// )?;
    /// assert_eq!(theme.accent, Color::hex(0x7A3BFF));
    /// assert_eq!(theme.color(&PAID), Color::hex(0x1B7F4B));
    /// # Ok::<(), alovira_core::ThemeError>(())
    /// ```
    pub fn from_toml(text: &str) -> Result<Self, ThemeError> {
        Self::default().with_toml(text)
    }

    /// The same with what a TOML file says, see [`Theme::from_toml`].
    pub fn with_toml(self, text: &str) -> Result<Self, ThemeError> {
        read::read(self, text)
    }
}
