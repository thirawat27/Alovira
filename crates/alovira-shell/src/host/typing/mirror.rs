//! What the keyboard of a phone wrote, as events.
//!
//! The keyboard changes a text of its own, and may go back in it, to put another word in the place of one. It only
//! tells how that text looks. The program only knows keys, so what is different is written with them.

use std::ops::Range;

use alovira_core::input::{Event, Key};
use alovira_core::text::reads_from_right;
use unicode_segmentation::UnicodeSegmentation;

/// How the text of the keyboard looks.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Look {
    pub text: String,
    /// The part that is still being composed.
    pub composing: Range<usize>,
    pub caret: usize,
}

/// What the program knows of the text of the keyboard.
#[derive(Debug, Default)]
pub struct Mirror {
    text: String,
    caret: usize,
    composing: String,
}

/// The letters of a text, as somebody counts them who deletes them.
fn letters(text: &str) -> usize {
    text.graphemes(true).count()
}

/// The last place between two letters that is not after `most`.
fn between(text: &str, most: usize) -> usize {
    let places = text.grapheme_indices(true).map(|(i, _)| i).chain([text.len()]);
    places.take_while(|i| *i <= most).last().unwrap_or(0)
}

/// Moves the caret from one place in a text to another.
fn go(text: &str, from: usize, to: usize, out: &mut Vec<Event>) {
    let (key, way) = if to < from { (Key::Left, to..from) } else { (Key::Right, from..to) };
    let steps = text.get(way).map_or(0, letters);
    // An arrow goes to its own side, also in a text that is read from the right.
    let start = text[..from].rfind('\n').map_or(0, |i| i + 1);
    let key = match key {
        Key::Left if reads_from_right(&text[start..]) => Key::Right,
        Key::Right if reads_from_right(&text[start..]) => Key::Left,
        key => key,
    };
    out.extend(std::iter::repeat_n(Event::Key(key), steps));
}

impl Mirror {
    /// Whether the keyboard has written nothing yet.
    pub fn is_empty(&self) -> bool {
        self.text.is_empty() && self.composing.is_empty()
    }

    /// Writes what is being composed, and forgets the text, because the program goes on elsewhere.
    pub fn settle(&mut self) -> Vec<Event> {
        let last = std::mem::take(self).composing;
        if last.is_empty() {
            return Vec::new();
        }
        vec![Event::Compose(String::new(), None), Event::Text(last)]
    }

    /// What makes the text of the program look like that of the keyboard.
    pub fn follow(&mut self, look: &Look) -> Vec<Event> {
        let mut out = Vec::new();
        let part = look.composing.clone();
        let composing = look.text.get(part.clone()).unwrap_or_default();
        let (text, caret) = if composing.is_empty() {
            (look.text.clone(), look.caret)
        } else {
            // It lies at the caret, and is not in the text of the program yet.
            ([&look.text[..part.start], &look.text[part.end..]].concat(), part.start)
        };
        let moved = text != self.text || caret != self.caret;
        if moved && !self.composing.is_empty() {
            self.composing.clear();
            out.push(Event::Compose(String::new(), None));
        }
        if text != self.text {
            self.rewrite(&text, &mut out);
        }
        go(&text, self.caret, caret, &mut out);
        (self.text, self.caret) = (text, caret);
        let within = look.caret.clamp(part.start, part.end.max(part.start)) - part.start;
        if composing != self.composing || !composing.is_empty() {
            let place = (!composing.is_empty()).then_some(within);
            out.push(Event::Compose(composing.into(), place));
        }
        self.composing = composing.into();
        out
    }

    /// Puts what is new in the place of what is gone, and leaves the caret behind it.
    fn rewrite(&mut self, new: &str, out: &mut Vec<Event>) {
        let old = &self.text;
        let same = |(a, b): &(char, char)| a == b;
        let front = old.chars().zip(new.chars()).take_while(same).map(|c| c.0.len_utf8()).sum();
        // Whoever deletes takes a letter with all its marks.
        let front = between(old, front);
        let backs = old[front..].chars().rev().zip(new[front..].chars().rev());
        let back: usize = backs.take_while(same).map(|c| c.0.len_utf8()).sum();
        // The next place, because the rest has to begin with a whole letter.
        let places = old.grapheme_indices(true).map(|(i, _)| i).chain([old.len()]);
        let end = places.into_iter().find(|i| *i >= old.len() - back).unwrap_or(old.len());
        let rest = old.len() - end;
        go(old, self.caret, end, out);
        let gone = letters(&old[front..end]);
        out.extend(std::iter::repeat_n(Event::Key(Key::Backspace), gone));
        for (i, line) in new[front..new.len() - rest].split('\n').enumerate() {
            if i > 0 {
                out.push(Event::Key(Key::Enter));
            }
            if !line.is_empty() {
                out.push(Event::Text(line.into()));
            }
        }
        self.caret = new.len() - rest;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A field that does what the events say, like those of the program.
    #[derive(Default)]
    struct Field {
        text: String,
        caret: usize,
        composing: String,
    }

    impl Field {
        fn take(&mut self, events: Vec<Event>) {
            for e in events {
                let before =
                    self.text[..self.caret].graphemes(true).next_back().map_or(0, str::len);
                let after = self.text[self.caret..].graphemes(true).next().map_or(0, str::len);
                match e {
                    Event::Compose(t, _) => self.composing = t,
                    Event::Text(t) => {
                        assert!(self.composing.is_empty(), "it would hide what is composed");
                        self.text.insert_str(self.caret, &t);
                        self.caret += t.len();
                    }
                    Event::Key(Key::Enter) => {
                        self.text.insert(self.caret, '\n');
                        self.caret += 1;
                    }
                    Event::Key(Key::Backspace) => {
                        self.text.replace_range(self.caret - before..self.caret, "");
                        self.caret -= before;
                    }
                    Event::Key(Key::Left) => self.caret -= before,
                    Event::Key(Key::Right) => self.caret += after,
                    e => panic!("{e:?}"),
                }
            }
        }
    }

    #[test]
    fn arrows_go_to_their_own_side_in_hebrew() {
        let keys = |text, from, to| {
            let mut out = Vec::new();
            go(text, from, to, &mut out);
            out
        };
        let (left, right) = (Event::Key(Key::Left), Event::Key(Key::Right));
        assert_eq!(keys("abc", 3, 1), [left.clone(), left.clone()]);
        // Two letters back is to the right there. Each of them has two bytes.
        assert_eq!(keys("שלום", 8, 4), [right.clone(), right.clone()]);
        assert_eq!(keys("שלום", 0, 2), std::slice::from_ref(&left));
        // Only the line with the caret counts.
        assert_eq!(keys("שלום\nabc", 12, 11), [left]);
        assert_eq!(keys("abc\nשלום", 12, 10), [right]);
    }

    fn look(text: &str, composing: &str, caret: Option<usize>) -> Look {
        let start = text.rfind(composing).expect("it is a part");
        let composing = if composing.is_empty() { 0..0 } else { start..start + composing.len() };
        Look { text: text.into(), composing, caret: caret.unwrap_or(text.len()) }
    }

    /// Writes one look after the other, and compares the field with each.
    fn write(field: &mut Field, m: &mut Mirror, looks: &[Look]) {
        for l in looks {
            field.take(m.follow(l));
            let mut whole = field.text.clone();
            whole.insert_str(field.caret, &field.composing);
            assert_eq!(whole, l.text);
            assert_eq!(field.composing, l.text[l.composing.clone()]);
            if l.composing.is_empty() {
                assert_eq!(field.caret, l.caret, "{l:?}");
            }
        }
    }

    #[test]
    fn thai_is_written_sign_by_sign() {
        let (mut f, mut m) = (Field::default(), Mirror::default());
        let word = "ที่นี่ น้ำ";
        let parts: Vec<_> =
            word.char_indices().map(|(i, c)| look(&word[..i + c.len_utf8()], "", None)).collect();
        write(&mut f, &mut m, &parts);
        assert_eq!(f.text, word);
        // One sign after the other goes, although the field takes a letter with its marks at once.
        let back: Vec<_> = parts.iter().rev().cloned().collect();
        write(&mut f, &mut m, &back);
    }

    #[test]
    fn words_are_composed_changed_and_corrected() {
        let (mut f, mut m) = (Field::default(), Mirror::default());
        let looks = [
            look("に", "に", None),
            look("にほん", "にほん", Some(3)),
            look("日本", "", None),
            look("日本 teh", "teh", None),
            look("日本 the ", "", None),
            // The keyboard goes back to a word that is written.
            look("日本 the", "the", None),
            look("日本 them", "them", None),
            look("日本 them", "", Some(0)),
            look("大日本 them", "", Some(3)),
            look("大日本\nthem 😀", "", None),
            look("", "", None),
        ];
        write(&mut f, &mut m, &looks);
    }

    #[test]
    fn what_is_composed_is_kept_when_the_user_goes_elsewhere() {
        let (mut f, mut m) = (Field::default(), Mirror::default());
        write(&mut f, &mut m, &[look("ab กำลัง", "กำลัง", None)]);
        f.take(m.settle());
        assert_eq!((f.text.as_str(), f.composing.as_str()), ("ab กำลัง", ""));
        assert!(m.settle().is_empty() && m.is_empty());
        // The next text begins at the new place.
        assert_eq!(m.follow(&look("x", "", None)), [Event::Text("x".into())]);
    }

    #[test]
    fn nothing_new_is_no_event() {
        let mut m = Mirror::default();
        assert!(m.follow(&Look::default()).is_empty());
        m.follow(&look("a", "", None));
        assert!(m.follow(&look("a", "", None)).is_empty());
    }
}
