//! A number that changes while it is dragged.

use std::ops::RangeInclusive;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Cursor, Response, Sense, Ui, Widget, vec2};

use super::keys::{Asked, arrows};
use super::{Number, digits, limits, mend};
use crate::press::press;
use crate::util::{Text, is_unseen, medium, one_line, room};

/// A compact number that changes by dragging sideways.
#[must_use = "it only appears with `ui.add`"]
pub struct DragValue<'a, T> {
    name: Text<'a>,
    value: &'a mut T,
    speed: f64,
    range: (f64, f64),
    decimals: usize,
    prefix: Text<'a>,
    suffix: Text<'a>,
    width: Option<f32>,
}

/// The smallest and the largest number of a type.
pub(crate) fn whole_range<T: Number>() -> (f64, f64) {
    // Saturating casts give the limits of the type.
    let range = (T::from_f64(f64::MIN).to_f64(), T::from_f64(f64::MAX).to_f64());
    // The cast makes an `f32` infinite, from where no step leads back.
    if range.1.is_finite() { range } else { (f32::MIN.into(), f32::MAX.into()) }
}

impl<'a, T: Number> DragValue<'a, T> {
    /// A number to drag. The name is not drawn, but screen readers say it.
    pub fn new(name: impl Into<Text<'a>>, value: &'a mut T) -> Self {
        let (speed, decimals) = if T::WHOLE { (0.25, 0) } else { (0.1, 1) };
        Self {
            name: name.into(),
            value,
            speed,
            range: whole_range::<T>(),
            decimals,
            prefix: "".into(),
            suffix: "".into(),
            width: None,
        }
    }

    /// Change per point of movement.
    pub fn speed(mut self, speed: f64) -> Self {
        self.speed = speed;
        self
    }

    /// Smallest and largest value.
    pub fn range(mut self, range: RangeInclusive<T>) -> Self {
        self.range = limits(&range);
        self
    }

    /// Digits after the point.
    pub fn decimals(mut self, n: usize) -> Self {
        self.decimals = n;
        self
    }

    /// Text before the number, such as a currency.
    pub fn prefix(mut self, prefix: impl Into<Text<'a>>) -> Self {
        self.prefix = prefix.into();
        self
    }

    /// Width in points. Otherwise it follows the number.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Text after the number, such as a unit.
    pub fn suffix(mut self, suffix: impl Into<Text<'a>>) -> Self {
        self.suffix = suffix.into();
        self
    }
}

impl<T: Number> DragValue<'_, T> {
    /// The number that was `held` before, moved by the hand.
    fn pulled(&self, ui: &mut Ui, r: &Response, held: T) -> f64 {
        let (lo, hi) = self.range;
        // Keeps the fractions of a slow drag, which whole numbers would lose.
        let exact = r.id.with("exact");
        let mut now = held.to_f64();
        if r.held {
            if !r.pressed {
                let kept = ui.ctx.try_get::<f64>(exact).unwrap_or(now);
                now = if T::from_f64(kept) == held { kept } else { now };
            }
            now = (now + r.delta.x as f64 * self.speed).clamp(lo, hi);
            ui.ctx.set(exact, now);
        }
        now
    }
}

impl<T: Number> Widget for DragValue<'_, T> {
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("drag value", &*self.name));
        let style = medium(ui.ctx.theme.body_size);
        let (first, last) = (&self.prefix, &self.suffix);
        let show = |v: T| format!("{first}{}{last}", digits(v.to_f64(), self.decimals));
        let before = *self.value;
        mend(self.value, self.range);
        let held = *self.value;
        let room = self.width.unwrap_or(room(ui)) - 26.0;
        let wide = one_line(ui, &show(held), &style, room).size.x;
        let size = vec2(self.width.unwrap_or((wide + 26.0).max(64.0)), 30.0);
        let mut r = ui.allocate_response(id, size, Sense::Drag);
        ui.focusable(&r);
        if r.hovered || r.held {
            ui.ctx.set_cursor(Cursor::ResizeHorizontal);
        }

        let (lo, hi) = self.range;
        let mut now = self.pulled(ui, &r, held);
        let step = if T::WHOLE { self.speed.abs().max(1.0) } else { self.speed };
        if r.focused {
            now += arrows(ui) * step;
        }
        now = Asked::take(ui, id).apply(now, step);
        if now != held.to_f64() {
            *self.value = T::from_f64(now.clamp(lo, hi));
        }
        r.changed = *self.value != before;
        if *self.value != held {
            ui.ctx.request_repaint();
        }

        let (v, now) = (self.value.to_f64(), *self.value);
        ui.describe(|| {
            AccessNode::new(id, Role::SpinButton, r.rect, &*self.name)
                .value(show(now))
                .number(v, lo, hi, step)
        });
        if is_unseen(ui, &r) {
            return r;
        }
        let p = press(ui, &r, 0.6);
        let shown = show(now);
        let layout = one_line(ui, &shown, &style, room);
        let (fill, ink) = (ui.surface.fill().fade(1.0 + 0.6 * p.hover), ui.surface.text());
        let corners = ui.ctx.theme.corners(9.0, p.rect.size());
        let mut painter = ui.painter();
        painter.fill(p.rect, corners, fill);
        painter.text_centered(p.rect, &layout, ink, p.scale);
        ui.focus_ring(id, p.rect, corners);
        r
    }
}
