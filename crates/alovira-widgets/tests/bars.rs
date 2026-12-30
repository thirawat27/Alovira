//! Bars with tools and with what a program tells, used like a person would.

mod common;
mod person;

use alovira_core::{Icon, Ui, rect};
use alovira_widgets::*;
use common::Sim;

struct State {
    width: f32,
    grid: bool,
    clicks: Vec<usize>,
}

fn tools(width: f32) -> Sim<State> {
    let state = State { width, grid: false, clicks: Vec::new() };
    Sim::new(state, |ui: &mut Ui, s: &mut State| {
        let bar = Toolbar::new("Tools")
            .item(Icon::Undo, "Undo")
            .enabled(false)
            .separator()
            .item(Icon::Plus, "New")
            .labeled()
            .item(Icon::Copy, "Copy")
            .item(Icon::Check, "Grid")
            .on(s.grid);
        let clicked = ui.at(ui.id(), rect(0.0, 0.0, s.width, 60.0), |ui| bar.show(ui)).inner;
        s.grid ^= clicked == Some(3);
        s.clicks.extend(clicked);
    })
}

#[test]
fn tools_are_clicked_by_their_place() {
    let mut s = tools(600.0);
    s.click(s.rect("New").center());
    s.click(s.rect("Grid").center());
    assert_eq!(s.state.clicks, [1, 3], "a line has no number");
    assert_eq!(s.find("Grid").unwrap().toggled, Some(true));
    s.click(s.rect("Undo").center());
    assert_eq!(s.state.clicks.len(), 2, "it is disabled");
    assert!(s.find("More").is_none());
    s.rests();
}

#[test]
fn tools_without_room_are_in_a_menu() {
    let mut s = tools(150.0);
    assert!(s.find("Grid").is_none());
    s.click(s.rect("More").center());
    s.click(s.rect("Grid").center());
    assert_eq!(s.state.clicks, [3]);
    assert!(s.state.grid);
    s.click(s.rect("More").center());
    s.key(alovira_core::input::Key::Escape);
    assert!(s.find("Grid").is_none(), "Escape closes the menu");
    s.state.width = 600.0;
    s.idle(60);
    assert_eq!(s.find("Grid").unwrap().toggled, Some(true));
}

#[test]
fn both_sides_of_a_status_bar_are_seen() {
    let mut s = Sim::new((), |ui: &mut Ui, ()| {
        ui.at(ui.id(), rect(0.0, 0.0, 300.0, 100.0), |ui| {
            StatusBar::new().height(40.0).show(
                ui,
                |ui| ui.caption("Saved"),
                |ui| ui.caption("Line 7"),
            );
        });
    });
    let (a, b) = (s.rect("Saved"), s.rect("Line 7"));
    assert!(a.min.x < 20.0 && (b.max.x - 290.0).abs() < 1.0, "{a:?} {b:?}");
    for r in [a, b] {
        assert!((r.center().y - 20.0).abs() < 1.5, "{r:?}");
    }
    s.rests();
}

struct Page {
    width: f32,
    page: usize,
    bold: bool,
    done: Vec<&'static str>,
}

fn ribbon(width: f32) -> Sim<Page> {
    let state = Page { width, page: 0, bold: false, done: Vec::new() };
    Sim::new(state, |ui: &mut Ui, s: &mut Page| {
        let bar = Ribbon::new("Tools", &mut s.page)
            .tab("Home")
            .group("Clipboard")
            .large("paste", Icon::Plus, "Paste")
            .small("copy", Icon::Copy, "Copy")
            .small("cut", Icon::Close, "Cut")
            .enabled(false)
            .group("Letters")
            .small("bold", Icon::Check, "Bold")
            .on(s.bold)
            .large("color", Icon::Star, "Color")
            .tab("View")
            .group("Show")
            .large("grid", Icon::Eye, "Grid");
        let room = rect(0.0, 0.0, s.width, 300.0);
        let clicked = ui.at(ui.id(), room, |ui| {
            let clicked = bar.show(ui);
            ui.caption("Below");
            clicked
        });
        s.bold ^= clicked.inner == Some("bold");
        s.done.extend(clicked.inner);
    })
}

#[test]
fn tools_of_a_ribbon_tell_their_key() {
    let mut s = ribbon(600.0);
    for name in ["Paste", "Copy", "Cut", "Bold"] {
        s.click(s.rect(name).center());
    }
    assert_eq!(s.state.done, ["paste", "copy", "bold"], "one is disabled");
    assert_eq!(s.find("Bold").unwrap().toggled, Some(true));
    let small = [s.rect("Copy"), s.rect("Cut")];
    assert!(small[0].max.y <= small[1].min.y && small[0].min.x == small[1].min.x);
    assert!(s.rect("Below").min.y >= s.rect("Clipboard").max.y);
    s.rests();
}

#[test]
fn a_ribbon_has_pages() {
    let mut s = ribbon(600.0);
    assert!(s.find("Grid").is_none());
    s.click(s.rect("View").center());
    assert_eq!(s.state.page, 1);
    assert!(s.find("Paste").is_none());
    s.click(s.rect("Grid").center());
    assert_eq!(s.state.done, ["grid"]);
    s.state.page = 9;
    s.idle(60);
    assert!(s.find("Grid").is_some(), "a page that is not there shows the last one");
}

#[test]
fn groups_without_room_open_in_a_bubble() {
    let mut s = ribbon(230.0);
    assert!(s.find("Paste").is_some() && s.find("Bold").is_none());
    s.click(s.rect("Letters").center());
    s.click(s.rect("Bold").center());
    assert_eq!(s.state.done, ["bold"]);
    assert!(s.find("Bold").is_none(), "the bubble closes");
    s.state.width = 90.0;
    s.idle(60);
    assert!(s.find("Paste").is_none());
    s.click(s.rect("Clipboard").center());
    s.click(s.rect("Paste").center());
    assert_eq!(s.state.done, ["bold", "paste"]);
    s.rests();
}
