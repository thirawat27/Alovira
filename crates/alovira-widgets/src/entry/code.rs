//! A field with a box for each digit of a code.

use alovira_core::access::{AccessNode, AccessRequest, Role};
use alovira_core::input::Key;
use alovira_core::{Corners, Cursor, Motion, Part, Response, Sense, Ui, Vec2, Widget, rect, vec2};

use super::digit;
use crate::field::{draw_caret, field_surface, submitted_key, take_pasted};
use crate::util::{Text, asked, fade, semibold};

/// A field for a code of some digits, such as the one of a message. It has a box for each of them.
///
/// [`ResponseExt::submitted`](crate::ResponseExt::submitted) tells that the last one was typed.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{CodeField, ResponseExt};
///
/// fn sign_in(ui: &mut Ui, code: &mut String) -> bool {
///     let field = ui.add(CodeField::new("Code from the message", code, 6));
///     field.submitted(ui)
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct CodeField<'a> {
    name: Text<'a>,
    code: &'a mut String,
    length: usize,
    letters: bool,
    password: bool,
    size: f32,
}

impl<'a> CodeField<'a> {
    const GAP: f32 = 8.0;

    /// A field for a code of this length. The name is not drawn, but screen readers say it.
    pub fn new(name: impl Into<Text<'a>>, code: &'a mut String, length: usize) -> Self {
        let length = length.clamp(1, 32);
        Self { name: name.into(), code, length, letters: false, password: false, size: 44.0 }
    }

    /// Takes the letters A to Z as well.
    pub fn letters(mut self) -> Self {
        self.letters = true;
        self
    }

    /// Shows dots instead of what is typed.
    pub fn password(mut self) -> Self {
        self.password = true;
        self
    }

    /// Height of a box in points. They get smaller where there is no room for all.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(20.0);
        self
    }

    /// What it takes of a text, up to a number of characters.
    fn taken(&self, text: &str, most: usize) -> String {
        let letter = |c: char| Some(c).filter(|c| self.letters && c.is_ascii_alphabetic());
        text.chars().filter_map(|c| digit(c).or(letter(c))).take(most).collect()
    }

    /// Takes what was typed and pasted.
    fn take_input(&mut self, ui: &mut Ui) {
        while ui.ctx.input.take_key(Key::Backspace) {
            self.code.pop();
        }
        if ui.ctx.input.take_key(Key::Escape) {
            ui.ctx.set_focus(None);
        }
        let typed = std::mem::take(&mut ui.ctx.input.text);
        let new = typed + &take_pasted(ui, false).unwrap_or_default();
        let left = self.length.saturating_sub(self.code.chars().count());
        let new = self.taken(&new, left);
        self.code.push_str(&new);
    }

    /// The boxes with what is in them.
    fn draw(&self, ui: &mut Ui, r: &Response, size: Vec2, since: f64) {
        let count = self.code.chars().count();
        let at = count.min(self.length - 1);
        let hover = fade(ui.ctx, r.id.with("hover"), r.hovered);
        let corners = ui.ctx.theme.corners_of(Part::Field, Corners::Smooth(0.28 * size.y), size);
        let style = semibold(0.46 * size.y);
        let accent = ui.ctx.theme.accent;
        let mut chars = self.code.chars();
        for i in 0..self.length {
            let id = r.id.with(i);
            let left = r.rect.min.x + i as f32 * (size.x + Self::GAP);
            let place = rect(left, r.rect.min.y, size.x, size.y);
            let surface = field_surface(ui, id, place, corners, hover, true);
            let on = if r.focused && i == at { 1.0 } else { 0.0 };
            let on = ui.ctx.animate(id.with("on"), on, Motion::SMOOTH).clamp(0.0, 1.0);
            if on > 0.01 {
                ui.painter().stroke(place, corners, 2.0, accent.alpha(0.55 * on));
            }
            if let Some(c) = chars.next() {
                let shown = if self.password { '\u{2022}' } else { c };
                let text = ui.layout_text(&shown.to_string(), &style, None);
                ui.painter().text_centered(place, &text, surface.text(), 1.0);
            } else if r.focused && i == at {
                let tall = 0.5 * size.y;
                let caret = rect(place.center().x - 1.0, place.center().y - 0.5 * tall, 2.0, tall);
                let since = ui.ctx.time() - since;
                draw_caret(ui, caret, place, since, false);
            }
        }
    }
}

impl Widget for CodeField<'_> {
    fn show(mut self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        let id = ui.name(("code", &*self.name));
        let n = self.length as f32;
        let gaps = (n - 1.0) * Self::GAP;
        // A box is a little less wide than high.
        let wide = (0.86 * self.size).min((ui.available_width() - gaps) / n).max(10.0);
        let size = vec2(wide, self.size.min(1.6 * wide));
        let mut r = ui.allocate_response(id, vec2(n * wide + gaps, size.y), Sense::Press);
        ui.focusable(&r);
        if r.hovered {
            ui.ctx.set_cursor(Cursor::Text);
        }
        if r.clicked {
            ui.ctx.set_focus(Some(id));
            r.focused = true;
        }
        let before = self.code.clone();
        let mut since: f64 = ui.ctx.get(id);
        if r.focused && ui.is_enabled() && ui.ctx.input.composition.is_empty() {
            self.take_input(ui);
        }
        let wanted = |q: &AccessRequest| matches!(q, AccessRequest::SetText(_));
        if let Some(AccessRequest::SetText(new)) = asked(ui, id, wanted) {
            *self.code = self.taken(&new, self.length);
        }
        r.changed = *self.code != before;
        if r.changed || r.clicked {
            since = ui.ctx.time();
            ui.ctx.request_repaint();
        }
        ui.ctx.set(id, since);
        if r.changed && self.code.chars().count() == self.length {
            let frame = ui.ctx.frame();
            ui.ctx.set(submitted_key(id), frame);
        }
        r.focused &= ui.ctx.focus() == Some(id);
        self.draw(ui, &r, size, since);
        ui.describe(|| {
            let (role, value) = if self.password {
                (Role::PasswordInput, "\u{2022}".repeat(self.code.chars().count()))
            } else {
                (Role::TextInput, self.code.clone())
            };
            AccessNode::new(id, role, r.rect, &*self.name).value(value)
        });
        r
    }
}
