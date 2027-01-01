//! Selects and copies texts that are only there to be read.

mod common;
mod person;

use alovira_core::context::Command;
use alovira_core::input::{Event, Key, Modifiers, Touch};
use alovira_core::{Role, Ui, Vec2, vec2};
use alovira_widgets::{CodeBlock, RichText, Widgets};
use common::Sim;

#[derive(Default)]
struct Page {
    clicks: u32,
    note: String,
}

fn page(ui: &mut Ui, s: &mut Page) {
    ui.padded(20.0, |ui| {
        ui.selectable(|ui| {
            ui.heading("Order 1042");
            ui.label("It leaves on Monday.");
            s.clicks += u32::from(ui.button("Track").clicked);
            ui.add(RichText::new("Paid with ").bold("a card"));
            ui.table(&["Item", "Price"], &[["Bread", "40"]]);
            ui.add(CodeBlock::new("let a = 1;\nlet b = 2;"));
        });
        ui.text_field("Note", &mut s.note);
    });
}

fn start() -> Sim<Page> {
    let mut s = Sim::new(Page::default(), page);
    s.idle(5);
    s
}

fn with_keys(s: &mut Sim<Page>, key: char) -> Option<String> {
    let held = Modifiers { command: true, ctrl: true, ..Modifiers::default() };
    s.frame([Event::Modifiers(held), Event::Key(Key::Char(key))]);
    let copied = s.out.commands.iter().find_map(|c| match c {
        Command::Copy(text) => Some(text.clone()),
        _ => None,
    });
    s.frame([Event::Modifiers(Modifiers::default())]);
    copied
}

fn copied(s: &mut Sim<Page>) -> Option<String> {
    with_keys(s, 'c')
}

/// The left and the right end of something, in the middle of its height.
fn ends(s: &Sim<Page>, name: &str) -> (Vec2, Vec2) {
    let r = s.rect(name);
    (vec2(r.min.x + 0.5, r.center().y), vec2(r.max.x - 0.5, r.center().y))
}

#[test]
fn one_selection_goes_over_everything_but_buttons() {
    let mut s = start();
    let (from, to) = (ends(&s, "Order 1042").0, ends(&s, "Paid with a card").1);
    s.drag(from, to);
    let all = "Order 1042\nIt leaves on Monday.\nPaid with a card";
    assert_eq!(copied(&mut s).as_deref(), Some(all));
    // From below to above is the same.
    s.drag(to, from);
    assert_eq!(copied(&mut s).as_deref(), Some(all));
    let track = s.rect("Track").center();
    s.click(track);
    assert_eq!(s.state.clicks, 1);
    assert_eq!(copied(&mut s), None, "a press elsewhere ends it");
}

#[test]
fn two_clicks_take_a_word_and_three_a_paragraph() {
    let mut s = start();
    let r = s.rect("It leaves on Monday.");
    let at = vec2(r.min.x + 30.0, r.center().y);
    let click = |s: &mut Sim<Page>| {
        for e in [Event::PointerMoved(at), Event::PointerDown, Event::PointerUp] {
            s.frame([e]);
        }
    };
    click(&mut s);
    assert_eq!(copied(&mut s), None);
    click(&mut s);
    assert_eq!(copied(&mut s).as_deref(), Some("leaves"));
    click(&mut s);
    assert_eq!(copied(&mut s).as_deref(), Some("It leaves on Monday."));
}

#[test]
fn the_keys_take_everything_and_leave_fields_alone() {
    let mut s = start();
    let label = s.rect("It leaves on Monday.").center();
    s.click(label);
    with_keys(&mut s, 'a');
    let all = copied(&mut s).expect("something is selected");
    assert!(all.ends_with("Item\tPrice\nBread\t40\nlet a = 1;\nlet b = 2;"), "{all:?}");
    let field = s.rect("Note").center();
    s.click(field);
    s.frame([Event::Text("milk".into())]);
    with_keys(&mut s, 'a');
    assert_eq!(copied(&mut s).as_deref(), Some("milk"));
}

#[test]
fn code_is_selected_like_the_rest() {
    let mut s = start();
    let r = s.rect("let a = 1;\nlet b = 2;");
    s.drag(vec2(r.min.x + 2.0, r.min.y + 14.0), vec2(r.max.x - 60.0, r.max.y - 14.0));
    assert_eq!(copied(&mut s).as_deref(), Some("let a = 1;\nlet b = 2;"));
}

#[test]
fn a_finger_that_rests_copies_a_text() {
    let mut s = start();
    let at = s.rect("It leaves on Monday.").center();
    s.frame([Event::Touch(Touch::Down, at)]);
    s.idle(50);
    s.frame([Event::Touch(Touch::Up, at)]);
    s.idle(40);
    // The code has a button with this name.
    let all = s.out.access.as_ref().expect("it is on");
    let copy = all.iter().find(|n| n.name == "Copy" && n.role == Role::MenuItem);
    let copy = copy.expect("there is a menu").rect.center();
    s.frame([Event::Touch(Touch::Down, copy)]);
    s.idle(2);
    s.frame([Event::Touch(Touch::Up, copy)]);
    let mut found = None;
    for _ in 0..10 {
        found = found.or(s.out.commands.iter().find_map(|c| match c {
            Command::Copy(text) => Some(text.clone()),
            _ => None,
        }));
        s.idle(1);
    }
    assert_eq!(found.as_deref(), Some("It leaves on Monday."));
    s.rests();
}
