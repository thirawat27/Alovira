//! Parts of a text that look different from the rest.

use std::ops::Range;

use super::{Font, Weight};
use crate::color::Color;

/// A size of letters that the shaper accepts, which excludes zero.
pub(super) fn letters(size: f32) -> f32 {
    if size.is_finite() { size.clamp(0.5, 2000.0) } else { 14.0 }
}

/// How a part of a text differs from the rest of it. The default does not differ at all.
///
/// ```
/// use alovira_core::{Color, Mark};
///
/// let warning = Mark::BOLD.and(Mark::color(Color::RED));
/// assert!(warning.weight.is_some() && warning.color.is_some());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct Mark {
    /// Another thickness of the letters.
    pub weight: Option<Weight>,
    /// Letters that lean to the side.
    pub italic: bool,
    /// Letters that all have the same width.
    pub monospace: bool,
    /// Another font.
    pub font: Option<Font>,
    /// Size as a multiple of the size of the text.
    pub scale: Option<f32>,
    /// How far the letters stand above the line, as a multiple of the size of the text, or below it
    /// when it is less than zero.
    pub raise: Option<f32>,
    /// Another color of the letters.
    pub color: Option<Color>,
    /// A color behind the letters.
    pub background: Option<Color>,
    /// A line below the letters.
    pub underline: bool,
    /// A line through the letters.
    pub strike: bool,
}

impl Mark {
    /// Nothing special, for use in constants.
    pub const PLAIN: Self = Self {
        weight: None,
        italic: false,
        monospace: false,
        font: None,
        scale: None,
        raise: None,
        color: None,
        background: None,
        underline: false,
        strike: false,
    };
    /// Bold letters.
    pub const BOLD: Self = Self { weight: Some(Weight::Bold), ..Self::PLAIN };
    /// Letters that lean to the side.
    pub const ITALIC: Self = Self { italic: true, ..Self::PLAIN };
    /// A line below the letters.
    pub const UNDERLINE: Self = Self { underline: true, ..Self::PLAIN };
    /// A line through the letters.
    pub const STRIKE: Self = Self { strike: true, ..Self::PLAIN };
    /// Letters that all have the same width.
    pub const MONOSPACE: Self = Self { monospace: true, ..Self::PLAIN };

    /// Small letters above the others, such as the 2 in m².
    pub const SUPERSCRIPT: Self = Self { scale: Some(0.68), raise: Some(0.36), ..Self::PLAIN };
    /// Small letters below the others, such as the 2 in H₂O.
    pub const SUBSCRIPT: Self = Self { scale: Some(0.68), raise: Some(-0.14), ..Self::PLAIN };

    /// Letters of another font.
    pub const fn font(font: Font) -> Self {
        Self { font: Some(font), ..Self::PLAIN }
    }

    /// Another thickness of the letters.
    pub const fn weight(weight: Weight) -> Self {
        Self { weight: Some(weight), ..Self::PLAIN }
    }

    /// Letters of another color.
    pub const fn color(color: Color) -> Self {
        Self { color: Some(color), ..Self::PLAIN }
    }

    /// A color behind the letters.
    pub const fn background(color: Color) -> Self {
        Self { background: Some(color), ..Self::PLAIN }
    }

    /// Letters of another size, as a multiple of the size of the text.
    pub const fn scale(scale: f32) -> Self {
        Self { scale: Some(scale), ..Self::PLAIN }
    }

    /// Both marks at once. Where they contradict each other, the other one wins.
    pub fn and(self, other: Self) -> Self {
        Self {
            weight: other.weight.or(self.weight),
            italic: self.italic || other.italic,
            monospace: self.monospace || other.monospace,
            font: other.font.or(self.font),
            scale: other.scale.or(self.scale),
            raise: other.raise.or(self.raise),
            color: other.color.or(self.color),
            background: other.background.or(self.background),
            underline: self.underline || other.underline,
            strike: self.strike || other.strike,
        }
    }

    /// Size of its letters in a text of this size.
    pub(super) fn letters(&self, size: f32) -> f32 {
        self.scale.filter(|k| k.is_finite()).map_or(size, |k| letters(size * k))
    }

    /// How far its letters stand above the line in a text of this size.
    pub(super) fn above(&self, size: f32) -> f32 {
        self.raise.filter(|k| k.is_finite()).map_or(0.0, |k| size * k.clamp(-10.0, 10.0))
    }

    /// The same for equal marks but for their fonts, to find a layout again.
    pub(super) fn bits(&self) -> [u32; 12] {
        let color = |c: Option<Color>| c.map_or([0; 4], |c| [c.r, c.g, c.b, c.a].map(f32::to_bits));
        let ([a, b, c, d], [e, f, g, h]) = (color(self.color), color(self.background));
        let flags = [
            self.italic,
            self.monospace,
            self.underline,
            self.strike,
            self.color.is_some(),
            self.background.is_some(),
            self.scale.is_some(),
            self.raise.is_some(),
        ];
        let flags = flags.iter().fold(0, |all, on| all << 1 | u32::from(*on));
        let weight = self.weight.map_or(0, |w| u32::from(w.number()));
        let [scale, raise] = [self.scale, self.raise].map(|k| k.map_or(0, f32::to_bits));
        [flags, weight, scale, raise, a, b, c, d, e, f, g, h]
    }
}

/// A part of a text with a mark.
#[derive(Clone, Debug, PartialEq)]
pub struct Span {
    /// Bytes of the text.
    pub range: Range<usize>,
    /// How they look.
    pub mark: Mark,
}

impl Span {
    /// A mark for some bytes of a text.
    pub const fn new(range: Range<usize>, mark: Mark) -> Self {
        Self { range, mark }
    }

    /// Divides a text into parts that look alike all the way, in order and without overlaps.
    /// Spans may overlap, and the later one wins. They may also reach out of the text. Returns
    /// nothing when no part differs.
    ///
    /// ```
    /// use alovira_core::{Mark, Span};
    ///
    /// let spans = [Span::new(0..5, Mark::BOLD), Span::new(3..9, Mark::ITALIC)];
    /// let parts = Span::separate("some text", &spans);
    /// assert_eq!(parts[1], Span::new(3..5, Mark::BOLD.and(Mark::ITALIC)));
    /// ```
    pub fn separate(text: &str, spans: &[Self]) -> Vec<Self> {
        parts(text, spans)
    }
}

/// Divides a text into parts that look alike all the way. Spans may overlap and may reach out of
/// the text. Returns nothing when no part differs.
pub(super) fn parts(text: &str, spans: &[Span]) -> Vec<Span> {
    let fit = |mut i: usize| {
        i = i.min(text.len());
        while !text.is_char_boundary(i) {
            i -= 1;
        }
        i
    };
    let mut fitted: Vec<Span> = Vec::with_capacity(spans.len());
    for s in spans {
        let range = fit(s.range.start)..fit(s.range.end);
        if range.start < range.end && s.mark != Mark::PLAIN {
            fitted.push(Span { range, mark: s.mark });
        }
    }
    if fitted.is_empty() {
        return fitted;
    }
    // Most spans follow each other, and texts are divided in every frame.
    if !fitted.is_sorted_by(|a, b| a.range.end <= b.range.start) {
        return overlapping_parts(text, &fitted);
    }
    let mut out: Vec<Span> = Vec::with_capacity(2 * fitted.len() + 1);
    let mut at = 0;
    for Span { range, mark } in fitted {
        add_part(&mut out, at..range.start, Mark::PLAIN);
        at = range.end;
        add_part(&mut out, range, mark);
    }
    add_part(&mut out, at..text.len(), Mark::PLAIN);
    out
}

/// Adds a part behind the others, or to the last one if it looks the same.
fn add_part(out: &mut Vec<Span>, range: Range<usize>, mark: Mark) {
    match out.last_mut() {
        _ if range.is_empty() => {}
        Some(l) if l.mark == mark => l.range.end = range.end,
        _ => out.push(Span { range, mark }),
    }
}

/// The parts of a text whose spans, which are not empty, may lie over each other.
fn overlapping_parts(text: &str, fitted: &[Span]) -> Vec<Span> {
    // Where something begins or ends, with the spans in the order they were given.
    let mut stops: Vec<(usize, bool, usize)> = Vec::with_capacity(2 * fitted.len());
    for (i, s) in fitted.iter().enumerate() {
        stops.extend([(s.range.start, true, i), (s.range.end, false, i)]);
    }
    stops.sort_unstable();
    let mut out: Vec<Span> = Vec::with_capacity(stops.len() + 1);
    let mut on = std::collections::BTreeSet::new();
    let mut at = 0;
    for (stop, begins, i) in stops {
        if stop > at {
            let mark = on.iter().fold(Mark::PLAIN, |m, i: &usize| m.and(fitted[*i].mark));
            add_part(&mut out, at..stop, mark);
            at = stop;
        }
        if begins {
            on.insert(i)
        } else {
            on.remove(&i)
        };
    }
    add_part(&mut out, at..text.len(), Mark::PLAIN);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlapping_spans_become_parts() {
        let spans = [Span::new(2..6, Mark::BOLD), Span::new(4..99, Mark::ITALIC)];
        let both = Mark::BOLD.and(Mark::ITALIC);
        let got = parts("abcdefgh", &spans);
        let expected = [
            Span::new(0..2, Mark::PLAIN),
            Span::new(2..4, Mark::BOLD),
            Span::new(4..6, both),
            Span::new(6..8, Mark::ITALIC),
        ];
        assert_eq!(got, expected);
    }

    /// Spans that follow each other take a shorter way to the same parts.
    #[test]
    fn spans_in_a_row_become_the_same_parts() {
        let text = "0123456789".repeat(3);
        let looks = [Mark::BOLD, Mark::ITALIC, Mark::scale(f32::NAN), Mark::color(Color::RED)];
        for n in 0..2000_usize {
            // Some touch, some leave room, and some look like the one before.
            let (mut at, mut left, mut spans) = (n % 3, n, Vec::new());
            while at < text.len() {
                let end = (at + 1 + left % 7).min(text.len());
                spans.push(Span::new(at..end, looks[left % looks.len()]));
                at = end + left % 3;
                left = left * 31 % 1009;
            }
            let (short, long) = (parts(&text, &spans), overlapping_parts(&text, &spans));
            // A size that is no number is not equal to itself.
            assert_eq!(format!("{short:?}"), format!("{long:?}"));
        }
    }

    #[test]
    fn odd_spans_do_no_harm() {
        #[allow(clippy::reversed_empty_ranges)]
        let spans = [
            Span::new(5..2, Mark::BOLD),
            Span::new(9..12, Mark::BOLD),
            Span::new(1..2, Mark::PLAIN),
        ];
        assert!(parts("abc", &spans).is_empty());
        // Bytes within a letter count as the whole letter.
        let got = parts("กข", &[Span::new(1..4, Mark::BOLD)]);
        assert_eq!(got, [Span::new(0..3, Mark::BOLD), Span::new(3..6, Mark::PLAIN)]);
        assert!(parts("", &[Span::new(0..4, Mark::BOLD)]).is_empty());
    }

    #[test]
    fn the_later_span_wins() {
        let spans =
            [Span::new(0..3, Mark::color(Color::RED)), Span::new(0..3, Mark::color(Color::BLUE))];
        assert_eq!(parts("abc", &spans)[0].mark.color, Some(Color::BLUE));
    }
}
