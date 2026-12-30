//! Finds what cannot be read or hit.

use alovira_core::{Color, Id, Sense, TextStyle, Ui, rect, vec2};
use alovira_shell::{Finding, Flaw, Headless, ScreenCheck};
use alovira_widgets::{Button, Canvas, CanvasView, Scroll, Widgets};

const PLAIN: [f32; 1] = [0.0];

/// What is wrong with a program in one light window.
fn found(mut program: impl FnMut(&mut Ui)) -> Option<Vec<Finding>> {
    let check = ScreenCheck::new().sizes([(300, 200)]).dark([false]).longer(PLAIN);
    let found = check.run(&mut program).ok();
    if found.is_none() {
        eprintln!("skipped: no graphics card");
    }
    found
}

fn write(ui: &mut Ui, text: &str, (x, y): (f32, f32), color: Color) {
    let layout = ui.layout_text(text, &TextStyle::new(16.0), None);
    ui.painter().text(vec2(x, y), &layout, color);
}

#[test]
fn a_page_in_order_has_nothing_to_tell() {
    let page = |ui: &mut Ui| {
        ui.padded(16.0, |ui| {
            ui.heading("Letters");
            ui.secondary("Three are new");
            ui.button("Write one");
            ui.enabled(false, |ui| ui.button("Turned off"));
        });
    };
    let Some(all) = found(page) else { return };
    assert!(all.is_empty(), "{all:#?}");
}

#[test]
fn each_flaw_is_found_once() {
    let page = |ui: &mut Ui| {
        write(ui, "Goes on beyond the window", (220.0, 10.0), Color::BLACK);
        write(ui, "Below", (10.0, 40.0), Color::BLACK);
        write(ui, "Above", (14.0, 42.0), Color::BLACK);
        write(ui, "Pale", (10.0, 80.0), Color::gray(0.8));
        ui.at(Id::new("narrow"), rect(10.0, 110.0, 60.0, 40.0), |ui| {
            ui.add(Button::new("Send it to everyone").width(60.0));
        });
        let tiny = ui.interact(Id::new("tiny"), rect(200.0, 120.0, 40.0, 12.0), Sense::Click);
        ui.focusable(&tiny);
        let id = tiny.id;
        ui.describe(|| {
            alovira_core::AccessNode::new(id, alovira_core::Role::Button, tiny.rect, "Tiny")
        });
        let nameless = ui.interact(Id::new("none"), rect(200.0, 150.0, 40.0, 40.0), Sense::Click);
        ui.focusable(&nameless);
        let id = nameless.id;
        ui.describe(|| {
            alovira_core::AccessNode::new(id, alovira_core::Role::Button, nameless.rect, "")
        });
    };
    let Some(all) = found(page) else { return };
    let about = |what: &str| {
        let mut of = all.iter().filter(|f| f.what == what);
        let one = of.next().unwrap_or_else(|| panic!("{what:?} is missing in {all:#?}"));
        assert!(of.next().is_none(), "{what:?} is there twice in {all:#?}");
        one.flaw
    };
    assert_eq!(about("Goes on beyond the window"), Flaw::CutOff);
    assert_eq!(about("Below"), Flaw::Overlapping);
    assert!(matches!(about("Pale"), Flaw::Faint(c) if c < 2.0));
    assert_eq!(about("Send it to everyone"), Flaw::Shortened);
    assert!(matches!(about("Tiny"), Flaw::Small(s) if s.y == 12.0));
    assert_eq!(about("Button"), Flaw::Nameless);
    assert_eq!(all.len(), 6, "{all:#?}");
    let said = all.iter().find(|f| f.what == "Pale").map(ToString::to_string);
    assert!(said.is_some_and(|s| s.contains("hard to read") && s.contains("300 x 200, light")));
}

#[test]
fn what_scrolls_or_is_covered_is_no_flaw() {
    let page = |ui: &mut Ui| {
        Scroll::vertical().show(ui, |ui| {
            for i in 0..40 {
                ui.label(format!("Line {i}"));
            }
        });
        let sheet = rect(0.0, 0.0, 120.0, 200.0);
        ui.painter().fill(sheet, 0.0, Color::WHITE);
        write(ui, "On the sheet", (4.0, 4.0), Color::BLACK);
    };
    let Some(all) = found(page) else { return };
    assert!(all.is_empty(), "{all:#?}");
}

#[test]
fn what_fades_at_the_edge_of_a_list_is_not_faint() {
    let page = |ui: &mut Ui| {
        Scroll::horizontal().height(40.0).fade_sides(60.0, 60.0).show(ui, |ui| {
            for i in 10..60 {
                ui.label(i.to_string());
            }
        });
    };
    let Some(all) = found(page) else { return };
    assert!(all.is_empty(), "{all:#?}");
}

#[test]
fn on_a_canvas_counts_what_the_user_can_zoom_to() {
    let mut view = CanvasView::default();
    view.zoom = 0.5;
    let page = |ui: &mut Ui| {
        Canvas::new("Board", &mut view).show(ui, |sheet| {
            sheet.put("large", rect(-100.0, -40.0, 180.0, 40.0), |ui| ui.button("Large enough"));
            sheet.put("low", rect(-100.0, 20.0, 120.0, 40.0), |ui| {
                let low = ui.interact(Id::new("low"), rect(-100.0, 20.0, 60.0, 16.0), Sense::Click);
                ui.focusable(&low);
                ui.describe(|| {
                    let role = alovira_core::Role::Button;
                    alovira_core::AccessNode::new(low.id, role, low.rect, "Too low")
                });
            });
        });
    };
    let Some(all) = found(page) else { return };
    let names: Vec<_> = all.iter().map(|f| f.what.as_str()).collect();
    assert_eq!(names, ["Too low"], "{all:#?}");
    assert!(matches!(all[0].flaw, Flaw::Small(s) if (s.y - 16.0).abs() < 0.1), "{all:#?}");
}

#[test]
fn longer_labels_find_what_only_fits_in_one_language() {
    let mut page = |ui: &mut Ui| {
        ui.add(Button::new("Settings").width(86.0));
    };
    let check = ScreenCheck::new().sizes([(300, 200)]).dark([true]);
    let Ok(short) = check.clone().longer(PLAIN).run(&mut page) else { return };
    assert!(short.is_empty(), "{short:#?}");
    let long = check.longer([0.0, 0.5]).run(&mut page).expect("there is a graphics card");
    assert_eq!((long.len(), long[0].flaw, long[0].what.as_str()), (1, Flaw::Shortened, "Settings"));
    assert!(long[0].look.dark && long[0].look.longer == 0.5);
}

#[test]
fn the_window_is_as_it_was() {
    let Ok(mut h) = Headless::new(100, 80, 1.0) else { return };
    let mut page = |ui: &mut Ui| _ = ui.button("Go");
    h.settle(&mut page, 1.0);
    let before = h.picture();
    ScreenCheck::new().run_in(&mut h, &mut page);
    h.settle(&mut page, 1.0);
    assert!(before == h.picture());
    assert!(!h.ctx.accessibility());
}
