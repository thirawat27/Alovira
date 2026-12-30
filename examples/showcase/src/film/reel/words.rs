//! Lines of text, drawn by Alovira as well.

use alovira::prelude::*;
use alovira::{Headless, TextStyle, Weight};

use super::stage::FRAME_SIZE;
use crate::capture::{FRAME, Result};

/// Pixels per point of the text.
const SCALE: f32 = 1.5;

/// A part of the film that is drawn over the rest. Its colors are multiplied with their opacity.
pub(super) struct Plate {
    /// The first row, and all rows from there.
    top: usize,
    rgba: Vec<u8>,
}

impl Plate {
    pub(super) fn draw(&self, frame: &mut [u8], width: usize, opacity: f32, lower: f32) {
        if opacity <= 0.0 {
            return;
        }
        let from = (self.top + lower as usize) * width * 4;
        let under = frame.get_mut(from..).unwrap_or_default().as_chunks_mut::<4>().0;
        for (under, over) in under.iter_mut().zip(self.rgba.as_chunks::<4>().0) {
            if over[3] > 0 {
                let rest = 1.0 - f32::from(over[3]) / 255.0 * opacity;
                for c in 0..3 {
                    let sum = f32::from(under[c]) * rest + f32::from(over[c]) * opacity;
                    under[c] = (sum + 0.5).min(255.0) as u8;
                }
            }
        }
    }
}

/// A line of text on a dark pill.
struct Line<'a>(&'a str);

impl Program for Line<'_> {
    fn ui(&mut self, ui: &mut Ui) {
        let screen = ui.ctx.screen();
        let text = ui.layout_text(self.0, &TextStyle::new(21.0).weight(Weight::Medium), None);
        let center = vec2(screen.center().x, screen.max.y - FOOT_MIDDLE);
        let place = Rect::from_center_size(center, text.size + vec2(44.0, 18.0));
        let round = Corners::Round(place.height() * 0.5);
        ui.painter().fill(place, round, Color::hex(0x061A15).fade(0.92));
        ui.painter().text_centered(place, &text, Color::WHITE, 1.0);
    }
}

/// Middle of a line of text above the lower edge, in points.
const FOOT_MIDDLE: f32 = 37.0;

pub(super) struct Words {
    h: Headless,
}

impl Words {
    pub(super) fn new() -> Result<Self> {
        let (width, height) = FRAME_SIZE;
        Ok(Self { h: Headless::transparent(width as u32, height as u32, SCALE)? })
    }

    pub(super) fn line(&mut self, text: &str) -> Result<Plate> {
        for _ in 0..3 {
            self.h.step(&mut Line(text), FRAME, []);
        }
        let top = FRAME_SIZE.1 - 112;
        let mut rgba = self.h.picture().rgba;
        Ok(Plate { top, rgba: rgba.split_off(top * FRAME_SIZE.0 * 4) })
    }
}
