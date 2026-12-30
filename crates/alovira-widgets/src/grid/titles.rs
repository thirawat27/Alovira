//! The titles of a grid, which sort its rows and change the widths of its columns.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Corners, Cursor, Icon, Id, Rect, Sense, Ui, rect, vec2};

use super::column::{Column, Places, Slide};
use super::{DataGrid, Sort, State, Table};
use crate::util::{offer_hand, semibold};

/// Lets the user drag the end of a title, which is at this place, to change the width of its
/// column. A double click gives the column its usual width again.
fn use_edge(ui: &mut Ui, id: Id, s: &mut State, column: usize, title: Rect) {
    /// As wide as a pointer needs it.
    const WIDTH: f32 = 10.0;
    let edge = rect(title.max.x - 0.5 * WIDTH, title.min.y, WIDTH, title.height());
    let r = ui.interact(id, edge, Sense::Drag);
    if r.hovered || r.held {
        ui.ctx.set_cursor(Cursor::ResizeHorizontal);
    }
    if r.pressed {
        (s.grabbed, s.double) = (title.width(), r.double_clicked);
    }
    if r.double_clicked {
        s.widths[column] = None;
        ui.ctx.request_repaint();
    } else if r.held && r.delta.x != 0.0 && !s.double {
        let pulled = r.pointer.map_or(0.0, |p| p.x - ui.ctx.input.press_origin.x);
        s.widths[column] = Some((s.grabbed + pulled).max(Column::LEAST));
        ui.ctx.request_repaint();
    }
}

impl DataGrid<'_> {
    /// Takes the widths that the program keeps.
    pub(super) fn load_widths(&self, s: &mut State) {
        if let Some(kept) = self.widths.as_deref() {
            // They may come from a file.
            let usual = |w: f32| w.is_finite().then(|| w.clamp(Column::LEAST, 100_000.0));
            s.widths = kept.iter().map(|w| w.and_then(usual)).collect();
        }
        s.widths.resize(self.columns.len(), None);
    }

    /// The columns that stay in sight, unless they would leave too little room for the others.
    pub(super) fn slide(&self, places: &Places, room: f32) -> Slide {
        /// Share of the grid that they may take.
        const MOST: f32 = 0.7;
        let count = self.frozen.min(self.columns.len());
        if count == 0 || places.width() <= room {
            return Slide::default();
        }
        let end = places.span(count - 1).1;
        if end > MOST * room { Slide::default() } else { Slide { count, end } }
    }

    /// Draws the line behind the columns that stay, while others are below them.
    pub(super) fn draw_edge(&self, ui: &mut Ui, area: Rect, table: &Table, shown: f32) {
        if table.slide.count > 0 && shown > 0.5 {
            let line = rect(area.min.x + table.slide.end - 1.0, area.min.y, 1.5, area.height());
            let ink = ui.surface.separator();
            ui.painter().fill(line, Corners::Sharp, ink);
        }
    }

    /// Sorts by a title that is clicked, and changes widths. It runs before the rows, so that
    /// screen readers and the Tab key reach the titles first.
    pub(super) fn use_titles(
        &self,
        ui: &mut Ui,
        id: Id,
        s: &mut State,
        head: Rect,
        places: &Places,
        shown: f32,
    ) -> Option<Sort> {
        let mut asked = None;
        let words = ui.ctx.theme.words;
        let slide = self.slide(places, head.width());
        ui.clipped(head, |ui| {
            for (i, c) in self.columns.iter().enumerate() {
                let place = slide.title(head, places, i, shown);
                let title = id.with(("title", i));
                let sorted = self.sort.filter(|s| s.column == i);
                if c.sortable {
                    let r = ui.interact(title, place.intersect(slide.room(head, i)), Sense::Click);
                    ui.focusable(&r);
                    offer_hand(ui, &r);
                    if r.clicked {
                        let descending = sorted.map_or(c.largest_first, |s| !s.descending);
                        asked = Some(Sort::new(i, descending));
                    }
                }
                ui.describe(|| {
                    let role = if c.sortable { Role::Button } else { Role::Label };
                    let node = AccessNode::new(title, role, place, &*c.title);
                    match sorted {
                        Some(s) if s.descending => node.value(words.descending),
                        Some(_) => node.value(words.ascending),
                        None => node,
                    }
                });
            }
            for i in 0..self.columns.len() {
                let place = slide.title(head, places, i, shown);
                ui.clipped(slide.room(head, i), |ui| {
                    use_edge(ui, id.with(("edge", i)), s, i, place);
                });
            }
        });
        asked
    }

    pub(super) fn draw_titles(&self, ui: &mut Ui, id: Id, head: Rect, places: &Places, shown: f32) {
        let surface = ui.surface;
        let slide = self.slide(places, head.width());
        for (i, c) in self.columns.iter().enumerate() {
            ui.clipped(slide.room(head, i), |ui| {
                let place = slide.title(head, places, i, shown);
                let sorted = self.sort.filter(|s| s.column == i);
                let ink = if sorted.is_some() { surface.text() } else { surface.secondary() };
                let arrow = if sorted.is_some() { 16.0 } else { 0.0 };
                let room = (place.width() - 2.0 * Self::PAD - arrow).max(8.0);
                let layout = ui.layout_text(&c.title, &semibold(12.0).max_lines(1), Some(room));
                let (wide, y) = (layout.size.x, place.center().y);
                let x = if self.looks.is_some() {
                    place.center().x - 0.5 * wide
                } else if c.at_end {
                    place.max.x - Self::PAD - wide
                } else {
                    place.min.x + Self::PAD
                };
                let mut painter = ui.painter();
                painter.text(vec2(x, y - layout.size.y * 0.5), &layout, ink);
                if let Some(s) = sorted {
                    let icon = if s.descending { Icon::ArrowDown } else { Icon::ArrowUp };
                    let x = if c.at_end { x - 9.0 } else { x + wide + 9.0 };
                    painter.icon(vec2(x, y), 12.0, icon, ink);
                }
                if i + 1 < self.columns.len() {
                    let line = rect(place.max.x - 1.0, head.min.y + 9.0, 1.0, head.height() - 18.0);
                    painter.fill(line, Corners::Sharp, surface.separator());
                }
                ui.focus_ring(id.with(("title", i)), place.shrink(5.0), 5.0);
            });
        }
        let rule = rect(head.min.x, head.max.y - 1.0, head.width(), 1.0);
        ui.painter().fill(rule, Corners::Sharp, surface.separator());
    }
}
