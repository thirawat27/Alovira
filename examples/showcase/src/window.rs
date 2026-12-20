//! A window that minimizes itself, for `.github/window.py`, which watches it and brings it back.

use std::time::{Duration, Instant};

use alovira::App;
use alovira::context::Command;
use alovira::prelude::*;

/// Title that the window is found by.
const TITLE: &str = "Alovira window check";
/// How long the window is open before it goes away, and again after it is back.
const OPEN: Duration = Duration::from_secs(2);
/// Without a frame for this long, the window was away.
const AWAY: Duration = Duration::from_secs(1);

struct Check {
    /// When the window opened or came back.
    since: Instant,
    last: Instant,
    minimized: bool,
    back: bool,
}

impl Program for Check {
    fn ui(&mut self, ui: &mut Ui) {
        let now = Instant::now();
        if self.minimized && !self.back && now - self.last > AWAY {
            println!("back");
            (self.back, self.since) = (true, now);
        }
        self.last = now;
        // Something always moves, so a window that can be seen never rests.
        ui.heading("Alovira");
        ui.progress((now - self.since).as_secs_f32() / OPEN.as_secs_f32());
        ui.ctx.request_repaint();

        // Slow graphics cards are not ready with the first frames.
        if now - self.since < OPEN || ui.ctx.frame() < 10 {
            return;
        }
        if self.back {
            ui.ctx.command(Command::Close);
        } else if !self.minimized {
            let p = ui.ctx.performance;
            println!("minimizes after {} frames with {} passes", ui.ctx.frame(), p.passes);
            self.minimized = true;
            ui.ctx.command(Command::Minimize);
        }
    }
}

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let now = Instant::now();
    let check = Check { since: now, last: now, minimized: false, back: false };
    App::new(TITLE).size(600.0, 400.0).run_program(check)?;
    println!("closed");
    Ok(())
}
