//! Windows that are read from the right.

mod common;

use alovira_core::input::{Event, Key, Touch};
use alovira_core::paint::Op;
use alovira_core::{Context, Rect, Ui, Vec2, rect, vec2};
use alovira_widgets::{QrCode, Scroll, TextField, Widgets};
use common::{Sim, VIEWPORT};

fn start<S>(right_to_left: bool, state: S, page: fn(&mut Ui, &mut S)) -> Sim<S> {
    let mut ctx = Context::default();
    ctx.theme.right_to_left = right_to_left;
    ctx.set_accessibility(true);
    Sim::start(ctx, 30, state, page)
}

fn in_mirror(r: Rect) -> Rect {
    let w = VIEWPORT.size.x;
    rect(w - r.max.x, r.min.y, r.width(), r.height())
}

fn near(a: Rect, b: Rect) -> bool {
    a.min.distance(b.min) < 0.51 && a.max.distance(b.max) < 0.51
}

/// Where a widget is in the window, by its name.
fn place<S>(s: &Sim<S>, name: &str) -> Rect {
    let nodes = s.out.access.as_ref().unwrap();
    nodes.iter().find(|n| n.name == name).unwrap_or_else(|| panic!("no {name}")).rect
}

#[derive(Default)]
struct Form {
    text: String,
    on: bool,
    part: f32,
    clicks: [u32; 2],
}

fn form(ui: &mut Ui, s: &mut Form) {
    ui.padded(20.0, |ui| {
        ui.heading("Title");
        ui.row(|ui| {
            s.clicks[0] += u32::from(ui.button("First").clicked());
            s.clicks[1] += u32::from(ui.button("Another").clicked());
        });
        ui.checkbox("Check", &mut s.on);
        ui.slider("Part", &mut s.part, 0.0..=1.0);
        ui.add(TextField::new("Name", &mut s.text));
    });
}

#[test]
fn everything_is_on_the_other_side_and_works_there() {
    let usual = start(false, Form::default(), form);
    let mut s = start(true, Form::default(), form);
    for name in ["Title", "First", "Another", "Check", "Part", "Name"] {
        let (a, b) = (place(&usual, name), place(&s, name));
        assert!(near(in_mirror(a), b), "{name}: {a:?} and {b:?}");
    }
    assert!(place(&s, "First").min.x > place(&s, "Another").max.x);
    s.click(place(&s, "First").center());
    s.click(place(&s, "Another").center());
    s.click(place(&s, "Check").center());
    assert_eq!((s.state.clicks, s.state.on), ([1, 1], true));
}

#[test]
fn a_slider_grows_to_the_left() {
    let mut s = start(true, Form::default(), form);
    let track = place(&s, "Part");
    let at = |part: f32| vec2(track.max.x - part * track.width(), track.center().y);
    s.drag(at(0.02), at(0.75));
    assert!((0.6..0.9).contains(&s.state.part), "{}", s.state.part);
    let before = s.state.part;
    let nodes = s.out.access.as_ref().unwrap();
    let id = nodes.iter().find(|n| n.name == "Part").unwrap().id;
    s.ctx.set_focus(Some(id));
    s.idle(1);
    s.frame([Event::Key(Key::Left)]);
    assert!(s.state.part > before, "the arrow goes where it points");
    s.frame([Event::Key(Key::Right)]);
    assert!((s.state.part - before).abs() < 1e-4);
}

/// Letters in their order, and where the first and the last one stand in the window.
#[test]
fn text_reads_as_usual() {
    let mut s = start(true, Form { text: "abcdef".into(), ..Form::default() }, form);
    s.click(place(&s, "Name").center());
    let origin = |s: &Sim<Form>| {
        let texts = s.out.draws.draws.iter().filter_map(|d| match &d.op {
            Op::Text { origin, layout, angle, .. } if layout.text() == s.state.text => {
                assert_eq!(*angle, 0.0);
                Some((*origin, layout.size.x, layout.glyphs.clone()))
            }
            _ => None,
        });
        texts.last().unwrap()
    };
    let (at, width, glyphs) = origin(&s);
    assert!(glyphs.windows(2).all(|g| g[0].position.x < g[1].position.x));
    let field = place(&s, "Name");
    let middle = field.center().x;
    assert!(at.x > middle && at.x + width < field.max.x, "{at:?} {width} {field:?}");
    // The caret goes where the user clicks and where the arrows point.
    let y = field.center().y;
    s.click(vec2(at.x + 1.0, y));
    assert!((s.out.text_caret.unwrap().min.x - at.x).abs() < 2.0, "before the a");
    s.frame([Event::Key(Key::Right)]);
    let after = s.out.text_caret.unwrap().min.x;
    assert!(after > at.x + 3.0, "behind the a");
    s.frame([Event::Text("X".into())]);
    assert_eq!(s.state.text, "aXbcdef");
    s.frame([Event::Key(Key::Left), Event::Key(Key::Left), Event::Text("Y".into())]);
    s.idle(3);
    assert_eq!(s.state.text, "YaXbcdef");
    // What is written at the end stays inside, also a space.
    s.frame([Event::Key(Key::End), Event::Text("   ".into())]);
    s.idle(5);
    assert!(field.contains(s.out.text_caret.unwrap().center()));
}

#[test]
fn arrows_follow_the_eye_in_hebrew_everywhere() {
    for right_to_left in [false, true] {
        let text = "\u{5d0}\u{5d1}\u{5d2}";
        let mut s = start(right_to_left, Form { text: text.into(), ..Form::default() }, form);
        s.click(place(&s, "Name").center());
        s.frame([Event::Key(Key::Home)]);
        s.frame([Event::Key(Key::Left)]);
        s.frame([Event::Text("\u{5d3}".into())]);
        assert_eq!(s.state.text, "\u{5d0}\u{5d3}\u{5d1}\u{5d2}", "{right_to_left}");
    }
}

/// The squares of a code, from the left end of it.
fn squares(s: &Sim<()>) -> Vec<Rect> {
    let fills = s.out.draws.draws.iter().filter_map(|d| match d.op {
        Op::Fill { outline, .. } if outline.rect.width() < 200.0 => Some(outline.rect),
        _ => None,
    });
    let fills: Vec<Rect> = fills.collect();
    let left = fills.iter().map(|r| r.min.x).fold(f32::MAX, f32::min);
    let mut fills: Vec<Rect> = fills.iter().map(|r| r.translate(vec2(-left, 0.0))).collect();
    fills.sort_by(|a, b| (a.min.y, a.min.x).partial_cmp(&(b.min.y, b.min.x)).unwrap());
    fills
}

#[test]
fn a_code_is_not_mirrored() {
    let page = |ui: &mut Ui, (): &mut ()| _ = ui.add(QrCode::new("Code", "https://example.com"));
    let (usual, other) = (squares(&start(false, (), page)), squares(&start(true, (), page)));
    assert!(usual.len() > 20 && usual.len() == other.len());
    assert!(usual.iter().zip(&other).all(|(a, b)| near(*a, *b)));
}

#[test]
fn what_stays_left_to_right_works_and_tells_its_place() {
    let page = |ui: &mut Ui, seen: &mut (Rect, u32, Option<Vec2>)| {
        let r = ui.widget_from_left(|ui| {
            ui.row(|ui| {
                let first = ui.button("One");
                ui.button("Two and more");
                first
            })
            .inner
        });
        (seen.0, seen.2) = (r.rect, r.pointer);
        seen.1 += u32::from(r.clicked());
    };
    let mut s = start(true, (Rect::ZERO, 0, None), page);
    assert!(place(&s, "One").max.x < place(&s, "Two and more").min.x);
    let at = place(&s, "One").center();
    s.click(at);
    assert_eq!(s.state.1, 1);
    // Around it the window is still described in the mirror.
    assert!(near(in_mirror(s.state.0), place(&s, "One")));
    assert!((s.state.2.unwrap().x - (VIEWPORT.size.x - at.x)).abs() < 0.01);
}

#[test]
fn the_wheel_goes_to_the_other_side() {
    let page = |ui: &mut Ui, first: &mut Rect| {
        Scroll::horizontal().show(ui, |ui| {
            ui.row(|ui| {
                (0..40).for_each(|i| {
                    let r = ui.button(format!("Button {i}"));
                    if i == 0 {
                        *first = r.rect;
                    }
                })
            });
        });
    };
    let mut s = start(true, Rect::ZERO, page);
    let before = place(&s, "Button 0");
    s.frame([Event::PointerMoved(vec2(400.0, before.center().y)), Event::Scroll(vec2(120.0, 0.0))]);
    s.idle(60);
    let after = place(&s, "Button 0");
    assert!(after.min.x > before.min.x + 60.0, "{before:?} {after:?}");
}

/// A program may change it at any time, such as with the language.
#[test]
fn it_changes_while_the_program_runs() {
    let mut s = start(false, Form::default(), form);
    let usual = place(&s, "First");
    s.ctx.theme.right_to_left = true;
    s.idle(30);
    assert!(near(place(&s, "First"), in_mirror(usual)));
    s.ctx.theme.right_to_left = false;
    s.idle(30);
    assert!(near(place(&s, "First"), usual));
}

/// What a finger scrolls stays below it.
#[test]
fn a_finger_takes_the_page_along() {
    for right_to_left in [false, true] {
        let mut s = start(right_to_left, (), |ui, ()| {
            Scroll::horizontal().show(ui, |ui| {
                ui.row(|ui| (0..40).for_each(|i| _ = ui.button(format!("Button {i}"))));
            });
        });
        // Away from the side where the page begins.
        let way = if right_to_left { 4.0 } else { -4.0 };
        let before = place(&s, "Button 0");
        let from = vec2(400.0, before.center().y);
        s.frame([Event::Touch(Touch::Down, from)]);
        for i in 1..=30 {
            s.frame([Event::Touch(Touch::Moved, from + vec2(way * i as f32, 0.0))]);
        }
        let moved = place(&s, "Button 0").min.x - before.min.x;
        assert!(moved * way.signum() > 60.0, "{right_to_left}: {moved}");
    }
}

#[test]
fn the_inspector_sees_what_the_pointer_is_on() {
    for mirrored in [false, true] {
        let mut s = start(mirrored, Form::default(), form);
        s.ctx.set_inspecting(true);
        let first = place(&s, "First");
        s.frame([Event::PointerMoved(first.center())]);
        s.idle(2);
        let ops = || s.out.draws.draws.iter().map(|d| &d.op);
        let tells = |op: &Op| matches!(op, Op::Text { layout, .. } if layout.text().starts_with("Button \"First\""));
        assert!(ops().any(tells), "{mirrored}");
        let around =
            |op: &Op| matches!(op, Op::Stroke { outline, .. } if near(outline.rect, first));
        assert!(ops().any(around), "{mirrored}");
    }
}
