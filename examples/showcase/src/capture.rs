//! Pictures of every page, without a window.

use std::error::Error;
use std::fmt::Write as _;
use std::path::Path;

use alovira::input::{Event, Key};
use alovira::prelude::*;
use alovira::{AccessNode, Headless, Role};

use crate::apps::club::Club;
use crate::apps::files;
use crate::apps::nursery::Nursery;
use crate::apps::photos::Photos;
use crate::shell::{PAGES, Showcase};

pub type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

pub const FRAME: f64 = 1.0 / 60.0;

/// Every page, with the wallpaper that it is shown on.
pub fn pages() -> impl Iterator<Item = (&'static str, usize)> {
    PAGES.iter().map(|p| p.1).zip([0, 1, 3, 2, 5, 0, 4, 1, 2, 0])
}

/// Name of a file for a page.
fn file_name(page: &str) -> String {
    page.to_lowercase().replace(' ', "-")
}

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

    /// Clicks the widget with this name.
    pub fn click_on(&mut self, name: &str) -> Result {
        let at = self.find(name)?;
        self.click(at);
        Ok(())
    }

    pub fn key(&mut self, key: Key) {
        self.send([Event::Key(key)]);
    }

    fn pull(&mut self, from: Vec2, to: Vec2) {
        self.send([Event::PointerMoved(from)]);
        self.send([Event::PointerDown]);
        self.frames(8);
        for i in 1..=16 {
            self.send([Event::PointerMoved(from.lerp(to, i as f32 / 16.0))]);
        }
    }

    /// Goes on for some frames and saves a picture.
    fn save_after(&mut self, frames: usize, name: &str) -> Result {
        self.frames(frames);
        self.save(name)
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
    let report = every_page(&mut s)?;
    music_and_messages(&mut s)?;
    icons(&mut s)?;
    weather_and_photos(&mut s)?;
    moving_tasks(&mut s)?;
    popups(&mut s)?;
    nursery(&mut s)?;
    club(&mut s)?;
    more_contrast(&mut s)?;
    every_finish(&mut s)?;
    own_theme(&mut s)?;
    small_window(&mut s)?;
    std::fs::write(folder.join("report.txt"), &report)?;
    print!("{report}");
    Ok(())
}

/// Every page in light and dark. Returns what each one cost.
fn every_page(s: &mut Studio<'_>) -> Result<String> {
    let mut report = format!("{}, 1180 x 800 points at 1.5\n", s.h.describe());
    for (page, wallpaper) in pages() {
        for (look, name) in [(1, "light"), (2, "dark")] {
            s.app.appearance = look;
            s.open(page, wallpaper)?;
            s.save(&format!("{}-{name}", file_name(page)))?;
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
    Ok(report)
}

fn music_and_messages(s: &mut Studio<'_>) -> Result {
    s.open("Music", 0)?;
    s.click_on("Nine Evenings")?;
    s.save_after(6, "still-record-on-its-way")?;
    s.save_after(60, "still-record")?;
    // The time changes once a second, and nothing is drawn in between.
    s.rests("a playing song")?;
    // The first two records on the shelf wait for their turn.
    for name in ["Monsoon Radio", "Umbrella Street"] {
        let cover = s.place(name)?;
        s.click(vec2(cover.max.x - 23.0, cover.min.y + 23.0));
        s.frames(8);
    }
    s.save("still-queue-opening")?;
    s.save_after(60, "still-queue")?;
    s.rests("a queue")?;

    s.open("Messages", 1)?;
    s.click_on("Message")?;
    s.send([Event::Text("The map is on its way".into())]);
    s.key(Key::Enter);
    s.save_after(8, "still-sending")?;
    s.save_after(50, "still-answer")
}

fn icons(s: &mut Studio<'_>) -> Result {
    s.app.files.view = files::ICONS;
    for (look, name) in [(1, "light"), (2, "dark")] {
        s.app.appearance = look;
        s.open("Files", 5)?;
        s.save(&format!("still-icons-{name}"))?;
    }
    s.click_on("Search icons")?;
    s.send([Event::Text("document".into())]);
    s.save_after(60, "still-icons-found")?;
    s.send([Event::Text(" nowhere".into())]);
    s.save_after(60, "still-icons-none")?;
    s.app.files = Default::default();
    s.app.files.view = files::LOG;
    for (look, name) in [(1, "light"), (2, "dark")] {
        s.app.appearance = look;
        s.open("Files", 5)?;
        s.save(&format!("still-log-{name}"))?;
    }
    s.click_on("Battery at 20 %")?;
    s.save_after(30, "still-log-open")?;
    s.click_on("Live")?;
    s.save_after(50, "still-log-live")?;
    let middle = vec2(590.0, 400.0);
    s.send([Event::PointerMoved(middle), Event::Scroll(vec2(0.0, 5000.0))]);
    s.save_after(100, "still-log-up")?;
    s.click_on("Live")?;
    s.rests("a log")?;
    s.app.files = Default::default();
    s.app.appearance = 0;
    Ok(())
}

fn weather_and_photos(s: &mut Studio<'_>) -> Result {
    s.open("Weather", 3)?;
    s.click_on("Add")?;
    s.save_after(70, "still-sheet")?;
    s.key(Key::Escape);

    s.open("Photos", 4)?;
    s.click_on("Share")?;
    s.save_after(7, "still-split-opening")?;
    s.save_after(60, "still-split")?;
    s.click_on("More")?;
    s.save_after(60, "still-menu")?;
    s.click_on("Delete")?;
    s.save_after(60, "still-alert")?;
    s.click_on("Delete")?;
    s.save_after(50, "still-toast")
}

fn moving_tasks(s: &mut Studio<'_>) -> Result {
    s.open("Tasks", 0)?;
    let (from, to) = (s.find("Choose a venue")?, s.find("Compare caterers")?);
    s.pull(from, to + vec2(0.0, 60.0));
    s.save_after(20, "still-drag")?;
    s.send([Event::PointerUp]);
    s.save_after(8, "still-drop")?;
    s.frames(90);
    let from = s.find("Call the printer")?;
    s.pull(from, from + vec2(6.0, 110.0));
    s.save_after(20, "still-reorder")
}

fn popups(s: &mut Studio<'_>) -> Result {
    s.open("Settings", 2)?;
    s.send([Event::PointerMoved(vec2(590.0, 400.0)), Event::Scroll(vec2(0.0, -560.0))]);
    s.save_after(60, "still-rhythm")?;
    s.click_on("Reduce motion")?;
    s.save_after(3, "still-rhythm-closing")?;
    s.click_on("Reduce motion")?;
    s.send([Event::Scroll(vec2(0.0, 900.0))]);
    s.h.settle(&mut s.app, 1.0);
    s.click_on("Accent color")?;
    s.save_after(60, "still-color")?;
    s.key(Key::Escape);
    s.h.settle(&mut s.app, 1.0);
    s.click_on("Look")?;
    s.save_after(60, "still-look")?;
    s.key(Key::Escape);

    s.open("Tasks", 0)?;
    s.click_on("Day of the party")?;
    s.save_after(60, "still-calendar")?;
    s.key(Key::Escape);
    s.frames(60);
    s.click_on("Focus timer, 4")?;
    s.save_after(60, "still-timer")?;
    s.key(Key::Escape);
    s.app.noting = true;
    s.frames(60);
    s.app.commands = true;
    s.frames(60);
    s.send([Event::Text("made".into())]);
    s.save_after(30, "still-commands")?;
    s.key(Key::Escape);
    Ok(())
}

/// Every view of the shop for plants, and what opens in it.
fn nursery(s: &mut Studio<'_>) -> Result {
    s.app.noting = false;
    for (look, name) in [(1, "light"), (2, "dark")] {
        s.app.appearance = look;
        for (view, part) in [(1, "order"), (2, "status"), (3, "desk"), (4, "guide")] {
            s.app.nursery.view = view;
            s.open("Nursery", 4)?;
            s.save(&format!("nursery-{part}-{name}"))?;
        }
    }
    s.app.nursery.view = 1;
    s.open("Nursery", 4)?;
    s.click_on("Where to")?;
    s.frames(60);
    s.send([Event::Text("chi".into())]);
    s.save_after(60, "still-combo-box")?;
    s.key(Key::Escape);
    s.frames(60);
    s.click_on("Days that suit you")?;
    s.save_after(60, "still-date-range")?;
    s.key(Key::Escape);
    s.frames(60);
    s.click_on("Such as in the evening")?;
    s.send([Event::Text("in".into())]);
    s.save_after(60, "still-autocomplete")?;
    s.key(Key::Escape);
    s.frames(60);
    s.click_on("When we may call")?;
    s.save_after(60, "still-multi-select")?;
    s.key(Key::Escape);
    s.frames(60);
    s.click_on("Continue")?;
    s.frames(30);
    s.click_on("Code from the message")?;
    s.send([Event::Text("71".into())]);
    s.save_after(60, "still-payment")?;
    s.click_on("Continue")?;
    s.save_after(60, "still-packing")?;
    for _ in 0..3 {
        s.click_on("Back")?;
        s.frames(30);
    }
    s.save_after(60, "still-wishes")?;
    s.click_on("Continue")?;

    s.app.nursery.view = 3;
    s.open("Nursery", 4)?;
    let (from, to) = (s.find("Sales")?, s.place("Greenhouse")?.center());
    s.pull(from, to + vec2(40.0, 210.0));
    s.save_after(30, "still-dock")?;
    s.send([Event::PointerUp]);
    s.save_after(60, "still-docked")?;
    s.app.nursery = Nursery::default();
    s.app.appearance = 0;
    Ok(())
}

/// The views of the club that no other picture shows, each with its name.
const CLUB: [(usize, &str); 3] = [(1, "members"), (2, "join"), (3, "help")];

/// Every view of the club, and what is known about a member.
fn club(s: &mut Studio<'_>) -> Result {
    for (look, name) in [(1, "light"), (2, "dark")] {
        s.app.appearance = look;
        for (view, part) in CLUB {
            s.app.club.view = view;
            s.open("Club", 1)?;
            s.save(&format!("club-{part}-{name}"))?;
        }
    }
    s.app.club.view = 1;
    s.open("Club", 1)?;
    s.click_on("Suda Klinhom")?;
    s.save_after(60, "still-drawer")?;
    s.rests("a drawer")?;
    s.app.club = Club::default();
    s.app.appearance = 0;
    Ok(())
}

/// Pages with stronger colors, and what the inspector tells about one.
fn more_contrast(s: &mut Studio<'_>) -> Result {
    s.h.ctx.theme.increase_contrast = true;
    for (look, name) in [(1, "light"), (2, "dark")] {
        s.app.appearance = look;
        for (page, wallpaper) in [("Nursery", 4), ("Settings", 2)] {
            s.open(page, wallpaper)?;
            s.save(&format!("contrast-{}-{name}", file_name(page)))?;
        }
    }
    s.h.ctx.theme.increase_contrast = false;
    s.app.appearance = 0;
    s.open("Nursery", 4)?;
    s.h.ctx.set_inspecting(true);
    let at = s.find("Kind")?;
    s.send([Event::PointerMoved(at)]);
    s.save_after(30, "still-inspector")?;
    s.h.ctx.set_inspecting(false);
    Ok(())
}

/// The settings made of everything but glass, which is on the other pictures.
fn every_finish(s: &mut Studio<'_>) -> Result {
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
    Ok(())
}

/// Square corners and other colors, with the texts of the widgets in Thai, and a tilted picture.
fn own_theme(s: &mut Studio<'_>) -> Result {
    s.open("Photos", 0)?;
    for (slider, by) in [("Tilt", 60.0), ("Size", -40.0)] {
        let at = s.find(slider)?;
        s.pull(at, at + vec2(by, 0.0));
        s.send([Event::PointerUp]);
    }
    s.save_after(60, "photos-tilted")?;
    s.app.photos = Photos::default();
    let before = s.h.ctx.theme.clone();
    let t = &mut s.h.ctx.theme;
    (t.roundness, t.words, t.accent) = (0.25, &Words::THAI, Color::hex(0xB4552D));
    t.font = Some("Georgia".into());
    [t.success, t.danger] = [Color::hex(0x5E7F3A), Color::hex(0x9C2F2F)];
    for (look, name) in [(1, "light"), (2, "dark")] {
        s.app.appearance = look;
        for (page, wallpaper) in [("Nursery", 4), ("Settings", 2)] {
            s.open(page, wallpaper)?;
            s.save(&format!("own-{}-{name}", file_name(page)))?;
        }
    }
    s.app.appearance = 0;
    s.h.ctx.theme = before;
    Ok(())
}

fn small_window(s: &mut Studio<'_>) -> Result {
    s.h.resize(1140, 900, 1.5);
    for (page, _) in pages() {
        s.open(page, 0)?;
        s.save(&format!("small-{}", file_name(page)))?;
    }
    for (view, part) in [(1, "order"), (2, "status"), (3, "desk"), (4, "guide")] {
        s.app.nursery.view = view;
        s.open("Nursery", 4)?;
        s.save(&format!("small-nursery-{part}"))?;
    }
    for (view, part) in CLUB {
        s.app.club.view = view;
        s.open("Club", 1)?;
        s.save(&format!("small-club-{part}"))?;
    }
    s.app.files.view = files::ICONS;
    s.open("Files", 0)?;
    s.save("small-icons")?;
    s.app.files.view = files::LOG;
    s.open("Files", 0)?;
    s.save("small-log")?;
    s.app.commands = true;
    s.save_after(60, "small-commands")
}
