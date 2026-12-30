//! The stage: a dark ground with the window of the showcase on it.

use alovira::Picture;
use alovira::prelude::*;

use super::ease;
use crate::capture::FRAME;

/// Width and height of the film in pixels.
pub(super) const FRAME_SIZE: (usize, usize) = (1920, 1080);

/// Size of the window in points.
pub(super) const POINTS: Vec2 = vec2(1280.0, 720.0);

/// Pixels of the film per point when the whole window is seen.
const REST: f32 = 1650.0 / POINTS.x;

/// Room around the window, and below it for a line of text.
const MARGIN: f32 = 40.0;
const FOOT: f32 = 112.0;

/// Seconds that it takes to go close or far.
const WAY: f32 = 0.9;

/// Marks a place. It is drawn as with a pen, stays, and fades.
pub(super) struct Ring {
    place: Rect,
    seconds: f32,
    age: f32,
}

impl Ring {
    pub(super) fn new(place: Rect, seconds: f32) -> Self {
        Self { place, seconds, age: 0.0 }
    }

    /// How much of the line is drawn, and its opacity.
    fn state(&self) -> (f32, f32) {
        (ease(self.age / 0.5), ((self.seconds - self.age) / 0.25).clamp(0.0, 1.0))
    }
}

/// Where the window is on the film: its corner in pixels, and pixels per point.
#[derive(Clone, Copy)]
struct Shot {
    origin: Vec2,
    scale: f32,
}

impl Shot {
    /// Shows a place in points as large as it fits.
    fn of(place: Rect) -> Self {
        let frame = vec2(FRAME_SIZE.0 as f32, FRAME_SIZE.1 as f32);
        let fits = (1640.0 / place.width()).min(860.0 / place.height());
        // Nothing in between looks right: either the whole window, or none of its edges.
        let fills = frame.x / POINTS.x;
        let scale = if fits <= REST { REST } else { fits.clamp(fills, REST * 2.2) };
        let size = POINTS * scale;
        let wanted = vec2(frame.x * 0.5, (frame.y - FOOT + MARGIN) * 0.5) - place.center() * scale;
        // From close by the window fills the frame.
        let fill = |wanted: f32, frame: f32, size: f32, rest: f32| match size < frame {
            true => rest,
            false => wanted.clamp(frame - size, 0.0),
        };
        let x = fill(wanted.x, frame.x, size.x, (frame.x - size.x) * 0.5);
        Self { origin: vec2(x, fill(wanted.y, frame.y, size.y, MARGIN)), scale }
    }

    fn mix(self, other: Self, k: f32) -> Self {
        let scale = self.scale + (other.scale - self.scale) * k;
        Self { origin: self.origin.lerp(other.origin, k), scale }
    }
}

pub(super) struct Stage {
    ground: Vec<u8>,
    from: Shot,
    to: Shot,
    /// How far it is on the way, in seconds.
    gone: f32,
    pub(super) ring: Option<Ring>,
}

/// Distance to a rectangle with round corners, negative inside.
fn distance(p: Vec2, r: Rect, radius: f32) -> f32 {
    let (d, half) = (p - r.center(), r.size() * 0.5);
    let q = vec2(d.x.abs() - half.x + radius, d.y.abs() - half.y + radius);
    vec2(q.x.max(0.0), q.y.max(0.0)).length() + q.x.max(q.y).min(0.0) - radius
}

/// Runs over all pixels on all processor cores. `f` gets the middle of a pixel.
fn paint(out: &mut [u8], f: impl Fn(Vec2, &mut [u8; 4]) + Sync) {
    let (width, height) = FRAME_SIZE;
    let rows = height.div_ceil(std::thread::available_parallelism().map_or(4, |n| n.get()));
    std::thread::scope(|s| {
        for (band, part) in out.chunks_mut(rows * width * 4).enumerate() {
            let f = &f;
            s.spawn(move || {
                for (i, pixel) in part.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                    let (x, y) = (i % width, i / width + band * rows);
                    f(vec2(x as f32 + 0.5, y as f32 + 0.5), pixel);
                }
            });
        }
    });
}

/// The ground: deep green, with some light from above on the right. A little noise keeps it even.
fn ground() -> Vec<u8> {
    let (width, height) = FRAME_SIZE;
    let mut out = vec![255; width * height * 4];
    paint(&mut out, |p, pixel| {
        let at = vec2(p.x / width as f32, p.y / height as f32);
        let light = 1.0 - ((at - vec2(0.82, 0.05)).length() / 1.15).min(1.0);
        let (low, high) = ([5.0, 24.0, 20.0], [24.0, 98.0, 74.0]);
        let noise = ((p.x * 12.9898 + p.y * 78.233).sin() * 43_758.547).fract().abs() - 0.5;
        for (c, (a, b)) in pixel.iter_mut().zip(low.into_iter().zip(high)) {
            *c = (a + (b - a) * light * light + noise + 0.5) as u8;
        }
    });
    out
}

/// Color at a place between pixels.
fn sample(p: &Picture, at: Vec2) -> [f32; 3] {
    let (w, h) = (p.width as usize, p.height as usize);
    let x = (at.x - 0.5).clamp(0.0, (w - 1) as f32);
    let y = (at.y - 0.5).clamp(0.0, (h - 1) as f32);
    let (left, top) = (x as usize, y as usize);
    let (right, below) = ((left + 1).min(w - 1), (top + 1).min(h - 1));
    let (u, v) = (x - left as f32, y - top as f32);
    let pixel = |x: usize, y: usize, c: usize| f32::from(p.rgba[(y * w + x) * 4 + c]);
    std::array::from_fn(|c| {
        let a = pixel(left, top, c) * (1.0 - u) + pixel(right, top, c) * u;
        let b = pixel(left, below, c) * (1.0 - u) + pixel(right, below, c) * u;
        a * (1.0 - v) + b * v
    })
}

impl Stage {
    pub(super) fn new() -> Self {
        let rest = Shot::of(Rect::from_min_size(Vec2::ZERO, POINTS));
        Self { ground: ground(), from: rest, to: rest, gone: WAY, ring: None }
    }

    fn shot(&self) -> Shot {
        self.from.mix(self.to, ease(self.gone / WAY))
    }

    /// Goes to a place in points from wherever it is now.
    pub(super) fn aim(&mut self, place: Rect) {
        (self.from, self.to, self.gone) = (self.shot(), Shot::of(place), 0.0);
    }

    /// Where a point of the window is on the film.
    pub(super) fn on_frame(&self, at: Vec2) -> Vec2 {
        let shot = self.shot();
        shot.origin + at * shot.scale
    }

    pub(super) fn zoom(&self) -> f32 {
        self.shot().scale / REST
    }

    /// The next frame, with as much of the window as `shown` says.
    pub(super) fn draw(&mut self, window: &Picture, shown: f32) -> Vec<u8> {
        self.gone += FRAME as f32;
        let mut shot = self.shot();
        // It comes from a little below.
        let small = 0.95 + 0.05 * shown;
        shot.origin +=
            POINTS * (shot.scale * (1.0 - small) * 0.5) + vec2(0.0, 40.0 * (1.0 - shown));
        shot.scale *= small;
        if let Some(ring) = &mut self.ring {
            ring.age += FRAME as f32;
        }
        self.ring.take_if(|r| r.age >= r.seconds);

        let mut out = self.ground.clone();
        if shown <= 0.0 {
            return out;
        }
        let place = Rect::from_min_size(shot.origin, POINTS * shot.scale);
        // Its round corners are gone where it fills the frame.
        let full = FRAME_SIZE.0 as f32 / POINTS.x;
        let corner = 14.0 * shot.scale * ((full - shot.scale) / (full - REST)).clamp(0.0, 1.0);
        let dense = window.width as f32 / POINTS.x / shot.scale;
        let ring = self.ring.as_ref().map(|r| {
            let on = Rect::from_min_max(self.on_frame(r.place.min), self.on_frame(r.place.max));
            (on, (12.0 * shot.scale).min(on.width().min(on.height()) * 0.5), r.state())
        });
        paint(&mut out, |p, pixel| {
            let d = distance(p, place, corner);
            let inside = (0.5 - d).clamp(0.0, 1.0) * shown;
            let mut color = [f32::from(pixel[0]), f32::from(pixel[1]), f32::from(pixel[2])];
            if inside < 1.0 {
                let below = distance(p - vec2(0.0, 18.0), place, corner).max(0.0);
                let shadow = 0.5 * shown * (-below * below / 1800.0).exp();
                color = color.map(|c| c * (1.0 - shadow));
            }
            if inside > 0.0 {
                let mut seen = [0.0; 3];
                for by in [(-0.25, -0.25), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25)] {
                    let part = sample(window, (p + vec2(by.0, by.1) - place.min) * dense);
                    (0..3).for_each(|c| seen[c] += part[c] * 0.25);
                }
                if let Some((on, corner, (_, opacity))) = ring {
                    let outside = (distance(p, on, corner) + 0.5).clamp(0.0, 1.0);
                    seen = seen.map(|c| c * (1.0 - 0.36 * opacity * outside));
                }
                (0..3).for_each(|c| color[c] += (seen[c] - color[c]) * inside);
            }
            if let Some((on, corner, (drawn, opacity))) = ring {
                let line = (3.0 - distance(p, on, corner).abs()).clamp(0.0, 1.0);
                // The pen starts at the upper left and goes around like a clock.
                let from = p - on.center();
                let turn = (from.y / on.height()).atan2(from.x / on.width())
                    / std::f32::consts::TAU
                    + 0.375;
                if line > 0.0 && turn.rem_euclid(1.0) < drawn {
                    let pen = [255.0, 176.0, 32.0];
                    (0..3).for_each(|c| color[c] += (pen[c] - color[c]) * line * opacity);
                }
            }
            (0..3).for_each(|c| pixel[c] = (color[c] + 0.5) as u8);
        });
        out
    }
}

/// A circle that grows from where the button was pressed. `age` goes from 0 to 1.
pub(super) fn ripple(frame: &mut [u8], at: Vec2, age: f32) {
    let (width, height) = (FRAME_SIZE.0 as i32, FRAME_SIZE.1 as i32);
    let radius = 14.0 + 40.0 * (1.0 - (1.0 - age) * (1.0 - age));
    let reach = radius as i32 + 4;
    let (cx, cy) = (at.x as i32, at.y as i32);
    for y in (cy - reach).max(0)..(cy + reach).min(height) {
        for x in (cx - reach).max(0)..(cx + reach).min(width) {
            let d = (vec2(x as f32 + 0.5, y as f32 + 0.5) - at).length() - radius;
            let line = (3.0 - d.abs()).clamp(0.0, 1.0);
            let fill = 0.22 * (0.5 - d).clamp(0.0, 1.0);
            let k = line.max(fill) * (1.0 - age);
            let i = ((y * width + x) * 4) as usize;
            for (c, pen) in frame[i..i + 3].iter_mut().zip([255.0, 176.0, 32.0]) {
                *c = (f32::from(*c) * (1.0 - k) + pen * k + 0.5) as u8;
            }
        }
    }
}
