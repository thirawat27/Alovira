//! Text: finding fonts, shaping, wrapping, measuring and turning glyphs into pixels.

mod mark;

use std::collections::HashSet;
use std::hash::Hasher;
use std::ops::{Range, RangeInclusive};
use std::sync::{Arc, Weak};

use cosmic_text::{
    Attrs, Buffer, CacheKey, CacheKeyFlags, Ellipsize, EllipsizeHeightLimit, Family, FontSystem,
    LayoutGlyph, LayoutRun, Metrics, Shaping, Style, SwashCache, SwashContent, Wrap, fontdb,
    skrifa,
};

pub use self::mark::{Mark, Span};
use crate::color::Color;
use crate::geometry::{Rect, Vec2, rect, vec2};
use crate::id::{IdHasher, IdMap};

/// Thickness of letters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub enum Weight {
    Light,
    #[default]
    Regular,
    Medium,
    Semibold,
    Bold,
}

impl Weight {
    fn number(self) -> u16 {
        match self {
            Self::Light => 300,
            Self::Regular => 400,
            Self::Medium => 500,
            Self::Semibold => 600,
            Self::Bold => 700,
        }
    }
}

/// How text looks and what happens when it does not fit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextStyle {
    /// Font size in points.
    pub size: f32,
    /// Thickness of the letters.
    pub weight: Weight,
    /// Use a font whose letters all have the same width.
    pub monospace: bool,
    /// Height of a line as a multiple of the font size.
    pub line_height: f32,
    /// Most lines to show. Text that needs more ends in an ellipsis. Zero means no limit.
    pub max_lines: usize,
}

impl TextStyle {
    /// Regular text of a size in points.
    pub const fn new(size: f32) -> Self {
        Self { size, weight: Weight::Regular, monospace: false, line_height: 1.28, max_lines: 0 }
    }

    /// Changes the weight.
    pub const fn weight(self, weight: Weight) -> Self {
        Self { weight, ..self }
    }

    /// Switches to letters of equal width.
    pub const fn monospace(self) -> Self {
        Self { monospace: true, ..self }
    }

    /// Limits the text to some lines and ends it in an ellipsis.
    pub const fn max_lines(self, max_lines: usize) -> Self {
        Self { max_lines, ..self }
    }
}

/// One glyph of a [`TextLayout`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glyph {
    /// Place on the baseline, relative to the top left corner of the layout.
    pub position: Vec2,
    /// Font size in points.
    pub size: f32,
    /// Its color, when a [`Mark`] gives it one of its own.
    pub color: Option<Color>,
    font: fontdb::ID,
    index: u16,
    weight: fontdb::Weight,
    flags: CacheKeyFlags,
}

/// Identifies the pixels of a glyph at one size and sub-pixel offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GlyphKey(CacheKey);

impl Glyph {
    /// Key of the pixels of this glyph, and the whole pixel they are placed at, when the
    /// layout is drawn at `origin` in physical pixels.
    pub fn place(&self, origin: Vec2, scale: f32) -> (GlyphKey, [i32; 2]) {
        // Baselines sit on whole pixels, so rows of text are equally sharp.
        let p = (origin.x + self.position.x * scale, (origin.y + self.position.y * scale).round());
        let (key, x, y) =
            CacheKey::new(self.font, self.index, self.size * scale, p, self.weight, self.flags);
        (GlyphKey(key), [x, y])
    }

    /// Key of the pixels of this glyph on a whole pixel.
    pub fn key(&self, scale: f32) -> GlyphKey {
        let size = self.size * scale;
        GlyphKey(CacheKey::new(self.font, self.index, size, (0.0, 0.0), self.weight, self.flags).0)
    }
}

/// Pixels of a glyph.
#[derive(Clone, Debug, PartialEq)]
pub struct GlyphImage {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Offset from the glyph position to the left edge, in pixels.
    pub left: i32,
    /// Offset from the baseline up to the top edge, in pixels.
    pub top: i32,
    /// Whether the glyph brings its own colors, such as an emoji.
    pub colored: bool,
    /// Coverage with 1 byte per pixel, or RGBA with 4 when `colored`.
    pub data: Vec<u8>,
}

/// Characters that share a glyph. The bytes count from the start of the line, so lines that move
/// keep their clusters.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Cluster {
    start: u32,
    end: u32,
    x: f32,
    width: f32,
    rtl: bool,
}

impl Cluster {
    /// Where a byte in it is. `None` when it has another one.
    fn x_of(&self, index: u32) -> Option<f32> {
        (self.start..self.end).contains(&index).then(|| {
            // Characters that share a glyph divide its width.
            let t = (index - self.start) as f32 / (self.end - self.start) as f32;
            self.x + self.width * if self.rtl { 1.0 - t } else { t }
        })
    }
}

/// One line of a [`TextLayout`].
#[derive(Clone, Debug, PartialEq)]
pub struct TextLine {
    /// Byte where the line starts in the text.
    pub start: usize,
    /// Byte where the line ends, without its line break.
    pub end: usize,
    /// Area of the line, relative to the layout.
    pub rect: Rect,
    /// Which of the glyphs of the layout are on this line.
    pub glyphs: Range<usize>,
    clusters: Arc<[Cluster]>,
}

impl TextLine {
    fn x_of(&self, index: usize) -> f32 {
        let index = index.saturating_sub(self.start) as u32;
        if let Some(x) = self.clusters.iter().find_map(|c| c.x_of(index)) {
            return x;
        }
        match self.clusters.iter().max_by_key(|c| c.end) {
            Some(c) if index >= c.end && !c.rtl => c.x + c.width,
            Some(c) if index >= c.end => c.x,
            _ => 0.0,
        }
    }
}

/// Bytes of the paragraphs that two texts have in common at their start and at their end. Both
/// parts are whole paragraphs, with the line break before and the one after them left intact.
fn same_paragraphs(a: &str, b: &str) -> (usize, usize) {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let head = a.iter().zip(b).take_while(|(a, b)| a == b).count();
    let head = b[..head].iter().rposition(|c| *c == b'\n').map_or(0, |i| i + 1);
    let ends = a[head..].iter().rev().zip(b[head..].iter().rev());
    let tail = ends.take_while(|(a, b)| a == b).count();
    let start = b.len() - tail;
    (head, b[start..].iter().position(|c| *c == b'\n').map_or(0, |i| tail - i - 1))
}

/// Something drawn along with the letters of a [`TextLayout`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Decoration {
    pub area: Rect,
    /// `None` is the color of the text.
    pub color: Option<Color>,
    /// Lies behind the letters instead of over them.
    pub behind: bool,
}

/// Shaped and wrapped text, ready to measure and draw.
#[derive(Clone, Debug, PartialEq)]
pub struct TextLayout {
    /// Size of the whole text in points.
    pub size: Vec2,
    /// Lines from top to bottom. Never empty.
    pub lines: Vec<TextLine>,
    /// Glyphs in drawing order.
    pub glyphs: Vec<Glyph>,
    pub(crate) decorations: Vec<Decoration>,
    text: String,
    /// No line starts or ends before the one above it. The shaper breaks that rule when it takes
    /// the letters of a word from several fonts and the word does not fit into a line.
    ordered: bool,
}

impl TextLayout {
    fn empty(text: &str) -> Self {
        Self {
            size: Vec2::ZERO,
            lines: Vec::new(),
            glyphs: Vec::new(),
            decorations: Vec::new(),
            text: text.to_owned(),
            ordered: true,
        }
    }

    fn push_line(&mut self, line: TextLine) {
        let after = |l: &TextLine| l.start <= line.start && l.end <= line.end;
        self.ordered &= self.lines.last().is_none_or(after);
        self.lines.push(line);
    }

    /// The lines that end at `from` or later and start before `to`.
    fn lines_between(&self, from: usize, to: usize) -> impl Iterator<Item = &TextLine> {
        // Looking at all lines for each of many marks would take the square of the length.
        let all = if self.ordered {
            self.lines.partition_point(|l| l.end < from)
                ..self.lines.partition_point(|l| l.start < to)
        } else {
            0..self.lines.len()
        };
        let lines = self.lines.get(all).unwrap_or_default();
        lines.iter().filter(move |l| l.end >= from && l.start < to)
    }

    /// Adds the backgrounds and lines of marked parts.
    fn decorate(&mut self, parts: &[Span], size: f32) {
        for Span { range, mark } in parts {
            if mark.background.is_none() && !mark.underline && !mark.strike {
                continue;
            }
            let size = size * mark.scale.unwrap_or(1.0);
            let thick = (size * 0.075).max(1.0);
            let mut new = Vec::new();
            for l in self.lines_between(range.start + 1, range.end) {
                let glyphs = &self.glyphs[l.glyphs.clone()];
                let Some(base) = glyphs.first().map(|g| g.position.y) else { continue };
                let (from, to) = (range.start.max(l.start), range.end.min(l.end));
                for r in self.selection(from, to) {
                    let across = |y: f32, h: f32| rect(r.min.x, y, r.width(), h);
                    if let Some(color) = mark.background {
                        let area = across(base - 0.95 * size, 1.25 * size).expand2(vec2(2.5, 0.0));
                        let color = Some(color);
                        new.push(Decoration { area, color, behind: true });
                    }
                    for (on, y) in [(mark.underline, 0.12), (mark.strike, -0.3)] {
                        if on {
                            let area = across(base + y * size, thick);
                            let color = mark.color;
                            new.push(Decoration { area, color, behind: false });
                        }
                    }
                }
            }
            self.decorations.append(&mut new);
        }
    }

    /// Adds a line as it comes from the shaper. Its paragraph starts at `base`.
    fn add_run(&mut self, run: &LayoutRun<'_>, base: usize, parts: &[Span]) {
        let mut clusters: Vec<Cluster> = Vec::with_capacity(run.glyphs.len());
        let first = self.glyphs.len();
        self.glyphs.reserve(run.glyphs.len());
        for g in run.glyphs {
            self.glyphs.push(Glyph {
                position: vec2(
                    g.x + g.font_size * g.x_offset,
                    run.line_y + g.y - g.font_size * g.y_offset,
                ),
                size: g.font_size,
                color: parts.get(g.metadata).and_then(|p| p.mark.color),
                font: g.font_id,
                index: g.glyph_id,
                weight: g.font_weight,
                flags: g.cache_key_flags,
            });
            let (start, end) = (g.start as u32, g.end as u32);
            match clusters.last_mut() {
                // Marks above and below a letter belong to the same cluster.
                Some(c) if c.start == start && c.end == end => {
                    let right = (c.x + c.width).max(g.x + g.w);
                    c.x = c.x.min(g.x);
                    c.width = right - c.x;
                }
                _ if end > start => {
                    clusters.push(Cluster { start, end, x: g.x, width: g.w, rtl: g.level.is_rtl() })
                }
                _ => {}
            }
        }
        let start = clusters.iter().map(|c| c.start).min().unwrap_or(0);
        let end = clusters.iter().map(|c| c.end).max().unwrap_or(0);
        for c in &mut clusters {
            (c.start, c.end) = (c.start - start, c.end - start);
        }
        self.size = self.size.max(vec2(run.line_w, run.line_top + run.line_height));
        if self.lines.is_empty() {
            // Most texts have one line, and a list makes room for four on its own.
            self.lines.reserve_exact(1);
        }
        self.push_line(TextLine {
            start: base + start as usize,
            end: base + end as usize,
            rect: rect(0.0, run.line_top, run.line_w, run.line_height),
            glyphs: first..self.glyphs.len(),
            clusters: clusters.into(),
        });
    }

    /// Adds lines of another layout below the ones that are there. `moved` tells where a byte of
    /// its text is in this one.
    fn add_lines(&mut self, from: &Self, lines: Range<usize>, moved: impl Fn(usize) -> usize) {
        for l in &from.lines[lines] {
            let top = self.lines.last().map_or(0.0, |l| l.rect.max.y);
            let down = top - l.rect.min.y;
            let first = self.glyphs.len();
            self.glyphs.extend_from_slice(&from.glyphs[l.glyphs.clone()]);
            if down != 0.0 {
                self.glyphs[first..].iter_mut().for_each(|g| g.position.y += down);
            }
            let area = rect(0.0, top, l.rect.width(), l.rect.height());
            self.size = self.size.max(area.max);
            self.push_line(TextLine {
                start: moved(l.start),
                end: moved(l.end),
                rect: area,
                glyphs: first..self.glyphs.len(),
                clusters: l.clusters.clone(),
            });
        }
    }

    /// About how many bytes it takes in memory.
    fn bytes(&self) -> usize {
        // Most glyphs have a cluster of their own.
        let glyph = size_of::<Glyph>() + size_of::<Cluster>();
        self.text.len() + self.glyphs.len() * glyph + self.lines.len() * size_of::<TextLine>() + 256
    }

    /// The text that was laid out.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Which line shows the caret at a byte of the text.
    pub fn line_of(&self, index: usize) -> usize {
        self.lines.iter().rposition(|l| l.start <= index).unwrap_or(0)
    }

    /// Where the caret at a byte of the text stands. The rectangle has no width.
    pub fn caret(&self, index: usize) -> Rect {
        let line = &self.lines[self.line_of(index)];
        rect(line.x_of(index.min(line.end)), line.rect.min.y, 0.0, line.rect.height())
    }

    /// The byte of the caret position closest to a point.
    pub fn index_at(&self, p: Vec2) -> usize {
        let last = self.lines.len() - 1;
        let row = self.lines.iter().position(|l| p.y < l.rect.max.y).unwrap_or(last);
        self.index_in_line(row, p.x)
    }

    /// The byte of the caret position in a line closest to `x`.
    pub fn index_in_line(&self, row: usize, x: f32) -> usize {
        use unicode_segmentation::UnicodeSegmentation;
        let line = &self.lines[row.min(self.lines.len() - 1)];
        let part = &self.text[line.start..line.end];
        // In the order of the text both go hand in hand. Looking for each stop anew would take
        // the square of the length, which a long line without an end makes noticeable.
        let mut clusters = line.clusters.to_vec();
        clusters.sort_by_key(|c| c.start);
        let mut clusters = clusters.iter().peekable();
        let mut best = (line.start, f32::INFINITY);
        let stops = part.grapheme_indices(true).map(|(i, _)| i).chain([part.len()]);
        for i in stops {
            while clusters.next_if(|c| c.end as usize <= i).is_some() {}
            let there = clusters.peek().and_then(|c| c.x_of(i as u32));
            let d = (there.unwrap_or_else(|| line.x_of(line.start + i)) - x).abs();
            if d < best.1 {
                best = (line.start + i, d);
            }
        }
        best.0
    }

    /// Areas covered by the text between two bytes.
    pub fn selection(&self, from: usize, to: usize) -> Vec<Rect> {
        let (from, to) = (from.min(to), from.max(to));
        let mut areas: Vec<Rect> = Vec::new();
        for line in self.lines_between(from, to) {
            let first = areas.len();
            for c in &*line.clusters {
                let (start, end) = (line.start + c.start as usize, line.start + c.end as usize);
                let (s, e) = (start.max(from), end.min(to));
                if s >= e {
                    continue;
                }
                let len = (end - start) as f32;
                let (a, b) = ((s - start) as f32 / len, (e - start) as f32 / len);
                let (a, b) = if c.rtl { (1.0 - b, 1.0 - a) } else { (a, b) };
                let r =
                    rect(c.x + c.width * a, line.rect.min.y, c.width * (b - a), line.rect.height());
                match areas[first..].last_mut() {
                    Some(l) if (l.max.x - r.min.x).abs() < 0.01 => l.max.x = r.max.x,
                    Some(l) if (l.min.x - r.max.x).abs() < 0.01 => l.min.x = r.min.x,
                    _ => areas.push(r),
                }
            }
            // A selected line break shows as a narrow block.
            if from <= line.end && to > line.end && areas.len() == first {
                areas.push(rect(line.x_of(line.end), line.rect.min.y, 4.0, line.rect.height()));
            }
        }
        areas
    }
}

/// A layout of several lines that was made lately. When its text is edited, the new layout takes
/// over all paragraphs that stayed the same.
struct Long {
    layout: Weak<TextLayout>,
    style: TextStyle,
    width: Option<f32>,
}

/// What a layout was made with, besides its text and marks.
#[derive(Clone, Copy, PartialEq, Eq)]
struct LayoutLook {
    size: u32,
    weight: Weight,
    monospace: bool,
    line_height: u32,
    max_lines: usize,
    width: Option<u32>,
}

impl LayoutLook {
    fn new(style: &TextStyle, width: Option<f32>) -> Self {
        Self {
            size: style.size.to_bits(),
            weight: style.weight,
            monospace: style.monospace,
            line_height: style.line_height.to_bits(),
            max_lines: style.max_lines,
            width: width.map(f32::to_bits),
        }
    }

    /// Where such a layout is in the cache.
    fn key(&self, text: &str, parts: &[Span]) -> u64 {
        let pair = |a: u32, b: u32| u64::from(a) << 32 | u64::from(b);
        let mut h = IdHasher::default();
        h.write_u64(pair(self.size, self.line_height));
        h.write_u64(pair(self.weight.number().into(), self.monospace.into()));
        h.write_u64(self.max_lines as u64);
        h.write_u64(self.width.map_or(u64::MAX, u64::from));
        h.write_u64(text.len() as u64);
        h.write(text.as_bytes());
        for p in parts {
            h.write_u64(p.range.end as u64);
            p.mark.bits().iter().for_each(|b| h.write_u64((*b).into()));
        }
        h.finish()
    }
}

struct Cached {
    layout: Arc<TextLayout>,
    look: LayoutLook,
    marks: Vec<(usize, [u32; 11])>,
    used: u64,
    time: f64,
}

impl Cached {
    /// Whether it was made of this. Another text may have the same hash.
    fn is_of(&self, text: &str, parts: &[Span], look: LayoutLook) -> bool {
        self.look == look
            && self.layout.text == text
            && self.marks.len() == parts.len()
            && self.marks.iter().zip(parts).all(|(m, p)| *m == (p.range.end, p.mark.bits()))
    }
}

/// The weight that is closest to the wanted one. Of two, text gets the lighter one, and what stands
/// out gets the bolder one.
fn near_weight(there: &Option<Vec<(f32, f32)>>, wanted: Weight) -> fontdb::Weight {
    nearest(there.as_deref().unwrap_or_default(), f32::from(wanted.number()))
}

fn nearest(there: &[(f32, f32)], w: f32) -> fontdb::Weight {
    let closest = there.iter().map(|(low, high)| w.clamp(*low, *high)).min_by(|a, b| {
        let bolder = if w > 500.0 { b.total_cmp(a) } else { a.total_cmp(b) };
        (a - w).abs().total_cmp(&(b - w).abs()).then(bolder)
    });
    fontdb::Weight(closest.unwrap_or(w) as u16)
}

/// The lightest and the boldest weight of a font.
fn weights_of(db: &fontdb::Database, face: &fontdb::FaceInfo) -> (f32, f32) {
    use skrifa::MetadataProvider;
    let variable = db.with_face_data(face.id, |data, index| {
        let font = skrifa::FontRef::from_index(data, index).ok()?;
        let axis = font.axes().get_by_tag(skrifa::Tag::new(b"wght"))?;
        Some((axis.min_value(), axis.max_value()))
    });
    variable.flatten().unwrap_or((f32::from(face.weight.0), f32::from(face.weight.0)))
}

/// Letters of Thai and of Lao, each with the vowel that consists of two parts.
const SPLIT_VOWELS: [(RangeInclusive<char>, char); 2] =
    [('\u{e00}'..='\u{e7f}', '\u{e33}'), ('\u{e80}'..='\u{eff}', '\u{eb3}')];

/// The letters of a script, and the family and its weights that they need.
type Torn = (RangeInclusive<char>, String, Vec<(f32, f32)>);

/// Finds letters that the shaper tore apart, and returns which ones need which font.
///
/// It first tries the main font. When that has no Thai, the letter before such a vowel and the
/// vowel become one. Fonts for macOS leave them apart, so what they have for the letter does not
/// match that, and goes to the end of the word, while an empty box stays in its place.
fn torn_letters(buffer: &Buffer, db: &fontdb::Database) -> Vec<Torn> {
    let glyphs = || buffer.layout_runs().flat_map(|r| r.glyphs.iter().map(move |g| (r.line_i, g)));
    let torn = |(letters, vowel): &(RangeInclusive<char>, char)| {
        let face = buffer.layout_runs().find_map(|run| {
            let boxes = run.glyphs.iter().filter(|g| g.glyph_id == 0);
            let mut boxes = boxes.filter(|g| run.text[g.start..g.end].contains(*vowel));
            boxes.find_map(|b| {
                let same = |&(line, g): &(usize, &LayoutGlyph)| {
                    line == run.line_i && g.start == b.start && g.glyph_id != 0
                };
                db.face(glyphs().find(same)?.1.font_id)
            })
        })?;
        let family = face.families.first()?.0.clone();
        let same = |f: &&fontdb::FaceInfo| f.families.iter().any(|(name, _)| *name == family);
        let weights = db.faces().filter(same).map(|f| weights_of(db, f)).collect();
        Some((letters.clone(), family, weights))
    };
    SPLIT_VOWELS.iter().filter_map(torn).collect()
}

/// Finds fonts, shapes text and remembers the result.
pub struct TextEngine {
    /// Only the fonts an interface usually needs. The shaper opens every one of them for each
    /// weight it meets, which takes a quarter of a second with all fonts of a system.
    fonts: FontSystem,
    /// The other fonts of the system, for characters that the usual ones do not have.
    others: fontdb::Database,
    /// Characters that no font has.
    hopeless: HashSet<char>,
    raster: SwashCache,
    /// Memory of the shaper, from one text to the next.
    buffer: Option<Buffer>,
    /// By the hash of what they were made of.
    cache: IdMap<u64, Cached>,
    /// Bytes of all layouts in the cache.
    kept: usize,
    /// Bytes at which layouts that nobody shows are dropped.
    room: usize,
    /// The last one is the newest.
    long: Vec<Long>,
    /// Physical pixels per point.
    pixels: f32,
    family: Option<String>,
    mono_family: Option<String>,
    /// The fonts of the theme, for text and for code, and what they replaced.
    asked: [Option<String>; 2],
    usual: [Option<String>; 2],
    /// The weights that the two families have, once they are known.
    weights: [Option<Vec<(f32, f32)>>; 2],
    frame: u64,
    now: f64,
    retention: (u64, f64),
}

impl Default for TextEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl TextEngine {
    /// Interface fonts to look for, the best first.
    const FAMILIES: &[&str] = if cfg!(target_os = "macos") || cfg!(target_os = "ios") {
        &[".SF NS", "SF Pro Text", "Helvetica Neue"]
    } else if cfg!(target_os = "windows") {
        &["Segoe UI Variable Text", "Segoe UI Variable", "Segoe UI"]
    } else {
        &["Inter", "Cantarell", "Ubuntu", "Roboto", "Noto Sans", "DejaVu Sans"]
    };
    /// Bytes for layouts that nobody shows. This is some thousand short texts, which are enough to
    /// go back and forth. Without a limit, a long table that scrolls fills the memory.
    const ROOM: usize = 8 << 20;
    /// Most long texts that are watched for edits.
    const MOST_LONG: usize = 8;
    const MONO_FAMILIES: &[&str] = &[
        "SF Mono",
        "Menlo",
        "Cascadia Mono",
        "Consolas",
        "JetBrains Mono",
        "Noto Sans Mono",
        "DejaVu Sans Mono",
    ];

    /// Families that the shaper looks for when the main font lacks a character. One that is
    /// missing here is still found, only later.
    const FALLBACKS: &[&str] = &[
        "Segoe UI",
        "Noto Sans",
        "Noto Serif Tibetan",
        "Noto Color Emoji",
        "DejaVu Sans",
        "FreeSans",
        "FreeMono",
        "Apple Color Emoji",
        "Arial Unicode MS",
        "Geneva",
        "Leelawadee UI",
        "Nirmala UI",
        "Microsoft YaHei UI",
        "Microsoft JhengHei UI",
        "Microsoft Himalaya",
        "Microsoft Yi Baiti",
        "MingLiU_HKSCS",
        "Yu Gothic",
        "Malgun Gothic",
        "Ebrima",
        "Gadugi",
        "Javanese Text",
        "Mongolian Baiti",
        "Myanmar Text",
        "MV Boli",
        "PingFang",
        "Hiragino Sans",
        "Apple SD Gothic Neo",
        "Geeza Pro",
        "Ayuthaya",
        "Euphemia UCAS",
        "InaiMathi",
        "Kailasa",
        "Kefa",
        "Open Sans",
    ];

    /// An engine with the fonts of the system. It looks through all of them, so windows do this
    /// on another thread.
    pub fn new() -> Self {
        let (locale, system) = FontSystem::new().into_locale_and_db();
        // Names such as "Noto Sans Thai" and "PingFang SC" begin with their family.
        let usual = |f: &fontdb::FaceInfo| {
            f.families.iter().any(|(name, _)| {
                Self::FAMILIES.contains(&name.as_str())
                    || Self::MONO_FAMILIES.contains(&name.as_str())
                    || Self::FALLBACKS.iter().any(|n| name.starts_with(n))
            })
        };
        let (mut near, mut others) = (fontdb::Database::new(), fontdb::Database::new());
        for face in system.faces() {
            let db = if usual(face) { &mut near } else { &mut others };
            db.push_face_info(face.clone());
        }
        if near.is_empty() {
            std::mem::swap(&mut near, &mut others);
        }
        // The same defaults as the shaper has on its own.
        near.set_monospace_family("Noto Sans Mono");
        near.set_sans_serif_family("Open Sans");
        near.set_serif_family("DejaVu Serif");
        let mut engine = Self::with_fonts(FontSystem::new_with_locale_and_db(locale, near));
        engine.others = others;
        engine
    }

    /// Another engine with the same fonts, for another window. The files are not read again.
    pub fn same_fonts(&self) -> Self {
        let (locale, db) = (self.fonts.locale().to_owned(), self.fonts.db().clone());
        let mut new = Self::with_fonts(FontSystem::new_with_locale_and_db(locale, db));
        new.others = self.others.clone();
        new.hopeless.clone_from(&self.hopeless);
        (new.family, new.mono_family) = (self.family.clone(), self.mono_family.clone());
        (new.asked, new.usual) = (self.asked.clone(), self.usual.clone());
        new.retention = self.retention;
        new
    }

    /// Moves fonts from the rest of the system to the ones in use.
    fn bring_in(&mut self, wanted: impl Fn(&fontdb::FaceInfo) -> bool) -> bool {
        let found: Vec<_> = self.others.faces().filter(|f| wanted(f)).cloned().collect();
        for face in &found {
            self.others.remove_face(face.id);
            self.fonts.db_mut().push_face_info(face.clone());
        }
        !found.is_empty()
    }

    /// Looks for fonts with characters that were missing. Returns whether there is a new one.
    fn find_missing(&mut self, text: &str) -> bool {
        use skrifa::MetadataProvider;
        let visible = |c: &char| !c.is_control() && !c.is_whitespace();
        let mut missing: HashSet<char> =
            text.chars().filter(|c| visible(c) && !self.hopeless.contains(c)).collect();
        let covers = |db: &fontdb::Database, id, missing: &mut HashSet<char>| {
            let found = db.with_face_data(id, |data, index| {
                let Ok(font) = skrifa::FontRef::from_index(data, index) else { return false };
                let map = font.charmap();
                let before = missing.len();
                missing.retain(|c| map.map(*c).is_none());
                missing.len() < before
            });
            found == Some(true)
        };
        for id in self.fonts.db().faces().map(|f| f.id).collect::<Vec<_>>() {
            if missing.is_empty() {
                return false;
            }
            covers(self.fonts.db(), id, &mut missing);
        }
        let mut families = HashSet::new();
        for f in self.others.faces() {
            if missing.is_empty() {
                break;
            }
            if covers(&self.others, f.id, &mut missing) {
                families.extend(f.families.iter().map(|(name, _)| name.clone()));
            }
        }
        self.hopeless.extend(missing);
        !families.is_empty()
            && self.bring_in(|f| f.families.iter().any(|(name, _)| families.contains(name)))
    }

    /// An engine that only knows the given font files, for the same result on every machine.
    pub fn from_fonts(files: impl IntoIterator<Item = Vec<u8>>) -> Self {
        let files = files.into_iter().map(|f| fontdb::Source::Binary(Arc::new(f)));
        let mut db = fontdb::Database::new();
        files.for_each(|f| {
            db.load_font_source(f);
        });
        Self::with_fonts(FontSystem::new_with_locale_and_db("en-US".into(), db))
    }

    fn with_fonts(fonts: FontSystem) -> Self {
        let mut engine = Self {
            fonts,
            others: fontdb::Database::new(),
            hopeless: HashSet::new(),
            raster: SwashCache::new(),
            buffer: None,
            cache: IdMap::default(),
            kept: 0,
            room: Self::ROOM,
            long: Vec::new(),
            family: None,
            mono_family: None,
            asked: [None, None],
            usual: [None, None],
            weights: [None, None],
            pixels: 1.0,
            frame: 0,
            now: 0.0,
            retention: (240, 30.0),
        };
        engine.family = engine.first_installed(Self::FAMILIES);
        engine.mono_family = engine.first_installed(Self::MONO_FAMILIES);
        engine
    }

    fn first_installed(&self, names: &[&str]) -> Option<String> {
        let has =
            |name: &str| self.fonts.db().faces().any(|f| f.families.iter().any(|(n, _)| n == name));
        names.iter().find(|n| has(n)).map(|n| n.to_string())
    }

    /// Adds a font file and returns the names of its families.
    pub fn add_font(&mut self, file: Vec<u8>) -> Vec<String> {
        let db = self.fonts.db_mut();
        let ids = db.load_font_source(fontdb::Source::Binary(Arc::new(file)));
        let mut names: Vec<String> = ids
            .iter()
            .filter_map(|id| db.face(*id))
            .flat_map(|f| f.families.iter().map(|(n, _)| n.clone()))
            .collect();
        names.sort();
        names.dedup();
        self.forget_layouts();
        names
    }

    /// Family used for text, or `None` for the default of the font database.
    pub fn family(&self) -> Option<&str> {
        self.family.as_deref()
    }

    /// Switches to another font family.
    pub fn set_family(&mut self, name: impl Into<String>) {
        let name = name.into();
        self.bring_in(|f| f.families.iter().any(|(n, _)| *n == name));
        self.family = Some(name);
        self.forget_layouts();
    }

    /// Uses the fonts of the theme, for text and for code, or the usual ones again.
    pub(crate) fn follow(&mut self, wanted: [Option<&str>; 2]) {
        for (i, name) in wanted.into_iter().enumerate() {
            if self.asked[i].as_deref() == name {
                continue;
            }
            if let Some(name) = name {
                let is = |f: &fontdb::FaceInfo| f.families.iter().any(|(n, _)| n == name);
                self.bring_in(is);
                // Its file may still come.
                if !self.fonts.db().faces().any(is) {
                    continue;
                }
            }
            let family = if i == 0 { &mut self.family } else { &mut self.mono_family };
            if self.asked[i].is_none() {
                self.usual[i].clone_from(family);
            }
            *family = name.map_or_else(|| self.usual[i].take(), |n| Some(n.to_owned()));
            self.asked[i] = name.map(str::to_owned);
            self.forget_layouts();
        }
    }

    /// Keeps unused layouts for this many frames and seconds, whichever is longer. When they need
    /// much memory, the oldest go earlier.
    pub fn set_retention(&mut self, frames: u64, seconds: f64) {
        self.retention = (frames, seconds);
    }

    /// Starts a frame at `now` seconds and drops layouts that were not used for long. Lines
    /// are a whole number of physical pixels high, so `pixels_per_point` is needed too.
    pub fn begin_frame(&mut self, now: f64, pixels_per_point: f32) {
        if self.pixels != pixels_per_point && pixels_per_point > 0.0 {
            self.pixels = pixels_per_point;
            self.forget_layouts();
        }
        self.frame += 1;
        self.now = now;
        if self.frame.is_multiple_of(64) {
            let (frame, (frames, seconds)) = (self.frame, self.retention);
            self.keep(|c| frame - c.used <= frames || now - c.time <= seconds);
        }
        if self.kept > self.room {
            self.drop_oldest();
        }
    }

    fn keep(&mut self, wanted: impl Fn(&Cached) -> bool) {
        self.cache.retain(|_, c| wanted(c));
        self.kept = self.cache.values().map(|c| c.layout.bytes()).sum();
    }

    /// Drops layouts until those that nobody shows need half of their room.
    fn drop_oldest(&mut self) {
        // What the last frame has shown stays, however much it is.
        let last = self.frame - 1;
        let unused = self.cache.values().filter(|c| c.used < last);
        let mut unused: Vec<_> = unused.map(|c| (c.used, c.layout.bytes())).collect();
        unused.sort_unstable_by(|a, b| b.cmp(a));
        let mut left = Self::ROOM / 2;
        let too_much = unused.iter().find(|(_, bytes)| {
            let fits = *bytes <= left;
            left = left.saturating_sub(*bytes);
            !fits
        });
        if let Some(&(oldest, _)) = too_much {
            self.keep(|c| c.used > oldest);
        }
        let shown = self.cache.values().filter(|c| c.used >= last);
        self.room = shown.map(|c| c.layout.bytes()).sum::<usize>() + Self::ROOM;
    }

    fn forget_layouts(&mut self) {
        self.weights = [None, None];
        self.cache.clear();
        self.long.clear();
        (self.kept, self.room) = (0, Self::ROOM);
    }

    /// Number of remembered layouts.
    pub fn cached_layouts(&self) -> usize {
        self.cache.len()
    }

    /// Lays out text, wrapped at `width` points when given.
    pub fn layout(&mut self, text: &str, style: &TextStyle, width: Option<f32>) -> Arc<TextLayout> {
        self.layout_marked(text, &[], style, width)
    }

    /// Like [`TextEngine::layout`], for a text of which some parts look different. Where spans
    /// overlap, all of them count, and the later one wins.
    pub fn layout_marked(
        &mut self,
        text: &str,
        spans: &[Span],
        style: &TextStyle,
        width: Option<f32>,
    ) -> Arc<TextLayout> {
        let width = width.filter(|w| w.is_finite()).map(|w| w.max(1.0));
        let parts = mark::parts(text, spans);
        let look = LayoutLook::new(style, width);
        let key = look.key(text, &parts);
        if let Some(c) = self.cache.get_mut(&key).filter(|c| c.is_of(text, &parts, look)) {
            (c.used, c.time) = (self.frame, self.now);
            return c.layout.clone();
        }
        let plain = parts.is_empty();
        let edited = if plain { self.shape_edited(text, style, width) } else { None };
        let mut layout = edited.unwrap_or_else(|| self.shape(text, &parts, style, width));
        // Glyph 0 stands for a character that the font does not have.
        if layout.glyphs.iter().any(|g| g.index == 0) && self.find_missing(text) {
            layout = self.shape(text, &parts, style, width);
        }
        let layout = Arc::new(layout);
        if plain && Self::can_be_edited(text, style) {
            if self.long.len() == Self::MOST_LONG {
                self.long.remove(0);
            }
            self.long.push(Long { layout: Arc::downgrade(&layout), style: *style, width });
        }
        self.kept += layout.bytes();
        let marks = parts.iter().map(|p| (p.range.end, p.mark.bits())).collect();
        let (used, time) = (self.frame, self.now);
        let cached = Cached { layout: layout.clone(), look, marks, used, time };
        if let Some(old) = self.cache.insert(key, cached) {
            self.kept = self.kept.saturating_sub(old.layout.bytes());
        }
        layout
    }

    /// Whether a text is long enough to look for an earlier state of it, and only has line
    /// breaks that are one byte long.
    fn can_be_edited(text: &str, style: &TextStyle) -> bool {
        style.max_lines == 0 && text.len() >= 256 && text.contains('\n') && !text.contains('\r')
    }

    /// Lays out a text that differs little from one that was laid out before. Only paragraphs
    /// that changed are shaped. The old layout is forgotten unless it is still shown, because
    /// typing would leave one behind with every key.
    fn shape_edited(
        &mut self,
        text: &str,
        style: &TextStyle,
        width: Option<f32>,
    ) -> Option<TextLayout> {
        if !Self::can_be_edited(text, style) {
            return None;
        }
        self.long.retain(|l| l.layout.strong_count() > 0);
        let (at, old, (head, tail)) = self.long.iter().enumerate().rev().find_map(|(i, l)| {
            let old = l.layout.upgrade().filter(|_| l.style == *style && l.width == width)?;
            let same = same_paragraphs(&old.text, text);
            (2 * (same.0 + same.1) >= text.len().max(old.text.len())).then_some((i, old, same))
        })?;
        let end = text.len() - tail;
        // With something after it, the last line break does not open another line.
        let middle = &text[head..if tail > 0 { end - 1 } else { end }];
        let middle = self.shape(middle, &[], style, width);

        let mut out = TextLayout::empty(text);
        out.lines.reserve(old.lines.len() + middle.lines.len());
        out.glyphs.reserve(old.glyphs.len() + middle.glyphs.len());
        let old_end = old.text.len() - tail;
        let first = old.lines.partition_point(|l| l.start < head);
        out.add_lines(&old, 0..first, |i| i);
        out.add_lines(&middle, 0..middle.lines.len(), |i| i + head);
        if tail > 0 {
            let last = old.lines.partition_point(|l| l.start < old_end);
            out.add_lines(&old, last..old.lines.len(), |i| i - old_end + end);
        }

        let key = LayoutLook::new(style, width).key(&old.text, &[]);
        let unused = |c: &Cached| Arc::ptr_eq(&c.layout, &old) && c.used != self.frame;
        if self.cache.get(&key).is_some_and(unused) {
            self.cache.remove(&key);
            self.kept = self.kept.saturating_sub(old.bytes());
            self.long.remove(at);
        }
        Some(out)
    }

    fn shape(
        &mut self,
        text: &str,
        parts: &[Span],
        style: &TextStyle,
        width: Option<f32>,
    ) -> TextLayout {
        if style.max_lines < 2 {
            return self.shape_lines(text, parts, style, width);
        }
        // The shaper starts the last line that it may use with the space at which the text wraps.
        // So it only shortens that line, and does not see what comes before it.
        let all = self.shape_lines(text, parts, &style.max_lines(0), width);
        // A line break at the end does not open another line, as with a limit of one.
        let ends_open = text.ends_with('\n') && all.lines.len() > 1;
        let lines = all.lines.len() - usize::from(ends_open);
        if lines <= style.max_lines && !ends_open {
            return all;
        }
        let whole = lines.min(style.max_lines) - usize::from(lines > style.max_lines);
        let mut out = TextLayout::empty(text);
        out.add_lines(&all, 0..whole, |i| i);
        if lines > whole {
            let start = all.lines[whole].start;
            let rest = parts.iter().filter(|p| p.range.end > start);
            let rest: Vec<Span> = rest
                .map(|p| Span {
                    range: p.range.start.max(start) - start..p.range.end - start,
                    ..p.clone()
                })
                .collect();
            let last = self.shape_lines(&text[start..], &rest, &style.max_lines(1), width);
            out.add_lines(&last, 0..last.lines.len().min(1), |i| i + start);
        }
        let size = if style.size.is_finite() { style.size.clamp(0.5, 2000.0) } else { 14.0 };
        out.decorate(parts, size);
        out
    }

    fn shape_lines(
        &mut self,
        text: &str,
        parts: &[Span],
        style: &TextStyle,
        width: Option<f32>,
    ) -> TextLayout {
        // The shaper does not accept a size of zero.
        let size = if style.size.is_finite() { style.size.clamp(0.5, 2000.0) } else { 14.0 };
        let metrics = self.metrics(size, style);
        let row = metrics.line_height;
        let buffer = self.shape_buffer(text, parts, style, width, metrics);
        let mut out = TextLayout::empty(text);
        // Where each paragraph starts in the text.
        let starts: Vec<usize> = buffer
            .lines
            .iter()
            .scan(0, |at, line| {
                let start = *at;
                *at += line.text().len() + line.ending().as_str().len();
                Some(start)
            })
            .collect();
        for run in buffer.layout_runs() {
            out.add_run(&run, starts[run.line_i], parts);
        }
        // Long texts are rare, and would keep much memory.
        self.buffer = (text.len() < 1024).then_some(buffer);
        // Text that is empty or ends in a line break still has a line for the caret.
        let ends_open =
            text.ends_with('\n') && out.lines.last().is_none_or(|l| l.start < text.len());
        if out.lines.is_empty() || (ends_open && style.max_lines == 0) {
            let y = out.size.y;
            let end = text.len();
            let area = rect(0.0, y, 0.0, row);
            let glyphs = out.glyphs.len()..out.glyphs.len();
            out.push_line(TextLine {
                start: end,
                end,
                rect: area,
                glyphs,
                clusters: Arc::default(),
            });
            out.size.y = y + row;
        }
        out.decorate(parts, size);
        out
    }

    /// Size and height of a line, which is a whole number of physical pixels.
    fn metrics(&self, size: f32, style: &TextStyle) -> Metrics {
        let row = (size * style.line_height * self.pixels).round().max(1.0) / self.pixels;
        Metrics::new(size, row)
    }

    /// Finds out which weights the fonts have, so that a weight they do not have is not taken from
    /// another font.
    fn find_weights(&mut self) {
        let db = self.fonts.db();
        for (weights, family) in self.weights.iter_mut().zip([&self.family, &self.mono_family]) {
            if weights.is_some() {
                continue;
            }
            let is =
                |f: &&fontdb::FaceInfo| f.families.iter().any(|(n, _)| Some(n) == family.as_ref());
            *weights = Some(db.faces().filter(is).map(|f| weights_of(db, f)).collect());
        }
    }

    /// Finds the glyphs of a text and breaks it into lines.
    fn shape_buffer(
        &mut self,
        text: &str,
        parts: &[Span],
        style: &TextStyle,
        width: Option<f32>,
        metrics: Metrics,
    ) -> Buffer {
        self.find_weights();
        let family = |monospace: bool| match (monospace, &self.family, &self.mono_family) {
            (true, _, Some(name)) | (false, Some(name), _) => Family::Name(name),
            (true, ..) => Family::Monospace,
            (false, ..) => Family::SansSerif,
        };
        let weight =
            |w: Weight, monospace: bool| near_weight(&self.weights[usize::from(monospace)], w);
        let usual = weight(style.weight, style.monospace);
        let attrs = Attrs::new().family(family(style.monospace)).weight(usual);
        let marked = parts.iter().enumerate().map(|(i, p)| {
            let m = &p.mark;
            let monospace = style.monospace || m.monospace;
            let mut a = Attrs::new()
                .family(family(monospace))
                .weight(weight(m.weight.unwrap_or(style.weight), monospace))
                .metadata(i);
            if m.italic {
                a = a.style(Style::Italic);
            }
            if let Some(k) = m.scale.filter(|k| k.is_finite()) {
                let size = (metrics.font_size * k).clamp(0.5, 2000.0);
                a = a.metrics(self.metrics(size, style));
            }
            (p.range.clone(), a)
        });
        let marked: Vec<_> = marked.collect();
        let mut buffer = self.buffer.take().unwrap_or_else(|| Buffer::new_empty(metrics));
        buffer.set_metrics(metrics);
        buffer.set_wrap(if width.is_some() { Wrap::WordOrGlyph } else { Wrap::None });
        buffer.set_ellipsize(match style.max_lines {
            0 => Ellipsize::None,
            n => Ellipsize::End(EllipsizeHeightLimit::Lines(n)),
        });
        buffer.set_size(width, None);
        if marked.is_empty() {
            buffer.set_text(text, &attrs, Shaping::Advanced, None);
        } else {
            let marked = marked.iter().map(|(range, a)| (&text[range.clone()], a.clone()));
            buffer.set_rich_text(marked, &attrs, Shaping::Advanced, None);
        }
        buffer.shape_until_scroll(&mut self.fonts, false);
        if !SPLIT_VOWELS.iter().any(|(_, vowel)| text.contains(*vowel)) {
            return buffer;
        }
        let torn = torn_letters(&buffer, self.fonts.db());
        if !torn.is_empty() {
            // Asked for their font by its name, they come out as one piece.
            let all = if marked.is_empty() { vec![(0..text.len(), attrs.clone())] } else { marked };
            let font_of = |c: char| torn.iter().position(|(letters, ..)| letters.contains(&c));
            let mut split: Vec<(&str, Attrs<'_>)> = Vec::new();
            for (range, attrs) in &all {
                let mut rest = &text[range.clone()];
                while let Some(first) = rest.chars().next() {
                    let font = font_of(first);
                    let end = rest.find(|c| font_of(c) != font).unwrap_or(rest.len());
                    let mut a = attrs.clone();
                    if let Some((_, family, weights)) = font.map(|i| &torn[i]) {
                        let weight = nearest(weights, f32::from(a.weight.0));
                        a = a.family(Family::Name(family)).weight(weight);
                    }
                    split.push((&rest[..end], a));
                    rest = &rest[end..];
                }
            }
            buffer.set_rich_text(split, &attrs, Shaping::Advanced, None);
            buffer.shape_until_scroll(&mut self.fonts, false);
        }
        buffer
    }

    /// Draws one glyph into pixels. `None` for glyphs without any, such as a space.
    pub fn rasterize(&mut self, key: GlyphKey) -> Option<GlyphImage> {
        let image = self.raster.get_image_uncached(&mut self.fonts, key.0)?;
        let (width, height) = (image.placement.width, image.placement.height);
        if width == 0 || height == 0 {
            return None;
        }
        let (colored, data) = match image.content {
            SwashContent::Mask => (false, image.data),
            SwashContent::Color => (true, image.data),
            // Coverage per color channel is averaged: glass behind text has no fixed color
            // that sub-pixel rendering could rely on.
            SwashContent::SubpixelMask => {
                let gray = |p: &[u8]| ((p[0] as u16 + p[1] as u16 + p[2] as u16) / 3) as u8;
                (false, image.data.as_chunks::<4>().0.iter().map(|p| gray(p)).collect())
            }
        };
        let (left, top) = (image.placement.left, image.placement.top);
        Some(GlyphImage { width, height, left, top, colored, data })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BODY: TextStyle = TextStyle::new(14.0);

    #[test]
    fn wraps_and_measures() {
        let mut t = TextEngine::new();
        let one = t.layout("The quick brown fox jumps", &BODY, None);
        assert_eq!(one.lines.len(), 1);
        assert!(one.size.x > 100.0 && one.size.x < 250.0, "{:?}", one.size);
        let many = t.layout("The quick brown fox jumps", &BODY, Some(60.0));
        assert!(many.lines.len() >= 3);
        assert!(many.size.x <= 60.5);
        assert!((many.size.y - many.lines.len() as f32 * 18.0).abs() < 0.1);
    }

    #[test]
    fn caret_and_hit_agree() {
        let mut t = TextEngine::new();
        for text in ["Hello world", "one\ntwo\n", "สวัสดีครับ ที่นี่", "a\u{1F468}\u{200D}\u{1F469}b", ""]
        {
            let l = t.layout(text, &BODY, None);
            use unicode_segmentation::UnicodeSegmentation;
            for i in text.grapheme_indices(true).map(|(i, _)| i).chain([text.len()]) {
                let c = l.caret(i);
                assert_eq!(l.index_at(c.center()), i, "{text:?} at {i}");
            }
        }
    }

    #[test]
    fn a_final_line_break_opens_one_line() {
        let mut t = TextEngine::new();
        assert_eq!(t.layout("a", &BODY, None).lines.len(), 1);
        assert_eq!(t.layout("a\n", &BODY, None).lines.len(), 2);
        assert_eq!(t.layout("a\n\n", &BODY, None).lines.len(), 3);
        assert_eq!(t.layout("", &BODY, None).lines.len(), 1);
        assert_eq!(t.layout("a\r\nb", &BODY, None).lines[1].start, 3);
    }

    #[test]
    fn limited_lines_look_like_all_lines() {
        let mut t = TextEngine::new();
        let english = "Google Chrome slows your computer down and it goes on";
        let thai = "Google Chrome ยังเปิดอยู่ อาจกำลังถามเรื่องบันทึกงาน หรือย่อไปอยู่ข้างนาฬิกา";
        let bold = Mark { weight: Some(Weight::Bold), underline: true, ..Mark::default() };
        let marks = [Span { range: 7..english.len(), mark: bold }];
        let texts: [(&str, &[Span]); 4] = [
            (english, &[]),
            (english, &marks),
            (thai, &[]),
            ("one two\nthree four five\nsix", &[]),
        ];
        for (text, marks) in texts {
            for width in (36..400).step_by(4).map(|w| w as f32) {
                let all = t.layout_marked(text, marks, &BODY, Some(width));
                for max in 2..5 {
                    let l = t.layout_marked(text, marks, &BODY.max_lines(max), Some(width));
                    let at = format!("{text:?}, {width} wide, {max} lines");
                    assert_eq!(l.lines.len(), all.lines.len().min(max), "{at}");
                    // All but the last one, which may be shortened.
                    let same = if all.lines.len() <= max { max } else { max - 1 };
                    for (a, b) in all.lines.iter().zip(&l.lines).take(same) {
                        assert_eq!((a.start, a.end, a.rect), (b.start, b.end, b.rect), "{at}");
                        assert_eq!(all.glyphs[a.glyphs.clone()], l.glyphs[b.glyphs.clone()]);
                    }
                    let last = l.lines.last().unwrap();
                    // Only a space at the end of a whole line may stand out.
                    let cut = all.lines.len() > max;
                    assert!(!cut || last.rect.width() <= width + 0.5, "{at}: {:?}", last.rect);
                    assert!(!text[last.start..].starts_with(' '), "{at}: starts with a space");
                    assert_eq!(last.start, all.lines[l.lines.len() - 1].start, "{at}");
                }
            }
        }
        // A line break at the end does not count.
        assert_eq!(t.layout("one\ntwo\n", &BODY.max_lines(2), None).lines.len(), 2);
        assert_eq!(t.layout("one\ntwo\n", &BODY.max_lines(3), None).lines.len(), 2);
        assert_eq!(t.layout("", &BODY.max_lines(3), Some(50.0)).lines.len(), 1);
    }

    #[test]
    fn long_text_ends_in_an_ellipsis() {
        let mut t = TextEngine::new();
        let l = t.layout(&"word ".repeat(50), &BODY.max_lines(1), Some(100.0));
        assert_eq!(l.lines.len(), 1);
        assert!(l.size.x <= 100.5);
    }

    #[test]
    fn selection_covers_the_text() {
        let mut t = TextEngine::new();
        let l = t.layout("Hello world", &BODY, None);
        let all = l.selection(0, 11);
        assert_eq!(all.len(), 1);
        assert!((all[0].width() - l.size.x).abs() < 0.5);
        assert_eq!(l.selection(5, 0), l.selection(0, 5));
        assert!(l.selection(3, 3).is_empty());
    }

    #[test]
    fn edited_text_is_laid_out_like_new_text() {
        let start: String = (0..40)
            .map(|i| match i % 5 {
                0 => "\n".into(),
                1 => format!("สวัสดีครับ {i}\n"),
                2 => format!("مرحبا {i} abc\n"),
                _ => format!("Line {i} with some words that have to wrap somewhere\n"),
            })
            .collect();
        let at = |n: usize| start.match_indices('\n').nth(n).map_or(0, |(i, _)| i + 1);
        let edit = |from: usize, to: usize, with: &str| {
            let mut t = start.clone();
            t.replace_range(from..to, with);
            t
        };
        let texts = [
            edit(0, 0, "x"),
            edit(0, 0, "\n"),
            edit(at(3), at(4), ""),
            edit(at(12) + 4, at(12) + 4, "one\ntwo"),
            edit(at(12), at(12), "\n\n"),
            edit(at(12) - 1, at(12), ""),
            edit(at(10), at(20), "short\n"),
            edit(start.len() - 1, start.len(), ""),
            edit(start.len(), start.len(), "\n"),
            edit(start.len(), start.len(), "the end"),
            edit(start.len(), start.len(), "a\rb"),
            edit(at(7), at(7), "\u{2029}"),
            start.clone(),
        ];
        for width in [None, Some(120.0)] {
            for scale in [1.0, 1.5] {
                let mut t = TextEngine::new();
                t.begin_frame(0.0, scale);
                t.layout(&start, &BODY, width);
                for (i, text) in texts.iter().enumerate() {
                    t.begin_frame(0.0, scale);
                    let edited = t.layout(text, &BODY, width);
                    let new = t.shape(text, &[], &BODY, width);
                    assert_eq!(edited.text, new.text);
                    assert_eq!(edited.lines.len(), new.lines.len(), "edit {i}");
                    let near = |a: Rect, b: Rect| {
                        let d = (a.min - b.min).abs().max((a.max - b.max).abs());
                        d.x < 0.01 && d.y < 0.01
                    };
                    for (a, b) in edited.lines.iter().zip(&new.lines) {
                        assert!(near(a.rect, b.rect), "edit {i}: {:?} {:?}", a.rect, b.rect);
                        assert_eq!((a.start, a.end), (b.start, b.end), "edit {i}");
                        assert_eq!((&a.glyphs, &a.clusters), (&b.glyphs, &b.clusters));
                    }
                    assert!((edited.size - new.size).abs().max(Vec2::ZERO).y < 0.01);
                    assert!((edited.size - new.size).abs().x < 0.01);
                    for (a, b) in edited.glyphs.iter().zip(&new.glyphs) {
                        assert!((a.position - b.position).abs().y < 0.01, "edit {i}");
                        assert_eq!(Glyph { position: b.position, ..*a }, *b, "edit {i}");
                    }
                }
            }
        }
    }

    #[test]
    fn typing_does_not_leave_layouts_behind() {
        let mut t = TextEngine::new();
        let mut text = "A line of a long text.\n".repeat(40);
        for i in 0..50 {
            t.begin_frame(f64::from(i) * 0.02, 1.0);
            text.insert(30, 'x');
            t.layout(&text, &BODY, Some(200.0));
        }
        assert!(t.cached_layouts() <= 2, "{}", t.cached_layouts());
        // Two versions that are shown together both stay.
        let other = text.replacen('x', "y", 1);
        let both = [t.layout(&text, &BODY, Some(200.0)), t.layout(&other, &BODY, Some(200.0))];
        assert!(Arc::ptr_eq(&both[0], &t.layout(&text, &BODY, Some(200.0))));
    }

    /// What a long table leaves behind when it scrolls has a limit, and what is shown has none.
    #[test]
    fn unused_layouts_do_not_fill_the_memory() {
        let mut t = TextEngine::new();
        let shown: Vec<String> = (0..50).map(|i| format!("{i} is shown all the time")).collect();
        let mut before = Vec::new();
        for frame in 0..400 {
            // Little time passes, so nothing is too old.
            t.begin_frame(f64::from(frame) * 0.001, 1.0);
            let all: Vec<_> = shown.iter().map(|s| t.layout(s, &BODY, None)).collect();
            if frame > 0 {
                assert!(all.iter().zip(&before).all(|(a, b)| Arc::ptr_eq(a, b)), "frame {frame}");
            }
            before = all;
            for i in 0..100 {
                t.layout(&format!("Row {} of a very long table", frame * 100 + i), &BODY, None);
            }
            let bytes: usize = t.cache.values().map(|c| c.layout.bytes()).sum();
            assert_eq!(bytes, t.kept);
            assert!(bytes < 2 * TextEngine::ROOM, "{bytes} bytes in frame {frame}");
        }
        // The newest are still there.
        let count = t.cached_layouts();
        assert!((1000..39_000).contains(&count), "{count}");
        t.layout(&format!("Row {} of a very long table", 399 * 100), &BODY, None);
        assert_eq!(t.cached_layouts(), count);
        // More than the room for unused ones, all shown together, stays.
        let many: Vec<String> =
            (0..60).map(|i| format!("{i} {}", "long text ".repeat(300))).collect();
        for frame in 400..404 {
            t.begin_frame(f64::from(frame) * 0.001, 1.0);
            let all: Vec<_> = many.iter().map(|s| t.layout(s, &BODY, None)).collect();
            if frame > 400 {
                assert!(all.iter().zip(&before).all(|(a, b)| Arc::ptr_eq(a, b)));
            }
            before = all;
        }
        assert!(t.kept > TextEngine::ROOM);
    }

    /// Two texts at the same place in the cache are not taken for each other.
    #[test]
    fn a_layout_is_not_taken_for_another() {
        let mut t = TextEngine::new();
        t.layout("one", &BODY, None);
        let one = t.cache.drain().next().unwrap().1;
        let key = LayoutLook::new(&BODY, None).key("another", &[]);
        t.cache.insert(key, one);
        assert_eq!(t.layout("another", &BODY, None).text(), "another");
        let bytes = t.layout("another", &BODY, None).bytes();
        assert_eq!(t.kept, bytes);
    }

    #[test]
    fn layouts_are_kept_while_used_and_dropped_later() {
        let mut t = TextEngine::new();
        let a = t.layout("kept", &BODY, None);
        assert!(Arc::ptr_eq(&a, &t.layout("kept", &BODY, None)));
        for i in 0..400 {
            t.begin_frame(i as f64, 1.0);
        }
        assert_eq!(t.cached_layouts(), 0);
    }

    #[test]
    fn glyphs_have_pixels() {
        let mut t = TextEngine::new();
        let l = t.layout("g ", &BODY, None);
        let (key, _) = l.glyphs[0].place(vec2(10.3, 20.0), 2.0);
        let image = t.rasterize(key).unwrap();
        assert_eq!(image.data.len(), (image.width * image.height) as usize);
        assert!(image.data.iter().any(|v| *v > 200));
        let (space, _) = l.glyphs[1].place(Vec2::ZERO, 2.0);
        assert!(t.rasterize(space).is_none());
    }

    #[test]
    fn a_weight_that_a_font_lacks_is_not_taken_from_another_font() {
        let near = |there: &[(f32, f32)], w| near_weight(&Some(there.to_vec()), w).0;
        let two = [(700.0, 700.0), (400.0, 400.0)];
        let found = [Weight::Light, Weight::Medium, Weight::Semibold, Weight::Bold];
        assert_eq!(found.map(|w| near(&two, w)), [400, 400, 700, 700]);
        assert_eq!(near(&[(400.0, 400.0), (800.0, 800.0)], Weight::Semibold), 800);
        assert_eq!(near(&[(300.0, 900.0)], Weight::Semibold), 600);
        assert_eq!(near(&[], Weight::Semibold), 600);

        // Fonts of the system with only one or two weights.
        let mut e = TextEngine::new();
        let mut tried = 0;
        for name in ["Georgia", "Verdana", "DejaVu Serif", "Liberation Serif", "Courier New"] {
            e.follow([Some(name), None]);
            if e.family.as_deref() != Some(name) {
                continue;
            }
            tried += 1;
            for weight in [Weight::Regular, Weight::Medium, Weight::Semibold, Weight::Bold] {
                let layout = e.layout("Words", &TextStyle::new(20.0).weight(weight), None);
                let face = e.fonts.db().face(layout.glyphs[0].font).expect("a face");
                assert!(face.families.iter().any(|(n, _)| n == name), "{name} {weight:?}");
            }
        }
        eprintln!("{tried} fonts tried");
    }

    #[test]
    fn the_theme_can_change_the_font_and_change_it_back() {
        let mut e = TextEngine::new();
        let usual = (e.family.clone(), e.mono_family.clone());
        e.follow([Some("There is no such font"), None]);
        assert_eq!((e.family.clone(), e.mono_family.clone()), usual, "nothing happens without it");
        // Any other font of this system.
        let names = e.others.faces().chain(e.fonts.db().faces());
        let mut names = names.filter_map(|f| f.families.first().map(|(n, _)| n.clone()));
        let other = names.find(|n| Some(n) != usual.0.as_ref());
        drop(names);
        let Some(name) = other else { return };
        e.follow([Some(&name), Some(&name)]);
        assert_eq!((e.family.as_ref(), e.mono_family.as_ref()), (Some(&name), Some(&name)));
        let mut beside = e.same_fonts();
        for e in [&mut e, &mut beside] {
            e.follow([Some(&name), None]);
            assert_eq!((e.family.as_ref(), &e.mono_family), (Some(&name), &usual.1));
            e.follow([None, None]);
            assert_eq!((e.family.clone(), e.mono_family.clone()), usual);
        }
    }

    #[test]
    fn fonts_of_the_system_are_found_when_a_character_is_missing() {
        let mut engine = TextEngine::new();
        let all = engine.fonts.db().len() + engine.others.len();
        // With only the main family left, everything else has to be found again.
        let family = engine.family.clone();
        let far: Vec<_> = engine.fonts.db().faces().cloned().collect();
        for f in far.iter().filter(|f| !f.families.iter().any(|(n, _)| Some(n) == family.as_ref()))
        {
            engine.fonts.db_mut().remove_face(f.id);
            engine.others.push_face_info(f.clone());
        }
        for text in ["สวัสดี", "漢字", "مرحبا", "\u{10FFFD} unknown", "\u{10FFFD}"]
        {
            let near = engine.layout(text, &TextStyle::new(14.0), None);
            let full =
                TextEngine::with_fonts(FontSystem::new()).layout(text, &TextStyle::new(14.0), None);
            let missing = |l: &TextLayout| l.glyphs.iter().filter(|g| g.index == 0).count();
            assert_eq!(missing(&near), missing(&full), "{text}");
        }
        assert_eq!(engine.fonts.db().len() + engine.others.len(), all, "no font is lost");
    }

    #[test]
    fn marked_parts_look_different() {
        let mut t = TextEngine::new();
        let text = "one two three\nfour ห้า six";
        let two = Span::new(4..7, Mark::color(Color::RED).and(Mark::UNDERLINE));
        let last = Span::new(14..text.len(), Mark::scale(2.0).and(Mark::ITALIC));
        let plain = t.layout(text, &BODY, None);
        let l = t.layout_marked(text, &[two.clone(), last.clone()], &BODY, None);
        assert_eq!(l.glyphs.iter().filter(|g| g.color == Some(Color::RED)).count(), 3);
        assert_eq!(l.decorations.len(), 1);
        assert_eq!(l.selection(4, 7), plain.selection(4, 7));
        // The larger line is higher, and the first one is not.
        assert_eq!(l.lines[0].rect, plain.lines[0].rect);
        assert_eq!(l.lines[1].rect.height(), 36.0);
        assert!(l.lines[1].rect.width() > 1.7 * plain.lines[1].rect.width());
        assert_eq!(l.lines[1].start, 14);

        // It is found again, and other colors make another layout.
        assert!(Arc::ptr_eq(&l, &t.layout_marked(text, &[two, last.clone()], &BODY, None)));
        let blue = Span::new(4..7, Mark::color(Color::BLUE).and(Mark::UNDERLINE));
        assert!(!Arc::ptr_eq(&l, &t.layout_marked(text, &[blue, last], &BODY, None)));
        assert!(Arc::ptr_eq(&plain, &t.layout_marked(text, &[], &BODY, None)));
    }

    #[test]
    fn marks_that_wrap_are_decorated_on_every_line() {
        let mut t = TextEngine::new();
        let text = "some words that have to wrap";
        let all = [Span::new(0..text.len(), Mark::STRIKE)];
        let l = t.layout_marked(text, &all, &BODY, Some(70.0));
        assert!(l.lines.len() > 2);
        assert_eq!(l.decorations.len(), l.lines.len());
        for (d, line) in l.decorations.iter().zip(&l.lines) {
            assert!(line.rect.min.y < d.area.min.y && d.area.max.y < line.rect.max.y);
        }
    }

    /// How the work grows from a text to one that is `BY` times as long. It takes the best of some
    /// tries, because other programs run as well. Both take turns, so that a busy moment does not
    /// fall on only one of them.
    fn growth(mut work: impl FnMut(usize)) -> f64 {
        let mut best = [f64::INFINITY; 2];
        for _ in 0..20 {
            for (best, n) in best.iter_mut().zip([1, BY]) {
                let start = std::time::Instant::now();
                work(n);
                *best = best.min(start.elapsed().as_secs_f64());
            }
        }
        best[1] / best[0]
    }
    const BY: usize = 8;

    #[test]
    fn a_click_into_a_long_line_does_not_take_long() {
        let mut t = TextEngine::new();
        let lines = [1, BY].map(|n| t.layout(&"some words ".repeat(300 * n), &BODY, None));
        let much = growth(|n| {
            let l = &lines[usize::from(n == BY)];
            std::hint::black_box(l.index_in_line(0, l.size.x));
        });
        assert!(much < 3.0 * BY as f64, "{BY} times the text took {much:.0} times as long");
    }

    /// The quick ways find the same as looking at everything.
    #[test]
    fn places_in_mixed_text_are_found() {
        let mut t = TextEngine::new();
        let text = "one \u{5d0}\u{5d1}\u{5d2} two\n\n\u{e01}\u{e33}\u{e25}\u{e31}\u{e07} fi e\u{301}\nend\n";
        for width in [None, Some(40.0)] {
            let l = t.layout(text, &BODY, width);
            for (row, line) in l.lines.iter().enumerate() {
                for step in -2..60 {
                    let x = step as f32 * 3.1;
                    let far = |i: usize| (line.x_of(i) - x).abs();
                    let found = l.index_in_line(row, x);
                    let stops = text.char_indices().map(|(i, _)| i).chain([text.len()]);
                    let mut stops = stops.filter(|i| (line.start..=line.end).contains(i));
                    let accent =
                        |i: usize| text[i..].starts_with(['\u{301}', '\u{e31}', '\u{e33}']);
                    assert!(stops.all(|i| accent(i) || far(found) <= far(i)), "{row} {x}");
                }
            }
            all_that_is_selected_shows(&l);
        }
    }

    /// Whatever fonts the system has, a word shows a box only when one of its letters does alone.
    #[test]
    fn thai_and_lao_vowels_are_whole_with_the_fonts_of_the_system() {
        let mut t = TextEngine::new();
        for word in [
            "\u{e01}\u{e33}\u{e25}\u{e31}\u{e07}",
            "\u{e19}\u{e49}\u{e33}",
            "\u{e99}\u{ec9}\u{eb3}",
        ] {
            for weight in [Weight::Regular, Weight::Semibold] {
                let style = TextStyle { weight, ..BODY };
                let mut boxes = |text: &str| {
                    let l = t.layout(text, &style, None);
                    l.glyphs.iter().filter(|g| g.index == 0).count()
                };
                // Marks and the vowel stand on a letter.
                let mut letters = word.chars().filter(|c| c.is_alphabetic());
                if letters.all(|c| boxes(&c.to_string()) == 0) {
                    assert_eq!(boxes(word), 0, "a letter is missing in {word}");
                    assert_eq!(boxes(&format!("abc {word} abc")), 0, "one is missing in {word}");
                } else {
                    println!("no font for {word}");
                }
            }
        }
    }

    /// The fonts of macOS shape Thai in their own way, and the main one has no Thai. These two are
    /// like that, with boxes for letters.
    #[test]
    fn thai_vowels_survive_fonts_of_macos() {
        let latin = include_bytes!("../tests/fonts/latin.ttf").to_vec();
        let thai = include_bytes!("../tests/fonts/thai-apple.ttf").to_vec();
        let mut t = TextEngine::from_fonts([latin, thai]);
        t.set_family("Alovira Test Latin");
        let word = "\u{e01}\u{e33}\u{e25}\u{e31}\u{e07}";
        let water = "\u{e19}\u{e49}\u{e33}";
        for (text, marked) in [
            (word.to_owned(), false),
            (format!("abc {water} {word}\n{word} abc"), false),
            (format!("abc{word}abc"), true),
        ] {
            let marks = [Span::new(0..6, Mark::UNDERLINE)];
            let marks = if marked { &marks[..] } else { &[] };
            for (width, weight) in [(None, Weight::Regular), (Some(40.0), Weight::Semibold)] {
                let style = TextStyle { weight, ..BODY };
                let l = t.layout_marked(&text, marks, &style, width);
                assert!(l.glyphs.iter().all(|g| g.index != 0), "a letter is missing in {text}");
                let letters = l.text.chars().filter(|c| !matches!(c, '\n' | ' ')).count();
                let drawn = l.glyphs.len() - l.text.matches(' ').count();
                assert!(width.is_some() || drawn == letters, "{drawn} for {letters} in {text}");
                assert!(l.ordered, "the letters are not in order in {text}");
                assert_eq!(l.decorations.is_empty(), !marked);
            }
        }
    }

    /// Compares what is selected with a look at every letter of every line.
    fn all_that_is_selected_shows(l: &TextLayout) {
        for from in 0..l.text.len() {
            for to in from + 1..=l.text.len() {
                let rows = l.selection(from, to);
                for line in &l.lines {
                    let shown = rows.iter().any(|r| r.min.y == line.rect.min.y);
                    let at = |i: u32| line.start + i as usize;
                    let letter = line.clusters.iter().any(|c| at(c.start) < to && at(c.end) > from);
                    let ends = from <= line.end && to > line.end;
                    assert_eq!(shown, letter || ends, "{from}..{to} {line:?}");
                }
            }
        }
    }

    /// Where a font has only some letters of a word, the shaper may put one at its end that
    /// belongs to its start. When the word breaks, the lines are not in the order of the text.
    #[test]
    fn lines_out_of_order_are_selected_and_marked() {
        let mut t = TextEngine::new();
        let mut l = TextLayout::clone(&t.layout("ab\ncd\nef\ngh", &BODY, None));
        let (first, last) = (l.lines[0].clone(), l.lines.len() - 1);
        for row in [1, last] {
            // The first letter stands here as well.
            let moved = l.lines[row].start as u32;
            let mut clusters = if row == last { l.lines[row].clusters.to_vec() } else { vec![] };
            clusters.iter_mut().for_each(|c| (c.start, c.end) = (c.start + moved, c.end + moved));
            clusters.push(first.clusters[0]);
            let end = clusters.iter().map(|c| c.end as usize).max().unwrap_or(0);
            let line = &mut l.lines[row];
            (line.start, line.end, line.clusters) = (0, end, clusters.into());
        }
        std::mem::take(&mut l.lines).into_iter().for_each(|line| l.push_line(line));
        all_that_is_selected_shows(&l);
        for from in 0..l.text.len() {
            l.decorations.clear();
            l.decorate(&[Span::new(from..from + 1, Mark::UNDERLINE)], 14.0);
            for line in &l.lines {
                let at = |i: u32| line.start + i as usize;
                let letter = line.clusters.iter().any(|c| at(c.start) <= from && at(c.end) > from);
                let mut lines = l.decorations.iter().map(|d| d.area.min.y);
                let marked = lines.any(|y| y > line.rect.min.y && y < line.rect.max.y);
                assert!(marked || !letter, "{from} {line:?}");
            }
        }
    }

    #[test]
    fn many_marks_do_not_take_long() {
        let mut t = TextEngine::new();
        let texts = [1, BY].map(|n| "some words\n".repeat(200 * n));
        let mut layouts = [0, 1].map(|i| {
            let text = &texts[i];
            let marks = text.match_indices("words");
            let marks: Vec<_> =
                marks.map(|(i, w)| Span::new(i..i + w.len(), Mark::UNDERLINE)).collect();
            (TextLayout::clone(&t.layout(text, &BODY, None)), mark::parts(text, &marks))
        });
        let much = growth(|n| {
            let (layout, parts) = &mut layouts[usize::from(n == BY)];
            layout.decorations.clear();
            layout.decorate(parts, 14.0);
            assert_eq!(layout.decorations.len(), 200 * n);
        });
        assert!(much < 3.0 * BY as f64, "{BY} times the text took {much:.0} times as long");
    }

    #[test]
    fn odd_sizes_do_not_panic() {
        let mut t = TextEngine::new();
        for size in [0.0, -3.0, f32::NAN, 1e9] {
            t.layout("x", &TextStyle::new(size), Some(-1.0));
            t.layout_marked("x", &[Span::new(0..1, Mark::scale(size))], &BODY, None);
        }
    }
}
