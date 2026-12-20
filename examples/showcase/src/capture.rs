//! Pictures of every page, without a window.

use std::error::Error;
use std::fmt::Write as _;
use std::path::Path;

use alovira::input::Event;
use alovira::prelude::*;
use alovira::{AccessNode, Headless, Role};

use crate::shell::{PAGES, Showcase};

pub type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

pub const FRAME: f64 = 1.0 / 60.0;

/// The showcase without a window.
pub struct Studio<'a> {
    pub h: Headless,
    pub app: Showcase,
    pub folder: &'a Path,
}

impl<'a> Studio<'a> {
    pub fn new((width, height, scale): (u32, u32, f32), folder: &'a Path) -> Result<Self> {
        let h = Headless::new(width, height, scale)?;
        let mut s = Self { h, app: Showcase::default(), folder };
        s.app.setup(&mut s.h.ctx);
        s.h.ctx.set_accessibility(true);
        Ok(s)
    }

    pub fn frames(&mut self, n: usize) {
        for _ in 0..n {
            self.h.step(&mut self.app, FRAME, []);
        }
    }

    pub fn send(&mut self, events: impl IntoIterator<Item = Event>) {
        self.h.step(&mut self.app, FRAME, events);
    }

    /// Opens a page on a wallpaper and waits until it rests.
    pub fn open(&mut self, page: &str, wallpaper: usize) -> Result {
        let index = PAGES.iter().position(|p| p.1 == page).ok_or("no such page")?;
        (self.app.page, self.app.wallpaper) = (index, wallpaper);
        self.send([Event::PointerUp, Event::PointerLeft]);
        self.h.settle(&mut self.app, 2.5);
        Ok(())
    }

    /// Middle of the widget that screen readers know under a name.
    pub fn find(&self, name: &str) -> Result<Vec2> {
        Ok(self.place(name)?.center())
    }

    /// Place of the widget that screen readers know under a name.
    pub fn place(&self, name: &str) -> Result<Rect> {
        let screen = self.h.ctx.screen();
        let nodes = self.h.output.as_ref().and_then(|o| o.access.as_ref());
        let seen = |n: &&AccessNode| n.name == name && screen.contains(n.rect.center());
        // A text next to a button may have the same name.
        let node = nodes.and_then(|n| {
            let button = n.iter().rev().filter(seen).find(|n| n.role == Role::Button);
            button.or_else(|| n.iter().rev().find(seen))
        });
        Ok(node.ok_or_else(|| format!("no widget is called {name}"))?.rect)
    }

    fn rests(&mut self, what: &str) -> Result {
        if self.h.settle(&mut self.app, 3.0) {
            Ok(())
        } else {
            Err(format!("{what} keeps drawing").into())
        }
    }

    pub fn click(&mut self, at: Vec2) {
        self.send([Event::PointerMoved(at)]);
        self.send([Event::PointerDown]);
        self.send([Event::PointerUp]);
    }

    fn pull(&mut self, from: Vec2, to: Vec2) {
        self.send([Event::PointerMoved(from)]);
        self.send([Event::PointerDown]);
        self.frames(8);
        for i in 1..=16 {
            self.send([Event::PointerMoved(from.lerp(to, i as f32 / 16.0))]);
        }
    }

    fn save(&self, name: &str) -> Result {
        let p = self.h.picture();
        let path = self.folder.join(format!("{name}.png"));
        image::save_buffer(path, &p.rgba, p.width, p.height, image::ColorType::Rgba8)?;
        Ok(())
    }
}

/// Saves all pictures and a report in a folder.
pub fn run(folder: &Path) -> Result {
    std::fs::create_dir_all(folder)?;
    let mut s = Studio::new((1770, 1200, 1.5), folder)?;

    let mut report = format!("{}, 1180 x 800 points at 1.5\n", s.h.describe());
    for (page, wallpaper) in PAGES.iter().map(|p| p.1).zip([0, 1, 3, 2, 5, 0, 2, 0]) {
        for (look, name) in [(1, "light"), (2, "dark")] {
            s.app.appearance = look;
            s.open(page, wallpaper)?;
            s.save(&format!("{}-{name}", page.to_lowercase().replace(' ', "-")))?;
        }
        let rests = s.h.settle(&mut s.app, 3.0);
        let p = s.h.ctx.performance;
        writeln!(
            report,
            "{page:10} UI {:5.2} ms  encode {:5.2} ms  passes {:2}  glass {:2}  shapes {:4}  {}",
            p.ui_ms,
            p.encode_ms,
            p.passes,
            p.glass,
            p.shapes,
            if rests { "rests" } else { "KEEPS DRAWING" }
        )?;
    }
    s.app.appearance = 0;

    s.open("Music", 0)?;
    let album = s.find("Nine Evenings")?;
    s.click(album);
    s.frames(6);
    s.save("still-record-on-its-way")?;
    s.frames(60);
    s.save("still-record")?;
    // The time changes once a second, and nothing is drawn in between.
    s.rests("a playing song")?;

    s.open("Messages", 1)?;
    let field = s.find("Message")?;
    s.click(field);
    s.send([Event::Text("The map is on its way".into())]);
    s.send([Event::Key(alovira::input::Key::Enter)]);
    s.frames(50);
    s.save("still-answer")?;

    s.open("Weather", 3)?;
    let add = s.find("Add")?;
    s.click(add);
    s.frames(70);
    s.save("still-sheet")?;
    s.send([Event::Key(alovira::input::Key::Escape)]);

    s.open("Photos", 4)?;
    let share = s.find("Share")?;
    s.click(share);
    s.frames(7);
    s.save("still-split-opening")?;
    s.frames(60);
    s.save("still-split")?;
    let more = s.find("More")?;
    s.click(more);
    s.frames(60);
    s.save("still-menu")?;
    let delete = s.find("Delete")?;
    s.click(delete);
    s.frames(60);
    s.save("still-alert")?;
    let delete = s.find("Delete")?;
    s.click(delete);
    s.frames(50);
    s.save("still-toast")?;

    s.open("Tasks", 0)?;
    let (from, to) = (s.find("Choose a venue")?, s.find("Compare caterers")?);
    s.pull(from, to + vec2(0.0, 60.0));
    s.frames(20);
    s.save("still-drag")?;
    s.send([Event::PointerUp]);
    s.frames(90);
    let from = s.find("Call the printer")?;
    s.pull(from, from + vec2(6.0, 110.0));
    s.frames(20);
    s.save("still-reorder")?;

    s.open("Settings", 2)?;
    let color = s.find("Accent color")?;
    s.click(color);
    s.frames(60);
    s.save("still-color")?;
    s.send([Event::Key(alovira::input::Key::Escape)]);

    s.h.settle(&mut s.app, 1.0);
    let look = s.find("Look")?;
    s.click(look);
    s.frames(60);
    s.save("still-look")?;
    s.send([Event::Key(alovira::input::Key::Escape)]);

    s.open("Tasks", 0)?;
    let day = s.find("Day of the party")?;
    s.click(day);
    s.frames(60);
    s.save("still-calendar")?;
    s.send([Event::Key(alovira::input::Key::Escape)]);
    s.frames(60);
    let timer = s.find("Focus timer, 4")?;
    s.click(timer);
    s.frames(60);
    s.save("still-timer")?;
    s.send([Event::Key(alovira::input::Key::Escape)]);
    s.app.noting = true;
    s.frames(60);
    s.app.commands = true;
    s.frames(60);
    s.send([Event::Text("made".into())]);
    s.frames(30);
    s.save("still-commands")?;
    s.send([Event::Key(alovira::input::Key::Escape)]);

    for (name, finish) in Finish::ALL.iter().skip(1) {
        s.h.ctx.theme = s.h.ctx.theme.clone().made_of(*finish);
        for (look, dark) in [(1, "light"), (2, "dark")] {
            s.app.appearance = look;
            s.open("Settings", 2)?;
            s.save(&format!("made-of-{}-{dark}", name.to_lowercase()))?;
        }
    }
    s.app.appearance = 0;
    s.h.ctx.theme = s.h.ctx.theme.clone().made_of(Finish::GLASS);

    s.h.resize(1140, 900, 1.5);
    for page in PAGES.map(|p| p.1) {
        s.open(page, 0)?;
        s.save(&format!("small-{}", page.to_lowercase().replace(' ', "-")))?;
    }
    s.app.commands = true;
    s.frames(60);
    s.save("small-commands")?;

    std::fs::write(folder.join("report.txt"), &report)?;
    print!("{report}");
    Ok(())
}
