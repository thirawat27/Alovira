//! Films of the showcase in use, without a window. They need the program `ffmpeg`.
//!
//! The clock is simulated, so a film is as smooth on a slow computer as on a fast one.

mod camera;

use std::path::Path;

use alovira::input::Key;
use alovira::prelude::*;

use self::camera::Camera;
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

fn records(c: &mut Camera) -> Result {
    c.begin("records", "Music", (0, 2), vec2(700.0, 420.0))?;
    c.click_on("Nine Evenings")?;
    c.wait(1.1)?;
    let (from, to) = (c.on_slider("Position", 0.0)?, c.on_slider("Position", 0.62)?);
    c.drag(from, to, 0.9)?;
    c.wait(0.3)?;
    c.click_on("Mango Hours")?;
    c.wait(1.0)?;
    c.click_on("Kite Season")?;
    c.wait(0.5)?;
    c.glide(vec2(700.0, 420.0), 0.6)?;
    c.wait(0.4)
}

/// Records wait for their turn, and leave the list when it comes.
fn queue(c: &mut Camera) -> Result {
    c.begin("queue", "Music", (0, 1), vec2(900.0, 420.0))?;
    for name in ["Umbrella Street", "Mango Hours", "Monsoon Radio"] {
        let cover = c.studio.place(name)?;
        c.click(vec2(cover.max.x - 23.0, cover.min.y + 23.0))?;
        c.wait(0.5)?;
    }
    // The one in the middle.
    let first = c.studio.place("Close")?.center();
    c.click(first - vec2(0.0, 50.0))?;
    c.wait(0.7)?;
    c.click_on("Forward")?;
    c.wait(1.2)?;
    c.glide(vec2(900.0, 420.0), 0.6)?;
    c.wait(0.4)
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

fn board(c: &mut Camera) -> Result {
    c.begin("board", "Tasks", (0, 1), vec2(620.0, 660.0))?;
    let venue = c.studio.find("Choose a venue")?;
    c.drag(venue, c.studio.find("Compare caterers")? + vec2(10.0, 50.0), 0.9)?;
    c.wait(0.6)?;
    c.drag(c.studio.find("Compare caterers")?, vec2(850.0, 650.0), 0.9)?;
    c.wait(0.6)?;
    c.click_on("Focus timer, 4")?;
    c.wait(0.6)?;
    c.click_on("Play")?;
    c.wait(2.2)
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

fn weather(c: &mut Camera) -> Result {
    c.begin("weather", "Weather", (3, 2), vec2(640.0, 420.0))?;
    c.click_on("Copenhagen")?;
    c.wait(0.8)?;
    c.click_on("Add")?;
    c.wait(0.6)?;
    c.click_on("Kyoto")?;
    c.wait(0.5)?;
    c.key(Key::Escape)?;
    c.wait(0.7)?;
    c.click_on("°F")?;
    c.wait(0.7)?;
    c.glide(vec2(640.0, 420.0), 0.6)?;
    c.wait(0.4)
}

fn glass(c: &mut Camera) -> Result {
    c.begin("glass", "Glass", (0, 1), vec2(560.0, 560.0))?;
    c.drag(vec2(277.0, 257.0), vec2(440.0, 400.0), 0.8)?;
    c.wait(0.3)?;
    for name in ["Refraction", "Magnify"] {
        c.drag(c.on_slider(name, 0.35)?, c.on_slider(name, 0.95)?, 0.9)?;
        c.wait(0.4)?;
    }
    c.click_on("Lens")?;
    c.wait(0.9)?;
    c.click_on("Thick")?;
    c.wait(0.9)
}

fn photos(c: &mut Camera) -> Result {
    c.begin("photos", "Photos", (4, 2), vec2(700.0, 560.0))?;
    // Pictures in the strip, 86 points from one to the next.
    for i in [5.0, 6.0] {
        c.click(vec2(78.0 + 86.0 * i, 658.0))?;
        c.wait(0.6)?;
    }
    c.click(vec2(189.0, 260.0))?;
    c.wait(0.4)?;
    c.drag(c.on_slider("Strength", 0.35)?, c.on_slider("Strength", 0.0)?, 0.7)?;
    c.wait(0.2)?;
    c.drag(c.on_slider("Light", 0.5)?, c.on_slider("Light", 0.7)?, 0.6)?;
    c.click_on("Next")?;
    c.wait(0.7)?;
    c.glide(vec2(700.0, 560.0), 0.5)?;
    c.wait(0.4)
}

fn settings(c: &mut Camera) -> Result {
    c.begin("settings", "Settings", (2, 1), vec2(760.0, 420.0))?;
    c.click_on("Airplane Mode")?;
    c.wait(0.7)?;
    c.click_on("Airplane Mode")?;
    c.wait(0.4)?;
    c.drag(c.on_slider("Volume", 0.6)?, c.on_slider("Volume", 0.95)?, 0.7)?;
    c.wait(0.3)?;
    c.click_on("Accent color")?;
    c.wait(0.9)?;
    c.key(Key::Escape)?;
    c.wait(0.4)?;
    c.command("dark")?;
    c.wait(1.2)
}

fn nursery(c: &mut Camera) -> Result {
    c.begin("nursery", "Nursery", (4, 1), vec2(700.0, 560.0))?;
    c.click_on("Price")?;
    c.wait(0.7)?;
    c.click_on("Garden")?;
    c.wait(0.8)?;
    c.click_on("Order")?;
    c.wait(0.5)?;
    c.click_on("Continue")?;
    c.wait(0.7)?;
    c.click_on("Desk")?;
    c.wait(0.5)?;
    let to = c.studio.place("Greenhouse")?.center() + vec2(40.0, 210.0);
    c.drag(c.studio.find("Sales")?, to, 1.0)?;
    c.wait(0.9)?;
    c.click_on("Guide")?;
    c.wait(1.0)
}

fn messages(c: &mut Camera) -> Result {
    c.begin("messages", "Messages", (1, 1), vec2(700.0, 420.0))?;
    c.click_on("Message")?;
    c.type_text("The map is on its way")?;
    c.wait(0.2)?;
    c.key(Key::Enter)?;
    c.wait(2.2)?;
    c.glide(vec2(700.0, 420.0), 0.6)?;
    c.wait(0.4)
}

/// Films a view of the shop for plants from close by.
fn shop(c: &mut Camera, name: &str, view: usize, look: usize, at: Vec2) -> Result {
    c.studio.app.nursery.view = view;
    c.begin(name, "Nursery", (4, look), at)
}

fn table(c: &mut Camera) -> Result {
    shop(c, "table", 0, 1, vec2(700.0, 440.0))?;
    for _ in 0..2 {
        c.click_on("Price")?;
        c.wait(0.6)?;
    }
    // The name in the second row.
    c.double_click(vec2(300.0, 266.0))?;
    c.wait(0.3)?;
    c.shortcut('a')?;
    c.type_text("Peony, white")?;
    c.wait(0.2)?;
    c.key(Key::Enter)?;
    c.wait(0.5)?;
    for key in [Key::Right, Key::Right, Key::Down, Key::Down] {
        c.key(key)?;
        c.wait(0.25)?;
    }
    c.wait(0.6)
}

fn form(c: &mut Camera) -> Result {
    shop(c, "form", 1, 1, vec2(560.0, 440.0))?;
    c.click_on("Where to")?;
    c.wait(0.4)?;
    c.type_text("chi")?;
    c.wait(0.5)?;
    c.key(Key::Enter)?;
    c.wait(0.3)?;
    c.click_on("Such as in the evening")?;
    c.type_text("in the e")?;
    c.wait(0.6)?;
    c.key(Key::Enter)?;
    c.wait(0.3)?;
    c.click_on("When we may call")?;
    c.wait(0.4)?;
    c.click_on("Friday")?;
    c.wait(0.4)?;
    c.key(Key::Escape)?;
    c.wait(0.3)?;
    c.click_on("Phone")?;
    c.type_text("5678")?;
    c.wait(0.6)?;
    c.click_on("Continue")?;
    c.wait(0.5)?;
    c.click_on("Code from the message")?;
    c.type_text("7135")?;
    c.wait(1.0)
}

fn status(c: &mut Camera) -> Result {
    shop(c, "status", 2, 1, vec2(760.0, 520.0))?;
    c.click(vec2(1115.0, 164.0))?;
    c.wait(0.7)?;
    for name in ["On sale", "Likes shade", "In stock"] {
        c.click_on(name)?;
        c.wait(0.3)?;
    }
    c.glide(vec2(760.0, 520.0), 0.6)?;
    c.wait(0.8)
}

fn writing(c: &mut Camera) -> Result {
    shop(c, "writing", 3, 1, vec2(420.0, 640.0))?;
    c.drag(vec2(64.0, 591.0), vec2(118.0, 591.0), 0.6)?;
    c.wait(0.3)?;
    // The buttons for bold and code.
    c.click(vec2(74.0, 534.0))?;
    c.wait(0.5)?;
    c.click(vec2(300.0, 572.0))?;
    c.key(Key::Enter)?;
    c.type_text("Feed: ")?;
    c.click(vec2(206.0, 534.0))?;
    c.type_text("2 ml per litre")?;
    c.wait(0.4)?;
    c.glide(vec2(420.0, 640.0), 0.5)?;
    c.wait(0.8)
}

fn panes(c: &mut Camera) -> Result {
    shop(c, "panes", 3, 1, vec2(620.0, 420.0))?;
    let to = c.studio.place("Greenhouse")?.center() + vec2(40.0, 210.0);
    c.drag(c.studio.find("Sales")?, to, 1.0)?;
    c.wait(0.8)?;
    // The name of the pane, not of the field in it.
    c.drag(vec2(74.0, 492.0), c.studio.find("Orders")? + vec2(60.0, 0.0), 1.0)?;
    c.wait(1.0)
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

fn dates(c: &mut Camera) -> Result {
    shop(c, "dates", 1, 1, vec2(420.0, 560.0))?;
    c.click_on("Days that suit you")?;
    c.wait(0.7)?;
    // The first and the last day, a Tuesday and the Saturday after it.
    for day in [vec2(108.0, 524.0), vec2(264.0, 524.0)] {
        c.click(day)?;
        c.wait(0.5)?;
    }
    c.glide(vec2(420.0, 560.0), 0.6)?;
    c.wait(1.0)
}

fn guide(c: &mut Camera) -> Result {
    c.finger = true;
    shop(c, "guide", 4, 1, vec2(590.0, 580.0))?;
    for way in [-190.0, -170.0, 240.0] {
        c.throw(vec2(760.0, if way < 0.0 { 580.0 } else { 300.0 }), vec2(0.0, way))?;
        c.wait(1.3)?;
    }
    Ok(())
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
