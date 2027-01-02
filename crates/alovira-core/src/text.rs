//! Text: finding fonts, shaping, wrapping, measuring and turning glyphs into pixels.

mod cache;
mod edit;
mod fonts;
mod glyph;
mod layout;
mod mark;
mod shape;
mod style;
mod system;
mod words;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use cosmic_text::{Buffer, FontSystem, SwashCache, fontdb};

use self::cache::{Cached, LayoutLook};
use self::edit::Long;
pub use self::glyph::{Glyph, GlyphImage, GlyphKey};
pub use self::layout::{TextLayout, TextLine};
pub use self::mark::{Mark, Span};
pub use self::style::{Font, FontFeature, TextAlign, TextStyle, Weight};
#[doc(hidden)]
pub use self::words::{word_after, word_at, word_before};
use crate::id::{IdHasher, IdMap};

/// Which font a part of a text gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Family {
    /// That of the theme, for text or for code.
    Usual { monospace: bool },
    /// One that is there.
    Named(Font),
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
    /// Bytes of text whose words the shaper remembers.
    shaped: usize,
    /// Bytes of all text that was ever shaped.
    shaped_ever: u64,
    /// Texts are laid out for something that is shown in a mirror. Their letters stay as they are, and the
    /// places of carets and areas are told as they are in front of it.
    pub(crate) mirrored: bool,
    /// The last one is the newest.
    long: Vec<Long>,
    /// Physical pixels per point.
    pixels: f32,
    /// By how much of its length a text gets longer.
    longer: f32,
    family: Option<String>,
    mono_family: Option<String>,
    /// The fonts that the theme wants, for text and for code, and how many there were when they were
    /// looked for.
    asked: [Option<(String, usize)>; 2],
    /// Which of them it got, and what they replaced.
    given: [Option<String>; 2],
    usual: [Option<String>; 2],
    /// The weights that the two families have, once they are known.
    weights: [Option<Vec<(f32, f32)>>; 2],
    /// The weights of the fonts that texts and parts of them asked for. `None` is not there.
    named: HashMap<Font, Option<Vec<(f32, f32)>>>,
    /// What the theme wants for letters that the font of a text lacks, the best first.
    fallbacks: Vec<Font>,
    /// Which of these a letter gets in the place of a font.
    chosen: HashMap<(Family, Box<str>), Option<Font>>,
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
            shaped: 0,
            shaped_ever: 0,
            mirrored: false,
            long: Vec::new(),
            family: None,
            mono_family: None,
            asked: [None, None],
            given: [None, None],
            usual: [None, None],
            weights: [None, None],
            named: HashMap::new(),
            fallbacks: Vec::new(),
            chosen: HashMap::new(),
            pixels: 1.0,
            longer: 0.0,
            frame: 0,
            now: 0.0,
            retention: (240, 30.0),
        };
        engine.family = engine.first_installed(Self::FAMILIES);
        engine.mono_family = engine.first_installed(Self::MONO_FAMILIES);
        engine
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
        let long = (self.longer > 0.0).then(|| longer(text, style, self.longer)).flatten();
        let text = long.as_deref().unwrap_or(text);
        let parts = mark::parts(text, spans);
        let look = LayoutLook::new(style, width, self.mirrored);
        let hash = look.hash(text, &parts);
        let plain = parts.is_empty();
        let watched = plain && Self::can_be_edited(text, style);
        // While a window changes its size, most texts have room in their lines before and after.
        let can_share = style.align == TextAlign::Start && !self.mirrored && !watched;
        let room = width.filter(|_| can_share);
        if let Some(w) = room
            && let Some(layout) = self.find(text, &parts, look.with_room(), hash)
            && layout.has_room_in(w)
        {
            return layout;
        }
        if let Some(layout) = self.find(text, &parts, look, hash) {
            return layout;
        }
        let edited = if plain { self.shape_edited(text, style, width) } else { None };
        let mut layout = edited.unwrap_or_else(|| self.shape(text, &parts, style, width));
        // Glyph 0 stands for a character that the font does not have.
        if layout.glyphs.iter().any(|g| g.index == 0) && self.find_missing(text) {
            layout = self.shape(text, &parts, style, width);
        }
        let layout = Arc::new(layout);
        if watched {
            if self.long.len() == Self::MOST_LONG {
                self.long.remove(0);
            }
            let (layout, mirrored) = (Arc::downgrade(&layout), self.mirrored);
            self.long.push(Long { layout, style: *style, width, mirrored });
        }
        self.kept += layout.bytes();
        let look =
            if room.is_some_and(|w| layout.has_room_in(w)) { look.with_room() } else { look };
        let marks = parts.iter().map(|p| (p.range.end, p.mark.bits(), p.mark.font)).collect();
        let (used, time) = (self.frame, self.now);
        let cached = Cached { layout: layout.clone(), look, marks, used, time };
        if let Some(old) = self.cache.insert(look.key_from(hash), cached) {
            self.kept = self.kept.saturating_sub(old.layout.bytes());
        }
        layout
    }

    /// Looks for a layout that was made before, and keeps it for longer.
    fn find(
        &mut self,
        text: &str,
        parts: &[Span],
        look: LayoutLook,
        hash: IdHasher,
    ) -> Option<Arc<TextLayout>> {
        let c = self.cache.get_mut(&look.key_from(hash)).filter(|c| c.is_of(text, parts, look))?;
        (c.used, c.time) = (self.frame, self.now);
        Some(c.layout.clone())
    }
}

/// Whether a paragraph is read from the right, which its first letter tells that has a side.
#[doc(hidden)]
pub fn reads_from_right(paragraph: &str) -> bool {
    let from_right = |c: char| {
        // Hebrew, Arabic and their neighbors, their other forms, and the old scripts of the region.
        matches!(c, '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{fefc}')
            || matches!(c, '\u{10800}'..='\u{10fff}' | '\u{1e800}'..='\u{1efff}')
    };
    paragraph.chars().find(|c| c.is_alphabetic()).is_some_and(from_right)
}

/// Stands before what was added to a text. It has no width and is not seen.
pub(crate) const ADDED: char = '\u{2060}';

/// A label that is longer by a share, as it may be in another language. Numbers, code and whole
/// paragraphs stay as they are.
fn longer(text: &str, style: &TextStyle, share: f32) -> Option<String> {
    let letters = text.chars().filter(|c| c.is_alphabetic()).count();
    if style.monospace || !(3..200).contains(&letters) || text.contains('\n') {
        return None;
    }
    let more = (letters as f32 * share).ceil() as usize;
    let words = text.chars().filter(|c| c.is_alphanumeric() || *c == ' ');
    let more: String = words.cycle().take(more).collect();
    Some(format!("{text}{ADDED}{}", more.to_lowercase().trim_end()))
}

impl TextEngine {
    /// Makes every label longer by a share of its length, to see whether there is room for other
    /// languages. German needs about 0.35 more than English.
    pub fn set_longer(&mut self, share: f32) {
        self.longer = if share.is_finite() { share.clamp(0.0, 3.0) } else { 0.0 };
    }

    /// The text without what [`TextEngine::set_longer`] added.
    pub fn without_added(text: &str) -> &str {
        text.split(ADDED).next().unwrap_or(text)
    }
}

#[cfg(test)]
mod tests {
    use super::fonts::{is_emoji, near_weight};
    use super::*;
    use crate::color::Color;
    use crate::geometry::Vec2;

    #[test]
    fn decorations_are_as_large_as_their_letters() {
        let mut t = TextEngine::new();
        for scale in [f32::NAN, f32::INFINITY, 1e9, -2.0] {
            let mark = Mark::scale(scale).and(Mark::UNDERLINE);
            let style = TextStyle::new(14.0);
            let l = t.layout_marked("word", &[Span::new(0..4, mark)], &style, None);
            let area = l.decorations[0].area;
            assert!(area.min.is_finite() && area.max.is_finite(), "{scale}: {area:?}");
            let most = (l.glyphs[0].size * 0.075).max(1.0) * 1.01;
            // Numbers this large are not exact.
            assert!(area.height() <= most + 0.1, "{scale}: {area:?}");
        }
    }
    use crate::geometry::{Rect, vec2};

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

    /// Otherwise the shaper reads all of them again for every new weight.
    #[test]
    fn usual_fonts_stay_open() {
        let engine = TextEngine::new();
        for fonts in [&engine, &engine.same_fonts()] {
            let closed = |f: &&fontdb::FaceInfo| matches!(f.source, fontdb::Source::File(_));
            let closed: Vec<_> = fonts.fonts.db().faces().filter(closed).collect();
            assert!(closed.is_empty(), "{closed:?}");
        }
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

    /// Thai puts no spaces between words, and the shaper alone would cut them anywhere.
    #[test]
    fn thai_wraps_between_words() {
        let mut t = TextEngine::new();
        let text = "ขนมปังของเราต้องหมักไว้หนึ่งคืน ก่อนเข้าเตาอบ 4 นาที";
        let marks = [Span::new(0.."ขนมปังของ".len(), Mark::UNDERLINE)];
        let ends = [
            "ขนมปัง",
            "ของ",
            "เรา",
            "ต้อง",
            "หมัก",
            "ไว้",
            "หนึ่ง",
            "คืน",
            "ก่อน",
            "เข้า",
            "เตา",
            "อบ",
            "4",
            "นาที",
        ];
        for marks in [&[][..], &marks] {
            for spacing in [0.0, 0.1] {
                let style = BODY.letter_spacing(spacing);
                let whole = t.layout_marked(text, marks, &style, None);
                for width in [60.0, 75.0, 90.0, 120.0, 200.0, 900.0] {
                    let l = t.layout_marked(text, marks, &style, Some(width));
                    let mut last = 0;
                    for line in &l.lines {
                        let part = text[line.start..line.end].trim_end();
                        assert!(ends.iter().any(|e| part.ends_with(e)), "{width}: {part:?}");
                        assert!(line.rect.width() <= width + 0.5, "{width}: {:?}", line.rect);
                        assert!(text[last..line.start].trim().is_empty(), "nothing is left out");
                        last = line.end;
                    }
                    assert_eq!(last, text.len());
                    assert_eq!(l.text(), text);
                }
                let wide = t.layout_marked(text, marks, &style, Some(900.0));
                assert_eq!(wide.glyphs.len(), whole.glyphs.len());
                for (a, b) in wide.glyphs.iter().zip(&whole.glyphs) {
                    assert_eq!(a.index, b.index);
                    let d = (a.position.x - b.position.x).abs();
                    assert!(d < 0.05, "{spacing}: {d}");
                }
            }
        }
        // A word that is wider than the line is still cut, but not between a letter and its marks.
        let l = t.layout("ประชาธิปไตย", &BODY, Some(20.0));
        assert!(l.lines.len() > 2);
    }

    #[test]
    fn thai_fits_into_its_own_width() {
        let mut t = TextEngine::new();
        let text = "ขนมปังของเราต้องหมักไว้หนึ่งคืน";
        // Leelawadee moves some words closer together.
        for name in ["Leelawadee", "Leelawadee UI", "Tahoma", "Noto Sans Thai", "Thonburi"] {
            if !t.has_family(name) {
                continue;
            }
            let style = BODY.font(Font::named(name));
            let whole = t.layout(text, &style, None).size.x;
            let l = t.layout(text, &style, Some(whole));
            assert_eq!(l.lines.len(), 1, "{name}");
            assert!((l.size.x - whole).abs() < 0.05, "{name}: {} {whole}", l.size.x);
        }
    }

    #[test]
    fn all_thai_words_have_one_font() {
        let mut t = TextEngine::new();
        let text = "ขนมปังของเราต้องหมักไว้หนึ่งคืน";
        // A system without a font for them shows boxes, but these also come from one font.
        let has_font = t.layout("ก", &BODY, None).glyphs[0].index != 0;
        for width in [None, Some(60.0), Some(900.0)] {
            let l = t.layout(text, &BODY, width);
            let first = &l.glyphs[0];
            for (i, g) in l.glyphs.iter().enumerate() {
                assert_eq!(g.font, first.font, "{width:?}: letter {i}");
                assert!(!has_font || g.index != 0, "{width:?}: letter {i} is missing");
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

    /// A long text is shaped some paragraphs at a time, which nobody may see.
    #[test]
    fn pieces_of_a_long_text_look_like_all_of_it() {
        let lines = |n: usize| -> String {
            let line = |i: usize| match i % 7 {
                0 => "\n".into(),
                1 => format!("สวัสดีครับ น้ำ {i}\n"),
                2 => format!("\u{5d0}\u{5d1}\u{5d2} {i} abc\n"),
                _ => format!("Line {i} with some words that have to wrap somewhere\n"),
            };
            (0..n).map(line).collect()
        };
        let long = "one line that goes on ".repeat(100);
        let texts = [
            lines(120),
            lines(121).trim_end().to_owned(),
            "\n".repeat(2000),
            format!("{long}\n{long}\n\n{long}"),
            format!("{}\n", "x".repeat(900)),
            format!("{}\nx", "x".repeat(899)),
        ];
        let mut t = TextEngine::new();
        for (n, text) in texts.iter().enumerate() {
            // Some begin or end within a line, one goes over many of them.
            let look = |i: usize| match i % 4 {
                0 => Mark::BOLD.and(Mark::color(Color::RED)),
                1 => Mark::UNDERLINE,
                2 => Mark::scale(1.5),
                _ => Mark::background(Color::BLUE),
            };
            let spans: Vec<_> = (0..text.len() / 97)
                .map(|i| Span::new(97 * i..97 * i + [5, 97, 40][i % 3], look(i)))
                .chain([Span::new(300..1500, Mark::STRIKE)])
                .collect();
            for spans in [&[][..], &spans] {
                let parts = mark::parts(text, spans);
                for width in [None, Some(120.0)] {
                    let at = format!("text {n}, {} marks, {width:?}", spans.len());
                    let pieces = t.shape(text, &parts, &BODY, width);
                    let whole = t.shape_limited(text, &parts, &BODY, width);
                    let near = |a: Rect, b: Rect| {
                        let d = (a.min - b.min).abs().max((a.max - b.max).abs());
                        d.x < 0.01 && d.y < 0.02
                    };
                    assert_eq!(pieces.text, whole.text);
                    assert_eq!(pieces.lines.len(), whole.lines.len(), "{at}");
                    for (a, b) in pieces.lines.iter().zip(&whole.lines) {
                        assert!(near(a.rect, b.rect), "{at}: {:?} {:?}", a.rect, b.rect);
                        assert_eq!((a.start, a.end), (b.start, b.end), "{at}");
                        assert_eq!((&a.glyphs, &a.clusters), (&b.glyphs, &b.clusters), "{at}");
                    }
                    assert_eq!(pieces.glyphs.len(), whole.glyphs.len(), "{at}");
                    for (a, b) in pieces.glyphs.iter().zip(&whole.glyphs) {
                        assert!((a.position - b.position).abs().y < 0.02, "{at}");
                        assert_eq!(Glyph { position: b.position, ..*a }, *b, "{at}");
                    }
                    assert_eq!(pieces.decorations.len(), whole.decorations.len(), "{at}");
                    for (a, b) in pieces.decorations.iter().zip(&whole.decorations) {
                        assert!(near(a.area, b.area), "{at}");
                        assert_eq!((a.color, a.behind), (b.color, b.behind), "{at}");
                    }
                }
            }
        }
    }

    /// A text that has room in its lines is laid out once for all widths, which nobody may see.
    #[test]
    fn texts_look_the_same_whatever_width_they_had_before() {
        let marks = [Span::new(1..3, Mark::BOLD.and(Mark::UNDERLINE))];
        let thai = "ขนมปังของเรา ต้องหมักไว้หนึ่งคืน";
        let hebrew = "\u{5d0}\u{5d1}\u{5d2} \u{5d3}\u{5d4}";
        let texts =
            ["", "word", "one two three", "one \ntwo three\n", "ends in spaces    ", thai, hebrew];
        let styles = [
            BODY,
            BODY.max_lines(1),
            BODY.max_lines(2),
            BODY.letter_spacing(0.1),
            BODY.align(TextAlign::Center),
            BODY.align(TextAlign::End),
        ];
        for mirrored in [false, true] {
            let (mut kept, mut new) = (TextEngine::new(), TextEngine::new());
            (kept.mirrored, new.mirrored) = (mirrored, mirrored);
            for (text, style) in texts.iter().flat_map(|t| styles.iter().map(move |s| (*t, s))) {
                for marks in [&[][..], if text.len() > 3 && text.is_ascii() { &marks } else { &[] }]
                {
                    // Wider and narrower in turns, and close to where the text begins to wrap.
                    let whole = new.layout_marked(text, marks, style, None).size.x;
                    let near = (-4..=6).map(|i| whole + 0.5 * i as f32);
                    for width in near.chain([400.0, 30.0, 401.0, 31.0, whole, 900.0, 60.0]) {
                        new.forget_layouts();
                        let a = kept.layout_marked(text, marks, style, Some(width));
                        let b = new.layout_marked(text, marks, style, Some(width));
                        assert_eq!(a, b, "{text:?} in {width}, {style:?}, mirrored: {mirrored}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_window_that_changes_its_size_shapes_no_text_that_has_room() {
        let mut t = TextEngine::new();
        let texts = ["Basil", "Basil and thyme", "โหระพา กะเพรา"];
        let all = |t: &mut TextEngine, width: f32| {
            for text in texts {
                t.layout(text, &BODY, Some(width));
            }
            t.shaped_bytes()
        };
        let first = all(&mut t, 400.0);
        for width in [500.0, 399.5, 300.0, 800.0] {
            assert_eq!(all(&mut t, width), first);
        }
        assert_eq!(t.cached_layouts(), texts.len());
        assert!(all(&mut t, 40.0) > first, "now they wrap");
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

    /// In a mirror every line starts at the right, and what the layout tells is as it is in front of it.
    #[test]
    fn mirrored_lines_start_at_the_right() {
        let text = "One line that is long enough to wrap\nand a short one";
        for align in [TextAlign::Start, TextAlign::Center, TextAlign::End, TextAlign::Justify] {
            let mut t = TextEngine::new();
            t.mirrored = true;
            let l = t.layout(text, &BODY.align(align), Some(120.0));
            assert!(l.lines.len() > 2);
            for line in &l.lines {
                let left = match align {
                    TextAlign::End => l.size.x - line.rect.width(),
                    TextAlign::Center => 0.5 * (l.size.x - line.rect.width()),
                    _ => 0.0,
                };
                assert!((line.rect.min.x - left).abs() < 0.1, "{align:?} {:?}", line.rect);
                // What is read first is farther from the start, because it stands at the left.
                let (first, last) = (line.x_of(line.start), line.x_of(line.end));
                assert!(first > last, "{align:?}");
                for i in [line.start, line.start + 1, line.start + 3] {
                    let caret = l.caret(i);
                    assert_eq!(l.index_at(vec2(caret.min.x, caret.center().y)), i, "{align:?}");
                }
            }
        }
    }

    #[test]
    fn dots_stay_inside_of_an_aligned_line() {
        for mirrored in [false, true] {
            for align in [TextAlign::Start, TextAlign::End] {
                let mut t = TextEngine::new();
                t.mirrored = mirrored;
                let style = BODY.align(align).max_lines(1);
                let l = t.layout("One more thing that does not fit here", &style, Some(120.0));
                assert!(l.is_shortened() && l.size.x <= 120.5);
                // The dots are about as wide as their letter is high.
                let last = l.glyphs.iter().map(|g| g.position.x).fold(0.0, f32::max);
                assert!(last + 0.4 * BODY.size < l.size.x, "{mirrored} {align:?}: {last}");
            }
        }
    }

    #[test]
    fn mirrored_texts_can_be_edited() {
        let mut t = TextEngine::new();
        t.mirrored = true;
        let mut text = "Some words that fill a line\nand more\n\n".repeat(40);
        t.layout(&text, &BODY, Some(150.0));
        for (at, new) in [(700, "x"), (3, "a much longer piece "), (1100, "\n"), (0, " ")] {
            text.insert_str(at, new);
            let edited = t.layout(&text, &BODY, Some(150.0));
            let mut fresh = TextEngine::new();
            fresh.mirrored = true;
            let fresh = fresh.layout(&text, &BODY, Some(150.0));
            assert_eq!(edited.size, fresh.size);
            for (a, b) in edited.lines.iter().zip(&fresh.lines) {
                assert_eq!((a.start, a.end, a.glyphs.clone()), (b.start, b.end, b.glyphs.clone()));
                assert!((a.rect.min.x - b.rect.min.x).abs() < 0.01);
                assert!((a.x_of(a.start) - b.x_of(b.start)).abs() < 0.01);
            }
        }
    }

    /// The shaper remembers words. A text looks the same whether its words were there before or not.
    #[test]
    fn remembered_words_look_like_new_ones() {
        let texts = [
            "Row 1 with some words",
            "Row 2 with some other words, AV and fi",
            "words with Row 1 some",
            "ขนมปังของเราต้องหมักไว้ 1 คืน",
            "ของเราต้องหมักขนมปัง",
            "مرحبا بالعالم 12 Row",
            "بالعالم مرحبا",
            "漢字 Row 漢字",
            "\u{1F468}\u{200D}\u{1F469} Row",
        ];
        let mut used = TextEngine::new();
        for round in 0..2 {
            for text in texts {
                for style in [BODY, BODY.weight(Weight::Bold), BODY.letter_spacing(0.1)] {
                    // Another width, so that the layout itself is not there already.
                    let width = Some(70.0 + round as f32);
                    let marks = [Span::new(0..text.chars().next().unwrap().len_utf8(), Mark::BOLD)];
                    for marks in [&[][..], &marks] {
                        let old = used.layout_marked(text, marks, &style, width);
                        used.fonts.shape_run_cache = Default::default();
                        used.cache.clear();
                        let new = used.layout_marked(text, marks, &style, width);
                        assert_eq!(*old, *new, "{text}");
                    }
                }
            }
        }
    }

    /// Their memory has a limit, also within one frame.
    #[test]
    fn remembered_words_do_not_fill_the_memory() {
        let mut t = TextEngine::new();
        for i in 0..20_000 {
            t.layout(&format!("Nobody wrote {i} before"), &BODY, None);
            assert!(t.shaped <= TextEngine::MOST_AT_ONCE);
        }
        t.begin_frame(0.0, 1.0);
        assert!(t.shaped <= TextEngine::MOST_SHAPED);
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
        let key = LayoutLook::new(&BODY, None, false).key("another", &[]);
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
        let near = |there: &[(f32, f32)], w| near_weight(there, w).0;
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
            e.follow([Some(name), None], &[]);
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
        e.follow([Some("There is no such font"), None], &[]);
        assert_eq!((e.family.clone(), e.mono_family.clone()), usual, "nothing happens without it");
        // Any other font of this system.
        let names = e.others.faces().chain(e.fonts.db().faces());
        let mut names = names.filter_map(|f| f.families.first().map(|(n, _)| n.clone()));
        let other = names.find(|n| Some(n) != usual.0.as_ref());
        drop(names);
        let Some(name) = other else { return };
        e.follow([Some(&name), Some(&name)], &[]);
        assert_eq!((e.family.as_ref(), e.mono_family.as_ref()), (Some(&name), Some(&name)));
        let mut beside = e.same_fonts();
        for e in [&mut e, &mut beside] {
            e.follow([Some(&name), None], &[]);
            assert_eq!((e.family.as_ref(), &e.mono_family), (Some(&name), &usual.1));
            e.follow([None, None], &[]);
            assert_eq!((e.family.clone(), e.mono_family.clone()), usual);
            // One that is missing leaves nothing of the one before.
            e.follow([Some(&name), None], &[]);
            e.follow([Some("There is no such font"), None], &[]);
            assert_eq!((e.family.clone(), e.mono_family.clone()), usual);
        }
    }

    #[test]
    fn a_font_of_the_theme_may_come_later() {
        let file = include_bytes!("../tests/fonts/latin.ttf").to_vec();
        let mut e = TextEngine::from_fonts([]);
        let name = TextEngine::from_fonts([file.clone()]).families().remove(0);
        for _ in 0..2 {
            e.follow([Some(&name), None], &[]);
            assert_eq!(e.family, None);
        }
        e.add_font(file);
        e.follow([Some(&name), None], &[]);
        assert_eq!(e.family, Some(name));
    }

    /// Android has fonts such as Noto Sans Thai without digits. A program brings the whole one along.
    #[test]
    fn a_font_that_was_added_counts_before_one_of_the_system_with_its_name() {
        let system = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fonts/latin.ttf");
        for near in [true, false] {
            let mut e = TextEngine::from_fonts([]);
            let db = if near { e.fonts.db_mut() } else { &mut e.others };
            db.load_font_file(system).unwrap();
            let names = e.add_font(include_bytes!("../tests/fonts/digits.ttf").to_vec());
            e.follow([Some(&names[0]), None], &[]);
            let layout = e.layout("a1", &BODY, None);
            assert!(layout.glyphs.iter().all(|g| g.index != 0), "{near}");
            assert_eq!(layout.glyphs[0].font, layout.glyphs[1].font);
        }
    }

    /// The fonts of emoji have digits for their key caps, of which nothing is seen on their own.
    #[test]
    fn digits_do_not_come_from_a_font_of_emoji() {
        let mut e = TextEngine::from_fonts([
            include_bytes!("../tests/fonts/emoji.ttf").to_vec(),
            include_bytes!("../tests/fonts/thai-apple.ttf").to_vec(),
            include_bytes!("../tests/fonts/digits.ttf").to_vec(),
        ]);
        e.follow([Some("Alovira Test Thai"), None], &[]);
        for text in ["12", "\u{e01}1 2"] {
            for weight in [Weight::Regular, Weight::Semibold] {
                let layout = e.layout(text, &BODY.weight(weight), None);
                let last = layout.glyphs.last().unwrap();
                assert!(e.rasterize(last.key(2.0)).is_some(), "{text:?} {weight:?}");
            }
        }
        for width in [1.0, 20.0, 60.0] {
            assert!(!e.layout("12 34 56 78", &BODY.max_lines(1), Some(width)).glyphs.is_empty());
        }
        let cap = e.layout("1\u{20e3}", &BODY, None);
        let face = e.fonts.db().face(cap.glyphs[0].font).unwrap();
        assert!(is_emoji(face), "a key cap stays in one piece");
    }

    #[test]
    fn a_better_font_of_the_theme_may_come_later() {
        let latin = include_bytes!("../tests/fonts/latin.ttf").to_vec();
        let thai = include_bytes!("../tests/fonts/thai-apple.ttf").to_vec();
        let name = |f: &Vec<u8>| TextEngine::from_fonts([f.clone()]).families().remove(0);
        let (best, other) = (name(&thai), name(&latin));
        let names = format!("{best}, {other}");
        let mut e = TextEngine::from_fonts([latin]);
        let usual = e.family.clone();
        e.follow([Some(&names), None], &[]);
        assert_eq!(e.family.as_ref(), Some(&other));
        e.add_font(thai);
        e.follow([Some(&names), None], &[]);
        assert_eq!(e.family.as_ref(), Some(&best), "the first that is there counts");
        e.follow([None, None], &[]);
        assert_eq!(e.family, usual);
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

    /// The line before ends where the next one starts. Nothing is drawn behind its end.
    #[test]
    fn lines_that_break_without_a_space_are_decorated_once() {
        let mut t = TextEngine::from_fonts([include_bytes!("../tests/fonts/latin.ttf").to_vec()]);
        let text = "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz";
        let all = [Span::new(0..text.len(), Mark::UNDERLINE)];
        let l = t.layout_marked(text, &all, &BODY, Some(70.0));
        assert!(l.lines.len() > 2 && l.lines[0].end == l.lines[1].start);
        assert_eq!(l.decorations.len(), l.lines.len());
        let second = l.lines[1].start;
        let areas = l.areas(second, second + 2);
        assert_eq!(areas.len(), 1);
        assert_eq!(areas[0].min.y, l.lines[1].rect.min.y);
        assert!(l.areas(second, second).is_empty());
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
    fn a_long_line_of_many_colors_does_not_take_long() {
        let (mut t, mut round) = (TextEngine::new(), 0);
        let much = growth(|n| {
            // Another text every time, or its layout would be known.
            round += 1;
            let text = format!("{round} {}", "some words ".repeat(150 * n));
            let marks = text.match_indices("some");
            let marks: Vec<_> =
                marks.map(|(i, w)| Span::new(i..i + w.len(), Mark::color(Color::RED))).collect();
            let l = t.layout_marked(&text, &marks, &BODY, None);
            assert_eq!(l.glyphs.iter().filter(|g| g.color.is_some()).count(), 4 * 150 * n);
        });
        assert!(much < 2.0 * BY as f64, "{BY} times the text took {much:.0} times as long");
    }

    #[test]
    fn odd_sizes_do_not_panic() {
        let mut t = TextEngine::new();
        for size in [0.0, -3.0, f32::NAN, 1e9] {
            t.layout("x", &TextStyle::new(size), Some(-1.0));
            t.layout_marked("x", &[Span::new(0..1, Mark::scale(size))], &BODY, None);
        }
    }

    #[test]
    fn a_text_knows_that_it_was_shortened() {
        let mut t = TextEngine::new();
        let one = BODY.max_lines(1);
        let whole = t.layout("Assistant", &one, None).size.x;
        assert!(!t.layout("Assistant", &one, Some(whole + 1.0)).is_shortened());
        for less in [2.0, 20.0, 40.0] {
            assert!(t.layout("Assistant", &one, Some(whole - less)).is_shortened(), "{less}");
        }
        assert!(!t.layout("Wait\u{2026}", &one, Some(400.0)).is_shortened(), "its own dots");
        let two = BODY.max_lines(2);
        assert!(t.layout("one two three four five", &two, Some(50.0)).is_shortened());
        assert!(!t.layout("one two", &two, Some(50.0)).is_shortened());
    }

    #[test]
    fn a_limit_of_lines_also_ends_text_with_line_breaks_in_it() {
        let mut t = TextEngine::new();
        let mut look = |text: &str, most: usize, width: Option<f32>| {
            let l = t.layout(text, &BODY.max_lines(most), width);
            let dots = t.layout("\u{2026}", &BODY, None).glyphs[0].index;
            let ends = l.glyphs.last().is_some_and(|g| g.index == dots);
            (l.lines.len(), l.is_shortened(), ends)
        };
        for width in [None, Some(200.0)] {
            for most in [1, 2] {
                let all = look("one\ntwo\r\nthree", most, width);
                assert_eq!(all, (most, true, true), "{most} {width:?}");
            }
            assert_eq!(look("one\n\nthree", 2, width), (2, true, true), "a line with only dots");
            assert_eq!(look("one\n", 1, width), (1, false, false), "nothing is missing");
            assert_eq!(look("one\ntwo", 2, width), (2, false, false));
        }
        assert_eq!(look("one two three\nfour", 1, Some(60.0)), (1, true, true));
        let l = t.layout("one\ntwo", &BODY.max_lines(1), None);
        assert_eq!(l.text(), "one\ntwo", "all of it can be copied");
        assert_eq!((l.lines[0].start, l.lines[0].end), (0, 7), "the dots stand for the rest");
        // The same with a mark.
        let marks = [Span::new(0..3, Mark::color(Color::RED))];
        let dots = t.layout("\u{2026}", &BODY, None).glyphs[0].index;
        for (text, width) in [("one\ntwo", None), ("one two three four five", Some(80.0))] {
            let l = t.layout_marked(text, &marks, &BODY.max_lines(1), width);
            let plain = t.layout(text, &BODY.max_lines(1), width);
            let last = l.glyphs.last().expect("letters");
            assert!(l.is_shortened() && last.index == dots, "{text:?}");
            assert_eq!(l.lines[0].clusters, plain.lines[0].clusters);
            assert_eq!(l.glyphs[0].color, Some(Color::RED));
            if width.is_some() {
                assert_eq!(last.color, None, "they stand for letters without the mark");
            }
        }
        assert_eq!(l.size.y, t.layout("one", &BODY, None).size.y);
        for text in ["one\ntwo", "\u{5d0}\u{5d1}\n\u{5d2}", "\n\nx"] {
            for align in [TextAlign::Center, TextAlign::End, TextAlign::Justify] {
                let l = t.layout(text, &BODY.max_lines(1).align(align), Some(100.0));
                all_that_is_selected_shows(&l);
            }
        }
    }

    /// A file may say that its boldest weight is less than its lightest.
    #[test]
    fn a_font_with_weights_the_wrong_way_around_is_used() {
        assert_eq!(super::fonts::nearest(&[(900.0, 100.0)], 400.0).0, 400);
        assert_eq!(super::fonts::nearest(&[(900.0, 700.0)], 400.0).0, 700);
    }

    #[test]
    fn labels_get_longer_and_numbers_do_not() {
        let mut t = TextEngine::new();
        t.set_longer(0.5);
        let label = t.layout("Settings", &BODY, None);
        assert_eq!(TextEngine::without_added(label.text()), "Settings");
        assert!(label.text().ends_with("sett"));
        assert!(label.glyphs.iter().all(|g| g.index != 0), "the mark has no box");
        assert_eq!(t.layout("1,204", &BODY, None).text(), "1,204");
        t.set_longer(f32::NAN);
        assert_eq!(t.layout("Settings", &BODY, None).text(), "Settings");
    }
}
