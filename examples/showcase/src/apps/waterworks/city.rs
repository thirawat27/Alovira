//! Where the water comes from, on the map of OpenStreetMap. Its server is only for people who look, so without a
//! window the films draw the map themselves, and the pictures show a valley that does not exist.

use alovira::prelude::*;
use alovira::{Map, MapPlace, MapTile, MapTiles, MapView};

use super::drawn::Drawn;
use super::source::Server;

const PLACES: [(&str, MapPlace); 4] = [
    ("Pump house", MapPlace::new(13.7601, 100.4968)),
    ("Water tower", MapPlace::new(13.7745, 100.5265)),
    ("Filter", MapPlace::new(13.7535, 100.5310)),
    ("Old well", MapPlace::new(13.7428, 100.5075)),
];

/// Where the map begins, with all of Thailand in sight, and where the waterworks are.
const COUNTRY: (MapPlace, f64) = (MapPlace::new(13.1, 101.2), 5.3);
const CITY: (MapPlace, f64) = (MapPlace::new(13.7590, 100.5130), 13.6);
/// From this zoom on the places in the city are far enough from each other.
const NEAR: f64 = 10.0;

/// The map.
pub struct City {
    view: MapView,
    /// Made when it is known whether there is a window.
    tiles: Option<MapTiles>,
    /// The map for the films, once there is one.
    drawn: Option<Drawn>,
    open: Option<usize>,
}

impl Default for City {
    fn default() -> Self {
        Self { view: MapView::new(COUNTRY.0, COUNTRY.1), tiles: None, drawn: None, open: None }
    }
}

impl City {
    /// Shows the real map without a window as well. It needs the network.
    pub(super) fn draw_real_map(&mut self) {
        let (drawn, tiles) = Drawn::new();
        *self = Self { tiles: Some(tiles), drawn: Some(drawn), ..Self::default() };
    }

    /// Whether the map is complete, or an error if a part of it did not come.
    pub(super) fn is_ready(&self) -> Result<bool, &'static str> {
        match (&self.drawn, &self.tiles) {
            (Some(drawn), _) if drawn.failed() => Err("a part of the map did not come"),
            (Some(_), Some(tiles)) => Ok(!tiles.is_busy()),
            _ => Ok(true),
        }
    }

    pub(super) fn ui(&mut self, ui: &mut Ui) {
        ui.heading("City");
        let height = ui.available_height();
        let real = ui.ctx.waker.is_some();
        let tiles = self.tiles.get_or_insert_with(|| {
            if real {
                let server = Server::new();
                MapTiles::new(move |t| server.tile(t))
            } else {
                // The valley has nothing to see from so far away.
                self.view = MapView::new(CITY.0, CITY.1);
                MapTiles::new(tile).deepest_zoom(17)
            }
        });
        let zoom = self.view.zoom;
        let map = Map::new("City", &mut self.view, tiles).height(height);
        let map = if real {
            let rights = "https://www.openstreetmap.org/copyright";
            map.credit("© OpenStreetMap contributors").credit_link(rights)
        } else if self.drawn.is_some() {
            map.credit("OpenFreeMap © OpenMapTiles, data from OpenStreetMap")
        } else {
            map.credit("Drawn by the showcase")
        };
        let (open, drawn) = (&mut self.open, &self.drawn);
        let mut go = None;
        map.show(ui, |map| {
            if let Some(drawn) = drawn {
                drawn.write_names(map, zoom);
            }
            if zoom < NEAR {
                if map.tinted_pin("Bangkok", CITY.0, Color::hex(0xD2553B)).clicked {
                    go = Some(CITY);
                }
                return;
            }
            let corner = map.background.rect.min + vec2(12.0, 12.0);
            let id = map.ui.id().with("back");
            map.ui.at(id, Rect::from_min_size(corner, vec2(150.0, 34.0)), |ui| {
                if ui.button("All of Thailand").clicked() {
                    go = Some(COUNTRY);
                }
            });
            let pipe = [PLACES[0].1, PLACES[2].1, PLACES[1].1];
            map.line(&pipe, 7.0, Color::WHITE.alpha(0.85));
            map.line(&pipe, 4.0, Color::hex(0x1E6FA8));
            for (i, (name, place)) in PLACES.into_iter().enumerate() {
                let color = if i == 3 { Color::gray(0.45) } else { Color::hex(0xD2553B) };
                if map.tinted_pin(name, place, color).clicked {
                    *open = if *open == Some(i) { None } else { Some(i) };
                }
            }
            if let Some(i) = *open {
                let (name, place) = PLACES[i];
                let far = PLACES[0].1.meters_to(place) / 1000.0;
                let at = map.at(place) + vec2(0.0, 44.0);
                let id = map.ui.id().with("about");
                map.ui.at(id, Rect::from_center_size(at, vec2(250.0, 62.0)), |ui| {
                    // The pipes must not shine through.
                    let (area, plate) = (ui.area(), ui.ctx.theme.page_color());
                    ui.painter().fill(area, 16.0, plate);
                    ui.padded(12.0, |ui| {
                        ui.spacing = 2.0;
                        ui.strong(name);
                        ui.secondary(format!("{far:.1} km from the pump house"));
                    });
                });
            }
        });
        if let Some((center, zoom)) = go {
            (self.view, self.open) = (MapView::new(center, zoom), None);
            ui.ctx.request_repaint();
        }
    }

    pub(super) fn images_lost(&mut self, ctx: &mut Context) {
        if let Some(tiles) = &mut self.tiles {
            tiles.reload(ctx);
        }
    }
}

/// Always the same for the same numbers, from 0 to 1.
fn hash(x: i64, y: i64) -> f64 {
    let mut h = (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (y as u64).rotate_left(32);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((h ^ (h >> 31)) >> 40) as f64 / 16_777_216.0
}

/// Soft hills, one in each unit.
fn hills(x: f64, y: f64) -> f64 {
    let (left, top) = (x.floor(), y.floor());
    let soft = |t: f64| t * t * (3.0 - 2.0 * t);
    let (u, v) = (soft(x - left), soft(y - top));
    let at = |i: i64, j: i64| hash(left as i64 + i, top as i64 + j);
    let upper = at(0, 0) + (at(1, 0) - at(0, 0)) * u;
    let lower = at(0, 1) + (at(1, 1) - at(0, 1)) * u;
    upper + (lower - upper) * v
}

/// How high the land is, from 0 to 1. The map goes from 0 to 1 too.
fn land(x: f64, y: f64, details: u32) -> f64 {
    let (mut sum, mut all, mut share, mut scale) = (0.0, 0.0, 1.0, 9000.0);
    for i in 0..details {
        sum += share * hills(x * scale + f64::from(i) * 17.3, y * scale);
        all += share;
        share *= 0.5;
        scale *= 2.0;
    }
    sum / all
}

/// Draws one tile.
fn tile(tile: MapTile) -> Option<(u32, u32, Vec<u8>)> {
    const SIDE: usize = 256;
    let step = 1.0 / f64::from(tile.zoom).exp2() / SIDE as f64;
    let (left, top) =
        (f64::from(tile.x) * SIDE as f64 * step, f64::from(tile.y) * SIDE as f64 * step);
    // Not finer than a pixel.
    let details = (u32::from(tile.zoom).saturating_sub(2)).clamp(3, 13);
    // One more on two sides, for the light on the slopes.
    let wide = SIDE + 1;
    let mut heights = Vec::with_capacity(wide * wide);
    for y in 0..wide {
        for x in 0..wide {
            heights.push(land(left + x as f64 * step, top + y as f64 * step, details));
        }
    }
    let mut out = Vec::with_capacity(4 * SIDE * SIDE);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let at = heights[y * wide + x];
            let (right, below) = (heights[y * wide + x + 1], heights[(y + 1) * wide + x]);
            // The same light at every zoom.
            let slope = ((at - right) + (at - below)) / (step * 1.2e4);
            let color = color(at, slope);
            // A line at every few meters of height, where one ends beside this pixel.
            let floor = |h: f64| (h * 40.0).floor();
            let line = at > SHORE && (floor(at) != floor(right) || floor(at) != floor(below));
            let shade = if line { 0.9 } else { 1.0 };
            out.extend(color.map(|c| (c * shade).clamp(0.0, 255.0) as u8));
            out.push(255);
        }
    }
    Some((SIDE as u32, SIDE as u32, out))
}

/// Where the lake ends.
const SHORE: f64 = 0.4;

fn color(height: f64, slope: f64) -> [f64; 3] {
    /// Colors by height.
    const LAND: [(f64, [f64; 3]); 4] = [
        (SHORE, [226.0, 230.0, 200.0]),
        (0.47, [196.0, 217.0, 172.0]),
        (0.6, [163.0, 196.0, 148.0]),
        (0.8, [214.0, 208.0, 192.0]),
    ];
    if height < SHORE {
        let deep = ((SHORE - height) * 5.0).min(1.0);
        return [156.0 - 50.0 * deep, 199.0 - 38.0 * deep, 224.0 - 20.0 * deep];
    }
    let next = LAND.iter().position(|l| l.0 > height).unwrap_or(LAND.len() - 1);
    let (a, b) = (LAND[next - 1], LAND[next]);
    let t = ((height - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
    let light = 1.0 + slope.clamp(-1.0, 1.0) * 0.14;
    std::array::from_fn(|i| (a.1[i] + (b.1[i] - a.1[i]) * t) * light)
}
