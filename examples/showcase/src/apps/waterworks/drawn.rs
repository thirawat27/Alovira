//! The same map without a window, for the films. The server of OpenStreetMap is only for people who look, so the
//! streets and shores of OpenStreetMap come from OpenFreeMap here, whose rules let a program load up to 3,000
//! tiles: <https://openfreemap.org/tos/>. They are shapes, not pictures, and are drawn below.

mod canvas;
mod shapes;

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use alovira::prelude::*;
use alovira::{MapPlace, MapTile, MapTiles, OnMap};

use self::canvas::{Canvas, SIDE};
use self::shapes::{Kind, Layer, Shape};
use super::source::Server;

/// The server has no shapes for deeper zooms. Those of this one are drawn larger there.
const DEEPEST: u8 = 14;
/// Pixels of a tile for a point on the screen, more or less.
const POINT: f32 = 3.2;

/// The name of a place on the map.
#[derive(Clone)]
struct Label {
    name: String,
    place: MapPlace,
    kind: Class,
    /// Small for places that many people know.
    rank: i64,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Class {
    Country,
    City,
    Town,
    Part,
}

type Labels = Arc<Mutex<HashMap<(String, Class), Label>>>;

/// What the films need of the map.
pub(super) struct Drawn {
    labels: Labels,
    failed: Arc<AtomicBool>,
}

impl Drawn {
    pub(super) fn new() -> (Self, MapTiles) {
        let drawn = Self { labels: Labels::default(), failed: Arc::default() };
        let (labels, failed) = (drawn.labels.clone(), drawn.failed.clone());
        let (server, address) = (Server::new(), OnceLock::new());
        let tiles = MapTiles::new(move |t| {
            let picture = address
                .get_or_init(|| server.shapes_address())
                .as_deref()
                .and_then(|address| tile(&server, address, t, &labels));
            failed.fetch_or(picture.is_none(), Ordering::Relaxed);
            picture
        });
        (drawn, tiles.deepest_zoom(17))
    }

    /// Whether a part of the map did not come.
    pub(super) fn failed(&self) -> bool {
        self.failed.load(Ordering::Relaxed)
    }

    /// Writes the names on the map, the best known first, none over another one.
    pub(super) fn write_names(&self, map: &mut OnMap<'_, '_>, zoom: f64) {
        let labels = self.labels.lock().unwrap_or_else(PoisonError::into_inner);
        let shown = |l: &&Label| match l.kind {
            Class::Country => zoom < 7.5,
            Class::City => zoom < 13.0 && l.rank as f64 <= zoom * 2.0 - 1.0,
            Class::Town => (9.5..13.0).contains(&zoom),
            Class::Part => zoom >= 12.0,
        };
        let mut labels: Vec<&Label> = labels.values().filter(shown).collect();
        labels.sort_by(|a, b| (a.kind, a.rank, &a.name).cmp(&(b.kind, b.rank, &b.name)));
        let area = map.background.rect;
        let mut taken: Vec<Rect> = Vec::new();
        for label in labels {
            let (size, weight, color) = match label.kind {
                Class::Country => (15.0, Weight::Bold, Color::hex(0x5B4B78)),
                Class::City => (12.5, Weight::Semibold, Color::hex(0x2B332F)),
                Class::Town | Class::Part => (11.0, Weight::Medium, Color::hex(0x55605A)),
            };
            let at = map.at(label.place);
            if !area.contains(at) {
                continue;
            }
            let text = map.ui.layout_text(&label.name, &TextStyle::new(size).weight(weight), None);
            let place = Rect::from_center_size(at, text.size);
            let room = place.expand(7.0);
            if taken.iter().any(|t| t.intersects(room)) {
                continue;
            }
            taken.push(room);
            let mut painter = map.ui.painter();
            // A light edge keeps the name readable on streets.
            for (x, y) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                painter.text(place.min + vec2(x, y), &text, Color::WHITE.alpha(0.75));
            }
            painter.text(place.min, &text, color);
        }
    }
}

/// Loads and draws one tile.
fn tile(
    server: &Server,
    address: &str,
    t: MapTile,
    labels: &Labels,
) -> Option<(u32, u32, Vec<u8>)> {
    // Below the deepest zoom a tile is a part of a larger one.
    let deeper = t.zoom.saturating_sub(DEEPEST);
    let mut from = t;
    (from.x, from.y, from.zoom) = (t.x >> deeper, t.y >> deeper, t.zoom - deeper);
    let layers = shapes::read(&server.shapes(address, from)?)?;
    remember(&layers, from, labels);
    let part = vec2((t.x - (from.x << deeper)) as f32, (t.y - (from.y << deeper)) as f32);
    let place = |p: Vec2| (p * (1u32 << deeper) as f32 - part) * SIDE as f32;
    Some((SIDE as u32, SIDE as u32, draw(&layers, t.zoom, place)))
}

/// Keeps the names in a tile.
fn remember(layers: &[Layer], t: MapTile, labels: &Labels) {
    let mut labels = labels.lock().unwrap_or_else(PoisonError::into_inner);
    for shape in layers.iter().filter(|l| l.name == "place").flat_map(|l| &l.shapes) {
        let kind = match shape.text("class") {
            "country" => Class::Country,
            "city" => Class::City,
            "town" => Class::Town,
            "suburb" | "quarter" => Class::Part,
            _ => continue,
        };
        let name = [shape.text("name:en"), shape.text("name:latin")];
        let Some(name) = name.into_iter().find(|n| !n.is_empty()) else { continue };
        let Some(p) = shape.lines.first().and_then(|l| l.first()) else { continue };
        let all = f64::from(t.zoom).exp2();
        let (x, y) =
            ((f64::from(t.x) + f64::from(p.x)) / all, (f64::from(t.y) + f64::from(p.y)) / all);
        let latitude = (std::f64::consts::PI * (1.0 - 2.0 * y)).sinh().atan().to_degrees();
        let place = MapPlace::new(latitude, x * 360.0 - 180.0);
        let rank = shape.number("rank");
        let name = if kind == Class::Country { name.to_uppercase() } else { name.to_owned() };
        labels.entry((name.clone(), kind)).or_insert(Label { name, place, kind, rank });
    }
}

/// Draws the shapes from the ground up.
fn draw(layers: &[Layer], zoom: u8, place: impl Fn(Vec2) -> Vec2) -> Vec<u8> {
    let mut canvas = Canvas::new(0xF1EEE4);
    let of =
        |name: &'static str| layers.iter().filter(move |l| l.name == name).flat_map(|l| &l.shapes);
    let lines = |s: &Shape| -> Vec<Vec<Vec2>> {
        s.lines.iter().map(|l| l.iter().map(|&p| place(p)).collect()).collect()
    };
    let areas = |name| of(name).filter(|s| s.kind == Kind::Area);
    for s in areas("landcover") {
        let color = match s.text("class") {
            "wood" => 0xC9DFB8,
            "grass" => 0xD9E8C8,
            "wetland" => 0xD3E6DA,
            "farmland" => 0xEDEBD2,
            _ => continue,
        };
        canvas.fill(&lines(s), color);
    }
    for s in areas("landuse") {
        let color = match s.text("class") {
            "residential" | "quarter" | "neighbourhood" | "suburb" => 0xE9E4D8,
            "industrial" | "commercial" | "retail" | "railway" => 0xE8E2DC,
            "school" | "university" | "college" | "hospital" => 0xEFE6CF,
            _ => continue,
        };
        canvas.fill(&lines(s), color);
    }
    areas("park").for_each(|s| canvas.fill(&lines(s), 0xCFE3BD));
    areas("water").for_each(|s| canvas.fill(&lines(s), 0xA3CFE6));
    let near = f32::from(zoom);
    let paths = |name, class: &[&str]| -> Vec<Vec<Vec2>> {
        let wanted = |s: &&Shape| s.kind == Kind::Line && class.contains(&s.text("class"));
        of(name).filter(wanted).flat_map(&lines).collect()
    };
    canvas.stroke(&paths("waterway", &["river", "canal"]), 1.4 * POINT, 0xA3CFE6);
    areas("building").for_each(|s| canvas.fill(&lines(s), 0xDFD9CD));
    // The class, its color, and its width in points far away and in the streets.
    let roads: [(&[&str], u32, f32, f32); 6] = [
        (&["service", "minor"], 0xFFFFFF, 0.0, 1.6),
        (&["tertiary"], 0xFFFFFF, 0.0, 2.4),
        (&["secondary"], 0xFFFFFF, 0.5, 3.2),
        (&["primary"], 0xFFEFC2, 0.6, 3.8),
        (&["trunk"], 0xFFE09A, 0.8, 4.4),
        (&["motorway"], 0xF7BD6B, 1.0, 5.0),
    ];
    let close = ((near - 6.0) / 9.0).clamp(0.0, 1.0);
    for edge in [true, false] {
        for (class, color, far, wide) in roads {
            let width = (far + (wide - far) * close) * POINT;
            if width < 0.7 * POINT && edge {
                continue;
            }
            let (width, color) =
                if edge { (width + 0.9 * POINT, 0xD9CDB8) } else { (width, color) };
            canvas.stroke(&paths("transportation", class), width, color);
        }
    }
    canvas.stroke(&paths("transportation", &["rail", "transit"]), 0.9 * POINT, 0xB3ABB0);
    let borders = of("boundary")
        .filter(|s| s.number("admin_level") == 2 && s.number("maritime") == 0 && zoom < 12);
    canvas.stroke(&borders.flat_map(&lines).collect::<Vec<_>>(), 1.8 * POINT, 0x8E77AE);
    canvas.picture()
}
