//! The row at the bottom of a grid that stays there.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Corners, Id, Rect, Ui, rect, vec2};

use super::{DataGrid, Table};
use crate::util::semibold;

impl DataGrid<'_> {
    pub(super) fn draw_summary(&self, ui: &mut Ui, id: Id, foot: Rect, table: &Table, shown: f32) {
        let Some(summary) = &self.summary else { return };
        let s = ui.surface;
        let rule = rect(foot.min.x, foot.min.y, foot.width(), 1.0);
        ui.painter().fill(foot, Corners::Sharp, s.fill().fade(0.6));
        ui.painter().fill(rule, Corners::Sharp, s.separator());
        let texts: Vec<_> = (0..self.columns.len()).map(summary).collect();
        for (i, (text, column)) in texts.iter().zip(self.columns).enumerate() {
            let place = table.slide.title(foot, &table.places, i, shown);
            let room = (place.width() - 2.0 * Self::PAD).max(8.0);
            let style = semibold(ui.ctx.theme.body_size).max_lines(1);
            let layout = ui.layout_text(text, &style, Some(room));
            let x = if column.at_end {
                place.max.x - Self::PAD - layout.size.x
            } else {
                place.min.x + Self::PAD
            };
            let at = vec2(x, place.center().y - 0.5 * layout.size.y);
            ui.clipped(table.slide.room(foot, i), |ui| ui.painter().text(at, &layout, s.text()));
        }
        ui.describe(|| {
            let name = texts.iter().filter(|t| !t.is_empty()).map(|t| &**t).collect::<Vec<_>>();
            AccessNode::new(id.with("summary"), Role::Label, foot, name.join(", "))
        });
    }
}
