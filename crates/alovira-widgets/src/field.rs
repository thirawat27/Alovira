//! Text fields.

use std::ops::Range;
use std::sync::Arc;
use std::time::Duration;

use alovira_core::access::{AccessNode, AccessRequest, Role};
use alovira_core::input::{Event, Key};
use alovira_core::{
    Color, Corners, Cursor, Icon, Id, Motion, Rect, Response, Sense, Surface, TextLayout,
    TextStyle, Ui, Vec2, Widget, rect, vec2,
};

use crate::editor::{Editor, Step};
use crate::util::{Text, fade, glass};

const BULLET: char = '\u{2022}';
/// Seconds the caret is visible, and of one blink.
const BLINK: (f64, f64) = (0.56, 1.06);

/// A field to type text into.
#[must_use = "a text field only appears with `ui.add`"]
pub struct TextField<'a> {
    hint: Text<'a>,
    text: &'a mut String,
    icon: Option<Icon>,
    password: bool,
    search: bool,
    rows: usize,
    width: Option<f32>,
}

#[derive(Default)]
struct State {
    editor: Editor,
    scroll: Vec2,
    /// When the caret last did something.
    active: f64,
    /// The finger that is on the field tapped it just before.
    tapped: bool,
}

impl State {
    /// Scrolls just enough to show the caret, and never past the end.
    fn show_caret(&mut self, c: &Content, view: Vec2, many: bool, focused: bool) {
        let (scroll, caret) = (&mut self.scroll, c.caret);
        if focused {
            scroll.x = scroll.x.min(caret.min.x).max(caret.min.x + 2.0 - view.x);
            scroll.y = scroll.y.min(caret.min.y).max(caret.max.y - view.y);
        }
        let room = vec2(if many { 0.0 } else { 2.0 }, 0.0);
        let most = (c.layout.size + room - view).max(Vec2::ZERO);
        *scroll = scroll.min(most).max(Vec2::ZERO);
    }
}

impl<'a> TextField<'a> {
    /// A field with a hint that shows while it is empty. Screen readers use the hint as its
    /// name.
    pub fn new(hint: impl Into<Text<'a>>, text: &'a mut String) -> Self {
        Self {
            hint: hint.into(),
            text,
            icon: None,
            password: false,
            search: false,
            rows: 1,
            width: None,
        }
    }

    /// Puts an icon at the start.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Shows dots instead of letters, and never copies them.
    pub fn password(mut self) -> Self {
        self.password = true;
        self
    }

    /// Adds a magnifier and a button that clears the text.
    pub fn search(mut self) -> Self {
        self.search = true;
        self.icon = Some(Icon::Search);
        self
    }

    /// Height in lines. More than one makes it wrap and accept the Enter key.
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self
    }

    /// Width in points. Otherwise it fills the space, up to 420.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Byte in what is shown for a byte in the text.
    fn to_shown(&self, at: usize) -> usize {
        if self.password { self.text[..at].chars().count() * BULLET.len_utf8() } else { at }
    }

    /// Byte in the text for a byte in what is shown.
    fn to_text(&self, shown: usize) -> usize {
        if self.password {
            let n = shown / BULLET.len_utf8();
            self.text.char_indices().nth(n).map_or(self.text.len(), |(i, _)| i)
        } else {
            shown.min(self.text.len())
        }
    }

    fn shown(&self) -> String {
        if self.password { self.text.chars().map(|_| BULLET).collect() } else { self.text.clone() }
    }

    /// Keys that edit or leave the field. Returns whether one was pressed.
    fn keys(&mut self, ui: &mut Ui, s: &mut State, wrap: Option<f32>) -> bool {
        let (m, time) = (ui.ctx.input.modifiers, ui.ctx.time());
        let many = self.rows > 1;
        // Steps of a word would tell where the words of a password are.
        let by_words = (m.ctrl || m.alt) && !self.password;
        let step = if by_words { Step::Word } else { Step::Letter };
        let keys = ui.ctx.input.take_keys();
        let any = !keys.is_empty();
        for key in keys {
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
                Key::Up | Key::Down => {
                    let style = ui.ctx.theme.body();
                    let layout = ui.layout_text(self.text, &style, wrap);
                    let (row, x) = (layout.line_of(e.caret), layout.caret(e.caret).min.x);
                    let to = match key {
                        Key::Up if row == 0 => 0,
                        Key::Up => layout.index_in_line(row - 1, x),
                        _ if row + 1 == layout.lines.len() => self.text.len(),
                        _ => layout.index_in_line(row + 1, x),
                    };
                    e.go(to, m.shift);
                }
                Key::Backspace => e.delete(self.text, false, step, time),
                Key::Delete => e.delete(self.text, true, step, time),
                Key::Enter if many => e.insert(self.text, "\n", time),
                Key::Enter => {
                    if let Some(id) = ui.ctx.focus() {
                        let frame = ui.ctx.frame();
                        ui.ctx.set(submitted_key(id), frame);
                    }
                    ui.ctx.set_focus(None);
                }
                Key::Escape => ui.ctx.set_focus(None),
                Key::Char(c) if m.command => match c {
                    'a' => (e.anchor, e.caret) = (0, self.text.len()),
                    'z' => _ = e.travel(self.text, m.shift),
                    'y' if !cfg!(target_os = "macos") => _ = e.travel(self.text, true),
                    'c' | 'x' if !self.password && !chosen.is_empty() => {
                        ui.ctx.copy_text(&self.text[chosen]);
                        if c == 'x' {
                            e.insert(self.text, "", time);
                        }
                    }
                    // Not for a text field, maybe a shortcut of the program.
                    _ => ui.ctx.input.apply(&Event::Key(key), time),
                },
                Key::Char(_) | Key::Space => {}
                _ => ui.ctx.input.apply(&Event::Key(key), time),
            }
        }
        any
    }

    /// The button that clears the text. It lies on top of the field.
    fn clear_button(&mut self, ui: &mut Ui, s: &mut State, field: &mut Response) -> Option<Rect> {
        if !self.search || self.text.is_empty() {
            return None;
        }
        let id = field.id.with("clear");
        let center = vec2(field.rect.max.x - 19.0, field.rect.center().y);
        let place = Rect::from_center_size(center, Vec2::splat(20.0));
        let r = ui.interact(id, place, Sense::Click);
        if r.hovered {
            ui.ctx.set_cursor(Cursor::Arrow);
        }
        ui.describe(|| AccessNode::new(id, Role::Button, place, "Clear text"));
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
    fn take_input(&mut self, ui: &mut Ui, s: &mut State, wrap: Option<f32>, composing: bool) {
        let (time, many) = (ui.ctx.time(), self.rows > 1);
        if !composing && self.keys(ui, s, wrap) {
            s.active = time;
        }
        let pasted = ui.ctx.input.paste.take().unwrap_or_default();
        let typed: String = std::mem::take(&mut ui.ctx.input.text)
            .chars()
            .chain(pasted.replace("\r\n", "\n").chars())
            .filter(|c| !c.is_control() || (many && *c == '\n'))
            .collect();
        if !typed.is_empty() {
            s.editor.insert(self.text, &typed, time);
            s.active = time;
        }
    }

    /// Puts the caret where the pointer is, or selects up to there.
    fn point(&self, ui: &mut Ui, s: &mut State, r: &Response, form: &Form) {
        let time = ui.ctx.time();
        let layout = ui.layout_text(&self.shown(), &form.style, form.wrap);
        let pointer = r.pointer.unwrap_or(form.inner.min);
        let at = self.to_text(layout.index_at(pointer - form.inner.min + s.scroll));
        if r.double_clicked && !self.password {
            s.editor.caret = at;
            s.editor.select_word(self.text);
            s.active = time;
        } else if r.pressed {
            s.editor.go(at, ui.ctx.input.modifiers.shift);
            s.active = time;
        } else if r.delta != Vec2::ZERO || !form.inner.contains(pointer) {
            // Going on past the edge keeps scrolling.
            s.editor.go(at, true);
            ui.ctx.request_repaint();
        }
    }

    /// Lays out what is shown: the text with the composition in place of the selection.
    fn lay_out(&self, ui: &mut Ui, s: &State, form: &Form, composition: &str) -> Content {
        let mut shown = self.shown();
        let chosen = s.editor.selection();
        let mut composed = 0..0;
        let caret = if composition.is_empty() {
            self.to_shown(s.editor.caret)
        } else {
            shown.replace_range(chosen.clone(), composition);
            composed = chosen.start..chosen.start + composition.len();
            let at = ui.ctx.input.composition_caret.unwrap_or(composition.len());
            let mut at = at.min(composition.len());
            while !composition.is_char_boundary(at) {
                at -= 1;
            }
            chosen.start + at
        };
        let chosen = match composition.is_empty() {
            true => self.to_shown(chosen.start)..self.to_shown(chosen.end),
            false => 0..0,
        };
        let layout = ui.layout_text(&shown, &form.style, form.wrap);
        Content { caret: layout.caret(caret), layout, chosen, composed }
    }

    /// Draws the field without its text, and returns what the text is drawn on.
    fn draw_frame(&self, ui: &mut Ui, r: &Response, form: &Form, f: f32, clear: bool) -> Surface {
        let (area, corners, id) = (r.rect, form.corners, r.id);
        let hover = fade(ui.ctx, id.with("hover"), r.hovered);
        let surface = if ui.surface.glass {
            let fill = ui.surface.fill().fade(1.0 + 0.4 * hover);
            ui.painter().fill(area, corners, fill);
            ui.surface
        } else {
            let mut m = ui.ctx.theme.regular;
            m.blur = m.blur.max(4.0);
            ui.glass(id, glass(area, corners, m), self.rows == 1)
        };
        let accent = ui.ctx.theme.accent;
        let mut painter = ui.painter();
        if f > 0.01 {
            painter.stroke(area.expand(2.0), outer(corners), 2.0, accent.alpha(0.55 * f));
        }
        if let Some(icon) = self.icon {
            let center = vec2(area.min.x + 22.0, form.icon_y);
            painter.icon(center, 16.0, icon, surface.secondary());
        }
        if clear {
            let center = vec2(area.max.x - 19.0, area.center().y);
            let disc = Rect::from_center_size(center, Vec2::splat(17.0));
            let ink = if surface.darkness > 0.5 { Color::BLACK } else { Color::WHITE };
            painter.fill(disc, Corners::Capsule, surface.tertiary());
            painter.icon(disc.center(), 12.0, Icon::Close, ink);
        }
        surface
    }

    /// Draws the hint or the text, with the selection and what the input method composes.
    fn draw_text(&self, ui: &mut Ui, c: &Content, form: &Form, surface: Surface, at: Vec2, f: f32) {
        if c.layout.text().is_empty() {
            let style = form.style.max_lines(self.rows);
            let hint = ui.layout_text(&self.hint, &style, Some(form.inner.width()));
            ui.painter().text(form.inner.min, &hint, surface.tertiary());
        }
        let accent = ui.ctx.theme.accent;
        let mut painter = ui.painter().clipped(form.inner.expand(2.0));
        if f > 0.01 && !c.chosen.is_empty() {
            for part in c.layout.selection(c.chosen.start, c.chosen.end) {
                painter.fill(part.translate(at), Corners::Round(3.0), accent.alpha(0.30 * f));
            }
        }
        painter.text(at, &c.layout, surface.text());
        for part in c.layout.selection(c.composed.start, c.composed.end) {
            let part = part.translate(at);
            let line = rect(part.min.x, part.max.y - 2.0, part.width(), 1.4);
            painter.fill(line, Corners::Sharp, surface.text().fade(0.8));
        }
    }

    fn role(&self) -> Role {
        if self.password {
            Role::PasswordInput
        } else if self.rows > 1 {
            Role::MultilineTextInput
        } else if self.icon == Some(Icon::Search) {
            Role::SearchInput
        } else {
            Role::TextInput
        }
    }
}

/// Places and style of a field.
struct Form {
    style: TextStyle,
    corners: Corners,
    /// Where the text is.
    inner: Rect,
    /// Width at which the text wraps, in a field with more than one line.
    wrap: Option<f32>,
    icon_y: f32,
}

/// What stands in a field, with ranges in the text that is shown.
struct Content {
    layout: Arc<TextLayout>,
    caret: Rect,
    chosen: Range<usize>,
    composed: Range<usize>,
}

/// Draws the blinking caret, and tells the input method where it is.
fn draw_caret(ui: &mut Ui, caret: Rect, inner: Rect, since: f64, steady: bool) {
    let t = since.rem_euclid(BLINK.1);
    if steady || t < BLINK.0 {
        let bar = rect(caret.min.x, caret.min.y + 1.0, 2.0, caret.height() - 2.0);
        let accent = ui.ctx.theme.accent;
        ui.painter().clipped(inner.expand(2.0)).fill(bar, Corners::Round(1.0), accent);
    }
    let next = if t < BLINK.0 { BLINK.0 - t } else { BLINK.1 - t };
    ui.ctx.request_repaint_after(Duration::from_secs_f64(next.max(0.001)));
    ui.ctx.set_text_caret(rect(caret.min.x, caret.min.y, 1.0, caret.height()));
}

impl Widget for TextField<'_> {
    fn show(mut self, ui: &mut Ui) -> Response {
        let id = ui.name(("field", &*self.hint));
        let many = self.rows > 1;
        let style = ui.ctx.theme.body();
        let row = (1.28 * style.size).ceil();
        let height = if many { row * self.rows as f32 + 22.0 } else { ui.ctx.theme.control_height };
        let width = self.width.unwrap_or(ui.available_width().clamp(80.0, 420.0));
        let sense = ui.ctx.drag_sense();
        let mut r = ui.allocate_response(id, vec2(width, height), sense);
        ui.focusable(&r);
        let area = r.rect;
        let before = self.text.clone();
        let mut s: State = ui.ctx.take(id).unwrap_or_default();
        s.editor.sync(self.text);

        // A finger that lands may be about to scroll, so it counts when it is lifted.
        let finger = ui.ctx.has_finger();
        let tapped = finger && r.released && r.clicked;
        if r.pressed {
            s.tapped = r.double_clicked;
        }
        if tapped || (r.pressed && !finger) {
            ui.ctx.set_focus(Some(id));
            r.focused = true;
        }
        if r.hovered {
            ui.ctx.set_cursor(Cursor::Text);
        }
        let clear = self.clear_button(ui, &mut s, &mut r).is_some();

        let left = if self.icon.is_some() { 36.0 } else { 14.0 };
        let right = if clear && !self.text.is_empty() { 34.0 } else { 14.0 };
        let top = if many { 11.0 } else { ((height - row) * 0.5).max(0.0) };
        let inner = Rect::from_min_max(
            area.min + vec2(left, top),
            vec2((area.max.x - right).max(area.min.x + left), area.max.y - top),
        );
        let form = Form {
            style,
            corners: if many { Corners::Smooth(16.0) } else { Corners::Capsule },
            inner,
            wrap: many.then(|| inner.width().max(10.0)),
            icon_y: if many { area.min.y + 11.0 + row * 0.5 } else { area.center().y },
        };

        let composition = if r.focused && !self.password {
            ui.ctx.input.composition.clone()
        } else {
            String::new()
        };
        let composing = !composition.is_empty();
        if r.focused {
            self.take_input(ui, &mut s, form.wrap, composing);
        }
        let wanted = |q: &AccessRequest| matches!(q, AccessRequest::SetText(_));
        if let Some(AccessRequest::SetText(new)) = ui.ctx.take_access(id, wanted) {
            self.replace_all(&mut s, &new, ui.ctx.time());
        }
        if !composing && tapped {
            let press = Response { pressed: true, double_clicked: s.tapped, ..r };
            self.point(ui, &mut s, &press, &form);
        } else if r.held && !composing && !finger {
            self.point(ui, &mut s, &r, &form);
        }

        let content = self.lay_out(ui, &s, &form, &composition);
        s.show_caret(&content, inner.size(), many, r.focused);
        let origin = inner.min - s.scroll;
        let focused = r.focused && ui.ctx.focus() == Some(id);
        let f = ui.ctx.animate(id.with("focus"), if focused { 1.0 } else { 0.0 }, Motion::SMOOTH);
        let f = f.clamp(0.0, 1.0);
        let surface = self.draw_frame(ui, &r, &form, f, clear && !self.text.is_empty());
        self.draw_text(ui, &content, &form, surface, origin, f);
        if focused {
            let since = ui.ctx.time() - s.active;
            draw_caret(ui, content.caret.translate(origin), inner, since, composing);
        }

        r.changed = *self.text != before;
        ui.ctx.set(id, s);
        ui.describe(|| {
            AccessNode::new(id, self.role(), area, self.hint.clone()).value(self.shown())
        });
        r
    }
}

/// Corners of the outline around a field.
fn outer(c: Corners) -> Corners {
    match c {
        Corners::Smooth(r) => Corners::Smooth(r + 2.0),
        other => other,
    }
}

/// Where a field notes the frame in which Enter was pressed.
pub(crate) fn submitted_key(id: alovira_core::Id) -> alovira_core::Id {
    id.with("submitted")
}
