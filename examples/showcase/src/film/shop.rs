//! What happens in the films of the nursery.

use alovira::input::Key;
use alovira::prelude::*;

use super::camera::Camera;
use crate::capture::Result;

pub(super) fn nursery(c: &mut Camera) -> Result {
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

/// Films a view of the shop for plants from close by.
pub(super) fn shop(c: &mut Camera, name: &str, view: usize, look: usize, at: Vec2) -> Result {
    c.studio.app.nursery.view = view;
    c.begin(name, "Nursery", (4, look), at)
}

pub(super) fn table(c: &mut Camera) -> Result {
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

pub(super) fn form(c: &mut Camera) -> Result {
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

pub(super) fn status(c: &mut Camera) -> Result {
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

pub(super) fn writing(c: &mut Camera) -> Result {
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

pub(super) fn panes(c: &mut Camera) -> Result {
    shop(c, "panes", 3, 1, vec2(620.0, 420.0))?;
    let to = c.studio.place("Greenhouse")?.center() + vec2(40.0, 210.0);
    c.drag(c.studio.find("Sales")?, to, 1.0)?;
    c.wait(0.8)?;
    // The name of the pane, not of the field in it.
    c.drag(vec2(74.0, 492.0), c.studio.find("Orders")? + vec2(60.0, 0.0), 1.0)?;
    c.wait(1.0)
}

pub(super) fn dates(c: &mut Camera) -> Result {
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

pub(super) fn guide(c: &mut Camera) -> Result {
    c.finger = true;
    shop(c, "guide", 4, 1, vec2(590.0, 580.0))?;
    for way in [-190.0, -170.0, 240.0] {
        c.throw(vec2(760.0, if way < 0.0 { 580.0 } else { 300.0 }), vec2(0.0, way))?;
        c.wait(1.3)?;
    }
    Ok(())
}
