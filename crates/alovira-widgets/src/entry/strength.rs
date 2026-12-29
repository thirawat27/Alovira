//! How hard a password is to guess.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Corners, Response, Sense, Ui, Widget, rect, vec2};

use crate::util::{fade, medium, usual_width};

/// Shows how hard a password is to guess, from its length and its variety. It knows no list of passwords
/// that many people use, so it is a hint and no protection.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{StrengthMeter, TextField};
///
/// fn choose(ui: &mut Ui, password: &mut String) {
///     ui.add(TextField::new("Password", password).password());
///     ui.add(StrengthMeter::new("Strength", password));
///     let good = StrengthMeter::strength(password) >= 3;
/// }
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct StrengthMeter<'a> {
    name: &'a str,
    strength: u8,
}

impl<'a> StrengthMeter<'a> {
    /// The strength of a password. The name is what a screen reader says.
    pub fn new(name: &'a str, password: &str) -> Self {
        Self { name, strength: Self::strength(password) }
    }

    /// Another strength from 0 to 4, such as one that a server finds.
    pub fn of(name: &'a str, strength: u8) -> Self {
        Self { name, strength: strength.min(4) }
    }

    /// 0 for nothing, 1 for weak, 2 for fair, 3 for good and 4 for strong.
    pub fn strength(password: &str) -> u8 {
        // How many characters there are of each kind that is in it.
        let kinds = [
            (password.contains(|c: char| c.is_ascii_digit()), 10.0),
            (password.contains(|c: char| c.is_ascii_lowercase()), 26.0),
            (password.contains(|c: char| c.is_ascii_uppercase()), 26.0),
            (password.contains(|c: char| c.is_ascii() && !c.is_ascii_alphanumeric()), 33.0),
            (!password.is_ascii(), 60.0),
        ];
        let variety: f32 = kinds.iter().filter(|k| k.0).map(|k| k.1).sum();
        // What repeats or counts up, such as aaa or 123, is easy to guess.
        let mut last = None;
        let mut length = 0.0;
        for c in password.chars() {
            let next = last.is_some_and(|l: char| (l as u32).abs_diff(c as u32) <= 1);
            length += if next { 0.25 } else { 1.0 };
            last = Some(c);
        }
        match length * variety.max(1.0).log2() {
            _ if password.is_empty() => 0,
            ..30.0 => 1,
            30.0..50.0 => 2,
            50.0..70.0 => 3,
            _ => 4,
        }
    }
}

impl Widget for StrengthMeter<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        const GAP: f32 = 5.0;
        const BAR: f32 = 4.0;
        let id = ui.name(("strength", self.name));
        let (theme, words) = (&ui.ctx.theme, ui.ctx.theme.words);
        let color = [theme.danger, theme.danger, theme.warning, theme.success, theme.success];
        let color = color[usize::from(self.strength)];
        let words = ["", words.weak, words.fair, words.good, words.strong];
        let word = words[usize::from(self.strength)];
        let text = ui.layout_text(if word.is_empty() { " " } else { word }, &medium(12.0), None);
        let width = usual_width(ui, 80.0);
        let size = vec2(width, BAR + GAP + text.size.y);
        let r = ui.allocate_response(id, size, Sense::Hover);
        let each = (width - 3.0 * GAP) / 4.0;
        for i in 0..4u8 {
            let on = fade(ui.ctx, id.with(i), i < self.strength);
            let left = r.rect.min.x + (each + GAP) * f32::from(i);
            let bar = rect(left, r.rect.min.y, each, BAR);
            let empty = ui.surface.strong_fill();
            ui.painter().fill(bar, Corners::Capsule, empty.lerp(color, on));
        }
        let ink = ui.surface.secondary();
        ui.painter().text(r.rect.min + vec2(0.0, BAR + GAP), &text, ink);
        ui.describe(|| {
            let node = AccessNode::new(id, Role::Meter, r.rect, self.name).value(word);
            node.number(self.strength.into(), 0.0, 4.0, 1.0)
        });
        r
    }
}

#[cfg(test)]
mod tests {
    use super::StrengthMeter;

    #[test]
    fn longer_and_mixed_is_stronger() {
        let all = ["", "123456789", "kitten", "kitten42", "Kq7!mzP2", "correct horse battery"];
        let all = all.map(StrengthMeter::strength);
        assert_eq!(all, [0, 1, 1, 2, 3, 4]);
        assert_eq!(StrengthMeter::strength("aaaaaaaaaaaaaaaaaaaa"), 1);
    }
}
