//! A piece on a colored plate, with its name and what it is for below.

use alovira::paint::Paint;
use alovira::prelude::*;

/// The color of a plate on a light page, and on a dark one.
pub type Tint = (Color, Color);

pub const SKY: Tint = (Color::hex(0xBFDCF6), Color::hex(0x1D4063));
pub const PEACH: Tint = (Color::hex(0xFBCFB4), Color::hex(0x6A3626));
pub const MINT: Tint = (Color::hex(0xB9E6CF), Color::hex(0x175040));
pub const LILAC: Tint = (Color::hex(0xD5CBF5), Color::hex(0x40326E));
pub const LEMON: Tint = (Color::hex(0xF7E08C), Color::hex(0x644D10));

const GAP: f32 = 20.0;
/// Height of the words below a plate.
const WORDS: f32 = 56.0;

/// Where the plates are: a large one, and small ones beside or below it.
pub struct Plates {
    places: Vec<Rect>,
    size: Vec2,
}

impl Plates {
    pub fn new(width: f32, room: f32, small: usize) -> Self {
        let mut places = Vec::new();
        if width > 900.0 {
            let height = room.max(520.0);
            let large = if small > 2 { 0.42 * width } else { 0.54 * width } - 0.5 * GAP;
            places.push(rect(0.0, 0.0, large, height));
            let columns = small.div_ceil(2);
            let w = (width - large - GAP * columns as f32) / columns as f32;
            let h = if small == 1 { height } else { 0.5 * (height - GAP) };
            for i in 0..small {
                let (row, column) = (i / columns, i % columns);
                let x = large + GAP + column as f32 * (w + GAP);
                places.push(rect(x, row as f32 * (h + GAP), w, h));
            }
            return Self { places, size: vec2(width, height) };
        }
        let columns = if width > 560.0 { small.min(2) } else { 1 };
        // What a window shows of the large one, it shows at once.
        let (large, h) = (room.clamp(430.0, 520.0), 276.0);
        places.push(rect(0.0, 0.0, width, large));
        let w = (width - GAP * (columns - 1) as f32) / columns as f32;
        for i in 0..small {
            let (row, column) = (i / columns, i % columns);
            let at = vec2(column as f32 * (w + GAP), large + GAP + row as f32 * (h + GAP));
            places.push(Rect::from_min_size(at, vec2(w, h)));
        }
        let bottom = places.iter().map(|p| p.max.y).fold(0.0, f32::max);
        Self { places, size: vec2(width, bottom) }
    }

    /// Takes the space of all of them. Returns where they are now.
    pub fn take(self, ui: &mut Ui) -> Vec<Rect> {
        let all = ui.allocate(self.size);
        self.places.into_iter().map(|p| p.translate(all.min)).collect()
    }
}

/// How a piece lies on its plate.
#[derive(Clone, Copy, PartialEq)]
pub enum Lies {
    /// On a sheet that fills the plate.
    Sheet,
    /// On a sheet as high as this, in the middle.
    Low(f32),
    /// Without a sheet, as high as this, in the middle.
    Bare(f32),
}

/// Shows a piece, its name, and what it is for.
pub fn plate(
    ui: &mut Ui,
    place: Rect,
    (color, lies): (Tint, Lies),
    (name, says): (&str, &str),
    content: impl FnOnce(&mut Ui),
) {
    let dark = ui.ctx.theme.dark;
    let mut stage = place;
    stage.max.y -= WORDS;
    let (from, to) = if dark {
        (color.1, color.1.lerp(Color::BLACK, 0.25))
    } else {
        (color.0.lerp(Color::WHITE, 0.25), color.0)
    };
    let paint = Paint::Linear { from, to, start: vec2(0.0, 0.0), end: vec2(0.3, 1.0) };
    let corners = ui.ctx.theme.corners(24.0, stage.size());
    ui.painter().fill(stage, corners, paint);
    let inset = if stage.height() > 300.0 { 26.0 } else { 14.0 };
    let mut sheet = stage.shrink(inset);
    if let Lies::Low(height) | Lies::Bare(height) = lies {
        let size = vec2(sheet.width().min(440.0), height.min(sheet.height()));
        sheet = Rect::from_center_size(sheet.center(), size);
    }
    let id = ui.id().with(name);
    if let Lies::Bare(_) = lies {
        ui.at(id, sheet, content);
    } else {
        let corners = ui.ctx.theme.corners(16.0, sheet.size());
        let paper = if dark { Color::hex(0x1B2120) } else { Color::WHITE };
        ui.painter().shadow(
            sheet.translate(vec2(0.0, 6.0)),
            corners,
            26.0,
            Color::BLACK.alpha(0.12),
        );
        ui.painter().fill(sheet, corners, paper);
        let inside = sheet.shrink(16.0);
        ui.at(id, inside, content);
    }
    let words = rect(place.min.x + 4.0, stage.max.y + 9.0, place.width() - 8.0, WORDS - 9.0);
    ui.at(id.with("words"), words, |ui| {
        ui.spacing = 2.0;
        ui.strong(name);
        ui.secondary(says);
    });
}
