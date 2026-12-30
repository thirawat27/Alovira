//! Going back through the states of a program.

mod common;
mod person;

use alovira_core::Ui;
use alovira_core::input::Key;
use alovira_widgets::*;
use common::Sim;

type State = (Rewind<u32>, u32);

fn page(ui: &mut Ui, (past, count): &mut State) {
    past.show(ui, count, |ui, count| {
        if ui.button("More").clicked {
            *count += 1;
        }
        ui.label(format!("Count {count}"));
    });
}

/// Clicked three times, and the past is open.
fn opened(past: Rewind<u32>) -> Sim<State> {
    let mut s = Sim::new((past, 0), page);
    for _ in 0..3 {
        s.click(s.rect("More").center());
    }
    s.state.0.set_open(true);
    s.idle(30);
    s
}

#[test]
fn it_steps_through_every_state() {
    let mut s = opened(Rewind::new());
    assert_eq!(s.state.0.len(), 4, "only frames that changed something");
    assert!(s.find("Count 3").is_some());
    s.key(Key::Left);
    s.click(s.rect("Previous").center());
    assert!(s.find("Count 1").is_some());
    s.key(Key::Right);
    assert!(s.find("Count 2").is_some());
    for _ in 0..9 {
        s.key(Key::Left);
    }
    assert!(s.find("Count 0").is_some(), "it stops at the first");
    s.rests();
}

#[test]
fn the_past_takes_no_input_and_leaves_the_present_alone() {
    let mut s = opened(Rewind::new());
    s.key(Key::Left);
    s.click(s.rect("More").center());
    assert!(s.find("Count 2").is_some());
    assert_eq!((s.state.0.len(), s.state.1), (4, 3));
    s.key(Key::Escape);
    assert!(!s.state.0.is_open() && s.find("Count 3").is_some());
    s.click(s.rect("More").center());
    assert_eq!(s.state.1, 4, "it takes input again");
}

#[test]
fn it_goes_on_from_the_past() {
    let mut s = opened(Rewind::new());
    s.key(Key::Left);
    s.key(Key::Left);
    s.click(s.rect("Go on here").center());
    assert_eq!((s.state.0.len(), s.state.1), (2, 1), "what came later is gone");
    s.click(s.rect("More").center());
    assert_eq!((s.state.0.len(), s.state.1), (3, 2));
}

#[test]
fn it_forgets_the_oldest_first() {
    let mut s = opened(Rewind::new().limit(2));
    assert_eq!(s.state.0.len(), 2);
    s.key(Key::Left);
    s.key(Key::Left);
    assert!(s.find("Count 2").is_some());
    s.state.0.forget();
    assert!(s.state.0.is_empty() && !s.state.0.is_open());
    s.state.0.set_open(true);
    assert!(!s.state.0.is_open(), "there is nothing to show");
    s.idle(2);
    assert_eq!(s.state.0.len(), 1);
}

#[test]
fn one_state_is_enough() {
    let mut s = Sim::new((Rewind::new(), 7), page);
    s.state.0.set_open(true);
    s.idle(10);
    s.key(Key::Right);
    s.key(Key::Left);
    assert!(s.find("Count 7").is_some());
    s.click(s.rect("Leave").center());
    assert!(!s.state.0.is_open());
}
