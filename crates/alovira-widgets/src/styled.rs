//! Text that the user writes and marks.

use std::ops::Range;

use crate::util::with;
use alovira_core::{Mark, Span};

/// A text whose parts the user can make bold and so on, for
/// [`TextField::styled`](crate::TextField::styled).
///
/// To keep it, write down [`StyledText::text`] and [`StyledText::spans`], and make it from both
/// with [`StyledText::with_spans`].
///
/// ```
/// use alovira_core::Mark;
/// use alovira_widgets::StyledText;
///
/// let mut note = StyledText::new("Water the ferns");
/// note.toggle(10..15, Mark::BOLD);
/// assert_eq!(note.spans()[0].range, 10..15);
/// note.toggle(10..15, Mark::BOLD);
/// assert!(note.spans().is_empty());
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StyledText {
    pub(crate) text: String,
    /// In order, without gaps in the marks of one kind and without overlaps.
    pub(crate) marks: Vec<Span>,
}

impl StyledText {
    /// Plain text.
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), marks: Vec::new() }
    }

    /// Text with marks. They may overlap, and what does not fit the text is left out.
    pub fn with_spans(text: impl Into<String>, spans: &[Span]) -> Self {
        let text = text.into();
        let marks = tidy(&text, spans);
        Self { text, marks }
    }

    /// The text without its marks.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The parts that have marks, in order and without overlaps.
    pub fn spans(&self) -> &[Span] {
        &self.marks
    }

    /// Gives some bytes this mark. When all of them have it already, they lose it.
    pub fn toggle(&mut self, range: Range<usize>, mark: Mark) {
        toggle(&self.text, &mut self.marks, range, mark);
    }
}

fn tidy(text: &str, spans: &[Span]) -> Vec<Span> {
    let mut all = Span::separate(text, spans);
    all.retain(|s| s.mark != Mark::PLAIN);
    all
}

/// Whether a mark contains another one.
pub(crate) fn has(all: Mark, one: Mark) -> bool {
    all.and(one) == all
}

/// A mark without what another one has.
fn without(all: Mark, one: Mark) -> Mark {
    with(all, |m| {
        m.weight = all.weight.filter(|_| one.weight.is_none());
        m.italic = all.italic && !one.italic;
        m.monospace = all.monospace && !one.monospace;
        m.font = all.font.filter(|_| one.font.is_none());
        m.scale = all.scale.filter(|_| one.scale.is_none());
        m.raise = all.raise.filter(|_| one.raise.is_none());
        m.color = all.color.filter(|_| one.color.is_none());
        m.background = all.background.filter(|_| one.background.is_none());
        m.underline = all.underline && !one.underline;
        m.strike = all.strike && !one.strike;
    })
}

/// A mark with another one added, or taken away when it is there already.
pub(crate) fn toggled(all: Mark, one: Mark) -> Mark {
    if has(all, one) { without(all, one) } else { all.and(one) }
}

/// The mark of the letter that begins at a byte.
pub(crate) fn mark_at(marks: &[Span], at: usize) -> Mark {
    marks.iter().find(|s| s.range.contains(&at)).map_or(Mark::PLAIN, |s| s.mark)
}

/// Whether all of a range has a mark.
pub(crate) fn all_have(text: &str, marks: &[Span], range: &Range<usize>, mark: Mark) -> bool {
    let mut letters = text.char_indices().skip_while(|(i, _)| *i < range.start).peekable();
    // Both are in order, so the marks are gone through once.
    let mut rest = &marks[marks.partition_point(|s| s.range.end <= range.start)..];
    let mut mark_of = |at: usize| {
        while rest.first().is_some_and(|s| s.range.end <= at) {
            rest = &rest[1..];
        }
        rest.first().filter(|s| s.range.contains(&at)).map_or(Mark::PLAIN, |s| s.mark)
    };
    letters.peek().is_some_and(|(i, _)| *i < range.end)
        && letters
            .take_while(|(i, _)| *i < range.end)
            // Nobody sees how the end of a line looks.
            .all(|(i, c)| c == '\n' || has(mark_of(i), mark))
}

pub(crate) fn toggle(text: &str, marks: &mut Vec<Span>, range: Range<usize>, mark: Mark) {
    if all_have(text, marks, &range, mark) {
        let mut new = Vec::with_capacity(marks.len() + 2);
        for s in marks.drain(..) {
            let (from, to) = (s.range.start.max(range.start), s.range.end.min(range.end));
            if from >= to {
                new.push(s);
                continue;
            }
            new.push(Span::new(s.range.start..from, s.mark));
            new.push(Span::new(from..to, without(s.mark, mark)));
            new.push(Span::new(to..s.range.end, s.mark));
        }
        *marks = tidy(text, &new);
    } else {
        marks.push(Span::new(range, mark));
        *marks = tidy(text, marks);
    }
}

/// Moves marks along when a part of the text gives way to `len` new bytes with a mark of their
/// own. `text` is the new one.
pub(crate) fn replaced(
    text: &str,
    marks: &mut Vec<Span>,
    part: &Range<usize>,
    len: usize,
    mark: Mark,
) {
    let mut new = Vec::with_capacity(marks.len() + 2);
    for s in marks.drain(..) {
        new.push(Span::new(s.range.start..s.range.end.min(part.start), s.mark));
        let from = s.range.start.max(part.end);
        if from < s.range.end {
            let moved = |i: usize| i - part.len() + len;
            new.push(Span::new(moved(from)..moved(s.range.end), s.mark));
        }
    }
    new.retain(|s| s.range.start < s.range.end);
    new.push(Span::new(part.start..part.start + len, mark));
    *marks = tidy(text, &new);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_are_added_and_taken_away() {
        let mut t = StyledText::new("one two three");
        t.toggle(0..7, Mark::BOLD);
        t.toggle(4..13, Mark::ITALIC);
        let both = Mark::BOLD.and(Mark::ITALIC);
        let of = |t: &StyledText| [0, 5, 9].map(|i| mark_at(&t.marks, i));
        assert_eq!(of(&t), [Mark::BOLD, both, Mark::ITALIC]);
        // Only a part of it is bold, so all of it becomes bold first.
        t.toggle(0..13, Mark::BOLD);
        assert_eq!(of(&t), [Mark::BOLD, both, both]);
        t.toggle(0..13, Mark::BOLD);
        assert_eq!(of(&t), [Mark::PLAIN, Mark::ITALIC, Mark::ITALIC]);
        assert_eq!(t.spans(), [Span::new(4..13, Mark::ITALIC)]);
        t.toggle(3..3, Mark::BOLD);
        assert_eq!(t.spans().len(), 1, "nothing is selected");
    }

    #[test]
    fn marks_move_with_the_text() {
        let now = |part: Range<usize>, with: &str, mark| {
            let mut t = StyledText::with_spans("ab cd ef", &[Span::new(3..5, Mark::BOLD)]);
            t.text.replace_range(part.clone(), with);
            replaced(&t.text, &mut t.marks, &part, with.len(), mark);
            t.marks.into_iter().map(|s| (s.range.start, s.range.end)).collect::<Vec<_>>()
        };
        assert_eq!(now(0..0, "xy", Mark::PLAIN), [(5, 7)], "before it");
        assert_eq!(now(8..8, "xy", Mark::PLAIN), [(3, 5)], "after it");
        assert_eq!(now(4..4, "xy", Mark::BOLD), [(3, 7)], "inside");
        assert_eq!(now(4..4, "xy", Mark::PLAIN), [(3, 4), (6, 7)], "inside, and plain");
        assert_eq!(now(0..4, "", Mark::PLAIN), [(0, 1)], "over its start");
        assert_eq!(now(2..6, "", Mark::PLAIN), [], "all of it");
        assert_eq!(now(5..5, "ก", Mark::BOLD), [(3, 8)], "at its end");
    }
}
