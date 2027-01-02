//! Boards, plans, lists, pickers, players and editors, used by a person.

mod common;
mod person;

use alovira_core::access::AccessRequest;
use alovira_core::context::Repaint;
use alovira_core::input::{Event, Key, Modifiers};
use alovira_core::paint::Op;
use alovira_core::{Color, Icon, Id, ImageId, Rect, Ui, Vec2, rect, vec2};
use alovira_widgets::{
    Board, Checklist, CurveEditor, Date, DiffView, FontPicker, Funnel, Gallery, Gantt,
    GradientEditor, IconPicker, LogLevel, LogView, Marquee, NavFrame, NavStyle, NumberPad,
    PlayerBar, PlayerEvent, Poll, Radar, Rings, RollingNumber, Scroll, Shortcut, ShortcutField,
    SpeedDial, StrengthMeter, Treemap, Widgets,
};
use common::Sim;

const PAGE: Rect = rect(50.0, 40.0, 500.0, 520.0);

fn on_page(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    ui.at(Id::new("page"), PAGE, content);
}

fn day(year: i32, month: u8, day: u8) -> Date {
    Date::new(year, month, day).expect("a day")
}

impl<S> Sim<S> {
    fn click_on(&mut self, name: &str) {
        self.click(self.rect(name).center());
        self.idle(60);
    }

    fn says(&self, name: &str) -> &str {
        let node = self.find(name).unwrap_or_else(|| panic!("no {name:?}"));
        node.value.as_deref().unwrap_or_default()
    }

    fn draws(&self, text: &str) -> bool {
        let mut draws = self.out.draws.draws.iter();
        draws.any(|d| matches!(&d.op, Op::Text { layout, .. } if layout.text() == text))
    }

    fn focus(&mut self, name: &str) {
        let id = self.find(name).unwrap_or_else(|| panic!("no {name:?}")).id;
        self.ctx.access_request(id, AccessRequest::Focus);
        self.frame([]);
        self.idle(2);
    }
}

// ---- Figures ----

#[test]
fn figures_say_their_numbers() {
    let mut s = Sim::new((), |ui, ()| {
        on_page(ui, |ui| {
            ui.add(
                Rings::new("Today").ring("Steps", 0.7).ring("Water", 4.0).ring("Rest", f32::NAN),
            );
            let radar = Radar::new("Boats", &["Speed", "Room", "Price"], 10.0);
            ui.add(radar.series("Canoe", &[5.0, 9.0, 4.0]).series("Kayak", &[9.0]).height(160.0));
            ui.add(Funnel::new("Sales").step("Looked", 200).step("Asked", 50).step("Bought", 0));
        });
    });
    assert_eq!(s.says("Today"), "Steps 70%, Water 100%, Rest 0%");
    assert_eq!(s.says("Boats"), "Canoe: Speed 5, Room 9, Price 4; Kayak: Speed 9");
    assert_eq!(s.says("Sales"), "Looked 200, Asked 50, Bought 0");
    assert!(s.draws("25%") && s.draws("Canoe"), "of all that looked");
    s.rests();
}

#[test]
fn figures_without_anything_do_no_harm() {
    let mut s = Sim::new((), |ui, ()| {
        on_page(ui, |ui| {
            ui.add(Rings::new("Rings"));
            ui.add(Radar::<&str>::new("Radar", &[], 0.0).series("None", &[]).height(80.0));
            ui.add(Radar::new("One", &["Alone"], f32::NAN).series("None", &[1.0]).height(80.0));
            ui.add(Funnel::new("Funnel"));
            ui.add(Funnel::new("Zero").step("None", 0));
            Treemap::new("Map").part("None", 0.0).part("Broken", f32::NAN).height(40.0).show(ui);
            assert_eq!(Gantt::new("Plan").show(ui), None);
        });
    });
    assert!(s.find("Broken").is_none() && s.find("Plan").is_some());
    s.rests();
}

#[test]
fn a_part_of_a_map_is_clicked() {
    let mut s = Sim::new(None, |ui, clicked: &mut Option<usize>| {
        on_page(ui, |ui| {
            let map = Treemap::new("Disk").part("Mail", 1.0).part("Films", 6.0).part("Photos", 3.0);
            *clicked = map.show(ui).or(*clicked);
        });
    });
    let area = |s: &Sim<_>, n: &str| s.rect(n).width() * s.rect(n).height();
    assert!(area(&s, "Films") > area(&s, "Photos") && area(&s, "Photos") > area(&s, "Mail"));
    assert_eq!(s.says("Films"), "60%");
    s.click_on("Photos");
    assert_eq!(s.state, Some(2), "it is told by its place in the program");
    s.rests();
}

// ---- Text that moves ----

#[test]
fn a_number_rolls_to_its_new_value() {
    let mut s = Sim::new(1099, |ui, n| {
        on_page(ui, |ui| _ = ui.add(RollingNumber::new("Tin", *n).decimals(2).prefix("฿")));
    });
    assert_eq!(s.says("Tin"), "฿10.99");
    let before = s.rect("Tin");
    s.state = 1100;
    s.frame([]);
    s.idle(3);
    assert_eq!(s.out.repaint, Repaint::Now, "it is on its way");
    assert_eq!(s.says("Tin"), "฿11.00", "a screen reader does not wait");
    s.rests();
    assert_eq!(s.rect("Tin"), before, "the digits are all as wide");
}

#[test]
fn long_text_goes_past_until_the_pointer_is_on_it() {
    let news = "The pier is closed on Monday, the café opens at ten, and the boats go at noon.";
    let mut s = Sim::new(news.repeat(2), |ui, text| {
        on_page(ui, |ui| {
            ui.add(Marquee::new(text.as_str()));
            ui.add(Marquee::new("Short"));
        });
    });
    s.idle(10);
    assert_eq!(s.out.repaint, Repaint::Now);
    let on_it = s.rect(&news.repeat(2)).center();
    s.frame([Event::PointerMoved(on_it)]);
    s.idle(60);
    assert_ne!(s.out.repaint, Repaint::Now, "it waits while it is read");
    s.frame([Event::PointerLeft]);
    s.state = "Now it fits".into();
    s.idle(60);
    s.rests();
}

#[test]
fn long_text_that_is_out_of_sight_rests() {
    let mut s = Sim::new(600.0, |ui, y| {
        // As in a page that scrolls.
        ui.clipped(rect(0.0, 0.0, 400.0, 500.0), |ui| {
            ui.at(Id::new("far"), rect(0.0, *y, 200.0, 40.0), |ui| {
                ui.add(Marquee::new("The pier is closed on Monday, and the café opens at ten."));
            });
        });
    });
    s.rests();
    s.state = 20.0;
    s.idle(3);
    assert_eq!(s.out.repaint, Repaint::Now);
}

// ---- Entries ----

#[test]
fn an_amount_is_entered_with_large_keys() {
    let mut s = Sim::new(String::new(), |ui, text| {
        on_page(ui, |ui| _ = ui.add(NumberPad::new("Amount", text).decimals(2).max_length(6)));
    });
    for key in [".", "5", ".", "7", "3"] {
        s.click_on(key);
    }
    assert_eq!(s.state, "0.57", "one point, and two digits behind it");
    s.click_on("Remove");
    assert_eq!(s.state, "0.5");
    for _ in 0..5 {
        s.click_on("Remove");
    }
    assert_eq!(s.state, "");
    s.rests();
}

#[test]
fn a_shortcut_is_taken_by_the_field_and_works() {
    type State = (Option<Shortcut>, u32);
    let mut s = Sim::new((None, 0), |ui, (keys, pressed): &mut State| {
        on_page(ui, |ui| {
            *pressed += u32::from(keys.is_some_and(|k| k.is_pressed(ui)));
            ui.add(ShortcutField::new("Search", keys));
        });
    });
    let command = Modifiers { command: true, ..Modifiers::default() };
    assert_eq!(s.says("Search"), "No shortcut");
    s.click_on("Search");
    assert_eq!(s.says("Search"), "Press the keys");
    s.key(Key::Char('k'));
    assert_eq!(s.state.0, None, "a letter alone is for writing");
    s.frame([Event::Modifiers(command)]);
    s.key(Key::Char('k'));
    assert_eq!(s.state, (Some(Shortcut::new(command, Key::Char('k'))), 0), "it is only set");
    s.key(Key::Char('k'));
    assert_eq!(s.state.1, 1);
    // On Windows and Linux the system tells of Control as well. On macOS it is a key of its own.
    let worked = if cfg!(target_os = "macos") { 1 } else { 2 };
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..command })]);
    s.key(Key::Char('k'));
    assert_eq!(s.state.1, worked);
    s.frame([Event::Modifiers(Modifiers { shift: true, ..command })]);
    s.key(Key::Char('k'));
    assert_eq!(s.state.1, worked, "other keys are held");
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.click_on("Search");
    s.key(Key::Escape);
    assert!(s.state.0.is_some(), "Escape changes nothing");
    s.click_on("Search");
    s.key(Key::Backspace);
    assert_eq!(s.state.0, None);
    s.rests();
}

#[test]
fn a_meter_says_how_strong_a_password_is() {
    let mut s = Sim::new("".to_owned(), |ui, password| {
        on_page(ui, |ui| _ = ui.add(StrengthMeter::new("Strength", password)));
    });
    assert_eq!(s.says("Strength"), "");
    s.state = "kitten".into();
    s.idle(60);
    assert_eq!(s.says("Strength"), "Weak");
    s.state = "a boat, two oars & 7 fish".into();
    s.idle(60);
    assert_eq!(s.says("Strength"), "Strong");
    s.rests();
}

// ---- Pickers ----

#[test]
fn a_font_is_chosen_and_taken_back() {
    let mut s = Sim::new(Some("Not there".to_owned()), |ui, font| {
        on_page(ui, |ui| _ = ui.add(FontPicker::new("Font", font)));
    });
    assert_eq!(s.says("Font"), "Usual font", "it looks like that one");
    assert_eq!(s.state.as_deref(), Some("Not there"), "nobody chose another one");
    let family = s.ctx.text.families().into_iter().next().expect("a font");
    s.click_on("Font");
    s.click_on(&family);
    assert_eq!(s.state.as_ref(), Some(&family));
    s.click_on("Font");
    s.click_on("Usual font");
    assert_eq!(s.state, None);
    s.rests();
}

#[test]
fn an_icon_is_found_by_its_name() {
    const ICONS: &[(&str, Icon)] =
        &[("HOME", Icon::Home), ("MAIL", Icon::Mail), ("STAR", Icon::Star)];
    let mut s = Sim::new(Icon::Home, |ui, icon| {
        on_page(ui, |ui| _ = ui.add(IconPicker::new("Sign", icon, ICONS)));
    });
    s.click_on("Sign");
    s.click_on("Search");
    s.frame([Event::Text("mai".into())]);
    s.idle(60);
    assert!(s.find(Icon::Star.label()).is_none(), "it does not fit");
    s.click_on(Icon::Mail.label());
    assert_eq!(s.state, Icon::Mail);
    assert!(s.find("Search").is_none(), "it is closed");
    s.rests();
}

// ---- Work ----

type Lists = [Vec<&'static str>; 3];

fn board(ui: &mut Ui, lists: &mut Lists) {
    on_page(ui, |ui| {
        let board = Board::new("Work", &["To do", "Doing", "Done"]).column_width(120.0);
        board.show(ui, lists, |ui, card| _ = ui.label(*card));
    });
}

#[test]
fn cards_are_dragged_between_columns() {
    let mut s = Sim::new([vec!["Roof", "Door"], vec!["Paint"], vec![]], board);
    assert_eq!(s.says("To do"), "2");
    let (roof, done) = (s.rect("Roof").center(), s.rect("Done").center());
    s.drag(roof, done);
    s.idle(90);
    assert_eq!(s.state, [vec!["Door"], vec!["Paint"], vec!["Roof"]]);
    // Above the one that is there.
    let above = s.rect("Paint").min + vec2(20.0, -4.0);
    s.drag(s.rect("Door").center(), above);
    s.idle(90);
    assert_eq!(s.state, [vec![], vec!["Door", "Paint"], vec!["Roof"]]);
    s.drag(s.rect("Door").center(), vec2(300.0, 555.0));
    s.idle(90);
    assert_eq!(s.state[1], ["Door", "Paint"], "beside the board nothing happens");
    s.rests();
}

#[test]
fn the_card_that_is_dragged_stays_the_same_when_others_come() {
    let mut s = Sim::new([vec!["Roof", "Door"], vec!["Paint"], vec![]], board);
    s.pull(s.rect("Door").center(), s.rect("Done").center());
    s.state[0].insert(0, "Garden");
    s.idle(5);
    s.frame([Event::PointerUp]);
    s.idle(90);
    assert_eq!(s.state, [vec!["Garden", "Roof"], vec!["Paint"], vec!["Door"]]);
    // One that is gone is not moved, and nor is another one.
    s.pull(s.rect("Roof").center(), s.rect("Done").center());
    s.state[0].remove(1);
    s.idle(5);
    s.frame([Event::PointerUp]);
    s.idle(90);
    assert_eq!(s.state, [vec!["Garden"], vec!["Paint"], vec!["Door"]]);
}

#[test]
fn cards_are_moved_with_the_keys() {
    let mut s = Sim::new([vec!["Roof", "Door"], vec!["Paint"], vec![]], board);
    s.key(Key::Tab);
    s.key(Key::Down);
    assert_eq!(s.state[0], ["Door", "Roof"]);
    s.key(Key::Right);
    s.key(Key::Right);
    assert_eq!(s.state, [vec!["Door"], vec!["Paint"], vec!["Roof"]], "the focus goes along");
    s.key(Key::Right);
    assert_eq!(s.state[2], ["Roof"], "there is no column more");
    s.rests();
}

#[test]
fn a_plan_shows_its_tasks_along_the_days() {
    let mut s = Sim::new(None, |ui, clicked: &mut Option<usize>| {
        on_page(ui, |ui| {
            let plan = Gantt::new("House").today(day(2026, 5, 13));
            let plan = plan.task("Roof", day(2026, 5, 11), day(2026, 5, 14)).progress(0.5);
            // The days are the wrong way round.
            let plan = plan.task("Paint", day(2026, 5, 20), day(2026, 5, 15)).progress(f32::NAN);
            *clicked = plan.show(ui).or(*clicked);
        });
    });
    let (roof, paint) = (s.rect("Roof"), s.rect("Paint"));
    assert!((roof.max.x - paint.min.x).abs() < 0.5, "one begins on the day after the other");
    assert!((1.5 * roof.width() - paint.width()).abs() < 0.5, "six days after four");
    assert_eq!(s.says("Roof"), "11 May 2026 – 14 May 2026, 50%");
    assert!(s.draws("11 May") && s.draws("18 May"), "weeks begin on Monday");
    s.click_on("Paint");
    assert_eq!(s.state, Some(1));
    s.rests();
}

#[test]
fn a_task_after_the_end_of_a_long_plan_leaves_nothing_to_click() {
    let s = Sim::new((), |ui, ()| {
        on_page(ui, |ui| {
            let plan = Gantt::new("House").task("Roof", day(2026, 5, 11), day(2026, 5, 14));
            plan.task("Garden", day(2046, 5, 1), day(2046, 5, 9)).show(ui);
        });
    });
    assert!(s.find("Roof").is_some() && s.find("Garden").is_none());
    assert!(s.draws("Garden"), "its name is there");
}

#[test]
fn a_plan_of_all_days_there_are_ends_somewhere() {
    let mut s = Sim::new((), |ui, ()| {
        on_page(ui, |ui| _ = Gantt::new("Ever").task("All", Date::MIN, Date::MAX).show(ui));
    });
    assert!(s.rect("All").width() < 100_000.0);
    s.rests();
}

// ---- Lists ----

#[test]
fn a_list_is_ticked_off_and_grows() {
    let list = vec![("Rope".to_owned(), false), ("Vest".to_owned(), true)];
    let mut s = Sim::new((list, 0), |ui, (list, changes)| {
        on_page(ui, |ui| {
            *changes += usize::from(Checklist::new("Packing", list).show(ui).changed);
        });
    });
    assert!(s.draws("1/2"));
    s.click_on("Rope");
    assert!(s.state.0[0].1 && s.draws("2/2"));
    s.click_on("Add");
    s.frame([Event::Text("  Lamp ".into())]);
    s.key(Key::Enter);
    assert_eq!(s.state.0[2], ("Lamp".to_owned(), false));
    s.key(Key::Enter);
    assert_eq!(s.state.0.len(), 3, "nothing was written");
    s.click_on("Remove Vest");
    let names: Vec<&str> = s.state.0.iter().map(|i| i.0.as_str()).collect();
    assert_eq!((names, s.state.1), (vec!["Rope", "Lamp"], 3));
    s.frame([Event::PointerLeft]);
    s.ctx.set_focus(None);
    s.rests();
}

#[test]
fn a_vote_shows_the_shares_and_can_be_taken_back() {
    let mut s = Sim::new(None, |ui, mine| {
        on_page(ui, |ui| _ = ui.add(Poll::new("Where?", mine).answer("Pier", 2).answer("Café", 1)));
    });
    assert_eq!(s.says("Pier"), "", "that would lead the vote");
    s.click_on("Café");
    assert_eq!((s.state, s.says("Pier"), s.says("Café")), (Some(1), "50%", "50%"));
    s.click_on("Pier");
    assert_eq!((s.state, s.says("Pier")), (Some(0), "75%"));
    s.click_on("Pier");
    assert_eq!((s.state, s.says("Pier")), (None, ""));
    s.rests();
}

#[test]
fn a_log_stays_at_its_end_and_leaves_out_what_is_unimportant() {
    type Log = (Vec<(LogLevel, String)>, LogLevel);
    let line = |i: usize| {
        let level = if i.is_multiple_of(100) { LogLevel::Error } else { LogLevel::Debug };
        (level, format!("line {i}\nmore of it"))
    };
    let lines: Vec<_> = (0..20_000).map(line).collect();
    let mut s = Sim::new((lines, LogLevel::Debug), |ui, (lines, least): &mut Log| {
        on_page(ui, |ui| _ = LogView::new("Server", lines).least(*least).show(ui));
    });
    s.idle(5);
    assert!(s.draws("line 19999") && !s.draws("line 0"));
    assert!(s.out.draws.draws.len() < 200, "only what can be seen is drawn");
    s.state.0.push((LogLevel::Info, "new".into()));
    s.idle(5);
    assert!(s.draws("new"));
    s.state.1 = LogLevel::Warning;
    s.idle(5);
    assert!(s.draws("line 19900") && !s.draws("new"));
    assert_eq!(s.says("Server"), "200");
    s.rests();
    s.frame([Event::PointerMoved(vec2(200.0, 150.0)), Event::Scroll(vec2(0.0, 1e6))]);
    s.idle(120);
    assert!(s.draws("line 0") && s.draws("line 100") && !s.draws("line 1"));
    s.state.0[1].0 = LogLevel::Error;
    s.idle(2);
    assert!(s.draws("line 1"), "a line may change at any time");
    assert_eq!(s.says("Server"), "201");
}

// ---- Over the page ----

#[test]
fn a_dial_opens_and_gives_what_was_chosen() {
    let mut s = Sim::new(Vec::new(), |ui, clicked: &mut Vec<usize>| {
        let dial = SpeedDial::new("New", Icon::Plus).action(Icon::Mail, "Letter");
        clicked.extend(dial.action(Icon::Folder, "Folder").show(ui));
    });
    assert!(s.find("Letter").is_none());
    s.click_on("New");
    assert!(s.rect("Folder").max.y < s.rect("Letter").min.y, "the first one is closest");
    s.click_on("Folder");
    assert_eq!(s.state, [1]);
    assert!(s.find("Letter").is_none(), "it closes");
    s.click_on("New");
    s.click(vec2(20.0, 20.0));
    s.idle(60);
    assert!(s.find("Letter").is_none(), "so it does with a click elsewhere");
    s.click_on("New");
    s.key(Key::Escape);
    assert!(s.find("Letter").is_none() && s.state.len() == 1);
    s.rests();
}

#[test]
fn a_picture_is_shown_large_and_the_keys_go_on() {
    let mut s = Sim::new(None, |ui, large: &mut Option<ImageId>| {
        let images =
            *ui.ctx.get::<Option<[ImageId; 2]>>(Id::new("images")).get_or_insert_with(|| {
                let mut add = |v| ui.ctx.add_image(2, 1, vec![v; 8]).expect("a picture");
                let new = [add(9), add(200)];
                ui.ctx.set(Id::new("images"), Some(new));
                new
            });
        *large = Some(images[0]);
        let size = vec2(200.0, 100.0);
        let pictures = [(images[0], size, "Boat"), (images[1], size, "Pier")];
        on_page(ui, |ui| _ = Gallery::new("Trip", &pictures).show(ui));
    });
    let (boat, pier) = (s.rect("Boat"), s.rect("Pier"));
    assert_eq!((boat.width(), boat.min.y), (boat.height(), pier.min.y));
    s.click_on("Boat");
    assert!(s.draws("Boat  1/2"));
    s.key(Key::Right);
    assert!(s.draws("Pier  2/2"));
    s.click_on("Next");
    assert!(s.draws("Boat  1/2"), "after the last one comes the first one");
    s.key(Key::Escape);
    assert!(!s.draws("Boat  1/2"));
    s.click_on("Pier");
    s.click(vec2(300.0, 8.0));
    s.idle(60);
    assert!(!s.draws("Pier  2/2"), "a click beside it closes it");
    s.rests();
}

#[test]
fn a_player_tells_what_the_user_wants() {
    type State = (bool, f32, Vec<PlayerEvent>);
    let page = |ui: &mut Ui, (playing, at, events): &mut State| {
        on_page(ui, |ui| {
            let bar = PlayerBar::new("Slow boat", playing, at, 200.0).by("The Oars");
            events.extend(bar.skips(false, true).show(ui));
        });
    };
    let mut s = Sim::new((false, 50.0, Vec::new()), page);
    assert_eq!(s.says("Slow boat"), "0:50 / 3:20");
    s.click_on("Play");
    assert!(s.state.0 && s.find("Pause").is_some());
    s.focus("Pause");
    s.key(Key::Enter);
    s.key(Key::Enter);
    assert!(s.state.0, "the focus stays on the button");
    s.click_on("Previous");
    s.click_on("Next");
    let track = s.rect("Slow boat");
    s.click(vec2(track.min.x + 0.75 * track.width(), track.center().y));
    s.idle(60);
    assert!((s.state.1 - 150.0).abs() < 1.0, "{}", s.state.1);
    s.focus("Slow boat");
    s.key(Key::Left);
    assert!((s.state.1 - 145.0).abs() < 1.0, "five seconds back");
    use PlayerEvent::{Next, Sought, Toggled};
    assert_eq!(
        s.state.2,
        [Toggled, Toggled, Toggled, Next, Sought, Sought],
        "there is no previous one"
    );
    s.state.1 = f32::NAN;
    s.idle(5);
    assert_eq!(s.says("Slow boat"), "0:00 / 3:20");
    s.rests();
}

// ---- Editors ----

#[test]
fn a_curve_is_changed_by_its_handles() {
    let mut s = Sim::new([0.25, 0.1, 0.25, 1.0], |ui, curve| {
        on_page(ui, |ui| _ = ui.add(CurveEditor::new("Motion", curve)));
    });
    let first = s.rect("Motion 1").center();
    s.drag(first, first + vec2(4000.0, 4000.0));
    s.idle(30);
    assert_eq!(s.state, [1.0, -0.5, 0.25, 1.0], "it stays in the field");
    s.focus("Motion 2");
    s.key(Key::Right);
    s.key(Key::Down);
    assert!((s.state[2] - 0.27).abs() < 1e-4 && (s.state[3] - 0.98).abs() < 1e-4);
    s.rests();
}

#[test]
fn colors_are_added_moved_and_taken_away() {
    let stops = vec![(0.0, Color::BLACK), (1.0, Color::WHITE)];
    let mut s = Sim::new(stops, |ui, stops| {
        on_page(ui, |ui| _ = ui.add(GradientEditor::new("Sky", stops)));
    });
    let (first, last) = (s.rect("Sky 1").center(), s.rect("Sky 2").center());
    s.click(vec2(0.5 * (first.x + last.x), first.y - 30.0));
    s.idle(60);
    assert_eq!(s.state.len(), 3);
    let (at, color) = s.state[2];
    assert!((at - 0.5).abs() < 0.01 && (color.r - 0.5).abs() < 0.02, "it changes nothing yet");
    s.focus("Sky 3");
    s.key(Key::Right);
    assert!((s.state[2].0 - 0.51).abs() < 0.01);
    s.drag(s.rect("Sky 3").center(), last + vec2(500.0, 0.0));
    s.idle(30);
    assert_eq!(s.state[2].0, 1.0);
    s.focus("Sky 3");
    s.key(Key::Delete);
    assert_eq!(s.state.len(), 2);
    s.focus("Sky 1");
    s.key(Key::Delete);
    assert_eq!(s.state.len(), 2, "two have to stay");
    s.rests();
}

#[test]
fn two_texts_are_compared() {
    let mut s = Sim::new(("a\nb\nc\nd\ne", "a\nb\nX\nd\ne"), |ui, (before, after)| {
        on_page(ui, |ui| _ = ui.add(DiffView::new(*before, *after).title("list").around(1)));
    });
    assert_eq!(s.says("list"), "+1 -1");
    assert!(s.draws("c") && s.draws("X") && s.draws("b") && !s.draws("a"));
    s.state.1 = "a\nb\nc\nd\ne";
    s.idle(5);
    assert_eq!(s.says("list"), "+0 -0");
    s.rests();
}

#[test]
fn a_long_comparison_only_draws_what_is_seen() {
    let text: String = (0..30_000).map(|i| format!("line {i}\n")).collect();
    let after = text.replace("line 7\n", "line seven, which is the longest of all of them\n");
    let s = Sim::new((text, after), |ui, (before, after)| {
        on_page(ui, |ui| {
            Scroll::vertical().height(400.0).show(ui, |ui| {
                ui.add(DiffView::new(before.as_str(), after.as_str()));
            });
        });
    });
    assert!(s.draws("line seven, which is the longest of all of them") && s.draws("line 7"));
    assert!(!s.draws("line 20000") && s.out.draws.draws.len() < 400, "{}", s.out.draws.draws.len());
}

// ---- The frame around pages ----

type Pages = (usize, Option<NavStyle>, usize);

fn pages(ui: &mut Ui, (open, style, changes): &mut Pages) {
    let ways = [(Icon::Home, "Home"), (Icon::Mail, "Letters")];
    let mut frame = NavFrame::new(open, &ways);
    if let Some(style) = *style {
        frame = frame.style(style);
    }
    let r = frame.show(ui, |ui, page| {
        ui.label(format!("Page {page}"));
        let id = ui.name("kept");
        let before: u32 = ui.ctx.get(id);
        ui.ctx.set(id, before.max(1));
        if ui.button("Count").clicked {
            ui.ctx.set(id, before + 1);
        }
        ui.label(format!("Kept {}", before.max(1)));
    });
    *changes += usize::from(r.changed);
}

#[test]
fn every_frame_leads_to_the_pages() {
    for style in [NavStyle::List, NavStyle::Rail, NavStyle::Bar] {
        let mut s = Sim::new((0, Some(style), 0), pages);
        assert!(s.draws("Page 0"), "{style:?}");
        let way = s.rect("Letters");
        let page = s.rect("Count");
        assert!(!way.intersects(page), "{style:?}");
        s.click_on("Letters");
        assert!(s.draws("Page 1"), "{style:?}");
        assert_eq!((s.state.0, s.state.2), (1, 1), "{style:?}");
        s.rests();
    }
}

#[test]
fn a_page_remembers_what_it_has_when_the_frame_changes() {
    let mut s = Sim::new((0, Some(NavStyle::List), 0), pages);
    s.click_on("Count");
    assert!(s.draws("Kept 2"));
    s.state.1 = Some(NavStyle::Bar);
    s.idle(30);
    assert!(s.draws("Kept 2"), "it is the same page");
    s.click_on("Letters");
    assert!(s.draws("Kept 1"), "another one has its own memory");
    // Without a style it follows the width.
    s.state.1 = None;
    s.view.size.x = 1200.0;
    s.idle(30);
    let wide = s.rect("Home").width();
    s.view.size.x = 700.0;
    s.idle(30);
    let medium = s.rect("Home").width();
    s.view.size.x = 400.0;
    s.idle(30);
    assert!(wide > 150.0 && medium < 60.0, "{wide} {medium}");
    assert!(s.rect("Home").min.y > s.rect("Count").max.y, "the bar is below");
    s.rests();
}

/// Makes sure that nothing here needs more than a very small window.
#[test]
fn everything_fits_into_a_tiny_window() {
    let mut s = Sim::new(Vec2::splat(30.0), |ui, size| {
        ui.at(Id::new("page"), Rect::from_min_size(Vec2::ZERO, *size), |ui| {
            ui.add(Rings::new("Rings").ring("One", 0.5));
            ui.add(Radar::new("Radar", &["A", "B", "C"], 1.0).series("S", &[1.0, 0.5, 0.2]));
            ui.add(Funnel::new("Funnel").step("One", 5).step("Two", 2));
            Treemap::new("Map").part("One", 2.0).part("Two", 1.0).show(ui);
            let today = day(2026, 5, 1);
            Gantt::new("Plan").task("One", today, today).show(ui);
            let mut lists = [vec![1, 2], vec![3]];
            Board::new("Board", &["A", "B"])
                .show(ui, &mut lists, |ui, n| _ = ui.label(n.to_string()));
            let (mut playing, mut at) = (false, 1.0);
            PlayerBar::new("Song", &mut playing, &mut at, 9.0).skips(true, true).show(ui);
            ui.add(DiffView::new("a", "b").title("d"));
            ui.add(NumberPad::new("Pad", &mut String::new()));
            ui.add(CurveEditor::new("Curve", &mut [0.0, 0.0, 1.0, 1.0]));
            ui.add(GradientEditor::new("G", &mut vec![(0.0, Color::RED), (1.0, Color::BLUE)]));
        });
    });
    for size in [0.0, 1.0, 90.0, 300.0] {
        s.state = Vec2::splat(size);
        s.idle(90);
        s.rests();
    }
}

#[test]
fn a_player_has_no_room_for_its_knob() {
    let mut s = Sim::new((), |ui, ()| {
        ui.at(Id::new("at"), rect(11.0 / 3.0, 20.0, 28.0 / 3.0, 80.0), |ui| {
            PlayerBar::new("Song", &mut false, &mut 0.0, 60.0).show(ui);
        });
    });
    s.view.pixels_per_point = 3.0;
    s.idle(2);
}

#[test]
fn the_focus_goes_back_to_the_button_whose_icon_was_chosen() {
    const ICONS: &[(&str, Icon)] = &[("HOME", Icon::Home), ("MAIL", Icon::Mail)];
    let mut s = Sim::new(Icon::Home, |ui, icon| {
        on_page(ui, |ui| _ = ui.add(IconPicker::new("Sign", icon, ICONS)));
    });
    s.key(Key::Tab);
    s.key(Key::Enter);
    let mail = s.find(Icon::Mail.label()).unwrap().id;
    s.ctx.set_focus(Some(mail));
    s.idle(2);
    s.key(Key::Enter);
    assert_eq!(s.state, Icon::Mail);
    assert!(s.ctx.focus().is_some());
    assert_eq!(s.ctx.focus(), s.find("Sign").map(|n| n.id));
}
