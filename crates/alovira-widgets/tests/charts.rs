//! Looks at charts closely.

mod common;
mod person;

use alovira_core::input::{Event, Key, Modifiers, Pinch};
use alovira_core::paint::Op;
use alovira_core::{Id, Ui, Vec2, rect, vec2};
use alovira_widgets::{Candle, Chart, Histogram, Scatter, Scroll};
use common::Sim;

/// The texts that are seen now.
fn texts<S>(s: &Sim<S>) -> Vec<String> {
    let texts = s.out.draws.draws.iter().filter_map(|d| match &d.op {
        Op::Text { layout, .. } => Some(layout.text().to_owned()),
        _ => None,
    });
    texts.collect()
}

fn sees<S>(s: &Sim<S>, text: &str) -> bool {
    texts(s).iter().any(|t| t == text)
}

struct Page {
    values: Vec<f32>,
    scrolled: f32,
}

fn long(ui: &mut Ui, p: &mut Page) {
    ui.at(Id::new("at"), rect(50.0, 50.0, 500.0, 200.0), |ui| {
        let scroll = Scroll::vertical().id("page").height(200.0);
        p.scrolled = scroll.offset(ui).y;
        scroll.show(ui, |ui| {
            ui.add(Chart::new("Load").line("All", &p.values).zooms());
            ui.space(900.0);
        });
    });
}

fn thousand() -> Sim<Page> {
    let values = (0..1000).map(|i| if i < 500 { 10.0 } else { 9000.0 }).collect();
    Sim::new(Page { values, scrolled: 0.0 }, long)
}

fn ctrl(s: &mut Sim<Page>, ctrl: bool) {
    s.frame([Event::Modifiers(Modifiers { ctrl, command: ctrl, ..Modifiers::default() })]);
}

#[test]
fn a_part_of_a_chart_fills_it() {
    let mut s = thousand();
    assert!(sees(&s, "10.0K") && s.find("Show all").is_none(), "{:?}", texts(&s));
    s.frame([Event::PointerMoved(vec2(120.0, 120.0))]);
    ctrl(&mut s, true);
    s.frame([Event::Scroll(vec2(0.0, 600.0))]);
    ctrl(&mut s, false);
    s.idle(60);
    assert_eq!(s.state.scrolled, 0.0, "it zooms instead");
    assert!(!sees(&s, "10.0K"), "the axis follows what is seen: {:?}", texts(&s));
    // To the end with the keys.
    s.click(vec2(300.0, 120.0));
    for _ in 0..20 {
        s.key(Key::Right);
    }
    s.idle(60);
    assert!(texts(&s).iter().all(|t| t != "10"), "{:?}", texts(&s));
    s.click(s.rect("Show all").center());
    assert!(sees(&s, "10.0K") && s.find("Show all").is_none());
    s.rests();
}

#[test]
fn a_page_still_scrolls_over_a_chart() {
    let mut s = thousand();
    s.frame([Event::PointerMoved(vec2(300.0, 120.0))]);
    s.frame([Event::Scroll(vec2(0.0, -50.0))]);
    s.idle(60);
    assert!(s.state.scrolled > 40.0, "{}", s.state.scrolled);
    assert!(s.find("Show all").is_none());
}

#[test]
fn two_fingers_and_a_double_click_zoom() {
    let mut s = thousand();
    let at = vec2(300.0, 120.0);
    s.frame([Event::Pinch(Pinch { center: at, scale: 4.0, moved: Vec2::ZERO })]);
    s.idle(60);
    assert!(s.find("Show all").is_some());
    s.frame([Event::PointerMoved(at)]);
    for e in [Event::PointerDown, Event::PointerUp, Event::PointerDown, Event::PointerUp] {
        s.frame([e]);
    }
    s.idle(60);
    assert!(s.find("Show all").is_none());
}

#[test]
fn candles_show_all_their_prices() {
    let mut s = Sim::new(
        vec![
            Candle::new(10.0, 14.0, 9.0, 12.0),
            Candle::new(12.0, 13.0, 3.0, 4.0),
            Candle::new(f32::NAN, 1.0, 1.0, 1.0),
        ],
        |ui, c| {
            ui.at(Id::new("at"), rect(50.0, 50.0, 500.0, 300.0), |ui| {
                ui.add(Chart::new("Price").candles("Shares", c).labels(&["Mon", "Tue", "Wed"]));
            });
        },
    );
    s.frame([Event::PointerMoved(vec2(300.0, 120.0))]);
    s.idle(30);
    for text in ["Tue", "Open", "13", "3", "4"] {
        assert!(sees(&s, text), "{text}: {:?}", texts(&s));
    }
    // A great many still take one shape for each pixel at most.
    s.state = (0..200_000).map(|i| Candle::new(1.0, 3.0, 0.0, (i % 3) as f32)).collect();
    s.idle(30);
    assert!(s.out.draws.draws.len() < 3000, "{}", s.out.draws.draws.len());
    s.rests();
    s.state.clear();
    s.rests();
}

#[test]
fn a_histogram_counts() {
    let mut s = Sim::new(vec![1.0, 1.5, 2.5, 9.9, f32::NAN], |ui, v| {
        ui.at(Id::new("at"), rect(50.0, 50.0, 500.0, 300.0), |ui| {
            ui.add(Histogram::new("Times", v).range(0.0..=10.0).steps(5).unit(" s"));
        });
    });
    let said = s.find("Times").and_then(|n| n.value.clone());
    assert_eq!(said.as_deref(), Some("0 to 2 s: 2"));
    s.frame([Event::PointerMoved(vec2(540.0, 120.0))]);
    s.idle(30);
    assert!(sees(&s, "8 to 10 s"), "{:?}", texts(&s));
    s.state.clear();
    s.rests();
}

type Points = Vec<(f32, f32)>;

#[test]
fn points_say_their_numbers() {
    let mut s = Sim::new(vec![(0.0, 0.0), (5.0, 5.0), (10.0, 10.0)], |ui, p: &mut Points| {
        ui.at(Id::new("at"), rect(50.0, 50.0, 500.0, 300.0), |ui| {
            let chart = Scatter::new("Plants").points("Basil", p).points("Mint", &[]);
            ui.add(chart.units(" h", " cm").zooms());
        });
    });
    let said = s.find("Plants").and_then(|n| n.value.clone());
    assert_eq!(said.as_deref(), Some("Basil: 3; Mint: 0"));
    let mut found = false;
    for x in 0..50 {
        s.frame([Event::PointerMoved(vec2(290.0 + x as f32, 182.0))]);
        s.idle(1);
        found |= sees(&s, "5.0 cm") && sees(&s, "5.0 h");
    }
    assert!(found);
    s.frame([Event::Pinch(Pinch { center: vec2(200.0, 200.0), scale: 5.0, moved: Vec2::ZERO })]);
    s.idle(60);
    assert!(s.find("Show all").is_some());
    s.rests();
    for odd in [vec![], vec![(f32::NAN, 1.0)], vec![(1.0, 1.0)], vec![(f32::MAX, f32::MIN); 3]] {
        s.state = odd;
        s.rests();
    }
    s.state = (0..100_000).map(|i| (i as f32 * 0.7 % 97.0, i as f32 * 1.3 % 89.0)).collect();
    s.idle(3);
    assert!(s.out.draws.draws.len() < 60_000, "{}", s.out.draws.draws.len());
}

#[test]
fn many_steps_have_numbers_up_to_the_end() {
    let s = Sim::new(vec![1.0, 99.0], |ui, v: &mut Vec<f32>| {
        ui.at(Id::new("at"), rect(50.0, 50.0, 500.0, 300.0), |ui| {
            ui.add(Histogram::new("Times", v).range(0.0..=100.0).steps(100).unit(" s"));
        });
    });
    // Which of them have room depends on the font of the system.
    let last =
        texts(&s).iter().filter_map(|t| t.strip_suffix(" s")?.parse().ok()).fold(0.0, f32::max);
    assert!(sees(&s, "0 s") && (85.0..=100.0).contains(&last), "{:?}", texts(&s));
    let s = Sim::new(vec![0.5], |ui, v: &mut Vec<f32>| {
        ui.add(Histogram::new("Parts", v).range(0.0..=1.0).steps(3));
    });
    assert!(!texts(&s).iter().any(|t| t.contains("333")), "{:?}", texts(&s));
}
