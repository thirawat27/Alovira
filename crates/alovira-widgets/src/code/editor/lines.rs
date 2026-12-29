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
    /// The last line of the block that a line begins, or the line itself.
    ends: Vec<usize>,
    /// Lines whose block is hidden.
    folded: BTreeSet<usize>,
    /// The lines that are shown, unless all are.
    rows: Option<Vec<usize>>,
    /// The line with the most letters.
    pub(super) longest: usize,
}

/// Columns before the first letter, or nothing for an empty line.
fn indent(line: &str) -> Option<usize> {
    let text = line.trim_start();
    let space = line[..line.len() - text.len()].chars();
    (!text.is_empty()).then(|| space.map(|c| if c == '\t' { TAB } else { 1 }).sum())
}

/// The last line of the block that each line begins, which are all lines that are further in.
fn blocks(lines: &[&str]) -> Vec<usize> {
    let mut ends: Vec<usize> = (0..lines.len()).collect();
    let mut outer: Vec<(usize, usize)> = Vec::new();
    let mut last = 0;
    for (i, line) in lines.iter().enumerate() {
        let Some(depth) = indent(line) else { continue };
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
    /// Fits to a text that may have changed. What is folded stays so where the text is the same.
    pub(super) fn update(&mut self, text: &str, syntax: &Syntax) {
        if !self.starts.is_empty() && self.known == text && self.syntax == Some(*syntax) {
            return;
        }
        let same = self.known.bytes().zip(text.bytes()).take_while(|(a, b)| a == b).count();
        let first = if self.starts.is_empty() { 0 } else { self.line_at(same) };
        let before = self.starts.len();
        self.starts = std::iter::once(0).chain(text.match_indices('\n').map(|m| m.0 + 1)).collect();
        let lines: Vec<&str> = text.split('\n').collect();
        self.ends = blocks(&lines);
        let now = lines.len();
        let moved = |i: usize| if i <= first { Some(i) } else { (i + now).checked_sub(before) };
        let folded = self.folded.iter().filter_map(|i| moved(*i));
        self.folded = folded.filter(|i| self.ends.get(*i).is_some_and(|e| e > i)).collect();
        let mut open = Open::Nothing;
        self.open.clear();
        for line in &lines {
            self.open.push(open);
            open = syntax.after(line, open);
        }
        let longest = (0..now).max_by_key(|i| (lines[*i].chars().count(), usize::MAX - i));
        self.longest = longest.unwrap_or(0);
        self.syntax = Some(*syntax);
        text.clone_into(&mut self.known);
        self.find_rows();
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
        l.update("a", &Syntax::PLAIN);
        assert_eq!((l.rows(), l.len()), (1, 1));
        l.update("", &Syntax::PLAIN);
        assert_eq!((l.rows(), l.range(0)), (1, 0..0));
    }
}
