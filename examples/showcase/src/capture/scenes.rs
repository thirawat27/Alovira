//! What the pictures of the showcase show.

use std::fmt::Write as _;

use alovira::input::{Event, Key};
use alovira::prelude::*;

use super::{Result, Studio, file_name, pages};
use crate::apps::bakery::Bakery;
use crate::apps::cinema::Cinema;
use crate::apps::club::Club;
use crate::apps::files;
use crate::apps::nursery::Nursery;
use crate::apps::photos::Photos;
use crate::apps::pieces::{GROUPS, Pieces};
use crate::apps::waterworks::Waterworks;
use crate::shell::wear;

/// Every page in light and dark. Returns what each one cost.
pub(super) fn every_page(s: &mut Studio<'_>) -> Result<String> {
    let mut report = format!("{}, 1180 x 800 points at 1.5\n", s.h.describe());
    for (page, wallpaper) in pages() {
        for (look, name) in [(1, "light"), (2, "dark")] {
            s.app.appearance = look;
            s.open(page, wallpaper)?;
            s.save(&format!("{}-{name}", file_name(page)))?;
        }
        let rests = s.h.settle(&mut s.app, 3.0);
        let p = s.h.ctx.performance;
        writeln!(
            report,
            "{page:10} UI {:5.2} ms  encode {:5.2} ms  passes {:2}  glass {:2}  shapes {:4}  {}",
            p.ui_ms,
            p.encode_ms,
            p.passes,
            p.glass,
            p.shapes,
            if rests { "rests" } else { "KEEPS DRAWING" }
        )?;
    }
    s.app.appearance = 0;
    Ok(report)
}

pub(super) fn music_and_messages(s: &mut Studio<'_>) -> Result {
    s.open("Music", 0)?;
    s.click_on("Nine Evenings")?;
    s.save_after(6, "still-record-on-its-way")?;
    s.save_after(60, "still-record")?;
    // The time changes once a second, and nothing is drawn in between.
    s.rests("a playing song")?;
    // The first two records on the shelf wait for their turn.
    for name in ["Monsoon Radio", "Umbrella Street"] {
        let cover = s.place(name)?;
        s.click(vec2(cover.max.x - 23.0, cover.min.y + 23.0));
        s.frames(8);
    }
    s.save("still-queue-opening")?;
    s.save_after(60, "still-queue")?;
    s.rests("a queue")?;

    s.open("Messages", 1)?;
    s.click_on("Message")?;
    s.send([Event::Text("The map is on its way".into())]);
    s.key(Key::Enter);
    s.save_after(8, "still-sending")?;
    s.save_after(50, "still-answer")
}

pub(super) fn icons(s: &mut Studio<'_>) -> Result {
    s.app.files.view = files::ICONS;
    for (look, name) in [(1, "light"), (2, "dark")] {
        s.app.appearance = look;
        s.open("Files", 5)?;
        s.save(&format!("still-icons-{name}"))?;
    }
    s.click_on("Search icons")?;
    s.send([Event::Text("document".into())]);
    s.save_after(60, "still-icons-found")?;
    s.send([Event::Text(" nowhere".into())]);
    s.save_after(60, "still-icons-none")?;
    s.app.files = Default::default();
    s.app.files.view = files::LOG;
    for (look, name) in [(1, "light"), (2, "dark")] {
        s.app.appearance = look;
        s.open("Files", 5)?;
        s.save(&format!("still-log-{name}"))?;
    }
    s.click_on("Battery at 20 %")?;
    s.save_after(30, "still-log-open")?;
    s.click_on("Live")?;
    s.save_after(50, "still-log-live")?;
    let middle = vec2(590.0, 400.0);
    s.send([Event::PointerMoved(middle), Event::Scroll(vec2(0.0, 5000.0))]);
    s.save_after(100, "still-log-up")?;
    s.click_on("Live")?;
    s.rests("a log")?;
    s.app.files = Default::default();
    s.app.appearance = 0;
    Ok(())
}

pub(super) fn weather_and_photos(s: &mut Studio<'_>) -> Result {
    s.open("Weather", 3)?;
    s.click_on("Add")?;
    s.save_after(70, "still-sheet")?;
    s.key(Key::Escape);

    s.open("Photos", 4)?;
    s.click_on("Share")?;
    s.save_after(7, "still-split-opening")?;
    s.save_after(60, "still-split")?;
    s.click_on("More")?;
    s.save_after(60, "still-menu")?;
    s.click_on("Delete")?;
    s.save_after(60, "still-alert")?;
    s.click_on("Delete")?;
    s.save_after(50, "still-toast")
}

pub(super) fn moving_tasks(s: &mut Studio<'_>) -> Result {
    s.open("Tasks", 0)?;
    let (from, to) = (s.find("Choose a venue")?, s.find("Compare caterers")?);
    s.pull(from, to + vec2(0.0, 60.0));
    s.save_after(20, "still-drag")?;
    s.send([Event::PointerUp]);
    s.save_after(8, "still-drop")?;
    s.frames(90);
    let from = s.find("Call the printer")?;
    s.pull(from, from + vec2(6.0, 110.0));
    s.save_after(20, "still-reorder")
}

pub(super) fn popups(s: &mut Studio<'_>) -> Result {
    s.open("Settings", 2)?;
    s.send([Event::PointerMoved(vec2(590.0, 400.0)), Event::Scroll(vec2(0.0, -670.0))]);
    s.save_after(60, "still-rhythm")?;
    s.click_on("Reduce motion")?;
    s.save_after(3, "still-rhythm-closing")?;
    s.click_on("Reduce motion")?;
    s.send([Event::Scroll(vec2(0.0, 1000.0))]);
    s.h.settle(&mut s.app, 1.0);
    s.click_on("Accent color")?;
    s.save_after(60, "still-color")?;
    s.key(Key::Escape);
    s.h.settle(&mut s.app, 1.0);
    s.click_on("Look")?;
    s.save_after(60, "still-look")?;
    s.key(Key::Escape);

    s.open("Tasks", 0)?;
    s.click_on("Day of the party")?;
    s.save_after(60, "still-calendar")?;
    s.key(Key::Escape);
    s.frames(60);
    s.click_on("Focus timer, 4")?;
    s.save_after(60, "still-timer")?;
    s.key(Key::Escape);
    s.app.noting = true;
    s.frames(60);
    s.app.commands = true;
    s.frames(60);
    s.send([Event::Text("made".into())]);
    s.save_after(30, "still-commands")?;
    s.key(Key::Escape);
    Ok(())
}

/// What opens on the way from the first page of an order to the last.
fn order(s: &mut Studio<'_>) -> Result {
    s.app.nursery.view = 1;
    s.open("Nursery", 4)?;
    s.click_on("Where to")?;
    s.frames(60);
    s.send([Event::Text("chi".into())]);
    s.save_after(60, "still-combo-box")?;
    s.key(Key::Escape);
    s.frames(60);
    s.click_on("Days that suit you")?;
    s.save_after(60, "still-date-range")?;
    s.key(Key::Escape);
    s.frames(60);
    s.click_on("Such as in the evening")?;
    s.send([Event::Text("in".into())]);
    s.save_after(60, "still-autocomplete")?;
    s.key(Key::Escape);
    s.frames(60);
    s.click_on("When we may call")?;
    s.save_after(60, "still-multi-select")?;
    s.key(Key::Escape);
    s.frames(60);
    s.click_on("Continue")?;
    s.frames(30);
    s.click_on("Code from the message")?;
    s.send([Event::Text("71".into())]);
    s.save_after(60, "still-payment")?;
    s.click_on("Continue")?;
    s.save_after(60, "still-packing")?;
    for _ in 0..3 {
        s.click_on("Back")?;
        s.frames(30);
    }
    s.save_after(60, "still-wishes")?;
    s.click_on("Continue")?;
    Ok(())
}

/// A panel of the desk on its way to another place.
fn desk(s: &mut Studio<'_>) -> Result {
    s.app.nursery.view = 3;
    s.open("Nursery", 4)?;
    let (from, to) = (s.find("Sales")?, s.place("Greenhouse")?.center());
    s.pull(from, to + vec2(40.0, 210.0));
    s.save_after(30, "still-dock")?;
    s.send([Event::PointerUp]);
    s.save_after(60, "still-docked")?;
    Ok(())
}

/// Every view of the shop for plants, and what opens in it.
pub(super) fn nursery(s: &mut Studio<'_>) -> Result {
    s.app.noting = false;
    for (look, name) in [(1, "light"), (2, "dark")] {
        s.app.appearance = look;
        for (view, part) in [(1, "order"), (2, "status"), (3, "desk"), (4, "guide")] {
            s.app.nursery.view = view;
            s.open("Nursery", 4)?;
            s.save(&format!("nursery-{part}-{name}"))?;
        }
    }
    order(s)?;
    desk(s)?;
    s.app.nursery = Nursery::default();
    s.app.appearance = 0;
    Ok(())
}

/// The views of the club that no other picture shows, each with its name.
const CLUB: [(usize, &str); 5] =
    [(1, "members"), (2, "calendar"), (3, "boathouse"), (4, "join"), (5, "help")];

/// Every view of the club, and what is known about a member.
pub(super) fn club(s: &mut Studio<'_>) -> Result {
    for (look, name) in [(1, "light"), (2, "dark")] {
        s.app.appearance = look;
        for (view, part) in CLUB {
            s.app.club.view = view;
            s.open("Club", 1)?;
            s.save(&format!("club-{part}-{name}"))?;
        }
    }
    s.app.club.view = 1;
    s.open("Club", 1)?;
    s.click_on("Suda Klinhom")?;
    s.save_after(60, "still-drawer")?;
    s.rests("a drawer")?;
    s.app.club = Club::default();
    around_the_club(s)?;
    s.app.appearance = 0;
    Ok(())
}

/// The pages of the bakery, each with its name.
const BAKERY: [&str; 5] = ["orders", "numbers", "sign", "looks", "evenings"];

/// Every page of the bakery, and what lies over them.
pub(super) fn bakery(s: &mut Studio<'_>) -> Result {
    for (look, name) in [(1, "light"), (2, "dark")] {
        s.app.appearance = look;
        for (page, part) in BAKERY.into_iter().enumerate() {
            s.app.bakery.page = page;
            s.open("Bakery", 3)?;
            s.save(&format!("bakery-{part}-{name}"))?;
            // The sign has a line of text that goes past.
            if part != "sign" {
                s.rests(part)?;
            }
        }
    }
    s.app.appearance = 0;
    s.app.bakery = Bakery::default();
    s.open("Bakery", 3)?;
    s.click_on("New order")?;
    s.save_after(60, "still-speed-dial")?;
    s.click_on("Cupcakes")?;
    s.frames(60);
    let (from, to) = (s.find("Two sourdoughs")?, s.find("Pretzels")?);
    s.pull(from, to + vec2(0.0, 30.0));
    s.save_after(30, "still-board")?;
    s.send([Event::PointerUp]);
    s.app.bakery.page = 3;
    s.open("Bakery", 3)?;
    s.click_on("Picture on the box")?;
    s.save_after(60, "still-icon-picker")?;
    s.app.bakery.page = 4;
    s.open("Bakery", 3)?;
    s.click_on("Moons")?;
    s.save_after(60, "still-gallery")?;
    s.rests("a large picture")?;
    s.key(Key::Escape);
    s.app.bakery = Bakery::default();
    Ok(())
}

/// The pages of the waterworks, each with its name.
const WATERWORKS: [&str; 6] = ["flow", "numbers", "city", "pumps", "rules", "report"];

/// Opens a page of the waterworks and waits for what other threads do.
fn water(s: &mut Studio<'_>, page: usize) -> Result {
    s.app.waterworks.page = page;
    s.open("Waterworks", 4)?;
    for _ in 0..200 {
        s.frames(1);
        std::thread::sleep(std::time::Duration::from_millis(if page == 2 { 10 } else { 0 }));
    }
    s.rests(WATERWORKS[page])
}

/// Every page of the waterworks, small and large, and what can be done there.
pub(super) fn waterworks(s: &mut Studio<'_>) -> Result {
    for (look, name) in [(1, "light"), (2, "dark")] {
        s.app.appearance = look;
        for (page, part) in WATERWORKS.into_iter().enumerate() {
            water(s, page)?;
            s.save(&format!("waterworks-{part}-{name}"))?;
        }
    }
    s.app.appearance = 0;
    water(s, 0)?;
    let from = s.find("Tank")?;
    s.pull(from, from + vec2(60.0, 40.0));
    s.save_after(30, "still-node")?;
    s.send([Event::PointerUp]);
    water(s, 1)?;
    let from = s.place("Hardness")?;
    // Above the chart is the title of its tile.
    s.pull(from.min + vec2(from.width() * 0.7, -28.0), from.min + vec2(-160.0, 30.0));
    s.save_after(30, "still-tile")?;
    s.send([Event::PointerUp]);
    water(s, 2)?;
    s.click_on("Water tower")?;
    s.save_after(60, "still-map")?;
    let middle = s.place("City")?.center();
    s.send([Event::PointerMoved(middle)]);
    s.send([Event::Scroll(vec2(0.0, 700.0))]);
    water(s, 2)?;
    s.save("still-map-near")?;
    s.app.waterworks = Waterworks::default();
    s.h.resize(620, 1200, 1.5);
    for (page, part) in WATERWORKS.into_iter().enumerate() {
        water(s, page)?;
        s.save(&format!("narrow-waterworks-{part}"))?;
    }
    s.h.resize(1770, 1200, 1.5);
    s.app.waterworks = Waterworks::default();
    Ok(())
}

/// The pages of the cinema, each with its name.
const CINEMA: [&str; 7] = ["seats", "counter", "takings", "guests", "crew", "posters", "printer"];

/// Every page of the cinema, small and large, and what can be done there.
pub(super) fn cinema(s: &mut Studio<'_>) -> Result {
    let open = |s: &mut Studio<'_>, page: usize| {
        s.app.cinema.page = page;
        s.open("Cinema", 3)?;
        s.rests(CINEMA[page])
    };
    for (look, name) in [(1, "light"), (2, "dark")] {
        s.app.appearance = look;
        for (page, part) in CINEMA.into_iter().enumerate() {
            open(s, page)?;
            s.save(&format!("cinema-{part}-{name}"))?;
        }
    }
    s.app.appearance = 0;
    open(s, 0)?;
    s.click_on("Show")?;
    s.save_after(60, "still-cascade")?;
    s.key(Key::Escape);
    open(s, 1)?;
    s.click_on("ไทย")?;
    s.save_after(30, "still-keyboard")?;
    open(s, 2)?;
    let flow = s.place("Where it goes")?;
    s.send([Event::PointerMoved(flow.min.lerp(flow.max, 0.3))]);
    s.save_after(90, "still-flow")?;
    let waiting = s.place("Waiting at the counter")?;
    s.send([Event::PointerMoved(waiting.min.lerp(waiting.max, 0.6))]);
    s.save_after(90, "still-boxes")?;
    s.app.cinema = Cinema::default();
    s.h.resize(620, 1200, 1.5);
    for (page, part) in CINEMA.into_iter().enumerate() {
        open(s, page)?;
        s.save(&format!("narrow-cinema-{part}"))?;
    }
    s.h.resize(1770, 1200, 1.5);
    s.app.cinema = Cinema::default();
    Ok(())
}

/// Every group of the pieces in each look and size, and what can be done there.
pub(super) fn pieces(s: &mut Studio<'_>) -> Result {
    let open = |s: &mut Studio<'_>, group: usize| {
        s.app.pieces.group = group;
        s.open("Pieces", 3)
    };
    let every = |s: &mut Studio<'_>, size: &str| -> Result {
        for (group, (name, _)) in GROUPS.into_iter().enumerate() {
            open(s, group)?;
            s.save(&format!("pieces-{}-{size}", file_name(name)))?;
        }
        Ok(())
    };
    for (look, name) in [(1, "light"), (2, "dark")] {
        s.app.appearance = look;
        every(s, name)?;
    }
    s.app.appearance = 1;
    open(s, 1)?;
    for (button, name) in [("Add an emoji", "emojis"), ("Week", "week"), ("Room", "tree")] {
        s.click_on(button)?;
        s.save_after(40, &format!("still-{name}"))?;
        s.key(Key::Escape);
        s.frames(40);
    }
    open(s, 4)?;
    s.click_on("Average")?;
    s.save_after(40, "still-formula")?;
    s.click_on("View")?;
    s.save_after(40, "still-ribbon")?;
    open(s, 5)?;
    s.click_on("Look back")?;
    for _ in 0..9 {
        s.key(Key::Left);
        s.frames(4);
    }
    s.save_after(40, "still-past")?;
    s.key(Key::Escape);
    open(s, 0)?;
    s.click_on("Allow")?;
    s.click_on("Ask about your trip")?;
    s.send([Event::Text("And back on Sunday?".into())]);
    s.key(Key::Enter);
    s.save_after(60, "still-conversation")?;
    s.app.pieces = Pieces::default();
    s.h.resize(1140, 900, 1.5);
    every(s, "small")?;
    s.h.resize(620, 1200, 1.5);
    every(s, "narrow")?;
    s.h.resize(1770, 1200, 1.5);
    let before = s.h.ctx.theme.clone();
    wear(&mut s.h.ctx, &Style::ALL[1]);
    every(s, "flat")?;
    s.h.ctx.theme = before;
    s.app.appearance = 0;
    s.app.pieces = Pieces::default();
    Ok(())
}

/// What only shows up when somebody does something in the club.
fn around_the_club(s: &mut Studio<'_>) -> Result {
    s.open("Club", 1)?;
    s.app.club.tour = Some(1);
    s.save_after(60, "still-tour")?;
    s.rests("a tour")?;
    s.app.club.tour = None;
    s.app.club.view = 2;
    s.open("Club", 1)?;
    let at = s.find("Felix Brandt")?;
    s.send([Event::PointerMoved(at)]);
    s.save_after(60, "still-hover-card")?;
    for (look, name) in [(1, "light"), (2, "dark")] {
        s.app.appearance = look;
        s.app.club.view = 3;
        s.open("Club", 1)?;
        // The rest of the shed.
        s.send([Event::PointerMoved(vec2(300.0, 500.0))]);
        s.send([Event::Scroll(vec2(0.0, -900.0))]);
        s.save_after(90, &format!("still-shed-{name}"))?;
    }
    s.app.appearance = 0;
    s.app.club = Club::default();
    Ok(())
}

/// Pages with stronger colors, and what the inspector tells about one.
pub(super) fn more_contrast(s: &mut Studio<'_>) -> Result {
    s.h.ctx.theme.increase_contrast = true;
    for (look, name) in [(1, "light"), (2, "dark")] {
        s.app.appearance = look;
        for (page, wallpaper) in [("Nursery", 4), ("Settings", 2)] {
            s.open(page, wallpaper)?;
            s.save(&format!("contrast-{}-{name}", file_name(page)))?;
        }
    }
    s.h.ctx.theme.increase_contrast = false;
    s.app.appearance = 0;
    s.open("Nursery", 4)?;
    s.h.ctx.set_inspecting(true);
    let at = s.find("Kind")?;
    s.send([Event::PointerMoved(at)]);
    s.save_after(30, "still-inspector")?;
    s.h.ctx.set_inspecting(false);
    Ok(())
}

/// Every page as it is for those who read from the right.
pub(super) fn mirrored(s: &mut Studio<'_>) -> Result {
    s.h.ctx.theme.right_to_left = true;
    for (page, wallpaper) in pages() {
        s.open(page, wallpaper)?;
        s.save(&format!("mirrored-{}", file_name(page)))?;
    }
    s.h.ctx.theme.right_to_left = false;
    Ok(())
}

/// The settings made of everything but glass, which is on the other pictures.
pub(super) fn every_finish(s: &mut Studio<'_>) -> Result {
    for (name, finish) in Finish::ALL.iter().skip(1) {
        s.h.ctx.theme = s.h.ctx.theme.clone().made_of(*finish);
        for (look, dark) in [(1, "light"), (2, "dark")] {
            s.app.appearance = look;
            s.open("Settings", 2)?;
            s.save(&format!("made-of-{}-{dark}", name.to_lowercase()))?;
        }
    }
    s.app.appearance = 0;
    s.h.ctx.theme = s.h.ctx.theme.clone().made_of(Finish::GLASS);
    Ok(())
}

/// Some pages in every style but glass, which is on the other pictures.
pub(super) fn every_style(s: &mut Studio<'_>) -> Result {
    let before = s.h.ctx.theme.clone();
    for style in Style::ALL.iter().skip(1) {
        wear(&mut s.h.ctx, style);
        let style = file_name(style.name);
        for (look, dark) in [(1, "light"), (2, "dark")] {
            s.app.appearance = look;
            for page in ["Settings", "Nursery", "Files", "Music", "Tasks"] {
                s.open(page, 2)?;
                s.save(&format!("style-{style}-{}-{dark}", file_name(page)))?;
            }
            s.app.bakery.page = 1;
            s.open("Bakery", 2)?;
            s.save(&format!("style-{style}-bakery-{dark}"))?;
        }
        s.app.bakery = Bakery::default();
        s.app.appearance = 1;
        s.open("Files", 2)?;
        s.click_on("Sort")?;
        s.save_after(60, &format!("style-{style}-menu"))?;
        s.key(Key::Escape);
        s.open("Photos", 2)?;
        s.click_on("More")?;
        s.frames(60);
        s.click_on("Delete")?;
        s.save_after(60, &format!("style-{style}-alert"))?;
        s.key(Key::Escape);
        s.frames(60);
    }
    s.app.appearance = 0;
    s.h.ctx.theme = before;
    Ok(())
}

/// Corners that are cut, scooped and round, with lines around what is made of glass.
pub(super) fn every_corner(s: &mut Studio<'_>) -> Result {
    // The first frame sets the usual look.
    s.open("Settings", 2)?;
    let before = s.h.ctx.theme.clone();
    let gold = Color::hex(0xC59B3A);
    for (name, shape, line) in [
        ("cut", CornerShape::Cut, 1.5),
        ("scoop", CornerShape::Scoop, 0.0),
        ("round", CornerShape::Round, 3.0),
    ] {
        let mut theme = before.clone().bordered(line, gold, gold);
        theme.corner_shape = shape;
        s.h.ctx.theme = theme;
        for (look, dark) in [(1, "light"), (2, "dark")] {
            s.app.appearance = look;
            for page in ["Settings", "Nursery", "Files"] {
                s.open(page, 2)?;
                s.save(&format!("corners-{name}-{}-{dark}", file_name(page)))?;
            }
        }
        s.app.appearance = 1;
        s.open("Files", 2)?;
        s.click_on("Sort")?;
        s.save_after(60, &format!("corners-{name}-menu"))?;
        s.key(Key::Escape);
        s.frames(60);
    }
    s.app.appearance = 0;
    s.h.ctx.theme = before;
    Ok(())
}

/// Square corners and other colors, with the texts of the widgets in Thai, and a tilted picture.
pub(super) fn own_theme(s: &mut Studio<'_>) -> Result {
    s.open("Photos", 0)?;
    for (slider, by) in [("Tilt", 60.0), ("Size", -40.0)] {
        let at = s.find(slider)?;
        s.pull(at, at + vec2(by, 0.0));
        s.send([Event::PointerUp]);
    }
    s.save_after(60, "photos-tilted")?;
    s.app.photos = Photos::default();
    let before = s.h.ctx.theme.clone();
    let t = &mut s.h.ctx.theme;
    (t.roundness, t.words, t.accent) = (0.25, &Words::THAI, Color::hex(0xB4552D));
    t.font = Some("Georgia".into());
    [t.success, t.danger] = [Color::hex(0x5E7F3A), Color::hex(0x9C2F2F)];
    for (look, name) in [(1, "light"), (2, "dark")] {
        s.app.appearance = look;
        for (page, wallpaper) in [("Nursery", 4), ("Settings", 2)] {
            s.open(page, wallpaper)?;
            s.save(&format!("own-{}-{name}", file_name(page)))?;
        }
        for (view, what) in [(2, "calendar"), (3, "boathouse")] {
            s.app.club.view = view;
            s.open("Club", 1)?;
            s.save(&format!("own-club-{what}-{name}"))?;
        }
        for (page, part) in BAKERY.into_iter().enumerate() {
            s.app.bakery.page = page;
            s.open("Bakery", 3)?;
            s.save(&format!("own-bakery-{part}-{name}"))?;
        }
        s.app.bakery = Bakery::default();
        s.app.club = Club::default();
        s.open("Club", 1)?;
        s.app.club.tour = Some(1);
        s.save_after(60, &format!("own-tour-{name}"))?;
        s.app.club = Club::default();
    }
    s.app.appearance = 0;
    s.h.ctx.theme = before;
    Ok(())
}

pub(super) fn small_window(s: &mut Studio<'_>) -> Result {
    s.h.resize(1140, 900, 1.5);
    for (page, _) in pages() {
        s.open(page, 0)?;
        s.save(&format!("small-{}", file_name(page)))?;
    }
    for (view, part) in [(1, "order"), (2, "status"), (3, "desk"), (4, "guide")] {
        s.app.nursery.view = view;
        s.open("Nursery", 4)?;
        s.save(&format!("small-nursery-{part}"))?;
    }
    for (view, part) in CLUB {
        s.app.club.view = view;
        s.open("Club", 1)?;
        s.save(&format!("small-club-{part}"))?;
    }
    for (page, part) in BAKERY.into_iter().enumerate() {
        s.app.bakery.page = page;
        s.open("Bakery", 3)?;
        s.save(&format!("small-bakery-{part}"))?;
    }
    // As wide as a phone.
    s.h.resize(620, 1200, 1.5);
    for (page, part) in BAKERY.into_iter().enumerate() {
        s.app.bakery.page = page;
        s.open("Bakery", 3)?;
        s.save(&format!("narrow-bakery-{part}"))?;
    }
    s.h.resize(1140, 900, 1.5);
    s.app.files.view = files::ICONS;
    s.open("Files", 0)?;
    s.save("small-icons")?;
    s.app.files.view = files::LOG;
    s.open("Files", 0)?;
    s.save("small-log")?;
    s.app.commands = true;
    s.save_after(60, "small-commands")
}
