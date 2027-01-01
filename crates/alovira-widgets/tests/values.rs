//! Values that change by a hand, by keys and by a screen reader: numbers, texts, cells and lists.

mod common;
mod person;

use alovira_core::access::AccessRequest;
use alovira_core::context::{Command, Repaint};
use alovira_core::input::{Event, Key, Modifiers};
use alovira_core::paint::Op;
use alovira_core::{Id, Rect, Ui, Vec2, rect, vec2};
use alovira_widgets::{
    Carousel, Chart, CodeField, Column, DataGrid, DragValue, GridCell, GridEvent, Markdown,
    Nesting, NumberField, Progress, Scroll, Slider, TextField, Wheel, Widgets, Window,
};
use common::Sim;

impl<S> Sim<S> {
    fn shows(&self, text: &str) -> bool {
        let mut draws = self.out.draws.draws.iter();
        draws.any(|d| matches!(&d.op, Op::Text { layout, .. } if layout.text() == text))
    }

    /// Waits until nothing but a caret moves, and then sends something. From there on there are
    /// only the frames that it asks for at once, as in a real window.
    fn send_at_rest(&mut self, events: impl IntoIterator<Item = Event>) {
        self.idle(180);
        assert_ne!(self.out.repaint, Repaint::Now);
        self.frame(events);
        for _ in 0..600 {
            if self.out.repaint != Repaint::Now {
                return;
            }
            self.frame([]);
        }
        panic!("it never rests");
    }

    fn ask(&mut self, name: &str, request: AccessRequest) {
        let id = self.find(name).unwrap_or_else(|| panic!("no {name:?}")).id;
        self.ctx.access_request(id, request);
        self.idle(60);
    }
}

fn key(key: Key) -> Event {
    Event::Key(key)
}

// ---- Numbers ----

type Show = fn(&mut Ui, &mut f64);

/// Everything that changes a number.
const NUMBERS: [Show; 4] = [
    |ui, n| _ = ui.slider("Size", n, 0.0..=20.0),
    |ui, n| _ = ui.stepper("Size", n, 0.0..=20.0),
    |ui, n| _ = ui.add(DragValue::new("Size", n)),
    |ui, n| _ = ui.add(NumberField::new("Size", n)),
];

#[test]
fn everything_shows_a_new_number_at_once() {
    for (i, show) in NUMBERS.into_iter().enumerate() {
        let mut s = Sim::new((7.0, show), |ui, (n, show)| {
            // It comes first, and so before anybody knows of the key.
            ui.label(format!("{n:.3} points"));
            show(ui, n);
        });
        s.key(Key::Tab);
        s.send_at_rest([key(Key::Up)]);
        assert_ne!(s.state.0, 7.0, "{i}");
        assert!(s.shows(&format!("{:.3} points", s.state.0)), "{i}");
        let said = s.find("Size").and_then(|n| n.number).map(|n| n.now);
        assert!(said.is_none_or(|n| (n - s.state.0).abs() < 1e-6), "{i}: {said:?}");
    }
}

/// A program may put back a value in each frame that a widget has mended.
#[test]
fn a_value_that_cannot_be_mended_lets_the_window_rest() {
    for show in NUMBERS {
        for n in [f64::NAN, f64::INFINITY, -4.0] {
            Sim::new((n, show), |ui, (n, show)| show(ui, &mut n.clone())).rests();
        }
    }
    let others: [fn(&mut Ui); 3] = [
        |ui| _ = ui.add(TextField::new("Name", &mut "one\ttwo\nthree".into())),
        |ui| _ = ui.add(CodeField::new("Code", &mut "1-2-3-4-5-6-7-8".into(), 4)),
        |ui| {
            let mut at = Some(GridCell { row: 500, column: 500 });
            let columns = [Column::new("Only")];
            let grid = DataGrid::new("Table", &columns).selected(&mut at).height(200.0);
            grid.show(ui, 2, |_| "cell".into());
        },
    ];
    for show in others {
        Sim::new(show, |ui, show| show(ui)).rests();
    }
}

#[test]
fn nothing_has_no_sign_and_too_much_is_not_taken() {
    let mut s = Sim::new((0.2_f64, 0.2_f64, 1.0_f32), |ui, (a, b, c)| {
        ui.add(NumberField::new("Field", a).step(0.1));
        ui.add(DragValue::new("Drag", b).speed(0.1));
        ui.add(NumberField::new("Small type", c));
    });
    for name in ["Field", "Drag"] {
        for _ in 0..2 {
            s.ask(name, AccessRequest::Decrement);
        }
        let value = s.find(name).and_then(|n| n.value.clone()).unwrap_or_default();
        assert!(!value.is_empty() && !value.contains('-'), "{name} says {value:?}: {:?}", s.state);
    }
    s.click(s.rect("Small type").center());
    s.frame([Event::Text("8".repeat(60))]);
    s.key(Key::Enter);
    assert!(s.state.2.is_finite(), "{}", s.state.2);
}

/// Steps begin at the lower end, and the last one may lie before the upper one.
#[test]
fn a_slider_stops_at_its_steps() {
    for (step, middle, last) in [(1_i32, 6, 13), (3, 5, 11), (4, 6, 10), (6, 8, 8), (11, 13, 13)] {
        let mut s = Sim::new((2, step), |ui, (n, step)| {
            _ = ui.add(Slider::new("Seats", n, 2..=13).step(*step));
        });
        let track = s.rect("Seats");
        s.key(Key::Tab);
        s.key(Key::End);
        assert_eq!(s.state.0, last, "the End key, by {step}");
        s.key(Key::Home);
        assert_eq!(s.state.0, 2);
        s.drag(track.center(), vec2(track.max.x + 200.0, track.center().y));
        assert_eq!(s.state.0, last, "a hand, by {step}");
        s.ask("Seats", AccessRequest::SetNumber(f64::from(middle)));
        assert_eq!((s.state.0 - 2) % step, 0, "a screen reader, by {step}: {}", s.state.0);
        assert!((s.state.0 - middle).abs() <= step / 2 + 1);
    }
}

/// Tenths have no exact number, neither as `f32` nor as `f64`.
#[test]
fn a_slider_of_small_steps_reaches_its_end() {
    let mut s = Sim::new((0.0_f32, 10.0, 0.1), |ui, (n, most, step)| {
        _ = ui.add(Slider::new("N", n, 0.0..=*most).step(*step));
    });
    s.key(Key::Tab);
    for (most, step) in [(10.0, 0.1), (100.0, 0.1), (10.0, 0.05), (100.0, 0.2), (1000.0, 0.001)] {
        s.state = (0.0, most, step);
        s.key(Key::End);
        assert_eq!(s.state.0, most, "steps of {step}");
    }
    s.state = (0.0, 10.0, 3.0);
    s.key(Key::End);
    assert_eq!(s.state.0, 9.0, "these do not fit");
}

#[test]
fn a_slider_of_many_whole_steps_stays_on_them() {
    let mut s = Sim::new(0_u32, |ui, n| _ = ui.add(Slider::new("N", n, 0..=9_999_999).step(10)));
    s.key(Key::Tab);
    s.key(Key::End);
    assert_eq!(s.state, 9_999_990);
}

#[test]
fn a_wheel_turns_as_far_as_it_is_told() {
    let mut s = Sim::new((4, false), |ui, (at, wrap)| {
        let hours: Vec<String> = (0..12).map(|h| format!("{h} h")).collect();
        let wheel = Wheel::new("Hour", at, &hours);
        ui.add(if *wrap { wheel.wrap() } else { wheel });
    });
    s.frame([Event::PointerMoved(vec2(780.0, 580.0))]);
    s.ask("Hour", AccessRequest::Click);
    assert_eq!(s.state.0, 4, "a click of a screen reader is not where the pointer is");
    for (to, at) in [(1e300, 11), (-1e300, 0), (6.0, 6)] {
        s.ask("Hour", AccessRequest::SetNumber(to));
        assert_eq!(s.state.0, at);
    }
    s.state = (10, true);
    s.idle(60);
    let id = s.find("Hour").expect("a wheel").id;
    (0..4).for_each(|_| s.ctx.access_request(id, AccessRequest::Increment));
    s.idle(90);
    assert_eq!(s.state.0, 2, "it goes around");
}

// ---- Texts ----

#[test]
fn one_line_stays_one_line() {
    let mut s = Sim::new(String::new(), |ui, text| _ = ui.add(TextField::new("City", text)));
    s.click(s.rect("City").center());
    s.frame([Event::Paste("Chiang\rMai\r\nand\nNan\u{8}".into())]);
    s.idle(2);
    assert_eq!(s.state, "Chiang Mai and Nan");
    s.ask("City", AccessRequest::SetText("Udon\nThani\u{7f}".into()));
    assert_eq!(s.state, "Udon Thani");
}

#[test]
fn a_second_click_selects_the_word_below_it() {
    // In the middle of the letters, above them, below them, and with a hand that shakes.
    for (down, shake) in [(0.0, 0.0), (-13.0, 0.0), (13.0, 0.0), (0.0, 1.5)] {
        let mut s = Sim::new("green tea".to_owned(), |ui, text| {
            ui.add(TextField::new("Order", text));
        });
        let field = s.rect("Order");
        let at = vec2(field.min.x + 28.0, field.center().y + down);
        s.frame([Event::PointerMoved(at)]);
        s.frame([Event::PointerDown]);
        s.frame([Event::PointerUp]);
        s.frame([Event::PointerDown]);
        s.frame([Event::PointerMoved(at + vec2(shake, 0.0))]);
        s.frame([Event::PointerUp, Event::Text("iced".into())]);
        s.idle(1);
        assert_eq!(s.state, "iced tea", "{down} {shake}");
    }
}

#[test]
fn what_is_written_shows_above_the_field_and_is_copied() {
    let mut s = Sim::new(String::new(), |ui, text| {
        ui.label(format!("{} of 20", text.len()));
        ui.add(TextField::new("Motto", text));
    });
    s.click(s.rect("Motto").center());
    s.send_at_rest([Event::Text("slow".into())]);
    assert!(s.shows("4 of 20"));
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.frame([key(Key::Char('a')), key(Key::Char('c'))]);
    assert_eq!(s.out.commands.iter().filter(|c| **c == Command::Copy("slow".into())).count(), 1);
}

#[test]
fn markdown_keeps_signs_that_belong_to_words() {
    let mut s = Sim::new(None, |ui, opened| {
        let text = "# About F#\n\n## Closed ##\n\n[Tea](https://a.b/Tea_(drink)) and [x](y) too";
        *opened = Markdown::new(text).show(ui).or(opened.take());
    });
    assert!(s.find("About F#").is_some() && s.find("Closed").is_some(), "{:?}", s.out.access);
    s.click(s.rect("Tea").center());
    assert_eq!(s.state.as_deref(), Some("https://a.b/Tea_(drink)"));
}

// ---- Tables ----

struct Table {
    rows: Vec<String>,
    at: Option<GridCell>,
    saved: u32,
}

/// A table with the cell of the first row chosen, below a label that tells about it.
fn table() -> Sim<Table> {
    let rows = ["Rice", "Eggs", "Milk"].map(String::from).to_vec();
    let mut s = Sim::new(Table { rows, at: None, saved: 0 }, |ui, s| {
        ui.label(format!("row {}", s.at.map_or(0, |c| c.row + 1)));
        let columns = [Column::new("Food").editable()];
        let grid = DataGrid::new("Foods", &columns).selected(&mut s.at).by_cell().height(300.0);
        let event = grid.show(ui, s.rows.len(), |c| s.rows[c.row].as_str().into());
        if let Some(GridEvent::Edited(c, text)) = event {
            s.rows[c.row] = text;
        }
        s.saved += u32::from(ui.ctx.input.take_shortcut('s'));
    });
    s.click(s.rect("Rice").center());
    s
}

#[test]
fn a_table_shows_its_new_cells_at_once() {
    for (event, now) in [(Event::Paste("Noodles".into()), "Noodles"), (key(Key::Delete), "")] {
        let mut s = table();
        s.send_at_rest([event]);
        assert_eq!(s.state.rows, [now, "Eggs", "Milk"]);
        assert!(!s.shows("Rice") && (now.is_empty() || s.shows(now)));
    }
    let mut s = table();
    s.send_at_rest([key(Key::Down)]);
    assert!(s.shows("row 2"));
}

#[test]
fn all_keys_of_a_frame_reach_a_table() {
    let at = |s: &Sim<Table>| s.state.at.map(|c| c.row);
    let mut s = table();
    s.frame([key(Key::Down), key(Key::Down), key(Key::Up)]);
    s.idle(3);
    assert_eq!(at(&s), Some(1));
    // The program is told about the cell first, and gets the rest of the keys afterwards.
    let mut s = table();
    s.frame([key(Key::Delete), key(Key::Down), key(Key::Delete)]);
    s.idle(5);
    assert_eq!((s.state.rows.join(","), at(&s)), (",,Milk".into(), Some(1)));
    // What follows Enter belongs to the field that it opens.
    let mut s = table();
    s.frame([key(Key::Enter), key(Key::Down)]);
    s.frame([Event::Text("!".into())]);
    s.idle(3);
    s.key(Key::Enter);
    assert_eq!(s.state.rows[1..], ["Eggs", "Milk"]);
    // A shortcut of the program that comes with a key of the table.
    let mut s = table();
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.frame([key(Key::Down), key(Key::Char('s'))]);
    assert_eq!(s.state.saved, 1);
}

#[test]
fn a_row_opens_and_the_next_key_goes_into_it() {
    let mut s = Sim::new((false, None::<GridCell>), |ui, (open, at)| {
        let (is_open, columns) = (*open, [Column::new("Folder")]);
        let grid = DataGrid::new("Folders", &columns).selected(at).height(300.0);
        let grid = grid.nested(move |row| match row {
            0 => Nesting::branch(0, is_open),
            _ => Nesting::leaf(usize::from(is_open && row == 1)),
        });
        let event = grid.show(ui, if is_open { 3 } else { 2 }, |c| format!("F{}", c.row).into());
        *open ^= matches!(event, Some(GridEvent::Turned(_)));
    });
    s.click(s.rect("F0").center());
    s.frame([key(Key::Right), key(Key::Down)]);
    s.idle(5);
    assert_eq!((s.state.0, s.state.1.map(|c| c.row)), (true, Some(1)));
}

#[test]
fn a_shaking_double_click_on_an_edge_fits_the_column() {
    let mut s = Sim::new(vec![Some(200.0), None], |ui, widths| {
        let columns = [Column::new("Name").width(120.0), Column::new("Size")];
        let grid = DataGrid::new("Files", &columns).widths(widths).height(200.0);
        grid.show(ui, 2, |_| "f".into());
    });
    let edge = vec2(200.0, 15.0);
    s.frame([Event::PointerMoved(edge)]);
    s.frame([Event::PointerDown]);
    s.frame([Event::PointerUp]);
    s.frame([Event::PointerDown]);
    s.frame([Event::PointerMoved(edge - vec2(1.0, 0.0))]);
    s.frame([Event::PointerUp]);
    s.idle(5);
    assert_eq!(s.state, [None, None]);
}

// ---- Very much of everything ----

#[test]
fn endless_lists_rest_wherever_they_are() {
    for top in [0.0, 40.25, 41.0, 42.5] {
        for (rows, height) in [(300_007, 34.0), (1_000_003, 23.0), (5_000_001, 31.0)] {
            let mut s = Sim::new((top, rows, height), |ui, (top, rows, height)| {
                ui.at(Id::new("list"), rect(0.0, *top, 300.0, 320.0), |ui| {
                    ui.spacing = 0.0;
                    Scroll::vertical().show_rows(ui, *height, *rows, |_, _| ());
                });
            });
            s.rests();
        }
    }
    let mut s = Sim::new(None::<GridCell>, |ui, at| {
        ui.space(10.5);
        let columns = [Column::new("Number")];
        let grid = DataGrid::new("Numbers", &columns).selected(at).height(400.0);
        grid.show(ui, 2_000_003, |c| c.row.to_string().into());
    });
    s.rests();
}

/// Far down, a place in points has no digits left for parts of a row.
#[test]
fn rows_far_down_leave_no_gap_at_the_top() {
    let mut s = Sim::new((0.0, 0.0), |ui, (to, first)| {
        ui.at(Id::new("list"), rect(0.0, 0.0, 300.0, 300.0), |ui| {
            ui.spacing = 0.0;
            let list = Scroll::vertical();
            list.scroll_to(ui, vec2(0.0, *to));
            list.show_rows(ui, 27.0, 20_000_000, |ui, _| *first = ui.cursor().y);
        });
    });
    for i in 0..60 {
        s.state.0 = 400_000_000.0 + 96.0 * i as f32;
        s.idle(2);
        assert!((-60.0..=0.0).contains(&s.state.1), "{:?}", s.state);
    }
}

#[test]
fn a_chart_has_no_more_bars_than_pixels() {
    let values: Vec<f32> = (0..300_000).map(|i| (i % 50) as f32).collect();
    let s = Sim::new(values, |ui, values| {
        ui.add(Chart::new("Sales").live().bars("A day", values));
    });
    assert!(s.out.draws.draws.len() < 4000, "{}", s.out.draws.draws.len());
}

/// A size without an end takes the room that is left, and what comes after it still has a place.
#[test]
fn an_endless_size_leaves_room_for_the_rest() {
    let mut s = Sim::new((), |ui, ()| {
        ui.add(Progress::new("Wide", 0.5).width(f32::INFINITY));
        ui.row(|ui| ui.add(Progress::new("Wider", 0.5).width(f32::MAX)));
        let after = |ui: &mut Ui| _ = ui.button("After");
        after(ui);
        ui.add(Progress::new("High", 0.5).height(f32::INFINITY));
    });
    let window = Rect::from_min_size(Vec2::ZERO, s.view.size);
    for name in ["Wide", "Wider", "After", "High"] {
        let r = s.rect(name);
        assert_eq!(r.intersect(window), r, "{name}");
    }
    s.click(s.rect("After").center());
}

#[test]
fn counts_beyond_all_reason_end_no_program() {
    let mut s = Sim::new((0.5, usize::MAX, 0), |ui, (value, page, rows)| {
        ui.add(NumberField::new("Number", value).decimals(usize::MAX));
        ui.add(Chart::new("Chart").line("a", &[1.0, 2.0]).decimals(usize::MAX));
        Carousel::new("Pages", page, usize::MAX).height(40.0).show(ui, |ui, _| ui.space(1.0));
        ui.pagination(page, usize::MAX);
        Scroll::vertical().height(60.0).show_rows(ui, 20.0, usize::MAX, |_, r| *rows = r.len());
    });
    assert!((1..10).contains(&s.state.2), "{} rows", s.state.2);
    s.click(s.rect("Pages").center());
    s.key(Key::Left);
}

/// Where a window was may come from a file that is broken.
#[test]
fn a_window_whose_place_is_no_place_starts_anew() {
    for v in [f32::NAN, f32::INFINITY] {
        let broken = Rect::from_min_max(vec2(40.0, 40.0), vec2(v, 190.0));
        let mut s = Sim::new(broken, |ui, place| {
            let window = Window::new("Notes").width(220.0).resizable((150.0, 100.0)).place(place);
            window.show(ui, |ui| ui.label("Milk"));
        });
        assert!(s.state.min.is_finite() && s.state.max.is_finite(), "{:?}", s.state);
        s.click(s.rect("Fold").center());
        assert!(s.find("Unfold").is_some());
    }
}

// ---- What a screen reader learns ----

#[test]
fn tables_headings_and_menus_tell_how_they_are_built() {
    use alovira_core::access::Role;
    let mut s = Sim::new((), |ui, ()| {
        ui.heading("Title");
        ui.subheading("Part");
        ui.markdown("### Deep\n\n| A | B |\n|---|---|\n| one | two |");
        ui.table(&["Name", "Age"], &[["Ada", "36"], ["Alan", "41"]]);
        ui.segmented(&mut 1, &["Small", "Large"]);
    });
    s.ctx.set_accessibility(true);
    s.idle(3);
    let levels = ["Title", "Part", "Deep"].map(|n| s.find(n).unwrap().level);
    assert_eq!(levels, [Some(1), Some(2), Some(3)]);
    assert_eq!(s.find("Large").unwrap().place, Some((2, 2)));

    let nodes = s.out.access.as_deref().unwrap();
    let above = |n: &alovira_core::access::AccessNode| {
        let id = n.parent.expect("it is a part");
        nodes.iter().find(|n| n.id == id).expect("it is there")
    };
    let cell = s.find("41").unwrap();
    assert_eq!((cell.role, cell.cell), (Role::Cell, (Some(1), Some(1))));
    let table = above(above(cell));
    assert_eq!((table.role, table.size), (Role::Table, Some((2, 2))));
    assert_eq!(s.find("Age").unwrap().role, Role::ColumnHeader);
    // The text lies in the cell of a table in Markdown.
    let cell = above(s.find("two").unwrap());
    assert_eq!((cell.role, cell.cell), (Role::Cell, (Some(0), Some(1))));
    assert_eq!(above(above(cell)).size, Some((1, 2)));
}

#[test]
fn a_screen_reader_moves_the_caret_and_learns_where_it_is() {
    let mut s = Sim::new(String::from("héllo"), |ui, text| _ = ui.text_field("Name", text));
    s.ctx.set_accessibility(true);
    s.idle(3);
    s.ask("Name", AccessRequest::Select(1, 3));
    assert_eq!(s.find("Name").unwrap().selection, Some((1, 3)));
    // The middle of a letter and what is behind the end are no places.
    s.ask("Name", AccessRequest::Select(2, 99));
    assert_eq!(s.find("Name").unwrap().selection, Some((1, 6)));
    s.ask("Name", AccessRequest::Focus);
    s.frame([Event::Text("i".into())]);
    s.idle(3);
    assert_eq!(s.state, "hi");
}
