//! The weather, on glass over the wallpaper.

use alovira::paint::{Glass, Outline};
use alovira::prelude::*;

use crate::shell::over_wallpaper;

struct City {
    name: &'static str,
    sky: &'static str,
    icon: Icon,
    now: f32,
    low: f32,
    high: f32,
    humidity: f32,
    wind: f32,
    uv: f32,
}

const CITIES: [City; 5] = [
    City {
        name: "Chiang Mai",
        sky: "Sunny",
        icon: Icon::Sun,
        now: 24.0,
        low: 15.0,
        high: 29.0,
        humidity: 0.54,
        wind: 6.0,
        uv: 7.0,
    },
    City {
        name: "Bangkok",
        sky: "Partly cloudy",
        icon: Icon::Cloud,
        now: 31.0,
        low: 23.0,
        high: 33.0,
        humidity: 0.68,
        wind: 11.0,
        uv: 8.0,
    },
    City {
        name: "Copenhagen",
        sky: "Windy",
        icon: Icon::Leaf,
        now: 3.0,
        low: 0.0,
        high: 5.0,
        humidity: 0.86,
        wind: 38.0,
        uv: 0.0,
    },
    City {
        name: "Kyoto",
        sky: "Clear night",
        icon: Icon::Moon,
        now: 6.0,
        low: 1.0,
        high: 11.0,
        humidity: 0.61,
        wind: 8.0,
        uv: 2.0,
    },
    City {
        name: "Lima",
        sky: "Thunderstorms",
        icon: Icon::Bolt,
        now: 21.0,
        low: 18.0,
        high: 25.0,
        humidity: 0.79,
        wind: 16.0,
        uv: 10.0,
    },
];
const DAYS: [&str; 7] =
    ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

/// The app.
pub struct Weather {
    city: usize,
    unit: usize,
    saved: Vec<usize>,
    adding: bool,
    search: String,
}

impl Default for Weather {
    fn default() -> Self {
        Self { city: 0, unit: 0, saved: vec![0, 1, 2], adding: false, search: String::new() }
    }
}

impl Weather {
    fn degrees(&self, celsius: f32) -> String {
        let v = if self.unit == 0 { celsius } else { celsius * 1.8 + 32.0 };
        format!("{v:.0}°")
    }

    /// Shows the app.
    pub fn ui(&mut self, ui: &mut Ui) {
        let city = &CITIES[self.city];
        over_wallpaper(ui, |ui| {
            self.choose_city(ui);
            let material = ui.ctx.theme.thick;
            ui.glass_card(material, |ui| self.today(ui, city));
            ui.glass_card(material, |ui| {
                ui.caption("NEXT 24 HOURS");
                let hours = Scroll::horizontal().id("hours").height(92.0).fade_sides(26.0, 26.0);
                hours.show(ui, |ui| {
                    ui.spacing = 6.0;
                    for hour in 0..24 {
                        self.hour(ui, city, hour);
                    }
                });
            });
            let wide = ui.available_width() > 760.0;
            ui.grid(if wide { 2 } else { 1 }, 14.0, |ui, side| {
                ui.spacing = 14.0;
                if side == 0 {
                    ui.glass_card(material, |ui| self.week(ui, city));
                }
                if side == 1 || !wide {
                    ui.glass_card(material, |ui| right_now(ui, city));
                    ui.glass_card(material, air_quality);
                }
            });
        });
        self.add_city(ui);
    }

    /// The cities that are saved, and the unit.
    fn choose_city(&mut self, ui: &mut Ui) {
        ui.row(|ui| {
            ui.list(
                "cities",
                &self.saved,
                |i| **i,
                |ui, i| {
                    let b = Button::new(CITIES[*i].name).selected(*i == self.city);
                    if ui.add(b).clicked() {
                        self.city = *i;
                    }
                },
            );
            let add = ui.add(Button::icon_only(Icon::Plus)).tooltip(ui, "Add a city");
            self.adding |= add.clicked();
            ui.row_right(|ui| self.choose_unit(ui));
        });
    }

    /// Lies on glass of its own, which is light or dark like the wallpaper behind it.
    fn choose_unit(&mut self, ui: &mut Ui) {
        let id = ui.name("unit");
        let size = vec2(108.0, ui.ctx.theme.control_height);
        let place = ui.allocate(size);
        let corners = ui.ctx.theme.pill(size);
        let glass = Glass::new(Outline::new(place, corners), ui.ctx.theme.regular);
        let surface = ui.glass(id, glass, true);
        ui.at(id, place.shrink(1.0), |ui| {
            ui.surface = surface;
            let units = Segmented::new(&mut self.unit, &["°C", "°F"]).width(size.x - 2.0);
            ui.add(units.track(Color::TRANSPARENT));
        });
    }

    fn today(&self, ui: &mut Ui, city: &City) {
        ui.row(|ui| {
            ui.spacing = 22.0;
            let icon = ui.allocate(Vec2::splat(84.0));
            let tint = ui.surface.text();
            ui.painter().icon(icon.center(), 76.0, city.icon, tint);
            ui.column(200.0, |ui| {
                ui.spacing = 0.0;
                ui.strong(city.name);
                let style = TextStyle::new(64.0).weight(Weight::Semibold);
                let now = self.degrees(city.now);
                ui.text(&now, &style, tint);
                ui.secondary(city.sky);
            });
            ui.row_right(|ui| {
                let (low, high) = (self.degrees(city.low), self.degrees(city.high));
                ui.secondary(format!("{low} to {high}"));
            });
        });
    }

    fn hour(&self, ui: &mut Ui, city: &City, hour: usize) {
        let phase = (hour as f32 - 8.0) / 24.0 * std::f32::consts::TAU;
        let t = city.low + (city.high - city.low) * (0.5 + 0.5 * phase.sin());
        let r = ui.allocate(vec2(54.0, 84.0));
        let name = if hour == 0 { "Now".into() } else { format!("{hour:02}") };
        let caption = ui.ctx.theme.caption();
        let body = ui.ctx.theme.body().weight(Weight::Semibold);
        let (top, bottom) = (ui.layout_text(&name, &caption, None), self.degrees(t));
        let bottom = ui.layout_text(&bottom, &body, None);
        let (ink, soft) = (ui.surface.text(), ui.surface.secondary());
        let icon = if (7..19).contains(&hour) { city.icon } else { Icon::Moon };
        let row =
            |y: f32| Rect::from_center_size(vec2(r.center().x, r.min.y + y), vec2(54.0, 20.0));
        let mut painter = ui.painter();
        painter.text_centered(row(11.0), &top, soft, 1.0);
        painter.icon(row(40.0).center(), 22.0, icon, ink);
        painter.text_centered(row(70.0), &bottom, ink, 1.0);
    }

    fn week(&self, ui: &mut Ui, city: &City) {
        ui.caption("THIS WEEK");
        ui.spacing = 2.0;
        let (least, most) = (city.low - 4.0, city.high + 4.0);
        for (i, day) in DAYS.iter().enumerate() {
            let wave = (i as f32 * 1.7).sin() * 3.0;
            let (low, high) = (city.low + wave, city.high + wave * 0.8);
            let r = ui.allocate(vec2(ui.available_width(), 32.0));
            let style = ui.ctx.theme.body();
            let (ink, soft) = (ui.surface.text(), ui.surface.secondary());
            let name = ui.layout_text(day, &style, None);
            let low_text = ui.layout_text(&self.degrees(low), &style, None);
            let high_text = ui.layout_text(&self.degrees(high), &style, None);
            let y = r.center().y;
            let track = ui.surface.fill();
            let (from, to) = (r.min.x + 138.0, (r.max.x - 40.0).max(r.min.x + 150.0));
            let x = |t: f32| from + (to - from) * (t - least) / (most - least);
            let bar = |a: f32, b: f32| rect(a, y - 3.0, b - a, 6.0);
            let mut painter = ui.painter();
            painter.text(vec2(r.min.x, y - name.size.y * 0.5), &name, ink);
            painter.text(vec2(from - 8.0 - low_text.size.x, y - 8.0), &low_text, soft);
            painter.fill(bar(from, to), Corners::Capsule, track);
            let warm = Paint::horizontal(Color::TEAL, Color::ORANGE);
            painter.fill(bar(x(low), x(high)), Corners::Capsule, warm);
            painter.text(vec2(r.max.x - high_text.size.x, y - 8.0), &high_text, ink);
        }
    }

    fn add_city(&mut self, ui: &mut Ui) {
        let mut adding = self.adding;
        ui.sheet("add city", &mut adding, (440.0, 360.0), |ui| {
            ui.subheading("Add a City");
            ui.search_field("Search", &mut self.search);
            let wanted = self.search.to_lowercase();
            for (i, c) in CITIES.iter().enumerate() {
                if !c.name.to_lowercase().contains(&wanted) {
                    continue;
                }
                let mut on = self.saved.contains(&i);
                if ui.checkbox(c.name, &mut on).changed() {
                    self.saved.retain(|s| *s != i);
                    if on {
                        self.saved.push(i);
                        self.city = i;
                    }
                }
            }
        });
        self.adding = adding;
    }
}

fn dial(ui: &mut Ui, name: &str, value: &str, part: f32, color: Color) {
    ui.column(84.0, |ui| {
        ui.align = Align::Center;
        ui.add(Gauge::new(value, part).diameter(84.0).tint(color));
        ui.caption(name);
    });
}

fn air_quality(ui: &mut Ui) {
    ui.caption("AIR QUALITY");
    ui.strong("Good");
    ui.add(Progress::new("Air quality", 0.28).tint(Color::GREEN));
    ui.secondary("A good day to open the windows.");
}

fn right_now(ui: &mut Ui, city: &City) {
    ui.caption("RIGHT NOW");
    ui.space(4.0);
    ui.row(|ui| {
        ui.spacing = 18.0;
        let percent = format!("{:.0}%", city.humidity * 100.0);
        dial(ui, "Humidity", &percent, city.humidity, Color::TEAL);
        let wind = format!("{:.0} km/h", city.wind);
        dial(ui, "Wind", &wind, city.wind / 60.0, Color::GREEN);
        dial(ui, "UV", &format!("{:.0}", city.uv), city.uv / 11.0, Color::ORANGE);
    });
}
