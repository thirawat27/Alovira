//! Codes, places, conditions and keys on the screen, used like a person would.

mod common;
mod person;

use alovira_core::input::{Event, Key};
use alovira_core::paint::{Draw, Op};
use alovira_core::{Color, ImageId, Rect, Ui, Vec2, rect, vec2};
use alovira_widgets::*;
use common::Sim;

fn value<S>(s: &Sim<S>, name: &str) -> String {
    s.find(name).unwrap_or_else(|| panic!("no {name:?}")).value.clone().unwrap_or_default()
}

#[test]
fn codes_say_what_is_in_them() {
    let mut s = Sim::new(String::from("https://example.com"), |ui, text| {
        ui.add(QrCode::new("Shop", &**text).size(200.0));
        ui.add(QrCode::new("Long", "x".repeat(4000)));
        ui.add(Barcode::new("Parcel", "TH-0042"));
        ui.add(Barcode::ean13("Price", "400638133393"));
        ui.add(Barcode::ean13("Wrong", "12"));
    });
    assert_eq!(value(&s, "Shop"), "https://example.com");
    assert_eq!(s.rect("Shop").size(), Vec2::splat(200.0));
    assert_eq!(value(&s, "Parcel"), "TH-0042");
    assert_eq!(value(&s, "Price"), "4006381333931", "with the digit that checks the others");
    assert_eq!(value(&s, "Wrong"), "12");
    s.state = "another".into();
    s.idle(1);
    assert_eq!(value(&s, "Shop"), "another");
    s.rests();
}

#[test]
fn keys_on_the_screen_write_in_two_languages() {
    #[derive(Default)]
    struct State(String, usize, usize);
    let mut s = Sim::new(State::default(), |ui, s| {
        let layouts = [KeyLayout::English, KeyLayout::Thai];
        let r = ui.add(ScreenKeyboard::new("Name", &mut s.0).layouts(&layouts).max_length(6));
        s.1 += usize::from(r.changed);
        s.2 += usize::from(r.submitted(ui));
    });
    let press = |s: &mut Sim<State>, key: &str| s.click(s.rect(key).center());
    press(&mut s, "Shift");
    press(&mut s, "A");
    // The other signs are only there for one letter.
    press(&mut s, "b");
    press(&mut s, "Space");
    press(&mut s, "ไทย");
    press(&mut s, "ก");
    press(&mut s, "ำ");
    assert_eq!((s.state.0.as_str(), s.state.1), ("Ab กำ", 5));
    press(&mut s, "ส");
    press(&mut s, "ส");
    assert_eq!(s.state.0, "Ab กำส", "no more than six");
    press(&mut s, "Remove");
    assert_eq!(s.state.0, "Ab กำ");
    assert_eq!(s.state.2, 0);
    press(&mut s, "Enter");
    assert_eq!((s.state.2, s.state.0.as_str()), (1, "Ab กำ"));
    s.rests();
}

#[test]
fn a_key_that_is_held_takes_all_letters_away() {
    let mut s = Sim::new(String::from("0123456789"), |ui, text| {
        ui.add(ScreenKeyboard::new("Name", text));
    });
    let at = s.rect("Remove").center();
    s.frame([Event::PointerMoved(at)]);
    s.frame([Event::PointerDown]);
    s.idle(20);
    assert_eq!(s.state.len(), 10, "not at once");
    s.idle(25);
    let left = s.state.len();
    assert!((5..10).contains(&left), "{left}");
    s.frame([Event::PointerUp]);
    s.idle(30);
    assert_eq!(s.state.len(), left, "letting go takes no more");
    s.click(at);
    assert_eq!(s.state.len(), left - 1);
    s.rests();
}

#[test]
fn a_form_writes_the_lines_by_itself() {
    let mut s = Sim::new(String::new(), |ui, text| {
        ui.add(MaskField::new("Phone", MaskField::THAI_PHONE, text));
    });
    s.click(s.rect("Phone").center());
    for c in "0812x345678999".chars() {
        s.frame([Event::Text(c.to_string())]);
    }
    s.idle(2);
    assert_eq!(s.state, "081-234-5678");
    s.key(Key::Backspace);
    assert_eq!(s.state, "081-234-567");
    // In the middle, the caret stays where the user writes.
    s.key(Key::Home);
    s.key(Key::Delete);
    assert_eq!(s.state, "812-345-67");
    s.frame([Event::Text("0".into())]);
    s.frame([Event::Text("9".into())]);
    s.idle(2);
    assert_eq!(s.state, "098-123-4567");
    for _ in 0..12 {
        s.key(Key::Delete);
    }
    assert_eq!(s.state, "09");
    s.key(Key::Escape);
    s.rests();
}

#[test]
fn seats_are_taken_with_the_mouse_and_with_keys() {
    #[derive(Default)]
    struct State(Vec<(usize, usize)>, usize);
    let mut s = Sim::new(State::default(), |ui, s| {
        let rows = ["oo_xo", "oo_oo"];
        let map = SeatMap::new("Hall", &rows, &mut s.0).front("Screen").most(2);
        s.1 += usize::from(ui.add(map.kind('v', Color::BLACK)).changed);
    });
    s.click(s.rect("A1").center());
    s.click(s.rect("A3").center());
    assert_eq!(s.state.0, [(0, 0)], "one that is taken stays so");
    s.click(s.rect("B4").center());
    s.click(s.rect("A2").center());
    assert_eq!(s.state.0, [(1, 4), (0, 1)], "the first one is given back");
    assert_eq!((value(&s, "Hall").as_str(), s.state.1), ("B4, A2", 3));
    s.click(s.rect("A2").center());
    assert_eq!(s.state.0, [(1, 4)]);
    // From A2 over the aisle and the one that is taken.
    s.key(Key::Tab);
    s.key(Key::Right);
    s.key(Key::Space);
    assert_eq!(s.state.0, [(1, 4), (0, 4)]);
    // A seat that is gone is not chosen any more.
    s.state.0.push((7, 7));
    s.idle(1);
    assert_eq!(s.state.0.len(), 2);
    s.rests();
}

#[test]
fn keys_do_not_take_a_seat_that_somebody_else_took() {
    let mut s = Sim::new((false, vec![(1, 0)], 0), |ui: &mut Ui, (taken, chosen, changes)| {
        let rows = [if *taken { "xoo" } else { "ooo" }, "ooo"];
        let map = SeatMap::new("Hall", &rows, chosen).most(1);
        *changes += usize::from(ui.add(map).changed);
    });
    s.key(Key::Tab);
    s.state.0 = true;
    s.idle(3);
    s.key(Key::Space);
    s.idle(3);
    assert_eq!((&s.state.1[..], s.state.2), (&[(1, 0)][..], 0));
    s.key(Key::Right);
    s.key(Key::Space);
    assert_eq!(s.state.1, [(0, 1)], "the next one is free");
}

#[test]
fn a_part_that_is_none_is_all_of_the_picture() {
    for v in [f32::NAN, f32::INFINITY] {
        let part = Rect::from_min_max(vec2(v, 0.0), vec2(1.0, 1.0));
        assert_eq!(Crop::pixels(part, vec2(100.0, 50.0)), [0, 0, 100, 50]);
    }
}

const PROVINCES: [&str; 3] = ["Bangkok", "Chiang Mai", "Yala"];

fn districts(path: &[usize]) -> &'static [&'static str] {
    match path {
        [] => &PROVINCES,
        [0] => &["Bang Rak", "Pathum Wan"],
        [1] => &["Mae Rim"],
        [0, 1] => &["Lumphini"],
        _ => &[],
    }
}

#[test]
fn a_choice_goes_on_step_by_step() {
    #[derive(Default)]
    struct State(Vec<usize>, usize);
    let mut s = Sim::new(State::default(), |ui, s| {
        let r = Cascade::new("Area", &mut s.0).show(ui, districts);
        s.1 += usize::from(r.changed);
    });
    s.click(s.rect("Area").center());
    assert!(s.find("Mae Rim").is_none());
    s.click(s.rect("Chiang Mai").center());
    assert_eq!(s.state.0, [1]);
    s.click(s.rect("Bangkok").center());
    s.click(s.rect("Pathum Wan").center());
    s.click(s.rect("Lumphini").center());
    assert_eq!((s.state.0.as_slice(), s.state.1), (&[0, 1, 0][..], 4));
    assert!(s.find("Bangkok").is_none(), "it closes at the end");
    // Without a second step it closes at once. A path that does not exist does no harm.
    s.state.0 = vec![0, 9, 9];
    s.idle(1);
    s.click(s.rect("Area").center());
    s.click(s.rect("Yala").center());
    assert_eq!(s.state.0, [2]);
    assert!(s.find("Bangkok").is_none());
    s.rests();
}

#[test]
fn a_choice_whose_options_are_not_there_yet_opens() {
    let mut s = Sim::new(Vec::new(), |ui, path| {
        Cascade::new("Area", path).show(ui, |_| -> &[&str] { &[] });
    });
    s.click(s.rect("Area").center());
    s.rests();
    assert!(s.state.is_empty());
}

#[test]
fn conditions_are_put_together() {
    let mut s = Sim::new(FilterSet::default(), |ui, set| {
        let fields = [
            FilterField::text("Customer"),
            FilterField::number("Total"),
            FilterField::choice("State", &["Open", "Paid"]),
        ];
        ui.add(Filters::new("Orders", &fields, set));
    });
    s.click(s.rect("Add").center());
    assert_eq!(s.state.rules, [FilterRule { test: FilterTest::Contains, ..Default::default() }]);
    s.click(s.rect("Customer").center());
    s.frame([Event::Text("Lek".into())]);
    assert_eq!(s.state.rules[0].value, "Lek");
    // The first list chooses the field.
    s.click(s.rect("Filter").center());
    s.click(s.rect("State").center());
    assert_eq!((s.state.rules[0].field, s.state.rules[0].value.as_str()), (2, "Open"));
    s.click(s.rect("Add").center());
    assert!(s.find("Orders").is_some() && s.state.rules.len() == 2);
    s.click(s.rect("Remove State").center());
    assert_eq!((s.state.rules.len(), s.state.rules[0].field), (1, 0));
    // A field that is not there any more takes its condition along.
    s.state.rules[0].field = 9;
    s.idle(3);
    assert!(s.state.rules.is_empty());
    s.rests();
}

const PICTURE: Vec2 = vec2(800.0, 400.0);

/// The same one in every frame.
fn picture(ui: &mut Ui) -> ImageId {
    let id = ui.id().with("picture");
    let image = ui.ctx.try_get(id).unwrap_or_else(|| ui.ctx.new_image());
    ui.ctx.set(id, image);
    image
}

#[test]
fn a_part_of_a_picture_is_moved_and_pulled() {
    let mut s = Sim::new(rect(0.25, 0.25, 0.5, 0.5), |ui, part| {
        let image = picture(ui);
        ui.add(Crop::new("Photo", image, PICTURE, part).height(400.0));
    });
    let picture = s.rect("Photo");
    assert_eq!(picture.size(), PICTURE);
    let at = |x: f32, y: f32| picture.min + vec2(x * 800.0, y * 400.0);
    let close = |a: Rect, b: Rect| (a.min - b.min).length() + (a.max - b.max).length() < 0.02;
    s.drag(at(0.5, 0.5), at(0.6, 0.4));
    assert!(close(s.state, rect(0.35, 0.15, 0.5, 0.5)), "{:?}", s.state);
    s.drag(at(0.85, 0.65), at(0.95, 0.9));
    assert!(close(s.state, rect(0.35, 0.15, 0.6, 0.75)), "{:?}", s.state);
    s.drag(at(0.6, 0.5), at(5.0, 5.0));
    assert!(close(s.state, rect(0.4, 0.25, 0.6, 0.75)), "it stays inside: {:?}", s.state);
    s.key(Key::Tab);
    s.key(Key::Left);
    assert!((s.state.min.x - 0.39).abs() < 1e-3, "{:?}", s.state);
    // Beside the part nothing is held.
    let before = s.state;
    s.drag(at(0.05, 0.05), at(0.3, 0.3));
    assert_eq!(s.state, before);
    s.rests();
}

#[test]
fn bytes_are_chosen_and_long_files_are_fast() {
    #[derive(Default)]
    struct State(Vec<u8>, Option<usize>);
    let bytes = (0..5_000_000u32).map(|i| i as u8).collect();
    let mut s = Sim::new(State(bytes, None), |ui, s| {
        let marks = [(0..4, Color::BLACK), (4_999_999..9_000_000, Color::BLACK)];
        ui.add(HexView::new("File", &s.0).marks(&marks).chosen(&mut s.1));
    });
    let place = s.rect("File");
    assert_eq!(value(&s, "File"), "5000000");
    // Somewhere in the numbers of the second line.
    s.click(place.min + vec2(130.0, 30.0));
    let chosen = s.state.1.expect("there is a byte");
    assert!((16..64).contains(&chosen), "{chosen}");
    assert_eq!(value(&s, "File"), format!("{chosen:X}: {chosen:02X}"));
    s.state.0.clear();
    s.idle(3);
    assert_eq!(value(&s, "File"), "0");
    s.rests();
}

#[test]
fn bytes_are_chosen_with_the_keys() {
    let bytes: Vec<u8> = (0..1000u32).map(|i| i as u8).collect();
    let mut s = Sim::new((bytes, None), |ui: &mut Ui, (bytes, chosen)| {
        ui.at(ui.id(), rect(0.0, 0.0, 600.0, 200.0), |ui| {
            ui.add(HexView::new("File", bytes).height(200.0).chosen(chosen));
        });
    });
    s.key(Key::Tab);
    let mut after = |keys: &[Key]| {
        keys.iter().for_each(|k| s.key(*k));
        s.state.1
    };
    assert_eq!(after(&[Key::Down]), Some(0), "the first key begins at the start");
    let line = after(&[Key::Down]).expect("there is one");
    assert!([8, 16].contains(&line), "{line}");
    assert_eq!(after(&[Key::Right, Key::Right, Key::Up]), Some(2));
    assert_eq!(after(&[Key::Up, Key::Up]), Some(2), "it stays in the first line");
    assert_eq!(after(&[Key::Left, Key::Left, Key::Left]), Some(0));
    assert_eq!(after(&[Key::End]), Some(999));
    assert_eq!(after(&[Key::Down, Key::Right]), Some(999));
    s.idle(30);
    let is_last = |d: &Draw| matches!(&d.op, Op::Text { layout, .. } if layout.text() == "03E0");
    assert!(s.out.draws.draws.iter().any(is_last), "the last line is in sight");
    s.rests();
}

#[test]
fn a_long_sparkline_keeps_its_peaks() {
    let mut values = vec![1.0; 50_000];
    values[12_345] = 90.0;
    for bars in [false, true] {
        let mut s = Sim::new((values.clone(), bars), |ui: &mut Ui, (values, bars)| {
            let line = Sparkline::new("Load", values).size(80.0, 40.0);
            ui.add(if *bars { line.bars() } else { line });
        });
        s.idle(1);
        let place = s.rect("Load");
        let top = s.out.draws.draws.iter().map(|d| d.reach().min.y).fold(f32::MAX, f32::min);
        assert!(top < place.min.y + 4.0, "{top} is far below {}", place.min.y);
        assert!(s.out.draws.draws.len() < 400, "{}", s.out.draws.draws.len());
    }
}

#[test]
fn things_of_any_height_leave_no_holes() {
    let mut s = Sim::new(vec![], |ui, places: &mut Vec<Rect>| {
        places.clear();
        ui.spacing = 10.0;
        Masonry::new("Notes", 200.0).show(ui, 5, |ui, i| {
            let height = [100.0, 40.0, 60.0, 30.0, 20.0][i];
            places.push(ui.allocate(vec2(ui.available_width(), height)));
        });
        places.push(ui.allocate(vec2(10.0, 10.0)));
        Masonry::new("Nothing", 200.0).show(ui, 0, |_, _| {});
    });
    let p = &s.state;
    // Three columns: the fourth comes below the second, and the last below the third.
    assert_eq!(p[0].min.y, p[2].min.y);
    assert_eq!((p[3].min.x, p[3].min.y), (p[1].min.x, p[1].max.y + 10.0));
    assert_eq!((p[4].min.x, p[4].min.y), (p[2].min.x, p[2].max.y + 10.0));
    assert_eq!(p[5].min.y, p[0].max.y + 10.0, "what follows is below the highest column");
    s.view.size.x = 260.0;
    s.idle(2);
    assert!(s.state.windows(2).all(|w| w[0].max.y <= w[1].min.y), "one below the other");
    s.rests();
}

type Person = (&'static str, &'static str, Option<usize>);
const PEOPLE: [Person; 4] = [
    ("Malee", "Owner", None),
    ("Somchai", "Kitchen", Some(0)),
    ("Nok", "", Some(0)),
    ("Lek", "", Some(1)),
];

#[test]
fn people_are_chosen_and_folded() {
    let mut s = Sim::new(None, |ui, chosen| {
        ui.add(OrgChart::new("Team", &PEOPLE, chosen));
    });
    s.click(s.rect("Lek").center());
    assert_eq!(s.state, Some(3));
    let (top, below) = (s.rect("Malee"), s.rect("Lek"));
    assert!(top.max.y < below.min.y);
    s.click(s.rect("Fold Somchai").center());
    assert!(s.find("Lek").is_none());
    s.click(s.rect("Unfold Somchai").center());
    assert!(s.find("Lek").is_some());
    s.click(s.rect("Lek").center());
    assert_eq!(s.state, None, "a second click gives it back");
    s.rests();
    let mut s = Sim::new(None, |ui, chosen| {
        ui.at(ui.id(), rect(0.0, 0.0, 170.0, 400.0), |ui| {
            ui.add(OrgChart::new("Team", &PEOPLE, chosen));
        });
    });
    s.idle(60);
    let middle = s.rect("Malee").center().x;
    assert!((middle - 85.0).abs() < 1.0, "the one at the top can be seen at first: {middle}");
    s.rests();
}

#[test]
fn the_same_people_stay_folded_when_others_come() {
    let mut s = Sim::new((PEOPLE.to_vec(), None), |ui: &mut Ui, (people, chosen)| {
        ui.add(OrgChart::new("Team", people, chosen));
    });
    s.click(s.rect("Fold Somchai").center());
    let first = ("Anong", "Owner", None);
    let moved = PEOPLE.map(|(name, more, above)| (name, more, above.map(|i| i + 1)));
    s.state.0 = std::iter::once(first).chain(moved).collect();
    s.idle(30);
    assert!(s.find("Unfold Somchai").is_some() && s.find("Fold Malee").is_some());
    assert!(s.find("Lek").is_none());
}

fn figures(ui: &mut Ui, empty: bool) {
    let values = if empty { &[][..] } else { &[3.0, 5.0, f32::NAN, 2.0, -4.0, 60.0] };
    let sold = [("Rice", "June", 1200.0), ("Tea", "June", 30.0), ("Rice", "July", 5.5)];
    ui.add(BoxPlot::new("Spread").group("A", values).group("B", &[1.0, 2.0]).unit(" min"));
    ui.add(Sparkline::new("Line", values));
    ui.add(Sparkline::new("Bars", values).bars());
    ui.add(Bullet::new("Sales", 270.0, 250.0).bands(&[150.0, 225.0]).unit(" k"));
    ui.add(Bullet::new("Odd", f32::NAN, 0.0).most(-3.0));
    ui.add(Pivot::new("Sold", if empty { &[] } else { &sold }).decimals(1).shaded());
    let flows = Sankey::new("Energy").height(100.0);
    let full = |s: Sankey<'static>| s.flow("Sun", "House", 4.0).flow("House", "Car", 1.5);
    ui.add(if empty { flows } else { full(flows).unit(" kWh") });
}

#[test]
fn a_long_pivot_table_follows_its_list() {
    let sold: Vec<_> = (0..3000).map(|i| (format!("Row {i}"), "June".to_owned(), 1.0)).collect();
    let mut s = Sim::new(sold, |ui, sold: &mut Vec<(String, String, f64)>| {
        let page = Scroll::vertical().height(400.0);
        page.show(ui, |ui| _ = ui.add(Pivot::new("Sold", sold)));
    });
    assert!(s.out.draws.draws.len() < 200, "only what can be seen is drawn");
    assert_eq!(value(&s, "Row 2999"), "June 1, Total 1", "the others are still told");
    s.state[0].2 = 41.0;
    s.state[1].0 = "Row 0".into();
    s.idle(1);
    assert_eq!(value(&s, "Row 0"), "June 42, Total 42");
    assert_eq!(value(&s, "Sold"), "3,040");
    assert!(s.find("Row 1").is_none());
}

#[test]
fn figures_tell_their_numbers() {
    let mut s = Sim::new(false, |ui, empty| figures(ui, *empty));
    assert_eq!(value(&s, "Sales"), "270 k / 250 k");
    assert!(value(&s, "Spread").contains("B 1.5"), "{}", value(&s, "Spread"));
    assert_eq!(value(&s, "Rice"), "June 1,200.0, July 5.5, Total 1,205.5");
    assert_eq!(value(&s, "Total"), "June 1,230.0, July 5.5, Total 1,235.5");
    assert_eq!(value(&s, "Energy"), "Sun → House 4 kWh, House → Car 1.5 kWh");
    // The pointer everywhere, for all that shows more there.
    for y in 0..60 {
        for x in 0..8 {
            s.frame([Event::PointerMoved(vec2(50.0 + 100.0 * x as f32, 10.0 * y as f32))]);
        }
    }
    s.rests();
    s.state = true;
    s.rests();
}

#[test]
fn everything_also_fits_into_no_room_at_all() {
    #[derive(Default)]
    struct State {
        text: String,
        path: Vec<usize>,
        seats: Vec<(usize, usize)>,
        set: FilterSet,
        part: Rect,
        byte: Option<usize>,
        one: Option<usize>,
    }
    fn page(ui: &mut Ui, s: &mut State) {
        figures(ui, false);
        ui.add(QrCode::new("Code", "text"));
        ui.add(Barcode::new("Bars", "a rather long text for a small window"));
        ui.add(ScreenKeyboard::new("Keys", &mut s.text));
        ui.add(MaskField::new("Mask", "##-##", &mut s.text));
        ui.add(SeatMap::new("Seats", &["oooooooooooooooooooo"; 3], &mut s.seats));
        ui.add(Filters::new("Filters", &[FilterField::number("Total")], &mut s.set));
        Cascade::new("Area", &mut s.path).show(ui, districts);
        let image = picture(ui);
        ui.add(Crop::new("Crop", image, PICTURE, &mut s.part).ratio(1.0));
        ui.add(HexView::new("Hex", b"bytes").chosen(&mut s.byte));
        ui.add(OrgChart::new("People", &PEOPLE, &mut s.one));
        Masonry::new("Notes", f32::NAN).show(ui, 3, |ui, _| ui.space(5.0));
    }
    let set = FilterSet { any: true, rules: vec![FilterRule::default(); 2] };
    let mut s = Sim::new(State { set, ..State::default() }, page);
    for (w, h) in [(320.0, 600.0), (1.0, 1.0), (0.0, 0.0), (60.0, 5000.0), (3000.0, 2000.0)] {
        s.view.size = vec2(w, h);
        s.idle(20);
        for n in s.out.access.as_ref().expect("it is on") {
            let ok = [n.rect.min, n.rect.max].iter().all(|p| p.x.is_finite() && p.y.is_finite());
            assert!(ok, "{} at {w} by {h}", n.name);
        }
    }
    s.rests();
}

#[test]
fn a_sparkline_says_only_numbers() {
    let s = Sim::new((), |ui: &mut Ui, ()| {
        ui.add(Sparkline::new("Load", &[f32::NAN, 1.0, 5.0, 2.0, f32::NAN]));
        ui.add(Sparkline::new("Nothing", &[f32::NAN]));
    });
    assert_eq!((value(&s, "Load").as_str(), value(&s, "Nothing").as_str()), ("1.00 – 2.00", ""));
}

#[test]
fn a_part_that_is_only_held_does_not_change() {
    let start = rect(0.1, 0.13, 0.37, 0.41);
    let mut s = Sim::new((start, 0), |ui, (part, changes)| {
        let image = picture(ui);
        *changes += usize::from(ui.add(Crop::new("Photo", image, PICTURE, part)).changed);
    });
    let place = s.rect("Photo");
    for i in 0..60 {
        let p = vec2(0.14 + 0.005 * i as f32, 0.2 + 0.004 * i as f32);
        s.frame([Event::PointerMoved(place.min + vec2(p.x * place.width(), p.y * place.height()))]);
        s.frame([Event::PointerDown]);
        s.idle(3);
        s.frame([Event::PointerUp]);
    }
    assert_eq!(s.state, (start, 0));
}
