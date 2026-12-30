//! Moves the pointer through the showcase, and records what happens.

use std::io::Write;
use std::path::Path;
use std::process::{Child, Command, Stdio};

use alovira::input::{Event, Key, Modifiers, Touch};
use alovira::prelude::*;

use super::reel::Reel;
use super::{SCENES, Scene};
use crate::capture::{FRAME, Result, Studio};

/// A running `ffmpeg` that gets one picture after the other.
pub(super) struct Film {
    ffmpeg: Child,
    /// Left, top, width and height in pixels.
    view: [usize; 4],
    scale: f32,
}

impl Film {
    pub(super) fn begin(scene: &Scene, folder: &Path) -> Result<Self> {
        // Films need even sizes.
        let even = |v: f32| (v * scene.scale / 2.0).round() as usize * 2;
        let v = scene.view;
        let view = [even(v.min.x), even(v.min.y), even(v.width()), even(v.height())];
        let mut ffmpeg = Command::new("ffmpeg");
        ffmpeg.args(["-y", "-v", "error", "-f", "rawvideo", "-pix_fmt", "rgba", "-r", "60"]);
        ffmpeg.args(["-s", &format!("{}x{}", view[2], view[3]), "-i", "-"]);
        // Moving pictures play inside of a README, where films do not.
        ffmpeg.args(["-vf", &format!("scale={}:-2:flags=lanczos", scene.width)]);
        ffmpeg.args(["-c:v", "libwebp_anim", "-quality", "80", "-compression_level", "4"]);
        ffmpeg.args(["-loop", "0"]).arg(folder.join(format!("{}.webp", scene.name)));
        let ffmpeg = ffmpeg
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|e| format!("ffmpeg does not start, is it installed? {e}"))?;
        Ok(Self { ffmpeg, view, scale: scene.scale })
    }

    fn add(&mut self, mut p: alovira::Picture, c: (Vec2, bool, bool)) -> Result {
        let width = p.width as usize;
        let (at, down, finger) = (c.0 * self.scale, c.1, c.2);
        if !finger {
            draw_pointer(&mut p.rgba, width, at, self.scale, down);
        } else if down {
            draw_finger(&mut p.rgba, width, at, self.scale);
        }
        let [x, y, w, h] = self.view;
        let pixels = self.ffmpeg.stdin.as_mut().ok_or("ffmpeg takes no pictures")?;
        for row in p.rgba.chunks_exact(width * 4).skip(y).take(h) {
            pixels.write_all(&row[x * 4..(x + w) * 4])?;
        }
        Ok(())
    }

    pub(super) fn end(mut self) -> Result {
        drop(self.ffmpeg.stdin.take());
        let status = self.ffmpeg.wait()?;
        if status.success() { Ok(()) } else { Err(format!("ffmpeg failed: {status}").into()) }
    }
}

/// Draws an arrow, a little smaller while the button is held.
pub(super) fn draw_pointer(rgba: &mut [u8], width: usize, tip: Vec2, scale: f32, down: bool) {
    const SHAPE: [Vec2; 7] = [
        vec2(0.0, 0.0),
        vec2(0.0, 17.0),
        vec2(3.9, 13.5),
        vec2(6.6, 19.6),
        vec2(9.4, 18.4),
        vec2(6.8, 12.4),
        vec2(12.0, 12.0),
    ];
    let k = scale * if down { 1.05 } else { 1.25 };
    let height = rgba.len() / 4 / width;
    let (left, top) = ((tip.x - 3.0 * k).floor() as i32, (tip.y - 3.0 * k).floor() as i32);
    for y in top..top + (26.0 * k) as i32 {
        for x in left..left + (18.0 * k) as i32 {
            if x < 0 || y < 0 || x as usize >= width || y as usize >= height {
                continue;
            }
            let p = (vec2(x as f32 + 0.5, y as f32 + 0.5) - tip) / k;
            // Distance to the outline, negative inside.
            let (mut near, mut inside) = (f32::MAX, false);
            for (i, a) in SHAPE.iter().enumerate() {
                let b = SHAPE[(i + 1) % SHAPE.len()];
                let (e, w) = (b - *a, p - *a);
                let t = ((w.x * e.x + w.y * e.y) / (e.x * e.x + e.y * e.y)).clamp(0.0, 1.0);
                near = near.min((w - e * t).length());
                if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * e.x {
                    inside ^= true;
                }
            }
            let d = if inside { -near } else { near } * k;
            let cover = |edge: f32| (0.5 - d + edge).clamp(0.0, 1.0);
            let (line, fill) = (cover(1.1 * k), cover(0.0));
            let at = (y as usize * width + x as usize) * 4;
            for c in &mut rgba[at..at + 3] {
                let under = f32::from(*c) * (1.0 - line) + 24.0 * line;
                *c = (under + (255.0 - under) * fill).round() as u8;
            }
        }
    }
}

/// Draws a round spot where a finger touches the screen.
pub(super) fn draw_finger(rgba: &mut [u8], width: usize, at: Vec2, scale: f32) {
    let radius = 17.0 * scale;
    for (i, pixel) in rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let p = vec2((i % width) as f32 + 0.5, (i / width) as f32 + 0.5);
        let d = (p - at).length() - radius;
        if d > 1.0 {
            continue;
        }
        let edge = (0.5 - d).clamp(0.0, 1.0) * (d + 2.0 * scale).clamp(0.0, 1.0);
        let fill = 0.35 * (0.5 - d).clamp(0.0, 1.0);
        for c in &mut pixel[..3] {
            let filled = f32::from(*c) * (1.0 - fill) + 128.0 * fill;
            *c = (filled + (255.0 - filled) * edge * 0.9).round() as u8;
        }
    }
}

/// Plays a person in front of the showcase, and films it.
pub(super) struct Camera<'a> {
    pub(super) studio: Studio<'a>,
    pub(super) at: Vec2,
    pub(super) down: bool,
    /// A finger on the screen takes the place of the mouse.
    pub(super) finger: bool,
    pub(super) film: Option<Film>,
    /// The long film, in place of the short one.
    pub(super) reel: Option<Box<Reel>>,
    pub(super) frames: usize,
}

impl<'a> Camera<'a> {
    pub(super) fn new(studio: Studio<'a>, at: Vec2) -> Self {
        Self { studio, at, down: false, finger: false, film: None, reel: None, frames: 0 }
    }
}

impl Camera<'_> {
    /// Opens a page and waits until it rests, with the pointer at a place.
    pub(super) fn show(&mut self, page: &str, (paper, look): (usize, usize), at: Vec2) -> Result {
        self.studio.app.appearance = look;
        self.studio.open(page, paper)?;
        self.at = at;
        self.studio.send([Event::PointerMoved(at)]);
        self.studio.h.settle(&mut self.studio.app, 2.0);
        Ok(())
    }

    /// Prepares a page, and films from here on.
    pub(super) fn begin(
        &mut self,
        name: &str,
        page: &str,
        (paper, look): (usize, usize),
        at: Vec2,
    ) -> Result {
        self.show(page, (paper, look), at)?;
        let scene = SCENES.iter().find(|s| s.name == name).ok_or("no such scene")?;
        self.film = Some(Film::begin(scene, self.studio.folder)?);
        self.wait(0.4)
    }

    fn step(&mut self, events: impl IntoIterator<Item = Event>) -> Result {
        self.studio.send(events);
        while !self.studio.app.waterworks.map_is_ready()? {
            std::thread::sleep(std::time::Duration::from_millis(2));
            self.studio.h.step(&mut self.studio.app, 0.0, []);
        }
        self.frames += 1;
        let picture = self.studio.h.picture();
        if let Some(reel) = &mut self.reel {
            return reel.add(&picture, self.at, self.down, self.finger);
        }
        let Some(film) = &mut self.film else { return Ok(()) };
        film.add(picture, (self.at, self.down, self.finger))
    }

    pub(super) fn wait(&mut self, seconds: f64) -> Result {
        (0..(seconds / FRAME).round() as usize).try_for_each(|_| self.step([]))
    }

    /// Moves the pointer like a hand does: slow at both ends, and not quite straight.
    pub(super) fn glide(&mut self, to: Vec2, seconds: f64) -> Result {
        let (from, n) = (self.at, (seconds / FRAME).round().max(1.0) as usize);
        let way = to - from;
        let bow = if self.down { 0.0 } else { 0.06 };
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let k = t * t * t * (t * (6.0 * t - 15.0) + 10.0);
            let side = vec2(-way.y, way.x) * (bow * (std::f32::consts::PI * k).sin());
            self.at = from + way * k + side;
            self.moved()?;
        }
        Ok(())
    }

    fn moved(&mut self) -> Result {
        match (self.finger, self.down) {
            (false, _) => self.step([Event::PointerMoved(self.at)]),
            (true, true) => self.step([Event::Touch(Touch::Moved, self.at)]),
            // A finger in the air is not noticed.
            (true, false) => self.step([]),
        }
    }

    /// Throws what is below the finger, which is still fast when it lets go.
    pub(super) fn throw(&mut self, from: Vec2, way: Vec2) -> Result {
        self.glide(from, 0.4)?;
        self.down = true;
        self.step([Event::Touch(Touch::Down, from)])?;
        for i in 1..=16 {
            let t = i as f32 / 16.0;
            self.at = from + way * (t * t);
            self.moved()?;
        }
        self.release()
    }

    pub(super) fn press(&mut self) -> Result {
        self.down = true;
        let finger = Event::Touch(Touch::Down, self.at);
        self.step([if self.finger { finger } else { Event::PointerDown }])?;
        self.wait(0.12)
    }

    pub(super) fn release(&mut self) -> Result {
        self.down = false;
        let finger = Event::Touch(Touch::Up, self.at);
        self.step([if self.finger { finger } else { Event::PointerUp }])
    }

    pub(super) fn click(&mut self, at: Vec2) -> Result {
        let far = (at - self.at).length();
        self.glide(at, f64::from(0.3 + far / 1600.0))?;
        self.wait(0.08)?;
        self.press()?;
        self.release()
    }

    pub(super) fn double_click(&mut self, at: Vec2) -> Result {
        self.click(at)?;
        self.press()?;
        self.release()
    }

    pub(super) fn click_on(&mut self, name: &str) -> Result {
        self.click(self.studio.find(name)?)
    }

    pub(super) fn drag(&mut self, from: Vec2, to: Vec2, seconds: f64) -> Result {
        let far = (from - self.at).length();
        self.glide(from, f64::from(0.3 + far / 1600.0))?;
        self.press()?;
        self.glide(to, seconds)?;
        self.wait(0.12)?;
        self.release()
    }

    /// Place on a slider, from 0 at its left to 1 at its right end.
    pub(super) fn on_slider(&self, name: &str, part: f32) -> Result<Vec2> {
        let r = self.studio.place(name)?.shrink(12.0);
        Ok(vec2(r.min.x + r.width() * part, r.center().y))
    }

    pub(super) fn type_text(&mut self, text: &str) -> Result {
        for c in text.chars() {
            self.step([Event::Text(c.into())])?;
            self.wait(if c == ' ' { 0.1 } else { 0.065 })?;
        }
        Ok(())
    }

    pub(super) fn key(&mut self, key: Key) -> Result {
        self.step([Event::Key(key)])
    }

    /// Presses a letter while Ctrl or Command is held.
    pub(super) fn shortcut(&mut self, key: char) -> Result {
        let held = Modifiers { ctrl: true, command: true, ..Modifiers::default() };
        self.step([Event::Modifiers(held), Event::Key(Key::Char(key))])?;
        self.step([Event::Modifiers(Modifiers::default())])
    }

    /// Opens the commands from the keyboard and runs one.
    pub(super) fn command(&mut self, words: &str) -> Result {
        self.shortcut('k')?;
        self.wait(0.45)?;
        self.type_text(words)?;
        self.wait(0.45)?;
        self.key(Key::Enter)
    }

    /// Turns the wheel by so many points, evenly over some seconds.
    pub(super) fn scroll(&mut self, by: f32, seconds: f64) -> Result {
        let n = (seconds / FRAME).round().max(1.0);
        (0..n as usize).try_for_each(|_| self.step([Event::Scroll(vec2(0.0, by / n as f32))]))
    }

    /// Pulls the mark in the dock to another page.
    pub(super) fn go(&mut self, from: &str, to: &str, seconds: f64) -> Result {
        let (from, to) = (self.studio.find(from)?, self.studio.find(to)?);
        self.drag(from, to, seconds)
    }
}
