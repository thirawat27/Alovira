//! A picture of a person, or the first letters of a name.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, ImageId, Rect, Response, Sense, Ui, Vec2, Widget};

use super::paper;
use crate::util::{Text, semibold};

/// A picture of a person, round as long as nothing else is asked for, or their initials.
#[derive(Clone, Debug)]
#[must_use = "an avatar only appears with `ui.add`"]
pub struct Avatar<'a> {
    name: Text<'a>,
    image: Option<ImageId>,
    diameter: f32,
    corners: Corners,
    tint: Option<Color>,
    status: Option<Color>,
}

impl<'a> Avatar<'a> {
    /// The avatar of a person or a group. The color depends on the name.
    pub fn new(name: impl Into<Text<'a>>) -> Self {
        Self {
            name: name.into(),
            image: None,
            diameter: 36.0,
            corners: Corners::Capsule,
            tint: None,
            status: None,
        }
    }

    /// Shows a picture instead of initials.
    pub fn image(mut self, image: ImageId) -> Self {
        self.image = Some(image);
        self
    }

    /// Size in points.
    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter.max(12.0);
        self
    }

    /// Corners of a picture that is not round, such as the one of a team.
    pub fn corners(mut self, corners: impl Into<Corners>) -> Self {
        self.corners = corners.into();
        self
    }

    /// Color behind the initials.
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }

    /// Adds a dot, such as a green one for somebody who is there.
    pub fn status(mut self, color: Color) -> Self {
        self.status = Some(color);
        self
    }
}

/// First letters of the first and the last word.
fn initials(name: &str) -> String {
    // Thai writes some vowels before the consonant that a word begins with.
    let first = |w: &str| {
        let mut letters = w.chars().filter(|c| c.is_alphanumeric());
        letters.find(|c| !('\u{E40}'..='\u{E44}').contains(c))
    };
    let mut words = name.split_whitespace().filter_map(first);
    let start = words.next();
    start.into_iter().chain(words.next_back()).flat_map(char::to_uppercase).collect()
}

impl Avatar<'_> {
    const COLORS: [Color; 8] = [
        Color::BLUE,
        Color::INDIGO,
        Color::PURPLE,
        Color::PINK,
        Color::ORANGE,
        Color::BROWN,
        Color::TEAL,
        Color::GREEN,
    ];

    /// Whose it is.
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// The color behind the letters, which is always the same for a name. It is dark enough for
    /// white ones.
    fn color(&self) -> Color {
        let sum: usize = self.name.bytes().map(usize::from).sum();
        let usual = Self::COLORS[sum % Self::COLORS.len()];
        self.tint.unwrap_or(usual.lerp(Color::BLACK, 0.28))
    }

    /// Draws it into a square of any size.
    pub(crate) fn draw(&self, ui: &mut Ui, place: Rect) {
        let d = place.width();
        if let Some(image) = self.image {
            ui.painter().image(place, self.corners, image);
        } else {
            let text = ui.layout_text(&initials(&self.name), &semibold(0.38 * d), None);
            let color = self.color();
            let mut painter = ui.painter();
            painter.fill(place, self.corners, color);
            painter.text_centered(place, &text, color.contrasting(), 1.0);
        }
        if let Some(status) = self.status {
            let center = place.center() + Vec2::splat(0.35 * d);
            let dot = Rect::from_center_size(center, Vec2::splat(0.3 * d));
            let paper = paper(ui);
            let mut painter = ui.painter();
            painter.fill(dot.expand(0.05 * d), Corners::Capsule, paper);
            painter.fill(dot, Corners::Capsule, status);
        }
    }
}

impl Widget for Avatar<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("avatar", &*self.name));
        let r = ui.allocate_response(id, Vec2::splat(self.diameter), Sense::Hover);
        self.draw(ui, r.rect);
        ui.describe(|| AccessNode::new(id, Role::Image, r.rect, self.name));
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_come_from_the_first_and_the_last_word() {
        assert_eq!(initials("Ada Lovelace"), "AL");
        assert_eq!(initials("  jean-luc de la  croix "), "JC");
        assert_eq!(initials("Cher"), "C");
        assert_eq!(initials("เอกชัย ใจดี"), "อจ", "without the vowels in front");
        assert_eq!(initials("(3) !"), "3");
        assert_eq!(initials(""), "");
    }
}
