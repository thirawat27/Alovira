//! Pictures of sizes that no picture can have.

use alovira_core::{Color, Ui, rect};
use alovira_shell::Headless;

#[test]
fn any_size_gives_a_picture_that_can_be_drawn() {
    let Ok(mut h) = Headless::new(0, 7, 1.0) else {
        eprintln!("skipped, there is no graphics card");
        return;
    };
    let mut red = |ui: &mut Ui| ui.painter().fill(rect(-9e9, -9e9, 2e10, 2e10), 0.0, Color::RED);
    let mut size = |h: &mut Headless| {
        h.step(&mut red, 0.02, []);
        let p = h.picture();
        assert_eq!(p.rgba.len(), p.width as usize * p.height as usize * 4);
        assert!(p.pixel(0, 0).is_some_and(|p| p[0] > 200 && p[2] < 100), "nothing was drawn");
        (p.width, p.height)
    };
    assert_eq!(size(&mut h), (1, 7), "as a window that is minimized");
    h.resize(3, u32::MAX, 2.0);
    let (width, height) = size(&mut h);
    assert!(width == 3 && (2048..u32::MAX).contains(&height), "{height}");
    h.resize(40, 30, 1.0);
    assert_eq!(size(&mut h), (40, 30));
}
