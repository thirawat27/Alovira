//! Looks of single kinds of widgets, beside the one of all.

use super::Theme;
use crate::color::Color;
use crate::finish::Finish;
use crate::geometry::{CornerShape, Corners, Vec2};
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
    /// How its corners are made, instead of [`Theme::corner_shape`].
    pub corner_shape: Option<CornerShape>,
    /// Width and colors of the line around it, light and dark, instead of [`Finish::border`].
    pub border: Option<(f32, [Color; 2])>,
}

impl PartLook {
    /// As everywhere.
    pub const USUAL: Self =
        Self { finish: None, roundness: None, corner_shape: None, border: None };

    /// Made of something else.
    pub const fn made_of(self, finish: Finish) -> Self {
        Self { finish: Some(finish), ..self }
    }

    /// With other corners. 1 is as round as without a theme, 0 is square.
    pub const fn round(self, roundness: f32) -> Self {
        Self { roundness: Some(roundness), ..self }
    }

    /// With corners that are made in another way, such as cut off.
    pub const fn corners(self, shape: CornerShape) -> Self {
        Self { corner_shape: Some(shape), ..self }
    }

    /// With a line around it, with its color in light and in dark surroundings. 0 takes the line away.
    pub const fn bordered(self, width: f32, light: Color, dark: Color) -> Self {
        Self { border: Some((width, [light, dark])), ..self }
    }
}

/// The looks of all kinds, for [`Theme::parts`].
///
/// ```
/// use alovira_core::{Color, CornerShape, Part, PartLook, Parts, Theme};
///
/// let mut theme = Theme::default();
/// // Square cards with round buttons.
/// theme.parts = Parts::USUAL.with(Part::Card, PartLook::USUAL.round(0.0));
/// // Menus with cut corners and a golden line.
/// let gold = Color::hex(0xC59B3A);
/// let menu = PartLook::USUAL.corners(CornerShape::Cut).bordered(1.5, gold, gold);
/// theme.parts = theme.parts.with(Part::Menu, menu);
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
        let look = self.parts.look(part);
        let mut material = look.finish.map_or(material, |f| material.made_of(f));
        if let Some((width, [light, dark])) = look.border {
            material.finish = material.finish.bordered(width, light, dark);
        }
        material
    }

    /// [`Theme::corners`] for a kind of widget, which may have its own.
    pub fn corners_of(&self, part: Part, corners: impl Into<Corners>, size: Vec2) -> Corners {
        let look = self.parts.look(part);
        let shape = look.corner_shape.unwrap_or(self.corner_shape);
        corners.into().rounded(look.roundness.unwrap_or(self.roundness), size).shaped(shape, size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn a_part_has_its_own_corners_and_line() {
        let size = Vec2::new(100.0, 40.0);
        let mut t = Theme::default();
        let look = PartLook::USUAL.corners(CornerShape::Cut).bordered(2.0, Color::RED, Color::BLUE);
        t.parts = Parts::USUAL.with(Part::Menu, look);
        assert_eq!(t.corners_of(Part::Menu, 8.0, size), Corners::Cut(8.0));
        assert_eq!(t.corners_of(Part::Card, 8.0, size), Corners::Smooth(8.0));
        let finish = t.material_of(Part::Menu).finish;
        assert!(
            finish.is_glass() && finish.border == 2.0 && finish.border_color(1.0) == Color::BLUE
        );
        assert_eq!(t.material_of(Part::Card).finish.border, 0.0);
    }
}
