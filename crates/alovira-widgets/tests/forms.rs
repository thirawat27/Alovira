//! Fills in forms like a person would.

mod common;
mod person;

use alovira_core::input::{Event, Key};
use alovira_core::{Color, Id, Ui, rect, vec2};
use alovira_widgets::{DragValue, Form, PropertyGrid, Rule, TextField, Widgets};
use common::Sim;

#[derive(Default)]
struct Person {
    name: String,
    email: String,
    agrees: bool,
    sent: u32,
}

fn form() -> Sim<Person> {
    Sim::new(Person::default(), |ui: &mut Ui, p| {
        ui.at(Id::new("at"), rect(20.0, 20.0, 400.0, 500.0), |ui| {
            let send = Form::new("Sign up").show(ui, |f| {
                let name = TextField::new("First and last", &mut p.name);
                f.text("Name", name, &[Rule::Needed, Rule::Least(3)]);
                f.text("Email", TextField::new("", &mut p.email), &[Rule::Email]);
                let missing = if p.agrees { "" } else { "Please agree" };
                f.other("", missing, |ui| ui.checkbox("I agree", &mut p.agrees));
                f.submit("Send")
            });
            p.sent += u32::from(send);
        });
    })
}

fn write(s: &mut Sim<Person>, field: &str, text: &str) {
    s.click(s.rect(field).center());
    s.frame([Event::Text(text.into())]);
    s.idle(3);
}

#[test]
fn mistakes_show_once_a_field_was_left() {
    let mut s = form();
    write(&mut s, "Name", "Ab");
    assert!(s.find("At least 3 characters").is_none(), "not while one is still typing");
    s.key(Key::Tab);
    assert!(s.find("At least 3 characters").is_some());
    assert!(s.find("This is no email address").is_none());
    write(&mut s, "Name", "c");
    assert!(s.find("At least 3 characters").is_none());
    s.ctx.set_focus(None);
    s.rests();
}

#[test]
fn it_is_only_sent_when_all_is_right() {
    let mut s = form();
    write(&mut s, "Email", "nobody");
    s.click(s.rect("Send").center());
    assert_eq!(s.state.sent, 0);
    for wrong in ["This is needed", "This is no email address", "Please agree"] {
        assert!(s.find(wrong).is_some(), "{wrong}");
    }
    let first = s.find("Name").expect("a field").id;
    assert_eq!(s.ctx.focus(), Some(first));
    s.frame([Event::Text("Somchai".into())]);
    write(&mut s, "Email", "@example.org");
    s.click(s.rect("I agree").center());
    assert!(s.find("Please agree").is_none());
    // Enter in a field sends it as well.
    s.click(s.rect("Email").center());
    s.key(Key::Enter);
    assert_eq!((s.state.sent, s.state.email.as_str()), (1, "nobody@example.org"));
    s.state.name.clear();
    s.idle(5);
    assert!(s.find("This is needed").is_none(), "it starts anew");
}

struct Shape {
    name: String,
    x: f32,
    visible: bool,
    fill: Color,
    kind: usize,
    changes: u32,
}

fn grid() -> Sim<Shape> {
    let shape =
        Shape { name: "Box".into(), x: 5.0, visible: true, fill: Color::RED, kind: 0, changes: 0 };
    Sim::new(shape, |ui: &mut Ui, s| {
        ui.at(Id::new("at"), rect(20.0, 20.0, 300.0, 500.0), |ui| {
            let r = PropertyGrid::new("Shape").search().show(ui, |p| {
                p.text("Name", &mut s.name);
                p.value("Size", "12 KB");
                p.group("Look", |p| {
                    p.toggle("Visible", &mut s.visible);
                    p.color("Fill", &mut s.fill);
                    p.choice("Kind", &mut s.kind, &["Box", "Circle"]);
                });
                p.group("Place", |p| {
                    p.usual("Left", &mut s.x, &0.0, |ui, x| ui.add(DragValue::new("Left", x)));
                });
            });
            s.changes += u32::from(r.changed);
        });
    })
}

#[test]
fn properties_change_and_go_back() {
    let mut s = grid();
    s.click(s.rect("Visible").center());
    assert_eq!((s.state.visible, s.state.changes), (false, 1));
    s.click(s.rect("Reset, Left").center());
    assert_eq!((s.state.x, s.state.changes), (0.0, 2));
    assert!(s.find("Reset, Left").is_none());
    s.click(s.rect("Look").center());
    assert!(s.find("Visible").is_none());
    s.rests();
}

#[test]
fn properties_are_found() {
    let mut s = grid();
    s.click(s.rect("Look").center());
    s.click(s.rect("Search").center());
    s.frame([Event::Text("VIS".into())]);
    s.idle(3);
    assert!(s.find("Visible").is_some() && s.find("Name").is_none() && s.find("Look").is_none());
    for _ in 0..3 {
        s.key(Key::Backspace);
    }
    s.frame([Event::Text("place".into())]);
    s.idle(3);
    assert!(s.find("Left").is_some() && s.find("Visible").is_none());
    s.frame([Event::Text("zzz".into())]);
    s.idle(3);
    assert!(s.find("Nothing found").is_some());
}

#[test]
fn the_line_in_the_middle_moves() {
    let mut s = grid();
    let before = s.rect("Name");
    let grip = vec2(before.min.x - 4.0, before.center().y);
    s.drag(grip, grip + vec2(40.0, 0.0));
    assert!((s.rect("Name").min.x - before.min.x - 40.0).abs() < 2.0);
    let grip = grip + vec2(40.0, 0.0);
    s.drag(grip, grip + vec2(900.0, 0.0));
    assert!(s.rect("Name").width() > 60.0);
    s.rests();
}
