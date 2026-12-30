//! What has to be read and hit in small windows and with long names.

mod common;
mod person;

use alovira_core::context::Viewport;
use alovira_core::input::{Event, Key};
use alovira_core::paint::Op;
use alovira_core::{Icon, Ui, rect, vec2};
use alovira_widgets::{CanvasView, Date, Gantt, Node, NodeEditor, TabBar, Widgets};
use common::Sim;

/// Texts that end in dots.
fn shortened<S>(s: &Sim<S>) -> Vec<String> {
    let texts = s.out.draws.draws.iter().filter_map(|d| match &d.op {
        Op::Text { layout, .. } if layout.is_shortened() => Some(layout.text().to_string()),
        _ => None,
    });
    texts.collect()
}

fn is_written<S>(s: &Sim<S>, text: &str) -> bool {
    s.out
        .draws
        .draws
        .iter()
        .any(|d| matches!(&d.op, Op::Text { layout, .. } if layout.text() == text))
}

#[test]
fn a_full_tab_bar_has_icons_and_tells_their_names() {
    const NAMES: [&str; 12] = [
        "Home",
        "Best",
        "Waterworks",
        "Mail",
        "Map",
        "Files",
        "Club",
        "Shop",
        "Trips",
        "Music",
        "News",
        "More",
    ];
    let page = |ui: &mut Ui, (index, count): &mut (usize, usize)| {
        let tabs = NAMES.map(|n| (Icon::Star, n));
        let center = vec2(ui.ctx.screen().center().x, 500.0);
        TabBar::new(index, &tabs[..*count]).center(center).show(ui);
    };
    let mut s = Sim::new((0, 5), page);
    s.rests();
    assert!(NAMES[..5].iter().all(|n| is_written(&s, n)), "there is room for five");

    let mut s = Sim::new((0, 12), page);
    // Too narrow for the names in any font.
    s.view = Viewport::new(vec2(480.0, 600.0), 1.0);
    s.rests();
    assert_eq!(shortened(&s), [""; 0]);
    assert!(!is_written(&s, "Home"), "all or none");
    let place = s.rect("Waterworks");
    s.frame([Event::PointerMoved(place.center())]);
    s.idle(60);
    assert!(is_written(&s, "Waterworks"), "a tip tells the name");
    s.click(place.center());
    assert_eq!(s.state.0, 2);
    s.key(Key::Tab);
    s.key(Key::Right);
    assert_eq!(s.state.0, 3);
}

#[test]
fn a_single_day_of_a_plan_can_be_hit() {
    let day = Date::from_days(20_000);
    let mut s = Sim::new((day, None), |ui: &mut Ui, (day, clicked)| {
        ui.at(ui.id().with("plan"), rect(20.0, 20.0, 700.0, 200.0), |ui| {
            let plan = Gantt::new("Plan").day_width(8.0);
            let plan = plan.task("Everything before the party", day.add_days(-30), *day);
            let plan = plan.task("Party", *day, *day);
            *clicked = plan.show(ui).or(*clicked);
        });
    });
    s.rests();
    assert_eq!(shortened(&s), [""; 0], "the names get the room they need");
    let place = s.rect("Party");
    assert!(place.width() >= 24.0 && place.height() >= 24.0, "{place:?}");
    s.click(place.center() - vec2(10.0, 0.0));
    assert_eq!(s.state.1, Some(1));
}

#[test]
fn a_link_is_hit_a_little_beside_its_letters() {
    let mut s = Sim::new(0, |ui: &mut Ui, clicks| {
        ui.space(40.0);
        *clicks += usize::from(ui.text_button("Empty the trash").clicked());
    });
    s.rests();
    let place = s.rect("Empty the trash");
    assert!(place.height() >= 24.0, "{place:?}");
    s.click(vec2(place.center().x, place.min.y + 1.0));
    assert_eq!(s.state, 1);
}

#[test]
fn a_port_uses_the_room_that_no_other_one_needs() {
    let page = |ui: &mut Ui, view: &mut CanvasView| {
        NodeEditor::new("Flow", view).height(400.0).show(ui, |nodes| {
            let pump = Node::new(0, "Pump").output("Pressure of the water");
            nodes.node(pump, &mut vec2(-90.0, 0.0), |_| {});
        });
    };
    let mut s = Sim::new(CanvasView::default(), page);
    s.rests();
    assert_eq!(shortened(&s), [""; 0]);
    let port = s.rect("Pump, Pressure of the water");
    assert!(port.width() >= 24.0 && port.height() >= 24.0, "{port:?}");
}
