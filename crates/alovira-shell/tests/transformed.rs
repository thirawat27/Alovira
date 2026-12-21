//! What is turned and scaled is drawn that way, with everything a widget is made of.

use alovira_core::paint::{Mask, Op, Outline, Paint};
use alovira_core::{
    Align, Color, Corners, Icon, Insets, Material, TextStyle, Transform, Ui, Vec2, Weight, rect,
    vec2,
};
use alovira_shell::{Headless, Picture};
use alovira_widgets::{Scroll, Widgets};

const SIDE: u32 = 240;

fn picture(mut page: impl FnMut(&mut Ui)) -> Option<Picture> {
    let Ok(mut h) = Headless::new(SIDE, SIDE, 1.0) else {
        eprintln!("skipped: no graphics card");
        return None;
    };
    h.settle(&mut page, 2.0);
    Some(h.picture())
}

/// Mean and largest difference of what `a` shows at a place and `b` at the place that `to` gives.
fn difference(a: &Picture, b: &Picture, to: impl Fn(u32, u32) -> (u32, u32)) -> (f32, u8) {
    let (mut sum, mut most) = (0.0, 0);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let (u, v) = to(x, y);
            let (p, q) = (a.pixel(x, y).expect("inside"), b.pixel(u, v).expect("inside"));
            for i in 0..3 {
                let d = p[i].abs_diff(q[i]);
                sum += f32::from(d);
                most = most.max(d);
            }
        }
    }
    (sum / (SIDE * SIDE * 3) as f32, most)
}

/// Shapes of every kind, without anything that lights or shadows fall on from one side.
fn shapes(ui: &mut Ui) {
    let area = ui.allocate(vec2(120.0, 80.0));
    let at = |x: f32, y: f32, w: f32, h: f32| rect(x, y, w, h).translate(area.min);
    let mut p = ui.painter();
    p.fill(at(0.0, 0.0, 120.0, 80.0), 20.0, Color::hex(0x3355AA));
    p.fill(at(10.0, 10.0, 30.0, 20.0), Corners::Round(6.0), Color::hex(0xDD8833));
    p.stroke(at(50.0, 8.0, 40.0, 24.0), Corners::Round(8.0), 3.0, Color::WHITE);
    p.line(area.min + vec2(10.0, 70.0), area.min + vec2(50.0, 45.0), 3.0, Color::GREEN);
    p.arc(area.min + vec2(75.0, 55.0), 12.0, 4.0, 0.3, 2.5, [Color::RED; 2]);
    p.shadow(at(98.0, 40.0, 14.0, 30.0), 5.0, 6.0, Color::BLACK);
    let feather = Insets { left: 12.0, ..Insets::default() };
    let outline = Outline::new(at(94.0, 10.0, 20.0, 24.0), Corners::Round(5.0));
    let mut masked = p.masked(Mask { outline, feather, outside: false });
    masked.fill(at(90.0, 0.0, 30.0, 40.0), 0.0, Color::hex(0x66DDCC));
}

fn shown(transform: Transform, content: fn(&mut Ui)) -> Option<Picture> {
    picture(|ui| {
        ui.painter().fill(rect(0.0, 0.0, 240.0, 240.0), 0.0, Color::hex(0x808080));
        ui.at(ui.id().with("page"), rect(60.0, 80.0, 120.0, 80.0), |ui| {
            ui.transformed(transform, content);
        });
    })
}

#[test]
fn a_quarter_and_a_half_turn_move_every_pixel() {
    use std::f32::consts::{FRAC_PI_2, PI};
    let Some(still) = shown(Transform::default(), shapes) else { return };
    let max = SIDE - 1;
    let quarter = shown(Transform::turn(FRAC_PI_2), shapes).expect("a card");
    let half = shown(Transform::turn(PI), shapes).expect("a card");
    let d = difference(&still, &quarter, |x, y| (max - y, x));
    // Colors are dithered by where a pixel is.
    assert!(d.1 <= 2, "{d:?}");
    let d = difference(&still, &half, |x, y| (max - x, max - y));
    // Colors are dithered by where a pixel is.
    assert!(d.1 <= 2, "{d:?}");
    let d = difference(&still, &half, |x, y| (x, y));
    assert!(d.0 > 3.0, "it looks different otherwise: {d:?}");
}

#[test]
fn letters_and_icons_turn_around_the_same_point() {
    fn words(ui: &mut Ui) {
        let area = ui.allocate(vec2(120.0, 80.0));
        let style = TextStyle::new(24.0).weight(Weight::Bold);
        let layout = ui.ctx.text.layout("กี่ Rg", &style, None);
        let mut p = ui.painter();
        p.text(area.min, &layout, Color::WHITE);
        p.icon(area.min + vec2(96.0, 56.0), 32.0, Icon::Search, Color::BLACK);
    }
    let Some(still) = shown(Transform::default(), words) else { return };
    let max = SIDE - 1;
    let half = shown(Transform::turn(std::f32::consts::PI), words).expect("a card");
    let whole = shown(Transform::turn(std::f32::consts::TAU * 0.9999), words).expect("a card");
    // Letters are drawn from pictures that lie on whole pixels, so edges are a little softer.
    let d = difference(&still, &half, |x, y| (max - x, max - y));
    let lost = difference(&still, &half, |x, y| (x, y));
    assert!(d.0 < 1.2 && lost.0 > 3.0 * d.0, "{d:?} {lost:?}");
    let d = difference(&still, &whole, |x, y| (x, y));
    assert!(d.0 < 1.2, "{d:?}");
}

#[test]
fn glass_keeps_its_shape_when_it_is_turned() {
    fn glass(ui: &mut Ui) {
        let area = ui.allocate(vec2(120.0, 80.0));
        let id = ui.id().with("glass");
        let mut glass =
            alovira_core::paint::Glass::new(Outline::new(area, 20.0), Material::REGULAR);
        ui.ctx.prepare_glass(id, &mut glass, false);
        ui.painter().glass(glass);
    }
    let Some(empty) = shown(Transform::default(), |ui| _ = ui.allocate(vec2(120.0, 80.0))) else {
        return;
    };
    let seen = |angle: f32| {
        let p = shown(Transform::turn(angle), glass).expect("a card");
        let empty = &empty;
        move |x, y| {
            let (a, b) = (p.pixel(x, y).expect("inside"), empty.pixel(x, y).expect("inside"));
            (0..3).any(|i| a[i].abs_diff(b[i]) > 8)
        }
    };
    let still = seen(0.0);
    let turned = seen(std::f32::consts::FRAC_PI_2);
    // Beyond the shadow: 60 points to the sides lie outside once it stands.
    assert!(still(65, 120) && !still(120, 65));
    assert!(turned(120, 65) && !turned(65, 120));
}

#[test]
fn a_scrolled_list_is_cut_along_its_turned_edges() {
    let page = |angle: f32| {
        shown(Transform::turn(angle), |ui| {
            Scroll::vertical().height(80.0).show(ui, |ui| {
                let all = ui.allocate(vec2(120.0, 400.0));
                ui.painter().fill(all, 0.0, Color::RED);
            });
        })
    };
    let Some(p) = page(std::f32::consts::FRAC_PI_4) else { return };
    let red = |v: Vec2| {
        let p = p.pixel(v.x as u32, v.y as u32).expect("inside");
        p[0] > 200 && p[1] < 100
    };
    let center = vec2(120.0, 120.0);
    let way = Vec2::splat(std::f32::consts::FRAC_1_SQRT_2);
    // Along the list and across it.
    let (across, along) = (way, vec2(-way.x, way.y));
    assert!(red(center) && red(center + along * 34.0) && red(center - along * 34.0));
    assert!(!red(center + along * 44.0) && !red(center - along * 44.0));
    assert!(red(center + across * 50.0) && !red(center + across * 64.0));
}

#[test]
fn everything_can_be_turned_without_a_card_that_complains() {
    let page = |ui: &mut Ui| {
        ui.ctx.theme.words = &alovira_core::Words::THAI;
        ui.align = Align::Center;
        ui.transformed(Transform::turn(0.3).scaled(1.2), |ui| {
            ui.heading("หัวข้อ");
            ui.card(|ui| {
                ui.toggle("เปิด", &mut true);
                ui.slider("ระดับ", &mut 0.4, 0.0..=1.0);
                ui.transformed(Transform::turn(-0.6).scaled(0.7), |ui| ui.button("ลึก"));
            });
        });
        ui.painter().add(Op::Fill {
            outline: Outline { angle: 0.4, ..Outline::new(rect(5.0, 5.0, 20.0, 9.0), 3.0) },
            paint: Paint::Solid(Color::RED),
        });
    };
    let Some(p) = picture(page) else { return };
    assert!(p.pixel(14, 9).is_some_and(|p| p[0] > 200));
}
