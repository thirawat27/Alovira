//! Widgets that show something: text, progress, lists and tables.

mod progress;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    Color, Corners, Icon, ImageId, Motion, Paint, Rect, Response, Sense, Spring, Ui, Vec2, rect,
    vec2,
};

pub use self::progress::{Gauge, Progress, Spinner};
use crate::util::{Text, fade, medium, offer_hand, one_line, semibold};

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

/// Shows rows with a sliding highlight, for side bars. The response tells whether
/// another row was chosen.
pub(crate) fn nav_list<S: AsRef<str>>(
    ui: &mut Ui,
    selected: &mut usize,
    rows: &[(Icon, S)],
) -> Response {
    const ROW: f32 = 38.0;
    const PITCH: f32 = 40.0;
    let id = ui.name(("navigation", rows.len()));
    let height = (PITCH * rows.len() as f32 - 2.0).max(0.0);
    let area = ui.allocate(vec2(ui.available_width(), height));
    let place = |i: usize| rect(area.min.x, area.min.y + PITCH * i as f32, area.width(), ROW);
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

    let s = ui.surface;
    // A page that is not in the list has no highlight.
    if *selected < rows.len() {
        let start = if before < rows.len() { before } else { *selected };
        let mut y = ui.ctx.try_get::<Spring>(id).unwrap_or(Spring::new(PITCH * start as f32));
        let motion = ui.ctx.motion(Motion::new(0.34, 0.78));
        if y.step_within(PITCH * *selected as f32, motion, ui.ctx.dt(), 0.01) {
            ui.ctx.request_repaint();
        }
        ui.ctx.set(id, y);
        let pull = (0.9 * (y.velocity / PITCH).abs()).min(9.0);
        let light = rect(area.min.x, area.min.y + y.value, area.width(), ROW);
        let light = light.expand2(vec2(-0.2 * pull, 0.35 * pull));
        ui.painter().fill(light, Corners::Capsule, s.strong_fill());
    }

    let accent = ui.ctx.theme.accent.lerp(Color::WHITE, 0.35 * s.darkness);
    let size = ui.ctx.theme.body_size;
    for (i, ((icon, label), r)) in rows.iter().zip(&responses).enumerate() {
        let on = i == *selected;
        let label = label.as_ref();
        let hover = fade(ui.ctx, r.id.with("hover"), r.hovered && !on);
        let chosen = fade(ui.ctx, r.id.with("chosen"), on);
        let style = if on { semibold(size) } else { medium(size) };
        let (row, c) = (r.rect, r.rect.center().y);
        let layout = one_line(ui, label, &style, row.width() - 42.0 - 12.0);
        let mut painter = ui.painter();
        painter.fill(row, Corners::Capsule, s.fill().fade(0.7 * hover));
        painter.icon(vec2(row.min.x + 22.0, c), 18.0, *icon, s.text().lerp(accent, chosen));
        painter.text(vec2(row.min.x + 42.0, c - layout.size.y * 0.5), &layout, s.text());
        ui.focus_ring(r.id, row.shrink(3.5), Corners::Capsule);
        ui.describe(|| AccessNode::new(r.id, Role::Tab, row, label).selected(on));
    }
    crate::util::changed(Response::idle(id, area), changed)
}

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
        if !bold {
            let hovered = ui.interact(id.with(row), r, Sense::Hover).hovered;
            let hover = fade(ui.ctx, id.with(("hover", row)), hovered);
            let light = r.expand2(vec2(8.0, 0.0));
            let corners = ui.ctx.theme.corners(8.0, light.size());
            ui.painter().fill(light, corners, s.fill().fade(0.8 * hover));
        }
        let (style, ink) =
            if bold { (semibold(12.0), s.secondary()) } else { (ui.ctx.theme.body(), s.text()) };
        for (i, cell) in cells.iter().enumerate() {
            let x = r.min.x + width * i as f32;
            let cell_id = id.with((row, i, bold));
            if !seen {
                let place = rect(x, r.min.y, width, height);
                ui.describe(|| AccessNode::new(cell_id, Role::Label, place, *cell));
                continue;
            }
            // Long text ends in dots instead of running into the next column.
            let layout = ui.layout_text(cell, &style.max_lines(1), Some((width - 8.0).max(10.0)));
            let at = vec2(x, r.center().y - layout.size.y * 0.5);
            ui.painter().text(at, &layout, ink);
            let place = Rect::from_min_size(at, layout.size);
            ui.describe(|| AccessNode::new(cell_id, Role::Label, place, *cell));
        }
        let rule = rect(r.min.x, r.max.y - 1.0, r.width(), 1.0);
        ui.painter().fill(rule, Corners::Sharp, s.separator());
    };
    let names: Vec<&str> = header.iter().map(AsRef::as_ref).collect();
    line(ui, 28.0, &names, true, 0);
    for (i, row) in rows.iter().enumerate() {
        let cells: Vec<&str> = row.as_ref().iter().map(AsRef::as_ref).collect();
        line(ui, 34.0, &cells, false, i);
    }
    ui.spacing = spacing;
}

/// A row of a list of settings: a title, and controls at the end.
#[must_use = "it only appears with `show`"]
pub struct Setting<'a> {
    title: Text<'a>,
    icon: Option<(Icon, Color)>,
}

impl<'a> Setting<'a> {
    /// A row with a title. Controls in it take it as their name when they have none.
    pub fn new(title: impl Into<Text<'a>>) -> Self {
        Self { title: title.into(), icon: None }
    }

    /// Adds an icon on a colored badge.
    pub fn icon(mut self, icon: Icon, color: Color) -> Self {
        self.icon = Some((icon, color));
        self
    }

    /// Shows the row with its controls.
    pub fn show<R>(self, ui: &mut Ui, controls: impl FnOnce(&mut Ui) -> R) -> R {
        const GAP: f32 = 16.0;
        let id = ui.name(("setting", &*self.title));
        let r = ui.allocate(vec2(ui.available_width(), 40.0));
        let used: Vec2 = ui.ctx.get(id);
        let style = ui.ctx.theme.body();
        let badge = if self.icon.is_some() { 40.0 } else { 0.0 };
        let natural = ui.layout_text(&self.title, &style, None).size.x;
        // What the title leaves to the controls, which always get enough to be of use. They do not
        // depend on how the title is cut off, or both would push each other around.
        let least = (0.5 * r.width()).min(100.0);
        let free = (r.width() - badge - natural - GAP).max(least);
        let room = (r.width() - badge - used.x - GAP).max(0.3 * r.width());
        let title = one_line(ui, &self.title, &style, room);
        let (s, y) = (ui.surface, r.center().y);
        let mut x = r.min.x;
        let corners = ui.ctx.theme.corners(Corners::Smooth(8.0), Vec2::splat(28.0));
        let mut painter = ui.painter();
        if let Some((icon, color)) = self.icon {
            let badge = rect(x, y - 14.0, 28.0, 28.0);
            painter.fill(badge, corners, Paint::vertical(color.lerp(Color::WHITE, 0.14), color));
            painter.icon(badge.center(), 17.0, icon, color.contrasting());
            x += 40.0;
        }
        painter.text(vec2(x, y - title.size.y * 0.5), &title, s.text());
        ui.describe(|| AccessNode::new(id, Role::Label, r, &*self.title));

        let described = ui.ctx.described();
        let left = (r.max.x - used.x).max(x + title.size.x + GAP);
        let top = y - used.y * 0.5;
        // All of the room, wherever they start, or what adapts to it stays as small as at first.
        let area = Rect::from_min_max(vec2(left, top), vec2(left + free, r.max.y));
        let placed = ui.at(id.with("controls"), area, |ui| ui.row(controls));
        let size = placed.inner.rect.size();
        if (size - used).length() > 0.25 {
            ui.ctx.set(id, size);
            ui.ctx.request_relayout();
        }
        ui.ctx.name_described(described, &self.title);
        placed.inner.inner
    }
}
