//! What widgets remember between frames, and how they look and sound after a change.

mod common;
mod person;

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::{Event, Key};
use alovira_core::paint::Op;
use alovira_core::{
    Align, Color, Icon, Id, Mark, Rect, Response, Span, Transform, Ui, Vec2, rect, vec2,
};
use alovira_widgets::{
    Accordion, Banner, Breakdown, Button, Carousel, Chart, ColorPicker, ComboBox, Date, DatePicker,
    DateRangePicker, DragValue, Gauge, MultiSelect, ResponseExt, RichText, Slider, StyledText,
    Swipe, TextField, Time, TimePicker, Widgets,
};
use common::Sim;

fn on_page(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    ui.at(Id::new("page"), rect(30.0, 30.0, 420.0, 520.0), content);
}

/// The place of each text that is drawn and can be seen.
fn texts<S>(s: &Sim<S>) -> Vec<(String, Rect)> {
    let draws = s.out.draws.draws.iter().filter(|d| d.opacity > 0.0);
    let text = |op: &Op| match op {
        Op::Text { layout, .. } => Some(layout.text().to_owned()),
        _ => None,
    };
    draws.filter_map(|d| Some((text(&d.op)?, d.reach()))).collect()
}

// ---- Colors and days ----

#[test]
fn a_color_only_changes_when_somebody_changes_it() {
    let odd = Color::rgba(0.5, f32::NAN, 0.5, 1.0);
    for (color, most) in [0xFFFFFE, 0x010000, 0x7F8081, 0xD00001]
        .map(|c| (Color::hex(c), 0))
        .iter()
        .chain(&[(odd, 1)])
    {
        let mut s = Sim::new((*color, 0), |ui, (color, changes)| {
            on_page(ui, |ui| {
                *changes += usize::from(ui.add(ColorPicker::new("Paint", color).inline()).changed);
            });
        });
        s.rests();
        assert!(s.state.1 <= *most, "{color:?} became {:?}", s.state);
        assert!(*most == 1 || s.state.0 == *color);
        assert!(s.state.0.g.is_finite());
    }
}

#[test]
fn a_color_picker_has_a_width_whatever_it_is_given() {
    for width in [f32::NAN, f32::INFINITY, -5.0, 0.0] {
        let mut s = Sim::new((Color::GREEN, width), |ui, (color, width)| {
            let inks = [Color::RED, Color::BLACK];
            let picker = ColorPicker::new("Paint", color).inline().width(*width).palette(&inks);
            on_page(ui, |ui| _ = ui.add(picker));
        });
        s.rests();
    }
}

#[test]
fn days_that_cannot_be_chosen_say_so() {
    let may = |d| Date::new(2027, 5, d).expect("a day in May");
    let mut s = Sim::new(may(12), |ui, day| {
        let may = |d| Date::new(2027, 5, d).expect("a day in May");
        on_page(ui, |ui| _ = DatePicker::new("Start", day).range(may(10)..=may(16)).show(ui));
    });
    let field = s.out.access.as_ref().expect("nodes")[0].rect.center();
    s.click(field);
    let nodes = s.out.access.as_ref().expect("nodes");
    let days: Vec<_> =
        nodes.iter().filter(|n| n.name.contains("May") && n.name.len() > 8).collect();
    let open = days.iter().filter(|n| !n.disabled).count();
    assert!(days.len() >= 31 && (7..=9).contains(&open), "{open} of {}", days.len());
}

#[test]
fn the_ends_of_pages_are_ends() {
    let mut s = Sim::new((0, 3), |ui, (page, count)| {
        on_page(ui, |ui| _ = ui.pagination(page, *count));
    });
    let ends = |s: &Sim<_>| ["Previous page", "Next page"].map(|n| s.find(n).unwrap().disabled);
    for (page, disabled) in [(0, [true, false]), (1, [false; 2]), (2, [false, true])] {
        s.state.0 = page;
        s.idle(2);
        assert_eq!(ends(&s), disabled, "page {page}");
    }
}

// ---- What is remembered, and for whom ----

#[test]
fn a_gauge_moves_on_when_its_text_changes() {
    let mut s = Sim::new(0.2, |ui, v| {
        on_page(ui, |ui| _ = ui.add(Gauge::new(format!("{:.0} km/h", *v * 100.0), *v)));
    });
    let sweep = |s: &Sim<f32>| {
        let mut arcs = s.out.draws.draws.iter().rev();
        arcs.find_map(|d| match d.op {
            Op::Arc { sweep, .. } => Some(sweep),
            _ => None,
        })
    };
    let (id, before) = (s.find("20 km/h").unwrap().id, sweep(&s));
    s.state = 0.8;
    s.idle(2);
    let between = sweep(&s);
    assert_eq!(s.find("80 km/h").map(|n| n.id), Some(id));
    s.rests();
    assert!(before < between && between < sweep(&s), "{before:?} {between:?} {:?}", sweep(&s));
}

/// The list of a program may change while a hand holds one of its items.
#[test]
fn a_dragged_item_stays_in_the_hand_when_the_list_changes() {
    struct List {
        songs: Vec<&'static str>,
        places: Vec<(&'static str, Rect)>,
    }
    let songs = vec!["Rain", "Sun", "Wind"];
    let mut s = Sim::new(List { songs, places: Vec::new() }, |ui, s| {
        s.places.clear();
        on_page(ui, |ui| {
            ui.reorder("songs", &mut s.songs, |ui, song| {
                let place = ui.add(Button::new(*song)).rect;
                s.places.push((*song, place));
            });
        });
    });
    let place = |s: &Sim<List>, song| s.state.places.iter().find(|p| p.0 == song).expect("there").1;
    let rain = place(&s, "Rain").center();
    s.pull(rain, vec2(rain.x, place(&s, "Wind").max.y + 40.0));
    s.idle(20);
    s.state.songs.splice(0..0, ["Snow", "Fog"]);
    s.idle(20);
    let shown = texts(&s);
    for song in ["Snow", "Fog", "Rain", "Sun", "Wind"] {
        assert_eq!(shown.iter().filter(|t| t.0 == song).count(), 1, "{song}");
    }
    // The list grew below the hand, which goes on to its end.
    s.frame([Event::PointerMoved(vec2(rain.x, place(&s, "Wind").max.y + 40.0))]);
    s.idle(20);
    s.frame([Event::PointerUp]);
    s.rests();
    assert_eq!(s.state.songs, ["Snow", "Fog", "Sun", "Wind", "Rain"]);
}

/// Lists often come later than the choice that a program has stored.
#[test]
fn a_choice_is_kept_until_its_list_is_there() {
    type Choose = fn(&mut Ui, &mut usize, &[&'static str]) -> bool;
    let pages: [Choose; 2] = [
        |ui, at, names| ui.segmented(at, names).changed,
        |ui, at, names| {
            let tabs: Vec<_> = names.iter().map(|n| (Icon::Star, *n)).collect();
            ui.tab_bar(at, &tabs).changed
        },
    ];
    for show in pages {
        let names: Vec<&'static str> = Vec::new();
        let mut s = Sim::new((1, names, 0, show), |ui, (at, names, changes, show)| {
            on_page(ui, |ui| *changes += usize::from(show(ui, at, names)));
        });
        s.rests();
        s.state.1 = vec!["Day", "Week"];
        s.rests();
        assert_eq!((s.state.0, s.state.2), (1, 0));
    }
}

#[test]
fn a_menu_does_not_come_back_with_its_page() {
    let mut s = Sim::new(true, |ui, there| {
        on_page(ui, |ui| {
            if *there {
                ui.combo("Size", &mut 0, &["Small", "Huge"]);
            }
        });
    });
    s.click(s.rect("Size").center());
    assert!(s.find("Huge").is_some());
    for there in [false, true] {
        s.state = there;
        s.rests();
        assert!(s.find("Huge").is_none(), "there: {there}");
    }
}

// ---- Places ----

#[test]
fn a_tooltip_follows_its_widget_to_where_that_was_moved() {
    let mut s = Sim::new(vec2(0.0, 0.0), |ui, way| {
        on_page(ui, |ui| {
            ui.space(200.0);
            ui.transformed(Transform::shift(*way), |ui| {
                ui.button("Undo").tooltip(ui, "Takes it back");
            });
        });
    });
    for way in [vec2(0.0, 0.0), vec2(0.0, -225.0), vec2(250.0, 280.0)] {
        s.state = way;
        s.idle(2);
        s.frame([Event::PointerMoved(vec2(790.0, 10.0))]);
        s.idle(30);
        let button = s.rect("Undo");
        s.frame([Event::PointerMoved(button.center())]);
        s.idle(120);
        let shown = texts(&s);
        let tip = shown.iter().find(|t| t.0 == "Takes it back").expect("a tooltip").1;
        let apart = (tip.min.y - button.max.y).max(button.min.y - tip.max.y);
        assert!((0.0..40.0).contains(&apart), "{way:?}: {tip:?} is not beside {button:?}");
    }
}

#[test]
fn a_card_in_a_row_moves_with_what_is_on_it() {
    let mut s = Sim::new([Rect::ZERO; 2], |ui, [card, inside]| {
        ui.row(|ui| {
            ui.allocate(vec2(30.0, 150.0));
            *card = ui.card(|ui| *inside = ui.allocate(vec2(80.0, 30.0))).rect;
        });
    });
    s.rests();
    let [card, inside] = s.state;
    let mut fills = s.out.draws.draws.iter().filter_map(|d| match &d.op {
        Op::Fill { outline, .. } => Some(outline.rect),
        _ => None,
    });
    assert!(card.contains_rect(inside), "{card:?} {inside:?}");
    assert!(fills.any(|r| r == card), "it is drawn where it is");
}

#[test]
fn a_wallpaper_without_a_size_is_still_drawn_somewhere() {
    for size in [Vec2::ZERO, vec2(0.0, 10.0), vec2(f32::NAN, 5.0)] {
        let s = Sim::new(size, |ui, size| {
            let image = ui.ctx.new_image();
            ui.wallpaper(image, *size);
        });
        for d in &s.out.draws.draws {
            if let Op::Image { part, .. } = &d.op {
                assert!(part.min.is_finite() && part.max.is_finite(), "{size:?}: {part:?}");
            }
        }
    }
}

#[test]
fn a_row_that_can_be_swiped_is_known_by_its_focus() {
    let mut s = Sim::new((), |ui, ()| {
        on_page(ui, |ui| {
            let row = Swipe::new("first").action(Icon::Trash, "Remove", Color::RED);
            row.show(ui, |ui| _ = ui.label("A letter"));
        });
    });
    s.key(Key::Tab);
    let focus = s.ctx.focus().expect("something has it");
    assert!(s.out.access.as_ref().expect("nodes").iter().any(|n| n.id == focus));
}

// ---- Letters ----

#[test]
fn words_from_right_to_left_lie_in_their_room() {
    for align in [Align::Start, Align::Center, Align::End] {
        let mut s = Sim::new(align, |ui, align| {
            on_page(ui, |ui| {
                ui.align = *align;
                ui.label("\u{5de}\u{5d9}\u{5dd} \u{5e7}\u{5e8}\u{5d9}\u{5dd}");
                ui.label("\u{645}\u{627}\u{621}\u{2029}water");
            });
        });
        s.idle(2);
        for d in &s.out.draws.draws {
            let Op::Text { origin, layout, .. } = &d.op else { continue };
            let room = Rect::from_min_size(*origin, layout.size).expand(1.0);
            for g in &layout.glyphs {
                let at = *origin + g.position;
                assert!(room.contains(at), "{align:?}: a letter at {at:?} is not in {room:?}");
            }
        }
    }
}

#[test]
fn a_click_finds_its_letter_behind_any_line_end() {
    // In a field with marks, wherever it goes.
    let mut s = Sim::new((StyledText::default(), Rect::ZERO), |ui, (text, place)| {
        on_page(ui, |ui| *place = ui.add(TextField::styled("Diary", text).rows(5)).rect);
    });
    let text = "\u{e40}\u{e0a}\u{e49}\u{e32}\u{2029}\u{e2a}\r\n\u{85}noon";
    s.state.0 = StyledText::with_spans(text, &[Span::new(0..6, Mark::BOLD)]);
    s.idle(2);
    let field = s.state.1;
    for i in 0..240 {
        let step = vec2((i % 20) as f32 * 7.0, (i / 20) as f32 * 8.0);
        s.frame([Event::PointerMoved(field.min + step), Event::PointerDown]);
        s.frame([Event::PointerUp]);
    }
    // A link in the third line, whatever ends the lines before it.
    for end in ["\n", "\r\n"] {
        let mut s = Sim::new((end, Rect::ZERO, None), |ui, (end, place, opened)| {
            on_page(ui, |ui| {
                let from = ui.cursor();
                let text =
                    RichText::new(format!("a{end}b{end}")).link("open", "to:it").push(" now");
                let link = text.show(ui);
                *place = Rect::from_min_max(from, ui.cursor());
                *opened = link.or(opened.take());
            });
        });
        let place = s.state.1;
        s.click(place.min + vec2(8.0, place.height() * 0.8));
        assert_eq!(s.state.2.as_deref(), Some("to:it"), "{end:?}");
    }
}

// ---- A slow computer, where much happens between two frames ----

#[test]
fn quick_hands_change_only_what_they_meant() {
    let mut s = Sim::new((8.0, Rect::ZERO), |ui, (n, place)| {
        on_page(ui, |ui| *place = ui.add(DragValue::new("Zoom", n).speed(2.0)).rect);
    });
    let there = s.state.1.center();
    s.frame([Event::PointerMoved(there + vec2(150.0, 90.0))]);
    s.frame([Event::PointerMoved(there), Event::PointerDown]);
    s.frame([Event::PointerUp]);
    assert_eq!(s.state.0, 8.0, "it came from far away, and was only pressed");

    let mut s = Sim::new((0.5, Rect::ZERO), |ui, (n, place)| {
        on_page(ui, |ui| *place = ui.add(Slider::new("Zoom", n, 0.0..=1.0)).rect);
    });
    let track = s.state.1;
    for (to, n) in [(track.min.x - 20.0, 0.0), (track.max.x + 20.0, 1.0)] {
        s.frame([Event::PointerMoved(track.center())]);
        s.frame([Event::PointerDown]);
        s.frame([Event::PointerMoved(vec2(to, track.center().y)), Event::PointerUp]);
        s.idle(1);
        assert_eq!(s.state.0, n);
    }
}

// ---- What widgets tell ----

/// Shows widgets that open or hold something. Returns their responses.
fn tellers(ui: &mut Ui, s: &mut (usize, Option<usize>, bool)) -> Vec<Response> {
    let sizes = ["Small", "Large"];
    let mut day = Date::new(2026, 5, 4).unwrap();
    let mut time = Time::new(7, 30).unwrap();
    vec![
        ui.combo("Size", &mut s.0, &sizes),
        ui.add(ComboBox::new("Long", &mut s.0, &sizes)),
        ui.add(MultiSelect::new("Many", &mut vec![1], &sizes)),
        ui.add(DatePicker::new("Day", &mut day)),
        ui.add(DateRangePicker::new("Days", &mut (day, day))),
        ui.add(TimePicker::new("Time", &mut time)),
        ui.pagination(&mut s.0, 2),
        ui.nav_list(&mut s.0, &[(Icon::Home, "Home"), (Icon::User, "Me")]),
        ui.reorder("order", &mut vec![1, 2], |ui, i| _ = ui.label(i.to_string())),
        Accordion::new(&mut s.1).show(ui, &sizes, |ui, _| _ = ui.label("Inside")),
        ui.add(Banner::info("News").dismissible(&mut s.2)),
        Carousel::new("Pages", &mut s.0, 2).height(50.0).show(ui, |_, _| ()),
    ]
}

#[test]
fn every_widget_tells_its_place() {
    let mut s = Sim::new((0, Some(0), true), |ui, s| {
        ui.at(Id::new("all"), rect(20.0, 0.0, 500.0, 2000.0), |ui| {
            let mut end = 0.0;
            for (i, r) in tellers(ui, s).iter().enumerate() {
                assert!(r.rect.min.x >= 20.0 && r.rect.max.x <= 520.5, "{i}: {:?}", r.rect);
                assert!(r.rect.width() > 60.0 && r.rect.height() > 20.0, "{i}: {:?}", r.rect);
                assert!(r.rect.min.y >= end, "{i} begins in the one before: {:?}", r.rect);
                assert!(!r.changed && !r.clicked, "{i}: nobody did anything");
                end = r.rect.max.y;
            }
        });
    });
    s.idle(60);
    s.state.2 = false;
    s.page = |ui, s| {
        let r = ui.add(Banner::info("News").dismissible(&mut s.2));
        assert_eq!((r.rect.size(), r.clicked), (vec2(0.0, 0.0), false));
    };
    s.idle(2);
}

#[test]
fn a_choice_can_have_a_tooltip_and_tells_a_change_once() {
    let mut s = Sim::new((0, 0), |ui, (size, changes)| {
        on_page(ui, |ui| {
            let r = ui.combo("Size", size, &["Small", "Large"]).tooltip(ui, "Of the pot");
            *changes += u32::from(r.changed());
        });
    });
    let button = s.rect("Size").center();
    s.frame([Event::PointerMoved(button)]);
    s.idle(120);
    assert!(texts(&s).iter().any(|t| t.0 == "Of the pot"));
    s.click(button);
    s.idle(30);
    s.click(s.rect("Large").center());
    s.idle(30);
    assert_eq!(s.state, (1, 1));
    s.click(button);
    s.idle(30);
    let large = |n: &&AccessNode| n.name == "Large" && n.role == Role::MenuItem;
    let same = s.out.access.iter().flatten().find(large).expect("the menu is open").rect;
    s.click(same.center());
    s.idle(30);
    assert_eq!(s.state, (1, 1), "the same one again changes nothing");
}

#[test]
fn a_field_accepts_what_a_closure_says() {
    let mut s = Sim::new((String::new(), "abc".to_owned()), |ui, (text, allowed)| {
        on_page(ui, |ui| {
            let field = TextField::new("Code", text).accept(|c| allowed.contains(c));
            ui.add(field);
        });
    });
    s.click(s.rect("Code").center());
    s.frame([Event::Text("cXab9".into())]);
    assert_eq!(s.state.0, "cab");
    s.state.1 = "9".into();
    s.frame([Event::Text("a9".into())]);
    assert_eq!(s.state.0, "cab9");
}

/// The old names do the same until they go.
#[test]
#[allow(deprecated)]
fn old_names_still_work() {
    let mut s = Sim::new(0, |ui, clicks| {
        on_page(ui, |ui| {
            *clicks += u32::from(ui.link("Old").clicked());
            ui.add(Button::new("Red").tinted(Color::RED));
            ui.add(Chart::new("Load").line("All", &[1.0, 2.0]).color(Color::RED));
            ui.add(Breakdown::new("Costs").part("Rent", 1.0).color(Color::RED));
            assert_eq!(ui.ctx.reveal(), ui.ctx.scroll_target());
        });
    });
    s.click(s.rect("Old").center());
    assert_eq!(s.state, 1);
}
