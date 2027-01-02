//! Cells with numbers, texts and formulas that are worked out.

mod functions;
mod links;
mod read;
mod value;

use std::borrow::Cow;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

use self::functions::Given;
use self::links::{Links, Places, read_by};
use self::read::Step;
pub use self::value::{CellError, CellValue};
use crate::grid::GridCell;

#[derive(Clone, Debug)]
struct Slot {
    /// What was written into the cell.
    text: String,
    formula: Option<Result<Vec<Step>, CellError>>,
    value: CellValue,
}

/// Mixes the row and the column of a cell. A sum reads thousands of cells, and the usual hash takes longer
/// than adding them.
#[derive(Default)]
struct CellHasher(u64);

impl Hasher for CellHasher {
    fn write_usize(&mut self, n: usize) {
        let mixed = (self.0.rotate_left(23) ^ n as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.0 = mixed ^ (mixed >> 32);
    }

    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|b| self.write_usize((*b).into()));
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

/// What is kept for some cells.
type PerCell<T> = HashMap<GridCell, T, BuildHasherDefault<CellHasher>>;

/// The texts that some cells had before.
type Before = Vec<(GridCell, String)>;

/// The cells of a [`Spreadsheet`](crate::Spreadsheet): what was written into them, and what comes
/// out of it. What begins with an equals sign is a formula, as in other spreadsheets:
///
/// - `+ - * / ^ %`, `&` to join texts, and `= <> < > <= >=` to compare.
/// - `A1` is a cell and `A1:B9` are several. What has a dollar sign, as in `$A$1`, stays the same
///   when the formula is copied into another cell.
/// - `SUM AVERAGE MEDIAN MIN MAX COUNT COUNTA PRODUCT`, `SUMIF COUNTIF AVERAGEIF`,
///   `IF AND OR NOT IFERROR`, `ROUND ROUNDUP ROUNDDOWN INT ABS MOD POWER SQRT PI`,
///   `LEN LEFT RIGHT MID TRIM UPPER LOWER CONCAT` and `VLOOKUP`, with commas or semicolons between
///   what they work with.
///
/// Decimals are written with a point. A text that would be a number begins with `'`.
///
/// ```
/// use alovira_widgets::{CellValue, Cells};
///
/// let mut cells = Cells::new(10, 3);
/// let at = |name| Cells::cell(name).unwrap();
/// cells.set(at("A1"), "2");
/// cells.set(at("A2"), "3.5");
/// cells.set(at("A3"), "=SUM(A1:A2) * 2");
/// assert_eq!(cells.value(at("A3")), &CellValue::Number(11.0));
/// cells.undo();
/// assert_eq!(cells.shown(at("A3")), "");
/// ```
#[derive(Clone, Debug, Default)]
pub struct Cells {
    rows: usize,
    columns: usize,
    slots: PerCell<Slot>,
    links: Links,
    undo: Vec<Before>,
    redo: Vec<Before>,
}

impl Cells {
    const MOST_STEPS: usize = 200;

    /// Empty cells.
    pub fn new(rows: usize, columns: usize) -> Self {
        Self { rows, columns, ..Self::default() }
    }

    /// Cells with texts in them, such as from a file. That is not a step that can be undone.
    ///
    /// ```
    /// use alovira_widgets::Cells;
    ///
    /// let cells = Cells::with(2, 2, [("A1", "Rent"), ("B1", "900"), ("B2", "=B1*12")].map(
    ///     |(name, text)| (Cells::cell(name).unwrap(), text),
    /// ));
    /// let saved: Vec<_> = cells.written().map(|(cell, text)| (Cells::name(cell), text)).collect();
    /// assert_eq!(saved[2], ("B2".to_string(), "=B1*12"));
    /// ```
    pub fn with<T: Into<String>>(
        rows: usize,
        columns: usize,
        texts: impl IntoIterator<Item = (GridCell, T)>,
    ) -> Self {
        let mut cells = Self::new(rows, columns);
        cells.change(texts);
        cells.undo.clear();
        cells
    }

    /// How many rows there are.
    pub const fn rows(&self) -> usize {
        self.rows
    }

    /// How many columns there are.
    pub const fn columns(&self) -> usize {
        self.columns
    }

    /// The name of a cell, such as `B3`.
    pub fn name(cell: GridCell) -> String {
        format!("{}{}", read::column_name(cell.column), cell.row + 1)
    }

    /// The name of a column, such as `B`.
    pub fn column_name(column: usize) -> String {
        read::column_name(column)
    }

    /// The cell with a name such as `B3`.
    pub fn cell(name: &str) -> Option<GridCell> {
        read::cell(name)
    }

    /// Writes into a cell, as one step that can be undone. Outside of the cells nothing happens.
    pub fn set(&mut self, cell: GridCell, text: impl Into<String>) {
        self.change([(cell, text)]);
    }

    /// Writes into several cells, as one step. For many of them that is much faster than one after
    /// the other.
    pub fn change<T: Into<String>>(&mut self, texts: impl IntoIterator<Item = (GridCell, T)>) {
        let before = self.write(texts.into_iter().map(|(cell, text)| (cell, text.into())));
        if before.is_empty() {
            return;
        }
        if self.undo.len() == Self::MOST_STEPS {
            self.undo.remove(0);
        }
        self.undo.push(before);
        self.redo.clear();
    }

    /// Takes the last change back. Returns the cells that it was about.
    pub fn undo(&mut self) -> Vec<GridCell> {
        let Some(step) = self.undo.pop() else { return Vec::new() };
        let before = self.write(step.into_iter().rev());
        let cells = before.iter().map(|(cell, _)| *cell).collect();
        self.redo.push(before);
        cells
    }

    /// Does the change again that was undone last. Returns the cells that it was about.
    pub fn redo(&mut self) -> Vec<GridCell> {
        let Some(step) = self.redo.pop() else { return Vec::new() };
        let before = self.write(step.into_iter().rev());
        let cells = before.iter().map(|(cell, _)| *cell).collect();
        self.undo.push(before);
        cells
    }

    /// Whether there is something to undo.
    pub const fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Whether something was undone and can be done again.
    pub const fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// What was written into a cell, which is a formula and not its result.
    pub fn text(&self, cell: GridCell) -> &str {
        self.slots.get(&cell).map_or("", |s| &s.text)
    }

    /// What is in a cell.
    pub fn value(&self, cell: GridCell) -> &CellValue {
        self.slots.get(&cell).map_or(&CellValue::Empty, |s| &s.value)
    }

    /// What a cell shows: the result of a formula, and otherwise what was written.
    pub fn shown(&self, cell: GridCell) -> Cow<'_, str> {
        match self.slots.get(&cell) {
            None => "".into(),
            Some(Slot { formula: Some(_), value, .. }) => match value {
                CellValue::Text(text) => text.into(),
                value => value.to_string().into(),
            },
            Some(Slot { text, .. }) => text.strip_prefix('\'').unwrap_or(text).into(),
        }
    }

    /// The cells that are not empty, row by row, with what was written into them.
    pub fn written(&self) -> impl Iterator<Item = (GridCell, &str)> {
        let mut all: Vec<_> = self.slots.iter().map(|(c, s)| (*c, s.text.as_str())).collect();
        all.sort_unstable_by_key(|(c, _)| (c.row, c.column));
        all.into_iter()
    }

    /// A text as it is in another cell once it was copied there: a formula names the cells that
    /// are as far from it as before.
    pub fn moved(text: &str, from: GridCell, to: GridCell) -> String {
        read::moved(
            text,
            to.row as isize - from.row as isize,
            to.column as isize - from.column as isize,
        )
    }

    const fn has(&self, cell: GridCell) -> bool {
        cell.row < self.rows && cell.column < self.columns
    }

    /// Writes texts and works out the formulas. Returns what was there where that changed.
    fn write(&mut self, texts: impl Iterator<Item = (GridCell, String)>) -> Before {
        let mut before = Vec::new();
        for (cell, text) in texts {
            if !self.has(cell) || self.text(cell) == text {
                continue;
            }
            let new = (!text.is_empty()).then(|| Slot::new(text));
            let old = self.slots.remove(&cell);
            if let Some(old) = &old {
                self.links.set(cell, old, false);
            }
            if let Some(new) = new {
                self.links.set(cell, &new, true);
                self.slots.insert(cell, new);
            }
            before.push((cell, old.map_or_else(String::new, |s| s.text)));
        }
        if !before.is_empty() {
            let changed = before.iter().map(|(cell, _)| *cell);
            self.work_out(&self.links.behind(changed, &self.slots));
        }
        before
    }

    /// The cells of a range in which something was written, row by row. An empty range takes no time,
    /// however large it is.
    fn filled(&self, from: GridCell, to: GridCell) -> Vec<(GridCell, &Slot)> {
        if area(from, to) <= self.slots.len() {
            let cells = (from.row..=to.row).flat_map(|row| {
                (from.column..=to.column).map(move |column| GridCell { row, column })
            });
            return cells.filter_map(|c| Some((c, self.slots.get(&c)?))).collect();
        }
        let inside = |c: &GridCell| {
            (from.row..=to.row).contains(&c.row) && (from.column..=to.column).contains(&c.column)
        };
        let slots = self.slots.iter().map(|(c, s)| (*c, s));
        let mut all: Vec<_> = slots.filter(|(c, _)| inside(c)).collect();
        all.sort_unstable_by_key(|(c, _)| (c.row, c.column));
        all
    }

    /// Those of some formulas that another one needs first.
    fn needs(&self, cell: GridCell, among: &Places) -> Vec<GridCell> {
        let Some(Slot { formula: Some(Ok(steps)), .. }) = self.slots.get(&cell) else {
            return Vec::new();
        };
        let mut all = Vec::new();
        for (from, to) in steps.iter().filter_map(read_by) {
            among.add_between(from, to, &mut all);
        }
        all.sort_unstable_by_key(|c| (c.row, c.column));
        all
    }

    /// Works out some formulas, after those of them that they need. It keeps its own list of what is
    /// still to do, so that a long row of formulas that need each other cannot exhaust the stack.
    fn work_out(&mut self, changed: &Places) {
        #[derive(Clone, Copy, PartialEq)]
        enum Now {
            Begun,
            Done,
        }
        // Circles depend on the order.
        let formulas = changed.in_order();
        let mut state: PerCell<Now> = PerCell::default();
        state.reserve(formulas.len());
        for first in formulas {
            if state.contains_key(&first) {
                continue;
            }
            state.insert(first, Now::Begun);
            let mut path = vec![(first, self.needs(first, changed))];
            while let Some((cell, needs)) = path.last_mut() {
                let cell = *cell;
                match needs.pop() {
                    Some(next) => match state.get(&next) {
                        Some(Now::Done) => {}
                        Some(Now::Begun) => {
                            // Everything from there on goes around in a circle.
                            let from = path.iter().position(|(c, _)| *c == next);
                            for (c, _) in &path[from.unwrap_or(0)..] {
                                self.put(*c, CellValue::Error(CellError::Cycle));
                                state.insert(*c, Now::Done);
                            }
                            path.truncate(from.unwrap_or(0));
                        }
                        None => {
                            state.insert(next, Now::Begun);
                            path.push((next, self.needs(next, changed)));
                        }
                    },
                    None => {
                        let value = self.result(cell);
                        self.put(cell, value);
                        state.insert(cell, Now::Done);
                        path.pop();
                    }
                }
            }
        }
    }

    fn put(&mut self, cell: GridCell, value: CellValue) {
        if let Some(slot) = self.slots.get_mut(&cell) {
            slot.value = value;
        }
    }

    /// Works out one formula from the values that the others have by now.
    fn result(&self, cell: GridCell) -> CellValue {
        let steps = match self.slots.get(&cell).and_then(|s| s.formula.as_ref()) {
            Some(Ok(steps)) => steps,
            Some(Err(e)) => return CellValue::Error(*e),
            None => return CellValue::Empty,
        };
        let mut stack: Vec<Given<'_>> = Vec::new();
        for step in steps {
            let done = match step {
                Step::Number(n) => CellValue::Number(*n),
                Step::Text(t) => CellValue::Text(t.clone()),
                Step::Truth(on) => CellValue::Truth(*on),
                Step::Error(e) => CellValue::Error(*e),
                Step::Cell(c) if self.has(*c) => {
                    stack.push(Given::Cell(*c, self.value(*c)));
                    continue;
                }
                Step::Cells(from, to) | Step::Beside(from, to, _) if self.has(*to) => {
                    stack.push(Given::Cells(*from, *to));
                    continue;
                }
                Step::Cell(_) | Step::Cells(..) | Step::Beside(..) => {
                    CellValue::Error(CellError::Cell)
                }
                Step::Minus => single(stack.pop())
                    .as_number()
                    .map_or_else(CellValue::Error, |n| CellValue::Number(-n)),
                Step::Percent => single(stack.pop())
                    .as_number()
                    .map_or_else(CellValue::Error, |n| CellValue::Number(n / 100.0)),
                Step::Join(sign) => {
                    let (b, a) = (single(stack.pop()), single(stack.pop()));
                    joined(&a, sign, &b).unwrap_or_else(CellValue::Error)
                }
                Step::Call(function, count) => {
                    let given = stack.split_off(stack.len().saturating_sub(*count));
                    function.call(&given, self)
                }
            };
            stack.push(Given::One(done));
        }
        match single(stack.pop()) {
            // A formula that shows an empty cell shows 0, as others do.
            CellValue::Empty => CellValue::Number(0.0),
            value => value,
        }
    }
}

impl Slot {
    fn new(text: String) -> Self {
        // A single sign is a text.
        let formula = text.strip_prefix('=').filter(|f| !f.trim().is_empty()).map(read::steps);
        let value = if formula.is_some() { CellValue::Empty } else { CellValue::written(&text) };
        Self { text, formula, value }
    }
}

/// How many cells there are in a range. A formula may name more than a number of a small computer can
/// count.
const fn area(from: GridCell, to: GridCell) -> usize {
    (to.row - from.row + 1).saturating_mul(to.column - from.column + 1)
}

/// The value of a step. Several cells are none.
fn single(given: Option<Given<'_>>) -> CellValue {
    match given {
        Some(Given::One(value)) => value,
        Some(Given::Cell(_, value)) => value.clone(),
        _ => CellValue::Error(CellError::Value),
    }
}

fn joined(a: &CellValue, sign: &str, b: &CellValue) -> Result<CellValue, CellError> {
    if sign == "&" {
        return CellValue::text(a.as_text()? + &b.as_text()?);
    }
    let compared = |fits: fn(std::cmp::Ordering) -> bool| Ok(CellValue::Truth(fits(a.compare(b)?)));
    match sign {
        "=" => return compared(std::cmp::Ordering::is_eq),
        "<>" => return compared(std::cmp::Ordering::is_ne),
        "<" => return compared(std::cmp::Ordering::is_lt),
        ">" => return compared(std::cmp::Ordering::is_gt),
        "<=" => return compared(std::cmp::Ordering::is_le),
        ">=" => return compared(std::cmp::Ordering::is_ge),
        _ => {}
    }
    let (a, b) = (a.as_number()?, b.as_number()?);
    Ok(CellValue::number(match sign {
        "+" => a + b,
        "-" => a - b,
        "*" => a * b,
        "/" if b == 0.0 => return Err(CellError::Division),
        "/" => a / b,
        _ => a.powf(b),
    }))
}

#[cfg(test)]
mod tests;
