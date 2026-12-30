//! Places on the earth and on the map, in the way that nearly all maps of the web use.

use std::f64::consts::{PI, TAU};

use alovira_core::{Rect, Vec2, vec2};

/// Width of a tile in points.
pub(super) const SIDE: f64 = 256.0;
/// Where maps end in the north and the south, so that they are as high as wide.
const EDGE: f64 = 85.051_128_779_806_59;
/// Around the equator.
const METERS: f64 = 40_075_016.7;

/// A place on the earth, in degrees.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MapPlace {
    /// From -90 in the south to 90 in the north.
    pub latitude: f64,
    /// From -180 in the west to 180 in the east.
    pub longitude: f64,
}

impl MapPlace {
    /// A place by its latitude and its longitude, in the order that people write them.
    pub const fn new(latitude: f64, longitude: f64) -> Self {
        Self { latitude, longitude }
    }

    /// Meters to another place, along the surface.
    pub fn meters_to(self, other: Self) -> f64 {
        let (a, b) = (self.latitude.to_radians(), other.latitude.to_radians());
        let turn = (other.longitude - self.longitude).to_radians();
        let h = (0.5 * (b - a)).sin().powi(2) + a.cos() * b.cos() * (0.5 * turn).sin().powi(2);
        METERS / PI * h.clamp(0.0, 1.0).sqrt().asin()
    }

    /// Where it is on a map that goes from 0 to 1.
    fn flat(self) -> (f64, f64) {
        let fine = |v: f64| if v.is_finite() { v } else { 0.0 };
        let up = fine(self.latitude).clamp(-EDGE, EDGE).to_radians();
        let x = fine(self.longitude) / 360.0 + 0.5;
        (x, 0.5 - up.tan().asinh() / TAU)
    }

    fn from_flat((x, y): (f64, f64)) -> Self {
        let latitude = (PI * (1.0 - 2.0 * y)).sinh().atan().to_degrees();
        Self { latitude, longitude: (x.rem_euclid(1.0) - 0.5) * 360.0 }
    }
}

/// A picture of a part of a map. At zoom 0 one shows the whole world, and each step cuts all of them into
/// four.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct MapTile {
    /// Tiles from the west.
    pub x: u32,
    /// Tiles from the north.
    pub y: u32,
    /// From 0 on.
    pub zoom: u8,
}

impl MapTile {
    /// The larger one that it is a part of.
    pub(super) fn outer(self) -> Option<Self> {
        let zoom = self.zoom.checked_sub(1)?;
        Some(Self { x: self.x / 2, y: self.y / 2, zoom })
    }
}

/// What a [`Map`](super::Map) shows. Keep it in the state of your program.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MapView {
    /// The place in the middle.
    pub center: MapPlace,
    /// 0 shows the whole world, 10 a city and 16 its streets.
    pub zoom: f64,
}

/// The nearest zoom with which the earth fills a map of this size, and has pictures.
fn within(zoom: f64, size: Vec2, deepest: u8) -> f64 {
    let least = (f64::from(size.x.max(size.y)) / SIDE).log2().max(0.0);
    zoom.clamp(least, f64::from(deepest).max(least) + 1.0)
}

impl MapView {
    /// Looks at a place.
    pub const fn new(center: MapPlace, zoom: f64) -> Self {
        Self { center, zoom }
    }

    /// Looks at all of these places, for a map of this size in points.
    pub fn around(places: &[MapPlace], size: Vec2) -> Self {
        let flat = || places.iter().map(|p| p.flat());
        let ends = |f: fn((f64, f64)) -> f64| {
            flat().map(f).fold((f64::MAX, f64::MIN), |(l, h), v| (l.min(v), h.max(v)))
        };
        let ((left, right), (top, bottom)) = (ends(|p| p.0), ends(|p| p.1));
        if places.is_empty() {
            return Self::new(MapPlace::default(), 0.0);
        }
        let center = MapPlace::from_flat((0.5 * (left + right), 0.5 * (top + bottom)));
        // Room for the pins at the edge.
        let room = (size - Vec2::splat(80.0)).max(Vec2::splat(40.0));
        let least = 1e-6;
        let across = f64::from(room.x) / (SIDE * (right - left).max(least));
        let down = f64::from(room.y) / (SIDE * (bottom - top).max(least));
        Self::new(center, across.min(down).log2().clamp(0.0, 17.0))
    }

    fn size(self) -> f64 {
        SIDE * self.zoom.exp2()
    }

    /// Stays on the earth, and shows nothing beside it.
    pub(super) fn settle(&mut self, size: Vec2, deepest: u8) {
        let zoom = if self.zoom.is_finite() { self.zoom } else { 0.0 };
        self.zoom = within(zoom, size, deepest);
        let (x, y) = self.center.flat();
        let half = 0.5 * f64::from(size.y) / self.size();
        self.center = MapPlace::from_flat((x, y.clamp(half.min(0.5), (1.0 - half).max(0.5))));
    }

    /// Moves it by some points.
    pub(super) fn go(&mut self, by: Vec2) {
        let (x, y) = self.center.flat();
        let size = self.size();
        let to = (x + f64::from(by.x) / size, (y + f64::from(by.y) / size).clamp(0.0, 1.0));
        self.center = MapPlace::from_flat(to);
    }

    /// Zooms by some steps, around a point that is this far from the middle of a map of this size.
    pub(super) fn zoom_at(&mut self, point: Vec2, by: f64, size: Vec2, deepest: u8) {
        let zoom = within(self.zoom + by, size, deepest);
        self.go(point);
        self.zoom = zoom;
        self.go(-point);
    }
}

/// How the earth lies in the window.
#[derive(Clone, Copy, Debug)]
pub(super) struct World {
    /// The middle of the map on the earth, and in the window.
    center: (f64, f64),
    middle: Vec2,
    /// Width of the whole earth in points.
    size: f64,
}

impl World {
    pub(super) fn new(view: &MapView, area: Rect) -> Self {
        Self { center: view.center.flat(), middle: area.center(), size: view.size() }
    }

    pub(super) fn width(&self) -> f32 {
        self.size as f32
    }

    pub(super) fn at(&self, place: MapPlace) -> Vec2 {
        let (x, y) = place.flat();
        // The shorter way around the earth.
        let x = x - self.center.0;
        self.spot((x - x.round(), y - self.center.1))
    }

    fn spot(&self, (x, y): (f64, f64)) -> Vec2 {
        self.middle + vec2((x * self.size) as f32, (y * self.size) as f32)
    }

    pub(super) fn place(&self, point: Vec2) -> MapPlace {
        let way = point - self.middle;
        let x = self.center.0 + f64::from(way.x) / self.size;
        let y = self.center.1 + f64::from(way.y) / self.size;
        MapPlace::from_flat((x, y.clamp(0.0, 1.0)))
    }

    pub(super) fn points_per_meter(&self) -> f32 {
        let north = MapPlace::from_flat(self.center).latitude.to_radians().cos();
        (self.size / (METERS * north.max(1e-6))) as f32
    }

    /// The tiles of a level in an area, with their places.
    pub(super) fn tiles(&self, area: Rect, level: u8) -> Vec<(MapTile, Rect)> {
        let count = f64::from(level).exp2();
        let from = area.min - self.middle;
        let to = area.max - self.middle;
        let tile = |way: f32, center: f64| ((center + f64::from(way) / self.size) * count).floor();
        let (left, right) = (tile(from.x, self.center.0), tile(to.x, self.center.0));
        let (top, bottom) = (tile(from.y, self.center.1), tile(to.y, self.center.1));
        let (top, bottom) = (top.max(0.0), bottom.min(count - 1.0));
        let mut all = Vec::new();
        for y in top as i64..=bottom as i64 {
            for x in left as i64..=right as i64 {
                let corner = |x: i64, y: i64| {
                    let spot = (x as f64 / count - self.center.0, y as f64 / count - self.center.1);
                    self.spot(spot)
                };
                let place = Rect::from_min_max(corner(x, y), corner(x + 1, y + 1));
                let tile =
                    MapTile { x: x.rem_euclid(count as i64) as u32, y: y as u32, zoom: level };
                all.push((tile, place));
            }
        }
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alovira_core::rect;

    const BANGKOK: MapPlace = MapPlace::new(13.7563, 100.5018);
    const TOKYO: MapPlace = MapPlace::new(35.6762, 139.6503);

    #[test]
    fn places_go_there_and_back() {
        for p in [BANGKOK, TOKYO, MapPlace::new(-33.9, -179.9), MapPlace::default()] {
            let back = MapPlace::from_flat(p.flat());
            assert!((back.latitude - p.latitude).abs() < 1e-9, "{back:?}");
            assert!((back.longitude - p.longitude).abs() < 1e-9, "{back:?}");
        }
        let far = BANGKOK.meters_to(TOKYO) / 1000.0;
        assert!((4550.0..4650.0).contains(&far), "{far}");
    }

    #[test]
    fn tiles_are_those_of_every_map() {
        // Written out with the logarithm instead of `asinh`: 1024 * (1 - ln(tan 46 + 1 / cos 46) / pi) / 2
        // is 364.3, and 1024 * (7 + 180) / 360 is 531.9.
        let view = MapView::new(MapPlace::new(46.0, 7.0), 10.0);
        let area = rect(0.0, 0.0, 2.0, 2.0);
        let tiles = World::new(&view, area).tiles(area, 10);
        assert!(tiles.iter().any(|t| (t.0.x, t.0.y) == (531, 364)), "{tiles:?}");
    }

    #[test]
    fn tiles_cover_the_map_and_go_around_the_world() {
        let area = rect(10.0, 20.0, 700.0, 300.0);
        for zoom in [2.0, 3.4, 18.7] {
            let mut view = MapView::new(MapPlace::new(0.0, 179.9), zoom);
            view.settle(area.size(), 19);
            let tiles = World::new(&view, area).tiles(area, view.zoom.round() as u8);
            let all = tiles.iter().map(|t| t.1).reduce(Rect::union).expect("some");
            assert!(all.min.x <= 10.5 && all.max.x >= 709.5, "{all:?}");
            assert!(all.min.y <= 20.5 && all.max.y >= 319.5, "{all:?}");
            assert!(tiles.len() < 40);
            let count = 1u32 << tiles[0].0.zoom;
            assert!(tiles.iter().all(|t| t.0.x < count && t.0.y < count));
        }
    }

    #[test]
    fn a_view_stays_on_the_earth() {
        for odd in [f64::NAN, f64::INFINITY, -5.0, 99.0] {
            let mut view = MapView::new(MapPlace::new(odd, odd), odd);
            view.settle(vec2(300.0, 200.0), 19);
            view.go(vec2(0.0, 1e9));
            view.settle(vec2(300.0, 200.0), 19);
            assert!(view.zoom.is_finite() && view.center.latitude > -86.0, "{view:?}");
        }
        let mut view = MapView::new(BANGKOK, 12.0);
        view.zoom_at(vec2(50.0, 20.0), 1.0, vec2(600.0, 400.0), 19);
        view.zoom_at(vec2(50.0, 20.0), -1.0, vec2(600.0, 400.0), 19);
        assert!(view.center.meters_to(BANGKOK) < 0.01);
    }

    #[test]
    fn all_places_fit() {
        let size = vec2(400.0, 300.0);
        let view = MapView::around(&[BANGKOK, TOKYO], size);
        let area = rect(0.0, 0.0, 400.0, 300.0);
        let world = World::new(&view, area);
        assert!(area.contains(world.at(BANGKOK)) && area.contains(world.at(TOKYO)));
        let there = world.place(world.at(TOKYO));
        assert!(there.meters_to(TOKYO) < 2000.0);
        assert_eq!(MapView::around(&[], size).zoom, 0.0);
        assert!(MapView::around(&[BANGKOK], size).zoom > 10.0);
    }
}
