//! Turns text into glyphs in lines, with the help of the shaper.

use std::borrow::Cow;
use std::ops::{Range, RangeInclusive};
use std::sync::Arc;

use cosmic_text::{
    Attrs, Buffer, Ellipsize, EllipsizeHeightLimit, Family, FeatureTag, FontFeatures, LayoutGlyph,
    LineEnding, LineIter, Metrics, Shaping, Style, Wrap, fontdb,
};

use unicode_segmentation::UnicodeSegmentation;

use super::fonts::{is_emoji, is_named, near_weight, nearest, weights_of};
use super::layout::{LINE_ENDS, TextLayout};
use super::mark::Span;
use super::words::{BREAK, Breaks};
use super::{Family as Chosen, Font, TextAlign, TextEngine, TextStyle, mark};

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

/// Bytes of a text, which of its marks they have, and the font for letters that the usual one lacks.
type Piece = (Range<usize>, Option<usize>, Option<Font>);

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

/// A text without the line break that it may end with, which opens no line that has to be seen.
fn without_last_break(text: &str) -> &str {
    let short = text.strip_suffix('\n').map(|t| t.strip_suffix('\r').unwrap_or(t));
    short.or_else(|| text.strip_suffix('\r')).unwrap_or(text)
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
        let same = |f: &&fontdb::FaceInfo| is_named(f, &family);
        let weights = db.faces().filter(same).map(|f| weights_of(db, f)).collect();
        Some((letters.clone(), family, weights))
    };
    SPLIT_VOWELS.iter().filter_map(torn).collect()
}

/// The key at the end of an emoji such as the one of a digit on a key.
const KEY_CAP: char = '\u{20e3}';

/// Whether digits come from a font of emoji. It has them for key caps, and nothing is seen of them
/// on their own. When the main font has no digits, the shaper may still look there first.
fn has_unseen_digits(buffer: &Buffer, text: &str, db: &fontdb::Database) -> bool {
    if !text.contains(|c: char| c.is_ascii_digit()) || text.contains(KEY_CAP) {
        return false;
    }
    buffer.layout_runs().any(|run| {
        // The dots of a shortened line may stand behind its last letter.
        let is_digit =
            |g: &&LayoutGlyph| run.text.as_bytes().get(g.start).is_some_and(u8::is_ascii_digit);
        run.glyphs.iter().filter(is_digit).any(|g| db.face(g.font_id).is_some_and(is_emoji))
    })
}

impl TextEngine {
    pub(super) fn shape(
        &mut self,
        text: &str,
        parts: &[Span],
        style: &TextStyle,
        width: Option<f32>,
    ) -> TextLayout {
        if text.len() > Self::PIECE && Self::can_be_edited(text, style) {
            let mut out = self.shape_pieces(text, parts, style, width);
            if self.mirrored {
                out.align(style.align, width, true);
                out.decorate(parts, mark::letters(style.size));
            }
            return out;
        }
        let mut out = self.shape_limited(text, parts, style, width);
        if style.align != TextAlign::Start || self.mirrored {
            out.align(style.align, width, self.mirrored);
            out.decorate(parts, mark::letters(style.size));
        }
        out
    }

    /// Bytes of a long text that are shaped at once. The shaper keeps its memory from one piece to the
    /// next. For all of the text it would need so much new memory that it took twice as long.
    const PIECE: usize = 900;

    /// How often the letters of a paragraph can change their form. The time that the shaper takes grows with
    /// this for every word, and more would only be there to keep a program busy.
    const MOST_FORMS: usize = 8000;

    /// Shapes a long text some paragraphs at a time.
    fn shape_pieces(
        &mut self,
        text: &str,
        parts: &[Span],
        style: &TextStyle,
        width: Option<f32>,
    ) -> TextLayout {
        let mut out = TextLayout::empty(text);
        let mut start = 0;
        while start <= text.len() {
            let far = (start + Self::PIECE).min(text.len());
            let far = text.as_bytes()[far..].iter().position(|c| *c == b'\n').map(|i| far + i);
            // The line break after a piece is what opens the next one, which may be empty.
            let end = far.unwrap_or(text.len());
            // They follow each other through the text.
            let first = parts.partition_point(|p| p.range.end <= start);
            let inside = parts[first..].iter().take_while(|p| p.range.start < end);
            let inside: Vec<Span> = inside
                .map(|p| {
                    let range = p.range.start.max(start) - start..p.range.end.min(end) - start;
                    Span { range, ..p.clone() }
                })
                .collect();
            let piece = self.shape_lines(&text[start..end], &inside, style, width);
            out.add_lines(&piece, 0..piece.lines.len(), |i| i + start);
            start = end + 1;
        }
        out.decorate(parts, mark::letters(style.size));
        out
    }

    pub(super) fn shape_limited(
        &mut self,
        text: &str,
        parts: &[Span],
        style: &TextStyle,
        width: Option<f32>,
    ) -> TextLayout {
        if style.max_lines == 0 || (style.max_lines == 1 && !text.contains(LINE_ENDS)) {
            return self.shape_lines(text, parts, style, width);
        }
        // The shaper starts the last line that it may use with the space at which the text wraps.
        // So it only shortens that line, and does not see what comes before it.
        let all = self.shape_lines(text, parts, &style.max_lines(0), width);
        // A line break at the end does not open another line.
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
            let last = self.shape_last(&text[start..], start, parts, &style.max_lines(1), width);
            out.add_lines(&last, 0..last.lines.len().min(1), |i| i + start);
            out.shortened = true;
        }
        out.decorate(parts, mark::letters(style.size));
        out
    }

    /// Puts all of `text` into one line, of which `parts` count from `start` bytes before it. The shaper
    /// only shortens what does not fit, so where more follows below, the line gets dots here.
    fn shape_last(
        &mut self,
        text: &str,
        start: usize,
        parts: &[Span],
        style: &TextStyle,
        width: Option<f32>,
    ) -> TextLayout {
        const DOTS: &str = "\u{2026}";
        let first = &text[..text.find(LINE_ENDS).unwrap_or(text.len())];
        let is_all = without_last_break(text).len() == first.len();
        let end = if is_all { text.len() } else { first.len() };
        let parts = parts.iter().filter(|p| p.range.end > start && p.range.start < start + end);
        let mut parts: Vec<Span> = parts
            .map(|p| Span {
                range: p.range.start.max(start) - start..(p.range.end - start).min(end),
                ..p.clone()
            })
            .collect();
        if is_all {
            return self.shape_lines(text, &parts, style, width);
        }
        let dots = if first.ends_with(DOTS) { "" } else { DOTS };
        // The parts go through the whole text, so the dots belong to the last one.
        if let Some(last) = parts.last_mut() {
            last.range.end = first.len() + dots.len();
        }
        let mut line = self.shape_lines(&format!("{first}{dots}"), &parts, style, width);
        line.stand_for(first.len(), text.len());
        line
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
        let clean = without_separators(text);
        // Also without a width: some fonts move words closer together, which a break between them ends.
        // A text would be wider in a line that was measured for it, and wrap.
        let breaks = Breaks::find(&clean);
        let buffer = match &breaks {
            Some(b) => self.shape_buffer(b.text(), &b.spans(parts), style, width, metrics),
            None => self.shape_buffer(&clean, parts, style, width, metrics),
        };
        let mut out = TextLayout::empty(text);
        // Where each paragraph starts in the text, and the empty one after the last line break.
        let starts = LineIter::new(text).map(|(line, _)| line.start);
        let starts: Vec<usize> = starts.chain([text.len()]).collect();
        for run in buffer.layout_runs() {
            let base = starts[run.line_i];
            let breaks = breaks.as_ref().map(|b| (b, b.to_new(base)));
            out.add_run(&run, base, parts, (size, style.spacing()), breaks);
        }
        if style.max_lines == 1 && width.is_some() {
            out.shortened = self.ends_in_dots(&buffer);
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

    /// Whether the shaper put dots in the place of letters.
    fn ends_in_dots(&mut self, buffer: &Buffer) -> bool {
        const DOTS: char = '\u{2026}';
        buffer.layout_runs().any(|run| {
            run.glyphs.iter().any(|g| {
                let is_dots =
                    |f: Arc<cosmic_text::Font>| f.as_swash().charmap().map(DOTS) == g.glyph_id;
                run.text.get(g.start..g.end) != Some("\u{2026}")
                    && self.fonts.get_font(g.font_id, g.font_weight).is_some_and(is_dots)
            })
        })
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
        self.shaped += text.len();
        self.shaped_ever += text.len() as u64;
        if self.shaped > Self::MOST_AT_ONCE {
            self.forget_words();
        }
        // The first is that of the whole text.
        let whole = (style.weight, self.family_of(style, (None, false)), style.italic);
        let looks: Vec<_> = parts
            .iter()
            .map(|Span { mark: m, .. }| {
                let family = self.family_of(style, (m.font, m.monospace));
                (m.weight.unwrap_or(style.weight), family, style.italic || m.italic)
            })
            .collect();
        let split = self.split_by_fallbacks(text, parts, whole.1, &looks);

        let usual = [&self.family, &self.mono_family];
        let name = |family: Chosen| match family {
            Chosen::Named(font) => Family::Name(font.name()),
            Chosen::Usual { monospace } => match usual[usize::from(monospace)] {
                Some(name) => Family::Name(name),
                None if monospace => Family::Monospace,
                None => Family::SansSerif,
            },
        };
        let mut features = FontFeatures::new();
        for f in style.features {
            features.set(FeatureTag::new(&f.tag), f.value);
        }
        let attrs_of = |(weight, family, italic), fallback: Option<Font>| {
            let family = fallback.map_or(family, Chosen::Named);
            let mut a = Attrs::new()
                .family(name(family))
                .weight(near_weight(self.weights_in(family), weight))
                .font_features(features.clone());
            if italic {
                a = a.style(Style::Italic);
            }
            if style.spacing() != 0.0 {
                a = a.letter_spacing(style.spacing());
            }
            a
        };
        let attrs = attrs_of(whole, None);
        let scaled = parts.iter().any(|p| p.mark.scale.is_some());
        // The shaper looks at all parts of a paragraph for each of its words. So it only hears of those whose
        // letters have another form, and not of colors.
        let mut marked: Vec<(Range<usize>, Attrs<'_>)> = Vec::new();
        let (mut last, mut count) = (None, 0);
        for (range, part, fallback) in split {
            let own = part.and_then(|i| Some((*looks.get(i)?, parts[i].mark.scale)));
            let form = (own, fallback);
            if last == Some(form) || count > Self::MOST_FORMS {
                if let Some((all, _)) = marked.last_mut() {
                    all.end = range.end;
                }
            } else {
                let mut a = attrs_of(own.map_or(whole, |(look, _)| look), fallback);
                if let Some(i) = part.filter(|_| scaled) {
                    // Also for letters of the usual size, or a line would only be as high as the others.
                    a = a.metrics(self.metrics(parts[i].mark.letters(metrics.font_size), style));
                }
                marked.push((range.clone(), a));
                (last, count) = (Some(form), count + 1);
            }
            if text[range].contains('\n') {
                count = 0;
            }
        }
        let mut buffer = self.buffer.take().unwrap_or_else(|| Buffer::new_empty(metrics));
        set_up(&mut buffer, style, width, metrics);
        if marked.is_empty() {
            buffer.set_text(text, &attrs, Shaping::Advanced, None);
        } else {
            buffer.set_rich_text(cut_at_lines(text, &marked), &attrs, Shaping::Advanced, None);
        }
        buffer.shape_until_scroll(&mut self.fonts, false);
        let mut torn = Vec::new();
        if SPLIT_VOWELS.iter().any(|(_, vowel)| text.contains(*vowel)) {
            torn = torn_letters(&buffer, self.fonts.db());
        }
        if has_unseen_digits(&buffer, text, self.fonts.db()) {
            let font = self.font_with_digits();
            torn.extend(font.map(|(family, weights)| ('0'..='9', family, weights)));
        }
        if !torn.is_empty() {
            // Asked for their font by its name, they come out as one piece.
            let all = if marked.is_empty() { vec![(0..text.len(), attrs.clone())] } else { marked };
            let whole = with_fonts(cut_at_lines(text, &all), &torn);
            buffer.set_rich_text(whole, &attrs, Shaping::Advanced, None);
            buffer.shape_until_scroll(&mut self.fonts, false);
        }
        buffer
    }

    /// Divides a text into the parts with marks, and these where a letter needs a font that the theme
    /// names for it. Returns the bytes of each, which mark it has, and that font. It returns nothing
    /// for a text that is the same all the way.
    fn split_by_fallbacks(
        &mut self,
        text: &str,
        parts: &[Span],
        whole: Chosen,
        looks: &[(super::Weight, Chosen, bool)],
    ) -> Vec<Piece> {
        let marked = parts.iter().enumerate().map(|(i, p)| (p.range.clone(), Some(i), None));
        let marked: Vec<Piece> = marked.collect();
        if !self.has_fallbacks() {
            return marked;
        }
        let all = if marked.is_empty() { vec![(0..text.len(), None, None)] } else { marked };
        let mut out: Vec<Piece> = Vec::with_capacity(all.len());
        for (range, part, _) in all {
            let family = part.and_then(|i| looks.get(i)).map_or(whole, |look| look.1);
            let first = out.len();
            for (at, letter) in text[range.clone()].grapheme_indices(true) {
                let (start, end) = (range.start + at, range.start + at + letter.len());
                let font = match out[first..].last() {
                    // Nothing is drawn for it, so it needs no font of its own.
                    Some(last) if letter.starts_with(BREAK) => last.2,
                    _ => self.fallback_for(family, letter),
                };
                match out[first..].last_mut() {
                    Some(last) if last.2 == font => last.0.end = end,
                    _ => out.push((start..end, part, font)),
                }
            }
        }
        // Nothing needs another font.
        if parts.is_empty() && out.iter().all(|piece| piece.2.is_none()) {
            out.clear();
        }
        out
    }
}
