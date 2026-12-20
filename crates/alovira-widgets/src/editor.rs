//! What a text field does with text: caret, selection and undo. Knows nothing about drawing.

use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;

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

#[derive(Clone, Debug)]
struct Snapshot {
    text: String,
    caret: usize,
    anchor: usize,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Editor {
    /// Byte of the caret.
    pub caret: usize,
    /// Byte of the other end of the selection.
    pub anchor: usize,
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
        if !extend {
            self.anchor = to;
        }
    }

    /// Fits caret and history to a text that the program may have changed.
    pub fn sync(&mut self, text: &str) {
        if self.known != text {
            self.known = text.into();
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
        let part = &text[..at];
        match step {
            Step::Letter => part.grapheme_indices(true).next_back().map_or(0, |(i, _)| i),
            Step::Word => part.unicode_word_indices().next_back().map_or(0, |(i, _)| i),
        }
    }

    pub fn after(text: &str, at: usize, step: Step) -> usize {
        let part = &text[at..];
        at + match step {
            Step::Letter => part.graphemes(true).next().map_or(0, str::len),
            Step::Word => {
                part.unicode_word_indices().next().map_or(part.len(), |(i, w)| i + w.len())
            }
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
        for (i, part) in text.split_word_bound_indices() {
            range = i..i + part.len();
            if self.caret < range.end {
                break;
            }
        }
        (self.anchor, self.caret) = (range.start, range.end);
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
            if self.undo.len() == Self::MOST_STEPS {
                self.undo.remove(0);
            }
            self.undo.push(self.snapshot(text));
        }
        self.redo.clear();
        let caret = part.start + with.len();
        text.replace_range(part, with);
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
        Snapshot { text: text.into(), caret: self.caret, anchor: self.anchor }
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
        to.push(now);
        (self.caret, self.anchor) = (s.caret, s.anchor);
        self.known.clone_from(&s.text);
        *text = s.text;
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
        assert_eq!(Editor::line("ab\ncd\nef", 4), 3..5);
    }

    #[test]
    fn replaces_the_selection() {
        let mut text = "hello world".to_owned();
        let mut e = Editor { caret: 5, ..at(0) };
        e.sync(&text);
        e.insert(&mut text, "bye", 0.0);
        assert_eq!((text.as_str(), e.caret), ("bye world", 3));
    }

    #[test]
    fn the_caret_stays_inside_and_between_letters() {
        let mut e = at(99);
        e.sync("abc");
        assert_eq!(e.caret, 3);
        e.caret = 2;
        e.sync("aé");
        assert_eq!(e.caret, 1);
    }

    #[test]
    fn typing_is_undone_in_runs() {
        let (mut text, mut e) = (String::new(), at(0));
        e.sync("");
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

    #[test]
    fn a_word_is_selected_at_the_caret() {
        let mut e = at(7);
        e.select_word("hello world");
        assert_eq!(e.selection(), 6..11);
        e.go(11, false);
        e.select_word("hello world");
        assert_eq!(e.selection(), 6..11);
    }

    #[test]
    fn the_history_has_an_end_and_starts_over() {
        let (mut text, mut e) = (String::new(), at(0));
        e.sync("");
        for i in 0..250 {
            e.insert(&mut text, "ab", i as f64);
        }
        let mut steps = 0;
        while e.travel(&mut text, false) {
            steps += 1;
        }
        assert_eq!(steps, 200);
        e.sync("from the program");
        assert!(!e.travel(&mut text, true), "the program replaced the text");
    }
}
