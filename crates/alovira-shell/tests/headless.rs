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
