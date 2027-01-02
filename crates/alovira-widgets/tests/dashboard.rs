//! Arranges tiles like a person would.

mod common;
mod person;

use alovira_core::input::{Event, Key, Modifiers};
use alovira_core::{Id, Ui, Vec2, rect, vec2};
use alovira_widgets::{Dashboard, Tile, Widgets};
use common::Sim;

struct Page {
    tiles: Vec<Tile>,
    changes: u32,
    width: f32,
    clicks: u32,
}

fn page() -> Sim<Page> {
    let tiles = vec![
        Tile::new("Sales", 6, 2).at(0, 0),
        Tile::new("Visits", 6, 2).at(6, 0),
        Tile::new("Notes", 12, 1),
    ];
    Sim::new(Page { tiles, changes: 0, width: 760.0, clicks: 0 }, |ui: &mut Ui, p| {
        ui.at(Id::new("at"), rect(20.0, 20.0, p.width, 500.0), |ui| {
            let r = Dashboard::new("Home").show(ui, &mut p.tiles, |ui, t| {
                p.clicks += u32::from(ui.button(format!("Open {}", t.name)).clicked);
            });
            p.changes += u32::from(r.changed);
        });
    })
}

fn places(s: &Sim<Page>) -> Vec<[usize; 4]> {
    s.state.tiles.iter().map(|t| [t.x, t.y, t.width, t.height]).collect()
}

#[test]
fn a_tile_is_dragged_to_another_place() {
    let mut s = page();
    assert_eq!(places(&s), [[0, 0, 6, 2], [6, 0, 6, 2], [0, 2, 12, 1]]);
    let from = s.rect("Notes").center();
    s.pull(from, from - vec2(0.0, 150.0));
    assert_eq!(s.state.changes, 0, "not before it is let go");
    s.idle(60);
    assert!(s.rect("Sales").min.y > 80.0, "the others make room already");
    s.frame([Event::PointerUp]);
    s.idle(60);
    assert_eq!(places(&s), [[0, 1, 6, 2], [6, 1, 6, 2], [0, 0, 12, 1]]);
    assert_eq!(s.state.changes, 1);
    s.rests();
    // Escape takes it back.
    let from = s.rect("Notes").center();
    s.pull(from, from + vec2(0.0, 200.0));
    s.key(Key::Escape);
    s.frame([Event::PointerUp]);
    s.idle(60);
    assert_eq!((places(&s)[2], s.state.changes), ([0, 0, 12, 1], 1));
}

#[test]
fn a_corner_resizes() {
    let mut s = page();
    let corner = s.rect("Sales").max - Vec2::splat(8.0);
    s.drag(corner, corner + vec2(-190.0, 72.0));
    assert_eq!(places(&s), [[0, 0, 3, 3], [6, 0, 6, 2], [0, 3, 12, 1]]);
    assert!((s.rect("Sales").height() - 204.0).abs() < 1.0);
    s.rests();
}

#[test]
fn keys_move_and_resize() {
    let mut s = page();
    let id = s.find("Sales").expect("a tile").id;
    s.ctx.set_focus(Some(id));
    s.frame([Event::Modifiers(Modifiers { shift: true, ..Modifiers::default() })]);
    s.key(Key::Left);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.key(Key::Down);
    assert_eq!(places(&s), [[0, 3, 5, 2], [6, 0, 6, 2], [0, 2, 12, 1]]);
}

#[test]
fn what_is_in_a_tile_works() {
    let mut s = page();
    s.click(s.rect("Open Sales").center());
    s.click(s.rect("Sales").center());
    assert_eq!((s.state.clicks, s.state.changes), (1, 0));
    // Without room they lie below each other, and the arrangement is kept.
    s.state.width = 300.0;
    s.idle(90);
    let (a, b) = (s.rect("Sales"), s.rect("Visits"));
    assert!(b.min.y > a.max.y && (a.width() - 300.0).abs() < 1.0);
    s.drag(b.center(), b.center() + vec2(0.0, -200.0));
    assert_eq!(places(&s)[1], [6, 0, 6, 2]);
    s.state.tiles.clear();
    s.rests();
}

#[test]
fn fewer_columns_while_a_tile_is_held_do_no_harm() {
    let tiles = vec![Tile::new("Sales", 6, 2).at(0, 0), Tile::new("Visits", 6, 2).at(6, 0)];
    for corner in [true, false] {
        let mut s = Sim::new((tiles.clone(), 12), |ui: &mut Ui, (tiles, columns)| {
            ui.at(Id::new("at"), rect(20.0, 20.0, 760.0, 500.0), |ui| {
                Dashboard::new("Home").columns(*columns).show(ui, tiles, |_, _| {});
            });
        });
        let place = s.rect("Visits");
        let from = if corner { place.max - vec2(8.0, 8.0) } else { place.min + vec2(20.0, 8.0) };
        s.pull(from, from - vec2(100.0, 0.0));
        s.state.1 = 4;
        s.idle(3);
        assert!(s.state.0.iter().all(|t| t.x + t.width <= 4), "{:?}", s.state.0);
        s.frame([Event::PointerUp]);
        s.rests();
    }
}

#[test]
fn a_tile_goes_up_past_a_tall_one() {
    let mut s = page();
    let id = s.find("Notes").expect("a tile").id;
    s.ctx.set_focus(Some(id));
    s.key(Key::Up);
    assert_eq!(places(&s), [[0, 1, 6, 2], [6, 1, 6, 2], [0, 0, 12, 1]]);
}

#[test]
fn a_tile_goes_back_when_the_window_loses_the_focus() {
    let mut s = page();
    let before = places(&s);
    let from = s.rect("Notes").center();
    s.pull(from, from - vec2(0.0, 150.0));
    s.frame([Event::Focus(false)]);
    s.idle(60);
    assert_eq!((places(&s), s.state.changes), (before, 0));
}
