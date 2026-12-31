//! The letters on the screen of a terminal, and what moves them. Knows nothing about drawing.

use std::collections::VecDeque;

/// A color of a terminal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Ink {
    #[default]
    Usual,
    /// One of 256.
    Number(u8),
    Rgb(u8, u8, u8),
}

/// How a letter looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Look {
    pub ink: Ink,
    pub behind: Ink,
    pub bold: bool,
    pub faint: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub inverse: bool,
    pub hidden: bool,
}

/// A place for a letter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Cell {
    /// A wide letter leaves a zero in the place behind it.
    pub letter: char,
    /// Vowels, tone marks and accents that stand on it.
    pub marks: [char; 2],
    pub look: Look,
}

impl Default for Cell {
    fn default() -> Self {
        Self { letter: ' ', marks: ['\0'; 2], look: Look::default() }
    }
}

impl Cell {
    fn empty(look: Look) -> Self {
        // Only the color behind it stays.
        Self { look: Look { behind: look.behind, ..Look::default() }, ..Self::default() }
    }

    /// Adds what it has to a text.
    pub fn write(&self, text: &mut String) {
        if self.letter != '\0' {
            text.push(self.letter);
            text.extend(self.marks.iter().filter(|m| **m != '\0'));
        }
    }
}

/// How many places a letter takes. Zero for those that stand on another one.
pub(super) fn width(c: char) -> usize {
    match u32::from(c) {
        0x0300..=0x036F
        | 0x0483..=0x0489
        | 0x0591..=0x05BD
        | 0x0610..=0x061A
        | 0x064B..=0x065F
        | 0x093A
        | 0x093C
        | 0x0941..=0x0948
        | 0x094D
        | 0x0E31
        | 0x0E34..=0x0E3A
        | 0x0E47..=0x0E4E
        | 0x0EB1
        | 0x0EB4..=0x0EBC
        | 0x0EC8..=0x0ECE
        | 0x1AB0..=0x1AFF
        | 0x1DC0..=0x1DFF
        | 0x200B..=0x200F
        | 0x20D0..=0x20FF
        | 0xFE00..=0xFE0F
        | 0xFE20..=0xFE2F
        | 0x1F3FB..=0x1F3FF => 0,
        0x1100..=0x115F
        | 0x231A..=0x231B
        | 0x23E9..=0x23EC
        | 0x23F0
        | 0x23F3
        | 0x25FD..=0x25FE
        | 0x2614..=0x2615
        | 0x2648..=0x2653
        | 0x267F
        | 0x2693
        | 0x26A1
        | 0x26AA..=0x26AB
        | 0x26BD..=0x26BE
        | 0x26C4..=0x26C5
        | 0x26CE
        | 0x26D4
        | 0x26EA
        | 0x26F2..=0x26F3
        | 0x26F5
        | 0x26FA
        | 0x26FD
        | 0x2705
        | 0x270A..=0x270B
        | 0x2728
        | 0x274C
        | 0x274E
        | 0x2753..=0x2755
        | 0x2757
        | 0x2795..=0x2797
        | 0x27B0
        | 0x27BF
        | 0x2B1B..=0x2B1C
        | 0x2B50
        | 0x2B55
        | 0x2E80..=0x303E
        | 0x3041..=0xA4CF
        | 0xAC00..=0xD7A3
        | 0xF900..=0xFAFF
        | 0xFE30..=0xFE6F
        | 0xFF00..=0xFF60
        | 0xFFE0..=0xFFE6
        | 0x1F004
        | 0x1F0CF
        | 0x1F18E
        | 0x1F191..=0x1F19A
        | 0x1F200..=0x1F265
        | 0x1F300..=0x1F64F
        | 0x1F680..=0x1F6FF
        | 0x1F7E0..=0x1F7F0
        | 0x1F900..=0x1F9FF
        | 0x1FA70..=0x1FAFF
        | 0x20000..=0x3FFFD => 2,
        _ => 1,
    }
}

type Line = Vec<Cell>;

#[derive(Clone, Copy, Debug, Default)]
struct Saved {
    at: (usize, usize),
    look: Look,
}

#[derive(Clone, Debug)]
pub(super) struct Screen {
    pub columns: usize,
    pub rows: usize,
    pub lines: VecDeque<Line>,
    /// Lines that left at the top.
    pub past: VecDeque<Line>,
    pub most_past: usize,
    /// How many lines are forgotten, so that a line keeps its number.
    pub gone: usize,
    /// Column and row.
    pub at: (usize, usize),
    pub look: Look,
    /// The last place of a line is taken, and the next letter begins a new one.
    full: bool,
    pub wraps: bool,
    pub shows_caret: bool,
    /// The rows that scroll, from the first to the last.
    region: (usize, usize),
    saved: Saved,
    /// The usual screen, while a program such as an editor has one of its own.
    other: Option<(VecDeque<Line>, Saved)>,
}

/// Half of a wide letter cannot stay when the other half goes.
fn split_wide(line: &mut Line, column: usize) {
    if column > 0 && line.get(column).is_some_and(|c| c.letter == '\0') {
        for place in &mut line[column - 1..=column] {
            *place = Cell::empty(place.look);
        }
    }
}

/// Gives a line another width.
fn fit(line: &mut Line, columns: usize) {
    split_wide(line, columns);
    // A wide letter that was alone in its line gets the place that it had no room for.
    if let [only] = line[..]
        && width(only.letter) == 2
        && columns > 1
    {
        line.push(Cell { letter: '\0', marks: ['\0'; 2], look: only.look });
    }
    line.resize(columns, Cell::default());
}

/// Takes lines away until so many are left, and returns those from the top. Those below the caret go first,
/// then the oldest ones.
fn shorten(lines: &mut VecDeque<Line>, caret: &mut usize, rows: usize) -> Vec<Line> {
    let below = lines.len().saturating_sub(rows).min(lines.len().saturating_sub(*caret + 1));
    lines.truncate(lines.len() - below);
    let old: Vec<Line> = lines.drain(..lines.len().saturating_sub(rows)).collect();
    *caret -= old.len();
    old
}

impl Screen {
    pub fn new(columns: usize, rows: usize) -> Self {
        let mut s = Self {
            columns: columns.max(1),
            rows: rows.max(1),
            lines: VecDeque::new(),
            past: VecDeque::new(),
            most_past: 5000,
            gone: 0,
            at: (0, 0),
            look: Look::default(),
            full: false,
            wraps: true,
            shows_caret: true,
            region: (0, 0),
            saved: Saved::default(),
            other: None,
        };
        s.region = (0, s.rows - 1);
        s.lines = s.blank();
        s
    }

    fn blank(&self) -> VecDeque<Line> {
        (0..self.rows).map(|_| vec![Cell::default(); self.columns]).collect()
    }

    /// Forgets all but the size.
    pub fn reset(&mut self) {
        let gone = self.gone + self.past.len();
        *self = Self { most_past: self.most_past, gone, ..Self::new(self.columns, self.rows) };
    }

    pub fn resize(&mut self, columns: usize, rows: usize) {
        let (columns, rows) = (columns.max(1), rows.max(1));
        if (columns, rows) == (self.columns, self.rows) {
            return;
        }
        let mut old = shorten(&mut self.lines, &mut self.at.1, rows);
        if let Some((lines, saved)) = &mut self.other {
            // The usual screen is the one with a past.
            old = shorten(lines, &mut saved.at.1, rows);
        }
        old.into_iter().for_each(|line| self.keep(line));
        self.lines.iter_mut().for_each(|l| fit(l, columns));
        while self.lines.len() < rows {
            self.lines.push_back(vec![Cell::default(); columns]);
        }
        if let Some((lines, saved)) = &mut self.other {
            lines.iter_mut().for_each(|l| fit(l, columns));
            lines.resize_with(rows, || vec![Cell::default(); columns]);
            saved.at = (saved.at.0.min(columns - 1), saved.at.1.min(rows - 1));
        }
        (self.columns, self.rows) = (columns, rows);
        self.region = (0, rows - 1);
        self.full = false;
        self.go(self.at.0, self.at.1);
        self.saved.at = (self.saved.at.0.min(columns - 1), self.saved.at.1.min(rows - 1));
    }

    fn keep(&mut self, line: Line) {
        self.past.push_back(line);
        while self.past.len() > self.most_past {
            self.past.pop_front();
            self.gone += 1;
        }
    }

    pub fn go(&mut self, column: usize, row: usize) {
        self.at = (column.min(self.columns - 1), row.min(self.rows - 1));
        self.full = false;
    }

    /// Goes up or down, but not out of the part that scrolls if it is in there.
    pub fn go_rows(&mut self, by: isize) {
        let (top, bottom) = self.region;
        let row = self.at.1;
        let to = row.saturating_add_signed(by);
        let to = if row >= top && by < 0 { to.max(top) } else { to };
        let to = if row <= bottom && by > 0 { to.min(bottom) } else { to };
        self.go(self.at.0, to);
    }

    pub fn put(&mut self, c: char) {
        let wide = width(c);
        if wide == 0 {
            self.add_mark(c);
            return;
        }
        if self.full && self.wraps {
            self.go(0, self.at.1);
            self.line_down();
        }
        let wide = wide.min(self.columns);
        if self.at.0 + wide > self.columns {
            if self.wraps {
                self.go(0, self.at.1);
                self.line_down();
            } else {
                self.at.0 = self.columns - wide;
            }
        }
        let (column, row) = self.at;
        let look = self.look;
        self.split_wide(column, row);
        self.split_wide(column + wide, row);
        let line = &mut self.lines[row];
        line[column] = Cell { letter: c, marks: ['\0'; 2], look };
        for behind in &mut line[column + 1..column + wide] {
            *behind = Cell { letter: '\0', marks: ['\0'; 2], look };
        }
        self.full = column + wide >= self.columns;
        self.at.0 = (column + wide).min(self.columns - 1);
    }

    fn split_wide(&mut self, column: usize, row: usize) {
        split_wide(&mut self.lines[row], column);
    }

    fn add_mark(&mut self, c: char) {
        let (column, row) = self.at;
        let mut before = if self.full { column } else { column.saturating_sub(1) };
        let line = &mut self.lines[row];
        if line[before].letter == '\0' {
            before = before.saturating_sub(1);
        }
        if let Some(place) = line[before].marks.iter_mut().find(|m| **m == '\0') {
            *place = c;
        }
    }

    /// Goes to the next line, and scrolls at the end of the part that scrolls.
    pub fn line_down(&mut self) {
        if self.at.1 == self.region.1 {
            self.scroll_up(1);
        } else {
            self.at.1 = (self.at.1 + 1).min(self.rows - 1);
        }
        self.full = false;
    }

    pub fn line_up(&mut self) {
        if self.at.1 == self.region.0 {
            self.scroll_down(1);
        } else {
            self.at.1 = self.at.1.saturating_sub(1);
        }
        self.full = false;
    }

    pub fn scroll_up(&mut self, by: usize) {
        self.take_lines(self.region.0, by, true);
    }

    pub fn scroll_down(&mut self, by: usize) {
        self.put_lines(self.region.0, by);
    }

    /// Removes lines from `row` on, and those below move up.
    fn take_lines(&mut self, row: usize, by: usize, keeps: bool) {
        let bottom = self.region.1;
        if row > bottom {
            return;
        }
        for _ in 0..by.min(bottom - row + 1) {
            let gone = self.lines.remove(row);
            self.lines.insert(bottom, vec![Cell::empty(self.look); self.columns]);
            if let Some(line) = gone.filter(|_| keeps && row == 0 && self.other.is_none()) {
                self.keep(line);
            }
        }
    }

    /// Adds empty lines at `row`, and those below move down.
    fn put_lines(&mut self, row: usize, by: usize) {
        let bottom = self.region.1;
        if row > bottom {
            return;
        }
        for _ in 0..by.min(bottom - row + 1) {
            self.lines.remove(bottom);
            self.lines.insert(row, vec![Cell::empty(self.look); self.columns]);
        }
    }

    pub fn delete_lines(&mut self, by: usize) {
        if self.at.1 >= self.region.0 {
            self.take_lines(self.at.1, by, false);
        }
    }

    pub fn insert_lines(&mut self, by: usize) {
        if self.at.1 >= self.region.0 {
            self.put_lines(self.at.1, by);
        }
    }

    pub fn delete_letters(&mut self, by: usize) {
        let (column, row) = self.at;
        let empty = Cell::empty(self.look);
        let to = (column + by).min(self.columns);
        self.split_wide(column, row);
        self.split_wide(to, row);
        let line = &mut self.lines[row];
        line.drain(column..to);
        line.resize(self.columns, empty);
        self.full = false;
    }

    pub fn insert_letters(&mut self, by: usize) {
        let (column, row) = self.at;
        let by = by.min(self.columns - column);
        self.split_wide(column, row);
        self.split_wide(self.columns - by, row);
        let line = &mut self.lines[row];
        line.truncate(self.columns - by);
        line.splice(column..column, std::iter::repeat_n(Cell::empty(self.look), by));
        self.full = false;
    }

    /// Empties places of the line with the caret.
    pub fn erase(&mut self, from: usize, to: usize) {
        let (to, row) = (to.min(self.columns), self.at.1);
        self.full = false;
        if from < to {
            self.split_wide(from, row);
            self.split_wide(to, row);
            self.lines[row][from..to].fill(Cell::empty(self.look));
        }
    }

    pub fn erase_rows(&mut self, from: usize, to: usize) {
        self.full = false;
        let empty = Cell::empty(self.look);
        for line in self.lines.iter_mut().take(to).skip(from) {
            line.fill(empty);
        }
    }

    pub fn set_region(&mut self, top: usize, bottom: usize) {
        let bottom = bottom.min(self.rows - 1);
        if top < bottom {
            self.region = (top, bottom);
            self.go(0, 0);
        }
    }

    pub fn save(&mut self) {
        self.saved = Saved { at: self.at, look: self.look };
    }

    pub fn restore(&mut self) {
        self.look = self.saved.look;
        self.go(self.saved.at.0, self.saved.at.1);
    }

    /// Changes to a screen that keeps no past, or back from it.
    pub fn set_alone(&mut self, on: bool) {
        if on && self.other.is_none() {
            let now = Saved { at: self.at, look: self.look };
            let blank = self.blank();
            self.other = Some((std::mem::replace(&mut self.lines, blank), now));
        } else if !on && let Some((lines, saved)) = self.other.take() {
            self.lines = lines;
            self.look = saved.look;
            self.go(saved.at.0, saved.at.1);
        }
        self.region = (0, self.rows - 1);
    }

    /// Whether a program has a screen of its own.
    pub fn is_alone(&self) -> bool {
        self.other.is_some()
    }

    /// How many lines are above the screen. A program with its own screen has none.
    pub fn above(&self) -> usize {
        if self.is_alone() { 0 } else { self.past.len() }
    }

    /// A line, counted from the oldest one that can be seen.
    pub fn line(&self, i: usize) -> Option<&Line> {
        match i.checked_sub(self.above()) {
            Some(i) => self.lines.get(i),
            None => self.past.get(i),
        }
    }

    pub fn count(&self) -> usize {
        self.above() + self.lines.len()
    }
}
