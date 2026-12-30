//! Reads formulas, and moves the cells that they name.

use std::ops::Range;

use super::functions::Function;
use super::value::CellError;
use crate::grid::GridCell;

/// Brackets in brackets that a formula may have.
const DEEPEST: usize = 64;

/// A cell as a formula names it. What has a dollar sign stays when the formula is copied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Named {
    cell: GridCell,
    stays: (bool, bool),
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(f64),
    Text(String),
    Cell(Named),
    Word(String),
    /// A cell that went out of the sheet when the formula was copied.
    Gone,
    Sign(&'static str),
}

/// A step to work a formula out, which takes the last results and leaves its own.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Step {
    Number(f64),
    Text(String),
    Truth(bool),
    Error(CellError),
    Cell(GridCell),
    /// All cells between two corners, of which the first is at the top left.
    Cells(GridCell, GridCell),
    /// The cells that `SUMIF` adds up: the corners as they are written, and the last cell that it reads. It
    /// takes as many as it tests, also behind the second corner.
    Beside(GridCell, GridCell, GridCell),
    Minus,
    Percent,
    Join(&'static str),
    Call(Function, usize),
}

impl Step {
    /// The first and the last cell that it names.
    fn cells(&self) -> Option<(GridCell, GridCell)> {
        match self {
            Self::Cell(cell) => Some((*cell, *cell)),
            Self::Cells(from, to) => Some((*from, *to)),
            _ => None,
        }
    }
}

const SIGNS: [&str; 18] =
    ["<=", ">=", "<>", "<", ">", "=", "+", "-", "*", "/", "^", "&", "%", "(", ")", ",", ";", ":"];

/// The name of a column: A to Z, then AA and so on.
pub(super) fn column_name(column: usize) -> String {
    let (mut name, mut left) = (Vec::new(), column + 1);
    while left > 0 {
        name.push(b'A' + ((left - 1) % 26) as u8);
        left = (left - 1) / 26;
    }
    name.iter().rev().map(|b| char::from(*b)).collect()
}

/// Reads a cell such as `B3` or `$B$3` that is all of a word.
fn named(word: &str) -> Option<Named> {
    let (column_stays, rest) = word.strip_prefix('$').map_or((false, word), |r| (true, r));
    let letters = rest.bytes().take_while(u8::is_ascii_alphabetic).count();
    let (letters, rest) = rest.split_at(letters);
    let (row_stays, digits) = rest.strip_prefix('$').map_or((false, rest), |r| (true, r));
    let fine = (1..=4).contains(&letters.len())
        && (1..=9).contains(&digits.len())
        && digits.bytes().all(|b| b.is_ascii_digit());
    if !fine {
        return None;
    }
    let letter = |n: usize, b: u8| n * 26 + usize::from(b.to_ascii_uppercase() - b'A') + 1;
    let column = letters.bytes().fold(0, letter) - 1;
    let row = digits.parse::<usize>().ok()?.checked_sub(1)?;
    Some(Named { cell: GridCell { row, column }, stays: (row_stays, column_stays) })
}

pub(super) fn cell(name: &str) -> Option<GridCell> {
    named(name.trim()).filter(|n| n.stays == (false, false)).map(|n| n.cell)
}

/// The words and signs of a formula without its equals sign, and where they are.
fn tokens(text: &str) -> Result<Vec<(Token, Range<usize>)>, CellError> {
    let mut all = Vec::new();
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        let rest = &text[at..];
        let (token, long) = if c.is_whitespace() {
            at += c.len_utf8();
            continue;
        } else if c == '"' {
            quoted(rest)?
        } else if c.is_ascii_digit() || c == '.' {
            number(rest)?
        } else if rest.starts_with(CellError::Cell.text()) {
            (Token::Gone, CellError::Cell.text().len())
        } else if c.is_alphabetic() || c == '$' || c == '_' {
            let part = |c: char| c.is_alphanumeric() || matches!(c, '$' | '_' | '.');
            let long = rest.find(|c| !part(c)).unwrap_or(rest.len());
            let word = &rest[..long];
            // `LOG10(` is a function.
            let calls = rest[long..].trim_start().starts_with('(');
            match named(word).filter(|_| !calls) {
                Some(named) => (Token::Cell(named), long),
                None => (Token::Word(word.to_uppercase()), long),
            }
        } else {
            let sign = SIGNS.iter().find(|s| rest.starts_with(**s)).ok_or(CellError::Syntax)?;
            (Token::Sign(sign), sign.len())
        };
        all.push((token, at..at + long));
        at += long;
    }
    Ok(all)
}

fn quoted(rest: &str) -> Result<(Token, usize), CellError> {
    let (mut text, mut chars) = (String::new(), rest.char_indices().skip(1).peekable());
    while let Some((i, c)) = chars.next() {
        if c != '"' {
            text.push(c);
        } else if chars.next_if(|(_, c)| *c == '"').is_some() {
            text.push('"');
        } else {
            return Ok((Token::Text(text), i + 1));
        }
    }
    Err(CellError::Syntax)
}

fn number(rest: &str) -> Result<(Token, usize), CellError> {
    let bytes = rest.as_bytes();
    let digits = |from: usize| bytes[from..].iter().take_while(|b| b.is_ascii_digit()).count();
    let mut long = digits(0);
    if bytes.get(long) == Some(&b'.') {
        long += 1;
        long += digits(long);
    }
    if matches!(bytes.get(long), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(bytes.get(long + 1), Some(b'+' | b'-')));
        let power = digits((long + 1 + sign).min(bytes.len()));
        if power > 0 {
            long += 1 + sign + power;
        }
    }
    let n: f64 = rest[..long].parse().map_err(|_| CellError::Syntax)?;
    if n.is_finite() { Ok((Token::Number(n), long)) } else { Err(CellError::Number) }
}

/// The steps to work out a formula, which is written without its equals sign.
pub(super) fn steps(text: &str) -> Result<Vec<Step>, CellError> {
    let mut reader = Reader { tokens: tokens(text)?, at: 0, steps: Vec::new(), depth: 0 };
    reader.joined(0)?;
    if reader.at < reader.tokens.len() {
        return Err(CellError::Syntax);
    }
    Ok(reader.steps)
}

/// Signs between two values, from those that bind the least.
const JOINS: [&[&str]; 5] =
    [&["=", "<>", "<", ">", "<=", ">="], &["&"], &["+", "-"], &["*", "/"], &["^"]];

struct Reader {
    tokens: Vec<(Token, Range<usize>)>,
    at: usize,
    steps: Vec<Step>,
    depth: usize,
}

impl Reader {
    fn sign(&self) -> Option<&'static str> {
        match self.tokens.get(self.at) {
            Some((Token::Sign(sign), _)) => Some(sign),
            _ => None,
        }
    }

    fn take(&mut self, sign: &str) -> bool {
        let found = self.sign() == Some(sign);
        self.at += usize::from(found);
        found
    }

    fn expect(&mut self, sign: &str) -> Result<(), CellError> {
        if self.take(sign) { Ok(()) } else { Err(CellError::Syntax) }
    }

    fn joined(&mut self, level: usize) -> Result<(), CellError> {
        let Some(signs) = JOINS.get(level) else { return self.signed() };
        self.joined(level + 1)?;
        while let Some(sign) = self.sign().filter(|s| signs.contains(s)) {
            self.at += 1;
            self.joined(level + 1)?;
            self.steps.push(Step::Join(sign));
        }
        Ok(())
    }

    /// A value with signs before and behind it.
    fn signed(&mut self) -> Result<(), CellError> {
        let mut minus = false;
        while let Some(sign @ ("+" | "-")) = self.sign() {
            minus ^= sign == "-";
            self.at += 1;
        }
        self.value()?;
        while self.take("%") {
            self.steps.push(Step::Percent);
        }
        if minus {
            self.steps.push(Step::Minus);
        }
        Ok(())
    }

    fn value(&mut self) -> Result<(), CellError> {
        let token = self.tokens.get(self.at).ok_or(CellError::Syntax)?.0.clone();
        self.at += 1;
        let step = match token {
            Token::Number(n) => Step::Number(n),
            Token::Text(t) => Step::Text(t),
            Token::Gone => {
                // It may have been the corner of several cells.
                if self.take(":") {
                    self.at += 1;
                }
                Step::Error(CellError::Cell)
            }
            Token::Cell(from) => self.cells(from.cell)?,
            Token::Word(word) if self.take("(") => return self.call(&word),
            Token::Word(word) => match word.as_str() {
                "TRUE" => Step::Truth(true),
                "FALSE" => Step::Truth(false),
                _ => Step::Error(CellError::Name),
            },
            Token::Sign("(") => {
                self.deeper(|r| r.joined(0))?;
                return self.expect(")");
            }
            Token::Sign(_) => return Err(CellError::Syntax),
        };
        self.steps.push(step);
        Ok(())
    }

    fn cells(&mut self, from: GridCell) -> Result<Step, CellError> {
        if !self.take(":") {
            return Ok(Step::Cell(from));
        }
        let to = match self.tokens.get(self.at) {
            Some((Token::Cell(to), _)) => to.cell,
            Some((Token::Gone, _)) => {
                self.at += 1;
                return Ok(Step::Error(CellError::Cell));
            }
            _ => return Err(CellError::Syntax),
        };
        self.at += 1;
        let corner = |of: fn(usize, usize) -> usize| GridCell {
            row: of(from.row, to.row),
            column: of(from.column, to.column),
        };
        Ok(Step::Cells(corner(Ord::min), corner(Ord::max)))
    }

    fn deeper(
        &mut self,
        f: impl FnOnce(&mut Self) -> Result<(), CellError>,
    ) -> Result<(), CellError> {
        if self.depth == DEEPEST {
            return Err(CellError::Syntax);
        }
        self.depth += 1;
        let result = f(self);
        self.depth -= 1;
        result
    }

    /// What is in the brackets of a function.
    fn call(&mut self, name: &str) -> Result<(), CellError> {
        let (mut count, begin) = (0, self.steps.len());
        if !self.take(")") {
            loop {
                self.deeper(|r| r.joined(0))?;
                count += 1;
                if !self.take(",") && !self.take(";") {
                    break;
                }
            }
            self.expect(")")?;
        }
        let Some(function) = Function::named(name) else {
            // The values before it stay unused.
            self.steps.push(Step::Error(CellError::Name));
            return Ok(());
        };
        if !function.takes(count) {
            return Err(CellError::Syntax);
        }
        if matches!(function, Function::SumIf | Function::AverageIf)
            && count == 3
            && let Some((first, last)) = self.steps[begin].cells()
            && let Some((from, to)) = self.steps.last().and_then(Step::cells)
        {
            let row = from.row + last.row - first.row;
            let end = GridCell { row, column: from.column + last.column - first.column };
            self.steps.pop();
            self.steps.push(Step::Beside(from, to, end));
        }
        self.steps.push(Step::Call(function, count));
        Ok(())
    }
}

/// A formula as it is in a cell so many rows and columns further. What it names moves along,
/// except for what has a dollar sign. Other texts stay as they are.
pub(super) fn moved(text: &str, rows: isize, columns: isize) -> String {
    let Some(formula) = text.strip_prefix('=') else { return text.into() };
    let Ok(tokens) = tokens(formula) else { return text.into() };
    let (mut new, mut done) = (String::from("="), 0);
    for (token, place) in tokens {
        let Token::Cell(Named { cell, stays: (row_stays, column_stays) }) = token else { continue };
        let go =
            |at: usize, stays: bool, by| if stays { Some(at) } else { at.checked_add_signed(by) };
        new += &formula[done..place.start];
        done = place.end;
        match (go(cell.row, row_stays, rows), go(cell.column, column_stays, columns)) {
            (Some(row), Some(column)) => {
                let dollar = |on| if on { "$" } else { "" };
                new += dollar(column_stays);
                new += &column_name(column);
                new += dollar(row_stays);
                new += &(row + 1).to_string();
            }
            _ => new += CellError::Cell.text(),
        }
    }
    new + &formula[done..]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_have_names() {
        for (i, name) in [(0, "A"), (25, "Z"), (26, "AA"), (701, "ZZ"), (702, "AAA")] {
            assert_eq!(column_name(i), name);
            assert_eq!(cell(&format!("{name}7")), Some(GridCell { row: 6, column: i }));
        }
        assert_eq!(cell("b2"), Some(GridCell { row: 1, column: 1 }));
        for name in ["", "A", "7", "A0", "A1B", "ABCDE1", "A1234567890"] {
            assert_eq!(cell(name), None, "{name:?}");
        }
    }

    #[test]
    fn copied_formulas_name_other_cells() {
        for (from, rows, columns, to) in [
            ("=A1+B2", 1, 2, "=C2+D3"),
            ("=$A1 + A$1*$A$1", 3, 1, "=$A4 + B$1*$A$1"),
            ("=SUM(a1:B9; \"A1\")", 1, 0, "=SUM(A2:B10; \"A1\")"),
            ("=A1", -1, 0, "=#REF!"),
            ("=LOG10(A1)", 1, 0, "=LOG10(A2)"),
            ("A1", 5, 5, "A1"),
            ("=\"open", 1, 1, "=\"open"),
        ] {
            assert_eq!(moved(from, rows, columns), to);
        }
    }

    #[test]
    fn brackets_have_an_end() {
        let deep = |n| format!("{}1{}", "(".repeat(n), ")".repeat(n));
        assert!(steps(&deep(DEEPEST)).is_ok());
        assert_eq!(steps(&deep(100_000)), Err(CellError::Syntax));
        assert!(steps(&vec!["1"; 50_000].join("+")).is_ok(), "a long one is not deep");
        assert!(steps(&("-".repeat(100_000) + "1")).is_ok());
    }
}
