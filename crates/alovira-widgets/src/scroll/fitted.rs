//! Panels that scroll only where they are not high enough for their content.

use alovira_core::{Id, Rect, Ui, vec2};

use super::{Scroll, Sought, State, sought_key};

/// Shows content in a panel, and lets it scroll where the panel is not high enough for it. `area`
/// is where the content begins, and all it may use while it can be seen as a whole. `bottom` is the
/// space below it. Returns the result, and how high the panel has to be to show everything.
pub(crate) fn fitted<R>(
    ui: &mut Ui,
    id: Id,
    panel: Rect,
    (area, bottom): (Rect, f32),
    content: impl FnOnce(&mut Ui) -> R,
) -> (R, f32) {
    const FADE: f32 = 16.0;
    // A panel on whole pixels may be a little smaller than what it was made for.
    const ROUNDED: f32 = 1.5;
    let top = area.min.y - panel.min.y;
    let scroll = Scroll::vertical().insets(top, bottom).content_width(area.width());
    let scroll = scroll.fade(FADE, FADE);
    // Widgets keep their state when it starts to scroll, because the region is the same.
    let region = id.with(scroll.id);
    let fits = |height: f32| height <= panel.height() + ROUNDED;
    if !fits(ui.ctx.get::<State>(region).content.y) {
        let result = ui.at(id, panel, |ui| scroll.show(ui, content)).inner;
        return (result, ui.ctx.get::<State>(region).content.y);
    }
    let placed = ui.at(region, area, content);
    let height = top + placed.rect.height() + bottom;
    ui.ctx.set(region, State { content: vec2(area.width(), height), ..State::default() });
    if !fits(height) {
        ui.ctx.request_relayout();
    }
    // Nothing has to move to show it.
    ui.ctx.take::<Sought>(sought_key());
    (placed.inner, height)
}

/// Lets the area around show a place from the start, such as what is chosen in a long menu.
pub(crate) fn start_at(ui: &mut Ui, place: Rect) {
    ui.ctx.set(sought_key(), Sought(place));
}
