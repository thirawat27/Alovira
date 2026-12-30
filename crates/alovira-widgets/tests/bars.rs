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
