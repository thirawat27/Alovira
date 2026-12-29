//! Films of the showcase in use, without a window. They need the program `ffmpeg`.
//!
//! The clock is simulated, so a film is as smooth on a slow computer as on a fast one.

mod apps;
mod camera;
mod shop;

use std::path::Path;

use alovira::input::Key;
use alovira::prelude::*;

use self::apps::{board, glass, messages, photos, queue, records, settings, weather};
use self::camera::Camera;
use self::shop::{dates, form, guide, nursery, panes, shop, status, table, writing};
use crate::apps::files;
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

fn icons(c: &mut Camera) -> Result {
    c.studio.app.files.view = files::ICONS;
    c.begin("icons", "Files", (5, 1), vec2(700.0, 420.0))?;
    c.click_on("Search icons")?;
    c.type_text("cloud")?;
    c.wait(0.8)?;
    c.click_on("Cloud, download")?;
    c.wait(1.0)?;
    c.click_on("Search icons")?;
    c.shortcut('a')?;
    c.type_text("heart")?;
    c.wait(0.6)?;
    c.drag(c.on_slider("Thickness", 0.5)?, c.on_slider("Thickness", 0.0)?, 0.6)?;
    c.drag(c.on_slider("Thickness", 0.0)?, c.on_slider("Thickness", 1.0)?, 0.9)?;
    c.wait(0.6)
}

fn dock(c: &mut Camera) -> Result {
    c.begin("dock", "Glass", (0, 1), vec2(859.0, 742.0))?;
    c.press()?;
    for (to, seconds) in [("Music", 1.3), ("Photos", 0.6), ("Messages", 0.6), ("Glass", 1.0)] {
        c.glide(c.studio.find(to)? + vec2(0.0, -8.0), seconds)?;
        c.wait(0.15)?;
    }
    c.release()?;
    c.wait(0.9)
}

fn controls(c: &mut Camera) -> Result {
    c.begin("controls", "Photos", (4, 1), vec2(800.0, 380.0))?;
    let (from, to) = (c.on_slider("Corners", 0.1)?, c.on_slider("Corners", 1.0)?);
    c.drag(from, to, 1.0)?;
    c.wait(0.3)?;
    let switch = c.studio.place("Frame")?;
    let switch = vec2(switch.max.x - 25.0, switch.center().y);
    c.click(switch)?;
    c.wait(0.7)?;
    c.drag(to, from, 0.8)?;
    c.wait(0.3)?;
    c.click(switch)?;
    c.glide(vec2(800.0, 380.0), 0.5)?;
    c.wait(0.5)
}

fn share(c: &mut Camera) -> Result {
    c.studio.app.close_tools();
    c.begin("share", "Photos", (4, 1), vec2(300.0, 170.0))?;
    for _ in 0..2 {
        c.click_on("Share")?;
        c.wait(1.1)?;
    }
    c.glide(vec2(300.0, 170.0), 0.4)?;
    c.wait(0.3)
}

fn drops(c: &mut Camera) -> Result {
    c.begin("drops", "Glass", (0, 1), vec2(560.0, 560.0))?;
    let (round, tall, wide) = (vec2(277.0, 257.0), vec2(605.0, 358.0), vec2(328.0, 535.0));
    for (from, to) in [(round, vec2(470.0, 420.0)), (wide, vec2(560.0, 250.0))] {
        c.drag(from, to, 0.7)?;
        c.wait(0.5)?;
        c.drag(to, from, 0.6)?;
        c.wait(0.3)?;
    }
    c.drag(tall, vec2(180.0, 480.0), 0.8)?;
    c.wait(0.4)?;
    c.drag(vec2(180.0, 480.0), tall, 0.7)?;
    c.glide(vec2(560.0, 560.0), 0.5)?;
    c.wait(0.6)
}

fn windows(c: &mut Camera) -> Result {
    c.studio.app.noting = true;
    c.begin("windows", "Weather", (0, 1), vec2(640.0, 420.0))?;
    let field = c.studio.place("Write something")?;
    let title = vec2(field.center().x, field.min.y - 24.0);
    c.drag(title, title + vec2(380.0, 160.0), 0.9)?;
    c.wait(0.2)?;
    let r = c.studio.place("Write something")?;
    let corner = r.max + vec2(17.0, 17.0);
    c.drag(corner, corner + vec2(170.0, 110.0), 0.8)?;
    c.wait(0.2)?;
    c.click(c.studio.find("Write something")?)?;
    c.type_text("Rain after six. Bring the umbrella")?;
    c.wait(0.4)?;
    c.click_on("Fold")?;
    c.wait(0.6)?;
    // Its title has followed the corner that was pulled.
    let title = title + vec2(380.0 + 85.0, 160.0);
    c.drag(title, vec2(230.0, 110.0), 0.9)?;
    c.wait(0.8)
}

fn materials(c: &mut Camera) -> Result {
    c.begin("materials", "Settings", (2, 1), vec2(1000.0, 640.0))?;
    for name in ["hologram", "fabric", "ceramic", "of glass"] {
        c.command(name)?;
        c.wait(1.1)?;
    }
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

fn inspector(c: &mut Camera) -> Result {
    c.studio.h.ctx.set_inspecting(true);
    shop(c, "inspector", 0, 2, vec2(560.0, 300.0))?;
    for name in ["Calathea", "Kind", "Garden"] {
        c.glide(c.studio.find(name)?, 0.8)?;
        c.wait(0.8)?;
    }
    c.glide(vec2(560.0, 300.0), 0.6)?;
    c.wait(0.5)
}

fn touch(c: &mut Camera) -> Result {
    c.finger = true;
    c.begin("touch", "Music", (0, 1), vec2(900.0, 560.0))?;
    c.throw(vec2(900.0, 560.0), vec2(-260.0, 0.0))?;
    c.wait(1.2)?;
    c.throw(vec2(400.0, 560.0), vec2(200.0, 0.0))?;
    c.wait(1.2)?;
    c.click(vec2(500.0, 560.0))?;
    c.wait(1.2)?;
    c.drag(c.on_slider("Position", 0.0)?, c.on_slider("Position", 0.6)?, 0.8)?;
    c.wait(0.8)
}
