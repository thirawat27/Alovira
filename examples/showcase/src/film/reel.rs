//! One long film in chapters. The picture goes close to what matters, rings mark it, and a line of
//! text tells what it is.

mod stage;
mod words;

use std::io::Write;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};

use alovira::prelude::*;
use alovira::{Picture, Role};

use self::stage::{FRAME_SIZE, POINTS, Stage};
use self::words::{Plate, Words};
use super::camera::{Camera, draw_finger, draw_pointer};
use super::chapters::CHAPTERS;
use crate::capture::{FRAME, Result, Studio};

/// Pixels per point in the pictures of the showcase. There are more than the film shows, so it stays
/// sharp from close by.
const SCALE: f32 = 2.25;

/// A chapter: the name of its file, and what happens in it.
pub(super) struct Chapter {
    pub(super) name: &'static str,
    pub(super) play: fn(&mut Camera) -> Result,
}

/// Goes from 0 to 1, slow at both ends.
fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * t * (t * (6.0 * t - 15.0) + 10.0)
}

/// Something with an opacity that goes towards its goal.
#[derive(Default)]
struct Fade {
    now: f32,
    goal: f32,
}

impl Fade {
    fn step(&mut self, seconds: f32) {
        let by = FRAME as f32 / seconds;
        self.now = self.goal.clamp(self.now - by, self.now + by);
    }
}

/// Puts the pictures of the showcase on a stage, and films that.
pub(super) struct Reel {
    ffmpeg: Child,
    stage: Stage,
    words: Words,
    /// Lines of text, the last one being the one that stays.
    lines: Vec<(Plate, Fade)>,
    /// Whether the showcase is on the stage.
    shown: Fade,
    /// Where the button was pressed, and how long ago.
    presses: Vec<(Vec2, f32)>,
    was_down: bool,
}

impl Reel {
    fn begin(name: &str, folder: &Path) -> Result<Self> {
        let (width, height) = FRAME_SIZE;
        let mut ffmpeg = Command::new("ffmpeg");
        ffmpeg.args(["-y", "-v", "error", "-f", "rawvideo", "-pix_fmt", "rgba", "-r", "60"]);
        ffmpeg.args(["-s", &format!("{width}x{height}"), "-i", "-"]);
        let color = "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p";
        ffmpeg.args(["-vf", color, "-c:v", "libx264", "-preset", "medium", "-crf", "19"]);
        ffmpeg.args(["-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709"]);
        ffmpeg.args(["-movflags", "+faststart"]).arg(folder.join(format!("{name}.mp4")));
        let ffmpeg = ffmpeg
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|e| format!("ffmpeg does not start, is it installed? {e}"))?;
        Ok(Self {
            ffmpeg,
            stage: Stage::new(),
            words: Words::new()?,
            lines: Vec::new(),
            shown: Fade::default(),
            presses: Vec::new(),
            was_down: false,
        })
    }

    /// Films one frame.
    pub(super) fn add(&mut self, picture: &Picture, at: Vec2, down: bool, finger: bool) -> Result {
        self.shown.step(0.3);
        self.lines.iter_mut().for_each(|l| l.1.step(0.25));
        self.lines.retain(|l| l.1.now > 0.0 || l.1.goal > 0.0);
        if down && !self.was_down && !finger {
            self.presses.push((at, 0.0));
        }
        self.was_down = down;
        self.presses.retain_mut(|p| {
            p.1 += FRAME as f32 / 0.5;
            p.1 < 1.0
        });

        let shown = ease(self.shown.now);
        let mut frame = self.stage.draw(picture, shown);
        let width = FRAME_SIZE.0;
        if shown > 0.99 {
            for (place, age) in &self.presses {
                stage::ripple(&mut frame, self.stage.on_frame(*place), *age);
            }
            let (tip, size) = (self.stage.on_frame(at), 1.9 * self.stage.zoom().sqrt());
            match finger {
                false => draw_pointer(&mut frame, width, tip, size, down),
                true if down => draw_finger(&mut frame, width, tip, size),
                true => {}
            }
        }
        for (plate, fade) in &self.lines {
            plate.draw(&mut frame, width, ease(fade.now), (1.0 - ease(fade.now)) * 14.0);
        }
        self.ffmpeg.stdin.as_mut().ok_or("ffmpeg takes no pictures")?.write_all(&frame)?;
        Ok(())
    }

    fn end(mut self) -> Result {
        drop(self.ffmpeg.stdin.take());
        succeeded(self.ffmpeg.wait()?)
    }
}

/// Films all chapters and joins them, or films only the one with this name.
pub fn run(folder: &Path, only: Option<&str>) -> Result {
    std::fs::create_dir_all(folder)?;
    let chosen = |c: &&Chapter| only.is_none_or(|o| o == c.name);
    if CHAPTERS.iter().filter(chosen).count() == 0 {
        let names: Vec<_> = CHAPTERS.iter().map(|c| c.name).collect();
        return Err(format!("no such chapter; there are {}", names.join(", ")).into());
    }
    for chapter in CHAPTERS.iter().filter(chosen) {
        let size = POINTS * SCALE;
        let studio = Studio::new((size.x as u32, size.y as u32, SCALE), folder)?;
        let mut camera = Camera::new(studio, POINTS * 0.5);
        camera.reel = Some(Box::new(Reel::begin(chapter.name, folder)?));
        (chapter.play)(&mut camera).map_err(|e| format!("{}: {e}", chapter.name))?;
        camera.leave()?;
        let Camera { reel, frames, .. } = camera;
        reel.map_or(Ok(()), |r| r.end())?;
        println!("{:10} {:5.1} s", chapter.name, frames as f64 * FRAME);
    }
    if only.is_some() {
        return Ok(());
    }
    join(folder)?;
    cut(folder)
}

/// Puts the chapters behind each other.
fn join(folder: &Path) -> Result {
    let list = folder.join("chapters.txt");
    let files: String = CHAPTERS.iter().map(|c| format!("file '{}.mp4'\n", c.name)).collect();
    std::fs::write(&list, files)?;
    let mut ffmpeg = Command::new("ffmpeg");
    ffmpeg.args(["-y", "-v", "error", "-f", "concat", "-i"]).arg(&list);
    ffmpeg.args(["-c", "copy", "-movflags", "+faststart"]).arg(folder.join("showcase.mp4"));
    let status = ffmpeg.status()?;
    std::fs::remove_file(list)?;
    succeeded(status)
}

/// Some seconds of some chapters: the name, the first second, and how many.
const TOUR: [(&str, f32, f32); 10] = [
    ("music", 2.0, 3.2),
    ("glass", 7.6, 3.0),
    ("looks", 3.6, 2.4),
    ("looks", 8.2, 4.2),
    ("moving", 2.2, 3.2),
    ("rows", 6.0, 3.0),
    ("figures", 13.4, 2.6),
    ("maps", 8.6, 7.6),
    ("sheets", 2.2, 3.2),
    ("assistant", 8.0, 3.0),
];

/// Makes a short moving picture of the best parts, which plays inside of a README.
fn cut(folder: &Path) -> Result {
    let mut ffmpeg = Command::new("ffmpeg");
    ffmpeg.args(["-y", "-v", "error"]);
    for (name, start, length) in TOUR {
        ffmpeg.args(["-ss", &start.to_string(), "-t", &length.to_string(), "-i"]);
        ffmpeg.arg(folder.join(format!("{name}.mp4")));
    }
    let shape = format!("concat=n={},fps=30,scale=960:-2:flags=lanczos", TOUR.len());
    ffmpeg.args(["-filter_complex", &shape, "-c:v", "libwebp_anim", "-quality", "50"]);
    ffmpeg.args(["-compression_level", "4", "-loop", "0"]).arg(folder.join("tour.webp"));
    succeeded(ffmpeg.status()?)
}

fn succeeded(status: ExitStatus) -> Result {
    if status.success() { Ok(()) } else { Err(format!("ffmpeg failed: {status}").into()) }
}

/// What only the long film can do.
impl Camera<'_> {
    fn reel(&mut self) -> Result<&mut Reel> {
        Ok(self.reel.as_mut().ok_or("this film has no chapters")?)
    }

    /// Opens a page, and tells below it what the chapter is about.
    pub(super) fn chapter(
        &mut self,
        title: &str,
        page: &str,
        (paper, look): (usize, usize),
        at: Vec2,
    ) -> Result {
        self.show(page, (paper, look), at)?;
        self.reel()?.shown.goal = 1.0;
        self.say(title)?;
        self.wait(1.9)
    }

    /// The window goes away at the end, and the next chapter brings its own.
    fn leave(&mut self) -> Result {
        let reel = self.reel()?;
        reel.lines.iter_mut().for_each(|l| l.1.goal = 0.0);
        reel.shown.goal = 0.0;
        reel.stage.ring = None;
        self.wait(0.3)
    }

    /// Writes a line below the picture. An empty one takes the last away.
    pub(super) fn say(&mut self, text: &str) -> Result {
        let reel = self.reel()?;
        reel.lines.iter_mut().for_each(|l| l.1.goal = 0.0);
        if !text.is_empty() {
            let line = reel.words.line(text)?;
            reel.lines.push((line, Fade { now: 0.0, goal: 1.0 }));
        }
        Ok(())
    }

    /// Goes closer to a place while everything goes on.
    pub(super) fn near(&mut self, place: Rect) -> Result {
        self.reel()?.stage.aim(place);
        Ok(())
    }

    /// Goes closer to a widget, with this much room around it.
    pub(super) fn near_to(&mut self, name: &str, room: f32) -> Result {
        let place = self.studio.place(name)?.expand(room);
        self.near(place)
    }

    /// Goes back until the whole window is seen.
    pub(super) fn far(&mut self) -> Result {
        self.near(Rect::from_min_size(Vec2::ZERO, POINTS))
    }

    /// Draws a ring around a place and darkens the rest, for some seconds.
    pub(super) fn ring(&mut self, place: Rect, seconds: f64) -> Result {
        self.reel()?.stage.ring = Some(stage::Ring::new(place.expand(6.0), seconds as f32));
        self.wait(seconds)
    }

    /// Opens a tab of the page. The names in the dock and on the page may be the same.
    pub(super) fn tab(&mut self, name: &str) -> Result {
        let nodes = self.studio.h.output.as_ref().and_then(|o| o.access.as_ref());
        let dock = POINTS.y - 90.0;
        let tab = nodes.and_then(|n| {
            n.iter().find(|n| n.role == Role::Tab && n.name == name && n.rect.min.y < dock)
        });
        let at = tab.ok_or_else(|| format!("no tab is called {name}"))?.rect.center();
        self.click(at)
    }
}
