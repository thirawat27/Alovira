//! Which formulas read which cells, so that a change only works out those that it is about.

use std::collections::BTreeSet;

use super::read::Step;
use super::{PerCell, Slot};
use crate::grid::GridCell;

/// Column and row of a cell. Those of a column follow each other.
type Place = (usize, usize);

const fn place(cell: GridCell) -> Place {
    (cell.column, cell.row)
}

/// The cells that a step reads, from the first to the last one.
pub(super) const fn read_by(step: &Step) -> Option<(GridCell, GridCell)> {
    match step {
        Step::Cell(c) => Some((*c, *c)),
        Step::Cells(from, to) | Step::Beside(from, _, to) => Some((*from, *to)),
        _ => None,
    }
}

/// Some cells, in which those of a range are found without looking at all of it.
#[derive(Default)]
pub(super) struct Places(BTreeSet<Place>);

impl Places {
    /// Returns whether it was not there.
    pub(super) fn add(&mut self, cell: GridCell) -> bool {
        self.0.insert(place(cell))
    }

    /// Those between two corners.
    pub(super) fn add_between(&self, from: GridCell, to: GridCell, all: &mut Vec<GridCell>) {
        let cell = |&(column, row): &Place| GridCell { row, column };
        if to.column - from.column < self.0.len() {
            for column in from.column..=to.column {
                all.extend(self.0.range((column, from.row)..=(column, to.row)).map(cell));
            }
        } else {
            let (columns, rows) = (from.column..=to.column, from.row..=to.row);
            let inside = |p: &&Place| columns.contains(&p.0) && rows.contains(&p.1);
            all.extend(self.0.iter().filter(inside).map(cell));
        }
    }

    /// All of them, row by row.
    pub(super) fn in_order(&self) -> Vec<GridCell> {
        let mut all: Vec<_> =
            self.0.iter().map(|&(column, row)| GridCell { row, column }).collect();
        all.sort_unstable_by_key(|c| (c.row, c.column));
        all
    }
}

/// What the formulas of a sheet read.
#[derive(Clone, Debug, Default)]
pub(super) struct Links {
    /// A cell, and a formula that names it.
    cells: BTreeSet<(Place, Place)>,
    /// A column, the first and the last row that are read of it, and the formula that does.
    ranges: BTreeSet<(usize, usize, usize, Place)>,
    /// Ranges of many columns, and their formula.
    wide: BTreeSet<(Place, Place, Place)>,
}

impl Links {
    /// Columns of a range that are noted one by one.
    const WIDE: usize = 32;

    /// Notes what a formula reads, or forgets it.
    pub(super) fn set(&mut self, formula: GridCell, slot: &Slot, on: bool) {
        fn put<T: Ord>(all: &mut BTreeSet<T>, link: T, on: bool) {
            if on {
                all.insert(link);
            } else {
                all.remove(&link);
            }
        }
        let Some(Ok(steps)) = &slot.formula else { return };
        let formula = place(formula);
        for (from, to) in steps.iter().filter_map(read_by) {
            if from == to {
                put(&mut self.cells, (place(from), formula), on);
            } else if to.column - from.column < Self::WIDE {
                for column in from.column..=to.column {
                    put(&mut self.ranges, (column, from.row, to.row, formula), on);
                }
            } else {
                put(&mut self.wide, (place(from), place(to), formula), on);
            }
        }
    }

    /// The formulas that are others once these cells changed: those in them, and all that read them, also
    /// by way of others.
    pub(super) fn behind(
        &self,
        changed: impl Iterator<Item = GridCell>,
        slots: &PerCell<Slot>,
    ) -> Places {
        let is_formula = |c: &GridCell| slots.get(c).is_some_and(|s| s.formula.is_some());
        let mut all = Places::default();
        let mut next: Vec<GridCell> = changed.collect();
        for cell in next.iter().filter(|c| is_formula(c)) {
            all.add(*cell);
        }
        // Where nearly everything reads each other, it is faster to work out all of it.
        let mut left = 16 * slots.len() + 1000;
        while let Some(cell) = next.pop() {
            let (column, row) = place(cell);
            let named = self.cells.range(((column, row), (0, 0))..);
            let named = named.take_while(|(c, _)| *c == (column, row)).map(|(_, f)| (true, *f));
            let ranges = self.ranges.range((column, 0, 0, (0, 0))..);
            let ranges = ranges.take_while(|r| r.0 == column && r.1 <= row);
            let ranges = ranges.map(|(_, _, last, f)| (*last >= row, *f));
            let wide = self.wide.iter().map(|(from, to, f)| {
                let inside = (from.0..=to.0).contains(&column) && (from.1..=to.1).contains(&row);
                (inside, *f)
            });
            for (reads, (column, row)) in named.chain(ranges).chain(wide) {
                if left == 0 {
                    let mut all = Places::default();
                    slots.keys().filter(|c| is_formula(c)).for_each(|c| _ = all.add(*c));
                    return all;
                }
                left -= 1;
                let formula = GridCell { row, column };
                if reads && all.add(formula) {
                    next.push(formula);
                }
            }
        }
        all
    }
}
