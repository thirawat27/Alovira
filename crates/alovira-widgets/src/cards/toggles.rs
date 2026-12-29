//! Icons of which any number can be on.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Corners, Icon, Response, Sense, Ui, Widget, rect, vec2};

use crate::tooltip::tooltip;
use crate::util::{fade, offer_hand, room};

/// Buttons in one bar, each of which is on or off on its own.
///
/// ```
/// use alovira_core::{Icon, Ui};
/// use alovira_widgets::ToggleGroup;
///
/// fn shown(ui: &mut Ui, on: &mut [bool; 2]) {
///     ui.add(ToggleGroup::new(on, &[(Icon::Star, "Marked"), (Icon::Photo, "Pictures")]));
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct ToggleGroup<'a> {
    on: &'a mut [bool],
    items: &'a [(Icon, &'a str)],
}

impl<'a> ToggleGroup<'a> {
    /// One button for each icon and its name, as long as there is a place in `on` for it.
    pub fn new(on: &'a mut [bool], items: &'a [(Icon, &'a str)]) -> Self {
        Self { on, items }
    }
}

impl Widget for ToggleGroup<'_> {
    /// The response is `changed` when the user turned one on or off.
    fn show(self, ui: &mut Ui) -> Response {
        const PADDING: f32 = 3.0;
        const WIDTH: f32 = 40.0;
        let count = self.items.len().min(self.on.len());
        let id = ui.name(("toggle group", count));
        let each = WIDTH.min((room(ui) - 2.0 * PADDING) / count.max(1) as f32);
        let size = vec2(each * count as f32 + 2.0 * PADDING, ui.ctx.theme.control_height);
        let mut all = Response::idle(id, ui.allocate(size));
        let bar = all.rect;
        let corners = ui.ctx.theme.corners(Corners::Capsule, bar.size());
        let inside = corners.concentric(PADDING);
        let (s, accent) = (ui.surface, ui.ctx.theme.accent);
        ui.painter().fill(bar, corners, s.fill());
        for (i, ((icon, name), on)) in self.items.iter().zip(self.on).enumerate() {
            let x = bar.min.x + PADDING + each * i as f32;
            let place = rect(x, bar.min.y + PADDING, each, bar.height() - 2.0 * PADDING);
            let r = ui.interact(id.with(i), place, Sense::Click);
            ui.focusable(&r);
            offer_hand(ui, &r);
            *on ^= r.clicked;
            all.changed |= r.clicked;
            let lit = fade(ui.ctx, r.id.with("on"), *on);
            let hover = fade(ui.ctx, r.id.with("hover"), r.hovered);
            let plate = place.expand2(vec2(-1.0, 0.0));
            let mut painter = ui.painter();
            painter.fill(plate, inside, s.fill().fade(hover).lerp(accent, lit));
            painter.icon(place.center(), 17.0, *icon, s.text().lerp(accent.contrasting(), lit));
            ui.focus_ring(r.id, plate, inside);
            ui.describe(|| AccessNode::new(r.id, Role::Button, place, *name).toggled(*on));
            tooltip(ui, &r, name);
        }
        all
    }
}
