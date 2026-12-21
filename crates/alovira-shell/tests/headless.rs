//! Runs a small program without a window.

use alovira_core::context::Repaint;
use alovira_core::input::Event;
use alovira_core::{Color, Context, Id, Mark, Sense, Span, TextStyle, Ui, Weight, rect, vec2};
use alovira_shell::{Headless, Program};
use alovira_widgets::Chart;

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
fn a_program_is_set_up_once_before_its_first_frame() {
    struct Counts(Vec<&'static str>);
    impl Program for Counts {
        fn setup(&mut self, ctx: &mut Context) {
            assert_eq!(ctx.frame(), 0);
            self.0.push("setup");
        }

        fn ui(&mut self, _: &mut Ui) {
            self.0.push("ui");
        }
    }
    let Ok(mut h) = Headless::new(50, 50, 1.0) else {
        eprintln!("skipped, there is no graphics card");
        return;
    };
    let mut program = Counts(Vec::new());
    h.step(&mut program, 0.02, []);
    h.step(&mut program, 0.02, []);
    assert_eq!(program.0, ["setup", "ui", "ui"]);
}

#[test]
fn a_small_chart_can_name_its_colors() {
    let Ok(mut h) = Headless::new(200, 80, 1.0) else {
        eprintln!("skipped, there is no graphics card");
        return;
    };
    let mut reds = |named: bool| {
        let mut program = |ui: &mut Ui| {
            let chart = Chart::new("Load").line("All", &[1.0, 1.0]).color(Color::BLUE);
            let chart = chart.line("A name too long for this chart by far", &[0.0, 0.0]);
            let chart = chart.color(Color::hex(0xFF0000)).plain().live().height(80.0);
            ui.add(if named { chart.legend() } else { chart });
        };
        h.settle(&mut program, 1.0);
        let picture = h.picture();
        let red = |x, y| picture.pixel(x, y).is_some_and(|p| p[0] > 200 && p[1] < 60 && p[2] < 60);
        // The line lies at the bottom, and its name in the upper half.
        (0..200).flat_map(|x| (0..40).map(move |y| (x, y))).filter(|(x, y)| red(*x, *y)).count()
    };
    assert_eq!(reds(false), 0);
    assert!((30..70).contains(&reds(true)), "a square of eight points");
}

#[test]
fn marked_text_has_its_own_colors() {
    let Ok(mut h) = Headless::new(300, 100, 1.0) else {
        eprintln!("skipped, there is no graphics card");
        return;
    };
    let mut color = Color::RED;
    let mut last = Vec::new();
    // Only the color changes at the end, which has to be noticed.
    for new in [Color::RED, Color::RED, Color::hex(0x0000FF)] {
        color = if new == color { color } else { new };
        let mut program = |ui: &mut Ui| {
            let style = TextStyle::new(40.0).weight(Weight::Bold);
            let mark = Mark::background(Color::GREEN).and(Mark::STRIKE);
            let spans = [Span::new(4..8, Mark::color(color)), Span::new(9..12, mark)];
            let layout = ui.layout_marked("HHH HHHH HHH", &spans, &style, None);
            ui.painter().text(vec2(0.0, 20.0), &layout, Color::BLACK);
        };
        assert!(h.settle(&mut program, 2.0));
        last.push(h.picture());
    }
    let count = |i: usize, like: [u8; 3]| {
        let near = |p: &&[u8]| p.iter().zip(like).all(|(a, b)| a.abs_diff(b) < 12);
        last[i].rgba.chunks(4).map(|p| &p[..3]).filter(near).count()
    };
    let bytes = |c: Color| [c.r, c.g, c.b].map(|v| (v * 255.0).round() as u8);
    let (red, blue) = (bytes(Color::RED), [0, 0, 255]);
    assert!(count(1, red) > 100, "{} red", count(1, red));
    assert!(count(1, bytes(Color::GREEN)) > 100, "{} green", count(1, bytes(Color::GREEN)));
    assert!(count(1, [0, 0, 0]) > 200, "the rest is black");
    assert_eq!((count(1, blue), count(2, red)), (0, 0));
    assert!(count(2, blue) > 100, "{} blue", count(2, blue));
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
