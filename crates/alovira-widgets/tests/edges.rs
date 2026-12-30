//! What happens at the edges: keys while a dialog is open, presses that are taken away, things that
//! open again before they are gone, and numbers that make no sense.

mod common;
mod person;

use alovira_core::access::{AccessRequest, NumericValue};
use alovira_core::context::{FrameOutput, Repaint, Viewport};
use alovira_core::input::{Event, Key};
use alovira_core::paint::Op;
use alovira_core::{Color, Context, Icon, Id, Insets, Rect, Ui, rect, vec2};
use alovira_widgets::{
    Bubble, Button, Chart, Column, ComboBox, CommandPalette, DataGrid, Date, DatePicker,
    DateRangePicker, Dock, DockArea, DragValue, GridCell, GridEvent, Island, PaletteItem,
    RangeSlider, Rating, ResponseExt, Scroll, Slider, Sort, Split, Stage, TextField, Toggle, Wheel,
    Widgets, Window, run,
};
use common::{Sim, VIEWPORT};

#[derive(Default)]
struct Page {
    open: bool,
    clicks: u32,
    text: String,
    on: bool,
    index: usize,
    rect: Rect,
}

/// Whether this text is on the screen.
fn is_drawn<S>(s: &Sim<S>, text: &str) -> bool {
    let is = |op: &Op| matches!(op, Op::Text { layout, .. } if layout.text() == text);
    s.out.draws.draws.iter().any(|d| is(&d.op))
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

/// Whether two things are open, of which the second one came later.
type Pair = (bool, bool);
type Show = fn(&mut Ui, &mut Pair);

#[test]
fn escape_closes_what_lies_on_top() {
    let pages: [(&str, Show); 4] = [
        ("two dialogs", |ui, (first, second)| {
            ui.modal("first", first, 300.0, |ui| ui.label("First"));
            ui.modal("second", second, 300.0, |ui| ui.label("Second"));
        }),
        ("a dialog above a sheet", |ui, (first, second)| {
            ui.sheet("first", first, vec2(300.0, 200.0), |ui| ui.label("First"));
            ui.modal("second", second, 300.0, |ui| ui.label("Second"));
        }),
        ("a dialog above an island", |ui, (first, second)| {
            Island::new("first", first).show(ui, |ui, _| _ = ui.label("First"));
            ui.modal("second", second, 300.0, |ui| ui.label("Second"));
        }),
        ("a menu above a dialog, which comes first in the program", |ui, (first, second)| {
            ui.modal("first", first, 300.0, |ui| ui.label("First"));
            let menu = Id::new("menu");
            ui.ctx.set_open(menu, *second);
            alovira_widgets::popup(ui, menu, rect(9.0, 9.0, 90.0, 30.0), 200.0, |ui| {
                ui.item("Second");
            });
            *second = ui.ctx.is_open(menu);
        }),
    ];
    for (name, page) in pages {
        let mut s = Sim::new((true, false), page);
        s.idle(60);
        s.state.1 = true;
        s.idle(60);
        s.key(Key::Escape);
        assert_eq!(s.state, (true, false), "{name}: only the upper one closes");
        s.key(Key::Escape);
        assert_eq!(s.state, (false, false), "{name}: then the lower one");
    }
}

#[test]
fn a_palette_below_a_dialog_gets_no_keys() {
    let mut s = Sim::new((true, false, None), |ui, (palette, warning, chosen)| {
        let items = [PaletteItem::new("Copy"), PaletteItem::new("Delete all")];
        *chosen = chosen.or(CommandPalette::new("Search", palette).show(ui, &items));
        ui.alert(warning, "No connection", "Try again later.", &["OK"]);
    });
    s.idle(60);
    s.state.1 = true;
    s.idle(60);
    s.key(Key::Down);
    s.key(Key::Enter);
    assert_eq!(s.state, (true, true, None), "a command that cannot be seen was run");
    s.key(Key::Escape);
    assert_eq!(s.state, (true, false, None));
    s.key(Key::Enter);
    assert_eq!(s.state, (false, false, Some(0)), "the keys work again");
}

#[test]
fn tips_do_not_show_through_a_dialog() {
    let pages: [fn(&mut Ui, &mut bool); 3] = [
        |ui, open| {
            ui.label("Below").tooltip(ui, "A tip");
            ui.modal("m", open, 400.0, |ui| ui.label("In the dialog"));
        },
        |ui, open| {
            ui.button("Below").tooltip(ui, "A tip");
            ui.modal("m", open, 400.0, |ui| ui.label("In the dialog"));
        },
        |ui, open| {
            ui.badge("Below").tooltip(ui, "A tip");
            ui.modal("m", open, 400.0, |ui| ui.label("In the dialog"));
        },
    ];
    for page in pages {
        let mut s = Sim::new(false, page);
        let at = s.rect("Below").center();
        s.frame([Event::PointerMoved(at)]);
        s.idle(60);
        assert!(is_drawn(&s, "A tip"));
        s.state = true;
        s.idle(60);
        assert!(!is_drawn(&s, "A tip"));
    }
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

/// Shows the same page as [`Sim`] does, on a screen of another speed.
fn at_rate<T>(
    rate: f64,
    page: impl Fn(&mut Ui),
    play: impl FnOnce(&mut dyn FnMut(&[Event], f64) -> FrameOutput) -> T,
) -> T {
    let (mut ctx, mut time) = (Context::default(), 0.0);
    // Hands in the events, and then waits for that many seconds.
    play(&mut |events, seconds| {
        let frames = (seconds * rate).round().max(1.0) as usize;
        let mut events = events.to_vec();
        let mut out = None;
        for _ in 0..frames {
            time += 1.0 / rate;
            out = Some(ctx.run(VIEWPORT, time, events.drain(..), |ctx| run(ctx, &page)));
        }
        out.expect("a frame")
    })
}

#[test]
fn light_follows_the_pointer_alike_on_every_screen() {
    let page = |ui: &mut Ui| _ = ui.add(Button::new("Wide").width(400.0));
    let light = |rate| {
        at_rate(rate, page, |play| {
            play(&[Event::PointerMoved(vec2(100.0, 15.0))], 0.1);
            play(&[Event::PointerDown], 0.5);
            let out = play(&[Event::PointerMoved(vec2(300.0, 15.0))], 0.1);
            let glow = out.draws.draws.iter().find_map(|d| match &d.op {
                Op::Glass(g) => g.glow,
                _ => None,
            });
            glow.expect("light").0.x
        })
    };
    let usual = light(60.0);
    for rate in [30.0, 120.0, 240.0] {
        assert!((light(rate) - usual).abs() < 6.0, "{rate}: {} and {usual}", light(rate));
    }
}

#[test]
fn a_wheel_is_thrown_alike_on_every_screen() {
    let options: Vec<String> = (0..200).map(|i| i.to_string()).collect();
    let thrown = |rate: f64| {
        let index = std::cell::Cell::new(100);
        let page = |ui: &mut Ui| {
            let mut now = index.get();
            ui.add(Wheel::new("Number", &mut now, &options));
            index.set(now);
        };
        at_rate(rate, page, |play| {
            play(&[Event::PointerMoved(vec2(60.0, 80.0))], 0.1);
            play(&[Event::PointerDown], 0.2);
            // It gets going within a moment.
            let steps = (0.05 * rate) as i32;
            for i in 1..=steps {
                let way = 100.0 * i as f32 / steps as f32;
                play(&[Event::PointerMoved(vec2(60.0, 80.0 - way))], 0.0);
            }
            play(&[Event::PointerUp], 2.0);
        });
        index.get()
    };
    let usual = thrown(60.0);
    assert!(usual > 108, "it goes on by itself: {usual}");
    for rate in [120.0, 240.0] {
        assert!(thrown(rate).abs_diff(usual) <= 1, "{rate}: {} and {usual}", thrown(rate));
    }
}

// ---- Opening again ----

#[test]
fn a_palette_that_opens_again_at_once_starts_anew() {
    let mut s = Sim::new(Page { open: true, ..Page::default() }, |ui, s| {
        ui.add(TextField::new("Below", &mut s.text));
        let items = [PaletteItem::new("Copy"), PaletteItem::new("Paste")];
        CommandPalette::new("Search", &mut s.open).show(ui, &items);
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
        let island = Island::new("Call", &mut s.open).close_after(1.0);
        island.show(ui, |ui, stage| {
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
        let island = Island::new("Call", &mut s.open).close_after(f32::INFINITY);
        island.show(ui, |ui, _| _ = ui.label("Someone calls"));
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
fn every_arrow_key_changes_a_number() {
    let mut s = Sim::new((5, 5, 5), |ui, (a, b, c)| {
        ui.add(Slider::new("a", a, 0..=9));
        ui.add(DragValue::new("b", b).range(0..=9));
        ui.stepper("c", c, 0..=9);
    });
    for _ in 0..3 {
        s.key(Key::Tab);
        for key in [Key::Up, Key::Right, Key::Up, Key::Down, Key::Left] {
            s.key(key);
        }
    }
    assert_eq!(s.state, (6, 6, 6));
}

#[test]
fn arrow_keys_walk_through_a_menu() {
    let mut s = Sim::new((0, false), |ui, (chosen, _)| {
        ui.menu("Menu", |ui| {
            for (i, name) in ["Cut", "Copy", "Paste"].iter().enumerate() {
                if ui.item(*name).clicked() {
                    *chosen = i + 1;
                }
            }
        });
        ui.button("After");
    });
    let focus = |s: &Sim<_>| {
        let id = s.ctx.focus();
        s.out
            .access
            .as_ref()
            .and_then(|a| a.iter().find(|n| Some(n.id) == id))
            .map(|n| n.name.clone())
    };
    // Opened with the pointer: the first key goes to one of its ends.
    for (key, end) in [(Key::Down, "Cut"), (Key::Up, "Paste")] {
        s.click_on("Menu");
        s.key(key);
        assert_eq!(focus(&s).as_deref(), Some(end));
        s.key(Key::Escape);
    }
    // Opened with the keyboard, and around both ends.
    s.click(vec2(700.0, 500.0));
    s.key(Key::Tab);
    s.key(Key::Enter);
    let mut seen = Vec::new();
    for key in [Key::Down, Key::Down, Key::Down, Key::Down, Key::Up, Key::Up] {
        s.key(key);
        seen.push(focus(&s).unwrap_or_default());
    }
    assert_eq!(seen, ["Cut", "Copy", "Paste", "Cut", "Paste", "Copy"]);
    s.key(Key::Enter);
    assert_eq!(s.state.0, 2);
    assert!(s.find("Copy").is_none(), "it closes");
    assert_eq!(focus(&s).as_deref(), Some("Menu"), "the focus goes back to where it was");
}

#[test]
fn arrow_keys_stay_where_the_focus_is() {
    // A bubble beside a slider does not take its keys.
    let mut s = Sim::new((5, Id::new("bubble")), |ui, (n, bubble)| {
        ui.ctx.set_open(*bubble, true);
        alovira_widgets::popup(ui, *bubble, rect(400.0, 300.0, 20.0, 20.0), 200.0, |ui| {
            ui.button("In the bubble");
        });
        ui.add(Slider::new("n", n, 0..=9));
    });
    let id = s.find("n").expect("a slider").id;
    s.ctx.access_request(id, AccessRequest::Focus);
    s.idle(2);
    s.key(Key::Up);
    assert_eq!((s.state.0, s.ctx.focus()), (6, Some(id)));
}

#[test]
fn a_split_button_closes_like_a_menu() {
    let page = |ui: &mut Ui, clicks: &mut u32| {
        if ui.split_button(Icon::Plus, &[(Icon::Star, Color::RED)]).is_some() {
            *clicks += 1;
        }
    };
    let main = Icon::Plus.label();
    let open = |s: &Sim<u32>| s.find(main).and_then(|n| n.expanded);
    let mut s = Sim::new(0, page);
    s.click_on(main);
    assert_eq!(open(&s), Some(true));
    s.key(Key::Escape);
    assert_eq!(open(&s), Some(false), "Escape");
    s.click_on(main);
    s.click(vec2(600.0, 400.0));
    assert_eq!(open(&s), Some(false), "a click elsewhere");
    s.click_on(main);
    s.click_on(Icon::Star.label());
    assert_eq!((open(&s), s.state), (Some(false), 1), "a click on a drop");
}

#[test]
fn pasting_writes_into_a_cell() {
    let rows = (0..2).map(|i| (i, format!("Order {i}"))).collect();
    let mut s = Sim::new(Orders { rows, at: None }, show_orders);
    s.click_on("Order 1");
    s.frame([Event::Paste("From\r\nelsewhere".into())]);
    s.idle(2);
    s.key(Key::Enter);
    assert_eq!(s.state.rows[1].1, "From elsewhere");
    assert_eq!(s.state.rows[0].1, "Order 0");
}

/// Everything with a number that a screen reader may ask for.
struct Numbers {
    on: bool,
    slider: i32,
    range: (i32, i32),
    stepper: i32,
    dragged: i32,
    wheel: usize,
    rating: u32,
    split: f32,
    dock: Dock<char>,
}

fn numbers(on: bool) -> Sim<Numbers> {
    let dock = Dock::beside(0.5, Dock::tabs(['a']), Dock::tabs(['b']));
    let state = Numbers {
        on,
        slider: 5,
        range: (5, 9),
        stepper: 5,
        dragged: 5,
        wheel: 5,
        rating: 5,
        split: 100.0,
        dock,
    };
    Sim::new(state, |ui, s| {
        ui.enabled(s.on, |ui| {
            ui.add(Slider::new("slider", &mut s.slider, 0..=9));
            ui.add(RangeSlider::new("range", &mut s.range, 0..=9));
            ui.stepper("stepper", &mut s.stepper, 0..=9);
            ui.add(DragValue::new("dragged", &mut s.dragged).range(0..=9));
            let options = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
            ui.add(Wheel::new("wheel", &mut s.wheel, &options));
            ui.add(Rating::new("rating", &mut s.rating).most(9));
            ui.at(Id::new("left"), rect(0.0, 400.0, 400.0, 200.0), |ui| {
                Split::new("s", &mut s.split).range(50.0..=300.0).show(ui, |_, _| ());
            });
            ui.at(Id::new("right"), rect(400.0, 400.0, 400.0, 200.0), |ui| {
                let title = |t: &char| t.to_string().into();
                DockArea::new("dock").show(ui, &mut s.dock, title, |_, _| ());
            });
        });
    })
}

/// Asks each of them for something. Returns what they said before, and their numbers then, in the
/// order of the page.
fn asked(
    on: bool,
    wanted: impl Fn(&NumericValue) -> AccessRequest,
) -> Vec<(String, NumericValue, f64)> {
    let mut s = numbers(on);
    let nodes = s.out.access.clone().expect("it is on");
    let nodes: Vec<_> = nodes.into_iter().filter_map(|n| Some((n.id, n.name, n.number?))).collect();
    assert_eq!(nodes.len(), 9);
    for (id, _, number) in &nodes {
        s.ctx.access_request(*id, wanted(number));
        s.idle(2);
    }
    s.idle(60);
    let now = |id| s.out.access.as_ref()?.iter().find(|n| n.id == id)?.number;
    nodes.into_iter().map(|(id, name, n)| (name, n, now(id).expect("a number").now)).collect()
}

#[test]
fn screen_readers_set_every_number() {
    let check = |what: AccessRequest, wanted: fn(&NumericValue) -> f64| {
        let request = |n: &NumericValue| match what {
            AccessRequest::SetNumber(_) => AccessRequest::SetNumber(wanted(n)),
            _ => what.clone(),
        };
        for (name, before, now) in asked(true, request) {
            let wanted = wanted(&before);
            assert!((now - wanted).abs() < 1e-3, "{what:?} of {name:?}: {now}, not {wanted}");
        }
    };
    check(AccessRequest::SetNumber(0.0), |n| {
        let v = n.min + 0.3 * (n.max - n.min);
        if n.step == 1.0 { v.round() } else { v }
    });
    check(AccessRequest::Increment, |n| (n.now + n.step).min(n.max));
    check(AccessRequest::Decrement, |n| n.now - n.step);
}

#[test]
fn nothing_changes_a_number_that_is_turned_off() {
    for wanted in
        [AccessRequest::SetNumber(2.0), AccessRequest::Increment, AccessRequest::Decrement]
    {
        for (name, before, now) in asked(false, |_| wanted.clone()) {
            assert_eq!(now, before.now, "{wanted:?} of {name:?}");
        }
    }
    let mut s = Sim::new((String::from("old"), 0), |ui, (text, index)| {
        ui.enabled(false, |ui| {
            ui.add(TextField::new("Name", text));
            ui.segmented(index, &["One", "Two"]);
        });
    });
    let id = |s: &Sim<_>, name: &str| s.find(name).expect("it is there").id;
    let (field, two) = (id(&s, "Name"), id(&s, "Two"));
    s.ctx.access_request(field, AccessRequest::SetText("new".into()));
    s.ctx.access_request(two, AccessRequest::Click);
    s.idle(60);
    assert_eq!(s.state, ("old".into(), 0));
}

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
fn a_limit_that_is_no_number_limits_nothing() {
    let none = f32::NAN;
    let mut s = Sim::new([1.0_f32; 5], move |ui, v| {
        let none = f32::NAN;
        ui.add(Slider::new("a", &mut v[0], none..=5.0));
        ui.add(DragValue::new("b", &mut v[1]).range(none..=5.0));
        ui.stepper("c", &mut v[2], none..=5.0);
        let mut both = (v[3], v[4]);
        ui.add(RangeSlider::new("d", &mut both, none..=5.0));
        ui.add(RangeSlider::new("e", &mut both, 0.0..=none));
        (v[3], v[4]) = both;
    });
    assert!(none.is_nan());
    let at = s.rect("a").center();
    s.drag(at, at + vec2(500.0, 0.0));
    let at = s.rect("b").center();
    s.drag(at, at + vec2(500.0, 0.0));
    assert_eq!(s.state[..2], [5.0, 5.0], "the other limit still counts");

    let mut s = Sim::new([100.0_f32; 2], |ui, v| {
        for (i, (v, range)) in v.iter_mut().zip([f32::NAN..=300.0, 50.0..=f32::NAN]).enumerate() {
            ui.at(Id::new(i), rect(0.0, 300.0 * i as f32, 600.0, 290.0), |ui| {
                Split::new("s", v).range(range).show(ui, |ui, _| _ = ui.label("x"));
            });
        }
    });
    s.drag(vec2(100.0, 100.0), vec2(500.0, 100.0));
    s.drag(vec2(100.0, 400.0), vec2(20.0, 400.0));
    assert_eq!(s.state, [300.0, 50.0]);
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
        let sort = Some(Sort::new(0, true));
        DataGrid::new("ตาราง", &columns).sort(sort).show(ui, 0, |_| "".into());
        ui.add(Chart::new("อากาศ").line("สูงสุด", &[1.0, 2.0, 3.0]));
    });
    for name in ["ราคา ตั้งแต่", "ราคา ถึง", "เสร็จแล้ว", "ยังไม่เสร็จ"]
    {
        assert!(s.find(name).is_some(), "{name}");
    }
    let value = |s: &mut Sim<_>, name: &str| s.find(name).and_then(|n| n.value.clone());
    assert_eq!(value(&mut s, "อากาศ").as_deref(), Some("สูงสุด: 3.0, 1.0 ถึง 3.0"));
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

#[test]
fn a_grid_without_columns_stands_the_keyboard() {
    let mut s = Sim::new(None::<GridCell>, |ui, at| {
        DataGrid::new("none", &[]).by_cell().selected(at).height(200.0).show(ui, 5, |_| "".into());
    });
    for key in [Key::Tab, Key::Down, Key::Right, Key::End, Key::Enter] {
        s.key(key);
    }
    s.rests();
}

#[test]
fn the_marked_option_is_one_that_there_is() {
    let days = ["Mon", "Tue", "Wed", "Thu", "Fri"].map(String::from).to_vec();
    let mut s = Sim::new((4_usize, days), |ui, (at, days)| {
        ComboBox::new("Day", at, days).show(ui);
    });
    s.click_on("Day");
    s.state.1.truncate(3);
    s.key(Key::Enter);
    assert_eq!(s.state.0, 2);
}

#[test]
fn selecting_text_in_a_search_field_chooses_no_option() {
    let mut s = Sim::new(0_usize, |ui, at| {
        let days = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"];
        ComboBox::new("Day", at, &days).hint("Find").show(ui);
    });
    s.click_on("Day");
    let (from, to) = (s.rect("Find").center(), s.rect("Friday").center());
    s.drag(from, to);
    assert_eq!(s.state, 0);
    assert!(s.find("Friday").is_some(), "it is still open");
    s.click_on("Friday");
    assert_eq!(s.state, 4);
}

#[test]
fn a_press_may_slide_from_one_item_to_another() {
    let mut s = Sim::new(0_usize, |ui, at| {
        let days = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"];
        ComboBox::new("Day", at, &days).show(ui);
    });
    s.click_on("Day");
    let (from, to) = (s.rect("Tuesday").center(), s.rect("Friday").center());
    s.drag(from, to);
    assert_eq!(s.state, 4);
}

// ---- What a phone covers ----

#[test]
fn a_phone_covers_nothing_of_the_program() {
    let mut s = Sim::new(Page::default(), |ui, s| {
        s.rect = ui.area();
        if ui.button("Open").clicked {
            s.open = true;
            ui.toast("Saved");
        }
        ui.space(330.0);
        ui.add(ComboBox::new("Fruit", &mut s.index, &["Apple", "Pear", "Plum", "Fig", "Kiwi"]));
        ui.modal("Dialog", &mut s.open, 260.0, |ui| ui.label("In the middle"));
    });
    // The clock is above, and the keyboard is open below.
    let insets = Insets { left: 0.0, top: 50.0, right: 0.0, bottom: 300.0 };
    s.view = Viewport::new(vec2(390.0, 800.0), 1.0).with_insets(insets);
    s.idle(2);
    let free = rect(0.0, 50.0, 390.0, 450.0);
    assert_eq!((s.state.rect, s.ctx.safe_area()), (free, free));
    assert_eq!(s.ctx.screen(), rect(0.0, 0.0, 390.0, 800.0));

    let seen = |s: &Sim<Page>, text: &str| {
        assert!(is_drawn(s, text), "{text}");
        let glass = s.out.draws.draws.iter().filter_map(|d| match &d.op {
            Op::Glass(g) => Some(g.shapes.iter().map(|(o, _)| o.rect)),
            _ => None,
        });
        let outside: Vec<_> = glass.flatten().filter(|r| r.intersect(free) != *r).collect();
        assert!(outside.is_empty(), "{text}: {outside:?} is covered");
    };
    s.click_on("Fruit");
    seen(&s, "Kiwi");
    s.key(Key::Escape);
    s.click_on("Open");
    seen(&s, "Saved");
    seen(&s, "In the middle");
    let middle = s.rect("In the middle").center();
    assert!((middle.y - free.center().y).abs() < 20.0, "{middle:?}");
}

#[test]
fn insets_that_make_no_sense_leave_a_window() {
    for bad in [f32::NAN, f32::INFINITY, -20.0, 1e9] {
        let view = Viewport::new(vec2(200.0, 100.0), 1.0).with_insets(Insets::all(bad));
        let mut ctx = Context::default();
        ctx.run(view, 0.0, [], |ctx| {
            run(ctx, |ui| {
                let (all, part) = (ui.ctx.screen(), ui.area());
                assert_eq!(part.intersect(all), part, "{bad}");
                ui.label("Here");
            });
        });
    }
}
