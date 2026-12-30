//! Chapters about time, a counter with guests, and who can use it all.

use alovira::input::Key;
use alovira::prelude::*;

use super::super::camera::Camera;
use crate::capture::Result;

pub(super) fn time(c: &mut Camera) -> Result {
    let title = "Plan your days";
    c.studio.app.club.view = 2;
    c.chapter(title, "Club", (1, 1), vec2(560.0, 620.0))?;
    c.near(rect(30.0, 190.0, 620.0, 420.0))?;
    c.say("A month next to its week")?;
    c.click_on("20 May 2027")?;
    c.wait(0.9)?;
    c.click_on("12 May 2027")?;
    c.wait(0.6)?;
    c.near(rect(320.0, 190.0, 930.0, 440.0))?;
    c.say("What happens at the same time shares the room")?;
    c.click_on("Rescue drill")?;
    c.ring(rect(624.0, 300.0, 123.0, 160.0), 1.5)?;
    c.far()?;
    c.say("")?;
    c.click_on("Bakery")?;
    c.wait(0.7)?;
    c.say("A plan in bars, with today in it")?;
    c.near(rect(600.0, 440.0, 660.0, 240.0))?;
    c.glide(vec2(960.0, 552.0), 0.7)?;
    c.wait(1.0)?;
    c.far()?;
    c.wait(0.9)
}

pub(super) fn counter(c: &mut Camera) -> Result {
    let title = "For shops and counters";
    c.studio.app.bakery.page = 3;
    c.chapter(title, "Cinema", (3, 2), vec2(640.0, 600.0))?;
    c.say("Choose your seats")?;
    c.near(rect(440.0, 200.0, 600.0, 390.0))?;
    for seat in ["F5", "F6"] {
        c.click_on(seat)?;
        c.wait(0.2)?;
    }
    c.far()?;
    c.say("")?;
    c.tab("Counter")?;
    c.wait(0.5)?;
    c.say("A keyboard on the screen, in any language")?;
    c.click(vec2(400.0, 199.0))?;
    c.shortcut('a')?;
    c.key(Key::Backspace)?;
    c.near(rect(196.0, 160.0, 900.0, 490.0))?;
    for key in ["m", "a", "y", "a"] {
        c.click_on(key)?;
    }
    c.wait(0.3)?;
    c.near(rect(900.0, 140.0, 350.0, 240.0))?;
    c.say("Codes for tickets")?;
    let codes = (c.studio.place("Ticket")?, c.studio.place("Number")?);
    let right = codes.0.max.x.max(codes.1.max.x);
    c.ring(Rect::from_min_max(codes.0.min, vec2(right, codes.1.max.y)), 1.4)?;
    c.far()?;
    c.say("")?;
    c.tab("Posters")?;
    c.wait(0.5)?;
    c.say("Cut a picture to size")?;
    c.near(rect(196.0, 140.0, 700.0, 470.0))?;
    c.drag(vec2(552.0, 512.0), vec2(610.0, 560.0), 0.8)?;
    c.wait(0.4)?;
    c.far()?;
    c.say("")?;
    c.click_on("Bakery")?;
    c.wait(0.6)?;
    c.say("Colors of a blend, a curve, and a till")?;
    c.near(rect(216.0, 120.0, 700.0, 360.0))?;
    let (from, to) = (c.studio.find("Colors of the box 2")?, vec2(300.0, 347.0));
    c.drag(from, to, 0.8)?;
    let curve = c.studio.find("How the lid opens 1")?;
    c.drag(curve, curve + vec2(90.0, 70.0), 0.8)?;
    c.wait(0.4)?;
    c.far()?;
    c.wait(0.8)
}

pub(super) fn everyone(c: &mut Camera) -> Result {
    let title = "For everyone";
    c.finger = true;
    c.chapter(title, "Music", (0, 1), vec2(1000.0, 480.0))?;
    c.say("Lists fly when a finger throws them")?;
    c.throw(vec2(1000.0, 480.0), vec2(-260.0, 0.0))?;
    c.wait(0.9)?;
    c.throw(vec2(400.0, 480.0), vec2(220.0, 0.0))?;
    c.wait(0.9)?;
    c.finger = false;
    c.say("Everything can be done from the keyboard")?;
    c.click_on("Kite Season")?;
    c.near(rect(300.0, 80.0, 560.0, 270.0))?;
    for _ in 0..4 {
        c.key(Key::Tab)?;
        c.wait(0.35)?;
    }
    c.far()?;
    c.say("See how a page is put together")?;
    c.studio.h.ctx.set_inspecting(true);
    for at in [vec2(560.0, 192.0), vec2(394.0, 480.0), vec2(168.0, 210.0)] {
        c.glide(at, 0.7)?;
        c.wait(0.6)?;
    }
    c.studio.h.ctx.set_inspecting(false);
    c.wait(0.5)
}
