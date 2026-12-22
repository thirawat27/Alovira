//! Widgets that show something: text, progress, lists and tables.

use std::f32::consts::TAU;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    Color, Corners, Cursor, Icon, ImageId, Motion, Paint, Rect, Response, Sense, Spring, Ui, Vec2,
    Widget, rect, vec2,
};

use crate::util::{Text, fade, follow, medium, one_line, semibold, turning_arrow};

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

/// Shows an image. Without a name it counts as decoration for screen readers.
pub(crate) fn image(ui: &mut Ui, image: ImageId, size: Vec2, corners: Corners) -> Response {
    let id = ui.name(("image", image.value()));
    let r = ui.allocate_response(id, size, Sense::Hover);
    ui.painter().image(r.rect, corners, image);
    r
}

/// A bar that fills from left to right.
#[must_use = "it only appears with `ui.add`"]
pub struct Progress<'a> {
    name: Text<'a>,
    value: f32,
    height: f32,
    width: Option<f32>,
    tint: Option<Color>,
    track: Option<Color>,
}

impl<'a> Progress<'a> {
    /// Progress from 0 to 1. The name is only read by screen readers.
    pub fn new(name: impl Into<Text<'a>>, value: f32) -> Self {
        let value = if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.0 };
        Self { name: name.into(), value, height: 6.0, width: None, tint: None, track: None }
    }

    /// Height in points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Width in points. Otherwise it fills the space, up to 460.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Color of the filled part.
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }

    /// Color of the empty part.
    pub fn track(mut self, color: Color) -> Self {
        self.track = Some(color);
        self
    }
}

impl Widget for Progress<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("progress", &*self.name));
        let width = self.width.unwrap_or(ui.available_width().clamp(60.0, 460.0));
        let r = ui.allocate_response(id, vec2(width, self.height), Sense::Hover);
        let v = ui.ctx.animate(id.with("value"), self.value, Motion::new(0.5, 1.0));
        let tint = self.tint.unwrap_or(ui.ctx.theme.accent);
        let track = self.track.unwrap_or(ui.surface.strong_fill());
        let mut painter = ui.painter();
        painter.fill(r.rect, Corners::Capsule, track);
        if v > 0.0005 {
            let w = r.rect.width() * v;
            // A short bar shrinks to a dot instead of squeezing its round ends.
            let h = self.height.min(w.max(self.height * 0.5));
            let at = vec2(r.rect.min.x, r.rect.center().y - h * 0.5);
            painter.fill(Rect::from_min_size(at, vec2(w.max(h), h)), Corners::Capsule, tint);
        }
        ui.describe(|| {
            let node = AccessNode::new(id, Role::Progress, r.rect, self.name);
            node.number(self.value.into(), 0.0, 1.0, 0.01)
        });
        r
    }
}

/// A ring that fills clockwise, with a short label in the middle.
#[must_use = "it only appears with `ui.add`"]
pub struct Gauge<'a> {
    label: Text<'a>,
    value: f32,
    diameter: f32,
    tint: Option<Color>,
    thickness: Option<f32>,
    font: Option<f32>,
    padding: Option<f32>,
}

impl<'a> Gauge<'a> {
    /// A value from 0 to 1 and its label.
    pub fn new(label: impl Into<Text<'a>>, value: f32) -> Self {
        Self {
            label: label.into(),
            value: if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.0 },
            diameter: 64.0,
            tint: None,
            thickness: None,
            font: None,
            padding: None,
        }
    }

    /// Size in points.
    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter.max(4.0);
        self
    }

    /// Color of the ring, instead of [`Theme::success`](alovira_core::Theme::success).
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }

    /// Thickness of the ring.
    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = Some(thickness);
        self
    }

    /// Largest font size of the label.
    pub fn font_size(mut self, size: f32) -> Self {
        self.font = Some(size);
        self
    }

    /// Space between the label and the ring.
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = Some(padding.max(0.0));
        self
    }
}

impl Widget for Gauge<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("gauge", &*self.label));
        let (d, radius) = (self.diameter, self.diameter * 0.5);
        let r = ui.allocate_response(id, Vec2::splat(d), Sense::Hover);
        let v = ui.ctx.animate(id.with("value"), self.value, Motion::new(0.6, 0.85));
        let w = self.thickness.unwrap_or(0.11 * d).clamp(1.0, (0.6 * radius).max(1.0));
        let middle = radius - w * 0.5;
        let s = ui.surface;

        let size = self.font.unwrap_or(0.22 * d);
        let mut label = ui.layout_text(&self.label, &semibold(size), None);
        let room = (radius - w - self.padding.unwrap_or(0.09 * d)).max(1.0);
        let half = vec2(label.size.x, 0.74 * label.size.y).length() * 0.5;
        if half > room {
            let smaller = (size * room / half * 2.0).floor() * 0.5;
            label = one_line(ui, &self.label, &semibold(smaller.max(7.0)), 2.0 * room);
        }

        let tint = self.tint.unwrap_or(ui.ctx.theme.success);
        let mut painter = ui.painter();
        let center = r.rect.center();
        painter.arc(center, middle, w, 0.0, TAU, [s.fill(); 2]);
        if v > 0.001 {
            // The round ends never meet, so a full ring still shows where it starts.
            let sweep = (TAU * v).min(TAU - 0.35 * w / middle);
            let colors = [tint.lerp(Color::WHITE, 0.2), tint];
            painter.arc(center, middle, w, 0.0, sweep, colors);
        }
        painter.text_centered(r.rect, &label, s.text(), 1.0);
        ui.describe(|| {
            let node = AccessNode::new(id, Role::Meter, r.rect, self.label);
            node.number(self.value.into(), 0.0, 1.0, 0.01)
        });
        r
    }
}

/// Shows that something is going on.
#[derive(Clone, Copy, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Spinner {
    diameter: f32,
    tint: Option<Color>,
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

impl Spinner {
    /// One that is 24 points large, in the color of the text.
    pub const fn new() -> Self {
        Self { diameter: 24.0, tint: None }
    }

    /// Size in points.
    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter.max(4.0);
        self
    }

    /// Color of the spokes.
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }
}

impl Widget for Spinner {
    fn show(self, ui: &mut Ui) -> Response {
        let ink = self.tint.unwrap_or(ui.surface.text());
        spinner(ui, self.diameter, ink)
    }
}

fn spinner(ui: &mut Ui, diameter: f32, ink: Color) -> Response {
    const SPOKES: usize = 8;
    let id = ui.name("spinner");
    let r = ui.allocate_response(id, Vec2::splat(diameter), Sense::Hover);
    let head = (ui.ctx.time() * 1.1).fract() as f32;
    let (c, radius) = (r.rect.center(), diameter * 0.5);
    let mut painter = ui.painter();
    for i in 0..SPOKES {
        let at = i as f32 / SPOKES as f32;
        let age = (head - at).rem_euclid(1.0);
        let (sin, cos) = (at * TAU).sin_cos();
        let way = vec2(sin, -cos) * radius;
        let color = ink.fade(0.12 + 0.62 * (1.0 - age).powf(1.8));
        painter.line(c + way * 0.46, c + way * 0.86, 0.1 * diameter, color);
    }
    if !r.rect.intersect(ui.clip()).is_empty() {
        ui.ctx.request_repaint();
    }
    r
}

/// Shows rows with a sliding highlight, for side bars. Returns whether another row was
/// chosen.
pub(crate) fn nav_list<S: AsRef<str>>(
    ui: &mut Ui,
    selected: &mut usize,
    rows: &[(Icon, S)],
) -> bool {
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
        if r.hovered {
            ui.ctx.set_cursor(Cursor::Hand);
        }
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
    changed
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
        let used: Vec2 = ui.ctx.try_get(id).unwrap_or_else(|| {
            ui.ctx.request_relayout();
            Vec2::ZERO
        });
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

/// Shows a title that hides or shows what is below it.
pub(crate) fn collapsing<R>(
    ui: &mut Ui,
    title: &str,
    open_at_first: bool,
    content: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let id = ui.name(("collapsing", title));
    let mut open: bool = ui.ctx.try_get(id).unwrap_or(open_at_first);
    let spacing = std::mem::replace(&mut ui.spacing, 0.0);
    let r = ui.allocate_response(id, vec2(ui.available_width(), 30.0), Sense::Click);
    ui.focusable(&r);
    if r.hovered {
        ui.ctx.set_cursor(Cursor::Hand);
    }
    open ^= r.clicked;
    ui.ctx.set(id, open);
    let goal = if open { 1.0 } else { 0.0 };
    let motion = ui.ctx.motion(Motion::new(0.40, 0.84));
    let t = follow(ui.ctx, id.with("open"), goal, goal, motion, Spring::PRECISION);

    let s = ui.surface;
    let style = semibold(ui.ctx.theme.body_size);
    let layout = one_line(ui, title, &style, r.rect.width() - 22.0);
    let center = vec2(r.rect.min.x + 8.0, r.rect.center().y);
    let mut painter = ui.painter();
    turning_arrow(&mut painter, center, t, (5.0, 2.1), s.secondary());
    let at = vec2(r.rect.min.x + 22.0, r.rect.center().y - layout.size.y * 0.5);
    painter.text(at, &layout, s.text());
    ui.focus_ring(id, r.rect.shrink(3.5), 4.5);
    ui.describe(|| AccessNode::new(id, Role::Button, r.rect, title).expanded(open));

    let height_id = id.with("height");
    let known: Option<f32> = ui.ctx.try_get(height_id);
    let mut inner = None;
    if t > 0.002 || (known.is_none() && open) {
        let height = known.unwrap_or_else(|| {
            ui.ctx.request_relayout();
            0.0
        });
        let shown = height * t.max(0.0);
        let top = ui.cursor();
        let width = ui.available_width();
        let room = if t > 0.98 { 40.0 } else { 0.0 };
        let clip = rect(top.x, top.y, width, shown).expand(room);
        let clip = Rect::from_min_max(vec2(clip.min.x - 8.0, top.y), clip.max + vec2(8.0, 0.0));
        let limit = (ui.area().max.y - top.y).max(0.0);
        let area = rect(top.x + 22.0, top.y + 4.0, (width - 22.0).max(0.0), limit);
        let seen = ((t - 0.15) / 0.85).clamp(0.0, 1.0);
        let placed = ui.faded(seen, |ui| {
            ui.clipped(clip, |ui| {
                ui.at(id.with("content"), area, |ui| {
                    ui.spacing = spacing;
                    content(ui)
                })
            })
        });
        let new = placed.rect.height() + 4.0;
        if known.is_none_or(|k| (k - new).abs() > 0.5) {
            ui.ctx.set(height_id, new);
            ui.ctx.request_relayout();
        }
        ui.allocate(vec2(width, shown));
        inner = Some(placed.inner);
    }
    ui.spacing = spacing;
    // The gap to the next widget, which was left out above.
    let next = ui.cursor() + vec2(0.0, spacing);
    let used = ui.cursor();
    ui.advance_to(next, vec2(r.rect.max.x, used.y));
    inner
}
