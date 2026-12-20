//! A timer for work without breaks. It floats over the tasks, or alone on the desktop.

use std::time::Duration;

use alovira::context::Command;
use alovira::prelude::*;

/// Length of a round in seconds.
const ROUND: f64 = 25.0 * 60.0;

/// The timer.
pub struct Focus {
    left: f64,
    running: bool,
    seen: f64,
}

impl Default for Focus {
    fn default() -> Self {
        Self { left: ROUND, running: false, seen: 0.0 }
    }
}

impl Focus {
    /// Lets the time pass, also while nothing of it is shown.
    pub fn tick(&mut self, ui: &mut Ui) {
        let now = ui.ctx.time();
        if self.running {
            self.left = (self.left - (now - self.seen)).max(0.0);
            if self.left == 0.0 {
                *self = Self::default();
                ui.toast_with(Icon::Clock, "Time for a break");
            } else {
                // Nothing changes before the next full second.
                let wait = self.left.fract().max(0.02);
                ui.ctx.request_repaint_after(Duration::from_secs_f64(wait));
            }
        }
        self.seen = now;
    }

    /// Shows the time and what controls it.
    pub fn ui(&mut self, ui: &mut Ui) {
        ui.spacing = 10.0;
        let left = self.left.ceil() as u32;
        ui.row(|ui| {
            ui.column(120.0, |ui| {
                ui.spacing = 0.0;
                let style = TextStyle::new(34.0).weight(Weight::Semibold);
                let ink = ui.surface.text();
                ui.text(&format!("{:02}:{:02}", left / 60, left % 60), &style, ink);
                ui.caption(if self.running { "Focus" } else { "Paused" });
            });
            ui.row_right(|ui| {
                ui.spacing = 8.0;
                let icon = if self.running { Icon::Pause } else { Icon::Play };
                if ui.add(Button::icon_only(icon).prominent()).clicked() {
                    self.running ^= true;
                }
                if ui.add(Button::icon_only(Icon::Refresh)).clicked() {
                    *self = Self { seen: self.seen, ..Self::default() };
                }
            });
        });
        ui.add(Progress::new("Time left", (self.left / ROUND) as f32));
    }
}

/// The timer alone on the desktop, as a small piece without a window around it.
pub fn on_the_desktop() -> Result<(), alovira::Error> {
    let mut focus = Focus::default();
    App::new("Focus").size(300.0, 210.0).position(-24.0, -64.0).floating().fixed_size().run(
        move |ui: &mut Ui| {
            let screen = ui.ctx.screen();
            ui.window_handle(screen);
            focus.tick(ui);
            let place = screen.shrink(20.0);
            ui.made_of(Finish::ACRYLIC, |ui| {
                Panel::new("focus", place).corners(26.0).padding(16.0).show(ui, |ui| {
                    ui.row(|ui| {
                        ui.strong("Focus");
                        ui.row_right(|ui| {
                            let close = Button::icon_only(Icon::Close).plain().small();
                            if ui.add(close).clicked() {
                                ui.ctx.command(Command::Close);
                            }
                        });
                    });
                    focus.ui(ui);
                });
            });
        },
    )
}
