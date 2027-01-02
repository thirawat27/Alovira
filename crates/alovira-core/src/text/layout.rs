//! Text that is shaped and wrapped, and where everything in it is.

use std::ops::Range;
use std::sync::Arc;

use cosmic_text::{LayoutGlyph, LayoutRun, LineIter};

use super::words::Breaks;
use super::{Glyph, Span, TextAlign};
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
    /// From its top to the line that its letters stand on.
    base: f32,
    /// Its paragraph is read from the right.
    rtl: bool,
    /// Width of the layout, if places in the line are told as they are in front of a mirror.
    mirror: Option<f32>,
}

/// The left end of something as wide as this, in front of a mirror or without one.
fn in_front(mirror: Option<f32>, x: f32, width: f32) -> f32 {
    mirror.map_or(x, |all| all - x - width)
}

impl TextLine {
    /// Adds the areas of its letters between two bytes, of which the first one is not behind the second.
    fn add_areas(&self, from: usize, to: usize, areas: &mut Vec<Rect>) {
        let first = areas.len();
        for c in &*self.clusters {
            let (start, end) = (self.start + c.start as usize, self.start + c.end as usize);
            let (s, e) = (start.max(from), end.min(to));
            if s >= e {
                continue;
            }
            let len = (end - start) as f32;
            let (a, b) = ((s - start) as f32 / len, (e - start) as f32 / len);
            let (a, b) = if c.rtl { (1.0 - b, 1.0 - a) } else { (a, b) };
            let (x, width) = (c.x + c.width * a, c.width * (b - a));
            let x = in_front(self.mirror, x, width);
            let r = rect(x, self.rect.min.y, width, self.rect.height());
            match areas[first..].last_mut() {
                Some(l) if (l.max.x - r.min.x).abs() < 0.01 => l.max.x = r.max.x,
                Some(l) if (l.min.x - r.max.x).abs() < 0.01 => l.min.x = r.min.x,
                _ => areas.push(r),
            }
        }
    }

    pub(super) fn x_of(&self, index: usize) -> f32 {
        let index = index.saturating_sub(self.start) as u32;
        let x = self.clusters.iter().find_map(|c| c.x_of(index)).or_else(|| {
            let last = self.clusters.iter().max_by_key(|c| c.end).filter(|c| index >= c.end)?;
            Some(if last.rtl { last.x } else { last.x + last.width })
        });
        x.map_or(self.rect.min.x, |x| in_front(self.mirror, x, 0.0))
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
fn glyph_of(g: &LayoutGlyph, line: f32, color: Option<Color>) -> Glyph {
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

/// The shaper puts room behind every glyph, and so also between a letter and the marks above it. This
/// moves them together again, and takes the room behind the last letter away. Returns also how much
/// shorter the line is.
fn join_letters(run: &LayoutRun<'_>, spacing: f32) -> (Vec<LayoutGlyph>, f32) {
    let mut glyphs = run.glyphs.to_vec();
    let mut order: Vec<usize> = (0..glyphs.len()).collect();
    order.sort_by(|a, b| glyphs[*a].x.total_cmp(&glyphs[*b].x));
    let mut less = 0.0;
    for (n, i) in order.iter().enumerate() {
        let next = order.get(n + 1).map(|i| (glyphs[*i].start, glyphs[*i].end));
        let g = &mut glyphs[*i];
        g.x -= less;
        if next.is_none_or(|next| next == (g.start, g.end)) {
            g.w -= spacing * g.font_size;
            less += spacing * g.font_size;
        }
    }
    if run.rtl {
        glyphs.iter_mut().for_each(|g| g.x += less);
    }
    (glyphs, less)
}

/// Adds a glyph to the letter that it belongs to, or as a new one.
fn add_cluster(clusters: &mut Vec<Cluster>, g: &LayoutGlyph) {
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
    /// It ends in dots, because there was no room for all of it.
    pub(super) shortened: bool,
    /// Width of the longest line as the shaper counts it, which decides where lines wrap.
    needs: f32,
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
            shortened: false,
            needs: 0.0,
        }
    }

    /// Whether it ends in dots, because there was no room for all of it.
    pub fn is_shortened(&self) -> bool {
        self.shortened
    }

    /// Whether the text looks the same in lines of this width and in all that are wider. Otherwise it
    /// wraps, is shortened, or stands at the other side.
    pub(super) fn has_room_in(&self, width: f32) -> bool {
        /// Widths that went through some sums are not exact.
        const SPARE: f32 = 1.0;
        !self.shortened
            && self.needs + SPARE <= width
            && (0..self.lines.len()).all(|i| !self.lines[i].rtl && self.ends_paragraph(i))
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
        self.push_line(TextLine {
            start,
            end,
            rect: area,
            glyphs,
            clusters: Arc::default(),
            base: 0.0,
            rtl: false,
            mirror: None,
        });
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
            let (whole, size) = (size, mark.letters(size));
            let thick = (size * 0.075).max(1.0);
            let mut new = Vec::new();
            let mut areas = Vec::new();
            for l in self.lines_between(range.start + 1, range.end) {
                let glyphs = &self.glyphs[l.glyphs.clone()];
                if glyphs.is_empty() {
                    continue;
                }
                let base = l.rect.min.y + l.base - mark.above(whole);
                l.add_areas(range.start, range.end, &mut areas);
                for r in areas.drain(..) {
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

    /// Adds a line as it comes from the shaper. Its paragraph starts at `base`. The text has a size,
    /// and a multiple of that between its letters. `breaks` are the places for line breaks that were put
    /// into the text, and where the paragraph starts in the text with them.
    pub(super) fn add_run(
        &mut self,
        run: &LayoutRun<'_>,
        base: usize,
        parts: &[Span],
        (size, spacing): (f32, f32),
        breaks: Option<(&Breaks, usize)>,
    ) {
        let mut joined = (spacing != 0.0).then(|| join_letters(run, spacing));
        if let Some((breaks, start)) = breaks {
            let (glyphs, less) = joined.get_or_insert_with(|| (run.glyphs.to_vec(), 0.0));
            *less += breaks.take_out(glyphs, start, base);
        }
        let (glyphs, line_w) = match &joined {
            Some((glyphs, less)) => (&glyphs[..], run.line_w - less),
            None => (run.glyphs, run.line_w),
        };
        let end = run.glyphs.iter().map(|g| g.x + g.w).fold(run.line_w, f32::max);
        self.needs = self.needs.max(end);
        let mut clusters: Vec<Cluster> = Vec::with_capacity(run.glyphs.len());
        let first = self.glyphs.len();
        self.glyphs.reserve(run.glyphs.len());
        for g in glyphs {
            // The parts follow each other through the text.
            let at = base + g.start;
            let part = parts.get(parts.partition_point(|p| p.range.end <= at));
            let mark = part.filter(|p| p.range.contains(&at)).map(|p| p.mark);
            let line = run.line_y - mark.map_or(0.0, |m| m.above(size));
            self.glyphs.push(glyph_of(g, line, mark.and_then(|m| m.color)));
            add_cluster(&mut clusters, g);
        }
        let start = clusters.iter().map(|c| c.start).min().unwrap_or(0);
        let end = clusters.iter().map(|c| c.end).max().unwrap_or(0);
        for c in &mut clusters {
            (c.start, c.end) = (c.start - start, c.end - start);
        }
        // Lines that are read from the right end at the right side of their room.
        let first_x = clusters.iter().map(|c| c.x).reduce(f32::min).filter(|_| run.rtl);
        let area = rect(first_x.unwrap_or(0.0), run.line_top, line_w.max(0.0), run.line_height);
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
            base: run.line_y - run.line_top,
            rtl: run.rtl,
            mirror: None,
        });
    }

    /// Lets what lies behind the byte `from`, which are dots, stand for all up to `to`. That is also how
    /// the shaper counts dots.
    pub(super) fn stand_for(&mut self, from: usize, to: usize) {
        for l in self.lines.iter_mut().filter(|l| l.end > from) {
            let (from, to) = ((from - l.start) as u32, (to - l.start) as u32);
            let last = |c: &Cluster| if c.end > from { Cluster { end: to, ..*c } } else { *c };
            l.clusters = l.clusters.iter().map(last).collect();
            l.end = l.start + to as usize;
        }
    }

    /// Adds lines of another layout below the ones that are there. `moved` tells where a byte of
    /// its text is in this one.
    pub(super) fn add_lines(
        &mut self,
        from: &Self,
        lines: Range<usize>,
        moved: impl Fn(usize) -> usize,
    ) {
        self.needs = self.needs.max(from.needs);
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
                ..*l
            });
        }
    }

    /// Moves the lines to where they stand in a `width`, or in that of the longest one. What was drawn
    /// along with the letters is gone afterwards. If it is `mirrored`, lines start at the right.
    pub(super) fn align(&mut self, align: TextAlign, width: Option<f32>, mirrored: bool) {
        let seen = |(i, line): (usize, &TextLine)| {
            let text = &self.text[line.start..line.end];
            // The space at which a line wraps stands beyond its end. One that was just written moves the
            // line, so that the caret behind it stays inside.
            let last = self.ends_paragraph(i);
            let end = if mirrored && last { text.len() } else { text.trim_end().len() } as u32;
            let there = line.clusters.iter().filter(|c| c.start < end);
            let sides = there.map(|c| (c.x, c.x + c.width));
            let (from, to) =
                sides.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).unwrap_or((0.0, 0.0));
            // The dots of a line that was shortened belong to no letter.
            let all = line.rect.width();
            match self.shortened && last {
                true if line.rtl => (to - all, to),
                true => (from, from + all),
                false => (from, to),
            }
        };
        let seen: Vec<_> = self.lines.iter().enumerate().map(seen).collect();
        let longest = seen.iter().map(|(from, to)| to - from).fold(0.0, f32::max);
        // A text that starts at its side takes no more than it needs.
        let width = width.filter(|_| !mirrored || align != TextAlign::Start);
        let room = width.unwrap_or(longest).max(longest);
        for i in 0..self.lines.len() {
            let ((from, to), line) = (seen[i], &self.lines[i]);
            let left = room - (to - from);
            let rtl = line.rtl;
            let widened = align == TextAlign::Justify && !self.ends_paragraph(i);
            let gaps = if widened { self.gaps(i) } else { Vec::new() };
            let at = match align {
                TextAlign::Center => 0.5 * left,
                TextAlign::Start if mirrored => left,
                TextAlign::End if mirrored => 0.0,
                TextAlign::Justify if mirrored && gaps.is_empty() => left,
                TextAlign::End if !rtl => left,
                // Without a space to widen, it stays at the side where it is read from.
                TextAlign::Justify if rtl && gaps.is_empty() => left,
                _ => 0.0,
            };
            let wider = if gaps.is_empty() { 0.0 } else { left / gaps.len() as f32 };
            let moved = |x: f32| {
                let before = gaps.iter().filter(|gap| **gap <= x).count();
                x - from + at + wider * before as f32
            };
            let clusters: Vec<Cluster> = line
                .clusters
                .iter()
                .map(|c| {
                    let x = moved(c.x);
                    Cluster { x, width: moved(c.x + c.width) - x, ..*c }
                })
                .collect();
            let area = rect(at, line.rect.min.y, to - from + wider * gaps.len() as f32, 0.0);
            for g in &mut self.glyphs[line.glyphs.clone()] {
                g.position.x = moved(g.position.x);
            }
            let line = &mut self.lines[i];
            let height = line.rect.height();
            line.mirror = mirrored.then_some(room);
            let x = in_front(line.mirror, area.min.x, area.width());
            line.rect = rect(x, area.min.y, area.width(), height);
            line.clusters = clusters.into();
        }
        self.size.x = room;
        self.decorations.clear();
    }

    /// Whether a line is the last one of its paragraph.
    fn ends_paragraph(&self, line: usize) -> bool {
        let Some(next) = self.lines.get(line + 1) else { return true };
        let between = self.text.get(self.lines[line].end..next.start);
        between.is_none_or(|t| t.contains(LINE_ENDS))
    }

    /// The middle of each space between the words of a line.
    fn gaps(&self, line: usize) -> Vec<f32> {
        let line = &self.lines[line];
        let text = &self.text[line.start..line.end];
        let end = text.trim_end().len() as u32;
        let is_space = |c: &&Cluster| {
            let text = text.get(c.start as usize..c.end as usize);
            c.start < end && matches!(text, Some(" " | "\u{a0}"))
        };
        line.clusters.iter().filter(is_space).map(|c| c.x + 0.5 * c.width).collect()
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
            let there = there.map(|x| in_front(line.mirror, x, 0.0));
            let d = (there.unwrap_or_else(|| line.x_of(line.start + i)) - x).abs();
            if d < best.1 {
                best = (line.start + i, d);
            }
        }
        best.0
    }

    /// Areas of the letters between two bytes, such as those of a link. A line without any of them has
    /// none.
    pub fn areas(&self, from: usize, to: usize) -> Vec<Rect> {
        let (from, to) = (from.min(to), from.max(to));
        let mut areas = Vec::new();
        self.lines_between(from, to).for_each(|l| l.add_areas(from, to, &mut areas));
        areas
    }

    /// Areas to show that the text between two bytes is selected, line breaks as well.
    pub fn selection(&self, from: usize, to: usize) -> Vec<Rect> {
        let (from, to) = (from.min(to), from.max(to));
        let mut areas: Vec<Rect> = Vec::new();
        for line in self.lines_between(from, to) {
            let first = areas.len();
            line.add_areas(from, to, &mut areas);
            // A selected line break shows as a narrow block.
            if from <= line.end && to > line.end && areas.len() == first {
                areas.push(rect(line.x_of(line.end), line.rect.min.y, 4.0, line.rect.height()));
            }
        }
        areas
    }
}
