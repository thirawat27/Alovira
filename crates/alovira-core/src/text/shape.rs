//! Turns text into glyphs in lines, with the help of the shaper.

use std::borrow::Cow;
use std::ops::{Range, RangeInclusive};

use cosmic_text::{
    Attrs, Buffer, Ellipsize, EllipsizeHeightLimit, Family, LayoutGlyph, LineEnding, LineIter,
    Metrics, Shaping, Style, Wrap, fontdb,
};

use super::fonts::{near_weight, nearest, weights_of};
use super::layout::{LINE_ENDS, TextLayout};
use super::mark::Span;
use super::{TextEngine, TextStyle, Weight, mark};

/// Puts spaces in the place of what separates paragraphs without being the end of a line. The shaper
/// keeps these in the line, and panics when letters of both directions stand around them. Each space
/// has as many bytes as what it replaces, so every letter keeps its place.
fn without_separators(text: &str) -> Cow<'_, str> {
    const fn space(c: char) -> Option<char> {
        match c {
            '\u{1c}'..='\u{1e}' => Some(' '),
            '\u{85}' => Some('\u{a0}'),
            '\u{2029}' => Some('\u{2002}'),
            _ => None,
        }
    }
    if text.contains(|c| space(c).is_some()) {
        text.chars().map(|c| space(c).unwrap_or(c)).collect::<String>().into()
    } else {
        text.into()
    }
}

/// Cuts the marked parts, which follow each other through the whole text, where a line ends. The
/// shaper only finds the lines of a marked text when each of them ends in the same way.
fn cut_at_lines<'t, 'a>(
    text: &'t str,
    marked: &[(Range<usize>, Attrs<'a>)],
) -> Vec<(&'t str, Attrs<'a>)> {
    let mut out = Vec::with_capacity(marked.len());
    let mut parts = marked.iter().peekable();
    for (line, ending) in LineIter::new(text) {
        let mut at = line.start;
        while let Some((range, attrs)) = parts.peek() {
            let end = range.end.min(line.end);
            if at < end {
                out.push((&text[at..end], attrs.clone()));
                at = end;
            }
            if range.end > line.end {
                break;
            }
            // The last part also has the end of the last line.
            if parts.len() == 1 {
                break;
            }
            parts.next();
        }
        if let Some((_, attrs)) = parts.peek().filter(|_| ending != LineEnding::None) {
            out.push(("\n", attrs.clone()));
        }
    }
    out
}

/// Letters of Thai and of Lao, each with the vowel that consists of two parts.
const SPLIT_VOWELS: [(RangeInclusive<char>, char); 2] =
    [('\u{e00}'..='\u{e7f}', '\u{e33}'), ('\u{e80}'..='\u{eff}', '\u{eb3}')];

/// The letters of a script, and the family and its weights that they need.
type Torn = (RangeInclusive<char>, String, Vec<(f32, f32)>);

/// Asks for the torn letters in these parts of a text by the name of their font.
fn with_fonts<'a>(parts: Vec<(&'a str, Attrs<'a>)>, torn: &'a [Torn]) -> Vec<(&'a str, Attrs<'a>)> {
    let font_of = |c: char| torn.iter().position(|(letters, ..)| letters.contains(&c));
    let mut split = Vec::with_capacity(parts.len());
    for (mut rest, attrs) in parts {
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
    split
}

/// Makes a buffer ready for text of this style in lines of this width.
fn set_up(buffer: &mut Buffer, style: &TextStyle, width: Option<f32>, metrics: Metrics) {
    buffer.set_metrics(metrics);
    buffer.set_wrap(if width.is_some() { Wrap::WordOrGlyph } else { Wrap::None });
    buffer.set_ellipsize(match style.max_lines {
        0 => Ellipsize::None,
        n => Ellipsize::End(EllipsizeHeightLimit::Lines(n)),
    });
    buffer.set_size(width, None);
}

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

impl TextEngine {
    pub(super) fn shape(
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
        let ends_open = text.ends_with(LINE_ENDS) && all.lines.len() > 1;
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
        out.decorate(parts, mark::letters(style.size));
        out
    }

    fn shape_lines(
        &mut self,
        text: &str,
        parts: &[Span],
        style: &TextStyle,
        width: Option<f32>,
    ) -> TextLayout {
        let size = mark::letters(style.size);
        let metrics = self.metrics(size, style);
        let row = metrics.line_height;
        if self.fonts.db().is_empty() {
            return TextLayout::without_fonts(text, row);
        }
        let buffer = self.shape_buffer(&without_separators(text), parts, style, width, metrics);
        let mut out = TextLayout::empty(text);
        // Where each paragraph starts in the text, and the empty one after the last line break.
        let starts = LineIter::new(text).map(|(line, _)| line.start);
        let starts: Vec<usize> = starts.chain([text.len()]).collect();
        for run in buffer.layout_runs() {
            out.add_run(&run, starts[run.line_i], parts);
        }
        // Long texts are rare, and would keep much memory.
        self.buffer = (text.len() < 1024).then_some(buffer);
        // Text that is empty or ends in a line break still has a line for the caret.
        let ends_open =
            text.ends_with(LINE_ENDS) && out.lines.last().is_none_or(|l| l.start < text.len());
        if out.lines.is_empty() || (ends_open && style.max_lines == 0) {
            out.push_empty_line(text.len()..text.len(), row);
        }
        out.decorate(parts, size);
        out
    }

    /// Size and height of a line, which is a whole number of physical pixels.
    fn metrics(&self, size: f32, style: &TextStyle) -> Metrics {
        let row = (size * style.line_height * self.pixels).round().max(1.0) / self.pixels;
        Metrics::new(size, row)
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
            if m.scale.is_some() {
                a = a.metrics(self.metrics(m.letters(metrics.font_size), style));
            }
            (p.range.clone(), a)
        });
        let marked: Vec<_> = marked.collect();
        let mut buffer = self.buffer.take().unwrap_or_else(|| Buffer::new_empty(metrics));
        set_up(&mut buffer, style, width, metrics);
        if marked.is_empty() {
            buffer.set_text(text, &attrs, Shaping::Advanced, None);
        } else {
            buffer.set_rich_text(cut_at_lines(text, &marked), &attrs, Shaping::Advanced, None);
        }
        buffer.shape_until_scroll(&mut self.fonts, false);
        if !SPLIT_VOWELS.iter().any(|(_, vowel)| text.contains(*vowel)) {
            return buffer;
        }
        let torn = torn_letters(&buffer, self.fonts.db());
        if !torn.is_empty() {
            // Asked for their font by its name, they come out as one piece.
            let all = if marked.is_empty() { vec![(0..text.len(), attrs.clone())] } else { marked };
            let whole = with_fonts(cut_at_lines(text, &all), &torn);
            buffer.set_rich_text(whole, &attrs, Shaping::Advanced, None);
            buffer.shape_until_scroll(&mut self.fonts, false);
        }
        buffer
    }
}
