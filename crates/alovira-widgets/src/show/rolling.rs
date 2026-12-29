//! A number whose digits roll.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Response, Sense, TextStyle, Ui, Widget, rect, vec2};

use super::countdown::roll;
use crate::util::{Text, semibold};

/// A number whose digits roll to their new place when it changes, with a mark between thousands.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::RollingNumber;
///
/// fn visits(ui: &mut Ui, visits: i64) {
///     ui.add(RollingNumber::new("Visits today", visits));
///     ui.add(RollingNumber::new("In the tin", 815_050).decimals(2).prefix("฿"));
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct RollingNumber<'a> {
    name: Text<'a>,
    value: i64,
    decimals: usize,
    prefix: Text<'a>,
    suffix: Text<'a>,
    style: TextStyle,
    color: Option<Color>,
}

/// A number with its last digits behind a point, and commas.
fn written(value: i64, decimals: usize) -> String {
    let digits = value.unsigned_abs().to_string();
    let digits = format!("{digits:0>width$}", width = decimals + 1);
    let (whole, part) = digits.split_at(digits.len() - decimals);
    let mut out = String::from(if value < 0 { "-" } else { "" });
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if !part.is_empty() {
        out.push('.');
        out.push_str(part);
    }
    out
}

impl<'a> RollingNumber<'a> {
    /// A whole number. The name is what a screen reader says.
    pub fn new(name: impl Into<Text<'a>>, value: i64) -> Self {
        let (prefix, suffix) = ("".into(), "".into());
        let style = semibold(28.0);
        Self { name: name.into(), value, decimals: 0, prefix, suffix, style, color: None }
    }

    /// The last digits stand behind a point: 1234 with two decimals is 12.34.
    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals.min(12);
        self
    }

    /// Text before the number.
    pub fn prefix(mut self, prefix: impl Into<Text<'a>>) -> Self {
        self.prefix = prefix.into();
        self
    }

    /// Text behind the number.
    pub fn suffix(mut self, suffix: impl Into<Text<'a>>) -> Self {
        self.suffix = suffix.into();
        self
    }

    /// Size, weight and font.
    pub fn style(mut self, style: TextStyle) -> Self {
        self.style = style;
        self
    }

    /// Color of the text.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

impl Widget for RollingNumber<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("rolling number", &*self.name));
        let number = written(self.value, self.decimals);
        let widest = |ui: &mut Ui| {
            let each = (0..10).map(|d: u8| ui.layout_text(&d.to_string(), &self.style, None).size);
            each.reduce(|a, b| a.max(b)).unwrap_or_default()
        };
        let digit = widest(ui);
        let other = |ui: &mut Ui, text: &str| ui.layout_text(text, &self.style, None);
        let (prefix, suffix) = (other(ui, &self.prefix), other(ui, &self.suffix));
        // From the right, so that a digit more changes nothing at the others.
        let mut signs: Vec<_> = Vec::new();
        for (i, c) in number.chars().rev().enumerate() {
            let text = c.to_digit(10).is_none().then(|| other(ui, c.encode_utf8(&mut [0; 4])));
            let width = text.as_ref().map_or(digit.x, |t| t.size.x);
            signs.push((i, c, text, width));
        }
        signs.reverse();
        let width: f32 = signs.iter().map(|s| s.3).sum();
        let size = vec2(prefix.size.x + width + suffix.size.x, digit.y);
        let r = ui.allocate_response(id, size, Sense::Hover);
        let ink = self.color.unwrap_or(ui.surface.text());
        let mut at = r.rect.min;
        ui.painter().text(at, &prefix, ink);
        at.x += prefix.size.x;
        for (i, c, text, width) in signs {
            match (c.to_digit(10), text) {
                (_, Some(text)) => ui.painter().text(at, &text, ink),
                (Some(d), None) => {
                    let tile = rect(at.x, at.y, width, digit.y);
                    roll(ui, id.with(i), tile, &[d as u8], (&self.style, width, ink));
                }
                _ => {}
            }
            at.x += width;
        }
        ui.painter().text(at, &suffix, ink);
        ui.describe(|| {
            let said = format!("{}{number}{}", self.prefix, self.suffix);
            AccessNode::new(id, Role::Label, r.rect, &*self.name).value(said)
        });
        r
    }
}

#[cfg(test)]
mod tests {
    use super::written;

    #[test]
    fn numbers_are_written_with_marks() {
        let all = [(0, 0), (999, 0), (1000, 0), (-1_234_567, 0), (5, 2), (-123_456, 2)];
        let all = all.map(|(v, d)| written(v, d));
        assert_eq!(all, ["0", "999", "1,000", "-1,234,567", "0.05", "-1,234.56"]);
        assert_eq!(written(i64::MIN, 0), "-9,223,372,036,854,775,808");
    }
}
