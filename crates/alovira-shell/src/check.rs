//! Looks for what cannot be read or hit in a window.

use std::collections::HashSet;
use std::fmt;

use alovira_core::context::{FrameOutput, Movable};
use alovira_core::paint::{Draw, Mask, Op, Paint};
use alovira_core::{Color, Rect, TextEngine, Vec2, vec2};

use crate::{Error, Headless, Picture, Program};

/// Fingers and shaky hands need this many points.
const TARGET: f32 = 24.0;

/// What is wrong with a part of a window.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Flaw {
    /// There is no room for all of a text, so it ends in dots.
    Shortened,
    /// A text goes beyond the window, and nothing scrolls it into sight.
    CutOff,
    /// Two texts lie on each other.
    Overlapping,
    /// A text looks too much like what is behind it. This is the contrast, 1 to 21.
    Faint(f32),
    /// Something to press is less than 24 points wide or high.
    Small(Vec2),
    /// Something to press has no name for people who do not see it.
    Nameless,
}

impl Flaw {
    /// Its kind, without the numbers.
    fn kind(self) -> std::mem::Discriminant<Self> {
        std::mem::discriminant(&self)
    }
}

/// How the window was when a [`Finding`] was made.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Look {
    /// Size of the window in points.
    pub size: Vec2,
    /// Whether it was dark.
    pub dark: bool,
    /// By how much of their length the labels were longer.
    pub longer: f32,
}

/// Something in a window that some people cannot read or hit.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Finding {
    /// What is wrong.
    pub flaw: Flaw,
    /// The text that it is about, or the name or the role of a widget.
    pub what: String,
    /// Where it is in the window, in points.
    pub place: Rect,
    /// How the window was. In others it may be there as well.
    pub look: Look,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let what: String = self.what.chars().take(60).collect();
        write!(f, "{what:?} ")?;
        match self.flaw {
            Flaw::Shortened => write!(f, "is shortened")?,
            Flaw::CutOff => write!(f, "goes beyond the window")?,
            Flaw::Overlapping => write!(f, "lies on another text")?,
            Flaw::Faint(contrast) => write!(f, "is hard to read, its contrast is {contrast:.1}")?,
            Flaw::Small(s) => write!(f, "is hard to hit with {:.0} x {:.0} points", s.x, s.y)?,
            Flaw::Nameless => write!(f, "has no name")?,
        }
        let Look { size, dark, longer } = self.look;
        let light = if dark { "dark" } else { "light" };
        write!(f, " at {:.0}, {:.0}", self.place.min.x, self.place.min.y)?;
        write!(f, " ({:.0} x {:.0}, {light}", size.x, size.y)?;
        if longer > 0.0 {
            write!(f, ", labels {:.0}% longer", longer * 100.0)?;
        }
        write!(f, ")")
    }
}

/// Looks at a program in windows of several sizes, light and dark, also with longer labels, and finds
/// what cannot be read or hit there.
///
/// It draws the program without a window, so it runs in tests and on servers with a graphics card,
/// also one that is only simulated.
///
/// ```no_run
/// use alovira_core::Ui;
/// use alovira_shell::ScreenCheck;
/// use alovira_widgets::Widgets;
///
/// #[test]
/// fn everything_can_be_read() {
///     let mut program = |ui: &mut Ui| _ = ui.button("Save");
///     let found = ScreenCheck::new().run(&mut program).unwrap();
///     assert!(found.is_empty(), "{found:#?}");
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only looks with `run`"]
pub struct ScreenCheck {
    sizes: Vec<(u32, u32)>,
    dark: Vec<bool>,
    longer: Vec<f32>,
    contrast: f32,
}

impl Default for ScreenCheck {
    fn default() -> Self {
        Self::new()
    }
}

impl ScreenCheck {
    /// Looks at a small and a large window, both light and dark, with the labels as they are and 35%
    /// longer, as they may be in another language.
    pub fn new() -> Self {
        Self {
            sizes: vec![(480, 640), (1280, 800)],
            dark: vec![false, true],
            longer: vec![0.0, 0.35],
            contrast: 3.0,
        }
    }

    /// Sizes of the window in points.
    pub fn sizes(mut self, sizes: impl IntoIterator<Item = (u32, u32)>) -> Self {
        self.sizes = sizes.into_iter().collect();
        self
    }

    /// Whether the theme is dark, for programs with only one of the two. A program that sets the theme
    /// in every frame decides that itself.
    pub fn dark(mut self, dark: impl IntoIterator<Item = bool>) -> Self {
        self.dark = dark.into_iter().collect();
        self
    }

    /// By how much of their length labels get longer. 0 leaves them as they are.
    pub fn longer(mut self, shares: impl IntoIterator<Item = f32>) -> Self {
        self.longer = shares.into_iter().collect();
        self
    }

    /// The least contrast of text, from 1 to 21. It is 3. Rules for public services ask for 4.5.
    pub fn contrast(mut self, least: f32) -> Self {
        self.contrast = least;
        self
    }

    /// Looks at everything. What is wrong in several windows is only named for the first.
    pub fn run(&self, program: &mut impl Program) -> Result<Vec<Finding>, Error> {
        let mut h = Headless::new(100, 100, 2.0)?;
        Ok(self.run_in(&mut h, program))
    }

    /// Like [`ScreenCheck::run`], with a program that runs already, such as one in which a dialog was
    /// opened. Afterwards the window is as it was.
    pub fn run_in(&self, h: &mut Headless, program: &mut impl Program) -> Vec<Finding> {
        let (before, dark) = (h.size(), h.ctx.theme.dark);
        let mut all: Vec<Finding> = Vec::new();
        for &(width, height) in &self.sizes {
            h.resize(width * 2, height * 2, 2.0);
            for &longer in &self.longer {
                h.ctx.text.set_longer(longer);
                for &dark in &self.dark {
                    h.ctx.theme.dark = dark;
                    for f in h.check(program, self.contrast, longer) {
                        let same =
                            |o: &Finding| (o.flaw.kind(), &o.what) == (f.flaw.kind(), &f.what);
                        if !all.iter().any(same) {
                            all.push(f);
                        }
                    }
                }
            }
        }
        h.ctx.text.set_longer(0.0);
        h.ctx.theme.dark = dark;
        let ((width, height), scale) = before;
        h.resize(width, height, scale);
        all
    }
}

impl Headless {
    /// Waits until nothing moves. What never rests is looked at as it is after some seconds.
    fn come_to_rest(&mut self, program: &mut impl Program) {
        // Few and small pictures are enough for the way there. The last ones have the full size.
        const FRAME: f64 = 1.0 / 20.0;
        let ((width, height), scale) = self.size();
        let part = |v: u32| (v as f32 / scale).round() as u32;
        self.resize(part(width), part(height), 1.0);
        self.settle_in(program, 4.0, FRAME);
        self.resize(width, height, scale);
        self.settle_in(program, 1.0, FRAME);
        self.step(program, FRAME, []);
    }

    /// Finds what cannot be read or hit in the window as it is now, once everything came to rest.
    pub(crate) fn check(
        &mut self,
        program: &mut impl Program,
        contrast: f32,
        longer: f32,
    ) -> Vec<Finding> {
        let listens = self.ctx.accessibility();
        self.ctx.set_accessibility(true);
        self.come_to_rest(program);
        let size = self.ctx.screen().size();
        let look = Look { size, dark: self.ctx.theme.dark, longer };
        let mut found = Vec::new();
        if let Some(mut out) = self.output.take() {
            let with = self.picture();
            let without = self.picture_without_text(&mut out);
            let texts = texts(&out);
            let movable = self.ctx.movable_areas().to_vec();
            let mut add = |flaw, what: &str, place| {
                found.push(Finding { flaw, what: what.into(), place, look });
            };
            widgets(&out, &movable, &mut add);
            for (i, t) in texts.iter().enumerate() {
                if t.shortened {
                    add(Flaw::Shortened, t.said, t.place);
                }
                if is_cut_off(t, size, &movable) {
                    add(Flaw::CutOff, t.said, t.place);
                }
                if texts[i + 1..].iter().any(|over| lies_on(over, t, &out.draws.draws)) {
                    add(Flaw::Overlapping, t.said, t.place);
                }
            }
            // What fades at the edge of a list comes into sight with it.
            for t in texts.iter().filter(|t| !(t.fades && is_moved(t.seen, &movable))) {
                let reached = contrast_in(&with, &without, t.seen, self.scale());
                if let Some(reached) = reached.filter(|c| *c < contrast) {
                    add(Flaw::Faint(reached), t.said, t.place);
                }
            }
            self.output = Some(out);
        }
        self.ctx.set_accessibility(listens);
        found
    }
}

/// A text that can be seen.
struct Seen<'a> {
    /// Its place among the drawings.
    at: usize,
    said: &'a str,
    /// Where its letters are, also beyond what is shown.
    place: Rect,
    /// The part that is shown.
    seen: Rect,
    clip: Rect,
    shortened: bool,
    /// Some of it is cut off, or dissolves at an edge.
    fades: bool,
}

fn texts(out: &FrameOutput) -> Vec<Seen<'_>> {
    let draws = &out.draws.draws;
    let seen = draws.iter().enumerate().filter_map(|(at, d)| {
        let Op::Text { origin, layout, color, scale, angle } = &d.op else { return None };
        // What is turned off or on its way out is faint on purpose.
        if d.opacity < 0.9 || color.a < 0.05 || *angle != 0.0 {
            return None;
        }
        let lines = layout.lines.iter().map(|l| l.rect).reduce(Rect::union)?;
        let place = Rect::from_min_max(
            *origin + lines.min * *scale,
            *origin + vec2(lines.max.x, lines.max.y) * *scale,
        );
        let seen = place.intersect(d.clip);
        // Something that was drawn later covers it.
        let hidden = seen.is_empty() || draws[at + 1..].iter().any(|over| covers(over, seen));
        let said = TextEngine::without_added(layout.text()).trim();
        let is_word = said.chars().any(char::is_alphanumeric);
        (!hidden && is_word).then_some(Seen {
            at,
            said,
            place,
            seen,
            clip: d.clip,
            shortened: layout.is_shortened(),
            fades: seen.size() != place.size() || dissolves(d, place, &out.draws.masks),
        })
    });
    seen.collect()
}

/// The least opacity of a paint.
fn opacity(paint: &Paint) -> f32 {
    match paint {
        Paint::Solid(c) => c.a,
        Paint::Linear { from, to, .. } => from.a.min(to.a),
        _ => 1.0,
    }
}

/// Whether nothing or little can be seen of a place behind a drawing.
fn covers(d: &Draw, place: Rect) -> bool {
    let inside = |r: Rect| r.intersect(d.clip).contains(place.center());
    match &d.op {
        Op::Fill { outline, paint } => {
            d.opacity > 0.3 && opacity(paint) * d.opacity > 0.3 && inside(outline.bounds())
        }
        Op::Image { outline, .. } => d.opacity > 0.3 && inside(outline.bounds()),
        Op::Glass(g) => g.presence > 0.3 && inside(g.body()),
        Op::Blur { outline, amount, .. } => *amount > 0.3 && inside(outline.bounds()),
        _ => false,
    }
}

/// Whether a mask makes some of a place clearer than the rest.
fn dissolves(d: &Draw, place: Rect, masks: &[Mask]) -> bool {
    let (from, to) = (d.masks.0 as usize, d.masks.1 as usize);
    masks.get(from..to).unwrap_or_default().iter().filter(|m| !m.outside).any(|m| {
        let whole = m.outline.bounds().inset(m.feather);
        whole.intersect(place) != place
    })
}

/// Whether the user can move what is in the middle of a place.
fn is_moved(place: Rect, movable: &[Movable]) -> bool {
    movable.iter().any(|m| m.moves != [false; 2] && m.area.expand(1.0).contains(place.center()))
}

/// Whether a part of a text is beyond the window, where nothing brings it back.
fn is_cut_off(t: &Seen<'_>, window: Vec2, movable: &[Movable]) -> bool {
    /// Letters do not fill their line.
    const SLACK: f32 = 3.0;
    let moves = |axis: usize| {
        let mut areas = movable.iter().filter(|m| m.moves[axis]);
        areas.any(|m| m.area.expand(1.0).contains(t.seen.center()))
    };
    let (p, c) = (t.place, t.clip);
    let beyond = |from: f32, to: f32, clip_from: f32, clip_to: f32, size: f32| {
        (from < -SLACK && clip_from <= 0.0) || (to > size + SLACK && clip_to >= size)
    };
    (beyond(p.min.x, p.max.x, c.min.x, c.max.x, window.x) && !moves(0))
        || (beyond(p.min.y, p.max.y, c.min.y, c.max.y, window.y) && !moves(1))
}

/// Whether the letters of two texts are in the same place, with nothing between them.
fn lies_on(over: &Seen<'_>, under: &Seen<'_>, draws: &[Draw]) -> bool {
    // The upper and lower part of a line mostly are empty.
    let letters = |r: Rect| r.expand2(vec2(-1.0, -0.22 * r.height().min(40.0)));
    let both = letters(over.seen).intersect(letters(under.seen));
    // Letters that change into others are drawn twice.
    !both.is_empty()
        && both.width() > 3.0
        && both.height() > 2.0
        && over.said != under.said
        && !draws[under.at + 1..over.at].iter().any(|d| covers(d, both))
}

fn widgets(out: &FrameOutput, movable: &[Movable], add: &mut impl FnMut(Flaw, &str, Rect)) {
    let nodes = out.access.iter().flatten().filter(|n| n.focusable && !n.disabled);
    let mut named = HashSet::new();
    for n in nodes {
        // On a canvas, the size counts that it has when the user zooms in.
        let zoomed = |m: &&Movable| m.zoom > 0.0 && m.area.contains(n.rect.center());
        let zoom = movable.iter().filter(zoomed).map(|m| m.zoom).fold(1.0, f32::min);
        let size = n.rect.size() * (1.0 / zoom);
        let role = format!("{:?}", n.role);
        if n.name.trim().is_empty() {
            add(Flaw::Nameless, &role, n.rect);
        } else if named.insert(n.id) && (size.x < TARGET - 0.5 || size.y < TARGET - 0.5) {
            add(Flaw::Small(size), &n.name, n.rect);
        }
    }
}

/// The highest contrast between a picture and the same one without its text. Nothing where they are
/// the same, because there the text is not seen.
fn contrast_in(with: &Picture, without: &Picture, place: Rect, scale: f32) -> Option<f32> {
    let to = |v: f32, most: u32| ((v * scale).max(0.0) as u32).min(most);
    let (x0, x1) = (to(place.min.x, with.width), to(place.max.x, with.width));
    let (y0, y1) = (to(place.min.y, with.height), to(place.max.y, with.height));
    let color = |p: [u8; 4]| {
        Color::rgb(f32::from(p[0]) / 255.0, f32::from(p[1]) / 255.0, f32::from(p[2]) / 255.0)
    };
    let mut best: Option<f32> = None;
    for y in y0..y1 {
        for x in x0..x1 {
            let (Some(a), Some(b)) = (with.pixel(x, y), without.pixel(x, y)) else { continue };
            if a != b {
                let c = color(a).contrast(color(b));
                best = Some(best.map_or(c, |most| most.max(c)));
            }
        }
    }
    best
}
