//! A field for something that is always written in the same form.

use std::ops::Range;

use alovira_core::{Response, Ui, Widget};

use super::digit;
use crate::field::{TextField, caret_of, put_caret};
use crate::util::Text;

/// A field for a number of a phone, of a citizen or of a card, that puts the lines and gaps in by itself.
///
/// In the form, `#` stands for a digit, `A` for a letter from A to Z, and `*` for both. Everything else is
/// written as it is.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::MaskField;
///
/// fn customer(ui: &mut Ui, plate: &mut String, id: &mut String) {
///     ui.add(MaskField::new("Member", "AA-####", plate));
///     let wrong = MaskField::is_full(MaskField::THAI_ID, id) && !MaskField::is_thai_id(id);
///     let error = if wrong { "This number does not exist" } else { "" };
///     ui.add(MaskField::new("Citizen", MaskField::THAI_ID, id).error(error));
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct MaskField<'a> {
    name: Text<'a>,
    form: Text<'a>,
    text: &'a mut String,
    width: Option<f32>,
    error: Text<'a>,
}

/// What a sign of a form takes: `None` for one that is written as it is.
fn taken(sign: char, c: char) -> Option<Option<char>> {
    let letter = || Some(c.to_ascii_uppercase()).filter(char::is_ascii_uppercase);
    match sign {
        '#' => Some(digit(c)),
        'A' => Some(letter()),
        '*' => Some(digit(c).or_else(letter)),
        _ => None,
    }
}

/// Where a text has the fixed signs of a form from a byte on. Digits among them are no input.
fn written_at(fixed: &str, text: &str, from: usize) -> Range<usize> {
    let rest = &text[from..];
    // Signs that nobody types are also known behind what was typed in front of them.
    let place = if fixed.chars().all(char::is_alphanumeric) {
        rest.starts_with(fixed).then_some(0)
    } else {
        rest.find(fixed)
    };
    place.map_or(from..from, |i| from + i..from + i + fixed.len())
}

/// Writes what was typed into the form, as far as it goes. What does not fit is left out. Also returns where
/// the caret is afterwards that was in front of the byte `caret`.
fn formed(form: &str, text: &str, caret: usize) -> (String, usize) {
    let (mut out, mut at) = (String::new(), 0);
    // Where the text has what the form puts there, up to this byte.
    let mut written = 0..0;
    let mut signs = form.chars();
    let mut fixed = String::new();
    let mut next = signs.next();
    for (i, c) in text.char_indices() {
        // What stands before the next place is only written with something behind it.
        let known = fixed.len();
        while let Some(sign) = next.filter(|s| !matches!(s, '#' | 'A' | '*')) {
            fixed.push(sign);
            next = signs.next();
        }
        if fixed.len() > known {
            written = written_at(&fixed, text, i);
        }
        if written.contains(&i) {
            continue;
        }
        let Some(sign) = next else { break };
        // A line that was pasted with the rest is no letter of its own.
        let Some(Some(c)) = taken(sign, c) else { continue };
        out.push_str(&fixed);
        fixed.clear();
        out.push(c);
        next = signs.next();
        if i < caret {
            at = out.len();
        }
    }
    (out, at)
}

impl<'a> MaskField<'a> {
    /// A mobile phone in Thailand.
    pub const THAI_PHONE: &'static str = "###-###-####";
    /// The number of a citizen of Thailand. [`MaskField::is_thai_id`] checks it.
    pub const THAI_ID: &'static str = "#-####-#####-##-#";

    /// A field for a text of this form. While it is empty, it shows the form.
    pub fn new(name: impl Into<Text<'a>>, form: impl Into<Text<'a>>, text: &'a mut String) -> Self {
        Self { name: name.into(), form: form.into(), text, width: None, error: "".into() }
    }

    /// Width in points. Otherwise it fills the space, up to 420.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Shows in red what is wrong, unless the text is empty.
    pub fn error(mut self, error: impl Into<Text<'a>>) -> Self {
        self.error = error.into();
        self
    }

    /// Whether nothing is missing in a text of this form.
    pub fn is_full(form: &str, text: &str) -> bool {
        let written = form.trim_end_matches(|c| !matches!(c, '#' | 'A' | '*'));
        let (mut signs, mut letters) = (written.chars(), text.chars());
        loop {
            match (signs.next(), letters.next()) {
                (None, None) => return !written.is_empty(),
                (Some(sign), Some(c)) => match taken(sign, c) {
                    Some(None) => return false,
                    None if sign != c => return false,
                    _ => {}
                },
                _ => return false,
            }
        }
    }

    /// Only the letters and digits, without the lines and gaps between them. Those that belong to the form,
    /// such as the `66` of `+66 ##`, stay.
    pub fn plain(text: &str) -> String {
        text.chars().filter(char::is_ascii_alphanumeric).collect()
    }

    /// Whether the last digit of the number of a citizen, or of a company, of Thailand fits to the others.
    pub fn is_thai_id(text: &str) -> bool {
        let digits: Vec<u32> = text.chars().filter_map(|c| digit(c)?.to_digit(10)).collect();
        let sum: u32 = digits.iter().take(12).zip((2..=13).rev()).map(|(d, k)| d * k).sum();
        digits.len() == 13 && digits[12] == (11 - sum % 11) % 10
    }
}

impl Widget for MaskField<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        let place = |c: char| matches!(c, '#' | 'A' | '*');
        let hint: String = self.form.chars().map(|c| if place(c) { '_' } else { c }).collect();
        let mut field = TextField::new(hint, self.text).name(self.name).error(self.error);
        if let Some(width) = self.width {
            field = field.width(width);
        }
        let r = ui.add(field);
        if r.changed {
            let caret = caret_of(ui, r.id);
            let (text, caret) = formed(&self.form, self.text, caret);
            if text != *self.text {
                *self.text = text;
                put_caret(ui, r.id, caret);
                ui.ctx.request_repaint();
            }
        }
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_form_is_filled_from_the_start() {
        let phone = |text: &str, caret| formed(MaskField::THAI_PHONE, text, caret);
        assert_eq!(phone("0812", 4), ("081-2".into(), 5));
        assert_eq!(phone("081-", 4), ("081".into(), 3));
        assert_eq!(phone("08123456789", 11), ("081-234-5678".into(), 12));
        assert_eq!(phone("๐๘๑ ๒๓๔", 21), ("081-234".into(), 7));
        // A digit that comes in between moves the others on, and the caret stays behind it.
        assert_eq!(phone("0981-234-567", 2), ("098-123-4567".into(), 2));
        assert_eq!(phone("abc", 3), (String::new(), 0));
        assert_eq!(formed("AA-####", "ab12", 4), ("AB-12".into(), 5));
        assert_eq!(formed("+66 #", "7", 1), ("+66 7".into(), 5));
        assert_eq!(formed("", "7", 1), (String::new(), 0));
    }

    #[test]
    fn digits_of_the_form_are_no_input() {
        let typed = |form: &str, keys: &str| {
            keys.chars().fold(String::new(), |text, key| {
                let text = format!("{text}{key}");
                formed(form, &text, text.len()).0
            })
        };
        assert_eq!(typed("+66 ##-###-####", "812345678"), "+66 81-234-5678");
        assert_eq!(typed("0##-####", "81234"), "081-234");
        assert_eq!(typed("##-66-##", "1234"), "12-66-34");
        assert_eq!(typed("TH-A##", "h12"), "TH-H12");
        // A digit that comes in front of them, or between them and the next line, is input.
        assert_eq!(formed("+66 ##-##", "9+66 78", 1), ("+66 97-8".into(), 5));
        assert_eq!(formed("##-66-##", "129-66-3", 3), ("12-66-93".into(), 7));
        assert_eq!(formed("+66 #", "+66 ", 4), (String::new(), 0));
    }

    #[test]
    fn whole_numbers_are_known() {
        assert!(MaskField::is_full("(##)", "(12") && !MaskField::is_full("(##)", "(1"));
        assert!(!MaskField::is_full("", "") && !MaskField::is_full("##", "123"));
        assert_eq!(MaskField::plain("AB-12 ก"), "AB12");
        assert!(MaskField::is_thai_id("1-1111-11111-11-9"));
        assert!(!MaskField::is_thai_id("1-1111-11111-11-8") && !MaskField::is_thai_id("1"));
    }
}
