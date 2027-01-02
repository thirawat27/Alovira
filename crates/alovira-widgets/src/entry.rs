//! Fields for something shorter than a text: a number or a code.

mod code;
mod keyboard;
mod mask;
mod pad;
mod shortcut;
mod strength;

use std::ops::RangeInclusive;

use alovira_core::access::{AccessNode, NumericValue, Role};
use alovira_core::input::Key;
use alovira_core::{Icon, Id, Response, Sense, Ui, Widget, rect, vec2};

pub use self::code::CodeField;
pub use self::keyboard::{KeyLayout, ScreenKeyboard};
pub use self::mask::MaskField;
pub use self::pad::NumberPad;
pub use self::shortcut::{Shortcut, ShortcutField};
pub use self::strength::StrengthMeter;
use crate::field::TextField;
use crate::numbers::{Asked, Number, PAGE, digits, limits, mend, steps, whole_range};
use crate::util::{Text, fade, is_idle_unseen, offer_hand};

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
/// The arrow keys change it too, and Page Up and Page Down by ten steps.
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
pub(crate) fn read(text: &str) -> Option<f64> {
    let plain = |c: char| match c {
        ',' | ' ' | '_' => None,
        '\u{2212}' => Some('-'),
        c => Some(digit(c).unwrap_or(c)),
    };
    let plain: String = text.chars().filter_map(plain).collect();
    plain.parse().ok().filter(|v: &f64| v.is_finite())
}

impl<T: Number> NumberField<'_, T> {
    /// Follows the keys and what a screen reader asks for. Another number replaces what is typed.
    fn use_keys(&mut self, ui: &mut Ui, draft: &mut Draft) {
        let Some(id) = draft.field else { return };
        let writes = ui.ctx.focus() == Some(id) && ui.is_enabled();
        let mut by_keys = 0.0;
        if writes && ui.ctx.input.composition.is_empty() {
            // Left and Right move the caret.
            by_keys =
                steps(ui, [Key::Up, Key::Down]) + PAGE * steps(ui, [Key::PageUp, Key::PageDown]);
        }
        let now = self.value.to_f64();
        let to = Asked::take(ui, id).apply(now + by_keys * self.step, self.step);
        if to != now {
            self.set(to);
            draft.writes = false;
        }
    }
}

impl<T: Number> Widget for NumberField<'_, T> {
    /// `changed` tells that the number is another one, also while it is typed.
    fn show(mut self, ui: &mut Ui) -> Response {
        let key = ui.name(("number field", &*self.name));
        let mut draft: Draft = ui.ctx.take(key).unwrap_or_default();
        let before = *self.value;
        mend(self.value, self.range);
        let held = *self.value;
        self.use_keys(ui, &mut draft);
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
        if is_idle_unseen(ui, &r) {
            draft.writes = false;
            draft.field = Some(r.id);
            ui.ctx.set(key, draft);
            r.changed = *self.value != before;
            return r;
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
