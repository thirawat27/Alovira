//! What the keys do in a code editor.

use std::ops::Range;

use alovira_core::Ui;
use alovira_core::input::{Event, Key};

use super::{CodeEditor, State};
use crate::editor::{Editor, Step};

/// The space at the start of a line.
fn space(line: &str) -> &str {
    &line[..line.len() - line.trim_start().len()]
}

impl CodeEditor<'_> {
    /// Does what the keys ask for that were pressed.
    pub(super) fn take_keys(&mut self, ui: &mut Ui, s: &mut State, page: usize) {
        let (m, time) = (ui.ctx.input.modifiers, ui.ctx.time());
        let step = if m.ctrl || m.alt { Step::Word } else { Step::Letter };
        for key in ui.ctx.input.take_keys() {
            s.lines.update(self.text, self.syntax);
            let (e, writes) = (&mut s.editor, !self.read_only);
            let chosen = e.selection();
            let goal = s.goal.take();
            let leaves = std::mem::take(&mut s.leaves);
            s.follow = true;
            match key {
                Key::Left if !m.shift && !chosen.is_empty() => e.go(chosen.start, false),
                Key::Right if !m.shift && !chosen.is_empty() => e.go(chosen.end, false),
                Key::Left => e.go(Editor::before(self.text, e.caret, step), m.shift),
                Key::Right => e.go(Editor::after(self.text, e.caret, step), m.shift),
                Key::Home if m.command => e.go(0, m.shift),
                Key::End if m.command => e.go(self.text.len(), m.shift),
                Key::Home => {
                    // To the first letter, and from there to the very start.
                    let line = Editor::line(self.text, e.caret);
                    let first = line.start + space(&self.text[line.clone()]).len();
                    e.go(if e.caret == first { line.start } else { first }, m.shift);
                }
                Key::End => e.go(Editor::line(self.text, e.caret).end, m.shift),
                Key::Up => self.go_by(ui, s, (-1, m.shift), goal),
                Key::Down => self.go_by(ui, s, (1, m.shift), goal),
                Key::PageUp => self.go_by(ui, s, (-(page as isize), m.shift), goal),
                Key::PageDown => self.go_by(ui, s, (page as isize, m.shift), goal),
                Key::Backspace if writes => self.delete_back(s, step, time),
                Key::Delete if writes => e.delete(self.text, true, step, time),
                Key::Enter if writes => self.begin_line(s, time),
                Key::Tab if leaves => ui.ctx.move_focus(if m.shift { -1 } else { 1 }),
                Key::Tab if writes => self.move_lines(s, m.shift, time),
                Key::Escape if !chosen.is_empty() => e.go(e.caret, false),
                // From here on the Tab key goes to the next widget.
                Key::Escape => s.leaves = true,
                Key::Char(c) if m.command => self.shortcut(ui, s, c),
                Key::Char(_) | Key::Space => s.follow = false,
                _ => {
                    s.follow = false;
                    ui.ctx.input.apply(&Event::Key(key), time);
                }
            }
            s.active = time;
        }
    }

    fn shortcut(&mut self, ui: &mut Ui, s: &mut State, letter: char) {
        let (time, again) = (ui.ctx.time(), ui.ctx.input.modifiers.shift);
        let (writes, e) = (!self.read_only, &mut s.editor);
        let chosen = e.selection();
        match letter {
            'a' => {
                (e.anchor, e.caret) = (0, self.text.len());
                s.follow = false;
            }
            'z' if writes => _ = e.travel(self.text, again),
            'y' if writes && !cfg!(target_os = "macos") => _ = e.travel(self.text, true),
            'c' | 'x' => {
                // Without a selection it is the whole line.
                let whole = chosen.is_empty();
                let part = if whole {
                    let line = Editor::line(self.text, e.caret);
                    // With its break.
                    line.start..Editor::after(self.text, line.end, Step::Letter)
                } else {
                    chosen
                };
                ui.ctx.copy_text(&self.text[part.clone()]);
                if letter == 'x' && writes {
                    e.replace(self.text, part, "", time);
                } else {
                    s.follow = false;
                }
            }
            '/' if writes => self.comment(s, time),
            'f' | 'h' => {
                let words = &self.text[chosen];
                let mut find = s.find.take().unwrap_or_default();
                if !words.is_empty() && !words.contains('\n') {
                    words.clone_into(&mut find.words);
                }
                (find.replaces, find.wants_focus) = (letter == 'h' && writes, true);
                s.find = Some(find);
                ui.ctx.request_repaint();
            }
            '[' | '{' if again => {
                if let Some(line) = s.lines.block_around(s.lines.line_at(e.caret)) {
                    e.go(s.lines.range(line).end, false);
                    s.lines.turn(line);
                }
            }
            ']' | '}' if again => {
                let line = s.lines.line_at(e.caret);
                if s.lines.block(line) == Some(true) {
                    s.lines.turn(line);
                }
            }
            _ => {
                s.follow = false;
                ui.ctx.input.apply(&Event::Key(Key::Char(letter)), time);
            }
        }
    }

    /// Goes some rows up or down, and stays below the place where that began.
    fn go_by(&self, ui: &mut Ui, s: &mut State, (by, selects): (isize, bool), goal: Option<f32>) {
        let caret = s.editor.caret;
        let line = s.lines.line_at(caret);
        let x = goal.unwrap_or_else(|| {
            let layout = self.lay_out_line(ui, s, line);
            layout.caret(caret - s.lines.range(line).start).min.x
        });
        let row = s.lines.row_of(line).checked_add_signed(by);
        let to = match row {
            None if by == -1 || s.lines.row_of(line) == 0 => 0,
            Some(row) if row >= s.lines.rows() && s.lines.row_of(line) + 1 == s.lines.rows() => {
                self.text.len()
            }
            row => self.byte_in_row(ui, s, row.unwrap_or(0), x),
        };
        s.editor.go(to, selects);
        s.goal = Some(x);
    }

    /// Begins a line that is as far in as the last one, or further after a sign that opens
    /// something.
    fn begin_line(&mut self, s: &mut State, time: f64) {
        let part = s.editor.selection();
        let line = Editor::line(self.text, part.start);
        let before = &self.text[line.start..part.start];
        let mut new = format!("\n{}", space(before));
        let opens = before.trim_end().chars().next_back();
        let closes = self.text[part.end..].chars().next();
        let pair = |c: char| match c {
            '{' => Some('}'),
            '(' => Some(')'),
            '[' => Some(']'),
            ':' => Some('\0'),
            _ => None,
        };
        let mut back = 0;
        if let Some(end) = opens.and_then(pair) {
            let outer = new.clone();
            new.push_str(&self.unit());
            if closes == Some(end) {
                // The other sign gets a line of its own below.
                new.push_str(&outer);
                back = outer.len();
            }
        }
        s.editor.insert(self.text, &new, time);
        if back > 0 {
            s.editor.go(s.editor.caret - back, false);
        }
    }

    /// What one step further in is written as.
    fn unit(&self) -> String {
        if self.tabs { "\t".into() } else { " ".repeat(self.indent) }
    }

    /// Deletes what is before the caret, which is one whole step in the space at the start of a line.
    fn delete_back(&mut self, s: &mut State, step: Step, time: f64) {
        let e = &mut s.editor;
        let before = &self.text[Editor::line(self.text, e.caret).start..e.caret];
        let spaces = before.len();
        let steps = !before.is_empty() && before.bytes().all(|b| b == b' ');
        if e.selection().is_empty() && step == Step::Letter && steps {
            let less = (spaces - 1) % self.indent + 1;
            e.replace(self.text, e.caret - less..e.caret, "", time);
        } else {
            e.delete(self.text, false, step, time);
        }
    }

    /// The whole lines that are selected.
    fn chosen_lines(&self, e: &Editor) -> Range<usize> {
        let part = e.selection();
        // A line of which nothing is selected but its start does not count.
        let last = &self.text[part.clone()];
        let end = if last.ends_with('\n') { part.end - 1 } else { part.end };
        Editor::line(self.text, part.start).start..Editor::line(self.text, end).end
    }

    /// Changes every selected line from this byte of it on, and keeps them selected.
    fn change_lines(
        &mut self,
        s: &mut State,
        time: f64,
        from: usize,
        change: impl Fn(&str) -> String,
    ) {
        let (caret, chosen) = (s.editor.caret, s.editor.selection());
        let part = self.chosen_lines(&s.editor);
        let old = &self.text[part.clone()];
        let new = old.split('\n').map(change).collect::<Vec<_>>().join("\n");
        if new == old {
            return;
        }
        let single = !old.contains('\n') && chosen.is_empty();
        let (start, behind) = (part.start, part.end - caret.min(part.end));
        let (len, column) = (new.len(), caret.saturating_sub(part.start));
        s.editor.replace(self.text, part, &new, time);
        if single {
            // The caret stays at its letter, which only moves behind the change.
            let column = if column < from { column } else { len.saturating_sub(behind).max(from) };
            s.editor.go(start + column, false);
        } else {
            (s.editor.anchor, s.editor.caret) = (start, start + len);
        }
    }

    /// Moves lines further in or out. Without several lines it only writes some space.
    fn move_lines(&mut self, s: &mut State, out: bool, time: f64) {
        let part = s.editor.selection();
        let unit = self.unit();
        if !out && !self.text[part.clone()].contains('\n') {
            let line = Editor::line(self.text, part.start);
            let column = self.text[line.start..part.start].chars().count();
            let new = if self.tabs { unit } else { " ".repeat(self.indent - column % self.indent) };
            s.editor.insert(self.text, &new, time);
            return;
        }
        let most = self.indent;
        self.change_lines(s, time, 0, move |line| {
            if !out {
                return if line.trim_end_matches('\r').is_empty() {
                    line.into()
                } else {
                    format!("{unit}{line}")
                };
            }
            if let Some(rest) = line.strip_prefix('\t') {
                return rest.into();
            }
            let spaces = line.bytes().take(most).take_while(|b| *b == b' ').count();
            line[spaces..].into()
        });
    }

    /// Makes lines a comment, or takes that away when all of them are one.
    fn comment(&mut self, s: &mut State, time: f64) {
        let Some(sign) = self.syntax.comment_sign() else { return };
        let part = self.chosen_lines(&s.editor);
        let lines = || self.text[part.clone()].split('\n').filter(|l| !l.trim().is_empty());
        let all = lines().all(|l| l.trim_start().starts_with(sign));
        let least = lines().map(|l| space(l).len()).min().unwrap_or(0);
        self.change_lines(s, time, least, move |line| {
            if line.trim().is_empty() {
                return line.into();
            }
            if all {
                let (space, rest) = line.split_at(space(line).len());
                let rest = &rest[sign.len()..];
                return format!("{space}{}", rest.strip_prefix(' ').unwrap_or(rest));
            }
            let at = if line.is_char_boundary(least) { least } else { 0 };
            format!("{}{sign} {}", &line[..at], &line[at..])
        });
    }
}
