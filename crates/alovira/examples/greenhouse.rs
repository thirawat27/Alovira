//! A small app for plants: split view, rows to swipe, charts, a popover and a time picker.
//!
//! `cargo run --release -p alovira --example greenhouse`

use alovira::prelude::*;
use alovira::{Context, Surface};

const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const ALOE: Color = Color::hex(0x0F8A62);
const SUN: Color = Color::hex(0xE0962A);
const WATER: Color = Color::hex(0x2F8FA8);
/// Below this much moisture a plant wants water.
const DRY: f32 = 40.0;

struct Plant {
    name: &'static str,
    place: &'static str,
    /// Moisture and light of the last seven days, in percent.
    moisture: [f32; 7],
    light: [f32; 7],
    /// Water of the last seven days in milliliters.
    water: [f32; 7],
    watering: Time,
    remind: bool,
    portrait: Portrait,
    image: Option<ImageId>,
}

impl Plant {
    fn new(
        name: &'static str,
        place: &'static str,
        hour: u8,
        seed: f32,
        portrait: Portrait,
    ) -> Self {
        let wave = |from: f32, by: f32, speed: f32| {
            std::array::from_fn(|i| (from + by * (i as f32 * speed + seed).sin()).round())
        };
        Self {
            name,
            place,
            moisture: wave(50.0, 19.0, 0.9),
            light: wave(64.0, 14.0, 1.4),
            water: wave(140.0, 70.0, 2.1),
            watering: Time::new(hour, 30).unwrap_or_default(),
            remind: true,
            portrait,
            image: None,
        }
    }

    fn is_dry(&self) -> bool {
        self.moisture[6] < DRY
    }

    fn give_water(&mut self) {
        self.water[6] += 60.0;
        self.moisture[6] = (self.moisture[6] + 25.0).min(90.0);
    }
}

struct Greenhouse {
    plants: Vec<Plant>,
    selected: usize,
    side: f32,
    show_side: bool,
    view: usize,
}

impl Default for Greenhouse {
    fn default() -> Self {
        Self {
            plants: vec![
                Plant::new("Aloe vera", "Kitchen window", 7, 1.6, Portrait::ALOE),
                Plant::new("Monstera", "Living room", 8, 4.9, Portrait::MONSTERA),
                Plant::new("Basil", "Balcony", 18, 3.2, Portrait::BASIL),
                Plant::new("Jasmine", "Balcony", 17, 5.6, Portrait::JASMINE),
                Plant::new("Fern", "Bathroom", 9, 2.3, Portrait::FERN),
            ],
            selected: 0,
            side: 264.0,
            show_side: true,
            view: 0,
        }
    }
}

impl Program for Greenhouse {
    fn setup(&mut self, ctx: &mut Context) {
        ctx.clear = Color::hex(0xE6EDE2);
        for plant in &mut self.plants {
            plant.image = Some(ctx.new_image());
        }
        self.images_lost(ctx);
    }

    /// Paints the pictures, at the start and when the graphics card has lost them.
    fn images_lost(&mut self, ctx: &mut Context) {
        // All at once, so the window does not wait for five pictures in a row.
        let pictures = std::thread::scope(|scope| {
            let all: Vec<_> =
                self.plants.iter().map(|p| scope.spawn(|| p.portrait.paint())).collect();
            all.into_iter().map(|picture| picture.join().unwrap_or_default()).collect::<Vec<_>>()
        });
        for (image, picture) in self.plants.iter().filter_map(|p| p.image).zip(pictures) {
            ctx.update_image(image, SIDE as u32, SIDE as u32, picture);
        }
    }

    fn ui(&mut self, ui: &mut Ui) {
        let Self { plants, selected, side, show_side, view } = self;
        let mut toggled = false;
        Split::new("main", side).range(220.0..=360.0).open(show_side).show(ui, |ui, pane| {
            ui.padded(16.0, |ui| match pane {
                Pane::First => list(ui, plants, selected),
                Pane::Second => match plants.get_mut(*selected) {
                    Some(plant) => {
                        let room = ui.available_height();
                        ui.scroll(|ui| details(ui, plant, room, view, &mut toggled));
                    }
                    None => _ = ui.secondary("No plants are left"),
                },
            });
        });
        *show_side ^= toggled;
    }
}

fn list(ui: &mut Ui, plants: &mut Vec<Plant>, selected: &mut usize) {
    ui.heading("Greenhouse");
    ui.caption(match plants.iter().filter(|p| p.is_dry()).count() {
        0 => "Nobody is thirsty".into(),
        1 => "1 plant is thirsty".into(),
        n => format!("{n} plants are thirsty"),
    });
    ui.space(4.0);
    let mut gone = None;
    ui.scroll(|ui| {
        for (i, plant) in plants.iter_mut().enumerate() {
            let row = Swipe::new(plant.name).action(Icon::Drop, "Water", WATER).action(
                Icon::Trash,
                "Remove",
                Color::RED,
            );
            let chosen = row.show(ui, |ui| {
                if entry(ui, plant, i == *selected).clicked() {
                    *selected = i;
                }
            });
            match chosen {
                Some(0) => plant.give_water(),
                Some(_) => gone = Some(i),
                None => {}
            }
        }
    });
    if let Some(i) = gone {
        let plant = plants.remove(i);
        ui.toast_with(Icon::Trash, format!("{} is gone", plant.name));
        if *selected > i || *selected == plants.len() {
            *selected = selected.saturating_sub(1);
        }
    }
}

/// One plant of the list, with its picture and whether it needs water.
fn entry(ui: &mut Ui, plant: &Plant, selected: bool) -> Response {
    let id = ui.name(("entry", plant.name));
    let r = ui.allocate_response(id, vec2(ui.available_width(), 64.0), Sense::Click);
    if selected || r.hovered() {
        let opacity = if selected { 0.92 } else { 0.4 };
        ui.painter().fill(r.rect, Corners::Smooth(18.0), Color::WHITE.alpha(opacity));
    }
    let (left, middle) = (r.rect.min.x, r.rect.center().y);
    let picture = Rect::from_center_size(vec2(left + 32.0, middle), vec2(48.0, 48.0));
    scene(ui, plant, picture, 13.0, 46.0, 0.5);
    let room = r.rect.inset(Insets { left: 66.0, right: 12.0, top: 12.0, bottom: 8.0 });
    ui.at(id.with("content"), room, |ui| {
        ui.row(|ui| {
            ui.column(ui.available_width() - 44.0, |ui| {
                ui.spacing = 2.0;
                ui.strong(plant.name);
                ui.caption(plant.place);
            });
            ui.row_right(|ui| {
                let color = if plant.is_dry() { Color::hex(0xA65A00) } else { ALOE };
                let style = TextStyle::new(13.0).weight(Weight::Semibold);
                ui.text(&format!("{:.0}%", plant.moisture[6]), &style, color);
            });
        });
    });
    r
}

/// A plant in front of a low sun. `at` is its place from left to right, as a fraction.
fn scene(ui: &mut Ui, plant: &Plant, area: Rect, corners: f32, size: f32, at: f32) {
    let outline = alovira::Outline::new(area, Corners::Smooth(corners));
    let feet = vec2(area.min.x + at * area.width(), area.max.y);
    let sky = Paint::diagonal(Color::hex(0x0B3B2D), plant.portrait.sky);
    let sun = Rect::from_center_size(feet - vec2(0.0, 0.56 * size), Vec2::splat(0.78 * size));
    let mut p = ui.painter().inside(outline);
    p.fill(area, Corners::Sharp, sky);
    p.fill(sun, Corners::Capsule, Paint::vertical(Color::hex(0xFFE7AE), Color::hex(0xF2B45C)));
    if let Some(image) = plant.image {
        let place = rect(feet.x - 0.5 * size, feet.y - 0.97 * size, size, size);
        p.image(place, Corners::Sharp, image);
    }
}

/// The chosen plant. In a window that is high enough it fills `room` from top to bottom.
fn details(ui: &mut Ui, plant: &mut Plant, room: f32, view: &mut usize, toggled: &mut bool) {
    let hero = ui.allocate(vec2(ui.available_width(), (0.46 * room).clamp(290.0, 420.0)));
    let wide = hero.width() > 480.0;
    let (size, at) = if wide { (hero.height() - 20.0, 0.7) } else { (190.0, 0.83) };
    scene(ui, plant, hero, 26.0, size, at);
    let id = ui.id();
    let light = Surface { glass: false, ..Surface::glass(1.0) };
    ui.at(id.with("bar"), hero.inset(Insets::all(16.0)), |ui| {
        ui.row(|ui| {
            let button = ui.icon_button(Icon::Sidebar);
            *toggled = button.tooltip(ui, "Show or hide the list").clicked();
            ui.row_right(|ui| care(ui, plant));
        });
    });
    let words = rect(hero.min.x + 24.0, hero.max.y - 142.0, 0.6 * hero.width() - 24.0, 120.0);
    ui.at(id.with("words"), words, |ui| {
        ui.on_surface(light, |ui| {
            ui.spacing = 4.0;
            let title = TextStyle::new(if wide { 32.0 } else { 26.0 }).weight(Weight::Bold);
            ui.text(plant.name, &title, Color::WHITE);
            ui.secondary(plant.place);
            ui.space(12.0);
            if ui.prominent_button("Water now").clicked() {
                plant.give_water();
                ui.toast_with(Icon::Drop, format!("{} says thanks", plant.name));
            }
        });
    });

    ui.space(4.0);
    if wide {
        // What a card has above and below its chart, and the gap over it.
        let height = (room - hero.height() - 90.0).clamp(180.0, 420.0);
        ui.grid(2, 12.0, |ui, i| match i {
            0 => climate(ui, plant, height, view),
            _ => water(ui, plant, height),
        });
    } else {
        climate(ui, plant, 180.0, view);
        water(ui, plant, 180.0);
    }
}

fn care(ui: &mut Ui, plant: &mut Plant) {
    let button = ui.add(Button::new("Care").icon(Icon::Clock));
    button.popover(ui, 250.0, |ui| {
        ui.strong("Every day");
        ui.setting("Water at", |ui| {
            TimePicker::new("Water at", &mut plant.watering).step(5).show(ui);
        });
        ui.toggle("Remind me", &mut plant.remind);
        if ui.prominent_button("Done").clicked() {
            ui.close_popover();
        }
    });
}

fn climate(ui: &mut Ui, plant: &Plant, height: f32, view: &mut usize) {
    ui.card(|ui| {
        ui.segmented(view, &["Moisture", "Light"]);
        let chart =
            Chart::new("This week").labels(&DAYS).unit("%").range(0.0..=100.0).height(height);
        ui.add(match view {
            0 => chart.area("Moisture", &plant.moisture).color(ALOE),
            _ => chart.area("Light", &plant.light).color(SUN),
        });
    });
}

fn water(ui: &mut Ui, plant: &Plant, height: f32) {
    ui.card(|ui| {
        // As high as the switch beside it, so both charts stand on one line.
        ui.row(|ui| {
            ui.strong("Water");
            ui.allocate(vec2(0.0, 34.0));
            let total = plant.water.iter().sum::<f32>() / 1000.0;
            ui.secondary(format!("{total:.1} l this week"));
        });
        let chart = Chart::new("Water").bars("Water", &plant.water).color(WATER);
        ui.add(chart.labels(&DAYS).unit(" ml").height(height));
    });
}

// ---- The pictures ----

/// Pixels of a picture from side to side.
const SIDE: usize = 540;

/// How to draw a plant: leaves that fan out of a pot.
#[derive(Clone, Copy)]
struct Portrait {
    leaves: usize,
    /// How far the leaves fan out to each side, in radians.
    fan: f32,
    length: f32,
    /// Half the width of a leaf.
    width: f32,
    /// How far the tips hang down.
    droop: f32,
    /// Part of the leaf that is only a stem.
    stem: f32,
    /// Cuts along the edge, and how deep they are.
    cuts: (f32, f32),
    flowers: bool,
    color: Color,
    pot: Color,
    sky: Color,
}

impl Portrait {
    const ALOE: Self = Self {
        leaves: 13,
        fan: 1.22,
        length: 350.0,
        width: 27.0,
        droop: -0.10,
        stem: 0.0,
        cuts: (0.0, 0.0),
        flowers: false,
        color: Color::hex(0x2E8F6B),
        pot: Color::hex(0xD9825B),
        sky: Color::hex(0x2C8466),
    };
    const MONSTERA: Self = Self {
        leaves: 8,
        fan: 0.95,
        length: 335.0,
        width: 66.0,
        droop: 0.16,
        stem: 0.46,
        cuts: (4.0, 0.42),
        color: Color::hex(0x1F7A4C),
        pot: Color::hex(0xEDE6D6),
        sky: Color::hex(0x3B7D74),
        ..Self::ALOE
    };
    const BASIL: Self = Self {
        leaves: 17,
        fan: 1.0,
        length: 300.0,
        width: 42.0,
        droop: 0.12,
        stem: 0.52,
        color: Color::hex(0x58A63C),
        pot: Color::hex(0x3E6F8E),
        sky: Color::hex(0x5C8C4E),
        ..Self::ALOE
    };
    const JASMINE: Self = Self {
        leaves: 15,
        fan: 1.25,
        length: 340.0,
        width: 24.0,
        droop: 0.22,
        stem: 0.4,
        flowers: true,
        color: Color::hex(0x3C8A55),
        pot: Color::hex(0xC9A24B),
        sky: Color::hex(0x4A7A8C),
        ..Self::ALOE
    };
    const FERN: Self = Self {
        leaves: 17,
        fan: 1.35,
        length: 370.0,
        width: 34.0,
        droop: 0.42,
        cuts: (15.0, 0.75),
        color: Color::hex(0x4C9B45),
        pot: Color::hex(0x9C5B4A),
        sky: Color::hex(0x2F7F72),
        ..Self::ALOE
    };

    /// The plant with nothing behind it.
    fn paint(&self) -> Vec<u8> {
        let mut canvas = Canvas(vec![[0.0; 4]; SIDE * SIDE]);
        let root = vec2(0.5 * SIDE as f32, 424.0);
        // The outer leaves lie behind the inner ones.
        let mut order: Vec<usize> = (0..self.leaves).collect();
        let side = |i: usize| 2.0 * i as f32 / (self.leaves - 1) as f32 - 1.0;
        order.sort_by(|a, b| side(*b).abs().total_cmp(&side(*a).abs()));
        for (n, i) in order.into_iter().enumerate() {
            let odd = (i as f32 * 2.4).sin();
            let length = self.length * (0.86 + 0.14 * odd) * (1.0 - 0.12 * side(i).abs());
            let shade = 0.72 + 0.28 * n as f32 / self.leaves as f32;
            let tip = self.leaf(&mut canvas, root, side(i) * self.fan, length, shade);
            if self.flowers && i % 2 == 0 {
                flower(&mut canvas, tip);
            }
        }
        self.pot(&mut canvas, root);
        canvas.0.iter().flatten().map(|v| (v * 255.0).round() as u8).collect()
    }

    /// Draws a leaf and returns where its tip is.
    fn leaf(&self, canvas: &mut Canvas, root: Vec2, angle: f32, length: f32, shade: f32) -> Vec2 {
        let along = vec2(angle.sin(), -angle.cos());
        let across = vec2(-along.y, along.x) * if angle < 0.0 { -1.0 } else { 1.0 };
        let hang = self.droop * length;
        let [r, g, b, _] = self.color.to_array();
        canvas.draw(|p| {
            let t = dot(p - root, along) / length;
            if !(0.0..1.0).contains(&t) {
                return None;
            }
            let off = dot(p - root, across) - hang * t * t;
            if off.abs() > self.width + 4.0 {
                return None;
            }
            let blade = ((t - self.stem) / (1.0 - self.stem)).max(0.0);
            // Leaves without a stem are widest near the pot, others in their first half.
            let form: f32 = if self.stem > 0.0 {
                (std::f32::consts::PI * blade.powf(0.72)).sin().max(0.0).powf(0.7)
            } else {
                (1.0 - blade.powf(1.7)) * (0.62 + 0.38 * (4.0 * blade).min(1.0))
            };
            let (count, deep): (f32, f32) = self.cuts;
            let cut = deep * (blade * count).fract().powi(2);
            let half = (self.width * form * (1.0 - cut)).max(3.0 * (1.0 - t));
            let rib = 0.18 * (1.0 - off.abs() / 2.5).max(0.0);
            let bright = shade * (0.82 + 0.3 * t + if off < 0.0 { 0.14 } else { 0.0 }) + rib;
            let warm = 0.16 * t * t;
            let color = [r * bright + warm, g * bright + 0.6 * warm, b * bright];
            Some((color, half - off.abs()))
        });
        root + along * length + across * hang
    }

    fn pot(&self, canvas: &mut Canvas, root: Vec2) {
        let [r, g, b, _] = self.pot.to_array();
        canvas.draw(|p| {
            let d = p - root;
            let rim = (84.0 - d.x.abs()).min(11.0 - (d.y - 3.0).abs());
            let body = (74.0 - 0.16 * d.y - d.x.abs()).min(d.y).min(100.0 - d.y);
            let light = 1.0 - 0.24 * (d.x / 84.0 + 0.2).max(0.0) - 0.16 * f32::from(rim < body);
            Some(([r * light, g * light, b * light], rim.max(body)))
        });
    }
}

fn dot(a: Vec2, b: Vec2) -> f32 {
    a.x * b.x + a.y * b.y
}

fn flower(canvas: &mut Canvas, at: Vec2) {
    canvas.draw(|p| {
        let d = p - at;
        if d.length() > 23.0 {
            return None;
        }
        let petals = 15.0 + 7.0 * (5.0 * d.y.atan2(d.x)).cos();
        let heart = d.length() < 5.0;
        let color = if heart { [0.98, 0.80, 0.30] } else { [1.0, 0.99, 0.95] };
        Some((color, petals - d.length()))
    });
}

/// Colors and opacity from 0 to 1, row by row.
struct Canvas(Vec<[f32; 4]>);

impl Canvas {
    /// Draws a shape over what is there. `shape` tells the color of a pixel, and how many pixels
    /// it lies inside of the edge.
    fn draw(&mut self, shape: impl Fn(Vec2) -> Option<([f32; 3], f32)>) {
        for (i, pixel) in self.0.iter_mut().enumerate() {
            let p = vec2((i % SIDE) as f32 + 0.5, (i / SIDE) as f32 + 0.5);
            let Some((color, inside)) = shape(p) else { continue };
            let cover = (inside + 0.5).clamp(0.0, 1.0);
            if cover > 0.0 {
                let opacity = cover + pixel[3] * (1.0 - cover);
                for (old, new) in pixel.iter_mut().zip(color) {
                    *old += (new.min(1.0) - *old) * cover / opacity;
                }
                pixel[3] = opacity;
            }
        }
    }
}

fn main() -> Result<(), Error> {
    let mut theme = Theme::default();
    theme.accent = ALOE;
    App::new("Greenhouse")
        .size(920.0, 680.0)
        .min_size(560.0, 420.0)
        .theme(theme)
        .run_program(Greenhouse::default())
}
