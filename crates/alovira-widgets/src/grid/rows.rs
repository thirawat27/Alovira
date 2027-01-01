//! The rows of a grid, and what is in their cells.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Corners, Id, Rect, Ui, Vec2, rect, vec2};

use super::{CellLook, DataGrid, GridCell, Nesting, Shown, Table};
use crate::util::{fade, turning_arrow};

/// Where the first row that is shown begins. Far down in a long table, the way from the first of
/// all rows is no precise number.
#[derive(Clone, Copy)]
pub(super) struct Origin {
    pub(super) row: usize,
    pub(super) at: Vec2,
    /// Where the columns begin that stay in sight.
    pub(super) left: f32,
}

impl DataGrid<'_> {
    pub(super) fn say_empty(&self, ui: &mut Ui, body: Rect) {
        let empty = self.empty.as_deref().unwrap_or(ui.ctx.theme.words.nothing_here);
        let layout = ui.layout_text(empty, &ui.ctx.theme.body(), Some(body.width()));
        let ink = ui.surface.secondary();
        ui.painter().text_centered(body, &layout, ink, 1.0);
    }

    pub(super) fn nesting(&self, row: usize) -> Nesting {
        self.nested.as_ref().map_or(Nesting::default(), |n| n(row))
    }

    /// How far in the content of the first column begins, behind the arrow.
    pub(super) fn inset(&self, n: Nesting) -> f32 {
        if self.nested.is_some() { (n.depth + 1) as f32 * Self::ARROW } else { 0.0 }
    }

    fn row_top(&self, origin: Origin, row: usize) -> f32 {
        origin.at.y + (row as f64 - origin.row as f64) as f32 * self.row_height
    }

    pub(super) fn cell_place(&self, origin: Origin, table: &Table, c: GridCell) -> Rect {
        let (from, to) = table.places.span(c.column);
        let y = self.row_top(origin, c.row);
        let left = if c.column < table.slide.count { origin.left } else { origin.at.x };
        rect(left + from, y, to - from, self.row_height)
    }

    pub(super) fn show_row(
        &mut self,
        ui: &mut Ui,
        id: Id,
        row: usize,
        shown: &Shown,
        table: &Table,
    ) {
        let (s, accent) = (ui.surface, ui.ctx.theme.accent);
        let y = self.row_top(shown.origin, row);
        let place = rect(shown.origin.at.x, y, table.places.width(), self.row_height);
        let chosen = shown.at.filter(|c| c.row == row);
        let several = shown.range.is_some_and(|r| r.rows().contains(&row));
        let (body, over) = (shown.body, |p| place.contains(p));
        let hovered = body.hovered && body.pointer.is_some_and(over);
        let hover = fade(ui.ctx, id, hovered);
        let line = rect(place.min.x, place.max.y - 1.0, place.width(), 1.0);
        let mut painter = ui.painter();
        painter.fill(place, Corners::Sharp, s.fill().fade(0.6 * hover));
        painter.fill(line, Corners::Sharp, s.separator().fade(0.6));
        if chosen.is_some() || several && !self.by_cell {
            let strength = if self.by_cell { 0.07 } else { 0.2 };
            painter.fill(place, Corners::Sharp, accent.alpha(strength));
        }

        let nesting = self.nesting(row);
        let turned = fade(ui.ctx, id.with("open"), nesting.open == Some(true));
        for column in 0..self.columns.len() {
            let cell = GridCell { row, column };
            let place = self.cell_place(shown.origin, table, cell);
            let room = table.slide.room(body.rect, column).intersect(ui.clip());
            let seen = place.intersect(room);
            if seen.is_empty() {
                continue;
            }
            let mut inner = place.expand2(vec2(-Self::PAD, 0.0));
            if column == 0 && self.nested.is_some() {
                inner.min.x += self.inset(nesting);
                if nesting.open.is_some() {
                    let center = vec2(inner.min.x - 0.5 * Self::ARROW - 2.0, inner.center().y);
                    let mut painter = ui.painter().clipped(seen);
                    turning_arrow(&mut painter, center, turned, (4.0, 1.8), s.secondary());
                }
                // Deep in others there may be no room left.
                inner.min.x = inner.min.x.min(inner.max.x);
            }
            if self.by_cell && shown.range.is_some_and(|r| r.contains(cell)) {
                ui.painter().fill(seen, Corners::Sharp, accent.alpha(0.16));
            }
            let since = ui.ctx.described();
            ui.clipped(room, |ui| {
                self.show_cell(ui, id.with(column), cell, (place, inner), table);
                if self.by_cell && shown.at == Some(cell) {
                    let corners = ui.ctx.theme.corners(5.0, place.size());
                    ui.painter().stroke(place.shrink(1.0), corners, 2.0, accent);
                }
            });
            let own = id.with(("cell", column));
            ui.ctx.describe_parts(since, own);
            ui.describe(|| {
                let node = AccessNode::new(own, Role::Cell, seen, (table.text)(cell));
                let node = node.parent(id).cell(row, column);
                if self.by_cell { node.selected(shown.at == Some(cell)) } else { node }
            });
        }
        self.describe_row(ui, id, (row, place), (chosen, several), table);
    }

    /// Shows the widgets of a cell, or its text. `inner` is its place without the padding.
    fn show_cell(
        &mut self,
        ui: &mut Ui,
        id: Id,
        cell: GridCell,
        (place, inner): (Rect, Rect),
        table: &Table,
    ) {
        let drawn = self.draw.as_mut().is_some_and(|draw| {
            let widgets = |ui: &mut Ui| {
                ui.at(id, inner, |ui| {
                    ui.spacing = ui.ctx.theme.spacing;
                    ui.row(|ui| {
                        ui.reserve(vec2(0.0, inner.height()));
                        draw(ui, cell)
                    })
                })
                .inner
                .inner
            };
            ui.clipped(place, widgets)
        });
        if drawn {
            return;
        }
        let (text, style) = ((table.text)(cell), ui.ctx.theme.body().max_lines(1));
        let layout = ui.layout_text(&text, &style, Some(inner.width().max(8.0)));
        let look = self.looks.as_ref().map(|look| look(cell));
        let at_end = look.map_or(self.columns[cell.column].at_end, |l| l == CellLook::Number);
        let (x, ink) = if look == Some(CellLook::Head) {
            (inner.center().x - 0.5 * layout.size.x, ui.surface.secondary())
        } else if at_end {
            (inner.max.x - layout.size.x, ui.surface.text())
        } else {
            (inner.min.x, ui.surface.text())
        };
        if look.is_some() {
            let line = rect(place.max.x - 1.0, place.min.y, 1.0, place.height());
            let color = ui.surface.separator().fade(0.6);
            ui.painter().fill(line, Corners::Sharp, color);
        }
        ui.painter().text(vec2(x, inner.center().y - layout.size.y * 0.5), &layout, ink);
    }

    /// Tells screen readers what is in a row, and in the `chosen` cell of it.
    fn describe_row(
        &self,
        ui: &mut Ui,
        id: Id,
        (row, place): (usize, Rect),
        (chosen, several): (Option<GridCell>, bool),
        table: &Table,
    ) {
        ui.describe(|| {
            let texts =
                (0..self.columns.len()).map(|column| (table.text)(GridCell { row, column }));
            let name = texts.collect::<Vec<_>>().join(", ");
            let selected = chosen.is_some() || several;
            let node =
                AccessNode::new(id, Role::Row, place, name).selected(selected).cell(row, None);
            let nesting = self.nesting(row);
            let node = match nesting.open {
                Some(open) => node.expanded(open),
                None => node,
            };
            let node = if self.nested.is_some() { node.level(nesting.depth + 1) } else { node };
            match chosen.filter(|_| self.by_cell) {
                Some(c) => node.value((table.text)(c)),
                None => node,
            }
        });
    }
}
