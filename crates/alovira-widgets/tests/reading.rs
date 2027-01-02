//! A JSON text, a terminal, a sunburst and a watermark, used like a person would.

mod common;
mod person;

use alovira_core::Ui;
use alovira_core::input::{Event, Key, Modifiers};
use alovira_widgets::*;
use common::Sim;

const TEXT: &str = r#"{"people": [{"name": "Ada", "age": 36}, {"name": "Grace"}], "ok": true}"#;

fn json(text: &str) -> Sim<(String, String)> {
    Sim::new((text.to_owned(), String::new()), |ui: &mut Ui, (text, path)| {
        if let Some(way) = JsonView::new("Answer", text).open(1).show(ui) {
            *path = way;
        }
    })
}

#[test]
fn a_tree_of_json_opens_and_tells_the_way() {
    let mut s = json(TEXT);
    assert!(s.find("name: \"Ada\"").is_none());
    s.click(s.rect("people: [2]").center());
    s.click(s.rect("0: {2}").center());
    s.click(s.rect("age: 36").center());
    assert_eq!(s.state.1, "$.people[0].age");
    s.click(s.rect("people: [2]").center());
    assert!(s.find("age: 36").is_none());
    s.rests();
}

#[test]
fn a_mistake_in_json_is_shown() {
    let mut s = json("{\n  \"a\": oops\n}");
    s.idle(2);
    assert!(s.find("2:8").is_some());
    s.state.0 = "[1]".into();
    s.idle(3);
    assert!(s.find("0: 1").is_some());
}

#[test]
fn a_long_name_in_json_is_cut_like_its_value() {
    let long = "é".repeat(100_000);
    let s = json(&format!("{{\"{long}\": \"{long}\"}}"));
    let all = s.out.access.as_ref().expect("it is on");
    let longest = all.iter().map(|n| n.name.chars().count()).max();
    assert!(longest.is_some_and(|n| (800..900).contains(&n)), "{longest:?}");
}

type Shell = (Terminal, Vec<u8>);

fn shell() -> Sim<Shell> {
    let mut terminal = Terminal::new();
    terminal.write("$ ls\r\nCargo.toml  src\r\n$ ");
    Sim::new((terminal, Vec::new()), |ui: &mut Ui, (terminal, typed)| {
        ui.button("Before");
        typed.extend(TerminalView::new("Shell", terminal).height(200.0).show(ui));
    })
}

#[test]
fn keys_go_to_the_program() {
    let mut s = shell();
    s.click(s.rect("Shell").center());
    s.frame([Event::Text("lé".into())]);
    for key in [Key::Enter, Key::Up, Key::Tab, Key::Escape, Key::Backspace] {
        s.key(key);
    }
    s.frame([Event::Modifiers(Modifiers { ctrl: true, command: true, ..Default::default() })]);
    s.key(Key::Char('c'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.1, "lé\r\x1B[A\t\x1B\x7F\x03".as_bytes());
    s.state.1.clear();
    s.state.0.write("\x1B[?1h\x1B[?2004h\x1B[6n");
    s.key(Key::Down);
    // Neither the end of a paste nor what ends a line may come with it.
    s.frame([Event::Paste("a\n\tb\x1B[201~\x03\x04\x15\x7F\u{9B}c".into())]);
    s.idle(1);
    assert_eq!(s.state.1, b"\x1B[3;3R\x1BOB\x1B[200~a\r\tb[201~c\x1B[201~");
}

#[test]
fn shift_and_tab_leave_the_terminal() {
    let mut s = shell();
    s.click(s.rect("Shell").center());
    let inside = s.ctx.focus();
    s.frame([Event::Modifiers(Modifiers { shift: true, ..Default::default() })]);
    s.key(Key::Tab);
    s.idle(2);
    assert_ne!(s.ctx.focus(), inside);
    assert!(s.state.1.is_empty());
}

#[test]
fn a_drag_selects_text_to_copy() {
    let mut s = shell();
    let area = s.rect("Shell");
    let start = area.min + alovira_core::vec2(10.0, 10.0);
    s.frame([Event::PointerMoved(start + alovira_core::vec2(0.0, 22.0))]);
    s.frame([Event::PointerDown]);
    s.frame([Event::PointerMoved(start + alovira_core::vec2(300.0, 22.0))]);
    s.frame([Event::PointerUp]);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, command: true, ..Default::default() })]);
    s.frame([Event::Key(Key::Char('c'))]);
    let copied = format!("{:?}", s.out.commands);
    assert!(copied.contains("Cargo.toml  src"), "{copied}");
    assert!(s.state.1.is_empty());
}

#[test]
fn a_part_of_a_sunburst_is_clicked() {
    let mut s = Sim::new(None, |ui: &mut Ui, clicked: &mut Option<usize>| {
        let parts = Sunburst::new("Costs").part(0, "Home", 0.0).part(1, "Rent", 3.0);
        let parts = parts.part(0, "Food", 1.0).middle("4").size(200.0);
        *clicked = parts.show(ui).or(*clicked);
    });
    let area = s.rect("Costs");
    let node = s.find("Costs").unwrap();
    assert_eq!(node.value.as_deref(), Some("Home 75%, Rent 75%, Food 25%"));
    s.click(area.center() + alovira_core::vec2(90.0, 0.0));
    assert_eq!(s.state, Some(1));
    s.click(area.center() + alovira_core::vec2(50.0, 0.0));
    assert_eq!(s.state, Some(0));
    s.click(area.center() + alovira_core::vec2(-35.0, -35.0));
    assert_eq!(s.state, Some(2));
    s.state = None;
    s.click(area.center());
    assert_eq!(s.state, None, "nothing is in the middle");

    // The keys choose a part, which the pointer beside all of them does not click.
    s.frame([Event::Key(Key::Tab)]);
    s.frame([Event::Key(Key::Right)]);
    s.click(area.center());
    s.click(area.min + alovira_core::vec2(4.0, 4.0));
    assert_eq!(s.state, None);
    s.frame([Event::Key(Key::Tab)]);
    s.frame([Event::Key(Key::Right)]);
    s.frame([Event::Key(Key::Enter)]);
    assert!(s.state.is_some());
}

#[test]
fn clicks_go_through_a_watermark() {
    let mut s = Sim::new(0, |ui: &mut Ui, clicks: &mut i32| {
        let page = Watermark::new("Draft").show(ui, |ui| ui.button("Go").clicked);
        *clicks += i32::from(page.inner);
    });
    s.click(s.rect("Go").center());
    assert_eq!(s.state, 1);
    s.rests();
}

#[test]
fn a_long_page_has_words_everywhere() {
    use alovira_core::paint::Op;
    use alovira_core::{Id, rect, vec2};
    for y in [0.0, -5700.0, -11_400.0] {
        let s = Sim::new(y, |ui: &mut Ui, y: &mut f32| {
            // As much of it is seen as in a page that scrolls.
            ui.clipped(rect(0.0, 0.0, 600.0, 600.0), |ui| {
                ui.at(Id::new("page"), rect(0.0, *y, 600.0, 12_000.0), |ui| {
                    Watermark::new("Draft").show(ui, |ui| _ = ui.allocate(vec2(600.0, 12_000.0)));
                });
            });
        });
        let words = s.out.draws.draws.iter().filter_map(|d| match &d.op {
            Op::Text { origin, .. } => Some(origin.y),
            _ => None,
        });
        let part = |y: f32| (y / 200.0).floor().clamp(0.0, 2.0) as usize;
        let mut many = [0; 3];
        words.for_each(|y| many[part(y)] += 1);
        assert!(many.iter().all(|n| *n > 3), "{many:?} at {y}");
    }
}
