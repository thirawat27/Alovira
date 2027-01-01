//! What the keys and the clipboard do with the text of a field.

use std::ops::Range;

use alovira_core::access::{AccessNode, AccessRequest, Role};
use alovira_core::input::{Event, Key};
use alovira_core::text::reads_from_right;
use alovira_core::{Cursor, Id, Mark, Rect, Response, Sense, Ui, Vec2, vec2};

use super::{Form, State, TextField, lay_out_marked, submitted_key};
use crate::editor::{Editor, Step};
use crate::util::{asked, asked_selection, boundary, with};

/// Takes what was pasted, as text of one or `many` lines.
pub(crate) fn take_pasted(ui: &mut Ui, many: bool) -> Option<String> {
    Some(clean(&ui.ctx.input.paste.take()?, many))
}

/// Text from another program without what a field cannot show, in one or `many` lines.
fn clean(text: &str, many: bool) -> String {
    // Lines end in one of three ways, and the one of old Macs is a return alone.
    let mut text = text.replace("\r\n", "\n").replace('\r', "\n");
    if !many {
        // Tabs and ends of lines part words, so they must not just go.
        let parts = text.split(['\t', '\n']).filter(|p| !p.is_empty());
        text = parts.collect::<Vec<_>>().join(" ");
    }
    text.retain(|c| !c.is_control() || matches!(c, '\t' | '\n'));
    text
}

impl TextField<'_> {
    /// What the field takes of a new text that replaces a part of the old one.
    pub(super) fn taken(&self, new: &str, replaced: Range<usize>) -> String {
        let count = |s: &str| s.chars().count();
        let left = |most: usize| {
            most.saturating_sub(count(self.text) - count(&self.text[replaced.clone()]))
        };
        let wanted = |c: &char| self.accept.as_ref().is_none_or(|f| f(*c));
        new.chars().filter(wanted).take(self.most.map_or(usize::MAX, left)).collect()
    }

    /// Goes to about the same place in the line above or below, or to the end of the text.
    fn go_to_line(
        &self,
        ui: &mut Ui,
        e: &mut Editor,
        (up, selects): (bool, bool),
        wrap: Option<f32>,
    ) {
        let style = ui.ctx.theme.body();
        let layout = lay_out_marked(ui, self.text, &e.marks, &style, wrap);
        let (row, x) = (layout.line_of(e.caret), layout.caret(e.caret).min.x);
        let to = match up {
            true if row == 0 => 0,
            true => layout.index_in_line(row - 1, x),
            false if row + 1 == layout.lines.len() => self.text.len(),
            false => layout.index_in_line(row + 1, x),
        };
        e.go(to, selects);
    }

    /// Does what a letter stands for together with the command key.
    pub(super) fn shortcut(&mut self, ui: &mut Ui, s: &mut State, letter: char) {
        let (time, again) = (ui.ctx.time(), ui.ctx.input.modifiers.shift);
        let (edits, e) = (!self.read_only, &mut s.editor);
        let marks = edits && self.marks.is_some();
        let chosen = e.selection();
        match letter {
            'a' => (e.anchor, e.caret) = (0, self.text.len()),
            'z' if edits => _ = e.travel(self.text, again),
            'y' if edits && !cfg!(target_os = "macos") => _ = e.travel(self.text, true),
            'c' | 'x' if !self.password && !chosen.is_empty() => {
                let copy = &self.text[chosen.clone()];
                ui.ctx.copy_text(copy);
                s.copied = (copy.into(), e.marks_in(&chosen));
                if letter == 'x' && edits {
                    e.insert(self.text, "", time);
                }
            }
            'b' if marks => e.toggle_mark(self.text, Mark::BOLD),
            'i' if marks => e.toggle_mark(self.text, Mark::ITALIC),
            'u' if marks => e.toggle_mark(self.text, Mark::UNDERLINE),
            // Not for a text field, maybe a shortcut of the program.
            _ => ui.ctx.input.apply(&Event::Key(Key::Char(letter)), time),
        }
    }

    /// Keys that edit or leave the field. Returns whether one was pressed.
    pub(super) fn keys(&mut self, ui: &mut Ui, s: &mut State, wrap: Option<f32>) -> bool {
        let (m, time) = (ui.ctx.input.modifiers, ui.ctx.time());
        let (many, edits) = (self.rows > 1, !self.read_only);
        // Steps of a word would tell where the words of a password are.
        let by_words = (m.ctrl || m.alt) && !self.password;
        let step = if by_words { Step::Word } else { Step::Letter };
        let keys = ui.ctx.input.take_keys();
        let any = !keys.is_empty();
        for key in keys {
            // The caret goes where the arrow points, whatever side the text is read from. What is mirrored
            // already has them the other way around.
            let other = reads_from_right(&self.text[Editor::line(self.text, s.editor.caret)]);
            let key = match key {
                Key::Left if other != ui.ctx.is_mirrored() => Key::Right,
                Key::Right if other != ui.ctx.is_mirrored() => Key::Left,
                key => key,
            };
            let e = &mut s.editor;
            let chosen = e.selection();
            match key {
                Key::Left if !m.shift && !chosen.is_empty() => e.go(chosen.start, false),
                Key::Right if !m.shift && !chosen.is_empty() => e.go(chosen.end, false),
                Key::Left => e.go(Editor::before(self.text, e.caret, step), m.shift),
                Key::Right => e.go(Editor::after(self.text, e.caret, step), m.shift),
                Key::Home => e.go(Editor::line(self.text, e.caret).start, m.shift),
                Key::End => e.go(Editor::line(self.text, e.caret).end, m.shift),
                Key::Up if !many => e.go(0, m.shift),
                Key::Down if !many => e.go(self.text.len(), m.shift),
                Key::Up | Key::Down => self.go_to_line(ui, e, (key == Key::Up, m.shift), wrap),
                Key::Backspace if edits => e.delete(self.text, false, step, time),
                Key::Delete if edits => e.delete(self.text, true, step, time),
                Key::Enter if many && edits => {
                    let new = self.taken("\n", chosen);
                    if !new.is_empty() {
                        s.editor.insert(self.text, &new, time);
                    }
                }
                Key::Enter => {
                    if let Some(id) = ui.ctx.focus() {
                        let frame = ui.ctx.frame();
                        ui.ctx.set(submitted_key(id), frame);
                    }
                    ui.ctx.set_focus(None);
                }
                Key::Escape => ui.ctx.set_focus(None),
                Key::Char(c) if m.command => self.shortcut(ui, s, c),
                Key::Char(_) | Key::Space => {}
                _ => ui.ctx.input.apply(&Event::Key(key), time),
            }
        }
        any
    }

    /// The button that clears the text. It lies on top of the field.
    pub(super) fn clear_button(
        &mut self,
        ui: &mut Ui,
        s: &mut State,
        field: &mut Response,
    ) -> Option<Rect> {
        if !self.search || self.read_only || self.text.is_empty() {
            return None;
        }
        let id = field.id.with("clear");
        let center = vec2(field.rect.max.x - 19.0, field.rect.center().y);
        let place = Rect::from_center_size(center, Vec2::splat(20.0));
        let r = ui.interact(id, place, Sense::Click);
        if r.hovered {
            ui.ctx.set_cursor(Cursor::Arrow);
        }
        let name = ui.ctx.theme.words.clear_text;
        ui.describe(|| AccessNode::new(id, Role::Button, place, name));
        if r.clicked {
            self.replace_all(s, "", ui.ctx.time());
            s.active = ui.ctx.time();
            ui.ctx.set_focus(Some(field.id));
            field.focused = true;
        }
        Some(place)
    }

    fn replace_all(&mut self, s: &mut State, new: &str, time: f64) {
        let all = 0..self.text.len();
        s.editor.type_plain();
        s.editor.replace(self.text, all, new, time);
    }

    /// Replaces the whole text of the field with an id, as if it was typed.
    pub(crate) fn rewrite(mut self, ui: &mut Ui, id: Id, new: &str) {
        let mut s: State = ui.ctx.take(id).unwrap_or_default();
        self.replace_all(&mut s, new, ui.ctx.time());
        s.active = ui.ctx.time();
        ui.ctx.set(id, s);
    }

    /// Takes what was typed and pasted. Keys belong to the input method while it composes.
    pub(super) fn take_input(
        &mut self,
        ui: &mut Ui,
        s: &mut State,
        wrap: Option<f32>,
        composing: bool,
    ) {
        let (time, many) = (ui.ctx.time(), self.rows > 1);
        if !composing && self.keys(ui, s, wrap) {
            s.active = time;
        }
        let pasted = take_pasted(ui, many).unwrap_or_default();
        let typed = std::mem::take(&mut ui.ctx.input.text);
        // The clipboard may have something else by now, and typing the same is no paste.
        let own = self.marks.is_some() && typed.is_empty() && !pasted.is_empty();
        let typed = typed.chars().filter(|c| !c.is_control() || (many && *c == '\n'));
        let typed: String = typed.chain(pasted.chars()).collect();
        let typed = self.taken(&typed, s.editor.selection());
        if !typed.is_empty() && !self.read_only {
            if own && typed == s.copied.0 {
                let at = s.editor.selection().start;
                s.editor.type_plain();
                s.editor.insert(self.text, &typed, time);
                s.editor.restyle(self.text, at, &s.copied.1);
            } else {
                s.editor.insert(self.text, &typed, time);
            }
            s.active = time;
        }
    }

    /// Takes everything that changes the text or the selection: keys, a screen reader, and the
    /// pointer, or a finger that just `tapped`. Returns what an input method composes.
    pub(super) fn take_all(
        &mut self,
        ui: &mut Ui,
        s: &mut State,
        r: &Response,
        form: &Form,
        tapped: bool,
    ) -> String {
        let writes = r.focused && !self.password && !self.read_only;
        let composition = if writes { ui.ctx.input.composition.clone() } else { String::new() };
        let composing = !composition.is_empty();
        if r.focused {
            self.take_input(ui, s, form.wrap, composing);
        }
        let wanted = |q: &AccessRequest| matches!(q, AccessRequest::SetText(_));
        if let Some(AccessRequest::SetText(new)) = asked(ui, r.id, wanted)
            && !self.read_only
        {
            let new = self.taken(&clean(&new, self.rows > 1), 0..self.text.len());
            self.replace_all(s, &new, ui.ctx.time());
        }
        if let Some((from, to)) = asked_selection(ui, r.id) {
            let [from, to] = [from, to].map(|i| boundary(self.text, self.to_text(i)));
            s.editor.go(from, false);
            s.editor.go(to, true);
            s.active = ui.ctx.time();
        }
        if composing {
            return composition;
        }
        if tapped {
            let press = with(*r, |r| {
                r.pressed = true;
                r.double_clicked = s.tapped;
            });
            self.point(ui, s, &press, form);
        } else if r.held && !ui.ctx.has_finger() {
            self.point(ui, s, r, form);
        }
        composition
    }
}
