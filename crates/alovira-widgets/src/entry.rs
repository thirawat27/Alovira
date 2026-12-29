//! Fields for something shorter than a text: a number or a code.

use std::ops::RangeInclusive;

use alovira_core::access::{AccessNode, AccessRequest, NumericValue, Role};
use alovira_core::input::Key;
use alovira_core::{
    Corners, Cursor, Icon, Id, Motion, Response, Sense, Ui, Vec2, Widget, rect, vec2,
};

#[cfg(target_os = "macos")]
use crate::field::kill_ring;
use crate::field::{TextField, draw_caret, field_surface, submitted_key, take_pasted};
use crate::numbers::{Asked, Number, PAGE, digits, limits, mend, steps, whole_range};
use crate::util::{Text, asked, fade, offer_hand, semibold};

/// A digit of the keyboard, also of a Thai one, as one of `0` to `9`.
fn digit(c: char) -> Option<char> {
    match c {
        '0'..='9' => Some(c),
        '\u{E50}'..='\u{E59}' => char::from_digit(c as u32 - 0xE50, 10),
        _ => None,
    }
}

/// A field to type a number into, with arrows that change it by a step.
///
/// The arrow keys change it too, and Page Up and Page Down by ten steps. On macOS, Command or
/// Option with Up or Down goes to the start or the end of the number.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::NumberField;
///
/// fn dose(ui: &mut Ui, dose: &mut f64) {
///     ui.add(NumberField::new("Dose", dose).range(0.0..=2.0).step(0.25).suffix("ml"));
/// }
/// ```
#[must_use = "it only appears with `ui.add`"]
pub struct NumberField<'a, T> {
    name: Text<'a>,
    value: &'a mut T,
    range: (f64, f64),
    step: f64,
    decimals: Option<usize>,
    prefix: Text<'a>,
    suffix: Text<'a>,
    width: f32,
}

/// What is typed, which is no number at times.
#[derive(Clone, Default)]
struct Draft {
    text: String,
    field: Option<Id>,
    writes: bool,
}

impl<'a, T: Number> NumberField<'a, T> {
    /// Width of the arrows.
    const ARROWS: f32 = 26.0;

    /// A field for a number. The name is not drawn, but screen readers say it.
    pub fn new(name: impl Into<Text<'a>>, value: &'a mut T) -> Self {
        Self {
            name: name.into(),
            value,
            range: whole_range::<T>(),
            step: 1.0,
            decimals: None,
            prefix: "".into(),
            suffix: "".into(),
            width: 140.0,
        }
    }

    /// Smallest and largest value.
    pub fn range(mut self, range: RangeInclusive<T>) -> Self {
        self.range = limits(&range);
        self
    }

    /// How far an arrow moves the number.
    pub fn step(mut self, step: T) -> Self {
        self.step = Some(step.to_f64()).filter(|s| *s > 0.0).unwrap_or(1.0);
        self
    }

    /// Digits after the point. Otherwise there are as many as the number needs, up to six.
    pub fn decimals(mut self, n: usize) -> Self {
        self.decimals = Some(n);
        self
    }

    /// Text before the number, such as a currency.
    pub fn prefix(mut self, prefix: impl Into<Text<'a>>) -> Self {
        self.prefix = prefix.into();
        self
    }

    /// Text after the number, such as a unit.
    pub fn suffix(mut self, suffix: impl Into<Text<'a>>) -> Self {
        self.suffix = suffix.into();
        self
    }

    /// Width in points.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(60.0);
        self
    }

    fn write(&self) -> String {
        let v = self.value.to_f64();
        match self.decimals {
            Some(n) => digits(v, n),
            None if T::WHOLE => digits(v, 0),
            None => {
                let long = digits(v, 6);
                long.trim_end_matches('0').trim_end_matches('.').into()
            }
        }
    }

    fn set(&mut self, v: f64) {
        let new = T::from_f64(v.clamp(self.range.0, self.range.1));
        if v != self.value.to_f64() {
            *self.value = new;
        }
    }

    /// The two arrows at the end of the field. Returns the steps that were clicked.
    fn arrows(&self, ui: &mut Ui, field: &Response) -> f64 {
        let area = field.rect;
        let words = ui.ctx.theme.words;
        let now = self.value.to_f64();
        let mut steps = 0.0;
        let both = [
            (1.0, words.increase, Icon::ChevronUp, now >= self.range.1),
            (-1.0, words.decrease, Icon::ChevronDown, now <= self.range.0),
        ];
        for (by, name, icon, at_end) in both {
            let id = field.id.with(name);
            let half = 0.5 * area.height();
            let top = if by > 0.0 { area.min.y } else { area.center().y };
            let place = rect(area.max.x - Self::ARROWS - 6.0, top, Self::ARROWS, half);
            let r = ui.interact(id, place, Sense::Click);
            offer_hand(ui, &r);
            if r.clicked {
                steps += by;
            }
            let hover = fade(ui.ctx, id, r.hovered && !at_end);
            let ink = if at_end { ui.surface.tertiary() } else { ui.surface.secondary() };
            let ink = ink.lerp(ui.surface.text(), hover);
            // Closer to each other than to the edge.
            let center = place.center() + vec2(0.0, 2.5 * by as f32);
            ui.painter().icon(center, 13.0, icon, ink);
            ui.describe(|| AccessNode::new(id, Role::Button, place, name));
        }
        steps
    }
}

/// Reads a number as people write it, such as `1,250.5` or `๑๒`.
fn read(text: &str) -> Option<f64> {
    let plain = |c: char| match c {
        ',' | ' ' | '_' => None,
        '\u{2212}' => Some('-'),
        c => Some(digit(c).unwrap_or(c)),
    };
    let plain: String = text.chars().filter_map(plain).collect();
    plain.parse().ok().filter(|v: &f64| v.is_finite())
}

impl<T: Number> Widget for NumberField<'_, T> {
    /// `changed` tells that the number is another one, also while it is typed.
    fn show(mut self, ui: &mut Ui) -> Response {
        let key = ui.name(("number field", &*self.name));
        let mut draft: Draft = ui.ctx.take(key).unwrap_or_default();
        let before = *self.value;
        mend(self.value, self.range);
        let held = *self.value;
        let focused = draft.field.is_some() && ui.ctx.focus() == draft.field;
        let mut by_keys = 0.0;
        if focused && ui.is_enabled() && ui.ctx.input.composition.is_empty() {
            // Left and Right move the caret.
            // On macOS, Command or Option with Up or Down goes to the ends of the text, as in
            // other fields.
            let to_ends = cfg!(target_os = "macos")
                && (ui.ctx.input.modifiers.command || ui.ctx.input.modifiers.alt);
            let arrows = if to_ends { 0.0 } else { steps(ui, [Key::Up, Key::Down]) };
            by_keys = arrows + PAGE * steps(ui, [Key::PageUp, Key::PageDown]);
        }
        if let Some(id) = draft.field {
            let now = self.value.to_f64();
            let to = Asked::take(ui, id).apply(now + by_keys * self.step, self.step);
            if to != now {
                self.set(to);
                draft.writes = false;
            }
        }
        if !draft.writes {
            draft.text = self.write();
        }

        let mut field = TextField::new("", &mut draft.text)
            .name(&*self.name)
            .accept(|c| digit(c).is_some() || "-\u{2212}., ".contains(c))
            .prefix(&*self.prefix)
            .suffix(&*self.suffix)
            .width(self.width);
        field.end = Self::ARROWS;
        let (min, max) = self.range;
        let number = NumericValue::new(self.value.to_f64(), min, max, self.step);
        field.number = Some(number);
        let mut r = ui.add(field);
        if r.changed
            && let Some(v) = read(&draft.text)
        {
            self.set(v);
        }
        let writes = r.focused && ui.ctx.focus() == Some(r.id) && (draft.writes || r.changed);
        let clicked = self.arrows(ui, &r);
        if clicked != 0.0 {
            self.set(self.value.to_f64() + clicked * self.step);
        }
        if clicked != 0.0 || writes != draft.writes {
            // What stands in the field is the number again.
            ui.ctx.request_repaint();
        }
        draft.writes = writes && clicked == 0.0;
        draft.field = Some(r.id);
        ui.ctx.set(key, draft);
        r.changed = *self.value != before;
        if *self.value != held {
            ui.ctx.request_repaint();
        }
        r
    }
}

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
    fn take_input(&mut self, ui: &mut Ui, id: Id) {
        #[cfg(not(target_os = "macos"))]
        let _ = id;
        // Command with Backspace removes the whole code, as it removes a line in other fields.
        // Control+H is the Cocoa backspace. Control+Y puts back what was removed.
        let whole = ui.ctx.input.modifiers.command;
        let cocoa = cfg!(target_os = "macos")
            && ui.ctx.input.modifiers.ctrl
            && !ui.ctx.input.modifiers.command;
        #[cfg(target_os = "macos")]
        let (mut killed, mut kill_chain) = ui.ctx.get::<(String, bool)>(kill_ring());
        #[cfg(target_os = "macos")]
        let mut password_kill: String = ui.ctx.get(id.with("password kill"));
        loop {
            let back = ui.ctx.input.take_key(Key::Backspace);
            let cocoa_back = cocoa && ui.ctx.input.take_key(Key::Char('h'));
            if !back && !cocoa_back {
                break;
            }
            if whole {
                #[cfg(target_os = "macos")]
                if !self.code.is_empty() {
                    if self.password {
                        password_kill = self.code.clone();
                    } else if kill_chain {
                        killed.push_str(self.code);
                    } else {
                        killed = self.code.clone();
                    }
                    kill_chain = !self.password;
                }
                self.code.clear();
            } else {
                self.code.pop();
            }
        }
        if cocoa && ui.ctx.input.take_key(Key::Char('y')) {
            #[cfg(target_os = "macos")]
            {
                let yank = if self.password { password_kill.as_str() } else { killed.as_str() };
                let left = self.length.saturating_sub(self.code.chars().count());
                let new = self.taken(yank, left);
                self.code.push_str(&new);
                kill_chain = false;
            }
        }
        if ui.ctx.input.take_key(Key::Escape) {
            ui.ctx.set_focus(None);
        }
        let typed = std::mem::take(&mut ui.ctx.input.text);
        let new = typed + &take_pasted(ui, false).unwrap_or_default();
        let left = self.length.saturating_sub(self.code.chars().count());
        let new = self.taken(&new, left);
        if !new.is_empty() {
            #[cfg(target_os = "macos")]
            {
                kill_chain = false;
            }
        }
        self.code.push_str(&new);
        #[cfg(target_os = "macos")]
        {
            ui.ctx.set(kill_ring(), (killed, kill_chain));
            ui.ctx.set(id.with("password kill"), password_kill);
        }
    }

    /// The boxes with what is in them.
    fn draw(&self, ui: &mut Ui, r: &Response, size: Vec2, since: f64) {
        let count = self.code.chars().count();
        let at = count.min(self.length - 1);
        let hover = fade(ui.ctx, r.id.with("hover"), r.hovered);
        let corners = ui.ctx.theme.corners(Corners::Smooth(0.28 * size.y), size);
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
        // Keep the kill ring while a code is on the page.
        #[cfg(target_os = "macos")]
        {
            let ring = ui.ctx.get::<(String, bool)>(kill_ring());
            ui.ctx.set(kill_ring(), ring);
        }
        if r.focused && ui.is_enabled() && ui.ctx.input.composition.is_empty() {
            self.take_input(ui, id);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_read_as_people_write_them() {
        let read_as = [
            ("12", 12.0),
            ("1,250.5", 1250.5),
            (" 1 000 ", 1000.0),
            ("\u{2212}3", -3.0),
            ("๑๒.๕", 12.5),
            (".5", 0.5),
            ("7.", 7.0),
        ];
        for (text, v) in read_as {
            assert_eq!(read(text), Some(v), "{text}");
        }
        for text in ["", "-", ".", "1.2.3", "1-2", ","] {
            assert_eq!(read(text), None, "{text}");
        }
    }
}
