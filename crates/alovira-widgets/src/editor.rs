//! What a text field does with text: caret, selection and undo. Knows nothing about drawing.

use std::ops::Range;

use alovira_core::{Mark, Span};
use icu_segmenter::WordSegmenter;
use icu_segmenter::options::WordBreakInvariantOptions;
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

use crate::styled;

/// Word bounds of `text`, and whether each bound is a word rather than a gap.
fn word_bounds(text: &str) -> Vec<(Range<usize>, bool)> {
    let segmenter = WordSegmenter::new_dictionary(WordBreakInvariantOptions::default());
    let mut bounds = Vec::new();
    let mut start = 0;
    for (end, kind) in segmenter.segment_str(text).iter_with_word_type() {
        if end > start {
            bounds.push((start..end, kind.is_word_like()));
            start = end;
        }
    }
    bounds
}

/// How far a key moves the caret.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Step {
    Letter,
    Word,
}

/// What an edit was, to undo typing in words rather than in letters.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Edit {
    Insert,
    Delete,
    Other,
}

/// A text of the history. Only the newest one is whole, because long texts would fill the memory
/// otherwise.
#[derive(Clone, Debug)]
enum Kept {
    Whole(String),
    /// What differs from the text that came next: bytes that are the same at the start and at the
    /// end, and what was between them.
    Part {
        head: usize,
        tail: usize,
        middle: Box<str>,
    },
}

impl Kept {
    /// The part of `text` that is not in `next`.
    fn part(text: &str, next: &str) -> Self {
        let common = |a: &mut dyn Iterator<Item = (u8, u8)>| a.take_while(|(a, b)| a == b).count();
        let mut head = common(&mut text.bytes().zip(next.bytes()));
        while !text.is_char_boundary(head) || !next.is_char_boundary(head) {
            head -= 1;
        }
        let (a, b) = (&text[head..], &next[head..]);
        let mut tail = common(&mut a.bytes().rev().zip(b.bytes().rev()));
        while !a.is_char_boundary(a.len() - tail) || !b.is_char_boundary(b.len() - tail) {
            tail -= 1;
        }
        Self::Part { head, tail, middle: a[..a.len() - tail].into() }
    }

    /// The whole text, where `next` is the one that came next.
    fn whole(self, next: &str) -> String {
        match self {
            Self::Whole(text) => text,
            Self::Part { head, tail, middle } => {
                [&next[..head], &*middle, &next[next.len() - tail..]].concat()
            }
        }
    }
}

#[derive(Clone, Debug)]
struct Snapshot {
    text: Kept,
    marks: Vec<Span>,
    caret: usize,
    anchor: usize,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Editor {
    /// Byte of the caret.
    pub caret: usize,
    /// Byte of the other end of the selection.
    pub anchor: usize,
    /// How parts of the text look. Nothing for plain text.
    pub marks: Vec<Span>,
    /// How the next letter looks, when that was chosen without a selection.
    typing: Option<Mark>,
    /// Text as this editor left it, to notice changes by the program.
    known: String,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    last: Option<(Edit, f64, usize)>,
}

impl Editor {
    const MOST_STEPS: usize = 200;
    const PAUSE: f64 = 1.2;

    pub fn selection(&self) -> Range<usize> {
        self.caret.min(self.anchor)..self.caret.max(self.anchor)
    }

    /// Moves the caret. The selection grows when `extend` is set and is dropped otherwise.
    pub fn go(&mut self, to: usize, extend: bool) {
        self.caret = to;
        self.typing = None;
        if !extend {
            self.anchor = to;
        }
    }

    /// Fits caret and history to a text that the program may have changed.
    pub fn sync(&mut self, text: &str, marks: &[Span]) {
        if self.known != text || self.marks != marks {
            self.known = text.into();
            self.marks = marks.into();
            self.undo.clear();
            self.redo.clear();
            self.last = None;
        }
        for i in [&mut self.caret, &mut self.anchor] {
            *i = (*i).min(text.len());
            while !text.is_char_boundary(*i) {
                *i -= 1;
            }
        }
    }

    pub fn before(text: &str, at: usize, step: Step) -> usize {
        match step {
            Step::Letter => text[..at].grapheme_indices(true).next_back().map_or(0, |(i, _)| i),
            Step::Word => word_bounds(text)
                .into_iter()
                .rev()
                .find(|(range, word)| *word && range.start < at)
                .map_or(0, |(range, _)| range.start),
        }
    }

    pub fn after(text: &str, at: usize, step: Step) -> usize {
        match step {
            Step::Letter => at + text[at..].graphemes(true).next().map_or(0, str::len),
            Step::Word => word_bounds(text)
                .into_iter()
                .find(|(range, word)| *word && range.end > at)
                .map_or(text.len(), |(range, _)| range.end),
        }
    }

    /// Start and end of the line between line breaks.
    pub fn line(text: &str, at: usize) -> Range<usize> {
        let start = text[..at].rfind('\n').map_or(0, |i| i + 1);
        let end = text[at..].find('\n').map_or(text.len(), |i| at + i);
        start..end
    }

    /// Selects the word, or the gap between words, at the caret.
    pub fn select_word(&mut self, text: &str) {
        let mut range = 0..0;
        for (part, _) in word_bounds(text) {
            range = part;
            if self.caret < range.end {
                break;
            }
        }
        (self.anchor, self.caret) = (range.start, range.end);
    }

    /// Selects the line between line breaks at the caret.
    pub fn select_line(&mut self, text: &str) {
        let line = Self::line(text, self.caret);
        (self.anchor, self.caret) = (line.start, line.end);
    }

    /// Extends a selection of words so that it also covers the word at `at`.
    pub fn extend_words(&mut self, text: &str, from: Range<usize>, at: usize) {
        let mut here = Self { caret: at.min(text.len()), ..Self::default() };
        here.select_word(text);
        self.cover(from, here.selection(), at);
    }

    /// Extends a selection of lines so that it also covers the line at `at`.
    pub fn extend_lines(&mut self, text: &str, from: Range<usize>, at: usize) {
        self.cover(from, Self::line(text, at.min(text.len())), at);
    }

    /// Keeps `from` and `now` in one selection, with the caret on the side of `at`.
    fn cover(&mut self, from: Range<usize>, now: Range<usize>, at: usize) {
        if at < from.start {
            (self.anchor, self.caret) = (from.end, now.start);
        } else {
            (self.anchor, self.caret) = (from.start, now.end.max(from.end));
        }
    }

    /// How the next letter will look: like the one before it, unless something else was chosen.
    /// What replaces a selection looks like the beginning of that.
    fn next_mark(&self, part: &Range<usize>) -> Mark {
        self.typing.unwrap_or_else(|| match part.start {
            _ if self.marks.is_empty() => Mark::PLAIN,
            start if !part.is_empty() => styled::mark_at(&self.marks, start),
            0 => Mark::PLAIN,
            start => styled::mark_at(&self.marks, start - 1),
        })
    }

    /// Whether the selection has a mark, or the next letter when nothing is selected.
    pub fn has_mark(&self, text: &str, mark: Mark) -> bool {
        let part = self.selection();
        if part.is_empty() {
            styled::has(self.next_mark(&part), mark)
        } else {
            styled::all_have(text, &self.marks, &part, mark)
        }
    }

    /// Gives the selection a mark or takes it away. Without a selection that counts for what is
    /// typed next.
    pub fn toggle_mark(&mut self, text: &str, mark: Mark) {
        let part = self.selection();
        if part.is_empty() {
            self.typing = Some(styled::toggled(self.next_mark(&part), mark));
            return;
        }
        self.remember(text);
        styled::toggle(text, &mut self.marks, part, mark);
        self.last = None;
    }

    /// Gives a part of the text these marks, which belong to a copy of it.
    pub fn restyle(&mut self, text: &str, at: usize, marks: &[Span]) {
        let moved = marks.iter().map(|s| Span::new(s.range.start + at..s.range.end + at, s.mark));
        let all: Vec<Span> = self.marks.drain(..).chain(moved).collect();
        self.marks = Span::separate(text, &all);
        self.marks.retain(|s| s.mark != Mark::PLAIN);
        self.typing = None;
    }

    /// The marks of a part of the text, for a copy of it.
    pub fn marks_in(&self, part: &Range<usize>) -> Vec<Span> {
        let inside = |s: &Span| {
            let (from, to) = (s.range.start.max(part.start), s.range.end.min(part.end));
            (from < to).then(|| Span::new(from - part.start..to - part.start, s.mark))
        };
        self.marks.iter().filter_map(inside).collect()
    }

    /// Makes the next letters plain, whatever is around them.
    pub fn type_plain(&mut self) {
        self.typing = Some(Mark::PLAIN);
    }

    /// The marks of the text with something else in place of a part.
    pub fn marks_with(&self, new: &str, part: &Range<usize>, len: usize) -> Vec<Span> {
        let mut marks = self.marks.clone();
        styled::replaced(new, &mut marks, part, len, self.next_mark(part));
        marks
    }

    /// Keeps the text as it is, to come back to it.
    fn remember(&mut self, text: &str) {
        if self.undo.len() == Self::MOST_STEPS {
            self.undo.remove(0);
        }
        let now = self.snapshot(text);
        Self::push(&mut self.undo, now, text);
        self.redo.clear();
    }

    /// Replaces a part of the text.
    pub fn replace(&mut self, text: &mut String, part: Range<usize>, with: &str, time: f64) {
        if part.is_empty() && with.is_empty() {
            return;
        }
        let edit = if with.is_empty() && part.len() <= 4 {
            Edit::Delete
        } else if part.is_empty() && with != "\n" && with.graphemes(true).count() == 1 {
            Edit::Insert
        } else {
            Edit::Other
        };
        let merges = edit != Edit::Other
            && !self.undo.is_empty()
            && self.last.is_some_and(|(kind, at, caret)| {
                kind == edit && time - at < Self::PAUSE && caret == self.caret
            });
        if !merges {
            self.remember(text);
        }
        self.redo.clear();
        let caret = part.start + with.len();
        let mark = self.next_mark(&part);
        text.replace_range(part.clone(), with);
        if !self.marks.is_empty() || mark != Mark::PLAIN {
            styled::replaced(text, &mut self.marks, &part, with.len(), mark);
        }
        self.go(caret, false);
        self.known.clone_from(text);
        // A space ends the word, so undo takes back one word at a time.
        let ends = edit == Edit::Insert && with.chars().all(char::is_whitespace);
        self.last = (!ends).then_some((edit, time, caret));
    }

    /// Replaces the selection.
    pub fn insert(&mut self, text: &mut String, with: &str, time: f64) {
        self.replace(text, self.selection(), with, time);
    }

    /// Swaps the letters around the caret, as Control+T does on macOS. At the end of the text the
    /// last two letters change places. The caret then stands after both of them.
    pub fn transpose(&mut self, text: &mut String, time: f64) {
        if !self.selection().is_empty() {
            return;
        }
        let (start, mid, end) = if self.caret == text.len() {
            let mid = Self::before(text, text.len(), Step::Letter);
            let start = Self::before(text, mid, Step::Letter);
            (start, mid, text.len())
        } else {
            let start = Self::before(text, self.caret, Step::Letter);
            let end = Self::after(text, self.caret, Step::Letter);
            (start, self.caret, end)
        };
        if start == mid || mid == end {
            return;
        }
        let swapped = format!("{}{}", &text[mid..end], &text[start..mid]);
        self.replace(text, start..end, &swapped, time);
    }

    /// Takes the letter before the caret apart, as Control+Backspace does on macOS.
    /// A letter that is already one piece is removed whole.
    pub fn decompose_backward(&mut self, text: &mut String, time: f64) {
        if !self.selection().is_empty() {
            self.delete(text, false, Step::Letter, time);
            return;
        }
        if self.caret == 0 {
            return;
        }
        let start = Self::before(text, self.caret, Step::Letter);
        let mut parts: Vec<char> = text[start..self.caret].nfd().collect();
        if parts.len() > 1 {
            parts.pop();
            let kept: String = parts.into_iter().collect();
            self.replace(text, start..self.caret, &kept, time);
        } else {
            self.delete(text, false, Step::Letter, time);
        }
    }

    /// Deletes the selection, or what lies before or after the caret.
    pub fn delete(&mut self, text: &mut String, forward: bool, step: Step, time: f64) {
        let mut part = self.selection();
        if part.is_empty() {
            part = if forward {
                self.caret..Self::after(text, self.caret, step)
            } else {
                Self::before(text, self.caret, step)..self.caret
            };
        }
        self.replace(text, part, "", time);
    }

    fn snapshot(&self, text: &str) -> Snapshot {
        Snapshot {
            text: Kept::Whole(text.into()),
            marks: self.marks.clone(),
            caret: self.caret,
            anchor: self.anchor,
        }
    }

    /// Adds a state to a history. `text` is the text of it. The last state is either whole, or
    /// differs from this text, since every edit adds the state before it.
    fn push(history: &mut Vec<Snapshot>, now: Snapshot, text: &str) {
        if let Some(Snapshot { text: last, .. }) = history.last_mut()
            && let Kept::Whole(whole) = last
        {
            *last = Kept::part(whole, text);
        }
        history.push(now);
    }

    /// Takes back an edit, or repeats one that was taken back. Returns whether there was one.
    pub fn travel(&mut self, text: &mut String, forward: bool) -> bool {
        let now = self.snapshot(text);
        let (from, to) = if forward {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        let Some(s) = from.pop() else { return false };
        Self::push(to, now, text);
        (self.caret, self.anchor) = (s.caret, s.anchor);
        (self.marks, self.typing) = (s.marks, None);
        *text = s.text.whole(text);
        self.known.clone_from(text);
        self.last = None;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(caret: usize) -> Editor {
        Editor { caret, anchor: caret, ..Default::default() }
    }

    #[test]
    fn steps_over_whole_letters_and_words() {
        let family = "a👨‍👩‍👧b";
        let end = family.len() - 1;
        assert_eq!(Editor::after(family, 1, Step::Letter), end);
        assert_eq!(Editor::before(family, end, Step::Letter), 1);
        assert_eq!(Editor::before("hello big world", 15, Step::Word), 10);
        assert_eq!(Editor::after("hello big", 0, Step::Word), 5);
        assert_eq!(Editor::after("สวัสดี ครับ", 0, Step::Word), "สวัสดี".len());
        assert_eq!(Editor::before("สวัสดี ครับ", "สวัสดี ครับ".len(), Step::Word), "สวัสดี ".len());
        assert_eq!(Editor::after("こんにちは世界", 0, Step::Word), "こんにちは".len());
        assert_eq!(Editor::after("ສະບາຍດີ", 0, Step::Word), "ສະບາຍດີ".len());
        assert_eq!(Editor::line("ab\ncd\nef", 4), 3..5);
    }

    #[test]
    fn control_backspace_takes_a_letter_apart() {
        let mut text = "é".to_owned();
        let mut e = at(text.len());
        e.sync(&text, &[]);
        e.decompose_backward(&mut text, 0.0);
        assert_eq!(text, "e");

        text = "e\u{0301}".into();
        e = at(text.len());
        e.sync(&text, &[]);
        e.decompose_backward(&mut text, 1.0);
        assert_eq!(text, "e");

        text = "한".into();
        e = at(text.len());
        e.sync(&text, &[]);
        e.decompose_backward(&mut text, 2.0);
        assert_eq!(text, "\u{1112}\u{1161}");

        text = "a".into();
        e = at(1);
        e.sync(&text, &[]);
        e.decompose_backward(&mut text, 3.0);
        assert_eq!(text, "");
    }

    #[test]
    fn transpose_swaps_the_letters_around_the_caret() {
        let mut text = "teh".to_owned();
        let mut e = at(3);
        e.sync(&text, &[]);
        e.transpose(&mut text, 0.0);
        assert_eq!((text.as_str(), e.caret), ("the", 3));
        text = "abcd".into();
        e = at(1);
        e.sync(&text, &[]);
        e.transpose(&mut text, 1.0);
        assert_eq!((text.as_str(), e.caret), ("bacd", 2));
        text = "a".into();
        e = at(1);
        e.sync(&text, &[]);
        e.transpose(&mut text, 2.0);
        assert_eq!(text, "a");
    }

    #[test]
    fn replaces_the_selection() {
        let mut text = "hello world".to_owned();
        let mut e = Editor { caret: 5, ..at(0) };
        e.sync(&text, &[]);
        e.insert(&mut text, "bye", 0.0);
        assert_eq!((text.as_str(), e.caret), ("bye world", 3));
    }

    #[test]
    fn the_caret_stays_inside_and_between_letters() {
        let mut e = at(99);
        e.sync("abc", &[]);
        assert_eq!(e.caret, 3);
        e.caret = 2;
        e.sync("aé", &[]);
        assert_eq!(e.caret, 1);
    }

    #[test]
    fn typing_is_undone_in_runs() {
        let (mut text, mut e) = (String::new(), at(0));
        e.sync("", &[]);
        for (c, t) in [("a", 0.0), ("b", 0.1), ("c", 5.0)] {
            e.insert(&mut text, c, t);
        }
        assert!(e.travel(&mut text, false));
        assert_eq!(text, "ab");
        assert!(e.travel(&mut text, false));
        assert_eq!(text, "");
        assert!(!e.travel(&mut text, false));
        assert!(e.travel(&mut text, true) && e.travel(&mut text, true));
        assert_eq!(text, "abc");
    }

    /// Compares with a history of whole texts.
    #[test]
    fn the_history_gives_back_every_text() {
        let parts = ["a", " ", "\n", "ก", "กำ", "ที่", "é", "👨‍👩‍👧", "", "aa", "กก"];
        let mut seed = 7_u32;
        let mut random = move |below: usize| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) as usize % below
        };
        for _ in 0..40 {
            let (mut text, mut e) = (String::from("aก กaa"), at(0));
            e.sync(&text, &[]);
            let (mut before, mut after) = (Vec::new(), Vec::<String>::new());
            for step in 0..120 {
                let forward = random(6) == 0;
                if forward || random(4) == 0 {
                    let old = text.clone();
                    let (from, to) =
                        if forward { (&mut after, &mut before) } else { (&mut before, &mut after) };
                    let expected = from.pop();
                    assert_eq!(e.travel(&mut text, forward), expected.is_some());
                    if let Some(expected) = expected {
                        assert_eq!(text, expected);
                        to.push(old);
                    }
                } else {
                    let mut ends = [random(text.len() + 1), random(text.len() + 1)];
                    ends.sort_unstable();
                    let floor = |i| (0..=i).rev().find(|i| text.is_char_boundary(*i)).unwrap_or(0);
                    let ends = ends.map(floor);
                    let with = parts[random(parts.len())];
                    if ends[0] == ends[1] && with.is_empty() {
                        continue;
                    }
                    before.push(text.clone());
                    after.clear();
                    // So much time passes that no two edits become one.
                    e.replace(&mut text, ends[0]..ends[1], with, f64::from(step) * 10.0);
                }
                e.sync(&text, &[]);
            }
            assert!(e.undo.iter().filter(|s| matches!(s.text, Kept::Whole(_))).count() <= 1);
        }
    }

    #[test]
    fn a_word_is_selected_at_the_caret() {
        let mut e = at(7);
        e.select_word("hello world");
        assert_eq!(e.selection(), 6..11);
        e.go(11, false);
        e.select_word("hello world");
        assert_eq!(e.selection(), 6..11);
        e.extend_words("hello world", 0..5, 8);
        assert_eq!(e.selection(), 0..11);
        e.go(1, false);
        e.select_line("one\ntwo");
        assert_eq!(e.selection(), 0..3);
        e.extend_lines("one\ntwo", 0..3, 5);
        assert_eq!(e.selection(), 0..7);
    }

    #[test]
    fn the_history_has_an_end_and_starts_over() {
        let (mut text, mut e) = (String::new(), at(0));
        e.sync("", &[]);
        for i in 0..250 {
            e.insert(&mut text, "ab", i as f64);
        }
        let mut steps = 0;
        while e.travel(&mut text, false) {
            steps += 1;
        }
        assert_eq!(steps, 200);
        e.sync("from the program", &[]);
        assert!(!e.travel(&mut text, true), "the program replaced the text");
    }

    #[test]
    fn typing_goes_on_in_the_same_style_until_another_is_chosen() {
        let (mut text, mut e) = ("ab".to_owned(), at(2));
        e.sync(&text, &[Span::new(0..2, Mark::BOLD)]);
        e.sync(&text, &[Span::new(0..2, Mark::BOLD)]);
        e.insert(&mut text, "c", 0.0);
        assert_eq!(e.marks, [Span::new(0..3, Mark::BOLD)]);
        e.toggle_mark(&text, Mark::BOLD);
        assert!(!e.has_mark(&text, Mark::BOLD));
        e.insert(&mut text, "d", 0.1);
        e.insert(&mut text, "e", 0.2);
        assert_eq!((text.as_str(), &e.marks[..]), ("abcde", &[Span::new(0..3, Mark::BOLD)][..]));
        // Moving away forgets what was chosen.
        e.toggle_mark(&text, Mark::ITALIC);
        e.go(1, false);
        assert!(e.has_mark(&text, Mark::BOLD) && !e.has_mark(&text, Mark::ITALIC));
    }

    #[test]
    fn marks_are_undone_like_text() {
        let (mut text, mut e) = ("one two".to_owned(), Editor { anchor: 0, ..at(3) });
        e.sync(&text, &[]);
        e.toggle_mark(&text, Mark::BOLD);
        e.go(3, false);
        e.delete(&mut text, false, Step::Word, 0.0);
        assert_eq!((text.as_str(), e.marks.len()), (" two", 0));
        assert!(e.travel(&mut text, false));
        assert_eq!((text.as_str(), &e.marks[..]), ("one two", &[Span::new(0..3, Mark::BOLD)][..]));
        assert!(e.travel(&mut text, false) && e.marks.is_empty());
        assert!(e.travel(&mut text, true) && e.marks.len() == 1);
    }
}
