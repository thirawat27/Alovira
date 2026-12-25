//! Measures what pages and interactions cost, without a window.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use alovira::context::Performance;
use alovira::input::{Event, Key};
use alovira::prelude::*;

use crate::capture::{Result, Studio, pages};

const ROUNDS: usize = 40;

#[derive(Default)]
struct Samples {
    ui: Vec<f32>,
    encode: Vec<f32>,
    gpu: Vec<f32>,
    redrawn: u64,
    captured: u64,
    passes: u32,
    frames: u32,
}

impl Samples {
    fn add(&mut self, s: &mut Studio<'_>) {
        // The numbers are smoothed over frames unless they start over.
        let p = std::mem::take(&mut s.h.ctx.performance);
        self.ui.push(p.ui_ms);
        self.encode.push(p.encode_ms);
        self.gpu.extend(p.gpu_ms);
        self.redrawn += s.h.stats.redrawn;
        self.captured += s.h.stats.captured;
        self.passes = self.passes.max(s.h.stats.passes);
        self.frames += 1;
    }

    fn add_frames(&mut self, s: &mut Studio<'_>, n: usize) {
        for _ in 0..n {
            s.frames(1);
            self.add(s);
        }
    }

    fn row(&mut self, name: &str) -> String {
        let n = u64::from(self.frames.max(1)) * 1000;
        format!(
            "{name:22} {:7.3} {:7.3} {:7.3} {:7.3} {:6} {:6} {:6} {:6}",
            median(&mut self.ui),
            median(&mut self.encode),
            median(&mut self.gpu),
            self.gpu.last().copied().unwrap_or_default(),
            self.redrawn / n,
            self.captured / n,
            self.passes,
            self.frames,
        )
    }
}

/// Middle of the values, which are sorted on the way.
fn median(values: &mut [f32]) -> f32 {
    values.sort_by(f32::total_cmp);
    values.get(values.len() / 2).copied().unwrap_or_default()
}

/// One frame after the other until nothing moves, for at most five seconds.
fn watch(s: &mut Studio<'_>) -> Samples {
    const MOST: u32 = 300;
    let mut out = Samples::default();
    let mut calm = 0;
    while calm < 4 && out.frames < MOST {
        s.frames(1);
        out.add(s);
        calm = if s.h.repaint() == alovira::context::Repaint::Now { 0 } else { calm + 1 };
    }
    out
}

/// Writes a table of all measurements to a file and to the terminal.
pub fn run(file: &Path, size: (u32, u32, f32)) -> Result {
    let mut s = Studio::new(size, Path::new("."))?;
    let mut out = format!("{}, {} x {} pixels at {}\n", s.h.describe(), size.0, size.1, size.2);
    writeln!(
        out,
        "{:22} {:>7} {:>7} {:>7} {:>7} {:>6} {:>6} {:>6} {:>6}",
        "", "ui ms", "enc ms", "gpu ms", "gpu max", "kpx", "copied", "passes", "frames"
    )?;
    measure_pages(&mut s, &mut out)?;
    measure_finishes(&mut s, &mut out)?;
    measure_moves(&mut s, &mut out)?;
    std::fs::write(file, &out)?;
    print!("{out}");
    Ok(())
}

/// Every page, drawn completely in each frame and at rest.
fn measure_pages(s: &mut Studio<'_>, out: &mut String) -> Result {
    for (page, wallpaper) in pages() {
        s.open(page, wallpaper)?;
        for full in [true, false] {
            s.h.renderer().full_redraw = full;
            s.frames(4);
            s.h.ctx.performance = Performance::default();
            let mut samples = Samples::default();
            samples.add_frames(s, ROUNDS);
            let name = format!("{page} {}", if full { "full" } else { "still" });
            writeln!(out, "{}", samples.row(&name))?;
        }
    }
    Ok(())
}

/// The same page made of everything. They take turns, because graphics cards change their speed
/// as they get warm.
fn measure_finishes(s: &mut Studio<'_>, out: &mut String) -> Result {
    const TURNS: usize = 8;
    s.open("Settings", 2)?;
    s.h.renderer().full_redraw = true;
    let mut finishes = Finish::ALL.map(|f| (f, Samples::default()));
    for _ in 0..TURNS {
        for ((_, finish), samples) in &mut finishes {
            s.h.ctx.theme = s.h.ctx.theme.clone().made_of(*finish);
            // The time of a frame is known some frames later.
            s.frames(8);
            samples.add_frames(s, ROUNDS / TURNS);
        }
    }
    for ((name, _), samples) in &mut finishes {
        writeln!(out, "{}", samples.row(&format!("made of {}", name.to_lowercase())))?;
    }
    s.h.renderer().full_redraw = false;
    s.h.ctx.theme = s.h.ctx.theme.clone().made_of(Finish::GLASS);
    Ok(())
}

/// What happens while things move.
fn measure_moves(s: &mut Studio<'_>, out: &mut String) -> Result {
    let mut moves: BTreeMap<&str, Samples> = BTreeMap::new();
    s.open("Music", 0)?;
    (s.app.page, s.app.wallpaper) = (2, 3);
    moves.insert("change page", watch(s));
    s.open("Messages", 1)?;
    let mut scroll = Samples::default();
    let middle = s.h.ctx.screen().center();
    s.send([Event::PointerMoved(middle)]);
    for i in 0..60 {
        s.send([Event::Scroll(vec2(0.0, if i < 30 { 40.0 } else { -40.0 }))]);
        scroll.add(s);
    }
    moves.insert("scroll", scroll);
    s.open("Weather", 3)?;
    s.click_on("Add")?;
    moves.insert("open sheet", watch(s));
    s.key(Key::Escape);
    moves.insert("close sheet", watch(s));
    s.open("Photos", 4)?;
    s.click_on("More")?;
    moves.insert("open menu", watch(s));
    s.key(Key::Escape);
    watch(s);
    for (name, samples) in &mut moves {
        writeln!(out, "{}", samples.row(name))?;
    }
    Ok(())
}
