//! Code that is written.

mod find;
mod keys;
mod lines;

use std::ops::{Range, RangeInclusive};
use std::sync::Arc;

use alovira_core::access::{AccessNode, AccessRequest, Role};
use alovira_core::{
    Corners, Cursor, Id, Motion, Rect, Response, Sense, Span, TextLayout, TextStyle, Ui, Vec2,
    Widget, rect, vec2,
};

use self::find::{Find, find_height};
use self::lines::Lines;
use super::code_style;
use super::syntax::Syntax;
use crate::editor::Editor;
use crate::field::{draw_caret, left_its_place, take_pasted};
use crate::scroll::Scroll;
use crate::util::{Text, asked, asked_selection, boundary, fade, in_view, turning_arrow, with};

/// Space around the code.
const PADDING: f32 = 10.0;
/// Width of the arrows that hide a block.
const ARROW: f32 = 16.0;

/// A place to write code, with colors, numbers, blocks that can be hidden, and a bar that finds and
/// replaces. Only the lines that can be seen are laid out, so that a file may be long.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{CodeEditor, Syntax};
///
/// fn file(ui: &mut Ui, code: &mut String) {
///     let editor = CodeEditor::new("main.rs", code).syntax(&Syntax::RUST).height(300.0);
///     if ui.add(editor).changed() {
///         // Save it, or look for mistakes.
///     }
/// }
/// ```
///
/// Next to the keys of a [`TextField`](crate::TextField), these work:
///
/// - Enter begins the next line as far in as the last one. Tab and Shift+Tab move lines.
/// - Ctrl+F finds and Ctrl+H replaces, Ctrl+/ makes comments.
/// - Ctrl+Shift+\[ and \] hide a block and show it again.
/// - Escape and then Tab goes on to the next widget.
#[must_use = "it only appears with `ui.add`"]
pub struct CodeEditor<'a> {
    name: Text<'a>,
    text: &'a mut String,
    syntax: &'a Syntax,
    spans: &'a [Span],
    marked: Vec<RangeInclusive<usize>>,
    height: Option<f32>,
    indent: usize,
    tabs: bool,
    numbers: bool,
    read_only: bool,
}

#[derive(Clone, Debug, Default)]
struct State {
    editor: Editor,
    lines: Lines,
    /// The version of the text that the lines belong to.
    fitted: u64,
    find: Option<Find>,
    /// Where the caret was when it began to go up or down.
    goal: Option<f32>,
    /// The caret has to come into sight.
    follow: bool,
    /// The Tab key goes to the next widget.
    leaves: bool,
    /// The press that goes on is the second one of a double click.
    double: bool,
    /// When the caret moved, for its blinking.
    active: f64,
}

impl State {
    /// Fits the lines to the text, if the editor changed it or found it changed.
    fn follow_text(&mut self, text: &str, syntax: &Syntax) {
        if self.fitted != self.editor.version() || self.lines.syntax() != Some(*syntax) {
            self.lines.update(text, syntax);
            self.fitted = self.editor.version();
        }
    }
}

/// Places in the editor.
struct Form {
    style: TextStyle,
    /// Height of a line, and how far down in it the text begins.
    row: f32,
    down: f32,
    /// Where the code is, and the numbers before it.
    view: Rect,
    gutter: Rect,
}

impl<'a> CodeEditor<'a> {
    /// An editor for this text. The name is for screen readers, such as the one of the file.
    pub fn new(name: impl Into<Text<'a>>, text: &'a mut String) -> Self {
        Self {
            name: name.into(),
            text,
            syntax: &Syntax::PLAIN,
            spans: &[],
            marked: Vec::new(),
            height: None,
            indent: 4,
            tabs: false,
            numbers: true,
            read_only: false,
        }
    }

    /// The language, which colors the words.
    pub fn syntax(mut self, syntax: &'a Syntax) -> Self {
        self.syntax = syntax;
        self
    }

    /// Colors and styles for some bytes of the text, over those of the language. For what a program
    /// knows about the code, such as a line below a mistake.
    pub fn spans(mut self, spans: &'a [Span]) -> Self {
        self.spans = spans;
        self
    }

    /// Marks some lines, counted from 1.
    pub fn mark(mut self, lines: RangeInclusive<usize>) -> Self {
        self.marked.push(lines);
        self
    }

    /// Height in points. Otherwise it takes what is left.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// How many spaces one step further in is. Usually 4.
    pub fn indent(mut self, spaces: usize) -> Self {
        self.indent = spaces.clamp(1, 16);
        self
    }

    /// Writes tabs instead of spaces.
    pub fn tabs(mut self) -> Self {
        self.tabs = true;
        self
    }

    /// Leaves out the numbers of the lines.
    pub fn no_numbers(mut self) -> Self {
        self.numbers = false;
        self
    }

    /// Lets the user select, copy and find, but not change the text.
    pub fn read_only(mut self) -> Self {
        self.read_only = true;
        self
    }

    fn form(&self, ui: &mut Ui, s: &State, area: Rect) -> Form {
        let style = code_style(ui);
        let unit = ui.layout_text("0", &style, None).size;
        let digits = s.lines.len().to_string().len().max(2) as f32;
        let numbers = if self.numbers { PADDING + digits * unit.x } else { 4.0 };
        let gutter = (numbers + ARROW + 4.0).min(0.5 * area.width());
        let middle = area.min.x + gutter;
        let row = (unit.y * 1.2).round().max(1.0);
        Form {
            style,
            row,
            down: 0.5 * (row - unit.y),
            view: Rect::from_min_max(vec2(middle, area.min.y), area.max),
            gutter: Rect::from_min_max(area.min, vec2(middle, area.max.y)),
        }
    }

    /// Lays out a line, with its colors.
    fn lay_out_line(&self, ui: &mut Ui, s: &State, line: usize) -> Arc<TextLayout> {
        let range = s.lines.range(line);
        let text = self.text[range.clone()].trim_end_matches('\r');
        let mut spans = self.syntax.line_spans(text, s.lines.open(line), &ui.ctx.theme);
        for own in self.spans {
            let (from, to) = (own.range.start.max(range.start), own.range.end.min(range.end));
            if from < to {
                spans.push(Span::new(from - range.start..to - range.start, own.mark));
            }
        }
        let style = code_style(ui);
        ui.layout_marked(text, &spans, &style, None)
    }

    /// The byte nearest to a place in a row.
    fn byte_in_row(&self, ui: &mut Ui, s: &State, row: usize, x: f32) -> usize {
        let line = s.lines.in_row(row);
        let layout = self.lay_out_line(ui, s, line);
        s.lines.range(line).start + layout.index_in_line(0, x).min(layout.text().len())
    }

    /// Puts the caret where the pointer is, or selects up to there.
    fn point(&self, ui: &mut Ui, s: &mut State, r: &Response, form: &Form, shown: Vec2) {
        let p = r.pointer.unwrap_or(form.view.min);
        let y = f64::from(p.y - form.view.min.y - PADDING) + f64::from(shown.y);
        let row = (y.max(0.0) / f64::from(form.row)) as usize;
        let at = self.byte_in_row(ui, s, row, p.x - form.view.min.x + shown.x);
        s.goal = None;
        s.active = ui.ctx.time();
        if r.double_clicked {
            s.editor.caret = at;
            s.editor.select_word(self.text);
        } else if r.pressed {
            s.editor.go(at, ui.ctx.input.modifiers.shift);
        } else if s.double && !left_its_place(&ui.ctx.input, p) {
            // Still a double click.
        } else if r.delta != Vec2::ZERO || !form.view.contains(p) {
            // Going on past the edge keeps scrolling.
            s.editor.go(at, true);
            s.follow = true;
            ui.ctx.request_repaint();
        }
    }

    /// Gives the editor the focus when it is clicked, and moves the caret.
    fn take_pointer(&self, ui: &mut Ui, s: &mut State, r: &mut Response, form: &Form, shown: Vec2) {
        // A finger that lands may be about to scroll, so it counts when it is lifted.
        let finger = ui.ctx.has_finger();
        let tapped = finger && r.released && r.clicked;
        if r.pressed {
            s.double = r.double_clicked;
        }
        if tapped || (r.pressed && !finger) {
            ui.ctx.set_focus(Some(r.id));
            r.focused = true;
            s.leaves = false;
        }
        if tapped {
            let press = with(*r, |r| {
                r.pressed = true;
                r.double_clicked = s.double;
            });
            self.point(ui, s, &press, form, shown);
        } else if r.held && !finger {
            self.point(ui, s, r, form, shown);
        }
        if r.hovered {
            ui.ctx.set_cursor(Cursor::Text);
        }
    }

    /// Takes keys, what is typed and pasted, and what a screen reader writes. Returns what an input
    /// method composes.
    fn take_text(&mut self, ui: &mut Ui, s: &mut State, r: &Response, page: usize) -> String {
        let time = ui.ctx.time();
        let written = |q: &AccessRequest| matches!(q, AccessRequest::SetText(_));
        if let Some(AccessRequest::SetText(new)) = asked(ui, r.id, written)
            && !self.read_only
        {
            s.editor.replace(self.text, 0..self.text.len(), &new, time);
        }
        if let Some((from, to)) = asked_selection(ui, r.id) {
            s.editor.go(boundary(self.text, from), false);
            s.editor.go(boundary(self.text, to), true);
        }
        if !r.focused {
            return String::new();
        }
        if !s.leaves {
            ui.ctx.keep_tab(r.id);
        }
        let composition = ui.ctx.input.composition.clone();
        if composition.is_empty() {
            self.take_keys(ui, s, page);
        }
        let pasted = take_pasted(ui, true).unwrap_or_default();
        let typed = std::mem::take(&mut ui.ctx.input.text);
        let typed = typed.chars().filter(|c| !c.is_control());
        let new: String = typed.chain(pasted.chars()).collect();
        if self.read_only {
            return String::new();
        }
        if !new.is_empty() {
            s.editor.insert(self.text, &new, time);
            (s.active, s.follow, s.leaves, s.goal) = (time, true, false, None);
        }
        composition
    }

    /// Scrolls just enough to show the caret.
    fn follow_caret(&self, ui: &mut Ui, s: &mut State, form: &Form, scroll: &Scroll) {
        if !std::mem::take(&mut s.follow) {
            return;
        }
        let line = s.lines.line_at(s.editor.caret);
        s.lines.show(line);
        let layout = self.lay_out_line(ui, s, line);
        let x = layout.caret(s.editor.caret - s.lines.range(line).start).min.x;
        let (at, view) = (scroll.offset(ui), form.view.size());
        let y = s.lines.row_of(line) as f32 * form.row;
        let to = vec2(
            in_view(at.x, (x - 24.0).max(0.0), 60.0, view.x),
            in_view(at.y, y, form.row + 2.0 * PADDING, view.y),
        );
        if to != at {
            scroll.scroll_to(ui, to);
        }
    }

    /// Draws one line of the code, with what lies behind it. Returns the place of the caret.
    fn draw_line(
        &self,
        ui: &mut Ui,
        s: &State,
        (line, at): (usize, Vec2),
        form: &Form,
        (found, composition): (&[Range<usize>], Option<&str>),
        f: f32,
    ) -> (Option<Rect>, f32) {
        let range = s.lines.range(line);
        let chosen = s.editor.selection();
        let has_caret = range.start <= s.editor.caret && s.editor.caret <= range.end;
        let (mut layout, mut caret) =
            (self.lay_out_line(ui, s, line), s.editor.caret.saturating_sub(range.start));
        let composed = composition.filter(|_| has_caret);
        if let Some(new) = composed {
            let mut text = layout.text().to_owned();
            caret = caret.min(text.len());
            text.insert_str(caret, new);
            layout = ui.layout_text(&text, &form.style, None);
        }
        let begins = at + vec2(0.0, form.down);
        let accent = ui.ctx.theme.accent;
        let (warning, ink) = (ui.ctx.theme.warning, ui.surface.text());
        let place = |from: usize, to: usize| {
            let (a, b) = (layout.caret(from).min.x, layout.caret(to).min.x);
            rect(at.x + a.min(b), at.y, (b - a).abs(), form.row)
        };
        let mut painter = ui.painter();
        let first = found.partition_point(|p| p.end <= range.start);
        for p in found[first..].iter().take_while(|p| p.start < range.end.max(range.start + 1)) {
            let (from, to) = (p.start.max(range.start), p.end.min(range.end));
            let part = place(from - range.start, to - range.start);
            painter.fill(part, Corners::Round(3.0), warning.alpha(0.3));
        }
        let (from, to) = (chosen.start.max(range.start), chosen.end.min(range.end));
        if f > 0.01 && !chosen.is_empty() && from <= to && chosen.end > range.start {
            let mut part = place(from - range.start, to - range.start);
            if chosen.end > range.end {
                // The break belongs to it as well.
                part.max.x += 0.4 * form.row;
            }
            painter.fill(part, Corners::Round(3.0), accent.alpha(0.3 * f));
        }
        painter.text(begins, &layout, ink);
        let mut end = caret;
        if let Some(new) = composed {
            end = caret + new.len();
            let part = place(caret, end);
            let under = rect(part.min.x, part.max.y - 2.0, part.width(), 1.4);
            painter.fill(under, Corners::Sharp, ink.fade(0.8));
        }
        let caret = has_caret.then(|| {
            let c = layout.caret(end.min(layout.text().len()));
            rect(at.x + c.min.x, at.y, 1.0, form.row)
        });
        (caret, layout.size.x)
    }

    /// Draws the number of a line and the arrow of its block, which can be clicked.
    fn show_beside(&self, ui: &mut Ui, id: Id, s: &mut State, line: usize, y: f32, form: &Form) {
        let gutter = form.gutter;
        let current = s.lines.line_at(s.editor.caret) == line;
        if self.numbers {
            let ink = if current { ui.surface.text() } else { ui.surface.tertiary() };
            let number = ui.layout_text(&(line + 1).to_string(), &form.style, None);
            let x = gutter.max.x - ARROW - 4.0 - number.size.x;
            ui.painter().text(vec2(x, y + form.down), &number, ink);
        }
        let Some(folded) = s.lines.block(line) else { return };
        let place = rect(gutter.max.x - ARROW - 2.0, y, ARROW, form.row);
        let id = id.with(("block", line));
        let r = ui.interact(id, place, Sense::Click);
        let seen = fade(ui.ctx, id.with("seen"), r.hovered || folded || current);
        let words = ui.ctx.theme.words;
        ui.describe(|| {
            let what = if folded { words.unfold } else { words.fold };
            let name = format!("{what}, {}", line + 1);
            AccessNode::new(id, Role::Button, place, name).expanded(!folded)
        });
        if r.hovered {
            ui.ctx.set_cursor(Cursor::Hand);
        }
        let ink = ui.surface.secondary().fade(0.35 + 0.65 * seen);
        let turned = if folded { 0.0 } else { 1.0 };
        turning_arrow(&mut ui.painter(), place.center(), turned, (3.5, 1.6), ink);
        if r.clicked || asked(ui, id, |q| *q == AccessRequest::Click).is_some() {
            s.lines.turn(line);
            // The caret must not be in what is hidden.
            let at = s.lines.line_at(s.editor.caret);
            let shown = s.lines.in_row(s.lines.row_of(at));
            if shown != at {
                s.editor.go(s.lines.range(shown).end, false);
            }
            ui.ctx.request_repaint();
        }
    }

    /// Draws the lines that can be seen.
    fn show_lines(
        &self,
        ui: &mut Ui,
        r: &Response,
        s: &mut State,
        (form, scroll): (&Form, Scroll),
        composition: &str,
        f: f32,
    ) {
        let places = s.find.as_mut().map(|f| f.places(self.text).to_vec()).unwrap_or_default();
        let composition = (!composition.is_empty()).then_some(composition);
        let longest = self.lay_out_line(ui, s, s.lines.longest).size.x;
        let (accent, fill) = (ui.ctx.theme.accent, ui.surface.fill());
        let whole = form.gutter.union(form.view);
        let caret_line = s.lines.line_at(s.editor.caret);
        let mut rows = Vec::new();
        let caret = scroll.show_rows(ui, form.row, s.lines.rows(), |ui, visible| {
            let start = ui.cursor();
            let (mut caret, mut widest) = (None, longest);
            for (i, row) in visible.enumerate() {
                let line = s.lines.in_row(row);
                let at = vec2(ui.area().min.x, start.y + i as f32 * form.row);
                rows.push((line, at.y));
                let band = rect(form.view.min.x, at.y, form.view.width(), form.row);
                if self.marked.iter().any(|m| m.contains(&(line + 1))) {
                    ui.painter().fill(band, Corners::Sharp, accent.alpha(0.14));
                } else if line == caret_line && s.editor.selection().is_empty() {
                    ui.painter().fill(band, Corners::Sharp, fill.fade(0.6 * f));
                }
                let (c, width) = self.draw_line(ui, s, (line, at), form, (&places, composition), f);
                caret = caret.or(c);
                widest = widest.max(width);
                if s.lines.block(line) == Some(true) {
                    let dots = ui.layout_text(" \u{22ef}", &form.style, None);
                    let ink = ui.surface.secondary();
                    ui.painter().text(at + vec2(width, form.down), &dots, ink);
                }
            }
            ui.reserve(vec2(widest + 40.0, 0.0));
            caret
        });
        ui.clipped(whole, |ui| {
            for (line, y) in rows {
                if self.marked.iter().any(|m| m.contains(&(line + 1))) {
                    let band = rect(form.gutter.min.x, y, form.gutter.width(), form.row);
                    ui.painter().fill(band, Corners::Sharp, accent.alpha(0.14));
                }
                self.show_beside(ui, r.id, s, line, y, form);
            }
        });
        if let Some(caret) = caret.filter(|_| r.focused && !self.read_only) {
            let since = ui.ctx.time() - s.active;
            draw_caret(ui, caret, form.view, since, composition.is_some());
        }
    }
}

impl Widget for CodeEditor<'_> {
    fn show(mut self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        let id = ui.name(("code editor", &*self.name));
        let height = self.height.unwrap_or(ui.available_height());
        let height = if height.is_finite() { height.max(80.0) } else { 400.0 };
        let whole = ui.allocate(vec2(ui.available_width(), height));
        let mut s: State = ui.ctx.take(id).unwrap_or_default();
        s.editor.sync(self.text, &[]);
        s.follow_text(self.text, self.syntax);
        let before = s.editor.version();

        let corners = ui.ctx.theme.corners(12.0, whole.size());
        let fill = ui.surface.fill();
        ui.painter().fill(whole, corners, fill);
        let bar = find_height(ui, &s).min(whole.height() - 40.0).max(0.0);
        let area = Rect::from_min_max(vec2(whole.min.x, whole.min.y + bar), whole.max);
        let form = self.form(ui, &s, area);
        let scroll = Scroll::both().id("code").insets(PADDING, PADDING).height(area.height());

        let sense = ui.ctx.drag_sense();
        let mut r = ui.interact(id, form.view, sense);
        ui.focusable(&r);
        let inside = |ui: &mut Ui| {
            ui.spacing = 0.0;
            let shown = scroll.shown(ui);
            self.take_pointer(ui, &mut s, &mut r, &form, shown);
            let page = (form.view.height() / form.row) as usize;
            let composition = self.take_text(ui, &mut s, &r, page.max(2) - 1);
            s.follow_text(self.text, self.syntax);
            self.follow_caret(ui, &mut s, &form, &scroll);
            let f =
                ui.ctx.animate(id.with("focus"), if r.focused { 1.0 } else { 0.0 }, Motion::SMOOTH);
            self.show_lines(ui, &r, &mut s, (&form, scroll), &composition, f.clamp(0.0, 1.0));
        };
        ui.at(id.with("lines"), form.view, inside);
        if bar > 0.0 {
            let place = rect(whole.min.x, whole.min.y, whole.width(), bar);
            self.show_find(ui, id, &mut s, place);
            let line = rect(whole.min.x, place.max.y - 1.0, whole.width(), 1.0);
            let ink = ui.surface.separator();
            ui.painter().fill(line, Corners::Sharp, ink);
        }

        r.changed = s.editor.version() != before;
        if r.changed || s.follow {
            ui.ctx.request_repaint();
        }
        let (from, caret) = (s.editor.anchor, s.editor.caret);
        ui.ctx.set(id, s);
        ui.focus_ring(id, whole, corners);
        ui.describe(|| {
            AccessNode::new(id, Role::MultilineTextInput, form.view, &*self.name)
                .value(self.text.as_str())
                .selection(from, caret)
        });
        r
    }
}
