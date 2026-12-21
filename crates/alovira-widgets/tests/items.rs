//! Long lists whose items have any height.

mod common;

use alovira_core::context::Repaint;
use alovira_core::input::Event;
use alovira_core::{Context, Id, Rect, Ui, rect, vec2};
use alovira_widgets::Scroll;
use common::Sim;

const VIEW: Rect = Rect { min: vec2(50.0, 50.0), max: vec2(350.0, 350.0) };

#[derive(Default)]
struct List {
    items: Vec<u64>,
    /// The ones that were asked for, and where they are.
    shown: Vec<(u64, Rect)>,
    stick: bool,
    go: Option<usize>,
    /// This one is much higher than before.
    open: Option<u64>,
}

fn page(ui: &mut Ui, s: &mut List) {
    s.shown.clear();
    let List { items, shown, open, .. } = s;
    ui.at(Id::new("region"), VIEW, |ui| {
        ui.spacing = 6.0;
        let mut area = Scroll::vertical().insets(10.0, 20.0);
        if s.stick {
            area = area.stick_to_end();
        }
        if let Some(i) = s.go.take() {
            area.scroll_to_item(ui, i);
        }
        area.show_items(
            ui,
            40.0,
            items.len(),
            |i| items[i],
            |ui, i| {
                let id = items[i];
                let more = if *open == Some(id) { 100.0 } else { 0.0 };
                let place = ui.allocate(vec2(100.0, 15.0 + (id * 37 % 80) as f32 + more));
                shown.push((id, place));
            },
        );
    });
}

fn list(count: u64, stick: bool) -> Sim<List> {
    let state = List { items: (0..count).collect(), stick, ..List::default() };
    let mut s = Sim::start(Context::default(), 1, state, page);
    s.frame([Event::PointerMoved(vec2(100.0, 100.0))]);
    s
}

/// Where an item is, which has to be there.
fn y(s: &Sim<List>, id: u64) -> f32 {
    let shown = &s.state.shown;
    shown.iter().find(|i| i.0 == id).unwrap_or_else(|| panic!("no {id} in {shown:?}")).1.min.y
}

/// No gaps, nothing twice, and nothing that is far away.
fn check(s: &Sim<List>) {
    let shown = &s.state.shown;
    assert!(!shown.is_empty() && shown.len() < 24, "{}", shown.len());
    for pair in shown.windows(2) {
        assert!((pair[1].1.min.y - pair[0].1.max.y - 6.0).abs() < 0.02, "{shown:?}");
    }
    let (first, last) = (shown[0], shown[shown.len() - 1]);
    assert!(first.1.min.y <= VIEW.min.y + 10.0, "{first:?}");
    let end = Some(&last.0) == s.state.items.last();
    assert!(last.1.max.y >= VIEW.max.y || end, "{last:?}");
}

#[test]
fn only_visible_items_are_asked_for() {
    let mut s = list(200_000, false);
    check(&s);
    assert_eq!((s.state.shown[0].0, y(&s, 0)), (0, 60.0));
    for _ in 0..40 {
        s.frame([Event::Scroll(vec2(0.0, -3000.0))]);
        check(&s);
    }
    s.idle(60);
    check(&s);
    assert!(s.state.shown[0].0 > 1500);
    // Until the scroll bar is gone.
    s.idle(120);
    assert_eq!(s.out.repaint, Repaint::Wait);
}

#[test]
fn nothing_jumps_while_items_are_seen_for_the_first_time() {
    let mut s = list(100_000, false);
    s.state.go = Some(60_000);
    s.frame([]);
    assert!((y(&s, 60_000) - 60.0).abs() < 0.3, "{}", y(&s, 60_000));
    // Up, where no item was measured yet, and down again.
    for (by, n) in [(35.0, 60), (-35.0, 90)] {
        for _ in 0..n {
            let before = s.state.shown.clone();
            s.frame([Event::Scroll(vec2(0.0, by))]);
            check(&s);
            let moves: Vec<f32> = before
                .iter()
                .filter_map(|(id, r)| {
                    Some(s.state.shown.iter().find(|n| n.0 == *id)?.1.min.y - r.min.y)
                })
                .collect();
            assert!(!moves.is_empty());
            for m in moves {
                assert!((-0.6..=36.0).contains(&(m * by.signum())), "{m}");
            }
        }
        s.idle(40);
    }
}

#[test]
fn a_chat_stays_at_its_end() {
    let mut s = list(5_000, true);
    let at_end = |s: &Sim<List>| {
        let last = s.state.shown[s.state.shown.len() - 1];
        last.0 + 1 == s.state.items.len() as u64 && (last.1.max.y - 330.0).abs() < 0.6
    };
    assert!(at_end(&s), "it starts there: {:?}", s.state.shown);
    s.state.items.push(5_000);
    s.frame([]);
    assert!(!at_end(&s), "it glides");
    s.idle(60);
    assert!(at_end(&s), "{:?}", s.state.shown);
    // The last one gets higher.
    s.state.open = Some(5_000);
    s.idle(3);
    assert!(at_end(&s), "{:?}", s.state.shown);

    s.frame([Event::Scroll(vec2(0.0, 400.0))]);
    s.idle(60);
    let (id, place) = s.state.shown[2];
    s.state.items.extend(5_001..5_020);
    s.idle(30);
    assert!((y(&s, id) - place.min.y).abs() < 0.3, "who reads is left alone");
    s.frame([Event::Scroll(vec2(0.0, -9000.0))]);
    s.idle(120);
    assert!(at_end(&s), "{:?}", s.state.shown);
    s.state.items.push(5_020);
    s.idle(60);
    assert!(at_end(&s), "it follows again");
}

#[test]
fn what_is_read_stays_when_older_items_come() {
    let mut s = list(300, false);
    s.state.go = Some(100);
    s.frame([]);
    let before = y(&s, 101);
    s.state.items.splice(0..0, 1000..1200);
    s.frame([]);
    assert!((y(&s, 101) - before).abs() < 0.3, "{} {before}", y(&s, 101));
    // Some above it go, and so do the two before it, of which a part is visible.
    s.state.items.retain(|i| *i < 1000 && *i > 30 && *i != 99 && *i != 100);
    s.frame([]);
    assert!((y(&s, 101) - before).abs() < 0.3, "{} {before}", y(&s, 101));

    // At the start the new ones are what the user wants to see.
    s.state.go = Some(0);
    s.frame([]);
    s.state.items.splice(0..0, 2000..2005);
    s.idle(5);
    assert_eq!(y(&s, 2000), 60.0);
    check(&s);
}

#[test]
fn an_item_grows_downward() {
    let mut s = list(1_000, false);
    s.state.go = Some(500);
    s.frame([]);
    let (here, next) = (y(&s, 501), y(&s, 502));
    s.state.open = Some(501);
    s.frame([]);
    assert!((y(&s, 501) - here).abs() < 0.3);
    assert!((y(&s, 502) - next - 100.0).abs() < 0.3);
}

#[test]
fn lists_may_be_empty_short_or_change_completely() {
    let mut s = list(0, true);
    assert!(s.state.shown.is_empty());
    s.state.go = Some(9);
    s.idle(3);
    s.state.items = vec![7];
    s.idle(40);
    assert_eq!(y(&s, 7), 60.0, "a short list starts at the top");
    s.state.items = (0..900).collect();
    s.idle(90);
    check(&s);
    s.state.go = Some(usize::MAX);
    s.idle(60);
    assert_eq!(s.state.shown.last().map(|i| i.0), Some(899));
    s.state.items = (5000..5003).collect();
    s.idle(90);
    assert_eq!(s.state.shown.len(), 3);
    s.state.items.clear();
    s.idle(90);
    assert!(s.state.shown.is_empty());
    assert_eq!(s.out.repaint, Repaint::Wait);
}

#[test]
fn a_plain_area_can_stay_at_its_end_too() {
    let mut s = Sim::start(Context::default(), 1, (30, 0.0), |ui, s| {
        ui.at(Id::new("region"), rect(0.0, 0.0, 300.0, 200.0), |ui| {
            ui.spacing = 0.0;
            Scroll::vertical().stick_to_end().show(ui, |ui| {
                (0..s.0).for_each(|_| s.1 = ui.allocate(vec2(50.0, 20.0)).max.y);
            });
        });
    });
    assert_eq!(s.state.1, 200.0);
    s.state.0 = 40;
    s.idle(60);
    assert_eq!(s.state.1, 200.0);
}

#[test]
fn a_long_list_comes_to_rest_far_down() {
    let mut s = list(100_000, true);
    for (i, by) in [5000.0, -770.0, 333.3, 41.7, -1234.5, 9000.0, 17.3].into_iter().enumerate() {
        s.frame([Event::Scroll(vec2(0.0, by))]);
        s.idle(200);
        assert_eq!(s.out.repaint, Repaint::Wait, "{i}: {:?}", s.state.shown);
        check(&s);
    }
}

#[test]
fn a_million_rows_come_to_rest_too() {
    let mut s = Sim::start(Context::default(), 1, 0, |ui, first| {
        ui.at(Id::new("region"), VIEW, |ui| {
            let area = Scroll::vertical();
            if ui.ctx.frame() < 3 {
                area.scroll_to(ui, vec2(0.0, 2e7));
            }
            *first = area.show_rows(ui, 24.0, 1_000_000, |_, rows| rows.start);
        });
    });
    s.frame([Event::PointerMoved(vec2(100.0, 100.0))]);
    for by in [5000.0, -770.0, 333.3, 41.7, -1234.5, 17.3] {
        s.frame([Event::Scroll(vec2(0.0, by))]);
        s.idle(200);
        assert_eq!(s.out.repaint, Repaint::Wait, "{by} {}", s.state);
    }
}
