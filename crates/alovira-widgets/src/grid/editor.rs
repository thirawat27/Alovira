//! The field over the cell of a grid that is written into.

use alovira_core::input::{Event, Key};
use alovira_core::{Id, Ui};

use super::{DataGrid, GridCell, GridEvent, Origin, State, Table};
use crate::field::TextField;
use crate::widgets::ResponseExt;

/// A cell that is written into.
#[derive(Clone)]
pub(super) struct Edit {
    cell: GridCell,
    /// Stays with the row when that moves.
    key: Option<Id>,
    text: String,
    /// The field over the cell, once it was shown.
    field: Option<Id>,
    /// The caret of the field is at the end.
    ready: bool,
}

impl DataGrid<'_> {
    /// Finds the row that is written into after it moved. Returns the cell before and after that.
    pub(super) fn follow_row(
        &self,
        s: &mut State,
        rows: usize,
    ) -> Option<(Option<GridCell>, Option<GridCell>)> {
        let edit = s.edit.as_mut()?;
        let (keys, key) = (self.keys.as_ref()?, edit.key?);
        let before = edit.cell;
        if before.row < rows && keys(before.row) == key {
            return None;
        }
        let Some(row) = (0..rows).find(|row| keys(*row) == key) else {
            s.edit = None;
            return Some((Some(before), None));
        };
        edit.cell.row = row;
        Some((Some(before), Some(edit.cell)))
    }

    pub(super) fn start_edit(&self, s: &mut State, cell: GridCell, text: String) {
        let key = self.keys.as_ref().map(|key| key(cell.row));
        s.edit = Some(Edit { cell, key, text, field: None, ready: false });
    }

    /// Whether the selected cell can be written into.
    pub(super) fn writes(&self, at: Option<GridCell>) -> bool {
        self.by_cell && at.and_then(|c| self.columns.get(c.column)).is_some_and(|c| c.editable)
    }

    /// Shows the field over the cell that is written into.
    pub(super) fn show_editor(
        &self,
        ui: &mut Ui,
        id: Id,
        s: &mut State,
        origin: Origin,
        table: &Table,
    ) -> Option<GridEvent> {
        let edit = s.edit.as_mut()?;
        let cell = edit.cell;
        let composing = !ui.ctx.input.composition.is_empty();
        let stays = cell.row < table.rows && cell.column < self.columns.len();
        if !stays || (!composing && ui.ctx.input.take_key(Key::Escape)) {
            s.edit = None;
            ui.ctx.set_focus(Some(id));
            return None;
        }
        if edit.field.is_some() && edit.field == ui.ctx.focus() && !edit.ready {
            // The caret goes behind what is there, before anything else moves it.
            edit.ready = true;
            let (time, input) = (ui.ctx.time(), &mut ui.ctx.input);
            for key in std::iter::once(Key::End).chain(input.take_keys()) {
                input.apply(&Event::Key(key), time);
            }
        }
        let place = self.cell_place(origin, &table.places, cell).shrink(1.0);
        let usual = std::mem::replace(&mut ui.ctx.theme.control_height, place.height());
        let field = TextField::new(&*self.columns[cell.column].title, &mut edit.text);
        let field = field.width(place.width());
        let r = ui.at(id.with("editor"), place, |ui| ui.add(field)).inner;
        ui.ctx.theme.control_height = usual;
        if edit.field.replace(r.id).is_none() {
            ui.ctx.set_focus(Some(r.id));
            ui.ctx.request_repaint();
        }
        let entered = r.submitted(ui);
        if !entered && ui.ctx.focus() == Some(r.id) {
            return None;
        }
        if entered {
            ui.ctx.set_focus(Some(id));
        }
        let text = std::mem::take(&mut edit.text);
        s.edit = None;
        ui.ctx.request_repaint();
        Some(GridEvent::Edited(cell, text))
    }
}
