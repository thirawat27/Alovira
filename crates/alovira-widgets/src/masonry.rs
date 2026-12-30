//! Things of any height side by side.

use alovira_core::{Response, Ui, rect, vec2};

use crate::util::Text;

/// Columns of the same width for things of any height, such as notes or pictures. Each comes below the shortest
/// column so far, so that no holes are left.
///
/// [`Ui::tiles`](alovira_core::Ui::tiles) keeps them in lines instead.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Masonry, Widgets};
///
/// fn notes(ui: &mut Ui, notes: &[String]) {
///     Masonry::new("Notes", 200.0).show(ui, notes.len(), |ui, i| {
///         ui.card(|ui| ui.label(&notes[i]));
///     });
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `show`"]
pub struct Masonry<'a> {
    name: Text<'a>,
    least: f32,
    gap: Option<f32>,
}

impl<'a> Masonry<'a> {
    /// As many columns as fit when each is at least `least` points wide.
    pub fn new(name: impl Into<Text<'a>>, least: f32) -> Self {
        let least = if least.is_finite() { least.max(1.0) } else { 200.0 };
        Self { name: name.into(), least, gap: None }
    }

    /// Room between the things, instead of [`Ui::spacing`](alovira_core::Ui::spacing).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap.max(0.0));
        self
    }

    /// Shows `count` things. The code runs once for each of them.
    pub fn show(self, ui: &mut Ui, count: usize, mut f: impl FnMut(&mut Ui, usize)) -> Response {
        let id = ui.name(("masonry", &*self.name));
        let gap = self.gap.unwrap_or(ui.spacing).max(0.0);
        let area = ui.available();
        let width = ui.available_width().max(1.0);
        let fit = ((width + gap) / (self.least + gap) + 1e-3) as usize;
        let columns = fit.clamp(1, count.max(1));
        let wide = ((width - gap * (columns - 1) as f32) / columns as f32).max(1.0);
        let mut heights = vec![0f32; columns];
        for i in 0..count {
            // The first of those that are the shortest.
            let column = (1..columns).fold(0, |a, b| if heights[b] < heights[a] { b } else { a });
            let (x, y) = (area.min.x + (wide + gap) * column as f32, area.min.y + heights[column]);
            let place = rect(x, y, wide, (area.max.y - y).max(0.0));
            let shown = ui.at(id.with(i), place, |ui| f(ui, i)).rect;
            heights[column] += shown.height() + gap;
        }
        let tall = (heights.into_iter().fold(0.0, f32::max) - gap).max(0.0);
        Response::idle(id, ui.allocate(vec2(width, tall)))
    }
}
