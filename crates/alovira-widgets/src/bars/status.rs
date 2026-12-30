//! A low bar with what the program has to tell all the time.

use alovira_core::{Id, Placed, Rect, Ui, Vec2, rect, vec2};

use crate::util::note_size;

/// A low bar for the bottom of a window: something at its start, and something at its end.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{StatusBar, Widgets};
///
/// fn below(ui: &mut Ui, line: usize) {
///     StatusBar::new().show(
///         ui,
///         |ui| {
///             ui.caption("Saved");
///         },
///         |ui| {
///             ui.caption(format!("Line {line}"));
///         },
///     );
/// }
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use = "it only appears with `show`"]
pub struct StatusBar {
    height: f32,
}

impl Default for StatusBar {
    fn default() -> Self {
        Self::new()
    }
}

impl StatusBar {
    /// A bar over the whole width.
    pub fn new() -> Self {
        Self { height: 28.0 }
    }

    /// Height in points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(16.0);
        self
    }

    /// Shows it. Both sides are rows. What does not fit beside the end is cut off at the start.
    pub fn show<A, B>(
        self,
        ui: &mut Ui,
        start: impl FnOnce(&mut Ui) -> A,
        end: impl FnOnce(&mut Ui) -> B,
    ) -> (A, B) {
        const PADDING: f32 = 10.0;
        let id = ui.name("status bar");
        let bar = ui.allocate(vec2(ui.available_width(), self.height));
        let line = ui.surface.separator();
        ui.painter().fill(rect(bar.min.x, bar.min.y, bar.width(), 1.0), 0.0, line);
        let inside = bar.expand2(vec2(-PADDING, 0.0));
        let last = side(ui, id.with("end"), inside, |ui| ui.row_right(end));
        // What is at the end is as wide as it was laid out. The start gets the rest.
        let mut left = inside;
        left.max.x = (last.rect.min.x - PADDING).max(left.min.x);
        let first =
            ui.clipped(left, |ui| side(ui, id.with("start"), left, |ui| ui.endless_row(start)));
        (first.inner, last.inner)
    }
}

/// Shows a row in the middle of the height of a bar.
fn side<R>(ui: &mut Ui, id: Id, bar: Rect, row: impl FnOnce(&mut Ui) -> Placed<R>) -> Placed<R> {
    let before: Vec2 = ui.ctx.get(id);
    let mut area = bar;
    area.min.y += (0.5 * (bar.height() - before.y)).max(0.0);
    let placed = ui.at(id, area, row).inner;
    note_size(ui, id, before, vec2(0.0, placed.rect.height()));
    placed
}
