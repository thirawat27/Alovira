//! Widgets that are turned, scaled and moved are used like any others.

mod common;

use std::f32::consts::{FRAC_PI_2, PI};

use alovira_core::context::Repaint;
use alovira_core::input::{Event, Touch};
use alovira_core::{Context, Id, Rect, Transform, Ui, Vec2, rect, vec2};
use alovira_widgets::{MenuButton, MenuItem, Scroll, Slider, Widgets};
use common::Sim;

const AREA: Rect = Rect { min: vec2(200.0, 200.0), max: vec2(500.0, 500.0) };

#[derive(Default)]
struct State {
    transform: Transform,
    clicks: [u32; 3],
    value: f32,
    first: usize,
    rect: Rect,
    after: Rect,
}

fn sim(transform: Transform, page: fn(&mut Ui, &mut State)) -> Sim<State> {
    let mut ctx = Context::default();
    ctx.set_accessibility(true);
    let mut s = Sim::start(ctx, 2, State { transform, ..State::default() }, page);
    s.idle(5);
    s
}

/// Where a widget is in the window, as a screen reader is told.
fn middle(s: &Sim<State>, name: &str) -> Vec2 {
    let nodes = s.out.access.as_ref().expect("somebody listens");
    nodes.iter().find(|n| n.name == name).unwrap_or_else(|| panic!("no {name}")).rect.center()
}

fn buttons(ui: &mut Ui, s: &mut State) {
    ui.at(Id::new("area"), AREA, |ui| {
        let t = s.transform;
        s.rect = ui
            .transformed(t, |ui| {
                ui.row(|ui| {
                    for (name, n) in ["one", "two", "three"].iter().zip(&mut s.clicks) {
                        *n += u32::from(ui.button(*name).clicked);
                    }
                });
            })
            .rect;
        s.after = ui.label("after").rect;
    });
}

#[test]
fn a_click_finds_what_is_seen_there() {
    let still = sim(Transform::default(), buttons);
    let all = [
        Transform::default(),
        Transform::turn(FRAC_PI_2),
        Transform::turn(PI),
        Transform::turn(0.4).scaled(1.7),
        Transform::scale(0.5).shifted(vec2(150.0, -90.0)).around(vec2(0.0, 0.0)),
    ];
    for t in all {
        let mut s = sim(t, buttons);
        // Nothing around it moves.
        assert_eq!((s.state.rect, s.state.after), (still.state.rect, still.state.after));
        for (i, name) in ["one", "two", "three"].iter().enumerate() {
            let at = middle(&s, name);
            s.click(at);
            let mut wanted = [1; 3];
            wanted[i + 1..].fill(0);
            assert_eq!(s.state.clicks, wanted, "{t:?} {name}");
        }
    }
    // Upside down, the first is on the right.
    let s = sim(Transform::turn(PI), buttons);
    assert!(middle(&s, "one").x > middle(&s, "three").x);
}

#[test]
fn nothing_is_clicked_where_it_was_before() {
    let mut s = sim(Transform::shift(vec2(0.0, 150.0)), buttons);
    let at = middle(&s, "one");
    s.click(at - vec2(0.0, 150.0));
    assert_eq!(s.state.clicks, [0; 3]);
    s.click(at);
    assert_eq!(s.state.clicks, [1, 0, 0]);
}

#[test]
fn a_slider_that_stands_is_pulled_upwards() {
    let mut s = sim(Transform::turn(-FRAC_PI_2), |ui, s| {
        ui.at(Id::new("area"), AREA, |ui| {
            let slider = Slider::new("level", &mut s.value, 0.0..=1.0).width(200.0);
            ui.transformed(s.transform, |ui| ui.add(slider));
        });
    });
    let at = middle(&s, "level");
    s.drag(at + vec2(0.0, 80.0), at + vec2(0.0, -140.0));
    assert!(s.state.value > 0.95, "{}", s.state.value);
    s.drag(at + vec2(0.0, -80.0), at + vec2(0.0, 140.0));
    assert!(s.state.value < 0.05, "{}", s.state.value);
}

#[test]
fn a_menu_opens_beside_its_turned_button() {
    let mut s = sim(Transform::turn(0.5).scaled(1.3), |ui, s| {
        ui.at(Id::new("area"), AREA, |ui| {
            ui.transformed(s.transform, |ui| {
                MenuButton::new("menu").show(ui, |ui| {
                    s.clicks[0] += u32::from(ui.add(MenuItem::new("first")).clicked);
                    s.clicks[1] += u32::from(ui.add(MenuItem::new("second")).clicked);
                });
            });
        });
    });
    let at = middle(&s, "menu");
    s.click(at);
    s.idle(60);
    let item = middle(&s, "second");
    assert!(item.distance(at) < 160.0, "{item:?} {at:?}");
    s.click(item);
    assert_eq!(s.state.clicks, [0, 1, 0]);
}

#[test]
fn what_is_cut_off_is_not_clicked() {
    let mut s = sim(Transform::turn(0.3), |ui, s| {
        ui.at(Id::new("area"), AREA, |ui| {
            // Only the left half of the window shows anything.
            ui.clipped(rect(0.0, 0.0, 260.0, 600.0), |ui| buttons(ui, s));
        });
    });
    let (one, three) = (middle(&s, "one"), middle(&s, "three"));
    assert!(one.x < 260.0 && three.x > 260.0);
    s.click(three);
    s.click(one);
    assert_eq!(s.state.clicks, [1, 0, 0]);
    let edge = 260.0;
    assert!(s.out.draws.draws.iter().all(|d| d.reach().is_empty() || d.reach().max.x <= edge));
}

#[test]
fn a_list_scrolls_inside_and_shows_only_a_part() {
    let mut s = sim(Transform::turn(0.2).scaled(2.0), |ui, s| {
        ui.at(Id::new("area"), AREA, |ui| {
            ui.transformed(s.transform, |ui| {
                ui.spacing = 0.0;
                let area = Scroll::vertical().height(100.0);
                s.first = area.show_rows(ui, 20.0, 1000, |ui, rows| {
                    rows.clone().for_each(|i| _ = ui.label(format!("row {i}")));
                    assert!(rows.len() < 12, "{rows:?}");
                    rows.start
                });
            });
        });
    });
    let at = s.state.rect.center().max(AREA.min + vec2(20.0, 50.0));
    s.frame([Event::PointerMoved(at)]);
    s.frame([Event::Scroll(vec2(0.0, -400.0))]);
    s.idle(120);
    // It is shown twice as large, so it moves half as many of its own points.
    assert!((8..=10).contains(&s.state.first), "{}", s.state.first);
    assert_eq!(s.out.repaint, Repaint::Wait);
}

#[test]
fn transformations_add_up() {
    let mut s = sim(Transform::turn(0.25), |ui, s| {
        ui.at(Id::new("area"), AREA, |ui| {
            let t = s.transform;
            // Around the same middle, four small turns are one.
            ui.transformed(t, |ui| {
                ui.transformed(t, |ui| {
                    ui.transformed(t, |ui| {
                        ui.transformed(t, |ui| s.clicks[0] += u32::from(ui.button("deep").clicked));
                    })
                })
            });
        });
    });
    let mut one = sim(Transform::turn(1.0), |ui, s| {
        ui.at(Id::new("area"), AREA, |ui| {
            ui.transformed(s.transform, |ui| s.clicks[0] += u32::from(ui.button("deep").clicked));
        });
    });
    assert!(middle(&s, "deep").distance(middle(&one, "deep")) < 0.01);
    let (a, b) = (&s.out.draws.draws, &one.out.draws.draws);
    assert_eq!(a.len(), b.len());
    for (a, b) in a.iter().zip(b) {
        let (a, b) = (a.reach(), b.reach());
        assert!(a.min.distance(b.min) < 0.1 && a.max.distance(b.max) < 0.1, "{a:?} {b:?}");
    }
    for s in [&mut s, &mut one] {
        s.click(middle(s, "deep"));
        assert_eq!(s.state.clicks[0], 1);
    }
}

#[test]
fn odd_transformations_do_no_harm() {
    for v in [0.0, -3.0, f32::NAN, f32::INFINITY, 1e30] {
        let t = Transform { angle: v, scale: v, shift: vec2(v, v), pivot: vec2(v, v) };
        let mut s = sim(t, buttons);
        s.click(vec2(250.0, 220.0));
        assert!(s.out.draws.draws.iter().all(|d| d.reach().min.is_finite()), "{v}");
    }
    // At no size nothing is left, neither to see nor to click.
    let mut s = sim(Transform::scale(0.0), buttons);
    let labels = sim(Transform::default(), |ui, _| {
        ui.at(Id::new("area"), AREA, |ui| ui.label("after"));
    });
    assert_eq!(s.out.draws.draws.len(), labels.out.draws.draws.len());
    s.click(s.state.rect.center());
    assert_eq!(s.state.clicks, [0; 3]);
}

#[test]
fn a_finger_scrolls_the_way_the_list_lies() {
    // Upside down, on its side, and as usual.
    for (angle, way) in [(PI, vec2(0.0, 1.0)), (FRAC_PI_2, vec2(1.0, 0.0)), (0.0, vec2(0.0, -1.0))]
    {
        let mut s = sim(Transform::turn(angle), |ui, s| {
            ui.at(Id::new("area"), AREA, |ui| {
                ui.transformed(s.transform, |ui| {
                    ui.spacing = 0.0;
                    let area = Scroll::vertical().height(200.0);
                    s.first = area.show_rows(ui, 20.0, 1000, |ui, rows| {
                        rows.clone().for_each(|i| _ = ui.label(format!("row {i}")));
                        rows.start
                    });
                });
            });
        });
        let at = s.state.rect.center().max(vec2(300.0, 300.0));
        s.frame([Event::Touch(Touch::Down, at)]);
        for i in 1..=20 {
            s.frame([Event::Touch(Touch::Moved, at + way * (i as f32 * 4.0))]);
        }
        assert!((3..=4).contains(&s.state.first), "{angle}: {}", s.state.first);
    }
}

#[test]
fn a_menu_stays_in_the_window() {
    let mut s = sim(Transform::scale(0.5), |ui, s| {
        ui.at(Id::new("area"), rect(500.0, 0.0, 290.0, 590.0), |ui| {
            ui.transformed(s.transform.around(vec2(1.0, 1.0)), |ui| {
                ui.space(540.0);
                MenuButton::new("menu").show(ui, |ui| {
                    for i in 0..8 {
                        ui.add(MenuItem::new(format!("item {i}")));
                    }
                });
            });
        });
    });
    let at = middle(&s, "menu");
    s.click(at);
    s.idle(60);
    for i in 0..8 {
        let p = middle(&s, &format!("item {i}"));
        assert!(rect(0.0, 0.0, 800.0, 600.0).contains(p), "{i}: {p:?}");
    }
}
