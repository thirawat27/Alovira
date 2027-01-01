//! Uses the widgets with a finger, without a window or a graphics card.

mod common;

use alovira_core::context::{Repaint, Viewport};
use alovira_core::input::{Event, Touch};
use alovira_core::{Color, Context, Icon, Id, Insets, Rect, Sense, Ui, Vec2, rect, vec2};
use alovira_widgets::{
    MenuButton, MenuItem, ResponseExt, Scroll, Slider, Swipe, TextField, Toggle, Widgets,
};
use common::Sim;

#[derive(Default)]
struct Page {
    /// How far the list is scrolled.
    offset: Vec2,
    clicks: u32,
    menus: u32,
    first: Rect,
    value: f64,
    on: bool,
    text: String,
    items: Vec<u32>,
    chosen: Option<usize>,
}

fn sim(page: fn(&mut Ui, &mut Page)) -> Sim<Page> {
    Sim::start(Context::default(), 1, Page::default(), page)
}

impl Sim<Page> {
    fn touch(&mut self, what: Touch, at: Vec2) {
        self.frame([Event::Touch(what, at)]);
    }

    /// Moves a finger without lifting it.
    fn slide(&mut self, from: Vec2, to: Vec2, frames: usize) {
        self.touch(Touch::Down, from);
        for i in 1..=frames {
            self.touch(Touch::Moved, from.lerp(to, i as f32 / frames as f32));
        }
    }

    fn tap(&mut self, at: Vec2) {
        self.touch(Touch::Down, at);
        self.idle(2);
        self.touch(Touch::Up, at);
        self.idle(2);
    }

    fn y(&self) -> f32 {
        self.state.offset.y
    }
}

/// A list of buttons that fills the window.
fn list(ui: &mut Ui, s: &mut Page) {
    let area = Scroll::vertical();
    area.clone().show(ui, |ui| {
        for i in 0..80 {
            let r = ui.button(format!("Button {i}"));
            s.clicks += u32::from(r.clicked);
            if i == 0 {
                s.first = r.rect;
            }
        }
    });
    s.offset = area.offset(ui);
}

const LOW: Vec2 = vec2(40.0, 500.0);
const HIGH: Vec2 = vec2(40.0, 200.0);

// ---- Scrolling ----

#[test]
fn content_stays_under_the_finger_and_nothing_is_clicked() {
    let mut s = sim(list);
    let start = s.state.first.min.y;
    s.slide(LOW, HIGH, 30);
    // The first points tell a tap from a pull.
    assert!((285.0..=300.0).contains(&s.y()), "{}", s.y());
    assert!((start - s.state.first.min.y - s.y()).abs() <= 1.0, "it lags behind");
    s.idle(20);
    let rested = s.y();
    s.touch(Touch::Up, HIGH);
    s.idle(60);
    assert_eq!(s.y(), rested, "a finger that rested throws nothing");
    assert_eq!(s.state.clicks, 0);
}

#[test]
fn a_quick_finger_throws_the_content_until_it_comes_to_rest() {
    let mut s = sim(list);
    s.slide(LOW, HIGH, 8);
    let held = s.y();
    s.touch(Touch::Up, HIGH);
    s.idle(10);
    let soon = s.y();
    assert!(soon > held + 100.0, "{held} to {soon}");
    s.idle(300);
    let end = s.y();
    assert!(end > soon);
    s.idle(30);
    assert_eq!(s.y(), end);
    assert_eq!(s.out.repaint, Repaint::Wait, "the window sleeps again");
    assert_eq!(s.state.clicks, 0);
}

#[test]
fn a_flick_within_one_frame_is_no_tap() {
    let mut s = sim(list);
    s.frame([
        Event::Touch(Touch::Down, LOW),
        Event::Touch(Touch::Moved, LOW.lerp(HIGH, 0.5)),
        Event::Touch(Touch::Up, HIGH),
    ]);
    s.idle(120);
    assert!(s.y() > 100.0, "{}", s.y());
    assert_eq!(s.state.clicks, 0);
}

#[test]
fn a_tap_stops_what_glides_and_the_next_one_clicks() {
    let mut s = sim(list);
    s.slide(LOW, HIGH, 8);
    s.touch(Touch::Up, HIGH);
    s.idle(5);
    s.touch(Touch::Down, HIGH);
    let caught = s.y();
    s.idle(10);
    s.touch(Touch::Up, HIGH);
    s.idle(30);
    assert!((s.y() - caught).abs() < 1.0, "{caught} went on to {}", s.y());
    assert_eq!(s.state.clicks, 0);
    // In the middle of the button that is there now.
    let pitch = (s.state.first.height() + s.ctx.theme.spacing).max(1.0);
    let row = ((HIGH.y - s.state.first.min.y) / pitch).floor();
    let at = vec2(40.0, s.state.first.center().y + row * pitch);
    s.tap(at);
    assert_eq!(s.state.clicks, 1);
}

#[test]
fn the_ends_give_way_and_spring_back() {
    let mut s = sim(list);
    let start = s.state.first.min.y;
    s.slide(HIGH, LOW, 20);
    let given = s.state.first.min.y - start;
    assert!((10.0..=46.5).contains(&given), "{given}");
    s.idle(20);
    assert!((s.state.first.min.y - start - given).abs() < 0.5, "it holds under the finger");
    s.touch(Touch::Up, LOW);
    s.idle(120);
    assert!((s.state.first.min.y - start).abs() < 0.6);

    // Thrown against the far end, it does not stay past it.
    for _ in 0..12 {
        s.slide(LOW, vec2(40.0, 20.0), 4);
        s.touch(Touch::Up, vec2(40.0, 20.0));
        s.idle(3);
    }
    s.idle(45);
    let end = s.y();
    s.idle(120);
    assert!((s.y() - end).abs() < 1.0, "{end} to {}", s.y());
}

#[test]
fn a_canceled_finger_throws_and_clicks_nothing() {
    let mut s = sim(list);
    s.slide(LOW, HIGH, 8);
    let held = s.y();
    s.touch(Touch::Canceled, HIGH);
    s.idle(60);
    assert_eq!(s.y(), held);
    s.touch(Touch::Down, HIGH);
    s.touch(Touch::Canceled, HIGH);
    s.frame([Event::Focus(false)]);
    s.idle(5);
    assert_eq!(s.state.clicks, 0);
}

#[test]
fn areas_in_each_other_share_the_finger_by_direction() {
    let mut s = sim(|ui, s| {
        let (outer, inner) = (Scroll::vertical(), Scroll::horizontal().height(80.0));
        outer.clone().show(ui, |ui| {
            inner.clone().show(ui, |ui| {
                (0..40).for_each(|i| _ = ui.button(format!("Side {i}")));
            });
            s.offset.x = inner.offset(ui).x;
            (0..60).for_each(|i| _ = ui.button(format!("Down {i}")));
        });
        s.offset.y = outer.offset(ui).y;
    });
    s.slide(vec2(400.0, 40.0), vec2(200.0, 60.0), 20);
    s.idle(10);
    s.touch(Touch::Up, vec2(200.0, 60.0));
    s.idle(5);
    let x = s.state.offset.x;
    assert!(x > 150.0 && s.y() == 0.0, "{:?}", s.state.offset);
    s.slide(vec2(400.0, 60.0), vec2(390.0, 5.0), 20);
    assert!(s.state.offset.x == x && s.y() > 30.0, "{:?}", s.state.offset);
}

// ---- Taps, menus and dragging ----

#[test]
fn a_tap_clicks_once_and_leaves_nothing_hovered() {
    let mut s = sim(list);
    let at = s.state.first.center();
    s.tap(at);
    assert_eq!(s.state.clicks, 1);
    assert_eq!(s.ctx.input.pointer, None);
    // Down and up can arrive together.
    s.frame([Event::Touch(Touch::Down, at), Event::Touch(Touch::Up, at)]);
    s.idle(3);
    assert_eq!(s.state.clicks, 2);
}

#[test]
fn a_resting_finger_opens_a_menu_instead_of_clicking() {
    let mut s = sim(|ui, s| {
        Scroll::vertical().show(ui, |ui| {
            for i in 0..40 {
                let r = ui.button(format!("Row {i}"));
                s.clicks += u32::from(r.clicked);
                if i == 0 {
                    s.first = r.rect;
                    let menu = r.context_menu(ui, |ui| {
                        (0..4).any(|i| ui.add(MenuItem::new(format!("Item {i}"))).clicked)
                    });
                    s.menus += u32::from(menu.is_some());
                    s.chosen = s.chosen.or((menu == Some(true)).then_some(1));
                }
            }
        });
    });
    let at = s.state.first.center();
    s.touch(Touch::Down, at);
    s.idle(20);
    assert_eq!(s.state.menus, 0, "too early");
    s.idle(20);
    assert!(s.state.menus > 0);
    s.touch(Touch::Up, at);
    s.idle(30);
    let menus = s.state.menus;
    s.idle(1);
    assert_eq!(s.state.menus, menus + 1, "it stays open");
    assert_eq!((s.state.clicks, s.state.chosen), (0, None));
    // Without a menu, a long press is still a click.
    let other = at + vec2(0.0, 6.0 * (s.state.first.height() + s.ctx.theme.spacing));
    s.tap(vec2(700.0, 580.0));
    s.idle(40);
    s.touch(Touch::Down, other);
    s.idle(50);
    s.touch(Touch::Up, other);
    s.idle(2);
    assert_eq!(s.state.clicks, 1);
}

#[test]
fn a_menu_button_opens_with_a_tap_but_not_while_scrolling() {
    let mut s = sim(|ui, s| {
        let area = Scroll::vertical();
        area.clone().show(ui, |ui| {
            for i in 0..40 {
                let name = format!("Menu {i}");
                let open = ui.add_menu(&name);
                s.menus += u32::from(open);
            }
        });
        s.offset = area.offset(ui);
    });
    s.slide(LOW, HIGH, 20);
    s.idle(10);
    s.touch(Touch::Up, HIGH);
    s.idle(10);
    assert!(s.y() > 200.0);
    assert_eq!(s.state.menus, 0);
}

trait AddMenu {
    fn add_menu(&mut self, name: &str) -> bool;
}

impl AddMenu for Ui<'_> {
    fn add_menu(&mut self, name: &str) -> bool {
        let mut shown = false;
        MenuButton::new(name).show(self, |ui| {
            shown = true;
            ui.add(MenuItem::new("Item"));
        });
        shown
    }
}

#[test]
fn a_slider_and_a_switch_keep_the_finger() {
    let mut s = sim(|ui, s| {
        let area = Scroll::vertical();
        area.clone().show(ui, |ui| {
            s.first = ui.add(Slider::new("Volume", &mut s.value, 0.0..=1.0)).rect;
            s.clicks += u32::from(ui.add(Toggle::new("On", &mut s.on)).changed);
            (0..60).for_each(|i| _ = ui.button(format!("Button {i}")));
        });
        s.offset = area.offset(ui);
    });
    let r = s.state.first;
    s.slide(vec2(r.min.x + 12.0, r.max.y - 8.0), vec2(r.max.x - 12.0, r.max.y - 8.0), 20);
    s.touch(Touch::Up, vec2(r.max.x - 12.0, r.max.y - 8.0));
    s.idle(3);
    assert!(s.state.value > 0.9, "{}", s.state.value);
    assert_eq!(s.y(), 0.0);
}

#[test]
fn a_row_with_actions_is_pulled_sideways_and_scrolls_down() {
    let mut s = sim(|ui, s| {
        let area = Scroll::vertical();
        area.clone().show(ui, |ui| {
            for i in 0..60 {
                let row = Swipe::new(i).action(Icon::Trash, "Delete", Color::RED);
                let chosen = row.show(ui, |ui| {
                    ui.label(format!("Row {i}"));
                    ui.space(30.0);
                });
                if chosen.is_some() {
                    s.chosen = Some(i);
                }
            }
        });
        s.offset = area.offset(ui);
    });
    s.slide(LOW, HIGH, 20);
    s.idle(10);
    s.touch(Touch::Up, HIGH);
    s.idle(5);
    assert!(s.y() > 280.0, "{}", s.y());
    assert_eq!(s.state.chosen, None);
    let before = s.y();
    s.slide(vec2(780.0, 300.0), vec2(60.0, 305.0), 20);
    s.touch(Touch::Up, vec2(60.0, 305.0));
    s.idle(5);
    assert!(s.state.chosen.is_some(), "pulled all the way");
    assert_eq!(s.y(), before);
}

#[test]
fn an_item_is_lifted_by_resting_on_it() {
    let mut s = sim(|ui, s| {
        if s.items.is_empty() {
            s.items = (0..40).collect();
        }
        let area = Scroll::vertical();
        area.clone().show(ui, |ui| {
            ui.reorder("list", &mut s.items, |ui, i| {
                let r = ui.label(format!("Item {i}")).rect;
                if *i == 20 {
                    s.first = r;
                }
            });
        });
        s.offset = area.offset(ui);
    });
    let sorted: Vec<u32> = (0..40).collect();
    s.slide(LOW, HIGH, 20);
    s.idle(10);
    s.touch(Touch::Up, HIGH);
    s.idle(30);
    assert!(s.y() > 200.0, "{}", s.y());
    assert_eq!(s.state.items, sorted);

    let (before, at) = (s.y(), s.state.first.center());
    s.touch(Touch::Down, at);
    s.idle(40);
    for i in 1..=20 {
        s.touch(Touch::Moved, at + vec2(0.0, 8.0 * i as f32));
    }
    s.idle(20);
    s.touch(Touch::Up, at + vec2(0.0, 160.0));
    s.idle(60);
    assert_ne!(s.state.items, sorted);
    assert_eq!(s.y(), before);
}

// ---- Text ----

#[test]
fn a_field_gets_the_focus_from_a_tap_and_not_from_scrolling() {
    let mut s = sim(|ui, s| {
        let area = Scroll::vertical();
        area.clone().show(ui, |ui| {
            s.first = ui.add(TextField::new("Name", &mut s.text)).rect;
            (0..60).for_each(|i| _ = ui.button(format!("Button {i}")));
        });
        s.offset = area.offset(ui);
    });
    let at = s.state.first.center();
    s.slide(at, at - vec2(0.0, 15.0), 10);
    s.idle(10);
    s.touch(Touch::Up, at - vec2(0.0, 15.0));
    s.idle(5);
    assert!(s.y() > 0.0);
    assert!(!s.ctx.wants_keyboard(), "scrolling opens no keyboard");
    s.tap(s.state.first.center());
    assert!(s.ctx.wants_keyboard());
    s.frame([Event::Text("สวัสดี".into())]);
    assert_eq!(s.state.text, "สวัสดี");
    s.slide(LOW, HIGH, 10);
    assert!(s.ctx.wants_keyboard(), "scrolling keeps the keyboard");
    s.idle(10);
    s.touch(Touch::Up, HIGH);
    s.idle(5);
}

#[test]
fn a_field_stays_in_sight_when_the_keyboard_opens() {
    let mut s = sim(|ui, s| {
        let area = Scroll::vertical();
        area.clone().show(ui, |ui| {
            (0..30).for_each(|i| _ = ui.button(format!("Button {i}")));
            s.first = ui.add(TextField::new("Name", &mut s.text)).rect;
        });
        s.offset = area.offset(ui);
    });
    let open = |s: &mut Sim<Page>, bottom| {
        let insets = Insets { bottom, ..Insets::default() };
        s.view = Viewport::new(s.view.size, 1.0).with_insets(insets);
        s.idle(60);
    };
    // The field is the last one on the page.
    let height = s.view.size.y;
    s.frame([Event::PointerMoved(LOW), Event::Scroll(vec2(0.0, -5000.0))]);
    s.idle(120);
    assert!(s.state.first.max.y <= height, "{:?}", s.state.first);
    s.tap(s.state.first.center());
    assert!(s.ctx.wants_keyboard());
    // It slides in.
    (1..=3).for_each(|i| open(&mut s, 100.0 * i as f32));
    assert!(s.state.first.max.y <= height - 300.0, "{:?} is covered", s.state.first);
    assert!(s.ctx.wants_keyboard());

    // Without a field that is written into, the page stays where it is.
    open(&mut s, 0.0);
    s.ctx.set_focus(None);
    s.idle(2);
    let before = s.y();
    open(&mut s, 300.0);
    assert_eq!(s.y(), before);
}

#[test]
fn a_double_tap_selects_a_word() {
    let mut s = sim(|ui, s| s.first = ui.add(TextField::new("Name", &mut s.text)).rect);
    s.state.text = "one two".into();
    s.idle(2);
    let at = vec2(s.state.first.min.x + 24.0, s.state.first.center().y);
    s.tap(at);
    s.tap(at);
    s.frame([Event::Text("1".into())]);
    assert_eq!(s.state.text, "1 two");
}

// ---- Odd input ----

#[test]
fn a_mouse_works_as_before_after_a_finger() {
    let mut s = sim(list);
    s.slide(LOW, HIGH, 8);
    s.touch(Touch::Up, HIGH);
    s.idle(3);
    s.frame([Event::PointerMoved(vec2(500.0, 500.0))]);
    let y = s.y();
    s.idle(60);
    assert!((s.y() - y).abs() < 30.0, "the mouse takes over");
    let y = s.y();
    s.drag(LOW, HIGH);
    assert!((s.y() - y).abs() < 1.0, "a mouse does not scroll by dragging");
    let clicks = s.state.clicks;
    let first = s.state.first;
    let row = ((300.0 - first.min.y) / (first.height() + s.ctx.theme.spacing)).floor();
    s.click(first.center() + vec2(0.0, row * (first.height() + s.ctx.theme.spacing)));
    assert_eq!(s.state.clicks, clicks + 1);
}

#[test]
fn fingers_that_nobody_saw_landing_do_nothing() {
    let mut s = sim(list);
    let bad = vec2(f32::NAN, f32::INFINITY);
    for what in [Touch::Moved, Touch::Up, Touch::Canceled] {
        s.touch(what, LOW);
        s.touch(what, bad);
    }
    s.touch(Touch::Down, bad);
    s.touch(Touch::Up, LOW);
    s.idle(3);
    assert_eq!((s.y(), s.state.clicks), (0.0, 0));
    s.touch(Touch::Down, LOW);
    s.touch(Touch::Moved, bad);
    s.touch(Touch::Canceled, bad);
    s.idle(3);
    assert!(s.y() == 0.0 && s.state.clicks == 0);
}

#[test]
fn what_glides_may_disappear() {
    let mut s = sim(|ui, s| {
        if s.on {
            ui.interact(Id::new("other"), rect(0.0, 0.0, 9.0, 9.0), Sense::Click);
        } else {
            list(ui, s);
        }
    });
    s.slide(LOW, HIGH, 8);
    s.touch(Touch::Up, HIGH);
    s.state.on = true;
    s.idle(10);
    assert_eq!(s.out.repaint, Repaint::Wait);
}
