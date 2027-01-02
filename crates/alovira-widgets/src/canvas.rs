//! A surface that is moved and zoomed.

mod nodes;

use std::hash::Hash;

use alovira_core::access::{AccessNode, Role};
use alovira_core::context::Movable;
use alovira_core::input::Key;
use alovira_core::{
    Cursor, Icon, Id, Placed, Rect, Response, Sense, Transform, Ui, Vec2, rect, vec2,
};

pub use self::nodes::{Link, Node, NodeEditor, NodeEvent, Nodes};
use crate::button::button_group;
use crate::numbers::steps;
use crate::util::Text;

/// Which part of a [`Canvas`] is shown.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct CanvasView {
    /// The point of the canvas in the middle of the area.
    pub center: Vec2,
    /// How large everything is. 1 is the usual size.
    pub zoom: f32,
    fit: Option<Rect>,
}

impl Default for CanvasView {
    fn default() -> Self {
        Self { center: Vec2::ZERO, zoom: 1.0, fit: None }
    }
}

impl CanvasView {
    /// Shows this point in the middle, in the usual size.
    pub fn at(center: impl Into<Vec2>) -> Self {
        Self { center: center.into(), ..Self::default() }
    }

    /// Shows all of a part of the canvas the next time, with some room around it.
    pub fn fit(&mut self, part: Rect) {
        self.fit = Some(part);
    }

    /// Zooms and keeps what is `off` points beside the middle of the area where it is.
    fn zoom_at(&mut self, off: Vec2, scale: f32, (least, most): (f32, f32)) {
        let zoom = (self.zoom * scale).clamp(least, most);
        self.center += off / self.zoom - off / zoom;
        self.zoom = zoom;
    }

    /// Follows a part to show, and mends numbers that nothing could be shown with.
    fn settle(&mut self, size: Vec2, (least, most): (f32, f32)) {
        /// Free room around a part that is shown whole, as a share of the area.
        const FREE: f32 = 0.9;
        if let Some(part) = self.fit.take().filter(|r| r.min.is_finite() && r.max.is_finite()) {
            let k = size * FREE;
            let zoom = (k.x / part.width().max(1.0)).min(k.y / part.height().max(1.0));
            (self.zoom, self.center) = (zoom, part.center());
        }
        self.zoom = if self.zoom.is_finite() { self.zoom.clamp(least, most) } else { 1.0 };
        if !self.center.is_finite() {
            self.center = Vec2::ZERO;
        }
    }
}

/// A surface without edges that is moved by dragging it and with the wheel, and zoomed with two
/// fingers or with Ctrl and the wheel. Widgets on it work as usual.
///
/// ```
/// use alovira_core::{Ui, rect, vec2};
/// use alovira_widgets::{Canvas, CanvasView, Widgets};
///
/// fn board(ui: &mut Ui, view: &mut CanvasView, notes: &mut [String]) {
///     Canvas::new("Notes", view).height(400.0).show(ui, |sheet| {
///         for (i, note) in notes.iter_mut().enumerate() {
///             let place = rect(220.0 * i as f32, 0.0, 200.0, 120.0);
///             sheet.put(i, place, |ui| ui.card(|ui| ui.text_field("Note", note)));
///         }
///     });
/// }
/// ```
///
/// With the focus the arrow keys move it, plus and minus zoom, and 0 brings back the usual size.
#[must_use = "it only appears with `show`"]
pub struct Canvas<'a> {
    name: Text<'a>,
    view: &'a mut CanvasView,
    size: (Option<f32>, Option<f32>),
    zoom: (f32, f32),
    grid: Option<f32>,
    buttons: Option<Rect>,
}

impl<'a> Canvas<'a> {
    /// A canvas that fills the room it has. The name is what a screen reader says.
    pub fn new(name: impl Into<Text<'a>>, view: &'a mut CanvasView) -> Self {
        let zoom = (0.1, 8.0);
        Self { name: name.into(), view, size: (None, None), zoom, grid: Some(24.0), buttons: None }
    }

    /// Width in points.
    pub fn width(mut self, width: f32) -> Self {
        self.size.0 = Some(width);
        self
    }

    /// Height in points.
    pub fn height(mut self, height: f32) -> Self {
        self.size.1 = Some(height);
        self
    }

    /// How small and how large it can get. Usually from 0.1 to 8.
    pub fn zoom_range(mut self, least: f32, most: f32) -> Self {
        let least = if least.is_finite() { least.clamp(0.01, 100.0) } else { 0.1 };
        let most = if most.is_finite() { most.clamp(least, 100.0) } else { least.max(8.0) };
        self.zoom = (least, most);
        self
    }

    /// Distance of the lines behind everything. There are none with 0.
    pub fn grid(mut self, distance: f32) -> Self {
        self.grid = (distance.is_finite() && distance > 0.0).then_some(distance);
        self
    }

    /// Shows buttons in a corner that zoom, and one that shows all of a part of the canvas.
    pub fn buttons(mut self, all: Rect) -> Self {
        self.buttons = Some(all);
        self
    }

    /// Shows the canvas. What `content` puts on it is placed in points of the canvas.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Sheet<'_, '_>) -> R) -> R {
        if ui.ctx.is_mirrored() {
            return ui.left_to_right(|ui| self.show(ui, content));
        }
        let id = ui.name(("canvas", &*self.name));
        let size = vec2(
            self.size.0.unwrap_or(ui.available_width()),
            self.size.1.unwrap_or(ui.available_height()),
        );
        let area = ui.allocate(size.max(Vec2::splat(40.0)));
        let view = self.view;
        view.settle(area.size(), self.zoom);
        let background = ui.interact(id, area, Sense::Drag);
        ui.focusable(&background);
        if ui.is_enabled() {
            navigate(ui, &background, view, self.zoom);
        }
        ui.describe(|| AccessNode::new(id, Role::Group, area, &*self.name));
        ui.ctx.describe_movable(Movable::new(area, [true, true]).zoomed(view.zoom));
        if background.held {
            ui.ctx.set_cursor(Cursor::Grab);
        }

        if let Some(grid) = self.grid {
            draw_grid(ui, area, view, grid);
        }
        let to = Transform::scale(view.zoom)
            .around(Vec2::ZERO)
            .shifted(area.size() * 0.5 - view.center * view.zoom);
        let seen = Rect::from_center_size(view.center, area.size() / view.zoom);
        let shown = ui.clipped(area, |ui| {
            ui.at(id.with("sheet"), area, |ui| {
                ui.transformed(to, |ui| {
                    let origin = ui.area().min;
                    content(&mut Sheet { ui, origin, seen, zoom: view.zoom, background })
                })
            })
        });
        if let Some(all) = self.buttons {
            buttons(ui, id.with("buttons"), area, (view, all, self.zoom));
        }
        ui.focus_ring(id, area.shrink(2.0), 8.0);
        shown.inner.inner
    }
}

/// Moves and zooms with everything that can do so.
fn navigate(ui: &mut Ui, r: &Response, view: &mut CanvasView, range: (f32, f32)) {
    /// Points that an arrow key moves it, and how much a key zooms.
    const KEY: (f32, f32) = (40.0, 1.25);
    let area = r.rect;
    let seen = area.intersect(ui.clip());
    let before = *view;
    if let Some(p) = ui.ctx.pinch(r.id, seen) {
        view.center -= p.moved / view.zoom;
        view.zoom_at(p.center - area.center(), p.scale, range);
    }
    view.center -= ui.ctx.wheel(r.id, seen, true, true) / view.zoom;
    if r.pressed {
        // Its keys work from now on, without the ring.
        ui.ctx.set_focus(Some(r.id));
    }
    if r.held {
        view.center -= r.delta / view.zoom;
    }
    if r.focused {
        let x = steps(ui, [Key::Right, Key::Left]) as f32;
        let y = steps(ui, [Key::Down, Key::Up]) as f32;
        view.center += vec2(x, y) * (KEY.0 / view.zoom);
        for key in std::mem::take(&mut ui.ctx.input.text).chars() {
            match key {
                '+' | '=' => view.zoom_at(Vec2::ZERO, KEY.1, range),
                '-' => view.zoom_at(Vec2::ZERO, 1.0 / KEY.1, range),
                '0' => view.zoom_at(Vec2::ZERO, 1.0 / view.zoom, range),
                _ => {}
            }
        }
    }
    if *view != before {
        ui.ctx.request_repaint();
    }
}

/// Draws lines that are as far apart as they can be told from each other at every size.
fn draw_grid(ui: &mut Ui, area: Rect, view: &CanvasView, distance: f32) {
    /// Points between two lines, at least.
    const LEAST: f32 = 16.0;
    /// Lines in one direction, at most.
    const MOST: f32 = 400.0;
    // Nothing at all could be doubled for ever.
    let mut step = (distance * view.zoom).max(f32::MIN_POSITIVE);
    while step < LEAST {
        step *= 2.0;
    }
    let color = ui.surface.separator().fade(0.7);
    let start = area.center() - view.center * view.zoom;
    let first = |from: f32, zero: f32| from + (zero - from).rem_euclid(step);
    let pixel = 1.0 / ui.ctx.pixels_per_point();
    let mut painter = ui.painter().clipped(area);
    let (across, down) = ((area.width() / step).min(MOST), (area.height() / step).min(MOST));
    for i in 0..=across as usize {
        let x = first(area.min.x, start.x) + step * i as f32;
        painter.fill(rect(x, area.min.y, pixel, area.height()), 0.0, color);
    }
    for i in 0..=down as usize {
        let y = first(area.min.y, start.y) + step * i as f32;
        painter.fill(rect(area.min.x, y, area.width(), pixel), 0.0, color);
    }
}

fn buttons(
    ui: &mut Ui,
    id: Id,
    area: Rect,
    (view, all, range): (&mut CanvasView, Rect, (f32, f32)),
) {
    let height = ui.ctx.theme.control_height + 4.0;
    let size = vec2(3.0 * (height + 4.0), height);
    let words = ui.ctx.theme.words;
    let items = [
        (Icon::Minus, words.zoom_out),
        (Icon::Plus, words.zoom_in),
        (Icon::Maximize, words.show_all),
    ];
    let place = Rect::from_min_size(area.max - size - Vec2::splat(12.0), size);
    let clicked = ui.at(id, place, |ui| button_group(ui, &items)).inner;
    match clicked {
        Some(0) => view.zoom_at(Vec2::ZERO, 0.8, range),
        Some(1) => view.zoom_at(Vec2::ZERO, 1.25, range),
        Some(_) => view.fit(all),
        None => return,
    }
    ui.ctx.request_repaint();
}

/// What lies on a [`Canvas`]. Its own points are those of the canvas, wherever that is moved to.
#[non_exhaustive]
pub struct Sheet<'s, 'c> {
    /// For widgets and for the painter. Its points are those of [`Sheet::place`].
    pub ui: &'s mut Ui<'c>,
    /// What the pointer does beside everything on the canvas.
    pub background: Response,
    origin: Vec2,
    seen: Rect,
    zoom: f32,
}

impl Sheet<'_, '_> {
    /// Shows widgets in a part of the canvas. Each part needs its own key.
    pub fn put<R>(
        &mut self,
        key: impl Hash,
        part: Rect,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> Placed<R> {
        let id = self.ui.id().with(("put", key));
        self.ui.at(id, part.translate(self.origin), content)
    }

    /// The part of the canvas that is seen. What is far away from it does not need to be shown.
    pub fn seen(&self) -> Rect {
        self.seen
    }

    /// How large everything is.
    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    /// Where a point of the canvas is for [`Sheet::ui`] and its painter.
    pub fn place(&self, point: impl Into<Vec2>) -> Vec2 {
        self.origin + point.into()
    }

    /// The point of the canvas that is at this place, such as that of the pointer.
    pub fn point(&self, place: Vec2) -> Vec2 {
        place - self.origin
    }
}
