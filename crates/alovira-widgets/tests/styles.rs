//! Every ready-made style: what it draws, and that everything still works in it.

mod common;
mod person;

use alovira_core::input::Key;
use alovira_core::paint::Op;
use alovira_core::{
    Corners, FieldForm, Finish, Icon, Part, PartLook, Parts, Style, Theme, Ui, rect, vec2,
};
use alovira_widgets::{
    Button, ColorPicker, ComboBox, MenuButton, MenuItem, RangeSlider, SpeedDial, TabBar, Tabs,
    TextField, Tree, Widgets, Window,
};
use common::Sim;

#[derive(Default)]
struct Page {
    on: bool,
    part: usize,
    page: usize,
    choice: usize,
    level: f32,
    ends: (f32, f32),
    number: u32,
    text: String,
    leaf: Option<u8>,
}

fn show(ui: &mut Ui, p: &mut Page) {
    const PAGES: [(Icon, &str); 3] =
        [(Icon::Home, "Home"), (Icon::Star, "Best"), (Icon::Gear, "More")];
    ui.at(ui.id().with("left"), rect(10.0, 10.0, 360.0, 500.0), |ui| {
        ui.toggle("Switch", &mut p.on);
        ui.segmented(&mut p.part, &["One", "Two"]);
        ui.slider("Level", &mut p.level, 0.0..=1.0);
        ui.add(RangeSlider::new("Ends", &mut p.ends, 0.0..=1.0));
        ui.stepper("Number", &mut p.number, 0..=9);
        ui.add(TextField::new("Text", &mut p.text));
        ComboBox::new("Choice", &mut p.choice, &["Red", "Green", "Blue"]).show(ui);
        ui.add(Tabs::new(&mut p.page).tab("First").tab("Second"));
        ui.add(ColorPicker::new("Color", &mut { ui.ctx.theme.accent }));
    });
    ui.at(ui.id().with("right"), rect(400.0, 10.0, 380.0, 500.0), |ui| {
        ui.card(|ui| {
            ui.label("A card");
            ui.add(Button::new("Press"));
        });
        MenuButton::new("Menu").show(ui, |ui| ui.add(MenuItem::new("Entry")));
        Tree::new("Tree").height(90.0).show(ui, &mut p.leaf, |t| {
            t.leaf(1, Icon::Leaf, "Leaf");
            t.leaf(2, Icon::Leaf, "Other");
        });
        SpeedDial::new("Dial", Icon::Plus).action(Icon::Star, "Add").show(ui);
    });
    Window::new("Window").position(vec2(420.0, 330.0)).show(ui, |ui| ui.label("Inside"));
    TabBar::new(&mut p.page, &PAGES).center(vec2(200.0, 560.0)).show(ui);
}

fn wearing(style: &Style, dark: bool) -> Sim<Page> {
    let mut s = Sim::new(Page::default(), show);
    s.ctx.theme = if dark { Theme::dark() } else { Theme::default() }.styled(style);
    s.rests();
    s
}

fn glass(s: &Sim<Page>) -> usize {
    s.out.draws.draws.iter().filter(|d| matches!(d.op, Op::Glass(_))).count()
}

#[test]
fn only_glass_draws_glass() {
    assert!(glass(&wearing(&Style::GLASS, false)) > 5, "or the others prove nothing");
    for style in &Style::ALL[1..] {
        for dark in [false, true] {
            let mut s = wearing(style, dark);
            assert_eq!(glass(&s), 0, "{} at rest", style.name);
            for name in ["Menu", "Choice", "Dial", "Color"] {
                s.click(s.rect(name).center());
                assert_eq!(glass(&s), 0, "{} with {name} open", style.name);
                s.key(Key::Escape);
            }
            for name in ["Level", "Switch", "Two"] {
                let at = s.rect(name).center();
                s.pull(at, at + vec2(12.0, 0.0));
                assert_eq!(glass(&s), 0, "{} while {name} is held", style.name);
                s.frame([alovira_core::input::Event::PointerUp]);
                s.idle(60);
            }
            s.rests();
        }
    }
}

#[test]
fn controls_work_in_every_style() {
    for style in &Style::ALL {
        let mut s = wearing(style, false);
        s.click(s.rect("Switch").center());
        assert!(s.state.on, "{}", style.name);
        s.click(s.rect("Two").center());
        assert_eq!(s.state.part, 1, "{}", style.name);
        s.click(s.rect("Second").center());
        assert_eq!(s.state.page, 1, "{}", style.name);
        s.click(s.rect("More").center());
        assert_eq!(s.state.page, 2, "{}", style.name);
        s.click(s.rect("Choice").center());
        s.click(s.rect("Blue").center());
        assert_eq!(s.state.choice, 2, "{}", style.name);
        s.click(s.rect("Other").center());
        assert_eq!(s.state.leaf, Some(2), "{}", style.name);
        s.rests();
    }
}

/// The shapes that are filled or lined and have round corners, but for dots and small signs.
fn round_ones(s: &Sim<Page>) -> Vec<String> {
    let all = s.out.draws.draws.iter().filter_map(|d| match &d.op {
        Op::Fill { outline, .. } | Op::Stroke { outline, .. } => Some(outline),
        _ => None,
    });
    let large = all.filter(|o| o.rect.width().min(o.rect.height()) > 19.0);
    large
        .filter(|o| {
            o.corners != Corners::Sharp
                && !matches!(o.corners, Corners::Round(r) | Corners::Smooth(r) if r < 0.01)
        })
        .map(|o| format!("{o:?}"))
        .collect()
}

#[test]
fn square_styles_have_square_corners() {
    for style in [Style::EDITORIAL, Style::TERMINAL] {
        let mut s = wearing(&style, false);
        s.key(Key::Escape);
        let round = round_ones(&s);
        assert!(round.is_empty(), "{}: {round:#?}", style.name);
    }
}

#[test]
fn a_dense_style_takes_less_room() {
    let height = |style: &Style, name: &str| wearing(style, false).rect(name).height();
    for name in ["Switch", "Leaf"] {
        assert!(height(&Style::COMPACT, name) < height(&Style::GLASS, name), "{name}");
        assert!(height(&Style::EDITORIAL, name) > height(&Style::GLASS, name), "{name}");
    }
}

#[test]
fn odd_numbers_in_a_theme_do_no_harm() {
    for odd in [f32::NAN, f32::INFINITY, -4.0, 0.0, 1e9] {
        let mut s = Sim::new(Page::default(), show);
        let t = &mut s.ctx.theme;
        (t.density, t.pill_roundness, t.fields) = (odd, odd, FieldForm::Line);
        for m in [&mut t.regular, &mut t.clear, &mut t.thick, &mut t.lens] {
            let ink = alovira_core::Color::BLACK;
            m.finish = Finish::flat(ink, ink).bordered(odd, ink, ink);
        }
        s.rests();
        assert!(s.out.draws.draws.iter().all(|d| d.reach().min.x.is_finite()), "{odd}");
    }
}

#[test]
fn a_pill_is_as_round_as_the_theme_says() {
    let mut t = Theme::default();
    let size = vec2(40.0, 20.0);
    assert_eq!(t.pill(size), Corners::Capsule);
    t.pill_roundness = 0.5;
    assert_eq!(t.pill(size), Corners::Round(5.0));
}

#[test]
fn a_kind_of_widget_can_look_different() {
    let ink = alovira_core::Color::hex(0x123456);
    let own = Finish::flat(ink, ink);
    let shapes = |s: &Sim<Page>| {
        let is = |d: &&alovira_core::paint::Draw| match &d.op {
            Op::Fill { paint: alovira_core::Paint::Solid(c), .. } => *c == ink,
            _ => false,
        };
        s.out.draws.draws.iter().filter(is).map(|d| d.op.reach()).collect::<Vec<_>>()
    };
    let look = PartLook::USUAL.made_of(own).round(0.0);
    for (part, name) in [
        (Part::Card, "A card"),
        (Part::Field, "Text"),
        (Part::Window, "Inside"),
        (Part::Button, "Menu"),
    ] {
        let mut s = wearing(&Style::FLAT, false);
        assert!(shapes(&s).is_empty());
        s.ctx.theme.parts = Parts::USUAL.with(part, look);
        s.rests();
        let at = s.rect(name).center();
        assert!(shapes(&s).iter().any(|r| r.contains(at)), "{part:?}");
    }
    let mut s = wearing(&Style::FLAT, false);
    s.ctx.theme.parts = Parts::USUAL.with(Part::Menu, look);
    s.rests();
    assert!(shapes(&s).is_empty());
    s.click(s.rect("Menu").center());
    let at = s.rect("Entry").center();
    assert!(shapes(&s).iter().any(|r| r.contains(at)));
}
