//! How text looks: its font, its weight, its lines and where they stand.

use std::collections::BTreeSet;
use std::sync::{Mutex, PoisonError};

/// Thickness of letters. A font that does not have one of them shows the closest that it has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
#[non_exhaustive]
pub enum Weight {
    Thin,
    ExtraLight,
    Light,
    #[default]
    Regular,
    Medium,
    Semibold,
    Bold,
    ExtraBold,
    Black,
}

impl Weight {
    /// The number that fonts have for it, from 100 to 900.
    pub const fn number(self) -> u16 {
        match self {
            Self::Thin => 100,
            Self::ExtraLight => 200,
            Self::Light => 300,
            Self::Regular => 400,
            Self::Medium => 500,
            Self::Semibold => 600,
            Self::Bold => 700,
            Self::ExtraBold => 800,
            Self::Black => 900,
        }
    }
}

/// The name of a font family, for a text or a part of it. One that is not installed and was not added
/// with [`TextEngine::add_font`](crate::TextEngine::add_font) changes nothing.
///
/// ```
/// use alovira_core::{Font, Mark, TextStyle};
///
/// const POEM: TextStyle = TextStyle::new(18.0).font(Font::new("Georgia"));
/// let chosen = String::from("Comic Sans MS");
/// let word = Mark::font(Font::named(&chosen));
/// assert_eq!(word.font.map(Font::name), Some("Comic Sans MS"));
/// assert_ne!(POEM.font, word.font);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Font(&'static str);

impl Font {
    /// A name that is written in the program.
    pub const fn new(name: &'static str) -> Self {
        Self(name)
    }

    /// A name that is only known while the program runs, such as from a setting. Each different name
    /// stays in memory until the program ends.
    pub fn named(name: &str) -> Self {
        static NAMES: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());
        // Nothing in here leaves the set half done.
        let mut names = NAMES.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(known) = names.get(name) {
            return Self(known);
        }
        let new: &'static str = Box::leak(name.into());
        names.insert(new);
        Self(new)
    }

    /// The name.
    pub const fn name(self) -> &'static str {
        self.0
    }
}

/// Where the lines of a text stand beside each other. They have the width at which the text wraps, or
/// that of the longest line where it does not wrap.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TextAlign {
    /// At the side from which the text is read: the left, or the right for Arabic and Hebrew.
    #[default]
    Start,
    /// In the middle.
    Center,
    /// At the other side.
    End,
    /// From one side to the other, with wider spaces. The last line of a paragraph stays as it is,
    /// and so does text without spaces.
    Justify,
}

/// Something that a font can do when it is asked for it, by the four letters that OpenType has for it.
/// A font without it shows the text as usual.
///
/// ```
/// use alovira_core::{FontFeature, TextStyle};
///
/// // Digits of the same width, and a zero with a line through it.
/// const PRICES: &[FontFeature] = &[FontFeature::TABULAR_DIGITS, FontFeature::on(b"zero")];
/// let style = TextStyle::new(14.0).features(PRICES);
/// assert_eq!(style.features.len(), 2);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FontFeature {
    pub(super) tag: [u8; 4],
    pub(super) value: u32,
}

impl FontFeature {
    /// Digits that all have the same width, so that numbers below each other line up.
    pub const TABULAR_DIGITS: Self = Self::on(b"tnum");
    /// Small capitals in the place of small letters.
    pub const SMALL_CAPS: Self = Self::on(b"smcp");
    /// Fractions such as 1/2 as one sign.
    pub const FRACTIONS: Self = Self::on(b"frac");
    /// Letters such as f and i stay apart.
    pub const NO_LIGATURES: Self = Self::off(b"liga");

    /// Switches something on.
    pub const fn on(tag: &[u8; 4]) -> Self {
        Self::set(tag, 1)
    }

    /// Switches something off that a font does on its own.
    pub const fn off(tag: &[u8; 4]) -> Self {
        Self::set(tag, 0)
    }

    /// Chooses one of several, such as the third form of a letter.
    pub const fn set(tag: &[u8; 4], value: u32) -> Self {
        Self { tag: *tag, value }
    }
}

/// How text looks and what happens when it does not fit.
///
/// ```
/// use alovira_core::{Font, TextAlign, TextStyle, Weight};
///
/// let title = TextStyle::new(32.0).weight(Weight::Black).letter_spacing(-0.02).line_height(1.1);
/// let quote = TextStyle::new(16.0).font(Font::new("Georgia")).italic().align(TextAlign::Center);
/// assert!(quote.italic && title.line_height < quote.line_height);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct TextStyle {
    /// Font size in points.
    pub size: f32,
    /// Thickness of the letters.
    pub weight: Weight,
    /// The font, instead of that of the theme.
    pub font: Option<Font>,
    /// Use a font whose letters all have the same width.
    pub monospace: bool,
    /// Letters that lean to the side.
    pub italic: bool,
    /// Height of a line as a multiple of the font size.
    pub line_height: f32,
    /// More room between letters, as a multiple of the font size, or less below zero. Vowels and tone
    /// marks stay with their letter.
    pub letter_spacing: f32,
    /// Where the lines stand.
    pub align: TextAlign,
    /// What the font does on top of the usual.
    pub features: &'static [FontFeature],
    /// Most lines to show. Text that needs more ends in an ellipsis. Zero means no limit.
    pub max_lines: usize,
}

impl TextStyle {
    /// Height of a line that is not told otherwise.
    pub(crate) const LINE_HEIGHT: f32 = 1.28;

    /// Regular text of a size in points.
    pub const fn new(size: f32) -> Self {
        Self {
            size,
            weight: Weight::Regular,
            font: None,
            monospace: false,
            italic: false,
            line_height: Self::LINE_HEIGHT,
            letter_spacing: 0.0,
            align: TextAlign::Start,
            features: &[],
            max_lines: 0,
        }
    }

    /// Changes the weight.
    pub const fn weight(self, weight: Weight) -> Self {
        Self { weight, ..self }
    }

    /// Uses another font than the rest of the window. It goes before [`TextStyle::monospace`].
    pub const fn font(self, font: Font) -> Self {
        Self { font: Some(font), ..self }
    }

    /// Switches to letters of equal width.
    pub const fn monospace(self) -> Self {
        Self { monospace: true, ..self }
    }

    /// Letters that lean to the side.
    pub const fn italic(self) -> Self {
        Self { italic: true, ..self }
    }

    /// Changes the height of a line, as a multiple of the font size.
    pub const fn line_height(self, line_height: f32) -> Self {
        Self { line_height, ..self }
    }

    /// Changes the room between letters, as a multiple of the font size. 0.05 is a lot already.
    pub const fn letter_spacing(self, letter_spacing: f32) -> Self {
        Self { letter_spacing, ..self }
    }

    /// Chooses where the lines stand.
    pub const fn align(self, align: TextAlign) -> Self {
        Self { align, ..self }
    }

    /// Asks the font for something special.
    pub const fn features(self, features: &'static [FontFeature]) -> Self {
        Self { features, ..self }
    }

    /// Limits the text to some lines and ends it in an ellipsis.
    pub const fn max_lines(self, max_lines: usize) -> Self {
        Self { max_lines, ..self }
    }

    /// [`TextStyle::letter_spacing`] without what the shaper cannot work with.
    pub(super) fn spacing(&self) -> f32 {
        if self.letter_spacing.is_finite() { self.letter_spacing.clamp(-0.5, 10.0) } else { 0.0 }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::super::{Glyph, Mark, Span, TextEngine, TextLayout};
    use super::*;

    const LATIN: Font = Font::new("Alovira Test Latin");
    const THAI: &str = "\u{e01}\u{e33}\u{e25}\u{e31}\u{e07}";

    /// An engine with two fonts: one that only has Latin letters, and one that has Thai.
    fn two_fonts() -> (TextEngine, Font) {
        let latin = include_bytes!("../../tests/fonts/latin.ttf").to_vec();
        let thai = include_bytes!("../../tests/fonts/thai-apple.ttf").to_vec();
        let engine = TextEngine::from_fonts([latin, thai]);
        let names = engine.families();
        assert_eq!(names.len(), 2, "{names:?}");
        let other = names.iter().find(|n| *n != LATIN.name()).expect("two fonts");
        (engine, Font::named(other))
    }

    /// The names of the fonts of all glyphs.
    fn fonts_of(engine: &TextEngine, layout: &TextLayout) -> Vec<String> {
        let name = |g: &Glyph| {
            let face = engine.fonts.db().face(g.font).expect("a face");
            face.families[0].0.clone()
        };
        layout.glyphs.iter().map(name).collect()
    }

    #[test]
    fn names_are_kept_once() {
        let (a, b) = (Font::named("Some Font"), Font::named(&String::from("Some Font")));
        assert!(std::ptr::eq(a.name(), b.name()));
        assert_eq!(a, Font::new("Some Font"));
        assert_ne!(a, Font::named("some font"));
    }

    #[test]
    fn a_text_and_a_part_of_it_have_their_own_font() {
        let (mut e, thai) = two_fonts();
        assert!(e.has_family(LATIN.name()) && !e.has_family("No such font"));
        e.set_family(LATIN.name());
        let style = TextStyle::new(20.0);
        let fonts = |e: &mut TextEngine, text: &str, style: &TextStyle| {
            let l = e.layout(text, style, None);
            fonts_of(e, &l)
        };
        let word = "\u{e01}\u{e32}";
        assert!(fonts(&mut e, word, &style.font(thai)).iter().all(|n| n == thai.name()));
        // A font that is not there changes nothing, and is not taken for another one.
        let missing = Font::new("No such font");
        assert_eq!(fonts(&mut e, "ab", &style.font(missing)), fonts(&mut e, "ab", &style));
        e.set_family(thai.name());
        let l = e.layout_marked("abab", &[Span::new(2..4, Mark::font(LATIN))], &style, None);
        assert_eq!(fonts_of(&e, &l)[2..], [LATIN.name(), LATIN.name()]);
        // The font of a part wins over that of the text, unless it is not there.
        let marked = [Span::new(0..2, Mark::font(missing))];
        let l = e.layout_marked("ab", &marked, &style.font(LATIN), None);
        assert_eq!(fonts_of(&e, &l), [LATIN.name(), LATIN.name()]);
    }

    #[test]
    fn letters_without_a_font_get_the_one_of_the_theme() {
        let (mut e, thai) = two_fonts();
        let fallbacks = ["No such font", thai.name(), LATIN.name()].map(String::from);
        e.follow([Some(LATIN.name()), None], &fallbacks);
        let text = format!("ab {THAI} ab");
        for marks in [vec![], vec![Span::new(1..9, Mark::UNDERLINE)]] {
            let l = e.layout_marked(&text, &marks, &TextStyle::new(20.0), None);
            assert!(l.glyphs.iter().all(|g| g.index != 0), "nothing is missing");
            let names = fonts_of(&e, &l);
            assert_eq!([&names[0], &names[names.len() - 1]], [LATIN.name(); 2]);
            assert!(names.iter().filter(|n| *n == thai.name()).count() >= 4, "{names:?}");
            assert_eq!(l.decorations.len(), marks.len());
        }
        // Another engine for the same window knows them too, and they can be taken away again.
        assert_eq!(e.same_fonts().fallbacks, e.fallbacks);
        e.follow([Some(LATIN.name()), None], &[]);
        assert!(!e.has_fallbacks());
    }

    #[test]
    fn letters_have_room_between_them() {
        let mut e = TextEngine::new();
        let style = TextStyle::new(20.0);
        let plain = e.layout("abc", &style, None);
        let wide = e.layout("abc", &style.letter_spacing(0.1), None);
        // Two gaps, and nothing behind the last letter.
        assert!((wide.size.x - plain.size.x - 4.0).abs() < 0.1, "{} {}", wide.size.x, plain.size.x);
        assert!((wide.caret(3).min.x - wide.size.x).abs() < 0.1);
        // A vowel and a tone mark stay above their letter.
        let far = |style: &TextStyle, e: &mut TextEngine| {
            let l = e.layout("\u{e17}\u{e35}\u{e48}", style, None);
            let first = l.glyphs[0].position.x;
            let x: Vec<f32> = l.glyphs.iter().map(|g| g.position.x - first).collect();
            (x, l.size.x)
        };
        let (near, spaced) = (far(&style, &mut e), far(&style.letter_spacing(0.5), &mut e));
        assert!((near.1 - spaced.1).abs() < 0.1, "one letter has no gaps");
        let same = near.0.iter().zip(&spaced.0).all(|(a, b)| (a - b).abs() < 0.1);
        assert!(same, "{near:?} {spaced:?}");
        // Arabic keeps its right end.
        let text = "\u{645}\u{631}\u{62d}";
        let l = e.layout(text, &style.letter_spacing(0.2), Some(200.0));
        assert!((l.lines[0].rect.max.x - 200.0).abs() < 0.5, "{:?}", l.lines[0].rect);
        for odd in [f32::NAN, f32::INFINITY, -1e9] {
            assert!(e.layout("abc", &style.letter_spacing(odd), Some(50.0)).size.is_finite());
        }
    }

    #[test]
    fn lines_stand_where_the_style_says() {
        let mut e = TextEngine::new();
        let style = TextStyle::new(16.0);
        let hebrew = "\u{5e9}\u{5dc} \u{5d0}\u{5d1}";
        let text = &format!("some words that have to wrap somewhere\nshort\n\n{hebrew}");
        let sides = |e: &mut TextEngine, align: TextAlign, width: Option<f32>| {
            let l = e.layout(text, &style.align(align), width);
            let lines: Vec<_> = l.lines.iter().map(|l| (l.rect.min.x, l.rect.max.x)).collect();
            (lines, l)
        };
        let near = |a: f32, b: f32| (a - b).abs() < 0.05;
        let width = 120.0;
        let (lines, l) = sides(&mut e, TextAlign::Center, Some(width));
        assert!(lines.len() >= 6 && l.size.x == width);
        assert!(lines.iter().all(|(a, b)| near(a + b, width)), "{lines:?}");
        assert!(near(l.caret(0).min.x, lines[0].0), "the caret moves along");
        assert_eq!(l.index_at(l.caret(7).center()), 7);

        let (lines, l) = sides(&mut e, TextAlign::End, Some(width));
        let (last, others) = lines.split_last().expect("lines");
        assert!(others.iter().all(|(_, b)| near(*b, width)), "{lines:?}");
        assert!(near(last.0, 0.0), "the other side of what is read from the right");
        let empty = text.find("\n\n").expect("one") + 1;
        assert!(near(l.caret(empty).min.x, width), "an empty line has its caret there too");

        let (lines, l) = sides(&mut e, TextAlign::Justify, Some(width));
        assert!(near(lines[0].0, 0.0) && near(lines[0].1, width), "{lines:?}");
        let short = l.line_of(text.find("short").expect("one"));
        assert!(lines[short - 1].1 < width - 1.0 && lines[short].1 < width - 1.0, "last lines");
        assert!((lines[lines.len() - 1].1 - width).abs() < 0.5, "Hebrew stays at the right");
        // The wider spaces are part of a selection.
        let selected = l.selection(l.lines[0].start, l.lines[0].end);
        assert_eq!(selected.len(), 1, "{selected:?}");

        // Without a width the longest line is the measure.
        let (lines, l) = sides(&mut e, TextAlign::Center, None);
        assert!(near(lines[0].0, 0.0) && lines[1].0 > 50.0);
        assert!(near(l.size.x, lines[0].1));
    }

    #[test]
    fn lines_with_a_limit_and_marks_are_aligned_too() {
        let mut e = TextEngine::new();
        let style = TextStyle::new(16.0).align(TextAlign::End).max_lines(2);
        let text = "some words that have to wrap somewhere and go on for long";
        let marks = [Span::new(5..10, Mark::UNDERLINE)];
        let l = e.layout_marked(text, &marks, &style, Some(110.0));
        assert_eq!((l.lines.len(), l.decorations.len()), (2, 1));
        assert!(l.lines.iter().all(|l| (l.rect.max.x - 110.0).abs() < 0.05));
        let (line, word) = (l.decorations[0].area, l.selection(5, 10)[0]);
        assert!((line.min.x - word.min.x).abs() < 0.05 && (line.max.x - word.max.x).abs() < 0.05);
    }

    #[test]
    fn small_letters_stand_above_and_below_the_line() {
        let mut e = TextEngine::new();
        let style = TextStyle::new(20.0);
        let plain = e.layout("x2", &style, None);
        for (mark, up) in [(Mark::SUPERSCRIPT, 7.2), (Mark::SUBSCRIPT, -2.8)] {
            let marked = [Span::new(1..2, mark.and(Mark::UNDERLINE))];
            let l = e.layout_marked("x2", &marked, &style, None);
            assert!((l.glyphs[0].position.y - plain.glyphs[0].position.y).abs() < 0.01);
            assert!((l.glyphs[0].position.y - l.glyphs[1].position.y - up).abs() < 0.01);
            assert!((l.glyphs[1].size - 13.6).abs() < 0.01);
            assert_eq!(l.lines[0].rect.height(), plain.lines[0].rect.height());
            let under = l.decorations[0].area.min.y - l.glyphs[1].position.y;
            assert!(under > 0.0 && under < 5.0, "the line moves along");
        }
        let odd = [Span::new(0..1, Mark { raise: Some(f32::NAN), ..Mark::PLAIN })];
        assert!(e.layout_marked("x", &odd, &style, None).glyphs[0].position.is_finite());
    }

    #[test]
    fn every_choice_makes_another_layout() {
        let mut e = TextEngine::new();
        let style = TextStyle::new(16.0);
        let first = e.layout("one 11", &style, None);
        let others = [
            style.font(Font::new("Any")),
            style.italic(),
            style.letter_spacing(0.1),
            style.line_height(2.0),
            style.align(TextAlign::Center),
            style.features(&[FontFeature::TABULAR_DIGITS]),
            style.features(&[FontFeature::SMALL_CAPS]),
            style.weight(Weight::Black),
        ];
        let layouts: Vec<_> = others.iter().map(|s| e.layout("one 11", s, None)).collect();
        for (i, l) in layouts.iter().enumerate() {
            assert!(!Arc::ptr_eq(l, &first), "{i}");
            assert!(layouts[..i].iter().all(|o| !Arc::ptr_eq(l, o)), "{i}");
            assert!(Arc::ptr_eq(l, &e.layout("one 11", &others[i], None)), "{i}");
        }
        assert_eq!(layouts[3].size.y, 32.0);
    }

    /// Not all systems have a font whose digits have widths of their own.
    #[test]
    fn digits_can_have_the_same_width() {
        let mut e = TextEngine::new();
        for name in ["Segoe UI", "Calibri", "Corbel", "Candara", "Constantia"] {
            if !e.has_family(name) {
                continue;
            }
            let style = TextStyle::new(40.0).font(Font::new(name));
            let tabular = style.features(&[FontFeature::TABULAR_DIGITS]);
            let [one, eight] = ["1111", "8888"].map(|t| e.layout(t, &tabular, None).size.x);
            assert!((one - eight).abs() < 0.1, "{name}: {one} {eight}");
        }
    }
}
