//! What all widgets take from the theme: colors, corners, words and fonts.

mod common;

use alovira_core::paint::{Op, Paint};
use alovira_core::{Color, Context, Corners, Icon, Surface, Theme, Ui, Words, vec2};
use alovira_widgets::{
    Banner, Bubble, Button, Chip, Column, ComboBox, DataGrid, Date, DatePicker, Pane, Setting,
    Split, Swipe, TextField, Time, TimePicker, Widgets, Window,
};
use common::Sim;

struct Page {
    text: String,
    styled: alovira_widgets::StyledText,
    number: u32,
    page: usize,
    side: f32,
    shown: bool,
    choice: usize,
    date: Date,
    time: Time,
}

fn new_page() -> Page {
    Page {
        text: "abc".into(),
        styled: alovira_widgets::StyledText::new("abc"),
        number: 3,
        page: 4,
        side: 200.0,
        shown: true,
        choice: 0,
        date: Date::new(2026, 12, 21).expect("a day"),
        time: Time::new(9, 30).expect("a time"),
    }
}

fn show(ui: &mut Ui, p: &mut Page) {
    ui.add(TextField::styled("1", &mut p.styled).rows(3));
    ui.search_field("2", &mut p.text);
    ui.search_field("17", &mut String::new());
    ui.stepper("3", &mut p.number, 0..=9);
    ui.pagination(&mut p.page, 9);
    ui.add(Chip::new("4").removable());
    ui.progress(0.4);
    Banner::success("5").dismissible(&mut p.shown).show(ui);
    ComboBox::new("c", &mut p.choice, &["7", "8"]).show(ui);
    DatePicker::new("d", &mut p.date).show(ui);
    TimePicker::new("t", &mut p.time).show(ui);
    ui.at(ui.id().with("grid"), alovira_core::rect(400.0, 0.0, 300.0, 120.0), |ui| {
        DataGrid::new("11", &[Column::new("12")]).height(100.0).show(ui, 0, |_| "".into());
    });
    ui.at(ui.id().with("split"), alovira_core::rect(400.0, 200.0, 390.0, 90.0), |ui| {
        Split::new("13", &mut p.side).show(ui, |ui, pane| {
            if pane == Pane::First {
                ui.label("14");
            }
        });
    });
    let mut open = true;
    Window::new("15").position(vec2(420.0, 320.0)).open(&mut open).show(ui, |ui| ui.label("16"));
}

/// Everything that is written or said on the page.
fn said(words: &'static Words) -> Vec<String> {
    let mut ctx = Context::default();
    ctx.theme.words = words;
    ctx.set_accessibility(true);
    let mut s = Sim::start(ctx, 1, new_page(), show);
    let mut all = Vec::new();
    // Once as it is, and once for each button that opens something.
    for name in ["", "c", "d", "t"] {
        if !name.is_empty() {
            let nodes = s.out.access.clone().unwrap_or_default();
            let node = nodes.iter().find(|n| n.name == name).expect("a button");
            s.click(node.rect.center());
        }
        s.idle(60);
        all.extend(s.out.access.iter().flatten().map(|n| n.name.clone()));
        all.extend(s.out.draws.draws.iter().filter_map(|d| match &d.op {
            Op::Text { layout, .. } => Some(layout.text().to_owned()),
            _ => None,
        }));
        let away = alovira_core::input::Key::Escape;
        s.frame([alovira_core::input::Event::Key(away)]);
        s.idle(60);
    }
    all
}

#[test]
fn widgets_speak_the_language_of_the_theme() {
    let english = |t: &String| t.chars().filter(char::is_ascii_alphabetic).count() > 3;
    let (en, th) = (said(&Words::ENGLISH), said(&Words::THAI));
    for word in ["Search", "Nothing here", "Close", "Fold", "Next page", "Bold", "Hour", "Divider"]
    {
        assert!(
            en.iter().any(|t| t == word),
            "{word} is on the page, or it proves nothing: {en:?}"
        );
    }
    let left: Vec<_> = th.iter().filter(|t| english(t)).collect();
    assert!(left.is_empty(), "still English: {left:?}");
    assert!(th.iter().any(|t| t == "ธันวาคม 2569"), "{th:?}");
}

#[test]
fn a_language_that_changes_keeps_what_the_user_does() {
    let mut s = Sim::start(Context::default(), 1, new_page(), |ui, p| {
        ui.stepper("n", &mut p.number, 0..=9);
    });
    let plus = |s: &Sim<Page>| {
        s.out.draws.draws.iter().find_map(|d| match d.op {
            Op::Icon { rect, icon: Icon::Plus, .. } => Some(rect.center()),
            _ => None,
        })
    };
    let at = plus(&s).expect("a plus");
    use alovira_core::input::Event;
    s.frame([Event::PointerMoved(at)]);
    s.frame([Event::PointerDown]);
    s.ctx.theme.words = &Words::THAI;
    s.idle(1);
    s.frame([Event::PointerUp]);
    assert_eq!(s.state.number, 4);
}

#[test]
fn messages_have_the_colors_of_the_theme() {
    let mut ctx = Context::default();
    let own = [0x112233, 0x223344, 0x334455, 0x445566].map(Color::hex);
    [ctx.theme.info, ctx.theme.success, ctx.theme.warning, ctx.theme.danger] = own;
    let s = Sim::start(ctx, 1, (), |ui, ()| {
        for b in [Banner::info("a"), Banner::success("b"), Banner::warning("c"), Banner::error("d")]
        {
            b.show(ui);
        }
        ui.toggle("on", &mut true);
    });
    let has = |c: Color| {
        let same = |f: &Color| (f.r, f.g, f.b) == (c.r, c.g, c.b);
        let mut fills = s.out.draws.draws.iter().filter_map(|d| match &d.op {
            Op::Fill { paint: Paint::Solid(f), .. } => Some(f),
            _ => None,
        });
        fills.any(same)
    };
    assert!(own.into_iter().all(has));
}

#[test]
fn what_lies_on_a_bright_color_is_dark() {
    let mut ctx = Context::default();
    let bright = Color::YELLOW;
    ctx.theme.accent = bright;
    let mut s = Sim::start(ctx, 60, new_page(), |ui, p| {
        let parts = |ui: &mut Ui| {
            ui.prominent_button("Go");
            ui.add(Button::new("Own").tinted(Color::YELLOW).icon(Icon::Star));
            ui.checkbox("Check", &mut true);
            ui.radio("Pick", &mut 1, 1);
        };
        parts(ui);
        ui.on_surface(Surface::glass(0.0), parts);
        ui.markdown("- [x] Done");
        Setting::new("Set").icon(Icon::Star, Color::YELLOW).show(ui, |_| ());
        ui.pagination(&mut p.page, 9);
        ui.steps(&["One", "Two", "Three"], 1);
        DatePicker::new("Day", &mut p.date).show(ui);
        Bubble::new("Bubble", Icon::Star).tinted(Color::YELLOW).show(ui, |ui| ui.label("x"));
        ui.at(ui.id().with("split"), alovira_core::rect(500.0, 20.0, 200.0, 60.0), |ui| {
            ui.split_button(Icon::Plus, &[(Icon::Star, Color::YELLOW)]);
        });
        ui.at(ui.id().with("swipe"), alovira_core::rect(400.0, 100.0, 300.0, 60.0), |ui| {
            let row = Swipe::new("row").action(Icon::Star, "Mark", Color::YELLOW);
            row.show(ui, |ui| ui.reserve(vec2(300.0, 60.0)));
        });
    });
    let day = s.out.draws.draws.iter().find_map(|d| match &d.op {
        Op::Text { origin, layout, .. } if layout.text().contains("2026") => Some(*origin),
        _ => None,
    });
    let bright_ink = |s: &Sim<Page>| {
        let ink = |op: &Op| match op {
            Op::Text { color, layout, .. } => Some((*color, layout.text().to_owned())),
            Op::Icon { color, icon, .. } => Some((*color, icon.label().to_owned())),
            Op::Line { color, .. } => Some((*color, "a line".into())),
            Op::Fill { outline, paint: Paint::Solid(c) } if outline.rect.width() < 9.0 => {
                Some((*c, "a dot".into()))
            }
            _ => None,
        };
        let all = s.out.draws.draws.iter().filter_map(|d| ink(&d.op));
        all.filter(|(c, _)| c.luma() * c.a > 0.9).map(|i| i.1).collect::<Vec<_>>()
    };
    assert_eq!(bright_ink(&s), [""; 0]);
    s.click(vec2(526.0, 46.0));
    assert_eq!(bright_ink(&s), [""; 0], "the drops of a split button");
    s.pull(vec2(650.0, 130.0), vec2(500.0, 130.0));
    assert_eq!(bright_ink(&s), [""; 0], "the actions of a row");
    s.frame([alovira_core::input::Event::PointerUp]);
    s.click(day.expect("the date") + vec2(4.0, 4.0));
    assert_eq!(bright_ink(&s), [""; 0], "the chosen day");
}

#[test]
fn a_theme_can_be_square() {
    let round = |roundness: f32| {
        let mut ctx = Context::default();
        ctx.theme = Theme { roundness, ..Theme::default() };
        let s = Sim::start(ctx, 1, new_page(), |ui, p| {
            ui.button("a");
            ui.add(TextField::new("b", &mut p.text));
            ui.card(|ui| ui.label("c"));
            Banner::info("d").show(ui);
            ui.segmented(&mut p.choice, &["e", "f"]);
            ComboBox::new("g", &mut p.choice, &["h"]).show(ui);
            // Its corners were chosen by the program.
            ui.add(alovira_widgets::Button::new("i").corners(9.0));
        });
        let mut radii = Vec::new();
        for d in &s.out.draws.draws {
            match &d.op {
                Op::Fill { outline, .. } => radii.push(outline.curve().0.x),
                Op::Glass(g) => radii.extend(g.shapes.iter().map(|(o, _)| o.curve().0.x)),
                _ => {}
            }
        }
        radii.into_iter().filter(|r| *r > 0.0).collect::<Vec<f32>>()
    };
    let own = Corners::from(9.0).curve(vec2(50.0, 36.0)).0.x;
    assert_eq!(round(0.0), [own], "only the one that the program chose");
    assert!(round(1.0).len() >= 7);
    assert_eq!(round(1.0), round(f32::NAN));
}
