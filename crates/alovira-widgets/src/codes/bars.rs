//! Codes made of lines.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Response, Sense, Ui, Widget, rect, vec2};

use super::{DARK, draw_plate};
use crate::util::{Text, medium, one_line};

/// Widths of the lines and gaps of Code 128, for the values 0 to 105.
const WIDTHS: &str = "212222222122222221121223121322131222122213122312132212221213221312231212112232\
122132122231113222123122123221223211221132221231213212223112312131311222321122321221312212322112322211\
212123212321232121111323131123131321112313132113132311211313231113231311112133112331132131113123113321\
133121313121211331231131213113213311213131311123311321331121312113312311332111314111221411431111111224\
111422121124121421141122141221112214112412122114122411142112142211241211221114413111241112134111111242\
121142121241114212124112124211411212421112421211212141214121412121111143111341131141114113114311411113\
411311113141114131311141411131211412211214211232";
/// The lines at the end.
const END: &str = "2331112";

/// Which signs a code can have now.
#[derive(Clone, Copy, PartialEq)]
enum Set {
    /// Letters and signs.
    B,
    /// Two digits in one.
    C,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Code128,
    Ean13,
}

/// A code made of lines for the scanner of a shop or a store: for any letters of ASCII, or for the number of a
/// product.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::Barcode;
///
/// fn label(ui: &mut Ui, parcel: &str) {
///     ui.add(Barcode::new("Parcel", parcel).height(80.0));
///     ui.add(Barcode::ean13("Price tag", "4006381333931"));
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Barcode<'a> {
    name: Text<'a>,
    text: Text<'a>,
    kind: Kind,
    height: f32,
    line: f32,
    shows_text: bool,
}

impl<'a> Barcode<'a> {
    /// A code of the kind Code 128, with letters, digits and signs of ASCII. The name is what a screen reader
    /// says.
    pub fn new(name: impl Into<Text<'a>>, text: impl Into<Text<'a>>) -> Self {
        let (name, text) = (name.into(), text.into());
        Self { name, text, kind: Kind::Code128, height: 72.0, line: 1.6, shows_text: true }
    }

    /// The number of a product, with 12 digits, or 13 with the last one that checks the others.
    pub fn ean13(name: impl Into<Text<'a>>, digits: impl Into<Text<'a>>) -> Self {
        Self { kind: Kind::Ean13, ..Self::new(name, digits) }
    }

    /// Height of the lines in points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(8.0);
        self
    }

    /// Width of the thinnest line in points. All get thinner where there is no room.
    pub fn line(mut self, width: f32) -> Self {
        self.line = width.max(0.5);
        self
    }

    /// Leaves out the text below the lines.
    pub fn without_text(mut self) -> Self {
        self.shows_text = false;
        self
    }

    /// Whether there is a code for the text. One that has none shows an empty plate.
    pub fn is_valid(&self) -> bool {
        self.lines().is_some()
    }

    /// The text that people read, and which of its thin columns are dark.
    fn lines(&self) -> Option<(String, Vec<bool>)> {
        match self.kind {
            Kind::Code128 => Some((self.text.to_string(), code128(&self.text)?)),
            Kind::Ean13 => ean13(&self.text),
        }
    }
}

/// Lines and gaps, one after the other, as thin columns.
fn columns(widths: &str) -> impl Iterator<Item = bool> {
    widths.bytes().enumerate().flat_map(|(i, w)| (b'0'..w).map(move |_| i % 2 == 0))
}

fn code128(text: &str) -> Option<Vec<bool>> {
    if text.is_empty() || !text.bytes().all(|b| (b' '..=b'~').contains(&b)) {
        return None;
    }
    let values = values(text.as_bytes());
    let sum: usize = values.iter().enumerate().map(|(i, v)| i.max(1) * v).sum();
    let pattern = |v: usize| &WIDTHS[6 * v..6 * v + 6];
    let all = values.into_iter().chain([sum % 103]).map(pattern).chain([END]);
    Some(all.flat_map(columns).collect())
}

/// The values of a text, with two digits in one where there are many.
fn values(text: &[u8]) -> Vec<usize> {
    let digits = |from: usize| text[from..].iter().take_while(|b| b.is_ascii_digit()).count();
    let (mut out, mut at) = (Vec::new(), 0);
    let first = digits(0);
    let mut set = if first >= 4 || (first == 2 && text.len() == 2) { Set::C } else { Set::B };
    out.push(if set == Set::C { 105 } else { 104 });
    while at < text.len() {
        let n = digits(at);
        match set {
            Set::C if n >= 2 => {
                out.push(usize::from((text[at] - b'0') * 10 + text[at + 1] - b'0'));
                at += 2;
            }
            Set::C => {
                out.push(100);
                set = Set::B;
            }
            // Changing costs a sign, and one more to go back. An odd digit comes before it.
            Set::B if n % 2 == 0 && (n >= 6 || (n >= 4 && at + n == text.len())) => {
                out.push(99);
                set = Set::C;
            }
            Set::B => {
                out.push(usize::from(text[at] - b' '));
                at += 1;
            }
        }
    }
    out
}

/// The digit that checks the 12 others.
fn check_digit(digits: &[u8]) -> u8 {
    let sum: u32 =
        digits.iter().take(12).zip([1, 3].iter().cycle()).map(|(d, k)| u32::from(*d) * k).sum();
    ((10 - sum % 10) % 10) as u8
}

fn ean13(text: &str) -> Option<(String, Vec<bool>)> {
    const LEFT: [&str; 10] =
        ["3211", "2221", "2122", "1411", "1132", "1231", "1114", "1312", "1213", "3112"];
    /// Which of the first six digits have mirrored lines, for each first digit.
    const MIRRORED: [u8; 10] = [
        0b000000, 0b001011, 0b001101, 0b001110, 0b010011, 0b011001, 0b011100, 0b010101, 0b010110,
        0b011010,
    ];
    let mut digits: Vec<u8> =
        text.chars().map(|c| c.to_digit(10).map(|d| d as u8)).collect::<Option<_>>()?;
    let check = (digits.len() >= 12).then(|| check_digit(&digits))?;
    match digits.len() {
        12 => digits.push(check),
        13 if digits[12] == check => {}
        _ => return None,
    }
    let mut out = vec![true, false, true];
    for (i, d) in digits[1..7].iter().enumerate() {
        let widths = LEFT[usize::from(*d)];
        let turned = (MIRRORED[usize::from(digits[0])] >> (5 - i)) & 1 == 1;
        let widths = if turned { widths.chars().rev().collect() } else { widths.to_owned() };
        out.extend(columns(&widths).map(|dark| !dark));
    }
    out.extend([false, true, false, true, false]);
    for d in &digits[7..] {
        out.extend(columns(LEFT[usize::from(*d)]));
    }
    out.extend([true, false, true]);
    Some((digits.iter().map(|d| char::from(b'0' + d)).collect(), out))
}

impl Widget for Barcode<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        /// Thin columns at both sides that stay light.
        const EDGE: usize = 10;
        const INSET: f32 = 10.0;
        const TEXT: f32 = 22.0;
        let id = ui.name(("barcode", &*self.name));
        let lines = self.lines();
        let count = lines.as_ref().map_or(60, |(_, lines)| lines.len()) + 2 * EDGE;
        let ppp = ui.ctx.pixels_per_point();
        let room = ui.available_width().max(1.0);
        // A column is a whole number of pixels, or a scanner reads the wrong widths.
        let step = self.line.min(room / count as f32);
        let whole = (step * ppp).round().max(1.0) / ppp;
        let step = if whole * count as f32 <= room { whole } else { (step * ppp).floor() / ppp };
        let step = if step > 0.0 { step } else { room / count as f32 };
        let below = if self.shows_text { TEXT } else { INSET };
        let size = vec2(step * count as f32, INSET + self.height + below);
        let r = ui.allocate_response(id, size, Sense::Hover);
        draw_plate(ui, r.rect);
        if let Some((text, lines)) = &lines {
            let left = ((r.rect.min.x + step * EDGE as f32) * ppp).round() / ppp;
            let mut painter = ui.painter();
            let mut x = 0;
            while x < lines.len() {
                let len = lines[x..].iter().take_while(|dark| **dark).count();
                if len > 0 {
                    let (from, wide) = (left + step * x as f32, step * len as f32);
                    painter.fill(rect(from, r.rect.min.y + INSET, wide, self.height), 0.0, DARK);
                }
                x += len + 1;
            }
            if self.shows_text {
                let text = one_line(ui, text, &medium(12.0).monospace(), size.x - 2.0 * INSET);
                let at = vec2(r.rect.center().x - 0.5 * text.size.x, r.rect.max.y - TEXT + 3.0);
                ui.painter().text(at, &text, DARK);
            }
        }
        ui.describe(|| {
            let value = lines.map_or_else(|| self.text.to_string(), |(text, _)| text);
            AccessNode::new(id, Role::Image, r.rect, &*self.name).value(value)
        });
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sign_is_eleven_columns_wide() {
        assert_eq!(WIDTHS.len(), 106 * 6);
        let mut seen = std::collections::BTreeSet::new();
        for v in 0..106 {
            let widths = &WIDTHS[6 * v..6 * v + 6];
            assert_eq!(columns(widths).count(), 11, "value {v}");
            assert_eq!(columns(widths).filter(|d| *d).count() % 2, 0, "value {v}");
            assert!(seen.insert(widths), "value {v} is there twice");
        }
        assert_eq!(columns(END).count(), 13);
    }

    #[test]
    fn digits_are_taken_in_pairs() {
        assert_eq!(values(b"AB"), [104, 33, 34]);
        assert_eq!(values(b"123456"), [105, 12, 34, 56]);
        assert_eq!(values(b"A123456"), [104, 33, 99, 12, 34, 56]);
        assert_eq!(values(b"A1234567"), [104, 33, 17, 99, 23, 45, 67]);
        assert_eq!(values(b"12345"), [105, 12, 34, 100, 21]);
        assert_eq!(code128("ก"), None);
        assert_eq!(code128(""), None);
    }

    #[test]
    fn numbers_of_products_are_checked() {
        let full = ean13("400638133393").expect("it is right");
        assert_eq!((full.0.as_str(), full.1.len()), ("4006381333931", 95));
        assert_eq!(ean13("4006381333931").as_ref(), Some(&full));
        for bad in ["4006381333932", "", "123", "40063813339313", "40063813339x"] {
            assert!(!Barcode::ean13("", bad).is_valid(), "{bad}");
        }
    }
}
