//! A tea timer at the upper edge of the desktop. Clicks beside it go to what lies below.
//!
//! `cargo run --release -p alovira --example island`

use std::time::Duration;

use alovira::context::Command;
use alovira::prelude::*;

const LEAF: Color = Color::hex(0x5FD3A2);
const TEAS: [(&str, f64); 3] = [("Green", 120.0), ("Black", 240.0), ("Mint", 420.0)];

struct Tea {
    open: bool,
    kind: usize,
    left: f64,
    runs: bool,
    last: f64,
}

impl Default for Tea {
    fn default() -> Self {
        Self { open: false, kind: 1, left: TEAS[1].1, runs: true, last: 0.0 }
    }
}

impl Tea {
    fn clock(&self) -> String {
        let seconds = self.left.ceil() as u32;
        format!("{}:{:02}", seconds / 60, seconds % 60)
    }

    fn tick(&mut self, ui: &mut Ui) {
        let now = ui.ctx.time();
        if self.runs {
            self.left = (self.left - (now - self.last)).max(0.0);
            if self.left == 0.0 {
                (self.runs, self.open) = (false, true);
            }
            // The next frame is needed when another second begins.
            let wait = self.left.fract().max(0.02);
            ui.ctx.request_repaint_after(Duration::from_secs_f64(wait));
        }
        self.last = now;
    }

    fn compact(&self, ui: &mut Ui) {
        ui.row(|ui| {
            let place = ui.allocate(vec2(20.0, 20.0));
            ui.painter().icon(place.center(), 17.0, Icon::Leaf, LEAF);
            ui.strong(TEAS[self.kind].0);
            ui.row_right(|ui| ui.strong(self.clock()));
        });
    }

    fn expanded(&mut self, ui: &mut Ui) {
        ui.row(|ui| {
            let part = (self.left / TEAS[self.kind].1) as f32;
            ui.add(Gauge::new(self.clock(), part).diameter(84.0).tint(LEAF));
            ui.column(ui.available_width(), |ui| {
                ui.strong(if self.left > 0.0 {
                    "Your tea is drawing"
                } else {
                    "Your tea is ready"
                });
                let names = TEAS.map(|t| t.0);
                if ui.segmented(&mut self.kind, &names).changed() {
                    (self.left, self.runs) = (TEAS[self.kind].1, true);
                }
            });
        });
        ui.row_right(|ui| {
            if ui.button("Quit").clicked() {
                ui.ctx.command(Command::Close);
            }
            if ui.button("Start again").clicked() {
                (self.left, self.runs) = (TEAS[self.kind].1, true);
            }
            let icon = if self.runs { Icon::Pause } else { Icon::Play };
            if ui.enabled(self.left > 0.0, |ui| ui.icon_button(icon)).clicked() {
                self.runs = !self.runs;
            }
        });
    }
}

impl Program for Tea {
    fn ui(&mut self, ui: &mut Ui) {
        self.tick(ui);
        let mut open = self.open;
        let island = Island::new("Tea timer").compact(190.0, 38.0).expanded(380.0, 180.0);
        island.close_after(1.5).show(ui, &mut open, |ui, stage| match stage {
            Stage::Compact => self.compact(ui),
            Stage::Expanded => self.expanded(ui),
        });
        self.open = open;
    }
}

fn main() -> Result<(), Error> {
    App::new("Tea timer")
        .size(440.0, 240.0)
        .top_center(0.0)
        .floating()
        .fixed_size()
        .click_through_gaps()
        .run_program(Tea::default())
}
