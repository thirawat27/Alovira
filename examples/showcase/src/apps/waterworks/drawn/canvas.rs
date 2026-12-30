//! Draws shapes and lines into a picture, with soft edges.

use alovira::prelude::*;

/// Pixels on each side of a tile.
pub(super) const SIDE: usize = 512;
/// Rows that are looked at in each row of pixels.
const FINE: usize = 4;

pub(super) struct Canvas {
    pixels: Vec<[f32; 3]>,
    /// How much of each pixel the shape covers that is being drawn.
    cover: Vec<f32>,
}

fn color(hex: u32) -> [f32; 3] {
    [hex >> 16, hex >> 8, hex].map(|c| (c & 255) as f32)
}

fn dot(a: Vec2, b: Vec2) -> f32 {
    a.x * b.x + a.y * b.y
}

impl Canvas {
    pub(super) fn new(ground: u32) -> Self {
        Self { pixels: vec![color(ground); SIDE * SIDE], cover: vec![0.0; SIDE * SIDE] }
    }

    /// Fills an area. A ring within another one is a hole.
    pub(super) fn fill(&mut self, rings: &[Vec<Vec2>], hex: u32) {
        let mut rows: Vec<Vec<f32>> = vec![Vec::new(); SIDE * FINE];
        let row = |y: f32| (y * FINE as f32 - 0.5).ceil().clamp(0.0, (SIDE * FINE) as f32) as usize;
        for ring in rings {
            for (i, &a) in ring.iter().enumerate() {
                let b = ring[(i + 1) % ring.len()];
                let (a, b) = if a.y < b.y { (a, b) } else { (b, a) };
                for (r, crossings) in rows.iter_mut().enumerate().take(row(b.y)).skip(row(a.y)) {
                    let y = (r as f32 + 0.5) / FINE as f32;
                    crossings.push(a.x + (b.x - a.x) * (y - a.y) / (b.y - a.y));
                }
            }
        }
        for (r, crossings) in rows.iter_mut().enumerate() {
            crossings.sort_by(f32::total_cmp);
            let start = r / FINE * SIDE;
            for pair in crossings.as_chunks::<2>().0 {
                let [from, to] = pair.map(|x| x.clamp(0.0, SIDE as f32));
                for x in from as usize..(to.ceil() as usize) {
                    let part = to.min(x as f32 + 1.0) - from.max(x as f32);
                    self.cover[start + x] += part.max(0.0) / FINE as f32;
                }
            }
        }
        let used = |r: &Vec<f32>| !r.is_empty();
        let first = rows.iter().position(used).unwrap_or(0) / FINE;
        let last = rows.iter().rposition(used).map_or(0, |r| r / FINE + 1);
        self.blend(first..last, hex);
    }

    /// Draws lines with round ends.
    pub(super) fn stroke(&mut self, lines: &[Vec<Vec2>], width: f32, hex: u32) {
        let reach = width * 0.5 + 0.5;
        let pixel = |v: f32| v.clamp(0.0, SIDE as f32) as usize;
        for pair in lines.iter().flat_map(|l| l.windows(2)) {
            let (a, way) = (pair[0], pair[1] - pair[0]);
            let long = dot(way, way).max(1e-6);
            let (least, most) = (a.min(pair[1]), a.max(pair[1]));
            for y in pixel(least.y - reach)..pixel(most.y + reach + 1.0) {
                for x in pixel(least.x - reach)..pixel(most.x + reach + 1.0) {
                    let p = vec2(x as f32 + 0.5, y as f32 + 0.5) - a;
                    let off = (p - way * (dot(p, way) / long).clamp(0.0, 1.0)).length();
                    let cover = &mut self.cover[y * SIDE + x];
                    *cover = cover.max((reach - off).clamp(0.0, 1.0) * width.min(1.0));
                }
            }
        }
        if !lines.is_empty() {
            self.blend(0..SIDE, hex);
        }
    }

    /// Puts a color where the shape was, and forgets the shape.
    fn blend(&mut self, rows: std::ops::Range<usize>, hex: u32) {
        let (color, range) = (color(hex), rows.start * SIDE..rows.end.max(rows.start) * SIDE);
        for (pixel, cover) in self.pixels[range.clone()].iter_mut().zip(&mut self.cover[range]) {
            let part = std::mem::take(cover).min(1.0);
            for (old, new) in pixel.iter_mut().zip(color) {
                *old += (new - *old) * part;
            }
        }
    }

    /// The pixels as 8 bit RGBA.
    pub(super) fn picture(self) -> Vec<u8> {
        let byte = |c: f32| (c + 0.5) as u8;
        self.pixels.iter().flat_map(|&[r, g, b]| [byte(r), byte(g), byte(b), 255]).collect()
    }
}
