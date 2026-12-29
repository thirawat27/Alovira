//! Where words end, also in scripts that put no spaces between them.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;
use std::sync::OnceLock;

use cosmic_text::LayoutGlyph;
use icu_segmenter::{LineSegmenter, LineSegmenterBorrowed};
use unicode_segmentation::UnicodeSegmentation;

use super::mark::Span;

/// A space without a width. The shaper may start a new line behind it.
pub(super) const BREAK: char = '\u{200b}';
const WIDTH: usize = BREAK.len_utf8();

/// Letters of Thai, Lao, Burmese and Khmer, whose words follow each other without spaces.
const fn is_unspaced(c: char) -> bool {
    matches!(c,
        '\u{e01}'..='\u{e3a}' | '\u{e40}'..='\u{e4e}' | '\u{e81}'..='\u{ece}' | '\u{edc}'..='\u{edf}'
        | '\u{1000}'..='\u{103f}' | '\u{1050}'..='\u{108f}' | '\u{109a}'..='\u{109f}'
        | '\u{a9e0}'..='\u{a9ef}' | '\u{a9fa}'..='\u{a9fe}' | '\u{aa60}'..='\u{aa7f}'
        | '\u{1780}'..='\u{17d3}' | '\u{17d7}' | '\u{17dc}'..='\u{17dd}')
}

/// Signs that belong to the word before them: those of Thai, Lao and Khmer that repeat or shorten it.
const fn clings(c: char) -> bool {
    matches!(c, '\u{e2f}' | '\u{e46}' | '\u{eaf}' | '\u{ec6}' | '\u{17d7}')
}

fn segmenter() -> &'static LineSegmenterBorrowed<'static> {
    static WORDS: OnceLock<LineSegmenterBorrowed<'static>> = OnceLock::new();
    WORDS.get_or_init(|| LineSegmenter::new_lstm(Default::default()))
}

/// The next letters without spaces from `at` on.
fn next_run(text: &str, at: usize) -> Option<Range<usize>> {
    // Every letter of these scripts begins with one of these bytes, which other texts rarely have.
    let bytes = text.as_bytes().get(at..)?;
    let near = at + bytes.iter().position(|b| matches!(b, 0xe0 | 0xe1 | 0xea))?;
    let start = near + text.get(near..)?.find(is_unspaced)?;
    let len = text[start..].find(|c| !is_unspaced(c)).unwrap_or(text.len() - start);
    Some(start..start + len)
}

/// The words that were found last. Looking for them is slow, and of a text that somebody writes only one part
/// is new with each key.
#[derive(Default)]
struct Known {
    new: HashMap<Box<str>, Rc<[usize]>>,
    /// Those from before, which are forgotten unless somebody asks for them again.
    old: HashMap<Box<str>, Rc<[usize]>>,
    /// Bytes of the new ones.
    size: usize,
}

impl Known {
    /// Of texts, in bytes. There are up to twice as many.
    const MOST: usize = 256 << 10;

    fn get(&mut self, run: &str) -> Rc<[usize]> {
        if let Some(places) = self.new.get(run) {
            return places.clone();
        }
        let places = self.old.remove(run).unwrap_or_else(|| {
            let mut places = Vec::new();
            find(run, &mut places);
            places.into()
        });
        if self.size + run.len() > Self::MOST {
            self.old = std::mem::take(&mut self.new);
            self.size = 0;
        }
        self.size += run.len();
        self.new.insert(run.into(), places.clone());
        places
    }
}

/// Adds the places between the words of letters without spaces, moved by `base`.
fn cut(run: &str, base: usize, out: &mut Vec<usize>) {
    thread_local!(static KNOWN: RefCell<Known> = RefCell::default());
    let places = KNOWN.with_borrow_mut(|k| k.get(run));
    out.extend(places.iter().map(|i| base + i));
}

/// Finds the places between the words.
fn find(run: &str, out: &mut Vec<usize>) {
    /// Finding words takes time that grows with the length, and nobody writes this much in one.
    const MOST: usize = 6000;
    let mut from = 0;
    while from < run.len() {
        let end = run.floor_char_boundary((from + MOST).min(run.len()));
        let part = &run[from..end];
        let inside = |i: &usize| *i > 0 && *i < part.len();
        let places = segmenter().segment_str(part).filter(inside);
        out.extend(places.filter(|i| !part[*i..].starts_with(clings)).map(|i| from + i));
        from = end;
    }
}

/// A text with a place for a line break between all words that have no space there.
pub(super) struct Breaks {
    text: String,
    /// Where one was put, in bytes of the original text.
    at: Vec<usize>,
}

impl Breaks {
    /// `None` for a text that needs none.
    pub fn find(text: &str) -> Option<Self> {
        let (mut at, mut from) = (Vec::new(), 0);
        while let Some(run) = next_run(text, from) {
            cut(&text[run.clone()], run.start, &mut at);
            from = run.end;
        }
        if at.is_empty() {
            return None;
        }
        let mut new = String::with_capacity(text.len() + WIDTH * at.len());
        let mut from = 0;
        for i in &at {
            new.push_str(&text[from..*i]);
            new.push(BREAK);
            from = *i;
        }
        new.push_str(&text[from..]);
        Some(Self { text: new, at })
    }

    /// The text with them.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Where a byte of the original text is in the new one, behind a break that was put there.
    pub fn to_new(&self, i: usize) -> usize {
        i + WIDTH * self.at.partition_point(|at| *at <= i)
    }

    /// Where a byte of the new text was in the original one.
    fn to_old(&self, i: usize) -> usize {
        // The new places grow with the number of those before them, so they are sorted as well.
        let (mut low, mut high) = (0, self.at.len());
        while low < high {
            let middle = (low + high) / 2;
            if self.at[middle] + WIDTH * (middle + 1) <= i {
                low = middle + 1
            } else {
                high = middle
            }
        }
        let old = i - WIDTH * low;
        self.at.get(low).map_or(old, |at| old.min(*at))
    }

    /// Whether the break that was put at a byte of the new text begins there.
    fn is_ours(&self, i: usize) -> bool {
        let old = self.to_old(i);
        self.at.binary_search(&old).is_ok_and(|n| old + WIDTH * n == i)
    }

    /// The same marks in the new text.
    pub fn spans(&self, parts: &[Span]) -> Vec<Span> {
        let moved = |r: &Range<usize>| self.to_new(r.start)..self.to_new(r.end);
        parts.iter().map(|p| Span { range: moved(&p.range), ..p.clone() }).collect()
    }

    /// Takes the breaks out of a line again. Its paragraph starts at `new` in the text with them, and at
    /// `old` in the original one. Returns how much shorter the line is.
    pub fn take_out(&self, glyphs: &mut Vec<LayoutGlyph>, new: usize, old: usize) -> f32 {
        let ours: Vec<(f32, f32)> =
            glyphs.iter().filter(|g| self.is_ours(new + g.start)).map(|g| (g.x, g.w)).collect();
        let mut less = 0.0;
        glyphs.retain(|g| !self.is_ours(new + g.start));
        if ours.iter().any(|(_, w)| *w != 0.0) {
            less = ours.iter().map(|(_, w)| w).sum();
            for g in glyphs.iter_mut() {
                g.x -= ours.iter().filter(|(x, _)| *x < g.x).map(|(_, w)| w).sum::<f32>();
            }
        }
        for g in glyphs {
            g.start = self.to_old(new + g.start) - old;
            g.end = self.to_old(new + g.end) - old;
        }
        less
    }
}

/// The words and what stands between them, each with its place.
fn pieces(text: &str) -> impl Iterator<Item = (Range<usize>, bool)> {
    let mut out: Vec<(Range<usize>, bool)> = Vec::new();
    let mut other = |part: Range<usize>| {
        out.extend(text[part.clone()].split_word_bound_indices().map(|(i, w)| {
            let start = part.start + i;
            (start..start + w.len(), w.contains(char::is_alphanumeric))
        }));
    };
    let (mut from, mut words) = (0, Vec::new());
    while let Some(run) = next_run(text, from) {
        other(from..run.start);
        let mut at = Vec::new();
        cut(&text[run.clone()], run.start, &mut at);
        let starts = [run.start].into_iter().chain(at.iter().copied());
        words.extend(starts.zip(at.iter().copied().chain([run.end])).map(|(a, b)| (a..b, true)));
        from = run.end;
    }
    other(from..text.len());
    out.append(&mut words);
    out.sort_by_key(|(r, _)| r.start);
    out.into_iter()
}

/// The paragraph around a byte. Looking for words in all of a long text would make every key slow.
fn paragraph(text: &str, at: usize) -> Range<usize> {
    let start = text[..at].rfind('\n').map_or(0, |i| i + 1);
    start..text[at..].find('\n').map_or(text.len(), |i| at + i)
}

/// Where the word before a byte begins, or 0.
pub fn word_before(text: &str, at: usize) -> usize {
    let mut end = at;
    loop {
        let line = paragraph(text, end);
        let words =
            pieces(&text[line.clone()]).filter(|(r, word)| *word && line.start + r.start < at);
        match words.last() {
            Some((r, _)) => return line.start + r.start,
            None if line.start == 0 => return 0,
            None => end = line.start - 1,
        }
    }
}

/// Where the next word after a byte ends, or the end of the text.
pub fn word_after(text: &str, at: usize) -> usize {
    let mut start = at;
    loop {
        let line = paragraph(text, start);
        match pieces(&text[line.clone()]).find(|(r, word)| *word && line.start + r.end > at) {
            Some((r, _)) => return line.start + r.end,
            None if line.end == text.len() => return line.end,
            None => start = line.end + 1,
        }
    }
}

/// The word at a byte, or the gap between words.
pub fn word_at(text: &str, at: usize) -> Range<usize> {
    let line = paragraph(text, at);
    let last = pieces(&text[line.clone()]).find(|(r, _)| line.start + r.end > at);
    match last {
        Some((r, _)) => line.start + r.start..line.start + r.end,
        // Behind the last letter of a line, which is its break or the end of the text.
        None if line.end < text.len() => line.end..line.end + 1,
        None => pieces(&text[line.clone()])
            .last()
            .map_or(at..at, |(r, _)| line.start + r.start..line.start + r.end),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<&str> {
        pieces(text).filter(|p| p.1).map(|(r, _)| &text[r]).collect()
    }

    #[test]
    fn words_without_spaces_are_found() {
        let thai = "ขนมปังของเราต้องหมักไว้หนึ่งคืน";
        let parts = ["ขนมปัง", "ของ", "เรา", "ต้อง", "หมัก", "ไว้", "หนึ่ง", "คืน"];
        assert_eq!(words(thai), parts);
        assert_eq!(words("ภาษาไทย ABC ดี"), ["ภาษา", "ไทย", "ABC", "ดี"]);
        assert_eq!(words("ต่างๆ"), ["ต่างๆ"], "a sign that repeats stays with its word");
        for text in ["ພາສາລາວ", "ខ្ញុំចូលចិត្តភាសាខ្មែរ", "မြန်မာဘာသာ"]
        {
            assert!(words(text).len() > 1, "{:?}", words(text));
        }
    }

    #[test]
    fn known_words_are_the_same_and_do_not_grow_without_end() {
        let mut known = Known::default();
        let first = known.get("ขนมปังของเรา");
        assert_eq!(first, known.get("ขนมปังของเรา"));
        for i in 0..3000 {
            let run = "ก".repeat(i % 600) + "ขนมปัง";
            assert_eq!(known.get(&run), known.get(&run));
            assert!(known.size <= Known::MOST);
        }
        assert_eq!(first, known.get("ขนมปังของเรา"));
    }

    #[test]
    fn places_go_both_ways() {
        let text = "ab ขนมปังของเรา cd\nหนึ่งคืน";
        let b = Breaks::find(text).unwrap();
        for (i, c) in text.char_indices() {
            let new = b.to_new(i);
            assert!(b.text()[new..].starts_with(c), "{i}");
            assert_eq!(b.to_old(new), i);
            assert!(!b.is_ours(new));
        }
        let ours = b.text().match_indices(BREAK).filter(|(i, _)| b.is_ours(*i)).count();
        assert_eq!(ours, b.at.len());
        assert!(Breaks::find("nothing to do here, à la carte").is_none());
        assert!(Breaks::find("ที่").is_none());
    }

    #[test]
    fn the_caret_goes_from_word_to_word() {
        let text = "ขนมปังของเรา ok\n\nx";
        let at = |s: &str| text.find(s).unwrap();
        assert_eq!(word_after(text, 0), at("ของ"));
        assert_eq!(word_after(text, at("ของ")), at("เรา"));
        assert_eq!(word_before(text, at("เรา")), at("ของ"));
        assert_eq!(word_before(text, at("ok")), at("เรา"));
        assert_eq!(word_before(text, text.len() - 1), at("ok"), "over empty lines");
        assert_eq!(word_after(text, at("\n")), text.len());
        assert_eq!((word_before(text, 0), word_after(text, text.len())), (0, text.len()));
        assert_eq!(&text[word_at(text, at("ของ") + 3)], "ของ");
        assert_eq!(&text[word_at(text, text.len())], "x");
        assert_eq!(word_at("", 0), 0..0);
    }
}
