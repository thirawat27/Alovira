//! What happens in the films of single widgets.

use alovira::prelude::*;

use super::camera::Camera;
use super::shop::shop;
use crate::apps::files;
use crate::capture::Result;

pub(super) fn icons(c: &mut Camera) -> Result {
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

pub(super) fn dock(c: &mut Camera) -> Result {
    c.begin("dock", "Glass", (0, 1), vec2(859.0, 742.0))?;
    c.press()?;
    for (to, seconds) in [("Music", 1.3), ("Photos", 0.6), ("Messages", 0.6), ("Glass", 1.0)] {
        c.glide(c.studio.find(to)? + vec2(0.0, -8.0), seconds)?;
        c.wait(0.15)?;
    }
    c.release()?;
    c.wait(0.9)
}

pub(super) fn controls(c: &mut Camera) -> Result {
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

pub(super) fn share(c: &mut Camera) -> Result {
    c.studio.app.close_tools();
    c.begin("share", "Photos", (4, 1), vec2(300.0, 170.0))?;
    for _ in 0..2 {
        c.click_on("Share")?;
        c.wait(1.1)?;
    }
    c.glide(vec2(300.0, 170.0), 0.4)?;
    c.wait(0.3)
}

pub(super) fn drops(c: &mut Camera) -> Result {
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

pub(super) fn windows(c: &mut Camera) -> Result {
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

pub(super) fn materials(c: &mut Camera) -> Result {
    c.begin("materials", "Settings", (2, 1), vec2(1000.0, 640.0))?;
    for name in ["hologram", "fabric", "ceramic", "of glass"] {
        c.command(name)?;
        c.wait(1.1)?;
    }
    Ok(())
}

pub(super) fn inspector(c: &mut Camera) -> Result {
    c.studio.h.ctx.set_inspecting(true);
    shop(c, "inspector", 0, 2, vec2(560.0, 300.0))?;
    for name in ["Calathea", "Kind", "Garden"] {
        c.glide(c.studio.find(name)?, 0.8)?;
        c.wait(0.8)?;
    }
    c.glide(vec2(560.0, 300.0), 0.6)?;
    c.wait(0.5)
}

pub(super) fn touch(c: &mut Camera) -> Result {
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
