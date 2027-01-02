//! A map of the world.

mod place;
mod tiles;

use std::hash::Hash;

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::paint::{Mask, Outline};
use alovira_core::{
    Color, Corners, Cursor, Icon, Id, Placed, Rect, Response, Sense, Ui, Vec2, rect, vec2,
};

pub use self::place::{MapPlace, MapTile, MapView};
pub use self::tiles::MapTiles;

use self::place::World;
use crate::button::button_group;
use crate::numbers::steps;
use crate::util::{Text, medium, offer_hand, one_line};

/// A map that is moved by dragging it and zoomed with the wheel, with two fingers, a double click or the
/// keys. The pictures come from wherever [`MapTiles`] gets them.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Map, MapPlace, MapTiles, MapView};
///
/// const TEMPLE: MapPlace = MapPlace::new(13.7437, 100.4889);
///
/// fn city(ui: &mut Ui, view: &mut MapView, tiles: &mut MapTiles) {
///     let map = Map::new("Bangkok", view, tiles).height(320.0).credit("© Somebody");
///     map.show(ui, |map| {
///         if map.pin("Temple of Dawn", TEMPLE).clicked {
///             // Tell more about it.
///         }
///     });
/// }
/// ```
#[must_use = "it only appears with `show`"]
pub struct Map<'a> {
    name: Text<'a>,
    view: &'a mut MapView,
    tiles: &'a mut MapTiles,
    height: Option<f32>,
    credit: Text<'a>,
    credit_link: Option<Text<'a>>,
}

/// What lies on a [`Map`].
#[non_exhaustive]
pub struct OnMap<'m, 'c> {
    /// For widgets and the painter, in points of the window.
    pub ui: &'m mut Ui<'c>,
    /// What the pointer does beside everything on the map.
    pub background: Response,
    id: Id,
    world: World,
}

impl<'a> Map<'a> {
    /// A map with its tiles. Screen readers read the name.
    pub fn new(name: impl Into<Text<'a>>, view: &'a mut MapView, tiles: &'a mut MapTiles) -> Self {
        Self { name: name.into(), view, tiles, height: None, credit: "".into(), credit_link: None }
    }

    /// Height in points. Otherwise it takes what is left.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Who made the map, in a corner. Most of them ask for that.
    pub fn credit(mut self, credit: impl Into<Text<'a>>) -> Self {
        self.credit = credit.into();
        self
    }

    /// A web address that opens when the user clicks who made the map.
    pub fn credit_link(mut self, url: impl Into<Text<'a>>) -> Self {
        self.credit_link = Some(url.into());
        self
    }

    /// Shows the map, and what `content` puts on it.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut OnMap<'_, '_>) -> R) -> R {
        if ui.ctx.is_mirrored() {
            return ui.left_to_right(|ui| self.show(ui, content));
        }
        let id = ui.name(("map", &*self.name));
        let height = self.height.unwrap_or(ui.available_height());
        let height = if height.is_finite() { height.max(60.0) } else { 320.0 };
        let area = ui.allocate(vec2(ui.available_width().max(60.0), height));
        let deepest = self.tiles.deepest();
        self.view.settle(area.size(), deepest);
        let background = ui.interact(id, area, Sense::Drag);
        ui.focusable(&background);
        if ui.is_enabled() {
            navigate(ui, &background, self.view, deepest);
        }
        ui.describe(|| AccessNode::new(id, Role::Group, area, &*self.name));
        let corners = ui.ctx.theme.corners(12.0, area.size());
        let fill = ui.surface.fill();
        ui.painter().fill(area, corners, fill);
        let world = World::new(self.view, area);
        let result = ui.clipped(area, |ui| {
            let mask = Mask::inside(Outline::new(area, corners));
            ui.masked(mask, |ui| draw_tiles(ui, area, &world, self.view.zoom, self.tiles));
            let mut on = OnMap { ui, background, id, world };
            content(&mut on)
        });
        if !self.credit.is_empty() {
            draw_credit(ui, id.with("credit"), area, &self.credit, self.credit_link.as_deref());
        }
        let words = ui.ctx.theme.words;
        let height = ui.ctx.theme.control_height + 4.0;
        let size = vec2(2.0 * (height + 4.0), height);
        let place = Rect::from_min_size(area.max - size - Vec2::splat(12.0), size);
        let items = [(Icon::Minus, words.zoom_out), (Icon::Plus, words.zoom_in)];
        let clicked = ui.at(id.with("buttons"), place, |ui| button_group(ui, &items)).inner;
        if let Some(i) = clicked {
            let by = if i == 0 { -1.0 } else { 1.0 };
            self.view.zoom_at(Vec2::ZERO, by, area.size(), deepest);
            ui.ctx.request_repaint();
        }
        ui.focus_ring(id, area, corners);
        result
    }
}

fn navigate(ui: &mut Ui, r: &Response, view: &mut MapView, deepest: u8) {
    /// Points of the wheel for one step of zoom.
    const TURN: f32 = 240.0;
    let area = r.rect;
    let seen = area.intersect(ui.clip());
    let (before, size) = (*view, area.size());
    if let Some(p) = ui.ctx.pinch(r.id, seen) {
        view.go(-p.moved);
        view.zoom_at(p.center - area.center(), p.scale.max(1e-3).log2().into(), size, deepest);
    }
    let turned = ui.ctx.wheel(r.id, seen, false, true).y;
    if turned != 0.0
        && let Some(p) = r.pointer.or(ui.ctx.input.pointer)
    {
        view.zoom_at(p - area.center(), (turned / TURN).into(), size, deepest);
    }
    if r.pressed {
        ui.ctx.set_focus(Some(r.id));
    }
    if r.held {
        view.go(-r.delta);
        ui.ctx.set_cursor(Cursor::Grab);
    }
    if r.double_clicked
        && let Some(p) = r.pointer
    {
        view.zoom_at(p - area.center(), 1.0, size, deepest);
    }
    if r.focused {
        let x = steps(ui, [Key::Right, Key::Left]) as f32;
        let y = steps(ui, [Key::Down, Key::Up]) as f32;
        view.go(vec2(x, y) * 60.0);
        for key in std::mem::take(&mut ui.ctx.input.text).chars() {
            match key {
                '+' | '=' => view.zoom_at(Vec2::ZERO, 1.0, size, deepest),
                '-' => view.zoom_at(Vec2::ZERO, -1.0, size, deepest),
                _ => {}
            }
        }
    }
    view.settle(size, deepest);
    if *view != before {
        ui.ctx.request_repaint();
    }
}

/// Draws the tiles that are seen. Until one is there, a larger one around it takes its place.
fn draw_tiles(ui: &mut Ui, area: Rect, world: &World, zoom: f64, tiles: &mut MapTiles) {
    let sharp = f64::from(ui.ctx.pixels_per_point() >= 1.5);
    let level = (zoom + sharp).round().clamp(0.0, tiles.deepest().into()) as u8;
    tiles.begin(ui.ctx);
    let mut wanted = world.tiles(area, level);
    // Those in the middle first.
    wanted.sort_by(|a, b| {
        let far = |r: Rect| (r.center() - area.center()).length();
        far(a.1).total_cmp(&far(b.1))
    });
    // The edge of a picture is soft, so the color below would shine through where two of them meet. Each
    // reaches a pixel further than it should, with the color of its edge.
    let more = 1.0 / ui.ctx.pixels_per_point();
    let draw = |ui: &mut Ui, place: Rect, image, part: Rect| {
        let around = part.expand2(part.size() * (more / place.width().max(1.0)));
        let place = place.expand(more);
        ui.painter().image_part(place, Corners::Sharp, image, around, Color::WHITE);
    };
    for (tile, place) in wanted {
        if let Some(image) = tiles.get(ui.ctx, tile) {
            draw(ui, place, image, rect(0.0, 0.0, 1.0, 1.0));
            continue;
        }
        let mut part = rect(0.0, 0.0, 1.0, 1.0);
        let mut around = tile;
        while let Some(outer) = around.outer() {
            let half = vec2((around.x % 2) as f32, (around.y % 2) as f32) * 0.5;
            part = Rect::from_min_size(half + part.min * 0.5, part.size() * 0.5);
            around = outer;
            if let Some(image) = tiles.peek(outer) {
                draw(ui, place, image, part);
                break;
            }
        }
    }
    tiles.end(ui.ctx);
}

fn draw_credit(ui: &mut Ui, id: Id, area: Rect, credit: &str, link: Option<&str>) {
    let style = medium(11.0).max_lines(1);
    let text = ui.layout_text(credit, &style, Some((area.width() - 120.0).max(20.0)));
    let size = text.size + vec2(12.0, 6.0);
    let place = rect(area.min.x + 6.0, area.max.y - size.y - 6.0, size.x, size.y);
    let corners = ui.ctx.theme.corners(6.0, size);
    if let Some(link) = link {
        let r = ui.interact(id, place, Sense::Click);
        ui.focusable(&r);
        offer_hand(ui, &r);
        if r.clicked {
            ui.ctx.open_url(link);
        }
        ui.focus_ring(id, place, corners);
        ui.describe(|| AccessNode::new(id, Role::Link, place, credit));
    }
    let mut painter = ui.painter();
    painter.fill(place, corners, Color::WHITE.alpha(0.7));
    painter.text(place.min + vec2(6.0, 3.0), &text, Color::gray(0.25));
}

impl OnMap<'_, '_> {
    /// Where a place is in the window now. It may be outside of the map.
    pub fn at(&self, place: MapPlace) -> Vec2 {
        self.world.at(place)
    }

    /// The place at a point of the window, such as that of the pointer.
    pub fn place(&self, point: Vec2) -> MapPlace {
        self.world.place(point)
    }

    /// Marks a place with a pin, which can be clicked. Its name shows beside the pin when that is
    /// under the pointer or has the focus.
    pub fn pin(&mut self, name: &str, place: MapPlace) -> Response {
        let color = self.ui.ctx.theme.danger;
        self.tinted_pin(name, place, color)
    }

    /// A pin of another color.
    pub fn tinted_pin(&mut self, name: &str, place: MapPlace, color: Color) -> Response {
        let tip = self.at(place);
        let id = self.id.with(("pin", name));
        let ui = &mut *self.ui;
        // The corner of a square is this far from its middle.
        let head = tip - vec2(0.0, 10.5 * std::f32::consts::SQRT_2);
        let body = Rect::from_min_max(head - vec2(11.0, 11.0), tip + vec2(11.0, 0.0));
        if !body.expand(200.0).intersects(ui.clip()) {
            return Response::idle(id, body);
        }
        let r = ui.interact(id, body, Sense::Click);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let color = if r.held { color.lerp(Color::BLACK, 0.2) } else { color };
        // A drop is a disc with one square corner, turned until that is below.
        let drop = |grown: f32| {
            let side = 21.0 + 2.0 * grown;
            let round = 0.5 * side;
            let r = Rect::from_center_size(head, Vec2::splat(side));
            let corners = Corners::Each([round, round, 2.0, round]);
            Outline::new(r, corners).turned(std::f32::consts::FRAC_PI_4)
        };
        let mut painter = ui.painter();
        let shade = Rect::from_center_size(tip, vec2(12.0, 4.0));
        painter.shadow(shade, Corners::Capsule, 5.0, Color::BLACK.alpha(0.5));
        painter.fill_outline(drop(1.5), Color::WHITE);
        painter.fill_outline(drop(0.0), color);
        let disc = |d: f32| Rect::from_center_size(head, Vec2::splat(d));
        painter.fill(disc(8.0), Corners::Capsule, Color::WHITE);
        if (r.hovered || r.focused) && !name.is_empty() {
            let text = one_line(ui, name, &medium(12.5), 220.0);
            let size = text.size + vec2(14.0, 8.0);
            let plate = rect(head.x + 15.0, head.y - 0.5 * size.y, size.x, size.y);
            let corners = ui.ctx.theme.corners(7.0, plate.size());
            let mut painter = ui.painter();
            painter.shadow(plate, corners, 6.0, Color::BLACK.alpha(0.25));
            painter.fill(plate, corners, Color::gray(0.12));
            painter.text(plate.min + vec2(7.0, 4.0), &text, Color::WHITE);
        }
        ui.focus_ring(id, disc(24.0), Corners::Capsule);
        ui.describe(|| AccessNode::new(id, Role::Button, body, name));
        r
    }

    /// Draws a way along some places.
    pub fn line(&mut self, places: &[MapPlace], width: f32, color: Color) {
        /// Points between two bends of the way that can be told apart.
        const LEAST_STEP: f32 = 0.5;
        let clip = self.ui.clip().expand(width);
        let world = self.world;
        let mut painter = self.ui.painter();
        let mut before: Option<Vec2> = None;
        for (i, place) in places.iter().enumerate() {
            // Next to the last point, also over the edge of the world.
            let mut to = world.at(*place);
            if let Some(from) = before {
                to.x -= ((to.x - from.x) / world.width()).round() * world.width();
                // A long way seen from far has many points in one place, which would only cost time.
                if i + 1 < places.len() && from.distance(to) < LEAST_STEP {
                    continue;
                }
                let box_of = Rect::from_min_max(from.min(to), from.max(to));
                if box_of.expand(1.0).intersects(clip) {
                    painter.line(from, to, width, color);
                }
            }
            before = Some(to);
        }
    }

    /// Shows widgets with their middle at a place. Each needs its own key.
    pub fn put<R>(
        &mut self,
        key: impl Hash,
        place: MapPlace,
        size: Vec2,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> Placed<R> {
        let area = Rect::from_center_size(self.at(place), size);
        self.ui.at(self.id.with(("put", key)), area, content)
    }

    /// Points for one meter at the middle of the map.
    pub fn points_per_meter(&self) -> f32 {
        self.world.points_per_meter()
    }
}
