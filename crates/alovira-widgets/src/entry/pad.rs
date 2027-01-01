//! Large keys for digits.

use alovira_core::{Icon, Response, Ui, Widget};

use crate::button::Button;
use crate::tooltip::tooltip;
use crate::util::{Text, changed};

/// Large keys to enter digits by touch, such as an amount or a secret number. It only changes the text;
/// show that above it as you like, for example with a [`CodeField`](crate::CodeField).
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::NumberPad;
///
/// fn amount(ui: &mut Ui, amount: &mut String) {
///     ui.add(NumberPad::new("Amount", amount).decimals(2).max_length(9));
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct NumberPad<'a> {
    name: Text<'a>,
    text: &'a mut String,
    decimals: usize,
    most: usize,
    width: f32,
}

pub(super) const BACKSPACE: Icon = Icon::line(
    "Delete",
    "M8.5 5H19Q21 5 21 7V17Q21 19 19 19H8.5L2.5 12ZM11.5 9L17 15M17 9L11.5 15",
);

/// Whether a text may go on with a digit or a point.
fn may_follow(text: &str, key: char, decimals: usize, most: usize) -> bool {
    let point = text.find('.');
    text.chars().count() < most
        && match (key, point) {
            ('.', _) => decimals > 0 && point.is_none(),
            (_, Some(at)) => text.len() - at <= decimals,
            _ => true,
        }
}

impl<'a> NumberPad<'a> {
    /// Keys that write into a text.
    pub fn new(name: impl Into<Text<'a>>, text: &'a mut String) -> Self {
        Self { name: name.into(), text, decimals: 0, most: 32, width: 264.0 }
    }

    /// Adds a key for the point, behind which so many digits fit.
    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals;
        self
    }

    /// Most characters.
    pub fn max_length(mut self, characters: usize) -> Self {
        self.most = characters;
        self
    }

    /// Width of all keys in points, where there is as much room.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(90.0);
        self
    }

    fn show_key(&mut self, ui: &mut Ui, key: usize) -> bool {
        let width = ui.available_width();
        let sign = match key {
            0..=8 => char::from(b'1' + key as u8),
            9 if self.decimals > 0 => '.',
            9 => return false,
            10 => '0',
            _ => {
                let usable = !self.text.is_empty();
                let name = ui.ctx.theme.words.remove;
                let button = Button::icon_only(BACKSPACE).name(name).large().width(width).plain();
                let r = ui.enabled(usable, |ui| ui.add(button));
                tooltip(ui, &r, name);
                return r.clicked && self.text.pop().is_some();
            }
        };
        let usable = may_follow(self.text, sign, self.decimals, self.most);
        let button = Button::new(sign.to_string()).large().width(width);
        let clicked = ui.enabled(usable, |ui| ui.add(button)).clicked;
        if clicked {
            // A point needs something before it.
            if sign == '.' && self.text.is_empty() {
                self.text.push('0');
            }
            self.text.push(sign);
        }
        clicked
    }
}

impl Widget for NumberPad<'_> {
    /// The response tells whether the text changed.
    fn show(mut self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        const GAP: f32 = 8.0;
        let id = ui.name(("number pad", &*self.name));
        let width = self.width.min(ui.available_width());
        let mut pressed = false;
        let place = ui.keyed(id, |ui| {
            ui.column(width, |ui| {
                ui.spacing = GAP;
                for row in 0..4 {
                    ui.grid(3, GAP, |ui, column| pressed |= self.show_key(ui, 3 * row + column));
                }
            })
        });
        changed(Response::idle(id, place.rect), pressed)
    }
}

#[cfg(test)]
mod tests {
    use super::may_follow;

    #[test]
    fn only_numbers_can_be_entered() {
        assert!(may_follow("", '5', 0, 3) && !may_follow("123", '5', 0, 3));
        assert!(!may_follow("1", '.', 0, 9) && may_follow("1", '.', 2, 9));
        assert!(!may_follow("1.", '.', 2, 9));
        assert!(may_follow("1.2", '3', 2, 9) && !may_follow("1.23", '4', 2, 9));
    }
}
