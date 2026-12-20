//! A small app for plants: split view, rows to swipe, charts, a popover and a time picker.
//!
//! `cargo run --release -p alovira --example greenhouse`

use alovira::prelude::*;

const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const ALOE: Color = Color::hex(0x0F9A6C);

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
    loved: bool,
}

impl Plant {
    fn new(name: &'static str, place: &'static str, hour: u8, seed: f32) -> Self {
        let wave = |from: f32, by: f32, speed: f32| {
            std::array::from_fn(|i| (from + by * (i as f32 * speed + seed).sin()).round())
        };
        Self {
            name,
            place,
            moisture: wave(46.0, 17.0, 0.9),
            light: wave(64.0, 14.0, 1.4),
            water: wave(140.0, 70.0, 2.1),
            watering: Time::new(hour, 30).unwrap_or_default(),
            remind: true,
            loved: false,
        }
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
                Plant::new("Aloe vera", "Kitchen window", 7, 0.4),
                Plant::new("Monstera", "Living room", 8, 1.9),
                Plant::new("Basil", "Balcony", 18, 3.2),
                Plant::new("Jasmine", "Balcony", 17, 4.4),
                Plant::new("Fern", "Bathroom", 9, 5.3),
            ],
            selected: 0,
            side: 270.0,
            show_side: true,
            view: 0,
        }
    }
}

impl Program for Greenhouse {
    fn ui(&mut self, ui: &mut Ui) {
        let Self { plants, selected, side, show_side, view } = self;
        let mut toggled = false;
        Split::new("main", side).range(220.0..=380.0).open(show_side).show(ui, |ui, pane| {
            ui.padded(20.0, |ui| match pane {
                Pane::First => list(ui, plants, selected),
                Pane::Second => match plants.get_mut(*selected) {
                    Some(plant) => ui.scroll(|ui| details(ui, plant, view, &mut toggled)),
                    None => _ = ui.secondary("No plants are left"),
                },
            });
        });
        *show_side ^= toggled;
    }
}

fn list(ui: &mut Ui, plants: &mut Vec<Plant>, selected: &mut usize) {
    ui.heading("Greenhouse");
    ui.caption("Pull a row to the left");
    let mut gone = None;
    ui.scroll(|ui| {
        for (i, plant) in plants.iter_mut().enumerate() {
            let love = if plant.loved { "Unlike" } else { "Like" };
            let row = Swipe::new(plant.name).action(Icon::Heart, love, Color::PINK).action(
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
                Some(0) => plant.loved = !plant.loved,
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

/// One plant of the list, with its moisture as a small line.
fn entry(ui: &mut Ui, plant: &Plant, selected: bool) -> Response {
    let id = ui.name(("entry", plant.name));
    let r = ui.allocate_response(id, vec2(ui.available_width(), 58.0), Sense::Click);
    if selected || r.hovered() {
        let color = if selected { ALOE.alpha(0.18) } else { ui.surface.fill() };
        ui.painter().fill(r.rect, Corners::Smooth(14.0), color);
    }
    ui.at(id.with("content"), r.rect.inset(Insets::symmetric(12.0, 9.0)), |ui| {
        ui.row(|ui| {
            ui.column(ui.available_width() - 72.0, |ui| {
                ui.spacing = 2.0;
                ui.strong(plant.name);
                ui.caption(plant.place);
            });
            ui.column(60.0, |ui| {
                let line = Chart::new("Moisture").line("Moisture", &plant.moisture).color(ALOE);
                ui.add(line.plain().height(38.0));
            });
        });
    });
    r
}

fn details(ui: &mut Ui, plant: &mut Plant, view: &mut usize, toggled: &mut bool) {
    ui.row(|ui| {
        *toggled = ui.icon_button(Icon::Leaf).tooltip(ui, "Show or hide the list").clicked();
        ui.column(ui.available_width() - 76.0, |ui| {
            ui.spacing = 2.0;
            ui.heading(plant.name);
            ui.caption(plant.place);
        });
        ui.row_right(|ui| {
            let care = ui.button("Care");
            care.popover(ui, 250.0, |ui| {
                ui.strong("Every day");
                ui.setting("Water at", |ui| {
                    TimePicker::new("Water at", &mut plant.watering).step(5).show(ui);
                });
                ui.toggle("Remind me", &mut plant.remind);
                if ui.prominent_button("Done").clicked() {
                    ui.close_popover();
                }
            });
        });
    });
    ui.space(6.0);
    ui.section("This week", |ui| {
        ui.segmented(view, &["Lines", "Area"]);
        let chart = Chart::new("This week").labels(&DAYS).unit("%").height(220.0);
        ui.add(match view {
            0 => chart.line("Moisture", &plant.moisture).line("Light", &plant.light),
            _ => chart.area("Moisture", &plant.moisture),
        });
    });
    ui.section("Water", |ui| {
        ui.add(Chart::new("Water").bars("Water", &plant.water).labels(&DAYS).unit(" ml"));
    });
}

fn main() -> Result<(), Error> {
    let theme = Theme { accent: ALOE, ..Theme::default() };
    App::new("Greenhouse")
        .size(920.0, 680.0)
        .min_size(560.0, 420.0)
        .theme(theme)
        .run_program(Greenhouse::default())
}
