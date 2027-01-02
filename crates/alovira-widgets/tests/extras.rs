//! Calendars, dials, code, comparisons and tours, used by a person.

mod common;
mod person;

use std::time::Duration;

use alovira_core::access::AccessRequest;
use alovira_core::context::{Command, Repaint};
use alovira_core::input::{Event, Key};
use alovira_core::paint::Op;
use alovira_core::{Color, Id, Mark, Rect, Span, Ui, Vec2, rect, vec2};
use alovira_widgets::{
    Breakdown, CodeBlock, Compare, Countdown, Date, Knob, MonthView, Pane, ResponseExt,
    SignaturePad, Time, Tour, TransferList, Waveform, WeekClick, WeekView, Widgets,
};
use common::Sim;

const PAGE: Rect = rect(50.0, 40.0, 500.0, 520.0);

fn on_page(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    ui.at(Id::new("page"), PAGE, content);
}

fn day(year: i32, month: u8, day: u8) -> Date {
    Date::new(year, month, day).expect("a day")
}

fn time(hour: u8, minute: u8) -> Time {
    Time::new(hour, minute).expect("a time")
}

impl<S> Sim<S> {
    fn click_on(&mut self, name: &str) {
        self.click(self.rect(name).center());
    }

    fn says(&self, name: &str) -> &str {
        let node = self.find(name).unwrap_or_else(|| panic!("no {name:?}"));
        node.value.as_deref().unwrap_or_default()
    }

    /// The number that a screen reader says.
    fn number(&self, name: &str) -> f64 {
        self.find(name).and_then(|n| n.number).unwrap_or_else(|| panic!("no {name:?}")).now
    }

    fn asks(&mut self, name: &str, request: AccessRequest) {
        let id = self.find(name).unwrap_or_else(|| panic!("no {name:?}")).id;
        self.ctx.access_request(id, request);
        self.frame([]);
        self.idle(2);
    }

    fn draws(&self, text: &str) -> bool {
        let mut draws = self.out.draws.draws.iter();
        draws.any(|d| matches!(&d.op, Op::Text { layout, .. } if layout.text() == text))
    }

    fn rest_at(&mut self, at: Vec2) {
        self.frame([Event::PointerMoved(at)]);
        self.idle(60);
    }
}

// ---- Days and hours ----

type Month = (Date, usize);

fn month(ui: &mut Ui, (date, changes): &mut Month) {
    on_page(ui, |ui| {
        let month = MonthView::new("Garden", date).range(day(2026, 1, 5)..=day(2027, 12, 31));
        let month = month.today(day(2026, 5, 3)).mark(day(2026, 5, 20), "Watered");
        let month = month.mark(day(2026, 5, 20), "Dentist").tint(Color::RED);
        *changes += usize::from(ui.add(month).changed);
    });
}

#[test]
fn a_month_stays_on_the_page_and_tells_its_marks() {
    let mut s = Sim::new((day(2026, 5, 14), 0), month);
    assert_eq!(s.find("14 May 2026").unwrap().selected, Some(true));
    assert_eq!(s.says("20 May 2026"), "Watered, Dentist");
    s.click_on("20 May 2026");
    assert_eq!(s.state, (day(2026, 5, 20), 1));
    s.click_on("20 May 2026");
    assert_eq!(s.state.1, 1, "the same day is no change");
    s.click_on("Next month");
    assert!(s.find("20 May 2026").is_none() && s.find("20 June 2026").is_some());
    assert_eq!(s.state.0, day(2026, 5, 20), "a look at another month chooses nothing");
    s.rests();
}

#[test]
fn the_keys_move_the_day_of_a_month_and_the_page_follows() {
    let mut s = Sim::new((day(2026, 5, 30), 0), month);
    // The two arrows come first.
    s.key(Key::Tab);
    s.key(Key::Tab);
    s.key(Key::Tab);
    s.key(Key::Right);
    assert_eq!(s.state.0, day(2026, 5, 31));
    s.key(Key::Right);
    s.key(Key::Down);
    assert_eq!(s.state, (day(2026, 6, 8), 3), "the focus goes along to the next page");
    s.key(Key::PageUp);
    assert_eq!(s.state.0, day(2026, 5, 8));
    // Keys that nobody has the focus for do nothing, and nothing leaves the range.
    s.state.0 = day(2026, 1, 6);
    s.idle(2);
    assert!(s.find("6 January 2026").is_some(), "the program can turn the page");
    s.click_on("6 January 2026");
    s.key(Key::Up);
    assert_eq!(s.state.0, day(2026, 1, 5));
    s.rests();
}

type Week = Vec<WeekClick>;

fn week(ui: &mut Ui, clicks: &mut Week) {
    on_page(ui, |ui| {
        let monday = day(2026, 5, 11);
        let week = WeekView::new("Week", monday).hours(8..12).now(day(2026, 5, 13), time(9, 30));
        let week = week.event("Swim", monday, time(9, 0), time(10, 0)).text("Pool");
        let week = week.event("Call", monday, time(9, 30), time(11, 0)).tint(Color::TEAL);
        let week = week.event("Late", day(2026, 5, 17), time(18, 0), time(17, 0));
        clicks.extend(week.event("Gone", day(2026, 5, 18), time(1, 0), time(2, 0)).show(ui));
    });
}

#[test]
fn a_week_shows_what_happens_and_tells_what_was_clicked() {
    let mut s = Sim::new(Vec::new(), week);
    assert!(s.find("Gone").is_none(), "it is on another day");
    let (swim, call, late) = (s.rect("Swim"), s.rect("Call"), s.rect("Late"));
    assert!(!swim.intersects(call), "both can be seen");
    assert!(call.min.y > swim.min.y && call.height() > swim.height());
    assert!(late.height() >= 8.0, "what ends too early is still there");
    assert_eq!(s.says("Swim"), "11 May 2026, 9:00 – 10:00, Pool");
    assert_eq!(s.says("Late"), "17 May 2026, 18:00", "it has no end");
    s.click(call.center());
    // Tuesday at a quarter to ten, in the full half hour before it.
    let hour = swim.height() + 2.0;
    s.click(vec2(late.min.x - 5.0 * late.width(), swim.min.y - 1.0 + 0.75 * hour));
    let expected = [WeekClick::Event(1), WeekClick::Free(day(2026, 5, 12), time(9, 30))];
    assert_eq!(s.state, expected);
    s.rests();
}

#[test]
fn a_week_in_little_room_still_shows_every_day() {
    let mut s = Sim::new((), |ui, ()| {
        ui.at(Id::new("narrow"), rect(10.0, 10.0, 180.0, 300.0), |ui| {
            let week = WeekView::new("Week", day(2026, 5, 11)).height(260.0);
            week.event("Something long", day(2026, 5, 17), time(0, 0), time(23, 59)).show(ui);
        });
    });
    let last = s.rect("Something long");
    assert!(last.max.x <= 190.5 && last.width() > 10.0, "{last:?}");
    s.rests();
}

// ---- Numbers ----

#[test]
fn a_knob_turns_by_hand_by_keys_and_for_a_screen_reader() {
    let mut s = Sim::new((0.0f32, 0usize), |ui, (bass, changes)| {
        on_page(ui, |ui| {
            let knob = Knob::new("Bass", bass, -12.0..=12.0).step(0.5);
            *changes += usize::from(ui.add(knob).changed);
        });
    });
    let center = s.rect("Bass").center();
    s.drag(center, center - vec2(0.0, 45.0));
    assert_eq!(s.state.0, 6.0, "a quarter of the way is a quarter of the range");
    s.drag(center, center - vec2(400.0, 0.0));
    assert_eq!(s.state.0, -12.0);
    s.key(Key::Tab);
    s.key(Key::Up);
    assert_eq!(s.state.0, -11.5);
    s.key(Key::End);
    assert_eq!(s.state.0, 12.0);
    s.asks("Bass", AccessRequest::SetNumber(3.2));
    assert_eq!((s.state.0, s.number("Bass")), (3.0, 3.0));
    let before = s.state.1;
    s.click(center);
    assert_eq!(s.state, (3.0, before), "a click turns nothing");
    s.rests();
}

#[test]
fn a_knob_without_a_number_or_a_range_shows_something() {
    let mut s = Sim::new((f32::NAN, 4u8), |ui, (a, b)| {
        ui.add(Knob::new("None", a, 1.0..=2.0));
        ui.add(Knob::new("One", b, 7..=7).diameter(0.0));
    });
    s.key(Key::Tab);
    s.key(Key::Right);
    assert!((1.0..=2.0).contains(&s.state.0));
    s.key(Key::Tab);
    s.key(Key::Right);
    assert_eq!(s.state.1, 7);
    s.rests();
}

#[test]
fn a_waveform_goes_where_it_is_clicked() {
    let mut s = Sim::new((0.0f32, 0usize), |ui, (at, changes)| {
        let loudness: Vec<f32> = (0..300).map(|i| (i as f32 * 0.2).sin()).collect();
        on_page(ui, |ui| {
            let wave = Waveform::new("Voice", &loudness, at).seconds(100.0);
            *changes += usize::from(ui.add(wave).changed);
        });
    });
    let area = s.rect("Voice");
    s.click(area.min + vec2(0.25 * area.width(), 10.0));
    assert_eq!((s.state.1, s.says("Voice")), (1, "0:25 / 1:40"));
    s.key(Key::Tab);
    s.key(Key::Right);
    assert!((s.state.0 - 0.30).abs() < 1e-3, "five seconds, but {}", s.state.0);
    s.key(Key::End);
    s.key(Key::Right);
    assert_eq!(s.state.0, 1.0);
    s.asks("Voice", AccessRequest::SetNumber(50.0));
    assert_eq!(s.state.0, 0.5);
    s.drag(area.center(), area.min - vec2(80.0, 0.0));
    assert_eq!(s.state.0, 0.0);
    s.rests();
}

#[test]
fn a_ring_names_its_parts() {
    let mut s = Sim::new(500.0f32, |ui, width| {
        ui.at(Id::new("page"), rect(50.0, 40.0, *width, 500.0), |ui| {
            let disk = Breakdown::new("Disk").part("Photos", 3.0).part("Music", 1.0);
            ui.add(disk.part("Nothing", 0.0).ring(160.0).middle("4 GB"));
        });
    });
    assert_eq!(s.says("Disk"), "Photos 75%, Music 25%, Nothing 0%");
    assert!(s.draws("4 GB"));
    let ring = s.rect("Disk");
    // At nine o'clock are the photos no more, but the music.
    s.rest_at(ring.center() - vec2(70.0, 20.0));
    assert!(s.draws("25%") && !s.draws("4 GB"));
    s.rest_at(ring.center());
    assert!(s.draws("4 GB"), "the hole belongs to no part");
    s.rests();
    s.state = 90.0;
    s.idle(3);
    assert!(s.rect("Disk").width() <= 90.0);
    s.rests();
}

#[test]
fn a_countdown_draws_once_for_every_second() {
    let mut s = Sim::new((Duration::from_millis(90_061_500), false), |ui, (left, paused)| {
        ui.add(Countdown::new("Start", *left).paused(*paused));
    });
    assert_eq!(s.says("Start"), "1 days, 1 hours, 1 minutes, 2 seconds");
    s.idle(120);
    match s.out.repaint {
        Repaint::After(wait) => assert!((500..510).contains(&wait.as_millis()), "{wait:?}"),
        other => panic!("{other:?}"),
    }
    s.state.0 = Duration::from_secs(59);
    s.idle(1);
    assert!(s.says("Start").starts_with("0 hours, 0 minutes, 59"), "no days are left");
    s.state.1 = true;
    s.rests();
    s.state = (Duration::ZERO, false);
    s.idle(2);
    assert_eq!(s.says("Start"), "0 hours, 0 minutes, 0 seconds");
    s.rests();
}

// ---- Things beside and above each other ----

#[test]
fn the_line_of_a_comparison_is_dragged() {
    let mut s = Sim::new((0.5f32, 0usize), |ui, (at, changes)| {
        on_page(ui, |ui| {
            let r = Compare::new("Roof", at).height(200.0).show(ui, |ui, pane| {
                let area = ui.area();
                let color = if pane == Pane::First { Color::RED } else { Color::BLUE };
                ui.painter().fill(area, 0.0, color);
            });
            *changes += usize::from(r.changed);
        });
    });
    let area = s.rect("Roof");
    assert_eq!(area.size(), vec2(500.0, 200.0));
    // A press a little beside the line does not move it.
    s.click(area.center() + vec2(9.0, 0.0));
    assert_eq!(s.state, (0.5, 0));
    s.drag(area.center() + vec2(9.0, 0.0), area.center() + vec2(109.0, 0.0));
    assert!((s.state.0 - 0.7).abs() < 1e-3, "{}", s.state.0);
    s.click(area.min + vec2(50.0, 50.0));
    assert!((s.state.0 - 0.1).abs() < 1e-3, "{}", s.state.0);
    s.key(Key::Tab);
    s.key(Key::Right);
    assert!((s.state.0 - 0.15).abs() < 1e-3);
    s.asks("Roof", AccessRequest::SetNumber(80.0));
    assert!((s.state.0 - 0.8).abs() < 1e-3);
    let side = |d: &alovira_core::paint::Draw| match &d.op {
        Op::Fill { outline, .. } if outline.rect == area => Some(d.clip),
        _ => None,
    };
    let sides: Vec<Rect> = s.out.draws.draws.iter().filter_map(side).collect();
    assert!(matches!(sides[..], [a, b] if (a.max.x - b.min.x).abs() < 0.01), "{sides:?}");
    s.rests();
}

#[test]
fn a_click_moves_an_item_to_the_other_list() {
    const NAMES: [&str; 4] = ["Name", "Size", "Date", "Owner"];
    let mut s = Sim::new((vec![2, 9, 2], 0usize), |ui, (shown, changes)| {
        on_page(ui, |ui| {
            let list = TransferList::new(&NAMES, shown).titles("Hidden", "Shown");
            *changes += usize::from(list.show(ui).changed);
        });
    });
    assert_eq!((s.says("Hidden"), s.says("Shown")), ("3", "1"));
    assert_eq!(s.state, (vec![2, 9, 2], 0), "a look changes nothing");
    s.click_on("Add Owner");
    assert_eq!(s.state, (vec![2, 3], 1), "what no item has is gone with the first change");
    s.click_on("Remove Date");
    assert_eq!(s.state.0, [3]);
    s.click_on("Add all");
    assert_eq!(s.state.0, [3, 0, 1, 2]);
    s.click_on("Add all");
    assert_eq!(s.state.1, 3, "there is nothing left to add");
    s.click_on("Remove all");
    assert_eq!((s.state.0.len(), s.state.1), (0, 4));
    // The button, then the first item. The focus goes on to the one after it.
    s.key(Key::Tab);
    while !s.find("Add Name").is_some_and(|n| Some(n.id) == s.ctx.focus()) {
        s.key(Key::Tab);
    }
    s.key(Key::Enter);
    s.key(Key::Enter);
    assert_eq!(s.state.0, [0, 1]);
    s.rests();
}

#[test]
fn lists_go_below_each_other_where_there_is_little_room() {
    let items: Vec<String> = (0..10_000).map(|i| format!("Item {i}")).collect();
    let mut s = Sim::new((items, Vec::new()), |ui, (items, chosen)| {
        ui.at(Id::new("narrow"), rect(10.0, 10.0, 200.0, 500.0), |ui| {
            TransferList::new(items, chosen).titles("All", "Mine").height(160.0).show(ui);
        });
    });
    assert!(s.rect("Mine").min.y >= s.rect("All").max.y);
    let rows = s.out.access.as_ref().unwrap().iter().filter(|n| n.name.starts_with("Add It"));
    assert!(rows.count() < 12, "only those that can be seen are asked for");
    s.rests();
}

#[test]
fn a_card_stays_while_the_pointer_goes_over_to_it() {
    let mut s = Sim::new(0usize, |ui, clicks| {
        on_page(ui, |ui| {
            ui.space(100.0);
            let name = ui.button("Ada");
            name.hover_card(ui, 240.0, |ui| {
                ui.label("Writes programs");
                *clicks += usize::from(ui.button("Follow").clicked);
            });
        });
    });
    let name = s.rect("Ada");
    s.frame([Event::PointerMoved(name.center())]);
    s.idle(6);
    assert!(s.find("Follow").is_none(), "not at once");
    s.idle(60);
    let follow = s.rect("Follow");
    s.pull_free(name.center(), follow.center());
    s.click(follow.center());
    assert_eq!(s.state, 1);
    s.rest_at(vec2(700.0, 580.0));
    assert!(s.find("Follow").is_none());
    s.rests();
    // The keyboard opens it as well, and Escape closes it for as long as the focus stays.
    s.key(Key::Tab);
    assert!(s.find("Follow").is_some());
    s.key(Key::Escape);
    assert!(s.find("Follow").is_none());
    s.rests();
    // A press on the widget does what the widget is for.
    s.rest_at(name.center());
    s.click(name.center());
    s.idle(60);
    assert!(s.find("Follow").is_none());
}

impl<S> Sim<S> {
    /// Moves the pointer without pressing.
    fn pull_free(&mut self, from: Vec2, to: Vec2) {
        for i in 0..=30 {
            self.frame([Event::PointerMoved(from.lerp(to, i as f32 / 30.0))]);
        }
    }
}

// ---- Code, lines and tours ----

#[test]
fn code_has_numbers_and_can_be_copied() {
    let mut s = Sim::new((), |ui, ()| {
        let code = "let a = 1;\nlet b = 2;\n\nlet c = a + b;\n";
        let spans = [Span::new(0..3, Mark::color(Color::PURPLE)), Span::new(30..999, Mark::BOLD)];
        on_page(ui, |ui| {
            let block = CodeBlock::new(code).title("sum.rs").numbers_from(98).mark(99..=99);
            ui.add(block.spans(&spans));
        });
    });
    assert!(s.draws("98") && s.draws("101") && !s.draws("102"));
    assert_eq!(s.says("sum.rs"), "let a = 1;\nlet b = 2;\n\nlet c = a + b;");
    s.frame([Event::PointerMoved(s.rect("Copy").center())]);
    s.frame([Event::PointerDown]);
    s.frame([Event::PointerUp]);
    let text = "let a = 1;\nlet b = 2;\n\nlet c = a + b;\n";
    let copied = s.out.commands.iter().any(|c| matches!(c, Command::Copy(t) if t == text));
    assert!(copied, "all of it, {:?}", s.out.commands);
    s.idle(1);
    assert!(s.find("Copied").is_some());
    s.rests();
    assert!(s.find("Copy").is_some());
}

#[test]
fn long_code_scrolls_with_its_numbers() {
    let mut s = Sim::new((), |ui, ()| {
        let code: Vec<String> =
            (1..=200).map(|i| format!("line {i} {}", "x".repeat(200))).collect();
        on_page(ui, |ui| _ = ui.add(CodeBlock::new(code.join("\n")).numbers().height(180.0)));
    });
    assert!(s.draws("1") && !s.draws("100"));
    s.frame([Event::PointerMoved(vec2(300.0, 100.0))]);
    s.frame([Event::Scroll(vec2(0.0, -1800.0))]);
    s.idle(120);
    let seen: Vec<usize> = (1..=200).filter(|i| s.draws(&i.to_string())).collect();
    assert!(seen.len() < 14 && seen[0] > 80, "{seen:?}");
    s.rests();
}

#[test]
fn long_lines_of_code_keep_away_from_the_button() {
    let mut s = Sim::new((), |ui, ()| {
        let spans = [Span::new(0..900, Mark::color(Color::TEAL))];
        on_page(ui, |ui| _ = ui.add(CodeBlock::new("word ".repeat(90)).spans(&spans)));
    });
    let button = s.rect("Copy");
    let draws = &s.out.draws.draws;
    let glyphs = draws.iter().filter(|d| matches!(d.op, Op::Text { .. }));
    let ends: Vec<f32> = glyphs.map(|d| d.clip.max.x).collect();
    assert!(!ends.is_empty() && ends.iter().all(|x| *x <= button.min.x), "{ends:?} {button:?}");
    s.rests();
}

#[test]
fn the_longest_time_can_be_left() {
    let s = Sim::new((), |ui, ()| {
        on_page(ui, |ui| _ = ui.add(Countdown::new("For ever", Duration::MAX)));
    });
    assert!(s.says("For ever").starts_with("213503982334601 days"));
}

#[test]
fn a_signature_is_drawn_and_taken_back() {
    let mut s = Sim::new((Vec::new(), 0usize), |ui, (lines, changes)| {
        on_page(ui, |ui| {
            let pad = SignaturePad::new("Signature", lines).hint("Sign here");
            *changes += usize::from(ui.add(pad).changed);
        });
    });
    assert_eq!(s.says("Signature"), "Sign here");
    assert!(s.find("Clear").is_none());
    let area = s.rect("Signature");
    s.drag(area.min + vec2(40.0, 90.0), area.min + vec2(140.0, 40.0));
    s.drag(area.min + vec2(60.0, 90.0), area.max + vec2(500.0, 500.0));
    assert_eq!(s.state.0.len(), 2);
    assert_eq!(
        (s.state.0[0][0], s.state.0[0].last()),
        (vec2(40.0, 90.0), Some(&vec2(140.0, 40.0)))
    );
    let inside = Rect::from_min_size(Vec2::ZERO, area.size());
    assert!(s.state.0[1].iter().all(|p| inside.clamp(*p) == *p), "a line ends at the edge");
    s.key(Key::Tab);
    s.key(Key::Backspace);
    assert_eq!(s.state.0.len(), 1);
    let before = s.state.1;
    s.click_on("Clear");
    assert_eq!((s.state.0.len(), s.state.1), (0, before + 1));
    s.key(Key::Backspace);
    assert_eq!(s.state.1, before + 1);
    s.rests();
}

fn tour(ui: &mut Ui, (stop, clicks): &mut (Option<usize>, usize)) {
    on_page(ui, |ui| {
        let new = ui.button("New");
        *clicks += usize::from(new.clicked);
        let tour = Tour::new(stop).stop(Rect::ZERO, "Welcome", "It is short.");
        tour.stop(new.rect, "Write", "")
            .stop(rect(700.0, 550.0, 90.0, 40.0), "End", "Here.")
            .show(ui);
    });
}

#[test]
fn a_tour_leads_from_stop_to_stop() {
    let mut s = Sim::new((Some(0), 0), tour);
    s.idle(60);
    assert!(s.find("Welcome").is_some() && s.find("Back").is_none());
    let new = s.rect("New").center();
    s.click(new);
    assert_eq!(s.state, (Some(0), 0), "the page waits");
    s.click_on("Next");
    assert_eq!(s.state.0, Some(1));
    let card = s.rect("Write");
    assert!(card.min.y > new.y && card.min.y < new.y + 120.0, "it is beside the button: {card:?}");
    s.key(Key::Right);
    s.key(Key::Right);
    assert_eq!(s.state.0, Some(2), "the arrow does not end it");
    let screen = rect(0.0, 0.0, 800.0, 600.0);
    assert!(screen.contains_rect(s.rect("Here.")) && screen.contains_rect(s.rect("Done")));
    s.click_on("Back");
    s.key(Key::Enter);
    s.key(Key::Enter);
    assert_eq!(s.state.0, None);
    assert!(s.find("End").is_none());
    s.click(new);
    assert_eq!(s.state.1, 1, "the page is free again");
    s.rests();
}

#[test]
fn a_tour_ends_by_escape_and_where_there_is_no_stop() {
    let mut s = Sim::new((Some(1), 0), tour);
    s.idle(60);
    s.key(Key::Escape);
    assert_eq!(s.state.0, None);
    s.state.0 = Some(7);
    s.idle(2);
    assert_eq!(s.state.0, None);
    s.rests();
}

#[test]
fn a_line_that_was_taken_away_does_not_go_on_in_another() {
    let mut s = Sim::new(Vec::new(), |ui, lines| {
        on_page(ui, |ui| _ = ui.add(SignaturePad::new("Signature", lines)));
    });
    let at = s.rect("Signature").min;
    s.drag(at + vec2(40.0, 90.0), at + vec2(140.0, 40.0));
    let first = s.state.clone();
    s.key(Key::Tab);
    s.pull(at + vec2(60.0, 90.0), at + vec2(200.0, 90.0));
    s.key(Key::Backspace);
    assert_eq!(s.state, first);
    s.frame([Event::PointerMoved(at + vec2(300.0, 50.0))]);
    s.frame([Event::PointerUp]);
    assert_eq!(s.state, first, "the hand still moves");
    s.drag(at + vec2(60.0, 90.0), at + vec2(200.0, 90.0));
    assert_eq!(s.state.len(), 2);
}

#[test]
fn cards_open_on_labels_with_the_same_text() {
    let mut s = Sim::new((), |ui, ()| {
        ui.padded(40.0, |ui| {
            for i in 0..2 {
                ui.keyed(i, |ui| {
                    let name = ui.label("Anna");
                    name.hover_card(ui, 200.0, |ui| _ = ui.label("About"));
                    ui.space(200.0);
                });
            }
        });
    });
    s.frame([Event::PointerMoved(s.rect("Anna").center())]);
    s.idle(60);
    assert!(s.find("About").is_some());
}

#[test]
fn the_tooltip_of_a_label_is_told() {
    let mut s = Sim::new((), |ui, ()| {
        ui.label("CPU").tooltip(ui, "Processor load");
        ui.heading("Memory").tooltip(ui, "How much is used");
    });
    s.idle(1);
    assert_eq!(s.find("CPU").unwrap().hint.as_deref(), Some("Processor load"));
    assert_eq!(s.find("Memory").unwrap().hint.as_deref(), Some("How much is used"));
}

#[test]
fn a_message_that_has_no_room_is_not_there() {
    let mut s = Sim::new(true, |ui, say| {
        if std::mem::take(say) {
            ["One", "Two", "Three", "Four"].into_iter().for_each(|t| ui.toast(t));
        }
    });
    s.idle(60);
    assert!(s.find("One").is_none() && s.find("Two").is_some() && s.find("Four").is_some());
}
