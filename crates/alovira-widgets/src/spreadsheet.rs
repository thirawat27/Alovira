//! A table to write formulas into.

use alovira_core::input::Key;
use alovira_core::{Corners, Id, Ui, rect, vec2};

use crate::cells::{CellValue, Cells};
use crate::field::TextField;
use crate::grid::{CellLook, Column, DataGrid, GridCell, GridEvent, GridRange, quoted};
use crate::util::{Text, medium};
use crate::widgets::ResponseExt;

/// A table to write numbers, texts and formulas into, with what is written in the selected cell
/// above it. [`Cells`] holds what is in the table, and tells which formulas there are.
///
/// Typing, Enter or a double click writes into a cell. The arrow keys go through the cells, Shift
/// and pulling select several, and a click on the number of a row selects all of it. Ctrl with C,
/// X and V copies, cuts and pastes, also from and to other programs, and Ctrl+Z takes a change
/// back. Formulas that are copied name the cells that are as far from them as before.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Cells, Spreadsheet};
///
/// fn costs(ui: &mut Ui, cells: &mut Cells, saved: &mut bool) {
///     if Spreadsheet::new("Costs", cells).height(320.0).show(ui) {
///         *saved = false;
///     }
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `show`"]
pub struct Spreadsheet<'a> {
    name: Text<'a>,
    cells: &'a mut Cells,
    selected: Option<&'a mut Option<GridCell>>,
    column_width: f32,
    height: Option<f32>,
}

/// Cells that were copied, to know them again when they are pasted.
#[derive(Clone)]
struct Copied {
    /// What went to the clipboard.
    text: String,
    from: GridCell,
    /// What is written in them.
    rows: Vec<Vec<String>>,
    /// They were cut, so that formulas go on to name the same cells.
    cut: bool,
}

#[derive(Clone, Default)]
struct State {
    at: Option<GridCell>,
    range: Option<GridRange>,
    copied: Option<Copied>,
    /// What is being written above the table, and for which cell.
    draft: Option<(GridCell, String)>,
    /// The field for that.
    field: Option<Id>,
}

/// Width of the numbers of the rows.
const HEAD: f32 = 46.0;
/// Height of what is above the table.
const BAR: f32 = 34.0;

/// The cell of the table of a cell, beside which the numbers of the rows are.
const fn inner(c: GridCell) -> GridCell {
    GridCell { row: c.row, column: c.column + 1 }
}

const fn outer(c: GridCell) -> GridCell {
    GridCell { row: c.row, column: c.column.saturating_sub(1) }
}

fn top_left(range: GridRange) -> GridCell {
    GridCell { row: *range.rows().start(), column: *range.columns().start() }
}

impl<'a> Spreadsheet<'a> {
    /// A table for some cells. The name is for screen readers.
    pub fn new(name: impl Into<Text<'a>>, cells: &'a mut Cells) -> Self {
        Self { name: name.into(), cells, selected: None, column_width: 96.0, height: None }
    }

    /// Hands out the selected cell, and selects the one that the program puts there.
    pub fn selected(mut self, cell: &'a mut Option<GridCell>) -> Self {
        self.selected = Some(cell);
        self
    }

    /// Width of the columns in points, until the user changes one. They are wider where there is
    /// room.
    pub fn column_width(mut self, width: f32) -> Self {
        self.column_width = width;
        self
    }

    /// Height in points. Otherwise it takes what is left.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Shows it. Returns whether the user changed something in the cells.
    pub fn show(mut self, ui: &mut Ui) -> bool {
        let id = ui.name(("spreadsheet", &*self.name));
        let height = self.height.unwrap_or(ui.available_height()).max(3.0 * BAR);
        let area = ui.allocate(vec2(ui.available_width(), height));
        ui.at(id, area, |ui| {
            ui.spacing = 8.0;
            let mut s: State = ui.ctx.take(id).unwrap_or_default();
            if let Some(selected) = self.selected.as_deref()
                && *selected != s.at
            {
                (s.at, s.range) = (*selected, None);
            }
            let fits = |c: &GridCell| c.row < self.cells.rows() && c.column < self.cells.columns();
            s.at = s.at.filter(fits);
            let table = ui.id().with(("grid", &*self.name));
            let written = self.show_bar(ui, &mut s, table);
            let changed = self.show_table(ui, &mut s, table);
            if let Some(selected) = self.selected {
                *selected = s.at;
            }
            ui.ctx.set(id, s);
            written || changed
        })
        .inner
    }

    /// Shows the name of the selected cell and what is written in it.
    fn show_bar(&mut self, ui: &mut Ui, s: &mut State, table: Id) -> bool {
        const NAME: f32 = 58.0;
        let focused = s.field.is_some() && ui.ctx.focus() == s.field;
        if focused && ui.ctx.input.composition.is_empty() && ui.ctx.input.take_key(Key::Escape) {
            s.draft = None;
            ui.ctx.set_focus(Some(table));
        }
        // Another cell was selected, or something else.
        let left = s.draft.as_ref().is_some_and(|(cell, _)| !focused || s.at != Some(*cell));
        let mut changed = left && self.write_draft(s);

        let area = ui.allocate(vec2(ui.available_width(), BAR));
        let name = s.at.map_or_else(String::new, Cells::name);
        let box_place = rect(area.min.x, area.min.y, NAME, BAR);
        let corners = ui.ctx.theme.corners(Corners::Smooth(10.0), box_place.size());
        let layout = ui.layout_text(&name, &medium(ui.ctx.theme.body_size), None);
        let (fill, ink) = (ui.surface.fill(), ui.surface.text());
        let mut painter = ui.painter();
        painter.fill(box_place, corners, fill);
        painter.text_centered(box_place, &layout, ink, 1.0);

        let place = rect(area.min.x + NAME + 8.0, area.min.y, area.width() - NAME - 8.0, BAR);
        let mut text = match (&s.draft, s.at) {
            (Some((_, text)), _) => text.clone(),
            (None, Some(at)) => self.cells.text(at).to_string(),
            _ => String::new(),
        };
        let usual = std::mem::replace(&mut ui.ctx.theme.control_height, BAR);
        let field = TextField::new("", &mut text).name(name).width(place.width());
        let r = ui
            .at(table.with("bar"), place, |ui| ui.enabled(s.at.is_some(), |ui| ui.add(field)))
            .inner;
        ui.ctx.theme.control_height = usual;
        s.field = Some(r.id);
        if let Some(at) = s.at.filter(|_| r.changed) {
            s.draft = Some((at, text));
        }
        if r.submitted(ui) {
            changed |= self.write_draft(s);
            ui.ctx.set_focus(Some(table));
        }
        changed
    }

    fn write_draft(&mut self, s: &mut State) -> bool {
        let Some((cell, text)) = s.draft.take() else { return false };
        self.write([(cell, text)])
    }

    /// Writes into cells. Returns whether that changed something.
    fn write(&mut self, texts: impl IntoIterator<Item = (GridCell, String)>) -> bool {
        let texts: Vec<_> =
            texts.into_iter().filter(|(c, text)| self.cells.text(*c) != text).collect();
        let changes = !texts.is_empty();
        self.cells.change(texts);
        changes
    }

    fn show_table(&mut self, ui: &mut Ui, s: &mut State, id: Id) -> bool {
        let focused = ui.ctx.focus() == Some(id);
        let mut changed = focused && self.use_shortcuts(ui, s);
        let pasted = ui.ctx.input.paste.clone().filter(|_| focused);
        let goes_left = [Key::Left, Key::Home].iter().any(|k| ui.ctx.input.key(*k));
        let before = s.at;
        let start = s.range.map(top_left).or(s.at);

        let names: Vec<_> = (0..self.cells.columns()).map(Cells::column_name).collect();
        let columns: Vec<_> = std::iter::once(Column::new("").width(HEAD))
            .chain(
                names
                    .iter()
                    .map(|n| Column::new(n.as_str()).width(self.column_width).fill().editable()),
            )
            .collect();
        let mut at = s.at.map(inner);
        let mut range = s.range.map(|r| GridRange::new(inner(r.from), inner(r.to)));
        let cells = &*self.cells;
        let look = |c: GridCell| match c.column {
            0 => CellLook::Head,
            _ if matches!(cells.value(outer(c)), CellValue::Number(_)) => CellLook::Number,
            _ => CellLook::Text,
        };
        let event = DataGrid::new(&*self.name, &columns)
            .selected(&mut at)
            .range(&mut range)
            .by_cell()
            .frozen(1)
            .row_height(28.0)
            .looks(look)
            .written(|c| cells.text(outer(c)).into())
            .show(ui, cells.rows(), |c| match c.column {
                0 => (c.row + 1).to_string().into(),
                _ => cells.shown(outer(c)),
            });

        // The number of a row was selected, which stands for all of it.
        let head = at.is_some_and(|c| c.column == 0);
        s.at = at.map(outer);
        s.range = range.map(|r| GridRange::new(outer(r.from), outer(r.to)));
        if let Some(c) = s.at.filter(|_| head && range.is_none() && !goes_left) {
            let last = GridCell { column: self.cells.columns().saturating_sub(1), ..c };
            s.range = (last != c).then_some(GridRange::new(c, last));
        }
        match event {
            Some(GridEvent::Edited(cell, text)) => {
                changed |= self.write([(outer(cell), text)]);
                // Enter goes on to the next cell.
                let entered = !focused && ui.ctx.focus() == Some(id) && s.at == before;
                if let Some(c) = s.at.as_mut().filter(|_| entered) {
                    c.row = (c.row + 1).min(self.cells.rows() - 1);
                }
            }
            Some(GridEvent::Changed(texts)) => {
                let texts = texts.into_iter().map(|(cell, text)| (outer(cell), text)).collect();
                let texts = match (pasted, start) {
                    (Some(pasted), Some(start)) => s.known(&pasted, start, texts),
                    _ => texts,
                };
                changed |= self.write(texts);
            }
            _ => {}
        }
        if changed || head {
            ui.ctx.request_repaint();
        }
        changed
    }

    /// What the keys do that are not for every table.
    fn use_shortcuts(&mut self, ui: &mut Ui, s: &mut State) -> bool {
        let again = ui.ctx.input.modifiers.shift;
        let undone = ui.ctx.input.take_shortcut('z');
        let redone = !cfg!(target_os = "macos") && ui.ctx.input.take_shortcut('y');
        if undone || redone {
            let cells = if redone || again { self.cells.redo() } else { self.cells.undo() };
            if let Some(first) = cells.iter().min_by_key(|c| (c.row, c.column)) {
                (s.at, s.range) = (Some(*first), None);
            }
            return !cells.is_empty();
        }
        let cut = ui.ctx.input.take_shortcut('x');
        let Some(at) = s.at else { return false };
        if !cut && !ui.ctx.input.take_shortcut('c') {
            return false;
        }
        let range = s.range.unwrap_or(GridRange::new(at, at));
        let cells = &*self.cells;
        let each = |text: &dyn Fn(GridCell) -> String| -> Vec<Vec<String>> {
            let row = |row| range.columns().map(|column| text(GridCell { row, column })).collect();
            range.rows().map(row).collect()
        };
        let shown = each(&|c| quoted(cells.shown(c)).into_owned());
        let text = shown.iter().map(|r| r.join("\t")).collect::<Vec<_>>().join("\n");
        let rows = each(&|c| cells.text(c).into());
        ui.ctx.copy_text(text.clone());
        s.copied = Some(Copied { text, from: top_left(range), rows, cut });
        if !cut {
            return false;
        }
        let empty = range.rows().flat_map(|row| {
            range.columns().map(move |column| (GridCell { row, column }, String::new()))
        });
        self.write(empty)
    }
}

impl State {
    /// What to write for texts that were pasted from `start` on. If they were copied here, their
    /// formulas come along.
    fn known(
        &self,
        pasted: &str,
        start: GridCell,
        texts: Vec<(GridCell, String)>,
    ) -> Vec<(GridCell, String)> {
        // The clipboard of some systems ends lines in its own way.
        let same = |c: &&Copied| pasted.replace('\r', "") == c.text.replace('\r', "");
        let Some(copied) = self.copied.as_ref().filter(same) else { return texts };
        let source = |to: GridCell| {
            let row = (to.row - start.row) % copied.rows.len();
            let column = (to.column - start.column) % copied.rows[row].len();
            let text = copied.rows[row][column].as_str();
            let from = GridCell { row: copied.from.row + row, column: copied.from.column + column };
            if copied.cut { text.into() } else { Cells::moved(text, from, to) }
        };
        texts.into_iter().map(|(cell, _)| (cell, source(cell))).collect()
    }
}
