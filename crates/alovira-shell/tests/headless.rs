//! Runs a small program without a window.

use alovira_core::context::Repaint;
use alovira_core::input::Event;
use alovira_core::{Color, Id, Sense, Ui, rect, vec2};
use alovira_shell::Headless;

#[test]
fn clicks_reach_the_program_and_the_picture_follows() {
    let Ok(mut h) = Headless::new(200, 100, 2.0) else {
        eprintln!("skipped: no graphics card");
        return;
    };
    let mut clicks = 0;
    let mut program = |ui: &mut Ui| {
        let area = rect(0.0, 0.0, 50.0, 50.0);
        clicks += u32::from(ui.interact(Id::new("area"), area, Sense::Click).clicked);
        let color = if clicks > 0 { Color::RED } else { Color::BLUE };
        ui.painter().fill(area, 0.0, color);
    };
    assert!(h.settle(&mut program, 2.0), "a still program comes to rest");
    assert_eq!(h.repaint(), Repaint::Wait);
    assert!(h.picture().pixel(20, 20).is_some_and(|p| p[2] > p[0]));

    h.step(&mut program, 0.02, [Event::PointerMoved(vec2(20.0, 20.0))]);
    h.step(&mut program, 0.02, [Event::PointerDown, Event::PointerUp]);
    assert!(h.settle(&mut program, 2.0));
    let picture = h.picture();
    assert_eq!((picture.width, picture.height), (200, 100));
    assert!(picture.pixel(20, 20).is_some_and(|p| p[0] > p[2]), "the click changed the color");
    assert_eq!(picture.pixel(200, 0), None);
    assert_eq!(clicks, 1, "a fast click counts once");
}

#[test]
fn text_is_readable_in_both_themes() {
    let Ok(mut h) = Headless::new(200, 100, 1.0) else {
        eprintln!("skipped, there is no graphics card");
        return;
    };
    let mut nothing = |_: &mut Ui| {};
    // Back and forth, as a switch in a program does it.
    for dark in [false, true, false] {
        h.ctx.theme.dark = dark;
        h.step(&mut nothing, 0.02, []);
        let [r, g, b, _] = h.picture().pixel(100, 50).expect("a pixel");
        let paper = Color::hex(u32::from_be_bytes([0, r, g, b]));
        let contrast = h.ctx.theme.content().text().contrast(paper);
        assert!(contrast > 10.0, "{contrast} with dark: {dark}");
    }
    // A color that the program chose stays.
    h.ctx.clear = Color::hex(0x336699);
    h.ctx.theme.dark = true;
    h.step(&mut nothing, 0.02, []);
    let pixel = h.picture().pixel(100, 50).expect("a pixel");
    let off = pixel.iter().zip([0x33, 0x66, 0x99, 255]).map(|(a, b)| a.abs_diff(b)).max();
    assert!(off <= Some(1), "{pixel:?}");
}
