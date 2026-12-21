//! Uses many widgets at once like somebody who hits everything without looking.

// Clicks and drags of the others are too tidy for this.
#[allow(dead_code)]
mod common;

use alovira_core::context::Repaint;
use alovira_core::input::{Event, Key, Modifiers, Touch};
use alovira_core::{Context, Ui, Vec2, vec2};
use alovira_widgets::{ResponseExt, TextField, Widgets};
use common::{Sim, VIEWPORT};

/// Numbers that look random and are the same in every run.
struct Dice(u64);

impl Dice {
    fn below(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % sides
    }

    fn one<T: Clone>(&mut self, of: &[T]) -> T {
        of[self.below(of.len())].clone()
    }

    fn within(&mut self, size: Vec2) -> Vec2 {
        vec2(self.below(size.x as usize + 1) as f32, self.below(size.y as usize + 1) as f32)
    }

    fn event(&mut self) -> Event {
        // Marks that join, scripts from right to left, and signs of several characters.
        const TEXTS: [&str; 9] = [
            "a",
            "สวัสดี",
            "\u{1F468}\u{200D}\u{1F469}",
            "שלום",
            "e\u{301}\u{302}",
            "\n",
            "long word ",
            "",
            "7",
        ];
        const KEYS: [Key; 12] = [
            Key::Escape,
            Key::Enter,
            Key::Tab,
            Key::Backspace,
            Key::Delete,
            Key::Left,
            Key::Right,
            Key::Up,
            Key::Down,
            Key::Space,
            Key::Char('a'),
            Key::Char('z'),
        ];
        match self.below(20) {
            0..=6 => Event::PointerMoved(self.within(VIEWPORT.size)),
            7..=9 => Event::PointerDown,
            10..=12 => Event::PointerUp,
            13 => Event::SecondaryClick,
            14 => Event::Scroll(self.within(vec2(80.0, 200.0)) - vec2(40.0, 100.0)),
            15 | 16 => Event::Key(self.one(&KEYS)),
            17 => Event::Modifiers(Modifiers {
                shift: self.below(2) == 0,
                command: self.below(3) == 0,
                ..Modifiers::default()
            }),
            18 => Event::Text(self.one(&TEXTS).into()),
            _ => self.one(&[
                Event::PointerLeft,
                Event::Focus(false),
                Event::Focus(true),
                Event::Compose("ก".into(), None),
                Event::Paste("two\nlines".into()),
            ]),
        }
    }

    /// Mostly what a finger does, also in an order that makes no sense.
    fn touch(&mut self) -> Event {
        let what = match self.below(16) {
            0..=2 => Touch::Down,
            3..=9 => Touch::Moved,
            10..=11 => Touch::Up,
            12 => Touch::Canceled,
            _ => return self.event(),
        };
        Event::Touch(what, self.within(VIEWPORT.size))
    }
}

#[derive(Default)]
struct Everything {
    line: String,
    text: String,
    on: bool,
    part: f32,
    choice: usize,
    sheet: bool,
}

fn everything(ui: &mut Ui, s: &mut Everything) {
    ui.scroll(|ui| {
        ui.button("Menu").popover(ui, 220.0, |ui| {
            ui.toggle("Inside", &mut s.on);
            if ui.button("Close").clicked() {
                ui.close_popover();
            }
        });
        s.sheet |= ui.button("Sheet").clicked();
        ui.toggle("On", &mut s.on);
        ui.slider("Part", &mut s.part, 0.0..=1.0);
        ui.segmented(&mut s.choice, &["One", "Two", "Three"]);
        ui.text_field("Line", &mut s.line);
        ui.add(TextField::new("Text", &mut s.text).rows(4));
        ui.menu("More", |ui| s.on |= ui.item("Turn on"));
        for i in 0..20 {
            ui.label(format!("Row {i}"));
        }
    });
    ui.sheet("sheet", &mut s.sheet, vec2(300.0, 200.0), |ui| {
        ui.label("Over everything");
    });
}

#[test]
fn random_input_breaks_nothing_and_comes_to_rest() {
    hit_everything(Dice::event);
}

#[test]
fn a_random_finger_breaks_nothing_and_comes_to_rest() {
    hit_everything(Dice::touch);
}

fn hit_everything(event: fn(&mut Dice) -> Event) {
    for seed in 1..=6_u64 {
        let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut s = Sim::start(Context::default(), 0, Everything::default(), everything);
        for _ in 0..1500 {
            let events: Vec<_> = (0..dice.below(4)).map(|_| event(&mut dice)).collect();
            s.frame(events);
            let part = s.state.part;
            assert!((0.0..=1.0).contains(&part) && s.state.choice < 3, "seed {seed}");
        }
        s.frame([Event::Touch(Touch::Canceled, Vec2::ZERO)]);
        s.frame([Event::PointerUp, Event::PointerLeft, Event::Focus(false)]);
        s.idle(300);
        // A blinking caret may ask for a frame later, but nothing keeps moving.
        assert_ne!(s.out.repaint, Repaint::Now, "seed {seed}");
    }
}
