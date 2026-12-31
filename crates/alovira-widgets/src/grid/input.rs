//! What the keys and the pointer do with the cells of a grid.

use alovira_core::input::{Event, Key};
use alovira_core::{Response, Ui, Vec2, vec2};

use super::range::{copied_range, quoted};
use super::{DataGrid, GridCell, GridEvent, GridRange, State, Table};
use crate::field::take_pasted;
use crate::scroll::Scroll;
use crate::util::in_view;

/// What a key did with rows that lie in each other.
enum Nested {
    /// This row has to open or close.
    Turned(usize),
    /// Another row is selected.
    Moved,
    /// Nothing, it is for something else.
    Not,
}

impl DataGrid<'_> {
    /// Lets the pointer and the keys select a cell and do something with it.
    pub(super) fn select(
        &self,
        ui: &mut Ui,
        s: &mut State,
        r: &Response,
        (scroll, shown): (&Scroll, Vec2),
        table: &Table,
        at: &mut Option<GridCell>,
    ) -> Option<GridEvent> {
        let selects = self.selected.is_some();
        let pulled = selects && self.pull_range(ui, s, r, (scroll, shown), table, at);
        let clicked = if pulled {
            None
        } else if selects || self.nested.is_some() {
            self.use_pointer(ui, s, r, (r.rect.min, shown), table, at)
        } else {
            None
        };
        if selects {
            ui.focusable(r);
        }
        let nowhere = table.rows == 0 || self.columns.is_empty();
        if !selects || s.edit.is_some() || nowhere {
            s.keys.clear();
            return clicked;
        }
        let page = ((r.rect.height() / self.row_height) as usize).max(1);
        clicked.or(self.use_keys(ui, s, r, page, table, at))
    }

    /// Selects what is clicked in the area at `corner`, which is scrolled by `shown`.
    fn use_pointer(
        &self,
        ui: &mut Ui,
        s: &mut State,
        r: &Response,
        (corner, shown): (Vec2, Vec2),
        table: &Table,
        at: &mut Option<GridCell>,
    ) -> Option<GridEvent> {
        if r.pressed {
            s.double = r.double_clicked;
        }
        let p = r.pointer.filter(|_| r.clicked && r.released)? - corner;
        let down = f64::from(p.y) + f64::from(shown.y);
        let row = (down.max(0.0) / f64::from(self.row_height)) as usize;
        let column = table.column_at(p.x, shown.x);
        let stays = column < table.slide.count;
        let p = if stays { p } else { p + vec2(shown.x, 0.0) };
        if row >= table.rows || p.x >= table.places.width() {
            return None;
        }
        let cell = GridCell { row, column };
        s.to = None;
        let mut before = None;
        if self.selected.is_some() {
            ui.ctx.set_focus(Some(r.id));
            before = at.replace(cell);
        }
        let n = self.nesting(row);
        if n.open.is_some() && cell.column == 0 && p.x < Self::PAD + self.inset(n) {
            s.double = false;
            ui.ctx.request_repaint();
            return Some(GridEvent::Turned(row));
        }
        let same = if self.by_cell { before == *at } else { before.is_some_and(|c| c.row == row) };
        if std::mem::take(&mut s.double) && same { self.enter(ui, s, cell, table) } else { None }
    }

    /// Goes through what lies in each other, which left and right do in the first column.
    fn go_nested(&self, key: Key, at: &mut Option<GridCell>, last: usize) -> Nested {
        let nests = self.nested.is_some() && (!self.by_cell || at.is_some_and(|c| c.column == 0));
        let Some(c) = at.filter(|_| nests && matches!(key, Key::Left | Key::Right)) else {
            return Nested::Not;
        };
        let n = self.nesting(c.row);
        if n.open == Some(key == Key::Left) {
            return Nested::Turned(c.row);
        }
        if key == Key::Right && self.by_cell {
            return Nested::Not;
        }
        let row = self.outer_or_inner(c.row, n.depth, key, last);
        *at = Some(GridCell { row: row.unwrap_or(c.row), ..c });
        Nested::Moved
    }

    /// Moves through the cells with the keys, and copies or writes what is selected.
    pub(super) fn use_keys(
        &self,
        ui: &mut Ui,
        s: &mut State,
        r: &Response,
        page: usize,
        table: &Table,
        at: &mut Option<GridCell>,
    ) -> Option<GridEvent> {
        // Enter comes as a click once the grid got the focus from the keyboard.
        let mut entered = r.clicked && !r.released;
        let mut keys = std::mem::take(&mut s.keys);
        if !r.focused && !entered {
            return None;
        }
        keys.extend(ui.ctx.input.take_keys());
        let mut keys = keys.into_iter();
        let last = GridCell { row: table.rows - 1, column: self.columns.len().saturating_sub(1) };
        let to_ends = ui.ctx.input.modifiers.command || !self.by_cell;
        while let Some(key) = keys.next() {
            match self.go_nested(key, at, last.row) {
                Nested::Turned(row) => {
                    s.keys = keys.collect();
                    return Some(GridEvent::Turned(row));
                }
                Nested::Moved => continue,
                Nested::Not => {}
            }
            let held = ui.ctx.input.modifiers;
            // Shift moves the other end of what is selected.
            let pulls = held.shift && self.range.is_some() && at.is_some();
            let from = s.to.filter(|_| pulls).or(*at).unwrap_or_default();
            if let Some(to) = self.step(from, key, last, page, to_ends) {
                if pulls {
                    s.to = Some(to);
                    continue;
                }
                // The first key only selects the first cell.
                *at = Some(if at.is_some() { to } else { GridCell::default() });
                s.to = None;
                continue;
            }
            match (key, *at) {
                (Key::Enter, _) => {
                    entered = true;
                    break;
                }
                (Key::Delete | Key::Backspace, Some(_)) if s.to.is_some() && self.by_cell => {
                    s.keys = keys.collect();
                    return self.chosen(s, *at).and_then(|r| self.emptied(r, table));
                }
                (Key::Delete | Key::Backspace, Some(c)) if self.writes(*at) => {
                    s.keys = keys.collect();
                    return Some(GridEvent::Edited(c, String::new()));
                }
                (Key::Char('c'), Some(c)) if ui.ctx.input.modifiers.command => {
                    let range = self.chosen(s, *at);
                    let text = range.map(|r| copied_range(r, table.text));
                    ui.ctx.copy_text(text.unwrap_or_else(|| self.copied(c, table)));
                }
                (Key::Char('a'), _) if ui.ctx.input.modifiers.command && self.range.is_some() => {
                    (*at, s.to) = (Some(GridCell::default()), Some(last));
                }
                (other, _) => {
                    // Not for a grid, maybe a shortcut of the program.
                    let time = ui.ctx.time();
                    ui.ctx.input.apply(&Event::Key(other), time);
                }
            }
        }
        s.keys = keys.collect();
        let event = self.write(ui, s, (*at)?, table, entered);
        *at = s.moved.take().or(*at);
        event
    }

    /// Writes what was pasted into a selected cell, or opens it for what is being typed or for
    /// Enter.
    fn write(
        &self,
        ui: &mut Ui,
        s: &mut State,
        cell: GridCell,
        table: &Table,
        entered: bool,
    ) -> Option<GridEvent> {
        if self.by_cell && self.range.is_some() {
            let range = self.chosen(s, Some(cell)).unwrap_or(GridRange::new(cell, cell));
            if let Some(text) = ui.ctx.input.paste.take() {
                return self.pasted(&text, range, table, s);
            }
        }
        if self.writes(Some(cell)) {
            if let Some(text) = take_pasted(ui, false) {
                return Some(GridEvent::Edited(cell, text));
            }
            let input = &mut ui.ctx.input;
            if !input.text.is_empty() || !input.composition.is_empty() {
                let text = std::mem::take(&mut input.text);
                self.start_edit(s, cell, text);
                return None;
            }
        }
        if entered { self.enter(ui, s, cell, table) } else { None }
    }

    /// The cell that a key goes to from another one. A page has some rows, and `to_ends` tells
    /// that Home and End go through the rows and not through the columns.
    pub(super) fn step(
        &self,
        c: GridCell,
        key: Key,
        last: GridCell,
        page: usize,
        to_ends: bool,
    ) -> Option<GridCell> {
        let row = |row: usize| Some(GridCell { row: row.min(last.row), ..c });
        let column = |column: usize| Some(GridCell { column: column.min(last.column), ..c });
        match key {
            Key::Up => row(c.row.saturating_sub(1)),
            Key::Down => row(c.row + 1),
            Key::PageUp => row(c.row.saturating_sub(page)),
            Key::PageDown => row(c.row + page),
            Key::Left if self.by_cell => column(c.column.saturating_sub(1)),
            Key::Right if self.by_cell => column(c.column + 1),
            Key::Home if to_ends => row(0),
            Key::End if to_ends => row(last.row),
            Key::Home => column(0),
            Key::End => column(last.column),
            _ => None,
        }
    }

    /// The row that one lies in, or with the right arrow the first one that lies in it.
    fn outer_or_inner(&self, row: usize, depth: usize, key: Key, last: usize) -> Option<usize> {
        if key == Key::Left {
            return (0..row).rev().find(|r| self.nesting(*r).depth < depth);
        }
        // What lies in it comes right after it, if there is anything.
        Some(row + 1).filter(|r| *r <= last && self.nesting(*r).depth > depth)
    }

    /// What is copied of a cell, or of its whole row.
    pub(super) fn copied(&self, c: GridCell, table: &Table) -> String {
        if self.by_cell {
            // Where cells are pasted, a line break in one of them must not begin another row.
            let text = (table.text)(c);
            return if self.range.is_some() { quoted(text) } else { text }.into_owned();
        }
        let text = |column| quoted((table.text)(GridCell { column, ..c }));
        let texts = (0..self.columns.len()).map(text);
        texts.collect::<Vec<_>>().join("\t")
    }

    /// Opens a row, or starts to write into a cell.
    fn enter(
        &self,
        ui: &mut Ui,
        s: &mut State,
        cell: GridCell,
        table: &Table,
    ) -> Option<GridEvent> {
        if self.writes(Some(cell)) {
            let text = self.written.as_ref().map(|w| w(cell).into_owned());
            self.start_edit(s, cell, text.unwrap_or_else(|| (table.text)(cell).into_owned()));
            ui.ctx.request_repaint();
            return None;
        }
        Some(GridEvent::Opened(cell.row))
    }

    /// Scrolls just enough to show a cell.
    pub(super) fn reveal(
        &self,
        ui: &mut Ui,
        scroll: &Scroll,
        c: GridCell,
        table: &Table,
        view: Vec2,
    ) {
        let at = scroll.offset(ui);
        let top = c.row as f32 * self.row_height;
        let y = in_view(at.y, top, self.row_height, view.y);
        let x = if self.by_cell && c.column >= table.slide.count {
            let (from, to) = table.places.span(c.column);
            at.x.max(to - view.x).min(from - table.slide.end)
        } else {
            at.x
        };
        if vec2(x, y) != at {
            scroll.scroll_to(ui, vec2(x, y));
        }
    }
}
