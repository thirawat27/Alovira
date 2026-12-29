//! Films of the showcase in use, without a window. They need the program `ffmpeg`.
//!
//! The clock is simulated, so a film is as smooth on a slow computer as on a fast one.

mod apps;
mod camera;
mod parts;
mod shop;

use std::path::Path;

use alovira::input::Key;
use alovira::prelude::*;

use self::apps::{board, glass, messages, photos, queue, records, settings, weather};
use self::camera::Camera;
use self::parts::{controls, dock, drops, icons, inspector, materials, share, touch, windows};
use self::shop::{dates, form, guide, nursery, panes, status, table, writing};
use crate::capture::{FRAME, Result, Studio};

/// What is filmed: a name, the place in points, and pixels per point.
struct Scene {
    name: &'static str,
    view: Rect,
    scale: f32,
    /// Width of the moving picture in pixels. Browsers decode these without help from the
    /// graphics card, so they are no larger than they are shown.
    width: u32,
    play: fn(&mut Camera) -> Result,
}

const SIZE: Vec2 = vec2(1180.0, 800.0);

const fn scene(
    name: &'static str,
    (x, y, w, h): (f32, f32, f32, f32),
    (scale, width): (f32, u32),
    play: fn(&mut Camera) -> Result,
) -> Scene {
    let view = Rect { min: vec2(x, y), max: vec2(x + w, y + h) };
    Scene { name, view, scale, width, play }
}

const SCENES: [Scene; 26] = [
    scene("tour", (0.0, 0.0, SIZE.x, SIZE.y), (1.5, 960), tour),
    scene("records", (0.0, 0.0, SIZE.x, SIZE.y), (1.5, 960), records),
    scene("queue", (0.0, 0.0, SIZE.x, SIZE.y), (1.5, 800), queue),
    scene("icons", (0.0, 0.0, SIZE.x, SIZE.y), (1.5, 800), icons),
    scene("dock", (240.0, 690.0, 700.0, 110.0), (2.0, 800), dock),
    scene("controls", (560.0, 138.0, 590.0, 262.0), (2.0, 800), controls),
    scene("share", (30.0, 72.0, 410.0, 122.0), (2.0, 800), share),
    scene("drops", (16.0, 64.0, 840.0, 630.0), (1.5, 800), drops),
    scene("board", (16.0, 440.0, 1148.0, 260.0), (1.5, 960), board),
    scene("windows", (0.0, 0.0, SIZE.x, SIZE.y), (1.5, 800), windows),
    scene("materials", (0.0, 0.0, SIZE.x, SIZE.y), (1.5, 800), materials),
    scene("weather", (0.0, 0.0, SIZE.x, SIZE.y), (1.5, 800), weather),
    scene("glass", (0.0, 0.0, SIZE.x, SIZE.y), (1.5, 800), glass),
    scene("photos", (0.0, 0.0, SIZE.x, SIZE.y), (1.5, 800), photos),
    scene("settings", (0.0, 0.0, SIZE.x, SIZE.y), (1.5, 800), settings),
    scene("nursery", (0.0, 0.0, SIZE.x, SIZE.y), (1.5, 800), nursery),
    scene("messages", (0.0, 0.0, SIZE.x, SIZE.y), (1.5, 800), messages),
    scene("table", (240.0, 120.0, 924.0, 380.0), (1.5, 800), table),
    scene("form", (16.0, 120.0, 1148.0, 440.0), (1.5, 800), form),
    scene("status", (16.0, 120.0, 1148.0, 490.0), (1.5, 800), status),
    scene("writing", (36.0, 470.0, 640.0, 236.0), (2.0, 800), writing),
    scene("panes", (16.0, 120.0, 1148.0, 590.0), (1.5, 800), panes),
    scene("inspector", (0.0, 120.0, SIZE.x, 680.0), (1.5, 960), inspector),
    scene("dates", (16.0, 190.0, 620.0, 480.0), (1.5, 800), dates),
    scene("guide", (240.0, 130.0, 700.0, 570.0), (1.5, 800), guide),
    scene("touch", (0.0, 0.0, SIZE.x, SIZE.y), (1.5, 800), touch),
];

/// Films all scenes, or only the one with this name.
pub fn run(folder: &Path, only: Option<&str>) -> Result {
    std::fs::create_dir_all(folder)?;
    let chosen = |s: &&Scene| only.is_none_or(|o| o == s.name);
    if SCENES.iter().filter(chosen).count() == 0 {
        let names = SCENES.map(|s| s.name).join(", ");
        return Err(format!("no such scene; there are {names}").into());
    }
    for scene in SCENES.iter().filter(chosen) {
        let size = SIZE * scene.scale;
        let studio = Studio::new((size.x as u32, size.y as u32, scene.scale), folder)?;
        let mut camera =
            Camera { studio, at: SIZE * 0.5, down: false, finger: false, film: None, frames: 0 };
        (scene.play)(&mut camera).map_err(|e| format!("{}: {e}", scene.name))?;
        let Camera { film, frames, .. } = camera;
        if let Some(film) = film {
            film.end()?;
        }
        println!("{:10} {:5.1} s", scene.name, frames as f64 * FRAME);
    }
    Ok(())
}

/// The part of the tour behind the messages.
fn photos_and_tasks(c: &mut Camera) -> Result {
    c.studio.app.appearance = 1;
    c.go("Messages", "Photos", 0.6)?;
    c.wait(0.4)?;
    let (from, to) = (c.on_slider("Corners", 0.15)?, c.on_slider("Corners", 0.95)?);
    c.drag(from, to, 0.8)?;
    c.click_on("Share")?;
    c.wait(1.2)?;
    c.click(vec2(590.0, 120.0))?;
    c.wait(0.5)?;

    c.go("Photos", "Tasks", 0.4)?;
    c.wait(0.4)?;
    let venue = c.studio.find("Choose a venue")?;
    c.drag(venue, c.studio.find("Compare caterers")? + vec2(10.0, 50.0), 0.9)?;
    c.wait(0.5)?;
    c.click_on("Focus timer, 4")?;
    c.wait(0.5)?;
    c.click_on("Play")?;
    c.wait(1.3)?;
    c.click(vec2(620.0, 490.0))?;
    c.wait(0.4)?;
    Ok(())
}

fn tour(c: &mut Camera) -> Result {
    c.begin("tour", "Music", (0, 2), vec2(700.0, 420.0))?;
    c.click_on("Nine Evenings")?;
    c.wait(1.2)?;
    let (from, to) = (c.on_slider("Position", 0.0)?, c.on_slider("Position", 0.55)?);
    c.drag(from, to, 0.8)?;
    c.wait(0.3)?;

    c.go("Music", "Messages", 0.4)?;
    c.wait(0.4)?;
    c.click_on("Message")?;
    c.type_text("The map is on its way")?;
    c.key(Key::Enter)?;
    c.wait(1.6)?;

    photos_and_tasks(c)?;
    c.go("Tasks", "Settings", 0.6)?;
    c.wait(0.3)?;
    for name in ["hologram", "fabric", "of glass"] {
        c.command(name)?;
        c.wait(0.9)?;
    }

    c.go("Settings", "Glass", 0.4)?;
    c.wait(0.3)?;
    let (round, wide) = (vec2(277.0, 257.0), vec2(328.0, 535.0));
    c.drag(round, vec2(520.0, 430.0), 0.8)?;
    c.wait(0.5)?;
    c.drag(wide, vec2(480.0, 220.0), 0.8)?;
    c.wait(1.2)
}
