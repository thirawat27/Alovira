//! Square codes that hold any text.

use std::sync::Arc;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Response, Sense, Ui, Vec2, Widget, rect, vec2};

use super::{DARK, draw_plate};
use crate::util::Text;

/// How much of a [`QrCode`] may be dirty or covered. More of it makes the code larger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum QrLevel {
    /// 7 percent.
    Low,
    /// 15 percent.
    #[default]
    Medium,
    /// 25 percent.
    High,
    /// 30 percent, for codes that are printed or have a logo on them.
    Highest,
}

/// A square code for the camera of a phone. It holds any text, such as an address of the web or a payment.
///
/// It is always dark on light, since many cameras do not read the other way.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::QrCode;
///
/// fn pay(ui: &mut Ui, shop: &str, baht: f64) {
///     // The number of the shop, such as 0XX-XXX-XXXX.
///     if let Some(payment) = QrCode::prompt_pay(shop, Some(baht)) {
///         ui.add(QrCode::new("Pay with your bank", &*payment).size(220.0));
///     }
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct QrCode<'a> {
    name: Text<'a>,
    text: Text<'a>,
    level: QrLevel,
    size: f32,
}

/// The squares of a code that was made before.
#[derive(Clone)]
struct Made {
    text: String,
    level: QrLevel,
    code: Option<Arc<Code>>,
}

impl<'a> QrCode<'a> {
    /// A code with a text. The name is what a screen reader says.
    pub fn new(name: impl Into<Text<'a>>, text: impl Into<Text<'a>>) -> Self {
        Self { name: name.into(), text: text.into(), level: QrLevel::default(), size: 180.0 }
    }

    /// How much of it may be covered and still be read.
    pub fn level(mut self, level: QrLevel) -> Self {
        self.level = level;
        self
    }

    /// Width and height in points, with the light edge that a camera needs.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(32.0);
        self
    }

    /// Whether the text fits into a code. The largest one holds 2,953 bytes with [`QrLevel::Low`], and
    /// 1,273 with [`QrLevel::Highest`]. A text that is too long shows an empty plate.
    pub fn fits(&self) -> bool {
        version_for(self.text.len(), self.level).is_some()
    }

    /// The text of a payment with PromptPay, which the apps of all banks in Thailand read. `to` is a
    /// number of a mobile phone, of a citizen or a company, or of an e-wallet. Without an amount in
    /// baht, the payer enters it. `None` for a number of another length, or an amount that is not
    /// above zero and below ten billion.
    ///
    /// Check it with the app of a bank before you show it to customers.
    pub fn prompt_pay(to: &str, baht: Option<f64>) -> Option<String> {
        let digits: String = to.chars().filter(char::is_ascii_digit).collect();
        if to.chars().any(|c| !c.is_ascii_digit() && !matches!(c, ' ' | '-' | '+')) {
            return None;
        }
        let (tag, number) = match digits.len() {
            10 if digits.starts_with('0') => ("01", format!("0066{}", &digits[1..])),
            11 if digits.starts_with("66") => ("01", format!("00{digits}")),
            // No number of a citizen or a company begins with two zeros.
            13 if digits.starts_with("0066") => ("01", digits),
            13 => ("02", digits),
            15 => ("03", digits),
            _ => return None,
        };
        let amount = match baht {
            Some(b) if (0.01..1e10).contains(&b) => Some(format!("{b:.2}")),
            Some(_) => return None,
            None => None,
        };
        let field = |tag: &str, value: &str| format!("{tag}{:02}{value}", value.len());
        let account = field("00", "A000000677010111") + &field(tag, &number);
        let mut all = field("00", "01");
        // One with an amount is for a single payment.
        all += &field("01", if amount.is_some() { "12" } else { "11" });
        all += &field("29", &account);
        all += &field("58", "TH");
        all += &field("53", "764");
        if let Some(amount) = amount {
            all += &field("54", &amount);
        }
        all += "6304";
        let sum = crc16(all.as_bytes());
        Some(format!("{all}{sum:04X}"))
    }

    fn made(&self, ui: &mut Ui, id: alovira_core::Id) -> Option<Arc<Code>> {
        let known = ui.ctx.try_get::<Made>(id);
        if let Some(m) = known.filter(|m| m.text == *self.text && m.level == self.level) {
            return m.code;
        }
        let code = Code::new(self.text.as_bytes(), self.level).map(Arc::new);
        let made = Made { text: self.text.to_string(), level: self.level, code: code.clone() };
        ui.ctx.set(id, made);
        code
    }
}

/// The sum at the end of a payment.
fn crc16(bytes: &[u8]) -> u16 {
    bytes.iter().fold(0xffff, |sum, b| {
        (0..8).fold(sum ^ (u16::from(*b) << 8), |s, _| {
            if s & 0x8000 == 0 { s << 1 } else { (s << 1) ^ 0x1021 }
        })
    })
}

impl Widget for QrCode<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        /// Squares around the code that stay light.
        const EDGE: usize = 4;
        let id = ui.name(("qr code", &*self.name));
        let side = self.size.min(ui.available_width()).max(1.0);
        let r = ui.allocate_response(id, Vec2::splat(side), Sense::Hover);
        draw_plate(ui, r.rect);
        if let Some(code) = self.made(ui, id) {
            // A square is a whole number of pixels, or some would look wider than others.
            let ppp = ui.ctx.pixels_per_point();
            let step = side / (code.side + 2 * EDGE) as f32;
            let whole = (step * ppp).floor() / ppp;
            let step = if whole > 0.0 { whole } else { step };
            let start = r.rect.center() - Vec2::splat(0.5 * step * code.side as f32);
            let start = vec2((start.x * ppp).round(), (start.y * ppp).round()) / ppp;
            let mut painter = ui.painter();
            for y in 0..code.side {
                let mut x = 0;
                while x < code.side {
                    let len = (x..code.side).take_while(|x| code.is_dark(*x, y)).count();
                    if len > 0 {
                        let (left, top) = (start.x + step * x as f32, start.y + step * y as f32);
                        painter.fill(rect(left, top, step * len as f32, step), 0.0, DARK);
                    }
                    x += len + 1;
                }
            }
        }
        ui.describe(|| {
            AccessNode::new(id, Role::Image, r.rect, &*self.name).value(self.text.to_string())
        });
        r
    }
}

// ---- The code itself, as ISO 18004 has it. ----

/// Bytes that mend mistakes in each block, for each level and version.
const MENDING: [[u8; 40]; 4] = [
    [
        7, 10, 15, 20, 26, 18, 20, 24, 30, 18, 20, 24, 26, 30, 22, 24, 28, 30, 28, 28, 28, 28, 30,
        30, 26, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30,
    ],
    [
        10, 16, 26, 18, 24, 16, 18, 22, 22, 26, 30, 22, 22, 24, 24, 28, 28, 26, 26, 26, 26, 28, 28,
        28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28,
    ],
    [
        13, 22, 18, 26, 18, 24, 18, 22, 20, 24, 28, 26, 24, 20, 30, 24, 28, 28, 26, 30, 28, 30, 30,
        30, 30, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30,
    ],
    [
        17, 28, 22, 16, 22, 28, 26, 26, 24, 28, 24, 28, 22, 24, 24, 30, 28, 28, 26, 28, 30, 24, 30,
        30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30,
    ],
];

/// Blocks, for each level and version.
const BLOCKS: [[u8; 40]; 4] = [
    [
        1, 1, 1, 1, 1, 2, 2, 2, 2, 4, 4, 4, 4, 4, 6, 6, 6, 6, 7, 8, 8, 9, 9, 10, 12, 12, 12, 13,
        14, 15, 16, 17, 18, 19, 19, 20, 21, 22, 24, 25,
    ],
    [
        1, 1, 1, 2, 2, 4, 4, 4, 5, 5, 5, 8, 9, 9, 10, 10, 11, 13, 14, 16, 17, 17, 18, 20, 21, 23,
        25, 26, 28, 29, 31, 33, 35, 37, 38, 40, 43, 45, 47, 49,
    ],
    [
        1, 1, 2, 2, 4, 4, 6, 6, 8, 8, 8, 10, 12, 16, 12, 17, 16, 18, 21, 20, 23, 23, 25, 27, 29,
        34, 34, 35, 38, 40, 43, 45, 48, 51, 53, 56, 59, 62, 65, 68,
    ],
    [
        1, 1, 2, 4, 4, 4, 5, 6, 8, 8, 11, 11, 16, 16, 18, 16, 19, 21, 25, 25, 25, 34, 30, 32, 35,
        37, 40, 42, 45, 48, 51, 54, 57, 60, 63, 66, 70, 74, 77, 81,
    ],
];

/// Squares that hold data in a version, from 1 to 40.
fn data_squares(version: usize) -> usize {
    let mut n = (16 * version + 128) * version + 64;
    if version >= 2 {
        let marks = version / 7 + 2;
        n -= (25 * marks - 10) * marks - 55;
        if version >= 7 {
            n -= 36;
        }
    }
    n
}

/// Bytes of the text and its head in a version.
fn data_bytes(version: usize, level: QrLevel) -> usize {
    let (l, v) = (level as usize, version - 1);
    data_squares(version) / 8 - usize::from(MENDING[l][v]) * usize::from(BLOCKS[l][v])
}

/// Bits of the number that tells how long the text is.
const fn length_bits(version: usize) -> usize {
    if version < 10 { 8 } else { 16 }
}

/// The smallest version for a number of bytes.
fn version_for(len: usize, level: QrLevel) -> Option<usize> {
    (1..=40).find(|v| 4 + length_bits(*v) + 8 * len <= 8 * data_bytes(*v, level))
}

/// Multiplies two numbers of the field with 256 elements.
fn times(a: u8, b: u8) -> u8 {
    (0..8).rev().fold(0u8, |z, i| {
        let z = (z << 1) ^ if z & 0x80 == 0 { 0 } else { 0x1d };
        if (b >> i) & 1 == 1 { z ^ a } else { z }
    })
}

/// The polynomial that makes `degree` mending bytes, without its first factor, which is 1.
fn divisor(degree: usize) -> Vec<u8> {
    let mut out = vec![0; degree];
    out[degree - 1] = 1;
    let mut root = 1;
    for _ in 0..degree {
        for i in 0..degree {
            out[i] = times(out[i], root) ^ out.get(i + 1).copied().unwrap_or(0);
        }
        root = times(root, 2);
    }
    out
}

fn mending(data: &[u8], divisor: &[u8]) -> Vec<u8> {
    let mut rest = vec![0; divisor.len()];
    for b in data {
        let factor = b ^ rest.remove(0);
        rest.push(0);
        rest.iter_mut().zip(divisor).for_each(|(r, d)| *r ^= times(*d, factor));
    }
    rest
}

/// The text with its head, filled up to the end.
fn data(bytes: &[u8], version: usize, level: QrLevel) -> Vec<u8> {
    let most = data_bytes(version, level);
    let mut bits: Vec<bool> = Vec::with_capacity(8 * most);
    let mut add = |value: usize, count: usize| {
        bits.extend((0..count).rev().map(|i| (value >> i) & 1 == 1));
    };
    add(0b0100, 4);
    add(bytes.len(), length_bits(version));
    bytes.iter().for_each(|b| add(usize::from(*b), 8));
    bits.extend([false; 4].iter().take(8 * most - bits.len()));
    bits.resize(bits.len().next_multiple_of(8), false);
    let byte = |b: &[bool]| b.iter().fold(0u8, |n, bit| (n << 1) | u8::from(*bit));
    let mut out: Vec<u8> = bits.chunks(8).map(byte).collect();
    let fill = [0xec, 0x11].into_iter().cycle().take(most - out.len());
    out.extend(fill);
    out
}

/// Cuts the data into blocks, adds what mends them, and mixes them.
fn mixed(data: &[u8], version: usize, level: QrLevel) -> Vec<u8> {
    let (l, v) = (level as usize, version - 1);
    let (count, more) = (usize::from(BLOCKS[l][v]), usize::from(MENDING[l][v]));
    let all = data_squares(version) / 8;
    // The last blocks have a byte more than the first ones.
    let (short, short_ones) = (all / count - more, count - all % count);
    let divisor = divisor(more);
    let (mut blocks, mut from) = (Vec::with_capacity(count), 0);
    for i in 0..count {
        let len = short + usize::from(i >= short_ones);
        let part = &data[from..from + len];
        blocks.push((part, mending(part, &divisor)));
        from += len;
    }
    let mut out = Vec::with_capacity(all);
    for i in 0..=short {
        out.extend(blocks.iter().filter_map(|(part, _)| part.get(i)));
    }
    for i in 0..more {
        out.extend(blocks.iter().map(|(_, mend)| mend[i]));
    }
    out
}

/// The squares of a code.
#[derive(Clone, Debug, PartialEq)]
struct Code {
    side: usize,
    dark: Vec<bool>,
    /// Those of the pattern that cameras look for. They hold no data.
    fixed: Vec<bool>,
}

impl Code {
    /// `None` for a text that is too long.
    fn new(text: &[u8], level: QrLevel) -> Option<Self> {
        let version = version_for(text.len(), level)?;
        let side = 17 + 4 * version;
        let empty = vec![false; side * side];
        let mut code = Self { side, dark: empty.clone(), fixed: empty };
        code.draw_pattern(version);
        code.draw_format(level, 0);
        code.draw_data(&mixed(&data(text, version, level), version, level));
        // The mask with the fewest places that confuse a camera.
        let masked = (0..8).map(|mask| {
            let mut code = code.clone();
            code.mask(mask);
            code.draw_format(level, mask);
            code
        });
        masked.min_by_key(Self::confusion)
    }

    fn is_dark(&self, x: usize, y: usize) -> bool {
        self.dark[y * self.side + x]
    }

    fn fix(&mut self, x: usize, y: usize, dark: bool) {
        let i = y * self.side + x;
        (self.dark[i], self.fixed[i]) = (dark, true);
    }

    fn draw_pattern(&mut self, version: usize) {
        let last = self.side - 1;
        for i in 0..self.side {
            self.fix(6, i, i % 2 == 0);
            self.fix(i, 6, i % 2 == 0);
        }
        // Three large squares, with a light line around them.
        for (cx, cy) in [(3, 3), (last - 3, 3), (3, last - 3)] {
            for dy in 0..9usize {
                for dx in 0..9usize {
                    let (x, y) = ((cx + dx).wrapping_sub(4), (cy + dy).wrapping_sub(4));
                    if x < self.side && y < self.side {
                        let far = dx.abs_diff(4).max(dy.abs_diff(4));
                        self.fix(x, y, far != 2 && far != 4);
                    }
                }
            }
        }
        let places = small_squares(version);
        let end = places.len().saturating_sub(1);
        for (i, cx) in places.iter().enumerate() {
            for (j, cy) in places.iter().enumerate() {
                // The corners have the large ones.
                if matches!((i, j), (0, 0)) || (i, j) == (0, end) || (i, j) == (end, 0) {
                    continue;
                }
                for dy in 0..5usize {
                    for dx in 0..5usize {
                        let far = dx.abs_diff(2).max(dy.abs_diff(2));
                        self.fix(cx + dx - 2, cy + dy - 2, far != 1);
                    }
                }
            }
        }
        if version >= 7 {
            let rest = (0..12).fold(version, |r, _| (r << 1) ^ ((r >> 11) * 0x1f25));
            let bits = (version << 12) | rest;
            for i in 0..18 {
                let (far, near) = (self.side - 11 + i % 3, i / 3);
                let dark = (bits >> i) & 1 == 1;
                self.fix(far, near, dark);
                self.fix(near, far, dark);
            }
        }
    }

    /// Writes the level and the mask, twice.
    fn draw_format(&mut self, level: QrLevel, mask: usize) {
        let level = [1, 0, 3, 2][level as usize];
        let value = (level << 3) | mask;
        let rest = (0..10).fold(value, |r, _| (r << 1) ^ ((r >> 9) * 0x537));
        let bits = ((value << 10) | rest) ^ 0x5412;
        let bit = |i: usize| (bits >> i) & 1 == 1;
        let side = self.side;
        for i in 0..6 {
            self.fix(8, i, bit(i));
        }
        self.fix(8, 7, bit(6));
        self.fix(8, 8, bit(7));
        self.fix(7, 8, bit(8));
        for i in 9..15 {
            self.fix(14 - i, 8, bit(i));
        }
        for i in 0..8 {
            self.fix(side - 1 - i, 8, bit(i));
        }
        for i in 8..15 {
            self.fix(8, side - 15 + i, bit(i));
        }
        self.fix(8, side - 8, true);
    }

    /// Writes the data in lines two squares wide, up and down from the right.
    fn draw_data(&mut self, bytes: &[u8]) {
        let (mut i, side) = (0, self.side);
        let rights = (0..side).rev().step_by(2).map(|x| if x <= 6 { x - 1 } else { x });
        for (n, right) in rights.take(side / 2).enumerate() {
            for step in 0..side {
                let y = if n % 2 == 0 { side - 1 - step } else { step };
                for x in [right, right - 1] {
                    let at = y * side + x;
                    if !self.fixed[at] && i < 8 * bytes.len() {
                        self.dark[at] = (bytes[i / 8] >> (7 - i % 8)) & 1 == 1;
                        i += 1;
                    }
                }
            }
        }
    }

    fn mask(&mut self, mask: usize) {
        for y in 0..self.side {
            for x in 0..self.side {
                let turned = match mask {
                    0 => (x + y) % 2,
                    1 => y % 2,
                    2 => x % 3,
                    3 => (x + y) % 3,
                    4 => (x / 3 + y / 2) % 2,
                    5 => x * y % 2 + x * y % 3,
                    6 => (x * y % 2 + x * y % 3) % 2,
                    _ => ((x + y) % 2 + x * y % 3) % 2,
                } == 0;
                let i = y * self.side + x;
                self.dark[i] ^= turned && !self.fixed[i];
            }
        }
    }

    /// How hard it is to read: long lines, blocks, what looks like a large square, and too much of one
    /// color.
    fn confusion(&self) -> usize {
        let n = self.side;
        let mut sum = 0;
        for across in [false, true] {
            for line in 0..n {
                let at = |i| if across { self.is_dark(i, line) } else { self.is_dark(line, i) };
                let (mut run, mut last) = (0, None);
                for i in 0..n {
                    let now = Some(at(i));
                    run = if now == last { run + 1 } else { 1 };
                    last = now;
                    sum += match run {
                        5 => 3,
                        6.. => 1,
                        _ => 0,
                    };
                }
                const SQUARE: [bool; 7] = [true, false, true, true, true, false, true];
                for i in 0..=n.saturating_sub(7) {
                    if (0..7).all(|k| at(i + k) == SQUARE[k]) {
                        // Beyond the edge it is light.
                        let light = |mut k: std::ops::Range<usize>| k.all(|k| k >= n || !at(k));
                        let before = (i.saturating_sub(4)..i).all(|k| !at(k));
                        sum += 40 * (usize::from(before) + usize::from(light(i + 7..i + 11)));
                    }
                }
            }
        }
        for y in 1..n {
            for x in 1..n {
                let c = self.is_dark(x, y);
                let same = [(x - 1, y), (x, y - 1), (x - 1, y - 1)];
                sum += 3 * usize::from(same.iter().all(|(x, y)| self.is_dark(*x, *y) == c));
            }
        }
        let dark = self.dark.iter().filter(|d| **d).count();
        sum + 10 * ((20 * dark).abs_diff(10 * n * n) / (n * n))
    }
}

/// Where the middles of the small squares are, across and down.
fn small_squares(version: usize) -> Vec<usize> {
    if version == 1 {
        return Vec::new();
    }
    let count = version / 7 + 2;
    let step = (version * 8 + count * 3 + 5) / (count * 4 - 4) * 2;
    let last = 4 * version + 10;
    let mut out: Vec<usize> = (0..count - 1).map(|i| last - i * step).collect();
    out.push(6);
    out.reverse();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A number that changes with every square.
    fn mark(code: &Code) -> u64 {
        code.dark
            .iter()
            .fold(0xcbf2_9ce4_8422_2325, |h, d| (h ^ u64::from(*d)).wrapping_mul(0x0100_0000_01b3))
    }

    #[test]
    fn codes_stay_as_they_were_read() {
        // These were read back by another program, as were codes of all sizes and levels.
        let mark = |len: usize, level| {
            let text: Vec<u8> = (0..len).map(|i| b'!' + (i * 7 % 90) as u8).collect();
            Code::new(&text, level).map(|c| (c.side, mark(&c)))
        };
        assert_eq!(mark(10, QrLevel::Medium), Some((21, 16604741685708071719)));
        assert_eq!(mark(200, QrLevel::High), Some((65, 6800939580577746625)));
        assert_eq!(mark(2900, QrLevel::Low), Some((177, 6318354422504410433)));
    }

    #[test]
    fn payments_have_the_form_that_banks_read() {
        // From the documentation of the format.
        assert_eq!(
            QrCode::prompt_pay("080-123-4567", None).as_deref(),
            Some("00020101021129370016A000000677010111011300668012345675802TH530376463046197")
        );
        // The same phone from abroad. It has as many digits as the number of a citizen.
        assert_eq!(
            QrCode::prompt_pay("0066 80 123 4567", None),
            QrCode::prompt_pay("080-123-4567", None)
        );
        let phone = QrCode::prompt_pay("+66 80 123 4567", Some(420.0));
        assert!(phone.is_some_and(|p| p.contains("0113006680123456") && p.contains("5406420.00")));
        assert!(
            QrCode::prompt_pay("1234567890123", None)
                .is_some_and(|p| p.contains("02131234567890123"))
        );
        for bad in ["", "12345", "08012345678901234", "08o1234567", "๐๘๐๑๒๓๔๕๖๗"]
        {
            assert_eq!(QrCode::prompt_pay(bad, None), None, "{bad}");
        }
        for bad in [0.0, -5.0, f64::NAN, f64::INFINITY, 1e12] {
            assert_eq!(QrCode::prompt_pay("0801234567", Some(bad)), None, "{bad}");
        }
    }

    #[test]
    fn a_text_gets_the_smallest_code_that_holds_it() {
        let side = |len, level| Code::new(&vec![b'a'; len], level).map(|c| c.side);
        assert_eq!(side(0, QrLevel::Low), Some(21));
        assert_eq!((side(17, QrLevel::Low), side(18, QrLevel::Low)), (Some(21), Some(25)));
        assert_eq!((side(7, QrLevel::Highest), side(8, QrLevel::Highest)), (Some(21), Some(25)));
        assert_eq!((side(2953, QrLevel::Low), side(2954, QrLevel::Low)), (Some(177), None));
        assert_eq!((side(1273, QrLevel::Highest), side(1274, QrLevel::Highest)), (Some(177), None));
        assert!(!QrCode::new("", "x".repeat(3000)).fits());
    }

    #[test]
    fn all_squares_with_data_are_filled() {
        for version in 1..=40 {
            let side = 17 + 4 * version;
            let empty = vec![false; side * side];
            let mut code = Code { side, dark: empty.clone(), fixed: empty };
            code.draw_pattern(version);
            code.draw_format(QrLevel::Low, 0);
            let free = code.fixed.iter().filter(|f| !**f).count();
            assert_eq!(free, data_squares(version), "version {version}");
        }
    }
}
