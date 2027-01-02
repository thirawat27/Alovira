//! The functions of formulas.

use std::cmp::Ordering;

use super::value::{CellError, CellValue};
use super::{Cells, area};
use crate::grid::GridCell;

use CellValue::{Empty, Number, Text, Truth};

/// What a function works with: a single value, or cells.
#[derive(Clone, Debug)]
pub(super) enum Given<'a> {
    One(CellValue),
    /// One cell with what is in it, which can also stand for a single value.
    Cell(GridCell, &'a CellValue),
    Cells(GridCell, GridCell),
}

impl Given<'_> {
    /// The first and the last cell of what is no value on its own.
    fn cells(&self) -> Option<(GridCell, GridCell)> {
        match self {
            Self::One(_) => None,
            Self::Cell(cell, _) => Some((*cell, *cell)),
            Self::Cells(from, to) => Some((*from, *to)),
        }
    }
}

macro_rules! functions {
    ($($name:ident $text:literal $least:literal $most:tt,)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(super) enum Function { $($name,)* }

        impl Function {
            /// Their names, in the order of the letters.
            #[cfg(test)]
            const NAMES: &[&str] = &[$($text,)*];

            pub(super) fn named(name: &str) -> Option<Self> {
                match name { $($text => Some(Self::$name),)* _ => None }
            }

            /// Whether it can work with so many values.
            pub(super) fn takes(self, count: usize) -> bool {
                match self { $(Self::$name => ($least..=$most).contains(&count),)* }
            }
        }
    };
}

const MANY: usize = usize::MAX;

functions! {
    Abs "ABS" 1 1,
    And "AND" 1 MANY,
    Average "AVERAGE" 1 MANY,
    AverageIf "AVERAGEIF" 2 3,
    Concat "CONCAT" 1 MANY,
    Count "COUNT" 1 MANY,
    CountA "COUNTA" 1 MANY,
    CountIf "COUNTIF" 2 2,
    If "IF" 2 3,
    IfError "IFERROR" 2 2,
    Int "INT" 1 1,
    Left "LEFT" 1 2,
    Len "LEN" 1 1,
    Lower "LOWER" 1 1,
    Max "MAX" 1 MANY,
    Median "MEDIAN" 1 MANY,
    Mid "MID" 3 3,
    Min "MIN" 1 MANY,
    Mod "MOD" 2 2,
    Not "NOT" 1 1,
    Or "OR" 1 MANY,
    Pi "PI" 0 0,
    Power "POWER" 2 2,
    Product "PRODUCT" 1 MANY,
    Right "RIGHT" 1 2,
    Round "ROUND" 1 2,
    RoundDown "ROUNDDOWN" 1 2,
    RoundUp "ROUNDUP" 1 2,
    Sqrt "SQRT" 1 1,
    Sum "SUM" 1 MANY,
    SumIf "SUMIF" 2 3,
    Trim "TRIM" 1 1,
    Upper "UPPER" 1 1,
    VLookup "VLOOKUP" 3 4,
}

/// Whether a cell counts that lies so to the value of a test.
type Fits = fn(Ordering) -> bool;

type Outcome<T = CellValue> = Result<T, CellError>;

/// Every number in what is given. In cells, other things do not count.
fn numbers(given: &[Given<'_>], cells: &Cells) -> Outcome<Vec<f64>> {
    let mut all = Vec::new();
    for g in given {
        match g.cells() {
            None => all.push(one(g)?.as_number()?),
            Some((from, to)) => {
                for (_, slot) in cells.filled(from, to) {
                    match &slot.value {
                        Number(n) => all.push(*n),
                        CellValue::Error(e) => return Err(*e),
                        _ => {}
                    }
                }
            }
        }
    }
    Ok(all)
}

/// Whether each of what is given is true. In cells, texts and empty ones do not count.
fn truths(given: &[Given<'_>], cells: &Cells) -> Outcome<Vec<bool>> {
    let mut all = Vec::new();
    for g in given {
        match g.cells() {
            None => all.push(one(g)?.as_truth()?),
            Some((from, to)) => {
                for (_, slot) in cells.filled(from, to) {
                    if !matches!(slot.value, Empty | Text(_)) {
                        all.push(slot.value.as_truth()?);
                    }
                }
            }
        }
    }
    if all.is_empty() { Err(CellError::Value) } else { Ok(all) }
}

/// What a cell has to be to count, such as `">5"` or `"Rome"`.
struct Test {
    fits: Fits,
    /// It counts what is something else, which may be of another kind.
    not: bool,
    value: CellValue,
}

impl Test {
    fn new(value: CellValue) -> Self {
        let Text(text) = &value else { return Self { fits: Ordering::is_eq, not: false, value } };
        let signs: [(&str, Fits); 6] = [
            ("<>", Ordering::is_ne),
            ("<=", Ordering::is_le),
            (">=", Ordering::is_ge),
            ("<", Ordering::is_lt),
            (">", Ordering::is_gt),
            ("=", Ordering::is_eq),
        ];
        let found =
            signs.iter().find_map(|(sign, fits)| Some((*sign, *fits, text.strip_prefix(sign)?)));
        let (sign, fits, rest) = found.unwrap_or(("=", Ordering::is_eq, text));
        Self { fits, not: sign == "<>", value: CellValue::written(rest) }
    }

    fn passes(&self, v: &CellValue) -> bool {
        match (v, &self.value) {
            (CellValue::Error(_), _) => false,
            (Empty, Empty) | (Number(_), Number(_)) | (Text(_), Text(_)) | (Truth(_), Truth(_)) => {
                v.compare(&self.value).is_ok_and(self.fits)
            }
            _ => self.not,
        }
    }
}

/// The numbers beside the cells that pass a test, or in them.
fn chosen(given: &[Given<'_>], cells: &Cells) -> Outcome<Vec<f64>> {
    let (from, to) = given[0].cells().ok_or(CellError::Value)?;
    let test = match &given[1] {
        Given::One(test) => test.clone(),
        Given::Cell(_, test) => (*test).clone(),
        Given::Cells(..) => return Err(CellError::Value),
    };
    let test = Test::new(test);
    let (first, _) = given.get(2).unwrap_or(&given[0]).cells().ok_or(CellError::Value)?;
    let last = GridCell {
        row: first.row + (to.row - from.row),
        column: first.column + (to.column - from.column),
    };
    let mut all = Vec::new();
    for (cell, slot) in cells.filled(first, last) {
        let row = from.row + (cell.row - first.row);
        let tested = GridCell { row, column: from.column + (cell.column - first.column) };
        match &slot.value {
            Number(n) if test.passes(cells.value(tested)) => all.push(*n),
            CellValue::Error(e) if test.passes(cells.value(tested)) => return Err(*e),
            _ => {}
        }
    }
    Ok(all)
}

/// Rounds to so many digits behind the point, or before it if that is less than 0.
fn rounded(n: f64, digits: f64, round: fn(f64) -> f64) -> f64 {
    let digits = digits.trunc().clamp(-300.0, 300.0) as i32;
    let scale = 10_f64.powi(digits.abs());
    let large = if digits < 0 { n / scale } else { n * scale };
    // There is nothing left to round in it.
    if !large.is_finite() || large.abs() > 1e15 {
        return n;
    }
    // 1.005 is a little less than that in the computer.
    let near = (large * (1.0 + 4.0 * f64::EPSILON)).round();
    let large = if (large - near).abs() <= 4.0 * f64::EPSILON * large.abs() { near } else { large };
    let large = if (large.fract().abs() - 0.5).abs() <= 4.0 * f64::EPSILON * large.abs() {
        large.trunc() + 0.5 * large.signum()
    } else {
        large
    };
    if digits < 0 { round(large) * scale } else { round(large) / scale }
}

/// Rounds away from 0.
fn up(n: f64) -> f64 {
    n.abs().ceil() * n.signum()
}

fn average(all: &[f64]) -> Outcome<f64> {
    if all.is_empty() { Err(CellError::Division) } else { Ok(sum(all) / all.len() as f64) }
}

fn sum(all: &[f64]) -> f64 {
    all.iter().sum::<f64>() + 0.0
}

fn median(mut all: Vec<f64>) -> Outcome<f64> {
    if all.is_empty() {
        return Err(CellError::Number);
    }
    all.sort_by(f64::total_cmp);
    let middle = all.len() / 2;
    Ok(if all.len() % 2 == 1 { all[middle] } else { 0.5 * (all[middle - 1] + all[middle]) })
}

/// Looks for a value in the first column, and returns what is in another one of that row.
fn look_up(given: &[Given<'_>], cells: &Cells) -> Outcome {
    let (from, to) = given[1].cells().ok_or(CellError::Value)?;
    let wanted = one(&given[0])?;
    let column = one(&given[2])?.as_number()?.trunc();
    let exact = !given.get(3).map_or(Ok(true), |g| one(g)?.as_truth())?;
    if column < 1.0 {
        return Err(CellError::Value);
    }
    if column > (to.column - from.column + 1) as f64 {
        return Err(CellError::Cell);
    }
    let test = Test { fits: Ordering::is_eq, not: false, value: wanted.clone() };
    let first = |row: &usize| cells.value(GridCell { row: *row, column: from.column });
    let rows = || {
        let filled = cells.filled(from, GridCell { column: from.column, ..to });
        filled.into_iter().map(|(c, _)| c.row)
    };
    let row = if *wanted == Empty {
        // Only what is empty is the same, and that is not among the filled ones.
        let mut rows = from.row..=to.row;
        if exact { rows.find(|r| *first(r) == Empty) } else { rows.rfind(|r| *first(r) == Empty) }
    } else if exact {
        rows().find(|row| test.passes(first(row)))
    } else {
        // The rows are in order, and the last one counts that is not beyond the value. What is of another
        // kind, such as a title above them, passes neither test.
        let beyond = Test { fits: Ordering::is_gt, not: false, value: wanted.clone() };
        let below = Test { fits: Ordering::is_le, ..test };
        let rows = rows().take_while(|row| !beyond.passes(first(row)));
        rows.filter(|row| below.passes(first(row))).last()
    };
    let row = row.ok_or(CellError::Missing)?;
    Ok(cells.value(GridCell { row, column: from.column + column as usize - 1 }).clone())
}

/// A single value. Several cells are none.
fn one<'a>(given: &'a Given<'_>) -> Outcome<&'a CellValue> {
    match given {
        Given::One(CellValue::Error(e)) | Given::Cell(_, CellValue::Error(e)) => Err(*e),
        Given::One(v) => Ok(v),
        Given::Cell(_, v) => Ok(v),
        Given::Cells(..) => Err(CellError::Value),
    }
}

/// How many letters a function takes.
fn letters(given: Option<&Given<'_>>) -> Outcome<usize> {
    let n = given.map_or(Ok(1.0), |g| one(g)?.as_number())?;
    if n < 0.0 { Err(CellError::Value) } else { Ok(n as usize) }
}

impl Function {
    pub(super) fn call(self, given: &[Given<'_>], cells: &Cells) -> CellValue {
        self.outcome(given, cells).unwrap_or_else(CellValue::Error)
    }

    fn outcome(self, given: &[Given<'_>], cells: &Cells) -> Outcome {
        let number = |i: usize| one(&given[i])?.as_number();
        let text = |i: usize| one(&given[i])?.as_text();
        let digits = || if given.len() > 1 { number(1) } else { Ok(0.0) };
        let all = || numbers(given, cells);
        Ok(CellValue::number(match self {
            Self::If => {
                let chosen = if one(&given[0])?.as_truth()? { 1 } else { 2 };
                return given.get(chosen).map_or(Ok(Truth(false)), |g| one(g).cloned());
            }
            Self::IfError => return one(&given[0]).or_else(|_| one(&given[1])).cloned(),
            Self::And => return Ok(Truth(truths(given, cells)?.iter().all(|t| *t))),
            Self::Or => return Ok(Truth(truths(given, cells)?.iter().any(|t| *t))),
            Self::Not => return Ok(Truth(!one(&given[0])?.as_truth()?)),
            Self::VLookup => return look_up(given, cells),
            Self::Lower => return Ok(Text(text(0)?.to_lowercase())),
            Self::Upper => return Ok(Text(text(0)?.to_uppercase())),
            Self::Trim => {
                return Ok(Text(text(0)?.split_whitespace().collect::<Vec<_>>().join(" ")));
            }
            Self::Left => return Ok(Text(text(0)?.chars().take(letters(given.get(1))?).collect())),
            Self::Right => {
                let (text, count) = (text(0)?, letters(given.get(1))?);
                let before = text.chars().count().saturating_sub(count);
                return Ok(Text(text.chars().skip(before).collect()));
            }
            Self::Mid => {
                let before = letters(given.get(1))?.checked_sub(1).ok_or(CellError::Value)?;
                let count = letters(given.get(2))?;
                return Ok(Text(text(0)?.chars().skip(before).take(count).collect()));
            }
            Self::Concat => return concat(given, cells),
            Self::Count => {
                let counts = |v: &CellValue| matches!(v, Number(_));
                count(given, cells, counts)
            }
            Self::CountA => count(given, cells, |v| *v != Empty),
            Self::CountIf => {
                let test = Test::new(one(&given[1])?.clone());
                count(&given[..1], cells, |v| test.passes(v))
            }
            Self::Sum => sum(&all()?),
            Self::SumIf => sum(&chosen(given, cells)?),
            Self::Average => average(&all()?)?,
            Self::AverageIf => average(&chosen(given, cells)?)?,
            Self::Product => all()?.into_iter().reduce(|a, b| a * b).unwrap_or(0.0),
            Self::Median => median(all()?)?,
            Self::Min => all()?.into_iter().reduce(f64::min).unwrap_or(0.0),
            Self::Max => all()?.into_iter().reduce(f64::max).unwrap_or(0.0),
            Self::Abs => number(0)?.abs(),
            Self::Int => number(0)?.floor(),
            Self::Len => text(0)?.chars().count() as f64,
            Self::Mod => {
                let (n, by) = (number(0)?, number(1)?);
                if by == 0.0 {
                    return Err(CellError::Division);
                }
                // It has the sign of what it is divided by.
                n - by * (n / by).floor()
            }
            Self::Pi => std::f64::consts::PI,
            Self::Power => number(0)?.powf(number(1)?),
            Self::Sqrt => number(0)?.sqrt(),
            Self::Round => rounded(number(0)?, digits()?, f64::round),
            Self::RoundDown => rounded(number(0)?, digits()?, f64::trunc),
            Self::RoundUp => rounded(number(0)?, digits()?, up),
        }))
    }
}

/// The texts of all cells after each other.
fn concat(given: &[Given<'_>], cells: &Cells) -> Outcome {
    let mut whole = String::new();
    let mut add = |v: &CellValue| {
        whole += &v.as_text()?;
        if whole.len() > CellValue::MOST_BYTES { Err(CellError::Value) } else { Ok(()) }
    };
    for g in given {
        match g {
            Given::One(v) => add(v)?,
            Given::Cell(_, v) => add(v)?,
            Given::Cells(from, to) => {
                cells.filled(*from, *to).into_iter().try_for_each(|(_, s)| add(&s.value))?;
            }
        }
    }
    CellValue::text(whole)
}

fn count(given: &[Given<'_>], cells: &Cells, counts: impl Fn(&CellValue) -> bool) -> f64 {
    let in_one = |g: &Given<'_>| match g {
        Given::One(v) => usize::from(counts(v)),
        Given::Cell(_, v) => usize::from(counts(v)),
        Given::Cells(from, to) => {
            let filled = cells.filled(*from, *to);
            let empty = if counts(&Empty) { area(*from, *to) - filled.len() } else { 0 };
            filled.iter().filter(|(_, s)| counts(&s.value)).count() + empty
        }
    };
    given.iter().map(|g| in_one(g) as f64).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn functions_are_found_by_name() {
        assert!(Function::NAMES.is_sorted());
        assert!(Function::NAMES.iter().all(|n| Function::named(n).is_some()));
        assert_eq!(Function::named("NOTHING"), None);
    }

    #[test]
    fn halves_are_rounded_up() {
        for (n, digits, to) in [
            (2.5, 0.0, 3.0),
            (-2.5, 0.0, -3.0),
            (1.005, 2.0, 1.01),
            (1234.0, -2.0, 1200.0),
            (2.345, 2.0, 2.35),
            (0.1 + 0.2, 1.0, 0.3),
            (1e300, 5.0, 1e300),
        ] {
            assert_eq!(rounded(n, digits, f64::round), to, "{n}");
        }
        assert_eq!(rounded(-1.21, 1.0, up), -1.3);
        assert_eq!(rounded(1.1, 1.0, up), 1.1);
        assert_eq!(rounded(-1.29, 1.0, f64::trunc), -1.2);
        assert_eq!(rounded(8.0, 0.0, up), 8.0);
    }
}
