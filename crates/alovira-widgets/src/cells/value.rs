//! What a cell holds once its formula was worked out.

use std::cmp::Ordering;
use std::fmt;

/// What is in a cell of [`Cells`](crate::Cells).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub enum CellValue {
    /// Nothing. Formulas count it as 0 or as a text without letters.
    #[default]
    Empty,
    /// A number, which is never infinite.
    Number(f64),
    /// A text.
    Text(String),
    /// `TRUE` or `FALSE`.
    Truth(bool),
    /// A formula that has no result.
    Error(CellError),
}

/// Why a formula has no result.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CellError {
    /// It cannot be read.
    Syntax,
    /// It asks for its own result.
    Cycle,
    /// It divides by zero.
    Division,
    /// There is no function with that name.
    Name,
    /// It names a cell that is not in the sheet.
    Cell,
    /// It works with something of the wrong kind, such as a text instead of a number.
    Value,
    /// A number is too large, or there is none, such as the root of -1.
    Number,
    /// What it looks for is not there.
    Missing,
}

impl CellError {
    /// What the cell shows.
    pub const fn text(self) -> &'static str {
        match self {
            Self::Syntax => "#ERROR!",
            Self::Cycle => "#CYCLE!",
            Self::Division => "#DIV/0!",
            Self::Name => "#NAME?",
            Self::Cell => "#REF!",
            Self::Value => "#VALUE!",
            Self::Number => "#NUM!",
            Self::Missing => "#N/A",
        }
    }
}

impl fmt::Display for CellError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.text())
    }
}

impl fmt::Display for CellValue {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Empty => Ok(()),
            // The last digits are never exact, and nobody wants to see all of them.
            Self::Number(n) => f.write_str(&number(*n, 10, 5)),
            Self::Text(t) => f.write_str(t),
            Self::Truth(on) => f.write_str(if *on { "TRUE" } else { "FALSE" }),
            Self::Error(e) => e.fmt(f),
        }
    }
}

/// A number as short as it can be read, with so many digits, or behind the point when it has a power.
fn number(n: f64, digits: i32, with_power: usize) -> String {
    let size = n.abs();
    if size == 0.0 {
        return "0".into();
    }
    if !(1e-6..1e15).contains(&size) {
        let text = format!("{n:.with_power$e}");
        let (digits, power) = text.split_once('e').expect("it is written with one");
        let digits = digits.trim_end_matches('0').trim_end_matches('.');
        return format!("{digits}E{power}");
    }
    let before = size.log10().floor() as i32 + 1;
    let after = (digits - before).max(0) as usize;
    let text = format!("{n:.after$}");
    if after == 0 {
        return text;
    }
    text.trim_end_matches('0').trim_end_matches('.').into()
}

/// A number that was written by hand, also one with a percent sign.
pub(super) fn written_number(text: &str) -> Option<f64> {
    let text = text.trim();
    // A formula divides as well. Many hundredths times 0.01 would be other numbers.
    let (digits, whole) = text.strip_suffix('%').map_or((text, 1.0), |t| (t.trim_end(), 100.0));
    // The words for infinity and for no number are texts here.
    if !digits.ends_with(|c: char| c.is_ascii_digit() || c == '.')
        || digits.contains(|c: char| c.is_alphabetic() && !matches!(c, 'e' | 'E'))
    {
        return None;
    }
    digits.parse::<f64>().ok().map(|n| n / whole).filter(|n| n.is_finite())
}

impl CellValue {
    /// What someone wrote into a cell that is not a formula.
    pub(super) fn written(text: &str) -> Self {
        if let Some(n) = written_number(text) {
            return Self::Number(n);
        }
        let word = text.trim();
        match text {
            "" => Self::Empty,
            _ if word.eq_ignore_ascii_case("true") => Self::Truth(true),
            _ if word.eq_ignore_ascii_case("false") => Self::Truth(false),
            _ => Self::Text(text.strip_prefix('\'').unwrap_or(text).into()),
        }
    }

    /// The longest text that is put together. A few formulas that each double the one before would fill the
    /// memory.
    pub(super) const MOST_BYTES: usize = 100_000;

    /// A text that was put together, unless it is too long.
    pub(super) fn text(text: String) -> Result<Self, CellError> {
        if text.len() > Self::MOST_BYTES { Err(CellError::Value) } else { Ok(Self::Text(text)) }
    }

    /// A result, unless it is too large to be one.
    pub(super) fn number(n: f64) -> Self {
        if n.is_finite() { Self::Number(n) } else { Self::Error(CellError::Number) }
    }

    pub(super) fn as_number(&self) -> Result<f64, CellError> {
        match self {
            Self::Empty => Ok(0.0),
            Self::Number(n) => Ok(*n),
            Self::Text(t) => written_number(t).ok_or(CellError::Value),
            Self::Truth(on) => Ok(f64::from(u8::from(*on))),
            Self::Error(e) => Err(*e),
        }
    }

    pub(super) fn as_truth(&self) -> Result<bool, CellError> {
        match self {
            Self::Text(t) if t.eq_ignore_ascii_case("true") => Ok(true),
            Self::Text(t) if t.eq_ignore_ascii_case("false") => Ok(false),
            other => other.as_number().map(|n| n != 0.0),
        }
    }

    pub(super) fn as_text(&self) -> Result<String, CellError> {
        match self {
            Self::Error(e) => Err(*e),
            // All digits that are exact. A formula may still count with the text.
            Self::Number(n) => Ok(number(*n, 15, 14)),
            other => Ok(other.to_string()),
        }
    }

    /// Numbers come before texts, and those before what is true or false. Texts are the same in
    /// large and small letters.
    pub(super) fn compare(&self, other: &Self) -> Result<Ordering, CellError> {
        let kind = |v: &Self| match v {
            Self::Text(_) => 1,
            Self::Truth(_) => 2,
            _ => 0,
        };
        Ok(match (self, other) {
            (Self::Error(e), _) | (_, Self::Error(e)) => return Err(*e),
            (Self::Empty, Self::Text(t)) => "".cmp(t),
            (Self::Text(t), Self::Empty) => t.as_str().cmp(""),
            (Self::Empty, Self::Truth(on)) => false.cmp(on),
            (Self::Truth(on), Self::Empty) => on.cmp(&false),
            (Self::Text(a), Self::Text(b)) => a.to_lowercase().cmp(&b.to_lowercase()),
            // Adding zero makes one of the zero with a minus.
            (a, b) if kind(a) == kind(b) => {
                (a.as_number()? + 0.0).total_cmp(&(b.as_number()? + 0.0))
            }
            (a, b) => kind(a).cmp(&kind(b)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_short() {
        for (n, text) in [
            (0.1 + 0.2, "0.3"),
            (1.0 / 3.0, "0.3333333333"),
            (-0.0, "0"),
            (1200.0, "1200"),
            (12_345_678_901.0, "12345678901"),
            (99.5, "99.5"),
            (1e20, "1E20"),
            (1.5e-9, "1.5E-9"),
            (-2.5, "-2.5"),
        ] {
            assert_eq!(CellValue::Number(n).to_string(), text);
        }
    }

    #[test]
    fn what_is_written_is_a_number_or_not() {
        for (text, n) in [("12", 12.0), (" -1.5 ", -1.5), ("50%", 0.5), ("1e3", 1000.0)] {
            assert_eq!(CellValue::written(text), CellValue::Number(n));
        }
        for text in ["inf", "NaN", "12 apples", "1,5", "%", "-", "1e999"] {
            assert_eq!(CellValue::written(text), CellValue::Text(text.into()));
        }
        assert_eq!(CellValue::written("'007"), CellValue::Text("007".into()));
        assert_eq!(CellValue::written("True"), CellValue::Truth(true));
    }
}
