//! Chapters about charts, maps and text.

use alovira::input::Key;
use alovira::prelude::*;

use super::super::camera::Camera;
use crate::capture::Result;

pub(super) fn figures(c: &mut Camera) -> Result {
    let title = "Numbers you can see";
    c.studio.app.waterworks.page = 1;
    c.studio.app.bakery.page = 1;
    c.studio.app.cinema.page = 2;
    c.chapter(title, "Waterworks", (1, 1), vec2(300.0, 420.0))?;
    c.say("Point at a line to read it")?;
    c.near(rect(196.0, 140.0, 720.0, 250.0))?;
    c.glide(vec2(400.0, 280.0), 0.8)?;
    c.glide(vec2(700.0, 270.0), 1.4)?;
    c.near(rect(196.0, 380.0, 1060.0, 240.0))?;
    c.say("Candles, columns and dots")?;
    for at in [vec2(420.0, 510.0), vec2(770.0, 500.0), vec2(1130.0, 490.0)] {
        c.glide(at, 0.7)?;
        c.wait(0.3)?;
    }
    c.far()?;
    c.say("")?;
    c.click_on("Bakery")?;
    c.wait(0.7)?;
    c.say("Numbers roll to their next value")?;
    c.near(rect(216.0, 76.0, 700.0, 330.0))?;
    c.click_on("+100")?;
    c.wait(0.3)?;
    c.click_on("+100")?;
    c.wait(0.8)?;
    c.far()?;
    c.say("")?;
    c.click_on("Cinema")?;
    c.wait(0.7)?;
    c.say("See where the money goes")?;
    c.near(rect(196.0, 160.0, 660.0, 270.0))?;
    let flow = c.studio.place("Where it goes")?;
    c.glide(flow.min.lerp(flow.max, 0.3), 0.7)?;
    c.wait(0.6)?;
    c.glide(flow.min + vec2(flow.width() * 0.75, flow.height() * 0.3), 0.8)?;
    c.wait(0.6)?;
    c.far()?;
    c.wait(1.0)
}

pub(super) fn maps(c: &mut Camera) -> Result {
    let title = "Nodes, maps and people";
    c.studio.app.cinema.page = 4;
    c.studio.app.waterworks.draw_real_map();
    c.chapter(title, "Waterworks", (0, 1), vec2(640.0, 580.0))?;
    c.say("Pull from a dot to lay a pipe")?;
    c.near(rect(520.0, 200.0, 600.0, 350.0))?;
    c.drag(vec2(888.0, 380.0), vec2(933.0, 485.0), 1.0)?;
    c.wait(0.5)?;
    c.drag(vec2(600.0, 435.0), vec2(620.0, 500.0), 0.8)?;
    c.wait(0.4)?;
    c.far()?;
    c.say("")?;
    c.tab("City")?;
    c.wait(0.9)?;
    c.say("A real map: Thailand, from OpenStreetMap")?;
    c.near(rect(256.0, 130.0, 930.0, 430.0))?;
    c.wait(1.2)?;
    // The place is at the tip of the pin. A little beside it is far away in the end, so aim twice.
    for (by, seconds) in [(1000.0, 2.4), (990.0, 2.4)] {
        let pin = c.studio.place("Bangkok")?;
        c.glide(vec2(pin.center().x, pin.max.y), 0.5)?;
        c.say("The wheel goes down to the streets of Bangkok")?;
        c.scroll(by, seconds)?;
        c.wait(0.4)?;
    }
    c.wait(0.4)?;
    c.say("With your own places on it")?;
    c.click_on("Water tower")?;
    c.wait(1.6)?;
    c.far()?;
    c.say("")?;
    c.click_on("Cinema")?;
    c.wait(0.7)?;
    c.say("Fold a branch with one click")?;
    c.near(rect(560.0, 140.0, 660.0, 380.0))?;
    c.click_on("Fold Nok")?;
    c.wait(1.2)?;
    c.far()?;
    c.wait(0.9)
}

pub(super) fn writing(c: &mut Camera) -> Result {
    let title = "Write, and see it";
    c.studio.app.waterworks.page = 4;
    c.studio.app.nursery.view = 3;
    c.chapter(title, "Waterworks", (3, 2), vec2(900.0, 560.0))?;
    c.say("A code editor with colors and folding")?;
    c.near(rect(206.0, 120.0, 720.0, 420.0))?;
    c.click_on("Fold, 12")?;
    c.wait(0.6)?;
    c.click(vec2(560.0, 217.0))?;
    c.key(Key::Enter)?;
    c.type_text("const FULL: f32 = 5.0;")?;
    c.wait(0.7)?;
    c.far()?;
    c.say("")?;
    c.tab("Report")?;
    c.wait(0.7)?;
    c.say("The page changes while you write")?;
    c.click_on("Lost, in percent")?;
    c.shortcut('a')?;
    c.type_text("3.4")?;
    c.near(rect(196.0, 120.0, 1060.0, 500.0))?;
    c.wait(0.4)?;
    c.click(vec2(576.0, 492.0))?;
    c.wait(1.2)?;
    c.far()?;
    c.say("")?;
    c.click_on("Nursery")?;
    c.wait(0.7)?;
    c.say("Bold, slanted, or underlined")?;
    c.near(rect(40.0, 430.0, 560.0, 180.0))?;
    c.drag(vec2(64.0, 548.0), vec2(117.0, 548.0), 0.6)?;
    c.wait(0.2)?;
    c.click(vec2(138.0, 486.0))?;
    c.wait(0.4)?;
    c.click(vec2(74.0, 486.0))?;
    c.wait(0.9)?;
    c.far()?;
    c.wait(0.8)
}
