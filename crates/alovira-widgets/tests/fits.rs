//! What does not fit: menus and dialogs that are higher than the window, and names that are longer
//! than their place.

mod common;
mod person;

use alovira_core::input::{Event, Key};
use alovira_core::paint::Op;
use alovira_core::{Icon, Id, Rect, Ui, rect, vec2};
use alovira_widgets::{
    Badge, Banner, Button, Chip, Column, ComboBox, DataGrid, DragValue, Gauge, MenuItem,
    ResponseExt, Scroll, Setting, TagField, TitleBar, Tree, Widgets, Window,
};
use common::{Sim, VIEWPORT};

/// Longer than any place here.
const LONG: &str = "A rather long name that never fits into such a small place at all";

fn window() -> Rect {
    Rect::from_min_size(vec2(0.0, 0.0), VIEWPORT.size)
}

/// The texts that are drawn, and where they can be seen.
fn texts<S>(s: &Sim<S>) -> Vec<(String, Rect)> {
    let seen = |d: &alovira_core::paint::Draw| match &d.op {
        Op::Text { origin, layout, scale, .. } => {
            let place = Rect::from_min_size(*origin, layout.size * *scale);
            Some((layout.text().to_owned(), place.intersect(d.clip)))
        }
        _ => None,
    };
    s.out.draws.draws.iter().filter_map(seen).collect()
}

fn text<S>(s: &Sim<S>, name: &str) -> Rect {
    let all = texts(s);
    all.iter().find(|t| t.0 == name).unwrap_or_else(|| panic!("no {name:?} in {all:?}")).1
}

fn holds(area: Rect, r: Rect) -> bool {
    area.expand(1.0).union(r) == area.expand(1.0)
}

// ---- Higher than the window ----

/// A menu with forty lines, which are higher than the window with its 600 points.
fn long_menu(ui: &mut Ui, chosen: &mut usize) {
    let options: Vec<String> = (0..40).map(|i| format!("Option {i}")).collect();
    ui.combo("Long", chosen, &options);
}

#[test]
fn every_line_of_a_long_menu_can_be_chosen() {
    let mut s = Sim::new(0, long_menu);
    let button = s.rect("Long").center();
    s.click(button);
    assert!(holds(window(), s.rect("Option 0")));
    s.frame([Event::PointerMoved(vec2(60.0, 300.0))]);
    s.frame([Event::Scroll(vec2(0.0, -5000.0))]);
    s.idle(90);
    let last = s.rect("Option 39");
    assert!(holds(window(), last), "{last:?}");
    s.click(last.center());
    assert_eq!(s.state, 39);
    s.rests();
}

#[test]
fn a_long_menu_follows_the_keyboard() {
    let mut s = Sim::new(0, long_menu);
    s.key(Key::Tab);
    s.key(Key::Enter);
    for _ in 0..40 {
        s.frame([Event::Key(Key::Tab)]);
        s.idle(2);
    }
    s.idle(60);
    let last = s.find("Option 39").expect("it is there");
    assert_eq!(s.ctx.focus(), Some(last.id));
    assert!(holds(window(), last.rect), "{:?}", last.rect);
}

#[test]
fn a_long_menu_opens_at_the_choice() {
    let mut s = Sim::new(30, long_menu);
    let button = s.rect("Long").center();
    s.frame([Event::PointerMoved(button)]);
    s.frame([Event::PointerDown]);
    assert!(holds(window(), s.rect("Option 30")), "{:?} at once", s.rect("Option 30"));
    s.frame([Event::PointerUp]);
    s.rests();
    assert!(holds(window(), s.rect("Option 30")), "{:?}", s.rect("Option 30"));
    // It is only there to begin with.
    s.frame([Event::PointerMoved(vec2(60.0, 300.0))]);
    s.frame([Event::Scroll(vec2(0.0, 5000.0))]);
    s.idle(90);
    assert!(holds(window(), s.rect("Option 0")), "{:?}", s.rect("Option 0"));
}

/// A dialog with forty lines above its button.
fn long_dialog(ui: &mut Ui, (open, clicks): &mut (bool, u32)) {
    ui.modal("long", open, 400.0, |ui| {
        for i in 0..40 {
            ui.label(format!("Line {i}"));
        }
        *clicks += u32::from(ui.button("Done").clicked);
    });
}

#[test]
fn everything_in_a_dialog_can_be_reached() {
    let mut s = Sim::new((true, 0), long_dialog);
    assert!(holds(window(), s.rect("Line 0")), "it starts at the top");
    s.frame([Event::PointerMoved(vec2(400.0, 300.0))]);
    s.frame([Event::Scroll(vec2(0.0, -5000.0))]);
    s.idle(90);
    let done = s.rect("Done");
    assert!(holds(window(), done), "{done:?}");
    s.click(done.center());
    assert_eq!(s.state.1, 1);
    s.rests();
}

#[test]
fn a_dialog_that_fits_does_not_give_way() {
    let mut s = Sim::new((true, 0), |ui, (open, clicks)| {
        ui.modal("short", open, 400.0, |ui| *clicks += u32::from(ui.button("Done").clicked));
    });
    let before = s.rect("Done");
    s.frame([Event::PointerMoved(before.center())]);
    for _ in 0..3 {
        s.frame([Event::Scroll(vec2(0.0, -200.0))]);
        assert_eq!(s.rect("Done"), before);
    }
}

#[test]
fn a_dialog_is_not_wider_than_the_window() {
    let s = Sim::new(true, |ui, open| {
        ui.modal("wide", open, 2000.0, |ui| {
            let width = ui.available_width();
            ui.add(Button::new("Wide").width(width));
        });
    });
    let wide = s.rect("Wide");
    assert!(holds(window(), wide) && wide.width() > 700.0, "{wide:?}");
}

#[test]
fn everything_in_a_sheet_can_be_reached() {
    // Higher than the window, and with more in it than it has room for.
    for (height, lines) in [(1000.0, 10), (300.0, 40)] {
        let mut s = Sim::new((height, lines, true), |ui, (height, lines, open)| {
            ui.sheet("sheet", open, vec2(400.0, *height), |ui| {
                for i in 0..*lines {
                    ui.label(format!("Line {i}"));
                }
                ui.label("End");
            });
        });
        s.idle(60);
        assert!(holds(window(), s.rect("Line 0")), "{:?}", s.rect("Line 0"));
        s.frame([Event::PointerMoved(vec2(400.0, 500.0))]);
        s.frame([Event::Scroll(vec2(0.0, -5000.0))]);
        s.idle(90);
        assert!(holds(window(), s.rect("End")), "{:?}", s.rect("End"));
        s.rests();
    }
}

#[test]
fn a_window_scrolls_what_is_higher_than_the_screen() {
    let mut s = Sim::new((), |ui, _| {
        Window::new("High").position((80.0, 0.0)).show(ui, |ui| {
            for i in 0..40 {
                ui.label(format!("Line {i}"));
            }
        });
    });
    s.idle(60);
    s.frame([Event::PointerMoved(vec2(200.0, 300.0))]);
    s.frame([Event::Scroll(vec2(0.0, -5000.0))]);
    s.idle(90);
    assert!(holds(window(), s.rect("Line 39")), "{:?}", s.rect("Line 39"));
}

#[test]
fn a_window_that_was_made_too_small_scrolls() {
    let mut s = Sim::new(Rect::from_min_size(vec2(20.0, 0.0), vec2(280.0, 200.0)), |ui, r| {
        Window::new("Small").resizable((100.0, 100.0)).place(r).show(ui, |ui| {
            for i in 0..20 {
                ui.label(format!("Line {i}"));
            }
        });
    });
    // The program can make it higher than the screen, too.
    for height in [200.0, 900.0] {
        s.state.max.y = s.state.min.y + height;
        s.idle(10);
        s.frame([Event::PointerMoved(vec2(100.0, 150.0))]);
        s.frame([Event::Scroll(vec2(0.0, -5000.0))]);
        s.idle(90);
        let last = s.rect("Line 19");
        assert!(holds(s.state.intersect(window()), last), "{last:?} in {:?}", s.state);
        assert_eq!(s.state.height(), height, "the program keeps its size");
        s.rests();
    }
}

#[test]
fn what_is_in_a_dialog_keeps_its_state_when_it_starts_to_scroll() {
    let mut s = Sim::new((10, String::new()), |ui, (lines, text)| {
        ui.modal("grows", &mut true, 400.0, |ui| {
            ui.text_field("Name", text);
            for i in 0..*lines {
                ui.label(format!("Line {i}"));
            }
        });
    });
    let field = s.rect("Name").center();
    s.click(field);
    s.frame([Event::Text("a".into())]);
    s.state.0 = 40;
    s.idle(30);
    s.frame([Event::Text("b".into())]);
    assert_eq!(s.state.1, "ab", "the field lost the keyboard");
}

// ---- Longer than their place ----

/// Values for all widgets that need one.
#[derive(Default)]
struct Values {
    on: bool,
    index: usize,
    number: u32,
    text: String,
    tags: Vec<String>,
}

struct Narrow {
    width: f32,
    page: fn(&mut Ui, &mut Values),
    values: Values,
}

fn narrow(width: f32, page: fn(&mut Ui, &mut Values)) -> Sim<Narrow> {
    let values = Values { tags: vec![LONG.into()], ..Values::default() };
    Sim::new(Narrow { width, page, values }, |ui, s| {
        let place = rect(30.0, 30.0, s.width, 500.0);
        ui.at(Id::new("narrow"), place, |ui| (s.page)(ui, &mut s.values));
    })
}

#[test]
fn long_names_stay_in_their_region() {
    type Page = fn(&mut Ui, &mut Values);
    let pages: [(&str, Page); 28] = [
        ("label", |ui, _| _ = ui.label(LONG)),
        ("link", |ui, _| _ = ui.text_button(LONG)),
        ("button", |ui, _| _ = ui.button(LONG)),
        ("button with an icon", |ui, _| _ = ui.add(Button::new(LONG).icon(Icon::Star))),
        ("button of a fixed width", |ui, _| _ = ui.add(Button::new(LONG).width(110.0))),
        ("menu", |ui, _| _ = ui.menu(LONG, |ui| ui.item("x"))),
        ("combo", |ui, v| _ = ui.combo("Choice", &mut v.index, &[LONG, "b"])),
        ("combo box", |ui, v| {
            _ = ComboBox::new("Choice", &mut v.index, &[LONG, "b"]).width(120.0).show(ui)
        }),
        ("toggle", |ui, v| _ = ui.toggle(LONG, &mut v.on)),
        ("checkbox", |ui, v| _ = ui.checkbox(LONG, &mut v.on)),
        ("radio", |ui, v| _ = ui.radio(LONG, &mut v.index, 1)),
        ("segmented", |ui, v| _ = ui.segmented(&mut v.index, &[LONG, LONG])),
        ("text field", |ui, v| _ = ui.text_field(LONG, &mut v.text)),
        ("chip", |ui, v| _ = ui.chip(LONG, &mut v.on)),
        ("tags", |ui, v| _ = ui.add(TagField::new(LONG, &mut v.tags))),
        ("badge", |ui, _| _ = ui.add(Badge::new(LONG).icon(Icon::Star))),
        ("banner", |ui, _| _ = Banner::info(LONG).text(LONG).action(LONG).show(ui)),
        ("navigation", |ui, v| _ = ui.nav_list(&mut v.index, &[(Icon::Star, LONG)])),
        ("breadcrumbs", |ui, _| _ = ui.breadcrumbs(&[LONG, LONG])),
        ("many breadcrumbs", |ui, _| _ = ui.breadcrumbs(&[LONG, "b", LONG, LONG])),
        ("steps", |ui, _| _ = ui.steps(&[LONG, LONG], 1)),
        ("setting", |ui, v| Setting::new(LONG).show(ui, |ui| _ = ui.toggle("", &mut v.on))),
        ("setting with much in it", |ui, v| {
            Setting::new(LONG).show(ui, |ui| _ = ui.slider("Slider", &mut v.number, 0..=9))
        }),
        ("collapsing", |ui, _| _ = ui.collapsing_open(LONG, |ui| _ = ui.label(LONG))),
        ("gauge", |ui, _| _ = ui.add(Gauge::new(LONG, 0.5))),
        ("number", |ui, v| _ = ui.add(DragValue::new("Number", &mut v.number).suffix(LONG))),
        ("title bar", |ui, _| TitleBar::new(LONG).show(ui, |_| ())),
        ("table", |ui, _| {
            ui.table(&[LONG, LONG], &[[LONG, LONG]]);
            DataGrid::new("Grid", &[Column::new(LONG)]).height(90.0).show(ui, 1, |_| LONG.into());
            Tree::new("Tree").height(60.0).show(ui, &mut None, |t| t.leaf(1, Icon::Star, LONG));
        }),
    ];
    let mut wrong = Vec::new();
    for (name, page) in pages {
        for width in [200.0, 140.0] {
            let mut s = narrow(width, page);
            s.idle(30);
            let region = rect(30.0, 0.0, width, 600.0);
            let texts = texts(&s);
            assert!(!texts.is_empty(), "{name} says nothing");
            for (text, place) in texts {
                // What is scrolled out of view, or cut off, is nowhere.
                if !place.is_empty() && !holds(region, place) {
                    let end = (place.min.x, place.max.x);
                    wrong.push(format!("{name} in {width} points: {text:.12} at {end:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "outside of the region from 30:\n{}", wrong.join("\n"));
}

#[test]
fn long_names_of_choices_take_more_lines() {
    let s = narrow(200.0, |ui, v| {
        ui.checkbox(LONG, &mut v.on);
        ui.checkbox("Short", &mut v.on);
    });
    let (long, short) = (s.rect(LONG), s.rect("Short"));
    assert!(long.height() > 60.0 && short.height() == 28.0, "{long:?} {short:?}");
    assert!(long.max.y < short.min.y);
}

#[test]
fn what_scrolls_sideways_keeps_its_size() {
    let mut s = narrow(200.0, |ui, _| {
        Scroll::horizontal().height(60.0).show(ui, |ui| {
            for i in 0..6 {
                ui.add(Chip::new(format!("Filter {i}")));
            }
            for i in 0..6 {
                ui.button(format!("Button {i}"));
            }
        });
    });
    s.idle(10);
    for kind in ["Filter", "Button"] {
        let widths: Vec<f32> = (0..6).map(|i| s.rect(&format!("{kind} {i}")).width()).collect();
        // Digits are about as wide as each other.
        assert!(widths.iter().all(|w| (w - widths[0]).abs() < 6.0), "{kind}: {widths:?}");
    }
}

#[test]
fn a_flow_wraps_before_it_makes_anything_smaller() {
    let mut s = narrow(200.0, |ui, _| {
        ui.flow(2, |ui, i| _ = ui.add(Chip::new(["A first chip", "A second, longer chip"][i])));
        ui.flow(2, |ui, i| _ = ui.button(["A first one", "A second, longer one"][i]));
    });
    s.idle(10);
    for [first, second] in
        [["A first chip", "A second, longer chip"], ["A first one", "A second, longer one"]]
    {
        let (a, b) = (s.rect(first), s.rect(second));
        assert!(a.max.y < b.min.y && b.width() > 120.0, "{a:?} {b:?}");
    }
}

#[test]
fn a_region_without_a_width_is_only_a_place_to_start_from() {
    let s = Sim::new((), |ui, _| {
        let place = rect(100.0, 100.0, 0.0, 0.0);
        ui.at(Id::new("place"), place, |ui| ui.button("Start here"));
        ui.at(Id::new("large"), rect(100.0, 200.0, 300.0, 50.0), |ui| ui.button("And here"));
    });
    assert!(s.rect("Start here").width() > 80.0, "{:?}", s.rect("Start here"));
}

#[test]
fn a_long_line_of_a_menu_does_not_run_into_its_keys() {
    let mut s = Sim::new((), |ui, _| {
        ui.menu("Open", |ui| ui.add(MenuItem::new(LONG).shortcut("Ctrl+X").checked(true)));
    });
    let button = s.rect("Open").center();
    s.click(button);
    let (name, keys, line) = (text(&s, LONG), text(&s, "Ctrl+X"), s.rect(LONG));
    assert!(name.max.x < keys.min.x && holds(line, name) && holds(line, keys), "{name:?} {keys:?}");
}

#[test]
fn titles_leave_the_buttons_of_a_window_alone() {
    let mut s = Sim::new(true, |ui, open| {
        Window::new(LONG).width(200.0).open(open).show(ui, |ui| ui.label("x"));
    });
    s.idle(60);
    let title = text(&s, LONG);
    let (close, fold) = (s.rect("Close"), s.rect("Fold"));
    assert!(close.max.x <= title.min.x && title.max.x <= fold.min.x, "{title:?}");

    let s = narrow(240.0, |ui, _| TitleBar::new(LONG).show(ui, |_| ()));
    let (title, first) = (text(&s, LONG), s.rect("Minimize"));
    assert!(title.width() > 40.0 && title.max.x <= first.min.x, "{title:?} {first:?}");
    let s = narrow(700.0, |ui, _| TitleBar::new("Short").show(ui, |_| ()));
    assert!((text(&s, "Short").center().x - 380.0).abs() < 1.0, "in the middle of the bar");
}

#[test]
fn a_tab_bar_fits_into_a_narrow_region() {
    let mut s = narrow(260.0, |ui, v| {
        let tabs = ["One", LONG, LONG, "Four", "Five"].map(|name| (Icon::Star, name));
        ui.tab_bar(&mut v.index, &tabs);
    });
    let region = rect(30.0, 0.0, 260.0, 600.0);
    let nodes = s.out.access.as_ref().expect("it is on");
    let cells: Vec<Rect> = nodes.iter().map(|n| n.rect).collect();
    assert_eq!(cells.len(), 5);
    assert!(cells.iter().all(|c| holds(region, *c)), "{cells:?}");
    let mut names: Vec<Rect> = texts(&s).into_iter().map(|t| t.1).collect();
    names.sort_by(|a, b| a.min.x.total_cmp(&b.min.x));
    // Each name is drawn twice, inside and outside of the drop.
    names.dedup_by(|a, b| (a.min.x - b.min.x).abs() < 4.0);
    assert!(names.windows(2).all(|w| w[0].max.x <= w[1].min.x), "{names:?}");
    s.click(cells[4].center());
    assert_eq!(s.state.values.index, 4);
}

#[test]
fn long_tips_and_messages_take_more_lines() {
    let mut s = Sim::new(false, |ui, said| {
        ui.button("Help").tooltip(ui, &LONG.repeat(4));
        if !std::mem::replace(said, true) {
            ui.toast(LONG.repeat(4));
            ui.toast("Short");
        }
    });
    s.idle(40);
    let (long, short) = (text(&s, &LONG.repeat(4)), text(&s, "Short"));
    assert!(holds(window(), long) && long.height() > 30.0, "{long:?}");
    assert!(long.max.y < short.min.y, "{long:?} {short:?}");
    s.idle(200);
    let button = s.rect("Help").center();
    s.frame([Event::PointerMoved(button)]);
    s.idle(60);
    let tip = text(&s, &LONG.repeat(4));
    assert!(holds(window(), tip) && tip.height() > 30.0, "{tip:?}");
}

#[test]
fn an_alert_with_long_answers_puts_them_below_each_other() {
    let mut s = Sim::new(true, |ui, open| {
        ui.alert(open, "Save?", "", &["Do not save anything", "Go back to the text", "Save all"]);
    });
    s.idle(60);
    let names = ["Do not save anything", "Go back to the text", "Save all"];
    let places = names.map(|n| s.rect(n));
    assert!(places[0].max.y < places[1].min.y && places[1].max.y < places[2].min.y);
    for (name, place) in names.into_iter().zip(places) {
        assert!(holds(place, text(&s, name)), "{name}");
    }
    let s = Sim::new(true, |ui, open| _ = ui.alert(open, "Save?", "", &["No", "Yes"]));
    assert_eq!(s.rect("No").min.y, s.rect("Yes").min.y, "short ones stay beside each other");
}
