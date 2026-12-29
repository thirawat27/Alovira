//! Text that is shaped and wrapped, and where everything in it is.

use std::ops::Range;
use std::sync::Arc;

use cosmic_text::{LayoutRun, LineIter};

use super::{Glyph, Span};
use crate::color::Color;
use crate::geometry::{Rect, Vec2, rect, vec2};

/// Characters that share a glyph. The bytes count from the start of the line, so lines that move
/// keep their clusters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Cluster {
    pub(super) start: u32,
    pub(super) end: u32,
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
    #[doc(hidden)]
    pub glyphs: Range<usize>,
    pub(super) clusters: Arc<[Cluster]>,
}

impl TextLine {
    pub(super) fn x_of(&self, index: usize) -> f32 {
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

/// What a text ends with that opens one more line.
pub(super) const LINE_ENDS: [char; 2] = ['\n', '\r'];

/// Something drawn along with the letters of a [`TextLayout`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Decoration {
    pub area: Rect,
    /// `None` is the color of the text.
    pub color: Option<Color>,
    /// Lies behind the letters instead of over them.
    pub behind: bool,
}

/// What is drawn for a glyph of a line whose letters stand at `line`.
fn glyph_of(g: &cosmic_text::LayoutGlyph, line: f32, color: Option<Color>) -> Glyph {
    Glyph {
        position: vec2(g.x + g.font_size * g.x_offset, line + g.y - g.font_size * g.y_offset),
        size: g.font_size,
        color,
        font: g.font_id,
        index: g.glyph_id,
        weight: g.font_weight,
        flags: g.cache_key_flags,
    }
}

/// Adds a glyph to the letter that it belongs to, or as a new one.
fn add_cluster(clusters: &mut Vec<Cluster>, g: &cosmic_text::LayoutGlyph) {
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

/// Shaped and wrapped text, ready to measure and draw.
#[derive(Clone, Debug, PartialEq)]
pub struct TextLayout {
    /// Size of the whole text in points.
    pub size: Vec2,
    /// Lines from top to bottom. Never empty.
    pub lines: Vec<TextLine>,
    /// Glyphs in drawing order.
    #[doc(hidden)]
    pub glyphs: Vec<Glyph>,
    pub(crate) decorations: Vec<Decoration>,
    pub(super) text: String,
    /// No line starts or ends before the one above it. The shaper breaks that rule when it takes
    /// the letters of a word from several fonts and the word does not fit into a line.
    pub(super) ordered: bool,
}

impl TextLayout {
    pub(super) fn empty(text: &str) -> Self {
        Self {
            size: Vec2::ZERO,
            lines: Vec::new(),
            glyphs: Vec::new(),
            decorations: Vec::new(),
            text: text.to_owned(),
            ordered: true,
        }
    }

    /// The empty lines of a text for which there is no font. The shaper cannot work without any.
    pub(super) fn without_fonts(text: &str, height: f32) -> Self {
        let mut out = Self::empty(text);
        let last = text.is_empty() || text.ends_with(LINE_ENDS);
        let lines = LineIter::new(text).map(|(line, _)| line);
        for Range { start, end } in lines.chain(last.then_some(text.len()..text.len())) {
            out.push_empty_line(start..end, height);
        }
        out
    }

    /// Adds a line without letters below the others.
    pub(super) fn push_empty_line(&mut self, Range { start, end }: Range<usize>, height: f32) {
        let area = rect(0.0, self.size.y, 0.0, height);
        let glyphs = self.glyphs.len()..self.glyphs.len();
        self.push_line(TextLine { start, end, rect: area, glyphs, clusters: Arc::default() });
        self.size.y += height;
    }

    pub(super) fn push_line(&mut self, line: TextLine) {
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
    pub(super) fn decorate(&mut self, parts: &[Span], size: f32) {
        for Span { range, mark } in parts {
            if mark.background.is_none() && !mark.underline && !mark.strike {
                continue;
            }
            let size = mark.letters(size);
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
    pub(super) fn add_run(&mut self, run: &LayoutRun<'_>, base: usize, parts: &[Span]) {
        let mut clusters: Vec<Cluster> = Vec::with_capacity(run.glyphs.len());
        let first = self.glyphs.len();
        self.glyphs.reserve(run.glyphs.len());
        for g in run.glyphs {
            let color = parts.get(g.metadata).and_then(|p| p.mark.color);
            self.glyphs.push(glyph_of(g, run.line_y, color));
            add_cluster(&mut clusters, g);
        }
        let start = clusters.iter().map(|c| c.start).min().unwrap_or(0);
        let end = clusters.iter().map(|c| c.end).max().unwrap_or(0);
        for c in &mut clusters {
            (c.start, c.end) = (c.start - start, c.end - start);
        }
        // Lines that are read from the right end at the right side of their room.
        let first_x = clusters.iter().map(|c| c.x).reduce(f32::min).filter(|_| run.rtl);
        let area = rect(first_x.unwrap_or(0.0), run.line_top, run.line_w, run.line_height);
        self.size = self.size.max(area.max);
        if self.lines.is_empty() {
            // Most texts have one line, and a list makes room for four on its own.
            self.lines.reserve_exact(1);
        }
        self.push_line(TextLine {
            start: base + start as usize,
            end: base + end as usize,
            rect: area,
            glyphs: first..self.glyphs.len(),
            clusters: clusters.into(),
        });
    }

    /// Adds lines of another layout below the ones that are there. `moved` tells where a byte of
    /// its text is in this one.
    pub(super) fn add_lines(
        &mut self,
        from: &Self,
        lines: Range<usize>,
        moved: impl Fn(usize) -> usize,
    ) {
        for l in &from.lines[lines] {
            let top = self.lines.last().map_or(0.0, |l| l.rect.max.y);
            let down = top - l.rect.min.y;
            let first = self.glyphs.len();
            self.glyphs.extend_from_slice(&from.glyphs[l.glyphs.clone()]);
            if down != 0.0 {
                self.glyphs[first..].iter_mut().for_each(|g| g.position.y += down);
            }
            let area = l.rect.translate(vec2(0.0, down));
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
    pub(super) fn bytes(&self) -> usize {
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
