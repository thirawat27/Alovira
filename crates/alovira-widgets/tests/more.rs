//! Uses popovers, split views, islands, wheels, swipe rows and charts like a person would.

mod common;

use alovira_core::access::{AccessNode, AccessRequest};
use alovira_core::context::Repaint;
use alovira_core::input::{Event, Key};
use alovira_core::{Color, Context, Icon, Id, Rect, Ui, rect, vec2};
use alovira_widgets::{
    Chart, Island, Pane, ResponseExt, Slider, Split, Stage, Swipe, Time, TimePicker, Wheel, Widgets,
};
use common::Sim;

impl<S> Sim<S> {
    fn new(state: S, page: fn(&mut Ui, &mut S)) -> Self {
        let mut ctx = Context::default();
        ctx.set_accessibility(true);
        // Long enough for everything that opens or closes.
        Self::start(ctx, 60, state, page)
    }

    fn key(&mut self, key: Key) {
        self.frame([Event::Key(key)]);
        self.idle(60);
    }

    fn find(&self, name: &str) -> Option<&AccessNode> {
        self.out.access.as_ref().expect("it is on").iter().find(|n| n.name == name)
    }

    fn rect(&self, name: &str) -> Rect {
        self.find(name).unwrap_or_else(|| panic!("no {name:?}")).rect
    }

    /// Nothing moves any more, so the window may sleep.
    fn rests(&mut self) {
        self.idle(180);
        assert_eq!(self.out.repaint, Repaint::Wait);
    }
}

// ---- Popover ----

#[derive(Default)]
struct Bubble {
    button: Rect,
    top: f32,
    on: bool,
    shown: Option<Rect>,
}

fn bubble(ui: &mut Ui, s: &mut Bubble) {
    ui.at(Id::new("at"), rect(300.0, s.top, 200.0, 40.0), |ui| {
        let r = ui.button("Open");
        s.button = r.rect;
        s.shown = r.popover(ui, 220.0, |ui| {
            let area = ui.available();
            ui.toggle("Wifi", &mut s.on);
            if ui.button("Done").clicked() {
                ui.close_popover();
            }
            area
        });
    });
}

#[test]
fn a_popover_stays_clear_of_its_button_and_closes() {
    let mut s = Sim::new(Bubble { top: 100.0, ..Bubble::default() }, bubble);
    let open = s.state.button.center();
    s.click(open);
    assert!(s.state.shown.expect("it is open").min.y > s.state.button.max.y);
    s.rests();

    // What is in it works, and does not close it.
    let toggle = s.rect("Wifi").center();
    s.click(toggle);
    assert!(s.state.on && s.state.shown.is_some());
    let done = s.rect("Done").center();
    s.click(done);
    assert!(s.state.shown.is_none());

    for close in [Event::Key(Key::Escape), Event::PointerDown] {
        s.click(open);
        assert!(s.state.shown.is_some());
        s.frame([Event::PointerMoved(vec2(20.0, 500.0))]);
        s.frame([close]);
        s.frame([Event::PointerUp]);
        s.idle(60);
        assert!(s.state.shown.is_none());
    }
    // A second click on the button closes it too, instead of opening it again.
    s.click(open);
    s.click(open);
    assert!(s.state.shown.is_none());
}

#[test]
fn a_popover_at_the_lower_edge_opens_upwards() {
    let mut s = Sim::new(Bubble { top: 550.0, ..Bubble::default() }, bubble);
    let open = s.state.button.center();
    s.click(open);
    assert!(s.rect("Done").max.y < s.state.button.min.y);
}

// ---- Split ----

struct Halves {
    size: f32,
    open: bool,
    second: bool,
    stacked: bool,
    panes: [Option<Rect>; 2],
    clicks: u32,
}

fn halves(size: f32) -> Halves {
    Halves { size, open: true, second: false, stacked: false, panes: [None; 2], clicks: 0 }
}

fn split(ui: &mut Ui, s: &mut Halves) {
    s.panes = [None; 2];
    ui.at(Id::new("at"), rect(50.0, 50.0, 600.0, 400.0), |ui| {
        let mut split = Split::new("s", &mut s.size).range(100.0..=300.0).open(&mut s.open);
        if s.second {
            split = split.size_of_second();
        }
        if s.stacked {
            split = split.stacked();
        }
        split.show(ui, |ui, pane| {
            s.panes[pane as usize] = Some(ui.available());
            if pane == Pane::Second {
                // Right beside the line, where the two could get into each other's way.
                s.clicks += u32::from(ui.button("Beside").clicked);
            }
        });
    });
}

#[test]
fn a_split_is_dragged_within_its_range() {
    let mut s = Sim::new(halves(200.0), split);
    let line = |x: f32| vec2(x, 300.0);
    assert_eq!(s.state.panes[0], Some(rect(50.0, 50.0, 200.0, 400.0)));
    assert_eq!(s.state.panes[1], Some(rect(250.0, 50.0, 400.0, 400.0)));
    s.drag(line(252.0), line(312.0));
    assert!((s.state.size - 260.0).abs() < 0.5, "{}", s.state.size);
    s.drag(line(311.0), line(640.0));
    assert_eq!(s.state.size, 300.0);
    s.rests();

    // The line gets the pointer although a pane lies there too.
    let y = s.rect("Beside").center().y;
    s.drag(vec2(352.0, y), vec2(252.0, y));
    assert!((s.state.size - 200.0).abs() < 0.5 && s.state.clicks == 0);
    let beside = s.rect("Beside").center();
    s.click(beside);
    assert_eq!(s.state.clicks, 1);

    // A double click brings back the first size.
    s.state.size = 130.0;
    s.idle(60);
    s.frame([Event::PointerMoved(line(180.0))]);
    for _ in 0..2 {
        s.frame([Event::PointerDown]);
        s.frame([Event::PointerUp]);
    }
    s.idle(60);
    assert_eq!(s.state.size, 200.0);
}

#[test]
fn a_split_closes_and_opens() {
    let mut s = Sim::new(halves(200.0), split);
    s.drag(vec2(250.0, 300.0), vec2(60.0, 300.0));
    assert!(!s.state.open && s.state.panes[0].is_none());
    assert_eq!(s.state.panes[1], Some(rect(50.0, 50.0, 600.0, 400.0)));
    assert!(s.state.size >= 100.0, "a closed pane keeps a size to come back to");
    s.rests();
    s.state.open = true;
    s.idle(120);
    assert!(s.state.panes[0].is_some_and(|r| r.width() >= 100.0));
}

#[test]
fn a_split_works_the_other_way_round_and_with_keys() {
    let mut s = Sim::new(Halves { second: true, stacked: true, ..halves(150.0) }, split);
    assert_eq!(s.state.panes[1], Some(rect(50.0, 300.0, 600.0, 150.0)));
    s.drag(vec2(300.0, 300.0), vec2(300.0, 250.0));
    assert!((s.state.size - 200.0).abs() < 0.5, "{}", s.state.size);
    s.frame([Event::PointerMoved(vec2(10.0, 10.0))]);
    s.key(Key::Tab);
    s.key(Key::Up);
    assert!((s.state.size - 216.0).abs() < 0.5, "{}", s.state.size);
}

#[test]
fn a_split_survives_strange_sizes() {
    for size in [f32::NAN, f32::INFINITY, -50.0, 1e9] {
        let mut s = Sim::new(halves(size), split);
        s.idle(5);
        let first = s.state.panes[0].expect("it shows");
        assert!((100.0..=300.0).contains(&first.width()), "{size}: {first:?}");
    }
    // There is hardly any room, and less than the smallest size.
    let mut s = Sim::new(halves(200.0), |ui, s| {
        ui.at(Id::new("at"), rect(0.0, 0.0, 60.0, 40.0), |ui| {
            let split = Split::new("s", &mut s.size).range(100.0..=300.0);
            split.show(ui, |_, _| {});
        });
    });
    s.idle(5);
}

// ---- Island ----

#[derive(Default)]
struct Isle {
    open: bool,
    rect: Rect,
    taps: u32,
    small_taps: u32,
    stages: Vec<Stage>,
    leave: bool,
}

fn isle(ui: &mut Ui, s: &mut Isle) {
    s.stages.clear();
    let island = Island::new("Music").compact(200.0, 40.0).expanded(360.0, 180.0);
    let island = if s.leave { island.close_after(1.0) } else { island };
    let r = island.show(ui, &mut s.open, |ui, stage| {
        s.stages.push(stage);
        match stage {
            Stage::Compact => _ = ui.label("Song"),
            Stage::Expanded => s.taps += u32::from(ui.button("Next").clicked),
        }
    });
    s.rect = r.rect;
    s.small_taps += u32::from(r.clicked);
}

#[test]
fn an_island_grows_and_shrinks() {
    let mut s = Sim::new(Isle::default(), isle);
    s.rests();
    assert_eq!(s.state.rect, rect(300.0, 10.0, 200.0, 40.0));
    assert_eq!(s.state.stages, [Stage::Compact]);
    // The words are in the middle of the small piece.
    s.click(vec2(400.0, 30.0));
    assert!(s.state.open);
    s.rests();
    assert_eq!(s.state.rect, rect(220.0, 10.0, 360.0, 180.0));
    assert_eq!(s.state.stages, [Stage::Expanded]);
    // Its content works, and neither that nor its free space closes it.
    let next = s.rect("Next").center();
    s.click(next);
    s.click(vec2(560.0, 170.0));
    assert!(s.state.taps == 1 && s.state.open);
    s.click(vec2(700.0, 500.0));
    assert!(!s.state.open);
    s.state.open = true;
    s.idle(60);
    s.key(Key::Escape);
    assert!(!s.state.open);
    s.rests();
    assert_eq!(s.state.rect, rect(300.0, 10.0, 200.0, 40.0));
}

#[test]
fn an_island_closes_after_the_pointer_left() {
    let mut s = Sim::new(Isle { leave: true, ..Isle::default() }, isle);
    s.click(vec2(400.0, 30.0));
    s.idle(120);
    assert!(s.state.open, "the pointer is still on it");
    s.frame([Event::PointerLeft]);
    s.idle(30);
    assert!(s.state.open);
    s.idle(60);
    assert!(!s.state.open);
}

#[test]
fn what_melts_away_gets_no_clicks() {
    let mut s = Sim::new(Isle { open: true, ..Isle::default() }, isle);
    s.idle(60);
    let next = s.rect("Next").center();
    s.frame([Event::PointerMoved(next)]);
    s.state.open = false;
    // A few frames later the button is still there to see, but already goes away.
    s.idle(4);
    assert!(s.state.stages.contains(&Stage::Expanded));
    s.frame([Event::PointerDown]);
    s.frame([Event::PointerUp]);
    assert_eq!(s.state.taps, 0);
}

// ---- Wheel and time ----

const COLORS: [&str; 6] = ["Red", "Orange", "Yellow", "Green", "Blue", "Violet"];

fn wheel(ui: &mut Ui, s: &mut (usize, bool)) {
    ui.at(Id::new("at"), rect(50.0, 50.0, 200.0, 200.0), |ui| {
        let w = Wheel::new("Color", &mut s.0, &COLORS);
        ui.add(if s.1 { w.wrap() } else { w });
    });
}

#[test]
fn a_wheel_turns_by_every_means() {
    let mut s = Sim::new((2, false), wheel);
    let r = s.rect("Color");
    assert_eq!(r, rect(50.0, 50.0, 120.0, 160.0));
    let c = r.center();
    s.click(c + vec2(0.0, 32.0));
    assert_eq!(s.state.0, 3);
    s.click(c - vec2(0.0, 32.0));
    assert_eq!(s.state.0, 2);
    s.drag(c, c - vec2(0.0, 64.0));
    assert_eq!(s.state.0, 4);
    s.key(Key::Tab);
    s.key(Key::Up);
    assert_eq!(s.state.0, 3);
    s.key(Key::Home);
    assert_eq!(s.state.0, 0);
    s.key(Key::Up);
    assert_eq!(s.state.0, 0, "it ends there");
    s.frame([Event::Scroll(vec2(0.0, -56.0))]);
    s.idle(30);
    assert_eq!(s.state.0, 1);
    // It never turns beyond its ends.
    s.drag(c, c - vec2(0.0, 400.0));
    assert_eq!(s.state.0, 5);
    let id = s.find("Color").expect("it is described").id;
    s.ctx.access_request(id, AccessRequest::Decrement);
    s.idle(2);
    assert_eq!(s.state.0, 4);
    s.rests();
}

#[test]
fn a_wheel_wraps_and_follows_the_program() {
    let mut s = Sim::new((5, true), wheel);
    let c = s.rect("Color").center();
    s.click(c + vec2(0.0, 32.0));
    assert_eq!(s.state.0, 0);
    s.click(c - vec2(0.0, 32.0));
    assert_eq!(s.state.0, 5);
    s.state.0 = 2;
    s.rests();
    s.click(c + vec2(0.0, 32.0));
    assert_eq!(s.state.0, 3);
    // An index that does not exist does no harm.
    s.state.0 = 99;
    s.rests();
    assert_eq!(s.find("Color").and_then(|n| n.value.clone()).as_deref(), Some("Violet"));
    s.click(c - vec2(0.0, 32.0));
    assert_eq!(s.state.0, 4);
}

#[test]
fn a_time_is_picked() {
    let start = Time::new(23, 7).expect("a time");
    let mut s = Sim::new((start, 0), |ui, (time, changes)| {
        ui.at(Id::new("at"), rect(50.0, 250.0, 300.0, 40.0), |ui| {
            let picker = TimePicker::new("Alarm", time).step(5);
            *changes += u32::from(picker.show(ui));
        });
    });
    let button = s.rect("Alarm").center();
    s.click(button);
    assert_eq!((s.state.0, s.state.1), (start, 0), "opening it changes nothing");
    let hour = s.rect("Hour").center();
    s.click(hour + vec2(0.0, 32.0));
    assert_eq!(s.state.0.to_string(), "00:07");
    let minute = s.rect("Minute").center();
    s.click(minute + vec2(0.0, 32.0));
    assert_eq!((s.state.0.to_string(), s.state.1), ("00:10".into(), 2));
}

// ---- Swipe ----

#[derive(Default)]
struct Rows {
    chosen: Vec<(usize, usize)>,
    stars: u32,
}

fn rows(ui: &mut Ui, s: &mut Rows) {
    ui.at(Id::new("at"), rect(50.0, 50.0, 500.0, 400.0), |ui| {
        for i in 0..3 {
            let row = Swipe::new(i).action(Icon::Star, "Mark", Color::ORANGE).action(
                Icon::Trash,
                "Delete",
                Color::RED,
            );
            let chosen = row.show(ui, |ui| {
                ui.row(|ui| {
                    ui.add(Chart::new("Line").line("Line", &[1.0, 2.0]).plain());
                    ui.label(format!("Letter {i}"));
                    s.stars += u32::from(ui.button(format!("Star {i}")).clicked);
                    ui.allocate(vec2(10.0, 50.0));
                });
            });
            s.chosen.extend(chosen.map(|c| (i, c)));
        }
    });
}

#[test]
fn a_row_shows_its_actions_one_row_at_a_time() {
    let mut s = Sim::new(Rows::default(), rows);
    s.idle(5);
    assert!(s.find("Mark").is_none());
    let y = |s: &Sim<Rows>, i: usize| s.rect(&format!("Star {i}")).center().y;
    let (first, second) = (y(&s, 0), y(&s, 1));
    assert!(second > first + 45.0);
    s.drag(vec2(400.0, first), vec2(280.0, first));
    assert!(s.state.chosen.is_empty());
    let mark = s.rect("Mark");
    assert!(mark.width() > 60.0 && mark.max.x < s.rect("Delete").min.x);
    assert!((s.rect("Delete").max.x - 550.0).abs() < 1.0);

    // Pulling another row closes this one.
    s.drag(vec2(400.0, second), vec2(280.0, second));
    let mark = s.rect("Mark");
    assert!(mark.contains(vec2(mark.center().x, second)));
    s.click(mark.center());
    assert_eq!(s.state.chosen, [(1, 0)]);
    assert!(s.find("Mark").is_none(), "it closes after a choice");
    s.rests();
}

#[test]
fn a_row_is_pulled_all_the_way_or_back() {
    let mut s = Sim::new(Rows::default(), rows);
    s.idle(5);
    let y = s.rect("Star 2").center().y;
    s.drag(vec2(540.0, y), vec2(500.0, y));
    assert!(s.find("Mark").is_none() && s.state.chosen.is_empty());
    s.drag(vec2(540.0, y), vec2(60.0, y));
    assert_eq!(s.state.chosen, [(2, 1)]);
    // Also by a small chart in it.
    s.drag(vec2(160.0, y), vec2(60.0, y));
    assert!(s.find("Mark").is_some());
}

#[test]
fn a_row_is_pulled_by_a_button_in_it_but_not_by_a_slider() {
    let mut s = Sim::new((0, 0.5), |ui, (clicks, value)| {
        ui.at(Id::new("at"), rect(50.0, 50.0, 500.0, 400.0), |ui| {
            let row = Swipe::new("row").action(Icon::Trash, "Delete", Color::RED);
            _ = row.show(ui, |ui| {
                ui.row(|ui| {
                    *clicks += u32::from(ui.button("Open").clicked);
                    ui.add(Slider::new("Size", value, 0.0..=1.0).width(200.0));
                });
            });
        });
    });
    s.idle(5);
    let (open, size) = (s.rect("Open").center(), s.rect("Size").center());
    s.drag(size, size - vec2(90.0, 0.0));
    assert!(s.state.1 < 0.3 && s.find("Delete").is_none());
    s.drag(open, open - vec2(70.0, 0.0));
    assert!(s.state.0 == 0 && s.find("Delete").is_some());
}

#[test]
fn what_lies_in_a_row_still_works() {
    let mut s = Sim::new(Rows::default(), rows);
    s.idle(5);
    let star = s.rect("Star 0").center();
    s.click(star);
    assert_eq!(s.state.stars, 1);
    // Two fingers on a touch pad.
    s.frame([Event::PointerMoved(vec2(400.0, star.y))]);
    for _ in 0..10 {
        s.frame([Event::Scroll(vec2(-12.0, 0.0))]);
    }
    s.idle(60);
    assert!(s.find("Delete").is_some() && s.state.chosen.is_empty());
    s.click(vec2(700.0, 500.0));
    assert!(s.find("Delete").is_none());
    // And the menu has the same actions.
    s.frame([Event::PointerMoved(vec2(400.0, star.y))]);
    s.frame([Event::SecondaryClick]);
    s.idle(60);
    let delete = s.rect("Delete").center();
    s.click(delete);
    assert_eq!(s.state.chosen, [(0, 1)]);
}

// ---- Chart ----

#[test]
fn a_chart_takes_any_numbers() {
    let sets: [&[f32]; 8] = [
        &[],
        &[5.0],
        &[0.0, 0.0],
        &[f32::NAN; 4],
        &[f32::INFINITY, 1.0, f32::NEG_INFINITY, -2.0],
        &[f32::MAX, f32::MIN],
        &[1e-38, 2e-38],
        &[16_777_216.0, 16_777_217.0],
    ];
    let mut s = Sim::new((0, sets), |ui, (i, sets)| {
        ui.at(Id::new("at"), rect(50.0, 50.0, 500.0, 300.0), |ui| {
            let v = sets[*i];
            ui.add(Chart::new("All").line("A", v).area("B", v).bars("C", v).labels(&["x", "y"]));
            ui.add(Chart::new("Small").line("A", v).plain().height(30.0));
        });
    });
    for i in 0..8 {
        s.state.0 = i;
        s.idle(5);
        for x in [0.0, 60.0, 300.0, 540.0] {
            s.frame([Event::PointerMoved(vec2(x, 150.0))]);
            s.idle(2);
        }
        s.rests();
    }
}

#[test]
fn a_chart_moves_to_new_values_and_then_rests() {
    let mut s = Sim::new(vec![1.0, 5.0, 3.0], |ui, v| {
        ui.at(Id::new("at"), rect(50.0, 50.0, 500.0, 300.0), |ui| {
            ui.add(Chart::new("Rain").bars("mm", v).unit(" mm"));
        });
    });
    let said = s.find("Rain").and_then(|n| n.value.clone());
    assert_eq!(said.as_deref(), Some("mm: 3 mm, 1 mm to 5 mm"));
    s.rests();
    s.state[1] = 2.0;
    s.idle(1);
    assert_eq!(s.out.repaint, Repaint::Now);
    s.rests();
}

// ---- One thing in another ----

#[derive(Default)]
struct Nested {
    button: Rect,
    choice: usize,
    open: bool,
}

const SIZES: [&str; 8] = ["One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight"];

#[test]
fn a_choice_in_a_popover_leaves_it_open() {
    let mut s = Sim::new(Nested::default(), |ui, s| {
        ui.at(Id::new("at"), rect(300.0, 40.0, 200.0, 40.0), |ui| {
            let r = ui.button("Open");
            s.button = r.rect;
            let shown = r.popover(ui, 220.0, |ui| ui.combo("Size", &mut s.choice, &SIZES));
            s.open = shown.is_some();
        });
    });
    s.click(s.state.button.center());
    s.click(s.rect("Size").center());
    let at = s.rect("Seven").center();
    s.frame([Event::PointerMoved(at)]);
    s.frame([Event::PointerDown]);
    // People hold the button for longer than a bubble takes to close.
    s.idle(40);
    s.frame([Event::PointerUp]);
    s.idle(60);
    assert_eq!((s.state.choice, s.state.open), (6, true));
    s.click(vec2(20.0, 580.0));
    assert!(!s.state.open, "a click elsewhere still closes it");
}

#[test]
fn a_menu_in_an_island_leaves_it_open() {
    let mut s = Sim::new(Nested { open: true, ..Nested::default() }, |ui, s| {
        Island::new("i").expanded(320.0, 90.0).show(ui, &mut s.open, |ui, stage| {
            if stage == Stage::Expanded {
                ui.combo("Size", &mut s.choice, &SIZES);
            }
        });
    });
    s.idle(60);
    s.click(s.rect("Size").center());
    s.click(s.rect("Seven").center());
    assert_eq!((s.state.choice, s.state.open), (6, true));
    s.click(vec2(20.0, 580.0));
    assert!(!s.state.open);
}

#[test]
fn a_wheel_follows_a_list_that_got_shorter() {
    let mut s = Sim::new((7, 10, false), |ui, (index, count, wraps)| {
        let labels: Vec<String> = (0..*count).map(|i| i.to_string()).collect();
        let wheel = Wheel::new("n", index, &labels);
        ui.add(if *wraps { wheel.wrap() } else { wheel });
    });
    s.idle(30);
    (s.state.0, s.state.1) = (1, 5);
    s.idle(60);
    assert_eq!(s.state.0, 1);

    let mut s = Sim::new((0, 12, true), s.page);
    // Once around and on to the eighth option.
    let at = vec2(40.0, 80.0);
    s.frame([Event::PointerMoved(at)]);
    for _ in 0..19 {
        s.frame([Event::Scroll(vec2(0.0, -56.0))]);
    }
    s.idle(60);
    assert_eq!(s.state.0, 7);
    s.state.1 = 10;
    s.idle(60);
    assert_eq!(s.state.0, 7, "the choice exists in the shorter list as well");
}

#[test]
fn a_row_that_is_disabled_while_fingers_move_it_rests() {
    let mut s = Sim::new(true, |ui, on| {
        ui.enabled(*on, |ui| {
            let row = Swipe::new("a").action(Icon::Trash, "Delete", Color::RED);
            row.show(ui, |ui| _ = ui.label("A letter"));
        });
    });
    s.frame([Event::PointerMoved(vec2(60.0, 10.0))]);
    s.frame([Event::Scroll(vec2(-30.0, 0.0))]);
    s.state = false;
    s.rests();
}

#[test]
fn losing_the_window_does_not_finish_a_swipe() {
    let mut s = Sim::new(None, |ui, chosen| {
        let row = Swipe::new("a").action(Icon::Trash, "Delete", Color::RED);
        *chosen = row.show(ui, |ui| _ = ui.label("A letter")).or(*chosen);
    });
    s.frame([Event::PointerMoved(vec2(700.0, 10.0))]);
    s.frame([Event::PointerDown]);
    for i in 1..=20 {
        s.frame([Event::PointerMoved(vec2(700.0 - 33.0 * i as f32, 10.0))]);
    }
    s.frame([Event::Focus(false)]);
    s.idle(30);
    assert_eq!(s.state, None);
}
