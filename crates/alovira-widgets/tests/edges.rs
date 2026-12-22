//! What happens at the edges: keys while a dialog is open, presses that are taken away, things that
//! open again before they are gone, and numbers that make no sense.

mod common;
mod person;

use alovira_core::access::AccessRequest;
use alovira_core::context::Repaint;
use alovira_core::input::{Event, Key};
use alovira_core::{Icon, Id, Rect, rect, vec2};
use alovira_widgets::{
    Bubble, Column, ComboBox, CommandPalette, DataGrid, Date, DatePicker, DateRangePicker, Dock,
    DockArea, DragValue, GridCell, GridEvent, Island, PaletteItem, RangeSlider, ResponseExt,
    Scroll, Slider, Sort, Split, Stage, TextField, Toggle, Widgets, Window,
};
use common::Sim;

#[derive(Default)]
struct Page {
    open: bool,
    clicks: u32,
    text: String,
    on: bool,
    index: usize,
    rect: Rect,
}

impl<S> Sim<S> {
    fn click_on(&mut self, name: &str) {
        let at = self.rect(name).center();
        self.click(at);
    }
}

// ---- The keyboard and what covers the page ----

#[test]
fn keys_do_not_reach_the_page_below_a_dialog() {
    let mut s = Sim::new(Page::default(), |ui, s| {
        if ui.button("Delete").clicked {
            s.clicks += 1;
            s.open = true;
        }
        ui.add(TextField::new("Name", &mut s.text));
        ui.alert(&mut s.open, "Delete it?", "It is gone then.", &["Keep", "Yes"]);
    });
    s.key(Key::Tab);
    s.key(Key::Enter);
    assert_eq!((s.state.clicks, s.state.open), (1, true));
    s.key(Key::Enter);
    s.key(Key::Space);
    assert_eq!(s.state.clicks, 1, "the button below was pressed again");
    let inside = ["Keep", "Yes"].map(|n| s.find(n).expect("a button").id);
    for i in 0..5 {
        s.key(Key::Tab);
        assert_eq!(s.ctx.focus(), Some(inside[i % 2]), "Tab stays in the dialog");
    }
    s.key(Key::Enter);
    assert!(!s.state.open);
    // The focus goes back to where it was.
    assert_eq!(s.ctx.focus(), Some(s.find("Delete").expect("a button").id));
    s.key(Key::Enter);
    assert_eq!((s.state.clicks, s.state.open), (2, true));
}

#[test]
fn typing_does_not_reach_the_page_below_a_sheet() {
    let mut s = Sim::new(Page::default(), |ui, s| {
        ui.add(TextField::new("Name", &mut s.text));
        ui.sheet("sheet", &mut s.open, vec2(400.0, 300.0), |ui| ui.label("Content"));
    });
    s.click_on("Name");
    s.frame([Event::Text("a".into())]);
    s.state.open = true;
    s.idle(30);
    s.frame([Event::Text("b".into())]);
    assert_eq!(s.state.text, "a");
    s.key(Key::Escape);
    s.frame([Event::Text("c".into())]);
    assert_eq!(s.state.text, "ac", "the field has the focus again");
}

#[test]
fn the_focus_finds_its_way_back_through_two_dialogs() {
    let mut s = Sim::new((false, false, 0), |ui, (first, second, clicks)| {
        if ui.button("Page").clicked {
            *clicks += 1;
            *first = true;
        }
        if ui.alert(first, "First", "", &["Next"]).is_some() {
            *second = true;
        }
        ui.alert(second, "Second", "", &["Done"]);
    });
    s.key(Key::Tab);
    for _ in 0..2 {
        s.key(Key::Enter);
        s.key(Key::Tab);
    }
    assert_eq!(s.state, (false, true, 1));
    s.key(Key::Enter);
    assert_eq!(s.state, (false, false, 1));
    assert_eq!(s.ctx.focus(), Some(s.find("Page").expect("a button").id));
}

#[test]
fn a_menu_in_a_dialog_still_gets_keys() {
    let mut s = Sim::new(Page { open: true, ..Page::default() }, |ui, s| {
        let options = ["One", "Two", "Three"];
        ui.modal("choice", &mut s.open, 300.0, |ui| {
            ComboBox::new("Number", &mut s.index, &options).show(ui);
        });
    });
    s.click_on("Number");
    s.frame([Event::Text("thr".into())]);
    s.key(Key::Enter);
    assert_eq!(s.state.index, 2);
}

// ---- Presses that are taken away ----

/// Pulls from one place to another, and then the window loses the focus.
fn pull_and_lose<S>(s: &mut Sim<S>, from: alovira_core::Vec2, to: alovira_core::Vec2) {
    s.pull(from, to);
    s.idle(30);
    s.frame([Event::Focus(false)]);
    s.idle(60);
}

#[test]
fn a_drag_that_is_taken_away_changes_nothing() {
    let mut s = Sim::new(Page::default(), |ui, s| {
        s.rect = ui.add(Toggle::new("Switch", &mut s.on)).rect;
        ui.segmented(&mut s.index, &["One", "Two"]);
        ui.sheet("sheet", &mut s.open, vec2(400.0, 300.0), |ui| ui.label("Content"));
    });
    let switch = s.state.rect;
    let at = vec2(switch.max.x - 45.0, switch.center().y);
    pull_and_lose(&mut s, at, at + vec2(80.0, 0.0));
    assert!(!s.state.on, "the switch");
    let (one, two) = (s.rect("One").center(), s.rect("Two").center());
    pull_and_lose(&mut s, one, two);
    assert_eq!(s.state.index, 0, "the choice");
    s.state.open = true;
    s.idle(60);
    let grip = vec2(400.0, 600.0 - 300.0 - 14.0 + 12.0);
    pull_and_lose(&mut s, grip, grip + vec2(0.0, 200.0));
    assert!(s.state.open, "the sheet");
}

#[test]
fn a_sheet_opens_in_its_place_again() {
    let mut s = Sim::new(Page { open: true, ..Page::default() }, |ui, s| {
        ui.sheet("sheet", &mut s.open, vec2(400.0, 300.0), |ui| ui.label("Content"));
    });
    s.idle(60);
    let place = s.rect("Content");
    let grip = vec2(400.0, 600.0 - 300.0 - 14.0 + 12.0);
    s.pull(grip, grip + vec2(0.0, 60.0));
    s.key(Key::Escape);
    s.idle(60);
    s.frame([Event::PointerUp]);
    s.idle(30);
    s.state.open = true;
    s.idle(120);
    assert_eq!(s.rect("Content"), place);
}

#[test]
fn a_double_click_resets_a_split_at_any_speed() {
    let mut s = Sim::new(200.0_f32, |ui, size| {
        ui.at(Id::new("at"), rect(50.0, 50.0, 600.0, 400.0), |ui| {
            Split::new("s", size).range(100.0..=300.0).show(ui, |ui, _| _ = ui.label("x"));
        });
    });
    s.state = 130.0;
    s.idle(60);
    s.frame([Event::PointerMoved(vec2(180.0, 300.0))]);
    for _ in 0..2 {
        s.frame([Event::PointerDown]);
        s.idle(4);
        s.frame([Event::PointerUp]);
        s.idle(2);
    }
    s.idle(60);
    assert_eq!(s.state, 200.0);
}

// ---- Opening again ----

#[test]
fn a_palette_that_opens_again_at_once_starts_anew() {
    let mut s = Sim::new(Page { open: true, ..Page::default() }, |ui, s| {
        ui.add(TextField::new("Below", &mut s.text));
        let items = [PaletteItem::new("Copy"), PaletteItem::new("Paste")];
        CommandPalette::new("Search").show(ui, &mut s.open, &items);
    });
    s.frame([Event::Text("pas".into())]);
    s.idle(10);
    assert!(s.find("Copy").is_none());
    s.frame([Event::Key(Key::Escape)]);
    s.idle(3);
    s.state.open = true;
    s.idle(3);
    assert!(s.find("Copy").is_some(), "the old search is still there");
    s.frame([Event::Text("cop".into())]);
    s.idle(3);
    assert!(s.find("Paste").is_none() && s.state.text.is_empty(), "keys go elsewhere");
}

#[test]
fn an_island_that_the_program_opens_stays_for_a_while() {
    let mut s = Sim::new(Page::default(), |ui, s| {
        let island = Island::new("Call").close_after(1.0);
        island.show(ui, &mut s.open, |ui, stage| {
            if stage == Stage::Expanded {
                ui.label("Someone calls");
            }
        });
    });
    s.idle(200);
    s.state.open = true;
    s.idle(30);
    assert!(s.state.open);
    s.idle(60);
    assert!(!s.state.open);
}

#[test]
fn an_island_may_wait_forever() {
    let mut s = Sim::new(Page { open: true, ..Page::default() }, |ui, s| {
        let island = Island::new("Call").close_after(f32::INFINITY);
        island.show(ui, &mut s.open, |ui, _| _ = ui.label("Someone calls"));
    });
    s.idle(200);
    assert!(s.state.open);
}

#[test]
fn a_secondary_click_elsewhere_closes_a_menu() {
    let mut s = Sim::new(Page::default(), |ui, s| {
        for name in ["First", "Second"] {
            let r = ui.button(name);
            r.context_menu(ui, |ui| {
                ui.item(format!("Of {name}"));
            });
        }
        s.clicks += 1;
    });
    let at = |s: &Sim<Page>, name: &str| s.rect(name).center();
    let first = at(&s, "First");
    s.frame([Event::PointerMoved(first)]);
    s.frame([Event::SecondaryClick]);
    s.idle(60);
    assert!(s.find("Of First").is_some());
    s.frame([Event::PointerMoved(vec2(700.0, 500.0))]);
    s.frame([Event::SecondaryClick]);
    s.idle(60);
    assert!(s.find("Of First").is_none());
}

// ---- Keys for everything ----

#[test]
fn tabs_of_a_dock_are_used_with_the_keys() {
    let mut s = Sim::new((Dock::tabs(['a', 'b', 'c']), vec![]), |ui, (dock, closed)| {
        ui.at(Id::new("desk"), rect(0.0, 0.0, 800.0, 600.0), |ui| {
            let title = |t: &char| format!("Tab {t}").into();
            let area = DockArea::new("desk").closable();
            closed.extend(area.show(ui, dock, title, |ui, t| _ = ui.label(format!("In {t}"))));
        });
    });
    let id = |s: &Sim<_>, name: &str| s.find(name).expect("it is there").id;
    let (b, close) = (id(&s, "Tab b"), id(&s, "Close Tab b"));
    s.ctx.access_request(b, AccessRequest::Focus);
    s.idle(2);
    s.key(Key::Enter);
    assert!(s.find("In b").is_some());
    s.key(Key::Tab);
    assert_eq!(s.ctx.focus(), Some(close));
    s.key(Key::Space);
    assert_eq!(s.state.1, ['b']);
}

#[test]
fn a_tab_that_moved_meanwhile_is_still_the_one_that_is_dropped() {
    let dock = Dock::beside(0.5, Dock::tabs(['a', 'b']), Dock::tabs(['c']));
    let mut s = Sim::new(dock, |ui, dock| {
        ui.at(Id::new("desk"), rect(0.0, 0.0, 800.0, 600.0), |ui| {
            let title = |t: &char| format!("Tab {t}").into();
            DockArea::new("desk").show(ui, dock, title, |ui, _| _ = ui.label("x"));
        });
    });
    s.pull(s.rect("Tab a").center(), vec2(600.0, 300.0));
    s.state = Dock::beside(0.5, Dock::tabs(['z', 'a', 'b']), Dock::tabs(['c']));
    s.idle(2);
    s.frame([Event::PointerUp]);
    s.idle(2);
    assert_eq!(s.state.iter().collect::<String>(), "zbca");
}

#[test]
fn a_bubble_opens_by_every_means() {
    let mut s = Sim::new((), |ui, ()| {
        Bubble::new("Help", Icon::Chat).show(ui, |ui| ui.label("Inside"));
    });
    let id = s.find("Help").expect("a bubble").id;
    let at = s.rect("Help").center();
    s.ctx.access_request(id, AccessRequest::Focus);
    s.idle(2);
    s.key(Key::Enter);
    assert!(s.find("Inside").is_some(), "Enter");
    s.key(Key::Escape);
    s.drag(at, vec2(100.0, 200.0));
    s.idle(120);
    assert!(s.find("Inside").is_none());
    s.ctx.access_request(id, AccessRequest::Click);
    s.idle(60);
    assert!(s.find("Inside").is_some(), "a screen reader after a drag");
}

#[test]
fn buttons_of_a_window_get_the_focus() {
    let mut s = Sim::new(Page { open: true, ..Page::default() }, |ui, s| {
        Window::new("Tools").open(&mut s.open).show(ui, |ui| ui.label("x"));
    });
    for _ in 0..3 {
        s.key(Key::Tab);
        if s.ctx.focus() == Some(s.find("Close").expect("a button").id) {
            s.key(Key::Enter);
            assert!(!s.state.open);
            return;
        }
    }
    panic!("no key leads to the button");
}

#[test]
fn enter_only_picks_days_that_can_be_picked() {
    let day = |d| Date::new(2027, 3, d).expect("a day");
    let mut s = Sim::new((day(2), day(4)), |ui, dates| {
        let from = Date::new(2027, 3, 10).expect("a day");
        DateRangePicker::new("Stay", dates).range(from..=Date::MAX).show(ui);
    });
    s.click_on("Stay");
    s.key(Key::Enter);
    s.key(Key::Enter);
    assert_eq!(s.state, (day(10), day(10)));
}

#[test]
fn enter_on_the_buttons_of_a_calendar_turns_the_page() {
    let day = Date::new(2027, 3, 8).expect("a day");
    let mut s = Sim::new(day, |ui, date| _ = DatePicker::new("Day", date).show(ui));
    s.click_on("Day");
    let next = s.find("Next month").expect("a button").id;
    s.ctx.access_request(next, AccessRequest::Focus);
    s.idle(2);
    s.key(Key::Enter);
    assert!(s.find("8 April 2027").is_some() && s.state == day);
    // It closes, and does not move the day while it does.
    s.frame([Event::Key(Key::Escape)]);
    s.frame([Event::Key(Key::Right)]);
    s.idle(60);
    assert_eq!(s.state, day);
    assert!(s.find("8 April 2027").is_none());
}

// ---- Numbers and sizes without sense ----

#[test]
fn what_is_no_number_is_replaced_once() {
    let mut s = Sim::new((f64::NAN, f32::NAN, (f64::NAN, 3.0), f64::NAN, 0), |ui, s| {
        let (a, b, c, d, changes) = s;
        *changes += u32::from(ui.add(Slider::new("a", a, 1.0..=5.0)).changed);
        *changes += u32::from(ui.add(DragValue::new("b", b).range(2.0..=5.0)).changed);
        *changes += u32::from(ui.add(RangeSlider::new("c", c, 0.0..=5.0)).changed);
        *changes += u32::from(ui.stepper("d", d, 4.0..=5.0).changed);
    });
    s.idle(10);
    assert_eq!(s.state, (1.0, 2.0, (0.0, 3.0), 4.0, 4));
}

#[test]
fn small_places_do_not_panic() {
    let mut s = Sim::new((1.0, (1, 2), None, 50.0_f32), |ui, (one, two, cell, size)| {
        ui.add(Slider::new("one", one, 0.0..=2.0).width(0.0));
        ui.add(RangeSlider::new("two", two, 0..=5).width(0.0));
        DataGrid::new("none", &[])
            .by_cell()
            .selected(cell)
            .height(100.0)
            .show(ui, 5, |_| "".into());
        ui.at(Id::new("at"), rect(50.0, 250.0, 50.0, 100.0), |ui| {
            Split::new("s", size).range(-1.0..=300.0).show(ui, |ui, _| _ = ui.label("x"));
        });
    });
    s.click(vec2(4.0, 90.0));
    for key in [Key::Down, Key::Right, Key::Enter, Key::Delete] {
        s.key(key);
    }
}

#[test]
fn a_narrow_range_uses_the_whole_track() {
    let mut s = Sim::new((0.0_f64, Rect::ZERO), |ui, (value, r)| {
        *r = ui.add(Slider::new("tiny", value, 0.0..=1e-7)).rect;
    });
    let r = s.state.1;
    s.click(vec2(r.center().x, r.center().y));
    assert!((s.state.0 - 5e-8).abs() < 2e-9, "{}", s.state.0);
}

// ---- What is not seen, or has no room ----

#[test]
fn a_spinner_out_of_sight_lets_the_window_sleep() {
    let mut s = Sim::new((), |ui, ()| {
        Scroll::vertical().height(200.0).show(ui, |ui| {
            ui.space(900.0);
            ui.spinner();
        });
    });
    s.rests();
    let mut s = Sim::new((), |ui, ()| _ = ui.spinner());
    s.idle(60);
    assert_eq!(s.out.repaint, Repaint::Now);
}

#[test]
fn an_area_whose_content_fits_leaves_the_wheel_to_the_page() {
    let mut s = Sim::new(Rect::ZERO, |ui, seen| {
        Scroll::vertical().show(ui, |ui| {
            Scroll::vertical().id("inner").height(200.0).show(ui, |ui| ui.label("Short"));
            *seen = ui.button("Below").rect;
            ui.space(2000.0);
        });
    });
    let before = s.state;
    s.frame([Event::PointerMoved(vec2(100.0, 100.0))]);
    s.frame([Event::Scroll(vec2(0.0, -120.0))]);
    s.idle(60);
    assert!(s.state.min.y < before.min.y - 100.0, "{before:?} {:?}", s.state);
}

#[test]
fn an_area_of_its_own_gives_way_like_rubber() {
    let mut s = Sim::new(Rect::ZERO, |ui, seen| {
        Scroll::vertical().show(ui, |ui| *seen = ui.label("Short").rect);
    });
    let before = s.state;
    s.frame([Event::PointerMoved(vec2(100.0, 100.0))]);
    s.frame([Event::Scroll(vec2(0.0, -120.0))]);
    s.idle(3);
    assert!(s.state.min.y < before.min.y - 2.0, "{before:?} {:?}", s.state);
    s.idle(120);
    assert_eq!(s.state, before);
}

#[test]
fn cards_in_a_row_are_as_wide_as_their_content() {
    use alovira_core::paint::Op;
    let mut s = Sim::new(Rect::ZERO, |ui, r| {
        ui.row(|ui| {
            *r = ui.card(|ui| ui.label("Short")).rect;
            ui.button("After");
        });
    });
    let card = s.state;
    s.idle(1);
    let widest = s.out.draws.draws.iter().filter_map(|d| match &d.op {
        Op::Fill { outline, .. } => Some(outline.rect.width()),
        _ => None,
    });
    let widest = widest.fold(0.0, f32::max);
    assert!((widest - card.width()).abs() < 1.5, "{widest} {card:?}");
}

#[test]
fn a_selection_that_is_no_row_shows_none() {
    use alovira_core::paint::Op;
    let mut s = Sim::new(99, |ui, selected| {
        ui.nav_list(selected, &[(Icon::Star, "One"), (Icon::Star, "Two")]);
    });
    s.idle(60);
    let below = s.out.draws.draws.iter().any(|d| match &d.op {
        Op::Fill { outline, .. } => outline.rect.min.y > 100.0,
        _ => false,
    });
    assert!(!below);
}

#[test]
fn tabs_that_are_gone_do_not_change_which_one_is_in_front() {
    let known = |name: &str| (name > "b").then(|| name.to_owned());
    let dock = Dock::from_text("tabs 4 2\na\nb\nc\nd", known).expect("a dock");
    assert_eq!(dock, Dock::Tabs { tabs: vec!["c".into(), "d".into()], active: 0 });
}

#[test]
fn pasted_tabs_do_not_join_words() {
    let mut s = Sim::new((String::new(), String::new()), |ui, s| {
        ui.add(TextField::new("Line", &mut s.0));
        ui.add(TextField::new("Lines", &mut s.1).rows(4));
    });
    for name in ["Line", "Lines"] {
        s.click_on(name);
        s.frame([Event::Paste("a\tb\r\n\tc\u{7}".into())]);
        s.idle(2);
    }
    assert_eq!(s.state.0, "a b c");
    assert_eq!(s.state.1, "a\tb\n\tc");
}

struct Orders {
    rows: Vec<(u32, String)>,
    at: Option<GridCell>,
}

fn show_orders(ui: &mut alovira_core::Ui, s: &mut Orders) {
    let columns = [Column::new("Note").editable()];
    let grid = DataGrid::new("Orders", &columns).selected(&mut s.at).by_cell().height(300.0);
    let event =
        grid.keys(|row| s.rows[row].0).show(ui, s.rows.len(), |c| s.rows[c.row].1.as_str().into());
    if let Some(GridEvent::Edited(c, text)) = event {
        s.rows[c.row].1 = text;
    }
}

#[test]
fn what_is_written_into_a_cell_follows_its_row() {
    let rows = (0..4).map(|i| (i, format!("Order {i}"))).collect();
    let mut s = Sim::new(Orders { rows, at: None }, show_orders);
    let write = |s: &mut Sim<Orders>| {
        s.click_on("Order 1");
        s.key(Key::Enter);
        s.frame([Event::Text("!".into())]);
        s.idle(2);
    };
    write(&mut s);
    // Another one comes in at the top.
    s.state.rows.insert(0, (9, "New".into()));
    s.idle(2);
    assert_eq!(s.state.at, Some(GridCell { row: 2, column: 0 }));
    s.key(Key::Enter);
    let notes = |s: &Sim<Orders>| s.state.rows.iter().map(|r| r.1.clone()).collect::<Vec<_>>();
    assert_eq!(notes(&s), ["New", "Order 0", "Order 1!", "Order 2", "Order 3"]);

    // The row goes while it is written into, and no other one gets the text.
    s.state.rows[2].1 = "Order 1".into();
    s.idle(1);
    write(&mut s);
    s.state.rows.remove(2);
    s.idle(2);
    assert_eq!(s.state.at, None);
    // The keys work on the grid again.
    s.key(Key::Down);
    assert_eq!(s.state.at, Some(GridCell { row: 0, column: 0 }));
    assert_eq!(notes(&s), ["New", "Order 0", "Order 2", "Order 3"]);
}

#[test]
fn screen_readers_hear_the_language_of_the_theme() {
    let mut s = Sim::new((2u32, 5u32), |ui, s| {
        ui.ctx.theme.words = &alovira_core::Words::THAI;
        ui.add(RangeSlider::new("ราคา", s, 0..=9));
        ui.markdown("- [x] a\n- [ ] b");
        ui.steps(&["หนึ่ง", "สอง"], 1);
        let columns = [Column::new("ชื่อ").sortable()];
        let sort = Some(Sort { column: 0, descending: true });
        DataGrid::new("ตาราง", &columns).sort(sort).show(ui, 0, |_| "".into());
    });
    for name in ["ราคา ตั้งแต่", "ราคา ถึง", "เสร็จแล้ว", "ยังไม่เสร็จ"]
    {
        assert!(s.find(name).is_some(), "{name}");
    }
    let value = |s: &mut Sim<_>, name: &str| s.find(name).and_then(|n| n.value.clone());
    assert_eq!(value(&mut s, "หนึ่ง").as_deref(), Some("เสร็จแล้ว"));
    assert_eq!(value(&mut s, "ชื่อ").as_deref(), Some("เรียงจากมากไปน้อย"));
}

#[test]
fn an_item_of_the_menus_is_chosen_once() {
    let mut s = Sim::new(Page::default(), |ui, s| {
        // The frame is laid out again, which must not count twice.
        if ui.ctx.menu_item_clicked("open") {
            s.clicks += 1;
            ui.ctx.request_relayout();
        }
    });
    s.ctx.click_menu_item("other");
    s.idle(2);
    assert_eq!(s.state.clicks, 0);
    s.ctx.click_menu_item("open");
    s.idle(3);
    assert_eq!(s.state.clicks, 1);
}
