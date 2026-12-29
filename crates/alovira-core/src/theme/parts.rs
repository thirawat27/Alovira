//! Looks of single kinds of widgets, beside the one of all.

use super::Theme;
use crate::finish::Finish;
use crate::geometry::{Corners, Vec2};
use crate::material::Material;

/// Kinds of widgets that a [`Theme`] can give a look of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Part {
    /// Buttons, also those that open a menu.
    Button,
    /// Cards and sections.
    Card,
    /// Text fields and what is written into like them.
    Field,
    /// Menus and everything else that opens from a button.
    Menu,
    /// Windows, panels, dialogs and drawers.
    Window,
}

/// How a kind of widget differs from the others. What is `None` is as everywhere.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct PartLook {
    /// What it is made of.
    pub finish: Option<Finish>,
    /// How round its corners are, instead of [`Theme::roundness`].
    pub roundness: Option<f32>,
}

impl PartLook {
    /// As everywhere.
    pub const USUAL: Self = Self { finish: None, roundness: None };

    /// Made of something else.
    pub const fn made_of(self, finish: Finish) -> Self {
        Self { finish: Some(finish), ..self }
    }

    /// With other corners. 1 is as round as without a theme, 0 is square.
    pub const fn round(self, roundness: f32) -> Self {
        Self { roundness: Some(roundness), ..self }
    }
}

/// The looks of all kinds, for [`Theme::parts`].
///
/// ```
/// use alovira_core::{Part, PartLook, Parts, Theme};
///
/// let mut theme = Theme::default();
/// // Square cards with round buttons.
/// theme.parts = Parts::USUAL.with(Part::Card, PartLook::USUAL.round(0.0));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[allow(missing_docs)]
#[non_exhaustive]
pub struct Parts {
    pub button: PartLook,
    pub card: PartLook,
    pub field: PartLook,
    pub menu: PartLook,
    pub window: PartLook,
}

impl Parts {
    /// All kinds look the same.
    pub const USUAL: Self = Self {
        button: PartLook::USUAL,
        card: PartLook::USUAL,
        field: PartLook::USUAL,
        menu: PartLook::USUAL,
        window: PartLook::USUAL,
    };

    /// The same with another look for one kind.
    pub const fn with(mut self, part: Part, look: PartLook) -> Self {
        match part {
            Part::Button => self.button = look,
            Part::Card => self.card = look,
            Part::Field => self.field = look,
            Part::Menu => self.menu = look,
            Part::Window => self.window = look,
        }
        self
    }

    /// The look of one kind.
    pub const fn look(&self, part: Part) -> PartLook {
        match part {
            Part::Button => self.button,
            Part::Card => self.card,
            Part::Field => self.field,
            Part::Menu => self.menu,
            Part::Window => self.window,
        }
    }
}

impl Theme {
    /// What a kind of widget is made of.
    pub fn material_of(&self, part: Part) -> Material {
        let usual = match part {
            Part::Menu | Part::Window => self.thick,
            _ => self.regular,
        };
        self.made_like(part, usual)
    }

    /// This material, made of what the kind of widget is made of.
    pub fn made_like(&self, part: Part, material: Material) -> Material {
        self.parts.look(part).finish.map_or(material, |f| material.made_of(f))
    }

    /// [`Theme::corners`] for a kind of widget, which may have its own.
    pub fn corners_of(&self, part: Part, corners: impl Into<Corners>, size: Vec2) -> Corners {
        let k = self.parts.look(part).roundness.unwrap_or(self.roundness);
        corners.into().rounded(k, size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::Color;

    #[test]
    fn a_part_only_changes_itself() {
        let size = Vec2::new(100.0, 40.0);
        let paper = Finish::flat(Color::WHITE, Color::BLACK);
        let mut t = Theme::default();
        let before = t.clone();
        t.parts.card = PartLook::USUAL.made_of(paper).round(0.0);
        assert_eq!(t.material_of(Part::Card).finish, paper);
        assert_eq!(t.corners_of(Part::Card, 8.0, size), Corners::Smooth(0.0));
        for part in [Part::Button, Part::Field, Part::Menu, Part::Window] {
            assert_eq!(t.material_of(part), before.material_of(part));
            assert_eq!(t.corners_of(part, 8.0, size), t.corners(8.0, size));
        }
    }
}
