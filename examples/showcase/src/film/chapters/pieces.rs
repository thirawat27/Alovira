//! Chapters that show the pieces.

use alovira::input::Key;
use alovira::prelude::*;

use super::super::camera::Camera;
use crate::capture::Result;

fn open(c: &mut Camera, group: usize, title: &str) -> Result {
    c.studio.app.pieces.group = group;
    c.chapter(title, "Pieces", (0, 1), vec2(660.0, 620.0))
}

pub(super) fn assistant(c: &mut Camera) -> Result {
    open(c, 0, "Talk with an assistant")?;
    c.near(rect(40.0, 140.0, 630.0, 440.0))?;
    c.say("Answers grow word by word")?;
    c.click_on("Ask about your trip")?;
    c.type_text("And back on Sunday?")?;
    c.key(Key::Enter)?;
    c.wait(2.4)?;
    c.near(rect(690.0, 140.0, 560.0, 220.0))?;
    c.say("Show what it did")?;
    c.click_on("Looked at the timetable")?;
    c.wait(1.1)?;
    c.near(rect(690.0, 410.0, 560.0, 200.0))?;
    c.say("It asks before it buys")?;
    c.ring(rect(765.0, 432.0, 408.0, 148.0), 1.1)?;
    c.click_on("Allow")?;
    c.wait(1.1)?;
    c.far()?;
    c.wait(0.9)
}

pub(super) fn answers(c: &mut Camera) -> Result {
    open(c, 1, "Choose, answer and mention")?;
    c.near(rect(40.0, 140.0, 500.0, 420.0))?;
    c.say("One question at a time")?;
    c.click_on("By train")?;
    c.click_on("Next")?;
    c.wait(0.6)?;
    c.click_on("The food")?;
    c.click_on("The people")?;
    c.wait(0.4)?;
    c.near(rect(550.0, 140.0, 350.0, 250.0))?;
    c.say("@ finds a person")?;
    c.click(vec2(800.0, 212.0))?;
    c.key(Key::End)?;
    c.type_text(" @da")?;
    c.wait(0.7)?;
    c.key(Key::Enter)?;
    c.wait(0.5)?;
    c.near(rect(880.0, 140.0, 370.0, 420.0))?;
    c.say("Emojis, found by name")?;
    c.click_on("Add an emoji")?;
    c.wait(0.6)?;
    c.click(vec2(970.0, 243.0))?;
    c.type_text("cat")?;
    c.wait(0.9)?;
    c.key(Key::Escape)?;
    c.near(rect(540.0, 170.0, 710.0, 440.0))?;
    c.say("Weeks, quarters, and rooms in floors")?;
    c.click_on("Week")?;
    c.wait(1.0)?;
    c.key(Key::Escape)?;
    c.wait(0.2)?;
    c.click_on("Room")?;
    c.wait(0.8)?;
    c.click_on("Bedroom")?;
    c.wait(0.8)?;
    c.far()?;
    c.wait(0.9)
}

pub(super) fn pictures(c: &mut Camera) -> Result {
    open(c, 2, "Show it as a picture")?;
    c.near(rect(40.0, 140.0, 640.0, 440.0))?;
    c.say("Rings show parts, and what those are made of")?;
    c.glide(vec2(170.0, 460.0), 0.6)?;
    c.wait(0.5)?;
    c.glide(vec2(330.0, 300.0), 0.8)?;
    c.wait(0.3)?;
    c.click(vec2(330.0, 300.0))?;
    c.wait(1.2)?;
    c.near(rect(690.0, 130.0, 560.0, 220.0))?;
    c.say("GIF files play, and rest when nobody looks")?;
    c.wait(1.6)?;
    c.near(rect(690.0, 400.0, 560.0, 200.0))?;
    c.say("A draft stays a draft")?;
    c.wait(1.3)?;
    c.far()?;
    c.wait(0.9)
}

pub(super) fn tools(c: &mut Camera) -> Result {
    open(c, 3, "Tools for bigger programs")?;
    c.near(rect(40.0, 140.0, 640.0, 440.0))?;
    c.say("Click a line to get the way to it")?;
    c.click(vec2(180.0, 432.0))?;
    c.wait(0.5)?;
    c.ring(rect(80.0, 516.0, 150.0, 36.0), 1.2)?;
    c.near(rect(690.0, 140.0, 560.0, 220.0))?;
    c.say("A terminal with colors")?;
    c.click(vec2(980.0, 260.0))?;
    c.type_text("help")?;
    c.key(Key::Enter)?;
    c.wait(1.0)?;
    c.near(rect(690.0, 400.0, 560.0, 210.0))?;
    c.say("Tools above, and how it stands below")?;
    c.click_on("Italic")?;
    c.click_on("Save")?;
    c.wait(0.9)?;
    c.far()?;
    c.wait(0.9)
}

pub(super) fn sheets(c: &mut Camera) -> Result {
    open(c, 4, "Count in a table")?;
    c.near(rect(40.0, 140.0, 640.0, 440.0))?;
    c.say("Change a number, and all that needs it follows")?;
    c.click(vec2(292.0, 285.0))?;
    c.type_text("7")?;
    c.key(Key::Enter)?;
    c.wait(0.3)?;
    c.ring(rect(442.0, 419.0, 104.0, 27.0), 1.5)?;
    c.say("Write a formula into any cell")?;
    c.click(vec2(470.0, 502.0))?;
    c.type_text("=MAX(D2:D5)")?;
    c.wait(0.4)?;
    c.key(Key::Enter)?;
    c.wait(0.7)?;
    c.far()?;
    c.say("Or let the ribbon do it")?;
    c.click(vec2(292.0, 432.0))?;
    c.click_on("Sum")?;
    c.wait(0.3)?;
    c.ring(rect(236.0, 419.0, 104.0, 27.0), 1.3)?;
    c.near(rect(690.0, 270.0, 560.0, 220.0))?;
    c.tab("View")?;
    c.wait(0.8)?;
    c.far()?;
    c.wait(0.9)
}

pub(super) fn past(c: &mut Camera) -> Result {
    open(c, 5, "Go back in time")?;
    c.near(rect(40.0, 140.0, 640.0, 440.0))?;
    c.say("Every change of a program is kept")?;
    for tile in ["Tile 2 in row 1", "Tile 8 in row 1"] {
        c.click_on(tile)?;
        c.wait(0.3)?;
    }
    c.far()?;
    c.click_on("Look back")?;
    c.wait(0.5)?;
    c.say("Step back through all of them")?;
    for _ in 0..16 {
        c.key(Key::Left)?;
        c.wait(0.12)?;
    }
    c.wait(0.5)?;
    c.say("And go on from any")?;
    c.click_on("Go on here")?;
    c.wait(0.5)?;
    c.click_on("Tile 5 in row 3")?;
    c.wait(1.2)
}
