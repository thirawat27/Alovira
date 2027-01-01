//! A table of a few rows.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Corners, Rect, Sense, Ui, rect, vec2};

use crate::util::{fade, semibold};

/// Shows a table whose columns are equally wide.
pub(crate) fn table<H: AsRef<str>, C: AsRef<str>, W: AsRef<[C]>>(
    ui: &mut Ui,
    header: &[H],
    rows: &[W],
) {
    let width = ui.available_width() / header.len().max(1) as f32;
    let id = ui.name(("table", header.len()));
    let s = ui.surface;
    let spacing = std::mem::replace(&mut ui.spacing, 0.0);
    let line = |ui: &mut Ui, height: f32, cells: &[&str], bold: bool, row: usize| {
        let r = ui.allocate(vec2(ui.available_width(), height));
        let seen = !r.intersect(ui.clip()).is_empty();
        if !bold && seen {
            let hovered = ui.interact(id.with(row), r, Sense::Hover).hovered;
            let hover = fade(ui.ctx, id.with(("hover", row)), hovered);
            let light = r.expand2(vec2(8.0, 0.0));
            let corners = ui.ctx.theme.corners(8.0, light.size());
            ui.painter().fill(light, corners, s.fill().fade(0.8 * hover));
        }
        let own = id.with(("row", row, bold));
        ui.describe(|| {
            let node = AccessNode::new(own, Role::Row, r, cells.join(", ")).parent(id);
            if bold { node } else { node.cell(row, None) }
        });
        let node = |i: usize, place, text: &str| {
            let role = if bold { Role::ColumnHeader } else { Role::Cell };
            let node = AccessNode::new(id.with((row, i, bold)), role, place, text).parent(own);
            if bold { node.cell(None, i) } else { node.cell(row, i) }
        };
        let (style, ink) =
            if bold { (semibold(12.0), s.secondary()) } else { (ui.ctx.theme.body(), s.text()) };
        for (i, cell) in cells.iter().enumerate() {
            let x = r.min.x + width * i as f32;
            if !seen && !ui.ctx.notes_texts() {
                let place = rect(x, r.min.y, width, height);
                ui.describe(|| node(i, place, cell));
                continue;
            }
            // Long text ends in dots instead of running into the next column.
            let layout = ui.layout_text(cell, &style.max_lines(1), Some((width - 8.0).max(10.0)));
            let at = vec2(x, r.center().y - layout.size.y * 0.5);
            ui.painter().text(at, &layout, ink);
            ui.readable(at, &layout);
            let place = Rect::from_min_size(at, layout.size);
            ui.describe(|| node(i, place, cell));
        }
        let rule = rect(r.min.x, r.max.y - 1.0, r.width(), 1.0);
        ui.painter().fill(rule, Corners::Sharp, s.separator());
    };
    let whole = vec2(ui.available_width(), 28.0 + 34.0 * rows.len() as f32);
    let whole = Rect::from_min_size(ui.cursor(), whole);
    ui.describe(|| AccessNode::new(id, Role::Table, whole, "").size(rows.len(), header.len()));
    let names: Vec<&str> = header.iter().map(AsRef::as_ref).collect();
    line(ui, 28.0, &names, true, 0);
    for (i, row) in rows.iter().enumerate() {
        let cells: Vec<&str> = row.as_ref().iter().map(AsRef::as_ref).collect();
        line(ui, 34.0, &cells, false, i);
    }
    ui.spacing = spacing;
}
