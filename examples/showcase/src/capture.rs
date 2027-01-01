//! Pictures of every page, without a window.

mod scenes;

use std::error::Error;
use std::path::Path;

use alovira::input::{Event, Key};
use alovira::prelude::*;
use alovira::{AccessNode, Headless, Role};

use self::scenes::{
    bakery, cinema, club, every_corner, every_finish, every_page, every_style, icons, mirrored,
    more_contrast, moving_tasks, music_and_messages, nursery, own_theme, pieces, popups,
    small_window, waterworks, weather_and_photos,
};
use crate::shell::{PAGES, Showcase};

pub type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

pub const FRAME: f64 = 1.0 / 60.0;

/// Every page, with the wallpaper that it is shown on.
pub fn pages() -> impl Iterator<Item = (&'static str, usize)> {
    PAGES.iter().map(|p| p.1).zip([0, 1, 3, 2, 5, 0, 4, 1, 3, 4, 3, 3, 2, 0])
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

/// Saves all pictures and a report in a folder, or only those of the styles, the corners, the waterworks, the
/// cinema, the pieces or the pages that are read from the right.
pub fn run(folder: &Path, only: Option<&str>) -> Result {
    std::fs::create_dir_all(folder)?;
    let mut s = Studio::new((1770, 1200, 1.5), folder)?;
    match only {
        Some("styles") => return every_style(&mut s),
        Some("corners") => return every_corner(&mut s),
        Some("cinema") => return cinema(&mut s),
        Some("mirrored") => return mirrored(&mut s),
        Some("pieces") => return pieces(&mut s),
        Some("waterworks") => return waterworks(&mut s),
        Some(other) => return Err(format!("no part is called {other}").into()),
        None => {}
    }
    let report = every_page(&mut s)?;
    music_and_messages(&mut s)?;
    icons(&mut s)?;
    weather_and_photos(&mut s)?;
    moving_tasks(&mut s)?;
    popups(&mut s)?;
    nursery(&mut s)?;
    club(&mut s)?;
    bakery(&mut s)?;
    waterworks(&mut s)?;
    cinema(&mut s)?;
    pieces(&mut s)?;
    more_contrast(&mut s)?;
    every_finish(&mut s)?;
    every_style(&mut s)?;
    every_corner(&mut s)?;
    own_theme(&mut s)?;
    mirrored(&mut s)?;
    small_window(&mut s)?;
    std::fs::write(folder.join("report.txt"), &report)?;
    print!("{report}");
    Ok(())
}
