//! What is there to look at: a wheel of shares, a picture that moves, and words across a page.

use std::time::Duration;

use alovira::prelude::*;

use super::plate::{LEMON, LILAC, Lies, Plates, SKY, plate};

/// Level, name, euros and color.
const SPENT: [(usize, &str, f32, u32); 13] = [
    (0, "Home", 0.0, 0x4C7DF0),
    (1, "Rent", 820.0, 0),
    (1, "Power", 95.0, 0),
    (1, "Internet", 35.0, 0),
    (0, "Food", 0.0, 0xF2884B),
    (1, "Groceries", 340.0, 0),
    (1, "Eating out", 160.0, 0),
    (0, "Travel", 0.0, 0x2FB58A),
    (1, "Train", 140.0, 0),
    (1, "Bike", 40.0, 0),
    (0, "Fun", 0.0, 0xB07BE8),
    (1, "Cinema", 60.0, 0),
    (1, "Books", 45.0, 0),
];

pub struct Pictures {
    film: Animation,
    paused: bool,
    part: Option<usize>,
}

impl Default for Pictures {
    fn default() -> Self {
        let pictures = (0..PICTURES).map(|i| (sea(i), Duration::from_millis(70))).collect();
        let film = Animation::from_pictures(SIZE.0 as u32, SIZE.1 as u32, pictures);
        Self { film: film.expect("all have the same size"), paused: false, part: None }
    }
}

const PICTURES: usize = 28;
const SIZE: (usize, usize) = (560, 220);

/// A boat on the waves.
fn sea(step: usize) -> Vec<u8> {
    let turn = std::f32::consts::TAU;
    let time = turn * step as f32 / PICTURES as f32;
    let (w, h) = (SIZE.0 as f32, SIZE.1 as f32);
    let wave = |x: f32, i: f32| {
        let long =
            (turn * x / w * (2.0 + i) + time * (1.0 + (i as i32 % 2) as f32) + 2.1 * i).sin();
        h * (0.58 + 0.13 * i) + 7.0 * long
    };
    let mix = |a: [f32; 3], b: [f32; 3], t: f32| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t);
    let boat = (0.36 * w, wave(0.36 * w, 0.0) + 4.0);
    let lean = 0.09 * (turn * 0.36 * 2.0 + time).cos();
    let mut pixels = Vec::with_capacity(SIZE.0 * SIZE.1 * 4);
    for y in 0..SIZE.1 {
        for x in 0..SIZE.0 {
            let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
            let mut c = mix([255.0, 214.0, 170.0], [255.0, 158.0, 128.0], y / h);
            // How far inside of a shape a point is, from 0 to 1 at its edge.
            let far = ((x - 0.72 * w).powi(2) + (y - 0.4 * h).powi(2)).sqrt();
            c = mix(c, [255.0, 244.0, 214.0], (36.5 - far).clamp(0.0, 1.0));
            let (dx, dy) = (x - boat.0, y - boat.1);
            let (bx, by) = (dx * lean.cos() + dy * lean.sin(), dy * lean.cos() - dx * lean.sin());
            let hull = (44.0 - bx.abs() - 0.9 * (by + 14.0).max(0.0)).min(by + 14.0).min(6.0 - by);
            let right = (bx - 3.0).min(-20.0 - by).min((by + 84.0) * 0.62 - bx + 3.0);
            let left = (-bx - 1.0).min(-20.0 - by).min((by + 70.0) * 0.5 + bx + 1.0);
            c = mix(c, [255.0, 255.0, 255.0], right.clamp(0.0, 1.0));
            c = mix(c, [226.0, 74.0, 74.0], left.clamp(0.0, 1.0));
            c = mix(c, [74.0, 52.0, 62.0], hull.clamp(0.0, 1.0));
            let blues = [[98.0, 176.0, 200.0], [52.0, 138.0, 178.0], [28.0, 98.0, 146.0]];
            for (i, blue) in blues.into_iter().enumerate() {
                c = mix(c, blue, (y - wave(x, i as f32)).clamp(0.0, 1.0));
            }
            pixels.extend(c.map(|v: f32| v as u8));
            pixels.push(255);
        }
    }
    pixels
}

impl Pictures {
    pub fn ui(&mut self, ui: &mut Ui, plates: Plates) {
        let places = plates.take(ui);
        let words = ("Sunburst", "What a whole is made of, and what those parts are made of.");
        plate(ui, places[0], (LILAC, Lies::Sheet), words, |ui| self.spent(ui));
        let words = ("Moving picture", "Plays GIF files and pictures of your own.");
        plate(ui, places[1], (SKY, Lies::Bare(400.0)), words, |ui| {
            let area = ui.area();
            let width = area.width().min(area.height() * SIZE.0 as f32 / SIZE.1 as f32);
            let height = width * SIZE.1 as f32 / SIZE.0 as f32;
            let place = Rect::from_center_size(area.center(), vec2(width, height));
            ui.at(ui.id().with("film"), place, |ui| {
                let film = Film::new("A boat on the waves", &mut self.film);
                ui.add(film.width(width).corners(16.0).paused(self.paused));
            });
        });
        let words = ("Watermark", "Marks a page as a draft, a copy or a secret.");
        plate(ui, places[2], (LEMON, Lies::Sheet), words, |ui| {
            // The words go to the edges of the page, and what is on it does not.
            let page = ui.area().expand(16.0);
            let mark = Watermark::new("Draft").size(24.0);
            ui.at(ui.id().with("page"), page, |ui| {
                mark.show(ui, |ui| {
                    ui.padded(16.0, |ui| {
                        let end = ui.area().max.y;
                        ui.row(|ui| {
                            ui.subheading("Invoice 2041");
                            ui.row_right(|ui| ui.caption("6 July"));
                        });
                        ui.spacing = 5.0;
                        for (what, costs) in
                            [("Two nights, double room", "184 €"), ("Breakfast", "24 €")]
                        {
                            ui.row(|ui| {
                                ui.secondary(what);
                                ui.row_right(|ui| ui.label(costs));
                            });
                        }
                        ui.separator();
                        ui.row(|ui| {
                            ui.strong("To pay");
                            ui.row_right(|ui| ui.strong("208 €"));
                        });
                        ui.space((end - ui.cursor().y).max(0.0));
                    })
                })
            });
        });
    }

    fn spent(&mut self, ui: &mut Ui) {
        ui.subheading("What July cost");
        let all: f32 = SPENT.iter().map(|s| s.2).sum();
        let middle = format!("{all:.0} €");
        let room = ui.available_width();
        let beside = room > 340.0;
        let below = ui.available_height() - if beside { 0.0 } else { 150.0 };
        let size = if beside { 0.62 * room } else { room }.min(below).max(150.0);
        let mut top = ui.cursor();
        if beside {
            top.y += 0.5 * (below - size).max(0.0);
        } else {
            top.x += 0.5 * (room - size);
        }
        let wheel = Rect::from_min_size(top, Vec2::splat(size));
        ui.at(ui.id().with("wheel"), wheel, |ui| {
            let mut wheel = Sunburst::new("What July cost").middle(middle.as_str()).size(size);
            for (level, name, value, color) in SPENT {
                wheel = wheel.part(level, name, value);
                if color != 0 {
                    wheel = wheel.tint(Color::hex(color));
                }
            }
            self.part = wheel.show(ui).or(self.part);
        });
        let list = if beside {
            rect(top.x + size + 14.0, top.y + 0.5 * size - 66.0, room - size - 14.0, 160.0)
        } else {
            rect(ui.cursor().x, wheel.max.y + 14.0, room, 140.0)
        };
        ui.at(ui.id().with("names"), list, |ui| {
            for (i, (_, name, _, color)) in SPENT.iter().enumerate().filter(|(_, s)| s.0 == 0) {
                let inner = SPENT[i + 1..].iter().take_while(|s| s.0 > 0);
                let sum: f32 = inner.map(|s| s.2).sum();
                ui.row(|ui| {
                    let dot = ui.allocate(vec2(12.0, 12.0));
                    ui.painter().fill(dot, 4.0, Color::hex(*color));
                    ui.label(*name);
                    ui.row_right(|ui| ui.strong(format!("{sum:.0} €")));
                });
                ui.space(5.0);
            }
        });
    }
}
