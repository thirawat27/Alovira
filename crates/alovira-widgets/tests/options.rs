//! What a program can choose about the widgets that it shows.

mod common;
mod person;

use alovira_core::access::AccessRequest;
use alovira_core::input::{Event, Key, Modifiers};
use alovira_core::paint::{Op, Paint};
use alovira_core::{Color, Corners, Icon};
use alovira_widgets::{
    Autocomplete, Avatar, Banner, Chip, Date, DatePicker, DateRangePicker, DragValue, Progress,
    RangeSlider, Rating, Slider, Spinner, Stepper, TagField, TextField, Widgets, Window,
};
use common::Sim;

impl<S> Sim<S> {
    fn write(&mut self, text: &str) {
        self.frame([Event::Text(text.into())]);
        self.idle(3);
    }

    fn shortcut(&mut self, letter: char) {
        self.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
        self.key(Key::Char(letter));
        self.frame([Event::Modifiers(Modifiers::default())]);
    }

    fn click_on(&mut self, name: &str) {
        let at = self.rect(name).center();
        self.click(at);
    }
}

// ---- Text ----

#[test]
fn a_text_gets_no_longer_than_allowed() {
    let mut s = Sim::new(String::new(), |ui, t| {
        ui.add(TextField::new("Name", t).max_length(5));
    });
    s.click_on("Name");
    s.write("กขค");
    s.frame([Event::Paste("defgh".into())]);
    s.idle(3);
    assert_eq!(s.state, "กขคde", "letters count, not bytes");
    s.write("x");
    assert_eq!(s.state, "กขคde");
    // What is chosen makes room for what replaces it.
    s.shortcut('a');
    s.write("123456");
    assert_eq!(s.state, "12345");
    let id = s.find("Name").expect("it is there").id;
    s.ctx.access_request(id, AccessRequest::SetText("abcdefg".into()));
    s.idle(3);
    assert_eq!(s.state, "abcde");
}

#[test]
fn only_some_letters_are_taken() {
    let mut s = Sim::new(String::new(), |ui, t| {
        ui.add(TextField::new("Phone", t).accept(|c| c.is_ascii_digit()));
    });
    s.click_on("Phone");
    s.write("08-1 a2");
    s.frame([Event::Paste("(3)".into())]);
    s.idle(3);
    assert_eq!(s.state, "08123");
}

#[test]
fn a_text_to_read_is_copied_but_never_changed() {
    let mut s = Sim::new("a key".to_owned(), |ui, t| {
        ui.add(TextField::new("Key", t).search().read_only());
    });
    s.click_on("Key");
    s.shortcut('a');
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.frame([Event::Key(Key::Char('x'))]);
    let copied = format!("{:?}", s.out.commands);
    assert!(copied.contains("a key"), "{copied}");
    s.frame([Event::Modifiers(Modifiers::default())]);
    for key in [Key::Backspace, Key::Delete] {
        s.key(key);
    }
    s.write("new");
    s.frame([Event::Paste("new".into())]);
    s.shortcut('z');
    assert_eq!(s.state, "a key");
    assert!(s.find("Clear text").is_none(), "nothing clears it");
}

#[test]
fn an_error_stands_below_its_field() {
    let mut s = Sim::new(String::new(), |ui, t| {
        let error = if t.is_empty() { "Enter a name" } else { "" };
        ui.add(TextField::new("Name", t).error(error));
        ui.button("After");
    });
    let (field, error) = (s.rect("Name"), s.rect("Enter a name"));
    assert!(error.min.y >= field.max.y && error.max.y <= s.rect("After").min.y);
    let low = s.rect("After").min.y;
    s.click_on("Name");
    s.write("Malee");
    s.idle(60);
    assert!(s.find("Enter a name").is_none() && s.rect("After").min.y < low);
}

#[test]
fn what_stands_beside_a_text_leaves_room_for_it() {
    let mut s = Sim::new("12".to_owned(), |ui, t| {
        ui.add(TextField::new("Price", t).prefix("฿").suffix("per month").width(200.0));
        ui.add(TextField::new("Narrow", &mut String::new()).suffix("much too long").width(60.0));
    });
    let x = |s: &Sim<String>, wanted: &str| {
        s.out.draws.draws.iter().find_map(|d| match &d.op {
            Op::Text { origin, layout, .. } if layout.text() == wanted => {
                Some((origin.x, origin.x + layout.size.x))
            }
            _ => None,
        })
    };
    let [before, text, after] =
        ["฿", "12", "per month"].map(|t| x(&s, t).unwrap_or_else(|| panic!("no {t}")));
    assert!(before.1 < text.0 && text.1 < after.0 && after.1 < s.rect("Price").max.x);
    s.click_on("Price");
    s.write("5");
    assert_eq!(s.state, "125");
}

// ---- Numbers ----

#[test]
fn sliders_know_the_keys_for_pages_and_ends() {
    let mut s = Sim::new((50, (20, 80)), |ui, s| {
        ui.add(Slider::new("One", &mut s.0, 0..=100));
        ui.add(RangeSlider::new("Two", &mut s.1, 0..=100));
    });
    s.key(Key::Tab);
    s.key(Key::PageUp);
    assert_eq!(s.state.0, 60);
    s.key(Key::PageDown);
    s.key(Key::PageDown);
    assert_eq!(s.state.0, 40);
    s.key(Key::End);
    assert_eq!(s.state.0, 100);
    s.key(Key::Home);
    assert_eq!(s.state.0, 0);
    s.key(Key::Tab);
    s.key(Key::End);
    assert_eq!(s.state.1, (80, 80), "no thumb passes the other");
}

/// Command with an arrow still moves a slider by one step. Home and End go to the ends.
#[test]
fn command_arrows_still_move_a_slider_by_one_step() {
    let mut s = Sim::new((50, (20, 80)), |ui, s| {
        ui.add(Slider::new("One", &mut s.0, 0..=100));
        ui.add(RangeSlider::new("Two", &mut s.1, 0..=100));
    });
    s.key(Key::Tab);
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::Right);
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.0, 51, "Command+Right still moves one step");
    s.key(Key::End);
    assert_eq!(s.state.0, 100, "End still goes to the end of the slider");
}

/// Command with an arrow still moves a drag value by one step.
#[test]
fn command_arrows_still_move_a_drag_value_by_one_step() {
    let mut s = Sim::new(50, |ui, n| {
        ui.add(DragValue::new("Size", n).range(0..=100));
    });
    s.key(Key::Tab);
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::Right);
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state, 51, "Command+Right still moves one step");
}

/// Command with an arrow still moves a calendar of a range by a day.
#[test]
fn command_arrows_still_move_a_date_range_by_a_day() {
    let day = Date::new(2026, 12, 28).expect("a day that exists");
    let mut s = Sim::new((day, day), |ui, days| {
        DateRangePicker::new("Stay", days).show(ui);
    });
    s.click_on("Stay");
    s.idle(60);
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::Right);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.key(Key::Enter);
    s.idle(10);
    s.key(Key::Enter);
    s.idle(60);
    assert_eq!(s.state.0, Date::new(2026, 12, 29).expect("a day that exists"));
}

/// Command with an arrow still moves a stepper by one step.
#[test]
fn command_arrows_still_move_a_stepper_by_one_step() {
    let mut s = Sim::new(10, |ui, n| {
        ui.add(Stepper::new("Minutes", n, 0..=60).step(15));
    });
    s.key(Key::Tab);
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::Right);
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state, 25, "Command+Right still moves one step");
}

/// Command with an arrow still moves a range slider by one step.
#[test]
fn command_arrows_still_move_a_range_slider_by_one_step() {
    let mut s = Sim::new((20, 80), |ui, s| {
        ui.add(RangeSlider::new("Two", s, 0..=100));
    });
    s.key(Key::Tab);
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::Right);
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state, (21, 80), "Command+Right still moves one step");
}

// ---- Options that were missing ----

#[test]
fn a_bar_of_progress_is_as_wide_as_it_is_told() {
    let s = Sim::new((), |ui, ()| {
        ui.add(Progress::new("Copy", 0.5).width(120.0).tint(Color::BLUE));
    });
    assert_eq!(s.rect("Copy").width(), 120.0);
}

#[test]
fn a_window_whose_title_changes_stays_the_same() {
    let mut s = Sim::new(0, |ui, n| {
        Window::new(format!("Part {n}")).id("part").position((100.0, 100.0)).show(ui, |ui| {
            ui.label(format!("Inside {n}"));
        });
    });
    let before = s.rect("Inside 0");
    s.drag((220.0, 118.0).into(), (320.0, 218.0).into());
    let moved = s.rect("Inside 0");
    assert!(moved.min.x > before.min.x + 50.0, "{before:?} {moved:?}");
    s.state = 1;
    s.idle(3);
    assert_eq!(s.rect("Inside 1").min, moved.min);
}

#[test]
fn a_stepper_goes_as_far_as_it_is_told() {
    let mut s = Sim::new(10, |ui, n| {
        ui.add(Stepper::new("Minutes", n, 0..=60).step(15));
    });
    s.click_on("Increase");
    assert_eq!(s.state, 25);
    let node = s.find("Minutes").expect("it is there").clone();
    assert_eq!(node.number.map(|n| n.step), Some(15.0));
    s.ctx.access_request(node.id, AccessRequest::Increment);
    s.idle(3);
    assert_eq!(s.state, 40);
    s.click_on("Increase");
    s.click_on("Increase");
    assert_eq!(s.state, 60);
    s.key(Key::Tab);
    s.key(Key::Down);
    assert_eq!(s.state, 45);
}

#[test]
fn a_rating_to_look_at_stays_as_it_is() {
    let mut s = Sim::new(3, |ui, n| {
        ui.add(Rating::new("Stars", n).read_only());
    });
    s.click_on("Stars");
    s.key(Key::Tab);
    s.key(Key::Right);
    let node = s.find("Stars").expect("it is there").clone();
    s.ctx.access_request(node.id, AccessRequest::SetNumber(5.0));
    s.idle(3);
    assert_eq!((s.state, node.number.map(|n| n.now)), (3, Some(3.0)));
    assert_eq!(s.ctx.focus(), None, "there is nothing to do with it");
    s.rests();
}

#[test]
fn a_drag_value_has_a_width_and_words_on_both_sides() {
    let s = Sim::new(5, |ui, n| {
        ui.add(DragValue::new("Price", n).prefix("฿").suffix(" each").width(150.0));
    });
    let node = s.find("Price").expect("it is there");
    assert_eq!((node.rect.width(), node.value.as_deref()), (150.0, Some("฿5 each")));
}

#[test]
fn no_more_tags_are_taken_than_allowed() {
    let mut s = Sim::new(vec!["one".to_owned()], |ui, tags| {
        ui.add(TagField::new("Add", tags).most(2).width(300.0));
    });
    s.click_on("Add");
    s.write("two,three,");
    assert_eq!(s.state, ["one", "two"]);
    assert!(s.find("Add").is_none(), "there is no room for another one");
    s.click_on("Remove one");
    assert_eq!(s.state, ["two"]);
    assert!(s.rect("Add").max.x <= s.rect("Remove two").min.x + 300.0);
}

/// Whether something is filled with this color.
fn is_filled<S>(s: &Sim<S>, color: Color) -> bool {
    let is = |op: &Op| matches!(op, Op::Fill { paint: Paint::Solid(c), .. } if *c == color);
    s.out.draws.draws.iter().any(|d| is(&d.op))
}

#[test]
fn colors_and_shapes_are_the_ones_of_the_program() {
    const OWN: [Color; 3] = [Color::hex(0x123456), Color::hex(0x654321), Color::hex(0xABCDEF)];
    let day = Date::new(2026, 12, 23).expect("a day that exists");
    let state = ((20, 60), day, (day, day), String::new());
    let mut s = Sim::new(state, |ui, (range, day, days, text)| {
        ui.add(RangeSlider::new("Range", range, 0..=100).track(OWN[0]).scale(1.5));
        ui.add(Chip::new("Chip").selected(true).tint(OWN[1]));
        ui.add(Avatar::new("Ada").tint(OWN[2]).corners(9.0));
        ui.add(Autocomplete::new("Town", text, &["Trang"]).icon(Icon::Pin));
        Banner::info("News").icon(Icon::Star).show(ui);
        ui.add(Spinner::new().diameter(60.0).tint(Color::RED));
        DatePicker::new("Day", day).width(260.0).show(ui);
        DateRangePicker::new("Days", days).width(270.0).show(ui);
    });
    s.idle(60);
    for color in OWN {
        assert!(is_filled(&s, color), "{color:?}");
    }
    let ops = || s.out.draws.draws.iter().map(|d| &d.op);
    for icon in [Icon::Pin, Icon::Star] {
        assert!(ops().any(|o| matches!(o, Op::Icon { icon: i, .. } if *i == icon)), "{icon:?}");
    }
    let round =
        |o: &Op| matches!(o, Op::Fill { outline, .. } if outline.corners == Corners::Smooth(9.0));
    assert!(ops().any(round), "the avatar is no circle");
    assert_eq!([s.rect("Day").width(), s.rect("Days").width()], [260.0, 270.0]);
    assert!(ops().any(|o| matches!(o, Op::Line { color, .. } if color.r == 1.0)), "the spinner");
}

#[test]
fn a_wide_date_field_opens_a_calendar_of_the_usual_size() {
    let day = Date::new(2027, 3, 1).unwrap();
    let mut s = Sim::new((day, day), |ui, days| {
        DateRangePicker::new("Days", days).width(560.0).show(ui);
    });
    s.idle(2);
    let field = s.rect("Days");
    s.click_on("Days");
    s.idle(120);
    // The first of March 2027 is a Monday, and stands in the first column.
    let first = s.rect("1 March 2027");
    assert!(first.min.x < field.min.x + 40.0, "{first:?} in {field:?}");
}

#[test]
fn a_stepper_leaves_a_number_alone_until_it_is_used() {
    let mut s = Sim::new(1.3_f64, |ui, n| {
        _ = ui.stepper("Weight", n, 0.0..=9.0);
    });
    s.idle(3);
    assert_eq!(s.state, 1.3);
    s.click_on("Increase");
    assert_eq!(s.state, 2.3);
}
