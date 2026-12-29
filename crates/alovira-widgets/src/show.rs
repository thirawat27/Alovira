//! Widgets that show something: text, progress, lists and tables.

mod countdown;
mod marquee;
mod progress;
mod rolling;
mod setting;
mod table;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    Color, Corners, Icon, Id, ImageId, Motion, Rect, Response, Sense, Spring, Ui, Vec2, rect, vec2,
};

pub use self::countdown::Countdown;
pub use self::marquee::Marquee;
pub use self::progress::{Gauge, Progress, Spinner};
pub use self::rolling::RollingNumber;
pub use self::setting::Setting;
pub(crate) use self::table::table;
use crate::tooltip::tooltip;
use crate::util::{fade, medium, offer_hand, one_line, semibold};

/// Shows a thin line across the direction of the layout.
pub(crate) fn separator(ui: &mut Ui) {
    let size = if ui.is_horizontal() {
        vec2(1.0, 0.6 * ui.row_height().max(20.0))
    } else {
        vec2(ui.available_width(), 1.0)
    };
    let (r, color) = (ui.allocate(size), ui.surface.separator());
    ui.painter().fill(r, Corners::Sharp, color);
}

/// Shows a line with a few words in its middle.
pub(crate) fn divider(ui: &mut Ui, text: &str) {
    const GAP: f32 = 12.0;
    /// What a long text leaves of the line at each side.
    const LEAST: f32 = 16.0;
    let id = ui.name(("divider", text));
    let width = ui.available_width();
    let label = one_line(ui, text, &medium(12.0), width - 2.0 * (GAP + LEAST));
    let r = ui.allocate(vec2(width, label.size.y.max(20.0)));
    let words = if text.is_empty() { 0.0 } else { label.size.x + 2.0 * GAP };
    let (s, center) = (ui.surface, r.center());
    let side = (0.5 * (width - words)).max(0.0);
    let mut painter = ui.painter();
    for x in [r.min.x, r.max.x - side] {
        painter.fill(rect(x, center.y - 0.5, side, 1.0), Corners::Sharp, s.separator());
    }
    painter.text(center - label.size * 0.5, &label, s.secondary());
    ui.describe(|| AccessNode::new(id, Role::Label, r, text));
}

/// Shows an image. Without a name it counts as decoration for screen readers.
pub(crate) fn image(ui: &mut Ui, image: ImageId, size: Vec2, corners: Corners) -> Response {
    let id = ui.name(("image", image.value()));
    let r = ui.allocate_response(id, size, Sense::Hover);
    ui.painter().image(r.rect, corners, image);
    r
}

/// Height of a row of a side bar, and how far the next one is below it.
const ROW: f32 = 38.0;
const PITCH: f32 = 40.0;

/// The same with the density of the theme.
fn rows_of(ui: &Ui) -> (f32, f32) {
    let row = ui.ctx.theme.dense(ROW);
    (row, row + PITCH - ROW)
}

/// Draws the light behind a row, which slides there from another one. Fast, it is pulled long.
fn slide_light(ui: &mut Ui, id: Id, area: Rect, (from, to): (usize, usize)) {
    let (row, pitch) = rows_of(ui);
    let mut y = ui.ctx.try_get::<Spring>(id).unwrap_or(Spring::new(pitch * from as f32));
    let motion = ui.ctx.motion(Motion::new(0.34, 0.78));
    if y.step_within(pitch * to as f32, motion, ui.ctx.dt(), 0.01) {
        ui.ctx.request_repaint();
    }
    ui.ctx.set(id, y);
    let pull = (0.9 * (y.velocity / pitch).abs()).min(9.0);
    let light = rect(area.min.x, area.min.y + y.value, area.width(), row);
    let fill = ui.surface.strong_fill();
    let corners = ui.ctx.theme.pill(light.size());
    ui.painter().fill(light.expand2(vec2(-0.2 * pull, 0.35 * pull)), corners, fill);
}

/// Draws an entry of a side bar, which is `on` while its page is shown, with its name or only with
/// its icon.
fn draw_entry(ui: &mut Ui, r: &Response, (icon, label): (Icon, &str), on: bool, named: bool) {
    let s = ui.surface;
    let accent = ui.ctx.theme.accent.lerp(Color::WHITE, 0.35 * s.darkness);
    let size = ui.ctx.theme.body_size;
    let hover = fade(ui.ctx, r.id.with("hover"), r.hovered && !on);
    let chosen = fade(ui.ctx, r.id.with("chosen"), on);
    let style = if on { semibold(size) } else { medium(size) };
    let (row, c) = (r.rect, r.rect.center().y);
    let corners = ui.ctx.theme.pill(row.size());
    let layout = named.then(|| one_line(ui, label, &style, row.width() - 42.0 - 12.0));
    let middle = if named { row.min.x + 22.0 } else { row.center().x };
    let mut painter = ui.painter();
    painter.fill(row, corners, s.fill().fade(0.7 * hover));
    painter.icon(vec2(middle, c), 18.0, icon, s.text().lerp(accent, chosen));
    if let Some(layout) = layout {
        painter.text(vec2(row.min.x + 42.0, c - layout.size.y * 0.5), &layout, s.text());
    } else {
        tooltip(ui, r, label);
    }
    ui.focus_ring(r.id, row.shrink(3.5), corners);
    ui.describe(|| AccessNode::new(r.id, Role::Tab, row, label).selected(on));
}

/// Shows rows with a sliding highlight, for side bars. The response tells whether
/// another row was chosen.
pub(crate) fn nav_list<S: AsRef<str>>(
    ui: &mut Ui,
    selected: &mut usize,
    rows: &[(Icon, S)],
) -> Response {
    nav_entries(ui, selected, rows, true)
}

/// The same, with or without the names of the pages.
pub(crate) fn nav_entries<S: AsRef<str>>(
    ui: &mut Ui,
    selected: &mut usize,
    rows: &[(Icon, S)],
    named: bool,
) -> Response {
    let id = ui.name(("navigation", rows.len()));
    let (row, pitch) = rows_of(ui);
    let height = (pitch * rows.len() as f32 - 2.0).max(0.0);
    let area = ui.allocate(vec2(ui.available_width(), height));
    let place = |i: usize| rect(area.min.x, area.min.y + pitch * i as f32, area.width(), row);
    let before = *selected;
    let responses: Vec<Response> =
        (0..rows.len()).map(|i| ui.interact(id.with(i), place(i), Sense::Press)).collect();
    for (i, r) in responses.iter().enumerate() {
        ui.focusable(r);
        if r.clicked {
            *selected = i;
        }
        offer_hand(ui, r);
    }
    let changed = *selected != before;
    if changed {
        // The page was drawn before, and must not lag behind.
        ui.ctx.request_relayout();
    }

    // A page that is not in the list has no highlight.
    if *selected < rows.len() {
        let start = if before < rows.len() { before } else { *selected };
        slide_light(ui, id, area, (start, *selected));
    }

    for (i, ((icon, label), r)) in rows.iter().zip(&responses).enumerate() {
        let on = i == *selected;
        draw_entry(ui, r, (*icon, label.as_ref()), on, named);
    }
    crate::util::changed(Response::idle(id, area), changed)
}
