//! Chapters that show how things look and move.

use alovira::input::Key;
use alovira::prelude::*;

use super::super::camera::Camera;
use crate::capture::Result;
use crate::shell::wear;

pub(super) fn music(c: &mut Camera) -> Result {
    let title = "Alovira, a UI framework for desktop apps in Rust";
    c.chapter(title, "Music", (0, 2), vec2(700.0, 420.0))?;
    c.say("A cover flies from the shelf to its place")?;
    c.click_on("Nine Evenings")?;
    c.near(rect(30.0, 74.0, 800.0, 420.0))?;
    c.wait(1.0)?;
    let (from, to) = (c.on_slider("Position", 0.0)?, c.on_slider("Position", 0.6)?);
    c.drag(from, to, 0.8)?;
    c.far()?;
    c.say("Records wait for their turn")?;
    for name in ["Umbrella Street", "Mango Hours"] {
        let cover = c.studio.place(name)?;
        c.click(vec2(cover.max.x - 23.0, cover.min.y + 23.0))?;
        c.wait(0.3)?;
    }
    c.near(rect(30.0, 74.0, 800.0, 420.0))?;
    c.wait(0.9)?;
    c.click_on("Forward")?;
    c.wait(0.8)?;
    c.far()?;
    c.wait(1.0)
}

pub(super) fn glass(c: &mut Camera) -> Result {
    let title = "Glass that bends light";
    c.chapter(title, "Glass", (0, 1), vec2(560.0, 560.0))?;
    c.say("Pull a drop over the page, and what lies below it bends")?;
    c.near(rect(150.0, 100.0, 640.0, 480.0))?;
    c.drag(vec2(298.0, 234.0), vec2(530.0, 330.0), 1.0)?;
    c.wait(0.5)?;
    c.drag(vec2(530.0, 330.0), vec2(420.0, 372.0), 0.8)?;
    c.wait(0.5)?;
    c.say("Set how it bends, blurs and shines")?;
    c.near(rect(640.0, 80.0, 620.0, 430.0))?;
    c.drag(vec2(420.0, 372.0), vec2(800.0, 300.0), 1.0)?;
    c.drag(c.on_slider("Refraction", 0.35)?, c.on_slider("Refraction", 0.95)?, 0.8)?;
    c.drag(c.on_slider("Dispersion", 0.35)?, c.on_slider("Dispersion", 1.0)?, 0.7)?;
    c.drag(c.on_slider("Magnify", 0.35)?, c.on_slider("Magnify", 0.9)?, 0.7)?;
    c.wait(0.3)?;
    c.far()?;
    c.click_on("Lens")?;
    c.wait(1.2)
}

pub(super) fn looks(c: &mut Camera) -> Result {
    let title = "One app, many looks";
    c.chapter(title, "Settings", (2, 1), vec2(1160.0, 600.0))?;
    c.say("Ctrl K finds every command")?;
    c.shortcut('k')?;
    c.near(rect(340.0, 100.0, 600.0, 380.0))?;
    c.wait(0.5)?;
    c.type_text("hologram")?;
    c.wait(0.6)?;
    c.key(Key::Enter)?;
    c.far()?;
    c.say("Made of hologram")?;
    c.wait(2.0)?;
    for (name, finish) in [("fabric", Finish::FABRIC), ("ceramic", Finish::CERAMIC)] {
        let theme = &mut c.studio.h.ctx.theme;
        *theme = theme.clone().made_of(finish);
        c.say(&format!("Made of {name}"))?;
        c.wait(1.2)?;
    }
    let styles = Style::ALL.iter().filter(|s| s.name != "Glass" && s.name != "Flat");
    for style in styles {
        wear(&mut c.studio.h.ctx, style);
        c.say(&format!("Style: {}", style.name))?;
        c.wait(1.2)?;
    }
    wear(&mut c.studio.h.ctx, &Style::GLASS);
    c.say("Light, dark, or your own colors, corners and fonts")?;
    c.wait(1.0)?;
    c.studio.app.appearance = 2;
    c.wait(1.6)
}

pub(super) fn everyday(c: &mut Camera) -> Result {
    let title = "Apps for every day";
    c.chapter(title, "Messages", (1, 1), vec2(700.0, 420.0))?;
    c.say("Text in any script, with emojis")?;
    c.near(rect(280.0, 300.0, 960.0, 320.0))?;
    c.click_on("Message")?;
    c.type_text("The map is on its way")?;
    c.key(Key::Enter)?;
    c.wait(1.8)?;
    c.far()?;
    c.say("")?;
    c.click_on("Weather")?;
    c.wait(0.8)?;
    c.say("Cards, meters and sheets")?;
    c.click_on("Copenhagen")?;
    c.wait(0.9)?;
    c.click_on("Add")?;
    c.near(rect(380.0, 320.0, 520.0, 330.0))?;
    c.wait(0.7)?;
    c.click_on("Kyoto")?;
    c.wait(0.4)?;
    c.key(Key::Escape)?;
    c.far()?;
    c.say("")?;
    c.click_on("Photos")?;
    c.wait(0.8)?;
    c.say("Small windows hold the tools, and can be moved and folded")?;
    c.click(vec2(182.0, 260.0))?;
    c.near(rect(440.0, 80.0, 820.0, 460.0))?;
    c.drag(c.on_slider("Tilt", 0.5)?, c.on_slider("Tilt", 0.68)?, 0.7)?;
    c.drag(c.on_slider("Corners", 0.2)?, c.on_slider("Corners", 0.9)?, 0.7)?;
    c.wait(0.4)?;
    c.near(rect(20.0, 70.0, 560.0, 330.0))?;
    c.say("One button becomes three")?;
    c.click_on("Share")?;
    c.wait(1.3)?;
    c.far()?;
    c.wait(0.9)
}
