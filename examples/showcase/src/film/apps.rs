//! What happens in the films of the apps.

use alovira::input::Key;
use alovira::prelude::*;

use super::camera::Camera;
use crate::capture::Result;

pub(super) fn records(c: &mut Camera) -> Result {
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
pub(super) fn queue(c: &mut Camera) -> Result {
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

pub(super) fn board(c: &mut Camera) -> Result {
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

pub(super) fn weather(c: &mut Camera) -> Result {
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

pub(super) fn glass(c: &mut Camera) -> Result {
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

pub(super) fn photos(c: &mut Camera) -> Result {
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

pub(super) fn settings(c: &mut Camera) -> Result {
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

pub(super) fn messages(c: &mut Camera) -> Result {
    c.begin("messages", "Messages", (1, 1), vec2(700.0, 420.0))?;
    c.click_on("Message")?;
    c.type_text("The map is on its way")?;
    c.wait(0.2)?;
    c.key(Key::Enter)?;
    c.wait(2.2)?;
    c.glide(vec2(700.0, 420.0), 0.6)?;
    c.wait(0.4)
}
