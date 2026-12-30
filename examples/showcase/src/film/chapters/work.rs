//! Chapters about lists, things that move, forms and tables.

use alovira::input::Key;
use alovira::prelude::*;

use super::super::camera::Camera;
use crate::capture::Result;

pub(super) fn rows(c: &mut Camera) -> Result {
    let title = "100,000 rows, no waiting";
    c.chapter(title, "Files", (5, 1), vec2(500.0, 420.0))?;
    c.say("A list of 100,000 files")?;
    c.near(rect(30.0, 76.0, 960.0, 560.0))?;
    c.scroll(-26_000.0, 1.6)?;
    c.wait(0.5)?;
    c.far()?;
    c.say("")?;
    c.tab("Icons")?;
    c.wait(0.5)?;
    c.say("2,620 icons are built in")?;
    c.near(rect(640.0, 76.0, 620.0, 360.0))?;
    c.click_on("Search icons")?;
    c.type_text("cloud")?;
    c.wait(0.4)?;
    c.drag(c.on_slider("Thickness", 0.5)?, c.on_slider("Thickness", 1.0)?, 0.6)?;
    c.drag(c.on_slider("Thickness", 1.0)?, c.on_slider("Thickness", 0.0)?, 0.7)?;
    c.wait(0.3)?;
    c.far()?;
    c.say("")?;
    c.tab("Log")?;
    c.say("Rows of any height, that follow what comes in")?;
    c.click(vec2(1215.0, 101.0))?;
    c.wait(1.4)?;
    c.near(rect(30.0, 300.0, 900.0, 340.0))?;
    c.wait(1.4)?;
    c.far()?;
    c.wait(1.0)
}

pub(super) fn moving(c: &mut Camera) -> Result {
    let title = "Pull it where you want it";
    c.studio.app.nursery.view = 3;
    c.studio.app.waterworks.page = 1;
    c.chapter(title, "Bakery", (0, 1), vec2(700.0, 560.0))?;
    c.say("Cards go from one list to another")?;
    c.near(rect(216.0, 76.0, 1040.0, 360.0))?;
    c.drag(c.studio.find("Forty rolls")?, c.studio.find("Apple tart")? + vec2(20.0, 10.0), 1.0)?;
    c.wait(0.4)?;
    c.drag(c.studio.find("Two sourdoughs")?, c.studio.find("Pretzels")? + vec2(20.0, 50.0), 1.0)?;
    c.wait(0.5)?;
    c.far()?;
    c.say("")?;
    c.click_on("Nursery")?;
    c.wait(0.7)?;
    c.say("Panes dock at every side")?;
    let to = c.studio.place("Greenhouse")?.center() + vec2(60.0, 190.0);
    c.drag(c.studio.find("Sales")?, to, 1.2)?;
    c.wait(0.8)?;
    c.say("")?;
    c.click_on("Waterworks")?;
    c.wait(0.9)?;
    c.say("Tiles of a dashboard make room")?;
    let tile = vec2(800.0, 402.0);
    c.glide(tile, 0.6)?;
    c.press()?;
    c.glide(vec2(330.0, 420.0), 1.0)?;
    c.wait(0.8)?;
    c.glide(tile, 1.0)?;
    c.release()?;
    c.wait(1.2)
}

pub(super) fn forms(c: &mut Camera) -> Result {
    let title = "Forms that help";
    c.studio.app.nursery.view = 1;
    c.chapter(title, "Nursery", (1, 1), vec2(560.0, 520.0))?;
    c.near(rect(30.0, 120.0, 640.0, 420.0))?;
    c.say("Write some letters to find a place")?;
    c.click_on("Where to")?;
    c.wait(0.3)?;
    c.type_text("chi")?;
    c.wait(0.5)?;
    c.key(Key::Enter)?;
    c.say("Choose the first and the last day")?;
    c.click_on("Days that suit you")?;
    c.near(rect(30.0, 210.0, 640.0, 420.0))?;
    c.wait(0.6)?;
    for day in ["16 March 2027", "20 March 2027"] {
        c.click_on(day)?;
        c.wait(0.4)?;
    }
    c.near(rect(640.0, 160.0, 610.0, 300.0))?;
    c.say("The field tells what is missing")?;
    c.click_on("Phone")?;
    c.wait(0.3)?;
    c.ring(rect(654.0, 270.0, 586.0, 86.0), 1.3)?;
    c.type_text("5678")?;
    c.wait(0.6)?;
    c.far()?;
    c.say("Step by step")?;
    c.click_on("Continue")?;
    c.wait(0.6)?;
    c.click_on("Code from the message")?;
    c.near_to("Code from the message", 200.0)?;
    c.type_text("7135")?;
    c.wait(0.5)?;
    c.far()?;
    c.wait(0.9)
}

pub(super) fn tables(c: &mut Camera) -> Result {
    let title = "Tables to work in";
    c.studio.app.waterworks.page = 3;
    c.chapter(title, "Nursery", (5, 1), vec2(760.0, 520.0))?;
    c.near(rect(248.0, 120.0, 1000.0, 400.0))?;
    c.say("A click sorts")?;
    for _ in 0..2 {
        c.click_on("Price")?;
        c.wait(0.5)?;
    }
    c.say("Two clicks to write")?;
    c.double_click(vec2(330.0, 265.0))?;
    c.wait(0.3)?;
    c.shortcut('a')?;
    c.type_text("Peony, white")?;
    c.key(Key::Enter)?;
    c.wait(0.5)?;
    c.far()?;
    c.say("")?;
    c.click_on("Waterworks")?;
    c.wait(0.7)?;
    c.near(rect(196.0, 120.0, 720.0, 420.0))?;
    c.say("Choose cells as in a spreadsheet, and copy them")?;
    c.drag(vec2(270.0, 270.0), vec2(500.0, 440.0), 0.9)?;
    c.wait(0.5)?;
    c.say("Every column has a filter")?;
    c.click(vec2(380.0, 203.0))?;
    c.type_text("hill")?;
    c.wait(0.8)?;
    c.near(rect(860.0, 140.0, 400.0, 480.0))?;
    c.say("All about one row, grouped")?;
    c.click(vec2(270.0, 270.0))?;
    c.click(vec2(1095.0, 418.0))?;
    c.wait(0.4)?;
    c.drag(vec2(1090.0, 462.0), vec2(1180.0, 462.0), 0.8)?;
    c.wait(0.5)?;
    c.far()?;
    c.wait(0.9)
}
