//! The lines of a code editor: where they begin, how they are nested, and which are folded away.

use std::collections::BTreeSet;
use std::ops::Range;

use super::super::syntax::{Open, Syntax};

/// Columns that a tab is counted as.
const TAB: usize = 4;

#[derive(Clone, Debug, Default)]
pub(super) struct Lines {
    /// The text that this belongs to.
    known: String,
    syntax: Option<Syntax>,
    /// Where each line begins.
    starts: Vec<usize>,
    /// What is open at the start of each line.
    open: Vec<Open>,
    /// How far in each line is, and how many letters it has.
    forms: Vec<Form>,
    /// The last line of the block that a line begins, or the line itself.
    ends: Vec<usize>,
    /// Lines whose block is hidden.
    folded: BTreeSet<usize>,
    /// The lines that are shown, unless all are.
    rows: Option<Vec<usize>>,
    /// The line with the most letters.
    pub(super) longest: usize,
}

/// What the first line of a block is told by, and the longest line.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Form {
    /// Nothing for an empty line.
    depth: Option<usize>,
    letters: usize,
}

impl Form {
    fn of(line: &str) -> Self {
        Self { depth: indent(line), letters: line.chars().count() }
    }
}

/// How many bytes are the same from the start on.
fn same_start(a: &[u8], b: &[u8]) -> usize {
    // Whole parts are compared much faster than single bytes.
    const PART: usize = 256;
    let parts = a.as_chunks::<PART>().0.iter().zip(b.as_chunks::<PART>().0);
    let from = PART * parts.take_while(|(a, b)| a == b).count();
    from + a[from..].iter().zip(&b[from..]).take_while(|(a, b)| a == b).count()
}

/// How many bytes are the same at the end.
fn same_end(a: &[u8], b: &[u8]) -> usize {
    const PART: usize = 256;
    let parts = a.as_rchunks::<PART>().1.iter().rev().zip(b.as_rchunks::<PART>().1.iter().rev());
    let from = PART * parts.take_while(|(a, b)| a == b).count();
    let (a, b) = (&a[..a.len() - from], &b[..b.len() - from]);
    from + a.iter().rev().zip(b.iter().rev()).take_while(|(a, b)| a == b).count()
}

/// Columns before the first letter, or nothing for an empty line.
fn indent(line: &str) -> Option<usize> {
    let text = line.trim_start();
    let space = line[..line.len() - text.len()].chars();
    (!text.is_empty()).then(|| space.map(|c| if c == '\t' { TAB } else { 1 }).sum())
}

/// The last line of the block that each line begins, which are all lines that are further in.
fn blocks(lines: &[Form]) -> Vec<usize> {
    let mut ends: Vec<usize> = (0..lines.len()).collect();
    let mut outer: Vec<(usize, usize)> = Vec::new();
    let mut last = 0;
    for (i, line) in lines.iter().enumerate() {
        let Some(depth) = line.depth else { continue };
        while let Some((begins, _)) = outer.pop_if(|o| o.1 >= depth) {
            ends[begins] = last.max(begins);
        }
        outer.push((i, depth));
        last = i;
    }
    for (begins, _) in outer {
        ends[begins] = last.max(begins);
    }
    ends
}

impl Lines {
    /// Whether this belongs to the text, as it was at the last [`Lines::update`].
    pub(super) fn fit(&self, text: &str) -> bool {
        !self.starts.is_empty() && self.known == text
    }

    /// Fits to a text that may have changed, and returns whether it did. What is folded stays so where
    /// the text is the same.
    pub(super) fn update(&mut self, text: &str, syntax: &Syntax) -> bool {
        if self.fit(text) && self.syntax == Some(*syntax) {
            return false;
        }
        let (old, new) = (self.known.as_bytes(), text.as_bytes());
        let before = self.starts.len();
        let same = same_start(old, new);
        let changed = if before > 0 { self.line_at(same) } else { 0 };
        // Only the lines that changed are read again. In another language that is all of them.
        let (mut first, mut kept) = (0, before);
        let after = old.len() - same_end(&old[same..], &new[same..]);
        if before > 0 && self.syntax == Some(*syntax) {
            first = changed;
            // The break before a line has to be the same as well.
            kept = self.starts.partition_point(|s| *s <= after).max(first + 1);
        }
        let begin = self.starts.get(first).copied().unwrap_or(0);
        let shift = |s: usize| s + new.len() - old.len();
        let end = self.starts.get(kept).map_or(new.len(), |s| shift(*s) - 1);
        let mut at = begin;
        let mut starts = Vec::new();
        let mut forms = Vec::new();
        let mut open = self.open.get(first).copied().unwrap_or(Open::Nothing);
        let mut opens = Vec::new();
        for line in text[begin..end].split('\n') {
            starts.push(at);
            at += line.len() + 1;
            forms.push(Form::of(line));
            opens.push(open);
            open = syntax.after(line, open);
        }
        let tail = first + starts.len();
        let now = tail + before - kept;
        // Lines behind the change move with it, and those that are gone take their folds along.
        let moved = |i: usize| match self.starts.get(i) {
            Some(s) if *s >= after => (i + now).checked_sub(before),
            _ => (i <= changed).then_some(i),
        };
        let folded: Vec<usize> = self.folded.iter().filter_map(|i| moved(*i)).collect();
        for s in &mut self.starts[kept..] {
            *s = shift(*s);
        }
        self.starts.splice(first..kept, starts);
        self.forms.splice(first..kept, forms);
        self.open.splice(first..kept, opens);
        text.clone_into(&mut self.known);
        // A comment that was opened or closed goes on below.
        for i in tail..self.starts.len() {
            if self.open[i] == open {
                break;
            }
            self.open[i] = open;
            open = syntax.after(&text[self.range(i)], open);
        }
        self.ends = blocks(&self.forms);
        self.folded =
            folded.into_iter().filter(|i| self.ends.get(*i).is_some_and(|e| e > i)).collect();
        let longest = (0..now).max_by_key(|i| (self.forms[*i].letters, usize::MAX - i));
        self.longest = longest.unwrap_or(0);
        self.syntax = Some(*syntax);
        self.find_rows();
        true
    }

    fn find_rows(&mut self) {
        self.rows = (!self.folded.is_empty()).then(|| {
            let (mut rows, mut i) = (Vec::new(), 0);
            while i < self.starts.len() {
                rows.push(i);
                i = if self.folded.contains(&i) { self.ends[i] + 1 } else { i + 1 };
            }
            rows
        });
    }

    pub(super) fn len(&self) -> usize {
        self.starts.len()
    }

    /// The bytes of a line, without its break.
    pub(super) fn range(&self, line: usize) -> Range<usize> {
        let end = self.starts.get(line + 1).map_or(self.known.len(), |next| next - 1);
        self.starts[line]..end
    }

    pub(super) fn open(&self, line: usize) -> Open {
        self.open[line]
    }

    /// The line of a byte.
    pub(super) fn line_at(&self, at: usize) -> usize {
        self.starts.partition_point(|s| *s <= at).saturating_sub(1)
    }

    /// How many lines are shown.
    pub(super) fn rows(&self) -> usize {
        self.rows.as_ref().map_or(self.starts.len(), Vec::len)
    }

    /// The line in a row, or the last one.
    pub(super) fn in_row(&self, row: usize) -> usize {
        let row = row.min(self.rows().saturating_sub(1));
        self.rows.as_ref().map_or(row, |r| r[row])
    }

    /// The row of a line, or of the one that hides it.
    pub(super) fn row_of(&self, line: usize) -> usize {
        self.rows.as_ref().map_or(line, |r| r.partition_point(|l| *l <= line).saturating_sub(1))
    }

    /// Whether a line begins a block, and whether that is hidden.
    pub(super) fn block(&self, line: usize) -> Option<bool> {
        (self.ends[line] > line).then(|| self.folded.contains(&line))
    }

    pub(super) fn turn(&mut self, line: usize) {
        if !self.folded.remove(&line) && self.ends[line] > line {
            self.folded.insert(line);
        }
        self.find_rows();
    }

    /// The innermost block that a line lies in or begins, and that is not hidden yet.
    pub(super) fn block_around(&self, line: usize) -> Option<usize> {
        let shown = |i: &usize| self.block(*i) == Some(false) && self.ends[*i] >= line;
        (0..=line).rev().find(shown)
    }

    /// Unfolds what hides a line. Returns whether something did.
    pub(super) fn show(&mut self, line: usize) -> bool {
        let before = self.folded.len();
        let ends = &self.ends;
        self.folded.retain(|i| !(*i < line && line <= ends[*i]));
        let changed = self.folded.len() != before;
        if changed {
            self.find_rows();
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CODE: &str = "a {\n  b {\n    c\n\n  }\n}\nd";

    fn lines(text: &str) -> Lines {
        let mut l = Lines::default();
        l.update(text, &Syntax::PLAIN);
        l
    }

    fn shown(l: &Lines) -> Vec<usize> {
        (0..l.rows()).map(|r| l.in_row(r)).collect()
    }

    #[test]
    fn blocks_are_what_is_further_in() {
        let l = lines(CODE);
        assert_eq!(l.ends, [4, 2, 2, 3, 4, 5, 6]);
        assert_eq!((l.block(0), l.block(3), l.block(6)), (Some(false), None, None));
        assert_eq!((l.range(1), l.range(6)), (4..9, 23..24));
        assert_eq!(l.longest, 1);
        assert_eq!(
            (l.block_around(3), l.block_around(2), l.block_around(6)),
            (Some(0), Some(1), None)
        );
    }

    #[test]
    fn hidden_lines_have_no_row() {
        let mut l = lines(CODE);
        l.turn(1);
        assert_eq!(shown(&l), [0, 1, 3, 4, 5, 6]);
        l.turn(0);
        assert_eq!(shown(&l), [0, 5, 6]);
        assert_eq!((l.row_of(3), l.row_of(5), l.in_row(99)), (0, 1, 6));
        assert!(l.show(2) && !l.show(2));
        assert_eq!(l.rows(), 7);
        l.turn(6);
        assert_eq!(l.rows(), 7, "nothing to hide");
    }

    #[test]
    fn a_fold_goes_with_its_line() {
        let mut l = lines("a {\n  b\n}\nc\nd {\n  e\n}\nend");
        l.turn(4);
        assert_eq!(l.rows(), 7);
        l.update("a {\n  b\n}\nend", &Syntax::PLAIN);
        assert_eq!((l.block(0), l.rows()), (Some(false), 4), "another block stays open");
    }

    #[test]
    fn folds_follow_their_lines() {
        let mut l = lines(CODE);
        l.turn(1);
        l.update(&format!("x\ny\n{CODE}"), &Syntax::PLAIN);
        assert_eq!(l.block(3), Some(true));
        l.update(CODE, &Syntax::PLAIN);
        assert_eq!(l.block(1), Some(true));
        // Something is written behind it.
        l.update(&format!("{CODE}\nz"), &Syntax::PLAIN);
        assert_eq!(l.block(1), Some(true));
        // A line comes right before it.
        l.update(CODE, &Syntax::PLAIN);
        l.update(&CODE.replacen("  b {", "\n  b {", 1), &Syntax::PLAIN);
        assert_eq!(l.block(2), Some(true));
        l.update("a", &Syntax::PLAIN);
        assert_eq!((l.rows(), l.len()), (1, 1));
        l.update("", &Syntax::PLAIN);
        assert_eq!((l.rows(), l.range(0)), (1, 0..0));
    }

    #[test]
    fn what_is_read_again_is_the_same_as_all_of_it() {
        let parts = ["\n", "/*", "*/", "  a {", "}", "\"", "ก", "// x", "\t", "", "\n\n", "b\r\n"];
        // Always the same numbers.
        let mut seed = 7_u32;
        let mut next = |most: usize| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) as usize % most.max(1)
        };
        let (mut text, mut l) = (String::new(), lines(""));
        for round in 0..4000 {
            let place = |i: usize, t: &str| t.floor_char_boundary(i);
            let a = place(next(text.len() + 1), &text);
            let long = if next(9) == 0 { 60 } else { 4 };
            let b = place((a + next(long)).min(text.len()), &text).max(a);
            let new: String = (0..next(4)).map(|_| parts[next(parts.len())]).collect();
            text.replace_range(a..b, &new);
            let syntax = if round % 500 == 499 { &Syntax::PLAIN } else { &Syntax::RUST };
            l.update(&text, syntax);
            let mut fresh = Lines::default();
            fresh.update(&text, syntax);
            assert_eq!(l.starts, fresh.starts, "{text:?}");
            assert_eq!((&l.open, &l.forms), (&fresh.open, &fresh.forms), "{text:?}");
            assert_eq!((&l.ends, l.longest), (&fresh.ends, fresh.longest), "{text:?}");
        }
    }
}
