//! The menu of a field, which a finger opens by resting.

mod common;
mod person;

use alovira_core::context::Command;
use alovira_core::input::{Event, Touch};
use alovira_core::{Ui, Vec2};
use alovira_widgets::{MenuItem, ResponseExt, TextField};
use common::Sim;

fn touch(s: &mut Sim<String>, what: Touch, at: Vec2) {
    s.frame([Event::Touch(what, at)]);
}

fn tap(s: &mut Sim<String>, name: &str) {
    let at = s.rect(name).center();
    touch(s, Touch::Down, at);
    s.idle(2);
    touch(s, Touch::Up, at);
}

/// A page on which a finger rested on the field.
fn rested(text: &str, page: fn(&mut Ui, &mut String)) -> Sim<String> {
    let mut s = Sim::new(text.to_owned(), page);
    let at = s.rect("Name").center();
    touch(&mut s, Touch::Down, at);
    s.idle(50);
    touch(&mut s, Touch::Up, at);
    s.idle(40);
    s
}

fn offers(s: &Sim<String>) -> Vec<&'static str> {
    let all = ["Cut", "Copy", "Paste", "Select all", "Own"];
    all.into_iter().filter(|n| s.find(n).is_some()).collect()
}

fn field(ui: &mut Ui, text: &mut String) {
    ui.add(TextField::new("Name", text));
}

#[test]
fn a_finger_pastes() {
    let mut s = rested("", field);
    assert!(s.ctx.wants_keyboard(), "lifting the finger keeps the keyboard");
    assert!(s.out.text_caret.is_some());
    assert_eq!(offers(&s), ["Paste"]);
    tap(&mut s, "Paste");
    let asks = s.out.commands.iter().filter(|c| matches!(c, Command::Paste)).count();
    assert_eq!(asks, 1);
    s.frame([Event::Paste("สวัสดี".into())]);
    assert_eq!(s.state, "สวัสดี");
    s.idle(60);
    assert!(s.ctx.wants_keyboard());
    assert!(offers(&s).is_empty(), "it closed");
}

#[test]
fn a_finger_cuts_and_copies_everything() {
    let mut s = rested("one two", field);
    assert_eq!(offers(&s), ["Paste", "Select all"]);
    tap(&mut s, "Select all");
    s.idle(30);
    assert_eq!(offers(&s), ["Cut", "Copy", "Paste"]);
    tap(&mut s, "Cut");
    assert!(matches!(&s.out.commands[..], [Command::Copy(t)] if t == "one two"));
    assert_eq!(s.state, "");
}

#[test]
fn some_fields_offer_less() {
    let mut s = rested("secret", |ui, t| _ = ui.add(TextField::new("Name", t).password()));
    tap(&mut s, "Select all");
    s.idle(30);
    assert_eq!(offers(&s), ["Paste"], "a password is not copied");

    let fixed: fn(&mut Ui, &mut String) = |ui, t| _ = ui.add(TextField::new("Name", t).read_only());
    let mut s = rested("fixed", fixed);
    assert_eq!(offers(&s), ["Select all"]);
    tap(&mut s, "Select all");
    s.idle(30);
    assert_eq!(offers(&s), ["Copy"]);
    assert!(offers(&rested("", fixed)).is_empty());
}

#[test]
fn a_menu_of_the_program_comes_first() {
    let s = rested("text", |ui, t| {
        let r = ui.add(TextField::new("Name", t));
        r.context_menu(ui, |ui| _ = ui.add(MenuItem::new("Own")));
    });
    assert_eq!(offers(&s), ["Own"]);
}

#[test]
fn a_mouse_opens_no_menu() {
    let mut s = Sim::new("text".to_owned(), field);
    let at = s.rect("Name").center();
    s.frame([Event::PointerMoved(at), Event::SecondaryClick]);
    s.idle(40);
    assert!(offers(&s).is_empty());
}
