//! Text with links, and Markdown.

mod common;
mod person;

use alovira_core::access::Role;
use alovira_core::input::Key;
use alovira_core::{Id, Material, Order, Surface, Ui, vec2};
use alovira_widgets::{Markdown, RichText, Widgets};
use common::Sim;

const NOTES: &str = "# Title\n\nSee **the** [guide](page:1) or [the shop](page:2).\n\n- one\n\
                     - [ ] two\n\n> quoted [inside](page:3)\n\n| a | b |\n|---|---|\n\
                     | [cell](page:4) | x |\n\n```\nlet code = 1;\n```\n\n---\n\nend";

#[derive(Default)]
struct State {
    text: String,
    clicked: Vec<String>,
}

fn page(ui: &mut Ui, s: &mut State) {
    s.clicked.extend(Markdown::new(s.text.as_str()).show(ui));
}

fn notes(text: &str) -> Sim<State> {
    Sim::new(State { text: text.into(), ..State::default() }, page)
}

#[test]
fn links_are_clicked_where_they_are() {
    let mut sim = notes(NOTES);
    for (i, name) in ["guide", "the shop", "inside", "cell"].into_iter().enumerate() {
        assert_eq!(sim.find(name).expect("a link").role, Role::Link);
        let at = sim.rect(name).center();
        sim.click(at);
        sim.idle(5);
        assert_eq!(sim.state.clicked.pop(), Some(format!("page:{}", i + 1)));
        assert!(sim.state.clicked.is_empty());
    }
    // Text beside a link is no link.
    let title = sim.rect("Title").center();
    sim.click(title);
    assert!(sim.state.clicked.is_empty());
    sim.rests();
}

#[test]
fn links_are_reached_with_the_keyboard() {
    let mut sim = notes(NOTES);
    sim.key(Key::Tab);
    sim.key(Key::Tab);
    sim.key(Key::Enter);
    assert_eq!(sim.state.clicked, ["page:2"]);
}

#[test]
fn blocks_follow_each_other_and_fit() {
    let sim = notes(NOTES);
    let names = ["Title", "one", "two", "quoted inside", "cell", "let code = 1;", "end"];
    let mut last = 0.0;
    for name in names {
        let r = sim.rect(name);
        assert!(r.min.y >= last, "{name} begins at {}", r.min.y);
        assert!(r.max.x <= 800.0 && r.height() > 10.0, "{name}: {r:?}");
        last = r.max.y;
    }
    assert_eq!(sim.find("Title").unwrap().role, Role::Heading);
    assert!(sim.find("not done").is_some());
}

#[test]
fn other_text_replaces_the_old_one() {
    let mut sim = notes("before");
    sim.state.text = "after".into();
    sim.idle(2);
    assert!(sim.find("before").is_none() && sim.find("after").is_some());
}

#[test]
fn a_link_that_wraps_is_one_link() {
    let mut sim = Sim::new(Vec::new(), |ui: &mut Ui, clicked: &mut Vec<String>| {
        ui.column(120.0, |ui| {
            let text = RichText::new("Go to ").link("a page with a very long name", "x").push(".");
            clicked.extend(text.show(ui));
        });
    });
    let link = sim.rect("a page with a very long name");
    let below = vec2(link.min.x.min(30.0), link.max.y + 8.0);
    sim.click(below);
    assert_eq!(sim.state, ["x"], "the second line is a part of it");
}

#[test]
fn the_inspector_changes_nothing_but_the_picture() {
    let mut sim = notes(NOTES);
    sim.ctx.set_accessibility(false);
    sim.idle(2);
    assert!(sim.out.access.is_none());
    let shapes = |sim: &Sim<State>| format!("{:?}", sim.out.draws).len();
    let before = shapes(&sim);
    sim.ctx.set_inspecting(true);
    sim.idle(3);
    assert!(shapes(&sim) > before, "it is shown");
    assert!(sim.out.access.is_none(), "nobody else listens");
    // Clicks still reach the program below it.
    sim.key(Key::Tab);
    sim.key(Key::Enter);
    assert_eq!(sim.state.clicked, ["page:1"]);
    sim.rests();
    sim.ctx.set_inspecting(false);
    sim.idle(3);
    sim.rests();
}

#[test]
fn more_contrast_reaches_every_layer() {
    let mut sim = Sim::new(Vec::new(), |ui: &mut Ui, seen: &mut Vec<bool>| {
        *seen = vec![ui.surface.contrast];
        let area = ui.area();
        ui.at(Id::new("part"), area, |ui| seen.push(ui.surface.contrast));
        ui.layer(Order::Popup, Id::new("top"), area, Surface::glass(0.0), |ui| {
            seen.push(ui.surface.contrast);
        });
        ui.glass_card(Material::REGULAR, |ui| seen.push(ui.surface.contrast));
    });
    assert_eq!(sim.state, [false; 4]);
    sim.ctx.theme.increase_contrast = true;
    sim.idle(1);
    assert_eq!(sim.state, [true; 4]);
}
