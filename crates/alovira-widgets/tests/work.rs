//! How much work a page makes. This counts instead of taking the time, which differs from one computer to
//! the next, so it also tells on a busy one when something got slower.

mod common;

use std::cell::Cell;

use alovira_core::access::AccessRequest;
use alovira_core::context::Command;
use alovira_core::input::Event;
use alovira_core::{Context, Ui, vec2};
use alovira_widgets::{
    Chart, CodeEditor, Column, DataGrid, Date, DragValue, Gantt, Heatmap, JsonView, Knob, ListRow,
    MultiSelect, NumberField, Pivot, RangeSlider, Sparkline, Stat, TextField, Widgets,
};
use common::Sim;

const MANY: usize = 2000;

fn start<S>(state: S, page: fn(&mut Ui, &mut S)) -> Sim<S> {
    Sim::start(Context::default(), 30, state, page)
}

/// States that are kept and things that are drawn once `page` rests.
fn cost(page: fn(&mut Ui, &mut Vec<bool>)) -> (usize, usize) {
    let mut s = start(vec![false; MANY], page);
    s.idle(3);
    let states = s.ctx.kept_states();
    (states, s.out.draws.draws.len())
}

/// What a page shows of its state.
type Page<T> = fn(&mut Ui, &mut T);

/// Hundreds of widgets fit into none of the windows here, so what is above that comes from those out of
/// sight.
#[test]
fn widgets_out_of_sight_keep_and_draw_nothing() {
    let pages: [(&str, Page<Vec<bool>>); 10] = [
        ("sliders", |ui, on| {
            ui.scroll(|ui| {
                for i in 0..on.len() {
                    ui.slider(format!("Slider {i}"), &mut 0.5, 0.0..=1.0);
                }
            });
        }),
        ("steppers", |ui, on| {
            ui.scroll(|ui| {
                for i in 0..on.len() {
                    ui.stepper(format!("Stepper {i}"), &mut 5, 0..=10);
                }
            });
        }),
        ("numbers", |ui, on| {
            ui.scroll(|ui| {
                for i in 0..on.len() {
                    ui.add(DragValue::new(format!("Number {i}"), &mut 5));
                }
            });
        }),
        ("dials", |ui, on| {
            ui.scroll(|ui| {
                for i in 0..on.len() {
                    ui.add(Knob::new(format!("Dial {i}"), &mut 0.5, 0.0..=1.0));
                }
            });
        }),
        ("segments", |ui, on| {
            ui.scroll(|ui| {
                for i in 0..on.len() {
                    ui.segmented(&mut 0, &[format!("Day {i}"), "Week".into()]);
                }
            });
        }),
        ("rows", |ui, on| {
            ui.scroll(|ui| {
                for i in 0..on.len() {
                    ui.add(ListRow::new(format!("Row {i}")).text("Rayong").detail("Today").arrow());
                }
            });
        }),
        ("small charts", |ui, on| {
            ui.scroll(|ui| {
                for i in 0..on.len() {
                    ui.add(Sparkline::new(format!("Line {i}"), &[1.0, 3.0, 2.0]));
                }
            });
        }),
        ("buttons", |ui, on| {
            ui.scroll(|ui| (0..on.len()).for_each(|i| _ = ui.button(format!("Button {i}"))));
        }),
        ("check boxes", |ui, on| {
            ui.scroll(|ui| {
                on.iter_mut().enumerate().for_each(|(i, v)| _ = ui.checkbox(format!("Box {i}"), v));
            });
        }),
        ("switches", |ui, on| {
            ui.scroll(|ui| {
                on.iter_mut()
                    .enumerate()
                    .for_each(|(i, v)| _ = ui.toggle(format!("Switch {i}"), v));
            });
        }),
    ];
    for (name, page) in pages {
        let (states, draws) = cost(page);
        assert!(states < 300, "{name} keep {states} states");
        assert!(draws < 300, "{name} draw {draws} things");
    }
}

/// One of these draws hundreds of things, so many of them are compared with some that fill the window.
#[test]
fn figures_out_of_sight_draw_nothing() {
    let draws = |count: usize| {
        let mut s = start(count, |ui, count| {
            ui.scroll(|ui| {
                for i in 0..*count {
                    ui.add(Stat::new(format!("Stat {i}"), "4").change(2.0).values(&[1.0, 2.0]));
                }
            });
        });
        s.idle(60);
        s.out.draws.draws.len()
    };
    let (some, many) = (draws(50), draws(MANY));
    // The scroll bar is another one.
    assert!(some > 300 && many.abs_diff(some) < 10, "{some} become {many}");
}

/// They still work once they are scrolled into sight, and do not move on their own there.
#[test]
fn widgets_that_come_into_sight_are_as_they_should_be() {
    let mut s = start(vec![false; MANY], |ui, on| {
        ui.scroll(|ui| {
            on.iter_mut().enumerate().for_each(|(i, v)| _ = ui.toggle(format!("Switch {i}"), v));
        });
    });
    s.state.iter_mut().skip(1000).for_each(|v| *v = true);
    s.idle(1);
    s.frame([Event::PointerMoved(vec2(780.0, 300.0)), Event::Scroll(vec2(0.0, -1e6))]);
    s.idle(120);
    let before = s.out.draws.clone();
    s.idle(1);
    assert_eq!(before, s.out.draws, "nothing moves");
    let on = s.state.iter().filter(|v| **v).count();
    s.click(vec2(770.0, 570.0));
    assert_eq!(s.state.iter().filter(|v| **v).count(), on - 1, "one was switched off");
}

/// A page with one of each widget that rests while it is out of sight.
struct Each {
    number: f32,
    whole: i32,
    range: (f32, f32),
    choice: usize,
    text: String,
    values: Vec<f32>,
}

fn each(ui: &mut Ui, e: &mut Each) {
    ui.scroll(|ui| {
        ui.allocate(vec2(10.0, 300.0));
        ui.slider("Slider", &mut e.number, 0.0..=100.0);
        ui.add(RangeSlider::new("Range", &mut e.range, 0.0..=100.0));
        ui.stepper("Stepper", &mut e.whole, 0..=100);
        ui.add(DragValue::new("Drag", &mut e.whole));
        ui.add(Knob::new("Knob", &mut e.number, 0.0..=100.0));
        ui.add(NumberField::new("Field", &mut e.whole));
        ui.add(TextField::new("Text", &mut e.text));
        ui.segmented(&mut e.choice, &["Day", "Week", "Month"]);
        ui.add(ListRow::new("Row").detail(e.text.as_str()));
        ui.add(Sparkline::new("Line", &e.values));
        ui.add(Stat::new("Stat", e.text.as_str()).change(e.number).values(&e.values));
        ui.add(Chart::new("Chart").line("All", &e.values));
        ui.allocate(vec2(10.0, 3000.0));
    });
}

fn first_each() -> Each {
    let values = vec![1.0, 5.0, 2.0];
    Each { number: 20.0, whole: 20, range: (20.0, 40.0), choice: 0, text: "old".into(), values }
}

fn change_each(e: &mut Each) {
    (e.number, e.whole, e.range, e.choice) = (70.0, 70, (60.0, 90.0), 2);
    (e.text, e.values) = ("new".into(), vec![4.0, 1.0, 9.0]);
}

/// What changes while it is out of sight looks the same there afterwards as if it was always seen.
#[test]
fn what_changed_out_of_sight_looks_as_if_it_was_seen() {
    let scroll = |s: &mut Sim<Each>, by: f32| {
        s.frame([Event::PointerMoved(vec2(5.0, 300.0)), Event::Scroll(vec2(0.0, by))]);
        s.idle(200);
    };
    let (mut seen, mut unseen) = (start(first_each(), each), start(first_each(), each));
    scroll(&mut unseen, -3000.0);
    for s in [&mut seen, &mut unseen] {
        change_each(&mut s.state);
        s.idle(200);
    }
    scroll(&mut unseen, 3000.0);
    scroll(&mut seen, -3000.0);
    scroll(&mut seen, 3000.0);
    assert_eq!(seen.out.draws.draws.len(), unseen.out.draws.draws.len());
    assert_eq!(seen.out.draws, unseen.out.draws);
}

/// Screen readers learn about everything in a page, and change it, wherever it is scrolled to.
#[test]
fn screen_readers_use_what_is_out_of_sight() {
    let mut s = start(first_each(), each);
    s.ctx.set_accessibility(true);
    s.idle(2);
    let nodes = |s: &Sim<Each>| -> Vec<_> {
        let all = s.out.access.iter().flatten();
        all.map(|n| (n.id, n.role, n.name.clone(), n.value.clone())).collect()
    };
    let before = nodes(&s);
    s.frame([Event::PointerMoved(vec2(5.0, 300.0)), Event::Scroll(vec2(0.0, -3000.0))]);
    s.idle(200);
    assert_eq!(nodes(&s), before);
    let id = |name: &str| before.iter().find(|n| n.2 == name).expect(name).0;
    s.ctx.access_request(id("Slider"), AccessRequest::SetNumber(55.0));
    s.ctx.access_request(id("Field"), AccessRequest::SetNumber(44.0));
    s.ctx.access_request(id("Text"), AccessRequest::SetText("written".into()));
    s.idle(3);
    assert_eq!((s.state.number, s.state.whole, &*s.state.text), (55.0, 44, "written"));
}

#[test]
fn a_page_at_rest_shapes_no_text() {
    let mut s = start(String::new(), |ui, text| {
        ui.heading("Title");
        ui.add(TextField::new("Hint", text));
        (0..50).for_each(|i| _ = ui.label(format!("Line {i}")));
    });
    s.idle(3);
    let before = s.ctx.text.shaped_bytes();
    s.idle(50);
    assert_eq!(s.ctx.text.shaped_bytes(), before);
}

/// What a key in a long text costs depends on its line, and not on all of it.
#[test]
fn a_key_only_shapes_its_own_part_of_a_long_text() {
    let text: String = (0..3000).map(|i| format!("Line {i} of a long text\n")).collect();
    let pages: [(&str, Page<String>); 2] = [
        ("field", |ui, text| _ = ui.add(TextField::new("Text", text).rows(20))),
        ("editor", |ui, text| _ = ui.add(CodeEditor::new("Code", text).height(400.0))),
    ];
    for (name, page) in pages {
        let mut s = start(text.clone(), page);
        s.click(vec2(200.0, 100.0));
        let before = s.ctx.text.shaped_bytes();
        for _ in 0..10 {
            s.frame([Event::Text("x".into())]);
        }
        assert_eq!(s.state.len(), text.len() + 10, "{name}: the keys arrived");
        let shaped = s.ctx.text.shaped_bytes() - before;
        assert!(shaped < 2000, "{name}: 10 keys shaped {shaped} bytes");
    }
}

#[test]
fn a_table_only_asks_for_cells_in_sight() {
    let mut s = start(0, |ui, asked| {
        let cells = Cell::new(0);
        let columns = [Column::new("A").width(100.0), Column::new("B").width(100.0)];
        DataGrid::new("Table", &columns).height(500.0).show(ui, 1_000_000, |c| {
            cells.set(cells.get() + 1);
            c.row.to_string().into()
        });
        *asked = cells.get();
    });
    s.idle(3);
    assert!((1..200).contains(&s.state), "{} cells", s.state);
}

/// Bytes of text that are shaped until `page` rests, and in five frames after that.
fn shaped<S>(state: S, page: fn(&mut Ui, &mut S)) -> [u64; 2] {
    let mut s = start(state, page);
    s.idle(3);
    let first = s.ctx.text.shaped_bytes();
    s.idle(5);
    [first, s.ctx.text.shaped_bytes() - first]
}

/// Only what is in sight is laid out, and a few of the others to find out how much room they need. All of
/// them together do not fit into what is kept of texts, so they would be shaped again in every frame.
#[test]
fn names_out_of_sight_are_not_shaped() {
    const COUNT: usize = 30_000;
    let names: Vec<String> = (0..COUNT).map(|i| format!("Name {i}")).collect();
    let entries: Vec<_> = names.iter().map(|n| (n.clone(), "One".to_owned(), 1234.5)).collect();
    let work = [
        (
            "chart",
            shaped(names.clone(), |ui, names| {
                let names: Vec<&str> = names.iter().map(String::as_str).collect();
                let values = vec![1.0; names.len()];
                ui.add(Chart::new("Chart").line("Line", &values).labels(&names));
            }),
        ),
        (
            "heatmap",
            shaped(names, |ui, names| {
                let names: Vec<&str> = names.iter().map(String::as_str).collect();
                let values = vec![1.0; names.len()];
                ui.scroll(|ui| _ = ui.add(Heatmap::new("Map", &values, 1).rows(&names)));
            }),
        ),
        (
            "pivot",
            shaped(entries, |ui, entries| {
                ui.scroll(|ui| _ = ui.add(Pivot::new("Sums", entries).decimals(1)));
            }),
        ),
        (
            "plan",
            shaped(COUNT, |ui, count| {
                let day = Date::new(2026, 5, 4).expect("a day");
                let plan = (0..*count)
                    .fold(Gantt::new("Plan"), |plan, i| plan.task(format!("Name {i}"), day, day));
                ui.scroll(|ui| _ = plan.show(ui));
            }),
        ),
    ];
    for (name, [first, later]) in work {
        assert!(first < 30_000, "{name} shaped {first} bytes");
        assert_eq!(later, 0, "{name} shapes text again at rest");
    }
}

/// A button only shows the first of the names.
#[test]
fn a_choice_of_many_options_shapes_only_a_few() {
    let options: Vec<String> = (0..MANY).map(|i| format!("Option {i}")).collect();
    let [first, _] = shaped((options, (0..MANY).collect()), |ui, (options, chosen)| {
        ui.add(MultiSelect::new("Options", chosen, options));
    });
    assert!(first < 5000, "{first} bytes");
}

/// What is wrong with a long text is shown with what is around it, and all of it can be copied.
#[test]
fn a_mistake_in_a_long_text_is_shown_with_its_surroundings() {
    let lines = "  \"name\": 12,\n".repeat(20_000);
    let list = "12,".repeat(100_000);
    let texts = [format!("{{\n{lines}oops\n{lines}}}"), format!("[{list}oops,{list}1]")];
    for text in texts {
        let mut ctx = Context::default();
        ctx.set_accessibility(true);
        let mut s = Sim::start(ctx, 0, text, |ui, text| {
            JsonView::new("Answer", text).show(ui);
        });
        let shaped = s.ctx.text.shaped_bytes();
        assert!(shaped < 200_000, "{shaped} bytes");
        let nodes = s.out.access.clone().expect("it is on");
        assert!(nodes.iter().any(|n| n.name.contains("oops")), "the mistake is there");
        s.click(nodes.iter().find(|n| n.name == "Copy").expect("a button").rect.center());
        let all = |c: &Command| matches!(c, Command::Copy(text) if *text == s.state);
        assert!(s.out.commands.iter().any(all), "all of it was copied");
    }
}
