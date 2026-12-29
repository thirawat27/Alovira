//! A window that uses itself, for `.github/window.py`, which watches it.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use alovira::context::{Command, Performance};
use alovira::input::Key;
use alovira::prelude::*;
use alovira::{App, Context, MenuBar};

/// Title that the window is found by.
const TITLE: &str = "Alovira window check";
/// How long the window is open before it goes away, and again after it is back.
const OPEN: Duration = Duration::from_secs(2);
/// Without a frame for this long, the window was away.
const AWAY: Duration = Duration::from_secs(1);
/// Name of a second window, which has to draw on the same graphics card and to come back with it.
const SECOND: &str = "second";
/// Slow graphics cards are not ready with the first frames.
const FRAMES: u64 = 10;
/// How much else the window does under X11.
const STEPS: usize = 5;
/// More frames than this in a second are not held back by anything.
const MOST_HIDDEN: f64 = 200.0;
/// How the window was the last time, as `App::remember` keeps it. It has to end like that too.
const KEPT: &str = "600 400 maximized 200 100";

struct Check {
    /// How often the graphics card is still going to be lost.
    losses: u32,
    /// Whether to minimize the window.
    minimizes: bool,
    /// What else the window does, and whether it has to be maximized before that. A hidden one may
    /// have any size.
    steps: VecDeque<(Option<bool>, Command)>,
    /// The frame with which it was hidden, and when that was.
    hidden: Option<(u64, Instant)>,
    image: Option<ImageId>,
    /// When the window opened or came back.
    since: Instant,
    last: Instant,
    minimized: bool,
    back: bool,
    closes: bool,
    /// The user has to quit, which the first time only asks. On macOS the menu does that.
    quits: bool,
    refused: bool,
    /// How many losses the second window has seen, and its frames since the last one.
    second: (u32, u64),
    /// The second window is done.
    second_closed: bool,
}

impl Program for Check {
    fn setup(&mut self, ctx: &mut Context) {
        self.image = Some(ctx.new_image());
        self.paint(ctx);
    }

    fn images_lost(&mut self, ctx: &mut Context) {
        println!("card is back");
        self.losses = self.losses.saturating_sub(1);
        self.since = Instant::now();
        // What is measured from now on comes from the new card.
        ctx.performance = Performance::default();
        self.paint(ctx);
    }

    fn close_requested(&mut self, _: &mut Context) -> bool {
        if self.quits && !self.refused {
            println!("refuses to quit");
            self.refused = true;
            return false;
        }
        if self.quits {
            println!("quits");
        }
        true
    }

    fn ui(&mut self, ui: &mut Ui) {
        if ui.ctx.window() == SECOND {
            return self.second(ui);
        }
        if ui.ctx.frame() == 1 {
            let title = format!("{TITLE}, {SECOND}");
            ui.ctx.open_window(NewWindow::new(SECOND).title(title).size(300.0, 200.0));
        }
        // Only macOS has another place for the menus.
        assert_eq!(ui.area().min.y > 0.0, !cfg!(target_os = "macos"), "the bar of the menus");
        if ui.ctx.menu_item_clicked("ping") {
            println!("an item of the menu");
        }
        // `window.py` holds it down before the window comes back, so it was meant for another one.
        assert!(!ui.ctx.input.key(Key::Backspace), "a key from before the window had the focus");
        let now = Instant::now();
        if self.minimized && !self.back && now - self.last > AWAY {
            println!("back");
            (self.back, self.since) = (true, now);
        }
        self.last = now;
        // Something always moves, so a window that can be seen never rests.
        ui.heading("Alovira");
        ui.progress((now - self.since).as_secs_f32() / OPEN.as_secs_f32());
        if let Some(image) = self.image {
            ui.image(image, vec2(64.0, 64.0), 8.0);
        }
        ui.ctx.request_repaint();

        // macOS may still ask for a frame after the window was closed.
        if self.closes
            || self.quits
            || !self.second_closed
            || self.losses > 0
            || now - self.since < OPEN
            || ui.ctx.frame() < FRAMES
        {
            return;
        }
        // The first step comes before the window is minimized, and the others after it is back.
        if (self.back || !self.minimized && self.steps.len() == STEPS)
            && let Some((maximized, step)) = self.steps.pop_front()
        {
            let size = ui.ctx.screen().size();
            let right = maximized.is_none_or(|m| m == (size.x > 700.0));
            assert!(right, "{size:?} before {step:?}");
            let frame = ui.ctx.frame();
            if let Some((from, since)) = self.hidden.take() {
                let rate = (frame - from) as f64 / (now - since).as_secs_f64();
                assert!(rate < MOST_HIDDEN, "{rate:.0} frames in a second that nobody sees");
            }
            self.hidden = matches!(step, Command::HideWindow).then_some((frame, now));
            self.since = now;
            return ui.ctx.command(step);
        }
        let passes = ui.ctx.performance.passes;
        if (self.back || !self.minimizes) && cfg!(target_os = "macos") {
            println!("waits to be quit with {passes} passes");
            self.quits = true;
        } else if self.back || !self.minimizes {
            println!("closes with {passes} passes");
            self.closes = true;
            ui.ctx.command(Command::Close);
        } else if !self.minimized {
            println!("minimizes after {} frames with {passes} passes", ui.ctx.frame());
            self.minimized = true;
            ui.ctx.command(Command::Minimize);
        }
    }
}

impl Check {
    fn second(&mut self, ui: &mut Ui) {
        if self.second.0 != self.losses {
            self.second = (self.losses, 0);
            ui.ctx.performance = Performance::default();
        }
        self.second.1 += 1;
        ui.progress((self.second.1 % 60) as f32 / 60.0);
        if let Some(image) = self.image {
            ui.image(image, vec2(64.0, 64.0), 8.0);
        }
        ui.ctx.request_repaint();
        let passes = ui.ctx.performance.passes;
        if self.losses == 0 && self.second.1 >= FRAMES && passes > 0 && !self.second_closed {
            println!("the second window closes with {passes} passes");
            self.second_closed = true;
            ui.ctx.command(Command::Close);
        }
    }

    fn paint(&self, ctx: &mut Context) {
        if let Some(image) = self.image {
            ctx.update_image(image, 1, 1, vec![15, 154, 108, 255]);
        }
    }
}

/// Tells the size in points and the scale of a window each time they changed and then stay, for
/// `window.py --scale`. The window closes after `times`.
pub fn run_on_scales(times: usize) -> Result<(), Box<dyn std::error::Error>> {
    let (mut last, mut since, mut told, mut is_told) = (String::new(), Instant::now(), 0, false);
    App::new(TITLE).size(400.0, 300.0).run(move |ui| {
        let (size, scale) = (ui.ctx.screen().size(), ui.ctx.pixels_per_point());
        let now = format!("{:.0} x {:.0} at {scale}", size.x, size.y);
        if now != last {
            (last, since, is_told) = (now, Instant::now(), false);
        } else if !is_told && since.elapsed() > AWAY {
            println!("{last}");
            (told, is_told) = (told + 1, true);
            if told == times {
                ui.ctx.command(Command::Close);
            }
        }
        ui.ctx.request_repaint();
    })?;
    println!("closed");
    Ok(())
}

/// `losses` is how often the graphics card is lost.
pub fn run(losses: u32, minimizes: bool) -> Result<(), Box<dyn std::error::Error>> {
    let now = Instant::now();
    // Window managers of X11 forget what was asked of a window before it appeared. Under Wayland,
    // where the window stays, no program knows its place.
    let on_x11 = cfg!(target_os = "linux") && minimizes;
    let steps: [_; STEPS] = [
        (Some(true), Command::ToggleMaximized),
        (Some(false), Command::ToggleMaximized),
        (Some(true), Command::HideWindow),
        (None, Command::ShowWindow),
        (Some(true), Command::KeepOnTop(false)),
    ];
    let check = Check {
        losses,
        minimizes,
        steps: steps.into_iter().filter(|_| on_x11).collect(),
        hidden: None,
        image: None,
        since: now,
        last: now,
        minimized: false,
        back: false,
        closes: false,
        quits: false,
        refused: false,
        second: (losses, 0),
        second_closed: false,
    };
    let menus = MenuBar::new("Check").item("ping", "Ping & Pong").shortcut('p');
    let mut app = App::new(TITLE).size(600.0, 400.0).menu_bar(menus);
    let file = std::env::temp_dir().join(format!("alovira-window-{}.txt", std::process::id()));
    if on_x11 {
        std::fs::write(&file, KEPT)?;
        app = app.remember(&file);
    }
    app.run_program(check)?;
    if on_x11 {
        let kept = std::fs::read_to_string(&file)?;
        std::fs::remove_file(&file)?;
        // The size is whole pixels, which is not a whole number of points on every screen.
        let round = |word: &str| word.parse().map_or(word.into(), |n: f32| n.round().to_string());
        let kept: Vec<String> = kept.split_whitespace().map(round).collect();
        assert_eq!(kept.join(" "), KEPT, "where the window was in the end");
    }
    println!("closed");
    Ok(())
}
