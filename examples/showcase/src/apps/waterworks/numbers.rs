//! What is measured, on tiles that the user arranges.

use alovira::prelude::*;

const HOURS: usize = 240;

/// The measurements and the places of the tiles.
pub struct Numbers {
    tiles: Vec<Tile>,
    /// Liters in a second.
    flow: Vec<f32>,
    labels: Vec<String>,
    levels: Vec<Candle>,
    /// How hard the water is.
    samples: Vec<f32>,
    /// Pressure and power of two pumps.
    pumps: [Vec<(f32, f32)>; 2],
}

/// Numbers that look measured and are the same every time.
struct Dice(u32);

impl Dice {
    /// From -1 to 1, mostly near 0.
    fn throw(&mut self) -> f32 {
        let mut one = || {
            self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (self.0 >> 16) as f32 / 65_535.0
        };
        (one() + one() + one()) / 1.5 - 1.0
    }
}

impl Default for Numbers {
    fn default() -> Self {
        let mut dice = Dice(7);
        let flow = (0..HOURS).map(|h| {
            let day = (h as f32 / 24.0 * std::f32::consts::TAU - 1.9).sin();
            62.0 + 21.0 * day + 6.0 * dice.throw()
        });
        let flow = flow.collect();
        let labels = (0..HOURS).map(|h| format!("Day {}, {:02}:00", h / 24 + 1, h % 24)).collect();
        let mut level = 3.1;
        let levels = (0..34).map(|_| {
            let open: f32 = level;
            level = (level + 0.32 * dice.throw()).clamp(2.0, 4.4);
            let (high, low) = (0.18 * dice.throw().abs(), 0.18 * dice.throw().abs());
            Candle::new(open, open.max(level) + high, open.min(level) - low, level)
        });
        let levels = levels.collect();
        let mut pump = |power: f32| {
            let points = (0..70).map(|_| {
                let pressure = 5.0 + 2.6 * dice.throw();
                (pressure, power * pressure + 3.4 * dice.throw())
            });
            points.collect()
        };
        let pumps = [pump(4.1), pump(5.6)];
        let samples = (0..420).map(|_| 13.0 + 6.0 * dice.throw()).collect();
        let tiles = vec![
            Tile::new("Water to the town", 8, 3).at(0, 0),
            Tile::new("Today", 4, 3).at(8, 0),
            Tile::new("Level of the lake", 5, 3).at(0, 3),
            Tile::new("Hardness", 3, 3).at(5, 3),
            Tile::new("Pressure and power", 4, 3).at(8, 3),
        ];
        Self { tiles, flow, labels, levels, samples, pumps }
    }
}

impl Numbers {
    pub(super) fn ui(&mut self, ui: &mut Ui) {
        let Self { tiles, flow, labels, levels, samples, pumps } = self;
        ui.heading("Numbers");
        ui.secondary(
            "Pull a tile by its upper edge, and by its corner. The wheel zooms with Ctrl.",
        );
        Scroll::vertical().fade(8.0, 20.0).show(ui, |ui| {
            let board = Dashboard::new("Numbers").row_height(78.0).least(52.0);
            board.show(ui, tiles, |ui, tile| {
                ui.strong(tile.name.as_str());
                let height = ui.available_height();
                match tile.name.as_str() {
                    "Water to the town" => {
                        let names: Vec<&str> = labels.iter().map(String::as_str).collect();
                        let chart = Chart::new("Water to the town").area("Flow", flow);
                        ui.add(chart.labels(&names).unit(" l/s").height(height).zooms());
                    }
                    "Today" => {
                        ui.facts(&[
                            ("Pumped", "5,310 m³"),
                            ("Lost", "2.1%"),
                            ("Rain", "4 mm"),
                            ("Pumps on", "3 of 5"),
                        ]);
                    }
                    "Level of the lake" => {
                        let chart = Chart::new("Level of the lake").candles("Level", levels);
                        ui.add(chart.unit(" m").decimals(1).height(height));
                    }
                    "Hardness" => {
                        let hard = Histogram::new("Hardness", samples).steps(14).unit(" °dH");
                        ui.add(hard.height(height));
                    }
                    _ => {
                        let cloud = Scatter::new("Pressure and power").points("Old", &pumps[1]);
                        let cloud = cloud.points("New", &pumps[0]).units(" bar", " kW");
                        ui.add(cloud.height(height));
                    }
                }
            });
            ui.space(30.0);
        });
    }
}
