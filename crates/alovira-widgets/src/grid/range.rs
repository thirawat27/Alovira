//! Several cells at once: what is selected, copied and pasted.

use std::borrow::Cow;
use std::ops::RangeInclusive;

use alovira_core::{Response, Ui, Vec2};

use super::{DataGrid, GridCell, GridEvent, State, Table};
use crate::scroll::Scroll;

/// The cells of a [`DataGrid`] between two corners, which belong to them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct GridRange {
    /// Where the user began, which is the selected cell.
    pub from: GridCell,
    /// Where the user got to.
    pub to: GridCell,
}

impl GridRange {
    /// The cells between two of them.
    pub const fn new(from: GridCell, to: GridCell) -> Self {
        Self { from, to }
    }

    /// The rows from the top down.
    pub fn rows(self) -> RangeInclusive<usize> {
        self.from.row.min(self.to.row)..=self.from.row.max(self.to.row)
    }

    /// The columns from the left.
    pub fn columns(self) -> RangeInclusive<usize> {
        self.from.column.min(self.to.column)..=self.from.column.max(self.to.column)
    }

    /// Whether a cell belongs to them.
    pub fn contains(self, cell: GridCell) -> bool {
        self.rows().contains(&cell.row) && self.columns().contains(&cell.column)
    }
}

/// A cell of a table in text, as other programs put it on the clipboard.
pub(super) fn quoted(text: Cow<'_, str>) -> Cow<'_, str> {
    if text.contains(['\t', '\n', '\r']) || text.starts_with('"') {
        return format!("\"{}\"", text.replace('"', "\"\"")).into();
    }
    text
}

/// The cells of a table in text, with tabs between columns.
pub(super) fn cells(text: &str) -> Vec<Vec<String>> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut rows = vec![vec![String::new()]];
    let mut chars = text.strip_suffix('\n').unwrap_or(&text).chars().peekable();
    let (mut starts, mut inside) = (true, false);
    while let Some(c) = chars.next() {
        let row = rows.last_mut().expect("there is a first one");
        match c {
            '"' if starts => (inside, starts) = (true, false),
            '"' if inside && chars.peek() == Some(&'"') => {
                chars.next();
                row.last_mut().expect("there is a first one").push('"');
            }
            '"' if inside => inside = false,
            '\t' if !inside => {
                row.push(String::new());
                starts = true;
            }
            '\n' if !inside => {
                rows.push(vec![String::new()]);
                starts = true;
            }
            c => {
                starts = false;
                // Cells have one line.
                let c = if c == '\n' { ' ' } else { c };
                if !c.is_control() || c == '\t' {
                    row.last_mut().expect("there is a first one").push(c);
                }
            }
        }
    }
    rows
}

impl DataGrid<'_> {
    /// What is selected, if that is more than a cell.
    pub(super) fn chosen(&self, s: &State, at: Option<GridCell>) -> Option<GridRange> {
        let range = GridRange::new(at?, s.to?);
        if self.by_cell {
            return Some(range);
        }
        // Without cells, whole rows are selected.
        let last = self.columns.len().saturating_sub(1);
        let from = GridCell { column: 0, ..range.from };
        Some(GridRange::new(from, GridCell { column: last, ..range.to }))
    }

    /// The cell at a place in the view, or the nearest one.
    fn nearest(&self, p: Vec2, shown: Vec2, table: &Table) -> GridCell {
        let down = (f64::from(p.y) + f64::from(shown.y)).max(0.0);
        let row = (down / f64::from(self.row_height)) as usize;
        let column = table.column_at(p.x, shown.x);
        GridCell { row: row.min(table.rows.saturating_sub(1)), column }
    }

    /// Selects cells by pulling over them, or with a click while Shift is held. Returns whether
    /// that is what the pointer does.
    pub(super) fn pull_range(
        &self,
        ui: &mut Ui,
        s: &mut State,
        r: &Response,
        (scroll, shown): (&Scroll, Vec2),
        table: &Table,
        at: &mut Option<GridCell>,
    ) -> bool {
        // A finger scrolls instead.
        if self.range.is_none() || table.rows == 0 || ui.ctx.has_finger() {
            return false;
        }
        let Some(p) = r.pointer.map(|p| p - r.rect.min) else { return s.pulls };
        let cell = self.nearest(p, shown, table);
        if r.pressed {
            let below = f64::from(p.y) + f64::from(shown.y)
                >= table.rows as f64 * f64::from(self.row_height);
            s.pulls = !below;
            if below {
                return false;
            }
            if ui.ctx.input.modifiers.shift && at.is_some() {
                (s.start, s.to) = (*at, Some(cell));
                ui.ctx.set_focus(Some(r.id));
                return true;
            }
            (s.start, s.to) = (Some(cell), None);
        }
        let pulls = s.pulls;
        s.pulls &= r.held;
        let Some(start) = s.start.filter(|_| pulls && r.held) else {
            return pulls && s.to.is_some();
        };
        if cell != start || s.to.is_some() && *at == Some(start) {
            (*at, s.to) = (Some(start), Some(cell));
            ui.ctx.set_focus(Some(r.id));
            scroll_on(ui, r, p, scroll);
        }
        s.to.is_some()
    }

    /// Whether the user may write into a cell.
    fn takes(&self, c: GridCell, table: &Table) -> bool {
        c.row < table.rows && self.columns.get(c.column).is_some_and(|c| c.editable)
    }

    /// Empties the cells that can be written into.
    pub(super) fn emptied(&self, range: GridRange, table: &Table) -> Option<GridEvent> {
        let all =
            range.rows().flat_map(|row| range.columns().map(move |c| GridCell { row, column: c }));
        let taken = all.filter(|c| self.takes(*c, table));
        let changes: Vec<_> = taken.map(|c| (c, String::new())).collect();
        (!changes.is_empty()).then_some(GridEvent::Changed(changes))
    }

    /// Writes a table from the clipboard over the cells from the selected one on. It is repeated
    /// when it fits several times into what is selected.
    pub(super) fn pasted(
        &self,
        text: &str,
        range: GridRange,
        table: &Table,
        s: &mut State,
    ) -> Option<GridEvent> {
        let block = cells(text);
        let wide = block.iter().map(Vec::len).max().unwrap_or(1);
        let (rows, columns) = (range.rows(), range.columns());
        let (top, left) = (*rows.start(), *columns.start());
        let (high, across) = (rows.count(), columns.count());
        let times = |all: usize, one: usize| if all.is_multiple_of(one) { all } else { one };
        let high = times(high, block.len()).min(table.rows.saturating_sub(top));
        let across = times(across, wide).min(self.columns.len().saturating_sub(left));
        let mut changes = Vec::new();
        for y in 0..high {
            for x in 0..across {
                let cell = GridCell { row: top + y, column: left + x };
                if let Some(text) = block[y % block.len()].get(x % wide)
                    && self.takes(cell, table)
                {
                    changes.push((cell, text.clone()));
                }
            }
        }
        // What was written over is selected afterwards.
        if high * across > 1 {
            s.moved = Some(GridCell { row: top, column: left });
            s.to = Some(GridCell { row: top + high - 1, column: left + across - 1 });
        }
        (!changes.is_empty()).then_some(GridEvent::Changed(changes))
    }
}

/// Goes on while cells are pulled over the edge of what can be seen.
fn scroll_on(ui: &mut Ui, r: &Response, p: Vec2, scroll: &Scroll) {
    /// Points a second for each point beyond the edge, and at most.
    const SPEED: (f32, f32) = (12.0, 1440.0);
    let beyond = |x: f32, size: f32| x.min(0.0) + (x - size).max(0.0);
    let way = Vec2 { x: beyond(p.x, r.rect.width()), y: beyond(p.y, r.rect.height()) };
    if way != Vec2::ZERO {
        let dt = ui.ctx.dt();
        let step = |w: f32| (SPEED.0 * w).clamp(-SPEED.1, SPEED.1) * dt;
        let to = scroll.offset(ui) + Vec2 { x: step(way.x), y: step(way.y) };
        scroll.scroll_to(ui, to);
        ui.ctx.request_repaint();
    }
}

/// The text of several cells, which other programs take as a table.
pub(crate) fn copied_range<'t>(
    range: GridRange,
    text: impl Fn(GridCell) -> Cow<'t, str>,
) -> String {
    let row = |row| {
        let texts = range.columns().map(|column| quoted(text(GridCell { row, column })));
        texts.collect::<Vec<_>>().join("\t")
    };
    let mut all = range.rows().map(row).collect::<Vec<_>>().join("\n");
    // Whoever reads it takes one break at the end as that of the last row, not as an empty row.
    if all.ends_with('\n') {
        all.push('\n');
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_in_text_is_read() {
        assert_eq!(cells("a"), [["a"]]);
        assert_eq!(cells(""), [[""]]);
        // An empty cell at the end is one as well.
        for rows in [&["a", ""][..], &["", ""], &["", "", ""], &["a\n", ""], &["a", "b"], &[""]] {
            let last = GridCell { row: rows.len() - 1, column: 0 };
            let range = GridRange::new(GridCell::default(), last);
            let read = cells(&copied_range(range, |c| rows[c.row].into()));
            let want: Vec<_> = rows.iter().map(|r| [r.replace('\n', " ")]).collect();
            assert_eq!(read, want);
        }
        assert_eq!(cells("a\tb\r\nc\td\r\n"), [["a", "b"], ["c", "d"]]);
        assert_eq!(cells("a\n\nb"), [["a"], [""], ["b"]]);
        assert_eq!(
            cells("\"x\ty\"\t\"say \"\"hi\"\"\"\n\"two\nlines\""),
            [vec!["x\ty", "say \"hi\""], vec!["two lines"]]
        );
        assert_eq!(cells("5\" pipe\t\u{7}"), [["5\" pipe", ""]]);
        assert_eq!(cells("\"open"), [["open"]]);
    }

    #[test]
    fn what_is_copied_comes_back() {
        for text in ["plain", "a\tb", "\"quoted\"", "say \"hi\"", "\"", ""] {
            assert_eq!(cells(&quoted(text.into())), [[text]], "{text:?}");
        }
    }

    #[test]
    fn a_range_goes_both_ways() {
        let cell = |row, column| GridCell { row, column };
        let r = GridRange::new(cell(5, 1), cell(2, 3));
        assert_eq!((r.rows(), r.columns()), (2..=5, 1..=3));
        assert!(r.contains(cell(3, 2)) && !r.contains(cell(3, 0)) && !r.contains(cell(6, 1)));
    }
}
