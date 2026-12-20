//! Text fields.

use std::time::Duration;

use alovira_core::access::{AccessNode, AccessRequest, Role};
use alovira_core::input::{Event, Key};
use alovira_core::{
    Color, Corners, Cursor, Icon, Motion, Rect, Response, Sense, Ui, Vec2, Widget, rect, vec2,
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
        let step = if m.ctrl || m.alt { Step::Word } else { Step::Letter };
        let keys = ui.ctx.input.take_keys();
        let any = !keys.is_empty();
        for key in keys {
            let e = &mut s.editor;
            let chosen = e.selection();
            match key {
                Key::Left if !m.shift && !chosen.is_empty() => e.go(chosen.start, false),
                Key::Right if !m.shift && !chosen.is_empty() => e.go(chosen.end, false),
                Key::Left => {
                    // Jumping by words would tell where the words of a password are.
                    let step = if self.password { Step::Letter } else { step };
                    e.go(Editor::before(self.text, e.caret, step), m.shift);
                }
                Key::Right => {
                    let step = if self.password { Step::Letter } else { step };
                    e.go(Editor::after(self.text, e.caret, step), m.shift);
                }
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
}

impl Widget for TextField<'_> {
    fn show(mut self, ui: &mut Ui) -> Response {
        let id = ui.name(("field", &*self.hint));
        let many = self.rows > 1;
        let style = ui.ctx.theme.body();
        let row = (1.28 * style.size).ceil();
        let height = if many { row * self.rows as f32 + 22.0 } else { ui.ctx.theme.control_height };
        let width = self.width.unwrap_or(ui.available_width().clamp(80.0, 420.0));
        let corners = if many { Corners::Smooth(16.0) } else { Corners::Capsule };
        let mut r = ui.allocate_response(id, vec2(width, height), Sense::Drag);
        ui.focusable(&r);
        let area = r.rect;
        let before = self.text.clone();
        let time = ui.ctx.time();
        let mut s: State = ui.ctx.take(id).unwrap_or_default();
        s.editor.sync(self.text);

        if r.pressed {
            ui.ctx.set_focus(Some(id));
            r.focused = true;
        }
        if r.hovered {
            ui.ctx.set_cursor(Cursor::Text);
        }

        // The clear button lies on top of the field.
        let clear_id = id.with("clear");
        let clear = (self.search && !self.text.is_empty()).then(|| {
            let center = vec2(area.max.x - 19.0, area.center().y);
            let place = Rect::from_center_size(center, Vec2::splat(20.0));
            let c = ui.interact(clear_id, place, Sense::Click);
            if c.hovered {
                ui.ctx.set_cursor(Cursor::Arrow);
            }
            ui.describe(|| AccessNode::new(clear_id, Role::Button, place, "Clear text"));
            c
        });
        if clear.is_some_and(|c| c.clicked) {
            let all = 0..self.text.len();
            s.editor.replace(self.text, all, "", time);
            s.active = time;
            ui.ctx.set_focus(Some(id));
            r.focused = true;
        }

        let left = if self.icon.is_some() { 36.0 } else { 14.0 };
        let right = if clear.is_some() && !self.text.is_empty() { 34.0 } else { 14.0 };
        let top = if many { 11.0 } else { ((height - row) * 0.5).max(0.0) };
        let inner = Rect::from_min_max(
            area.min + vec2(left, top),
            vec2((area.max.x - right).max(area.min.x + left), area.max.y - top),
        );
        let wrap = many.then(|| inner.width().max(10.0));

        // Keys belong to the input method while it composes.
        let composition = if r.focused && !self.password {
            ui.ctx.input.composition.clone()
        } else {
            String::new()
        };
        let composing = !composition.is_empty();
        if r.focused {
            if !composing && self.keys(ui, &mut s, wrap) {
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
        let wanted = |q: &AccessRequest| matches!(q, AccessRequest::SetText(_));
        if let Some(AccessRequest::SetText(new)) = ui.ctx.take_access(id, wanted) {
            let all = 0..self.text.len();
            s.editor.replace(self.text, all, &new, time);
        }

        let (mut shown, mut layout);
        if r.held && !composing {
            shown = self.shown();
            layout = ui.layout_text(&shown, &style, wrap);
            let p = r.pointer.unwrap_or(inner.min) - inner.min + s.scroll;
            let at = self.to_text(layout.index_at(p));
            if r.double_clicked && !self.password {
                s.editor.caret = at;
                s.editor.select_word(self.text);
                s.active = time;
            } else if r.pressed {
                s.editor.go(at, ui.ctx.input.modifiers.shift);
                s.active = time;
            } else if r.delta != Vec2::ZERO || !inner.contains(r.pointer.unwrap_or(inner.min)) {
                // Going on past the edge keeps scrolling.
                s.editor.go(at, true);
                ui.ctx.request_repaint();
            }
        }

        // What is shown: the text with the composition in place of the selection.
        shown = self.shown();
        let chosen = s.editor.selection();
        let mut composed = 0..0;
        let caret = if composing {
            shown.replace_range(chosen.clone(), &composition);
            composed = chosen.start..chosen.start + composition.len();
            let at = ui.ctx.input.composition_caret.unwrap_or(composition.len());
            let mut at = at.min(composition.len());
            while !composition.is_char_boundary(at) {
                at -= 1;
            }
            chosen.start + at
        } else {
            self.to_shown(s.editor.caret)
        };
        layout = ui.layout_text(&shown, &style, wrap);
        let place = layout.caret(caret);

        // Scroll just enough to show the caret.
        let view = inner.size();
        if r.focused {
            let scroll = &mut s.scroll;
            scroll.x = scroll.x.min(place.min.x).max(place.min.x + 2.0 - view.x);
            scroll.y = scroll.y.min(place.min.y).max(place.max.y - view.y);
        }
        let most = (layout.size + vec2(if many { 0.0 } else { 2.0 }, 0.0) - view).max(Vec2::ZERO);
        s.scroll = s.scroll.min(most).max(Vec2::ZERO);
        let origin = inner.min - s.scroll;

        let hover = fade(ui.ctx, id.with("hover"), r.hovered);
        let focused = r.focused && ui.ctx.focus() == Some(id);
        let f = ui.ctx.animate(id.with("focus"), if focused { 1.0 } else { 0.0 }, Motion::SMOOTH);
        let f = f.clamp(0.0, 1.0);
        let accent = ui.ctx.theme.accent;
        let surface = if ui.surface.glass {
            let fill = ui.surface.fill().fade(1.0 + 0.4 * hover);
            ui.painter().fill(area, corners, fill);
            ui.surface
        } else {
            let mut m = ui.ctx.theme.regular;
            m.blur = m.blur.max(4.0);
            ui.glass(id, glass(area, corners, m), !many)
        };
        if f > 0.01 {
            ui.painter().stroke(area.expand(2.0), outer(corners), 2.0, accent.alpha(0.55 * f));
        }
        let icon_y = if many { area.min.y + 11.0 + row * 0.5 } else { area.center().y };
        let mut painter = ui.painter();
        if let Some(icon) = self.icon {
            painter.icon(vec2(area.min.x + 22.0, icon_y), 16.0, icon, surface.secondary());
        }
        if let Some(c) = clear.filter(|_| !self.text.is_empty()) {
            let disc = Rect::from_center_size(c.rect.center(), Vec2::splat(17.0));
            let ink = if surface.darkness > 0.5 { Color::BLACK } else { Color::WHITE };
            painter.fill(disc, Corners::Capsule, surface.tertiary());
            painter.icon(disc.center(), 12.0, Icon::Close, ink);
        }
        if shown.is_empty() {
            let hint = ui.layout_text(&self.hint, &style.max_lines(self.rows), Some(view.x));
            ui.painter().text(inner.min, &hint, surface.tertiary());
        }
        let mut painter = ui.painter().clipped(inner.expand(2.0));
        if f > 0.01 && !composing && !chosen.is_empty() {
            let (from, to) = (self.to_shown(chosen.start), self.to_shown(chosen.end));
            for part in layout.selection(from, to) {
                let part = part.translate(origin);
                painter.fill(part, Corners::Round(3.0), accent.alpha(0.30 * f));
            }
        }
        painter.text(origin, &layout, surface.text());
        for part in layout.selection(composed.start, composed.end) {
            let part = part.translate(origin);
            let line = rect(part.min.x, part.max.y - 2.0, part.width(), 1.4);
            painter.fill(line, Corners::Sharp, surface.text().fade(0.8));
        }
        if focused {
            let caret = place.translate(origin);
            let t = (time - s.active).rem_euclid(BLINK.1);
            if composing || t < BLINK.0 {
                let bar = rect(caret.min.x, caret.min.y + 1.0, 2.0, caret.height() - 2.0);
                painter.fill(bar, Corners::Round(1.0), accent);
            }
            let next = if t < BLINK.0 { BLINK.0 - t } else { BLINK.1 - t };
            ui.ctx.request_repaint_after(Duration::from_secs_f64(next.max(0.001)));
            let caret = rect(caret.min.x, caret.min.y, 1.0, caret.height());
            ui.ctx.set_text_caret(caret);
        }

        r.changed = *self.text != before;
        ui.ctx.set(id, s);
        ui.describe(|| {
            let role = if self.password {
                Role::PasswordInput
            } else if many {
                Role::MultilineTextInput
            } else if self.icon == Some(Icon::Search) {
                Role::SearchInput
            } else {
                Role::TextInput
            };
            AccessNode::new(id, role, area, self.hint.clone()).value(self.shown())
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
