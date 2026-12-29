//! Where the values of a slider are along its track.

use alovira_core::input::Key;
use alovira_core::{Response, Ui};

use super::Number;
use super::keys::{Asked, PAGE, arrows, steps};
use crate::press::rubber;
use crate::thumb::Thumb;

/// Where the values of a slider are along its track.
#[derive(Clone, Copy)]
pub(super) struct Scale {
    /// Smallest and largest value.
    pub(super) ends: (f64, f64),
    /// Positions of these two.
    track: (f32, f32),
    pub(super) step: Option<f64>,
}

impl Scale {
    /// For a track of this `width`, whose ends a thumb of a `rest` width does not pass.
    pub(super) fn new(ends: (f64, f64), step: Option<f64>, (width, rest): (f32, f32)) -> Self {
        let first = rest * 0.5;
        Self { ends, track: (first, (width - first).max(first)), step }
    }

    pub(super) fn span(&self) -> f64 {
        let span = self.ends.1 - self.ends.0;
        if span > 0.0 { span } else { 1.0 }
    }

    pub(super) fn position(&self, v: f64) -> f32 {
        let (x0, x1) = self.track;
        x0 + (x1 - x0) * ((v - self.ends.0) / self.span()).clamp(0.0, 1.0) as f32
    }

    /// The closest value that is allowed at a position.
    fn value(&self, x: f32) -> f64 {
        let (x0, x1) = self.track;
        let at = ((x - x0) / (x1 - x0).max(1.0)).clamp(0.0, 1.0) as f64;
        self.allowed(self.ends.0 + self.span() * at)
    }

    /// The closest value that a step reaches, for the pointer, the keys and screen readers alike.
    pub(super) fn allowed(&self, v: f64) -> f64 {
        let (lo, hi) = self.ends;
        let v = v.clamp(lo, hi);
        let Some(step) = self.step else { return v };
        let most = ((hi - lo) / step + self.slack(step)).floor();
        (lo + ((v - lo) / step).round().min(most) * step).clamp(lo, hi)
    }

    /// The part of a step that may be missing at the upper end. Whole numbers are exact. Others, such
    /// as 0.1, are only near what was meant, and the more of them fit in the range the farther off is
    /// their number.
    fn slack(&self, step: f64) -> f64 {
        const LEAST: f64 = 1e-6;
        let (lo, hi) = self.ends;
        if [lo, hi, step].iter().all(|v| v.fract() == 0.0) {
            return 0.0;
        }
        (lo.abs().max(hi.abs()) / step * f64::from(f32::EPSILON) + LEAST).min(0.5)
    }

    pub(super) fn clamp(&self, v: f64) -> f64 {
        v.clamp(self.ends.0, self.ends.1)
    }

    /// Moves the value with the pointer. Grabbing the thumb keeps it in place, pressing the track
    /// moves it there. `reach` is how far the thumb goes past an end, and `k` is its scale. Returns
    /// how far it is pulled past an end.
    pub(super) fn drag<T: Number>(
        &self,
        value: &mut T,
        t: &mut Thumb,
        r: &Response,
        (reach, k): (f32, f32),
    ) -> f32 {
        let (left, (x0, x1)) = (r.rect.min.x, self.track);
        let Some(x) = t.drag(r, left, self.track, reach) else { return 0.0 };
        let new = T::from_f64(self.value(x));
        let way = self.position(new.to_f64()) - self.position(value.to_f64());
        if (r.pressed || r.delta.x != 0.0) && way.abs() > 1e-3 {
            *value = new;
        }
        let pointer = r.pointer.map_or(0.0, |p| p.x - left) - t.grab();
        rubber(pointer - pointer.clamp(x0, x1), 10.0 * k)
    }

    /// Moves the value with the keys, and for a screen reader.
    pub(super) fn use_keys<T: Number>(&self, ui: &mut Ui, value: &mut T, r: &Response) {
        let (now, step) = (value.to_f64(), self.key_step());
        let mut to = now;
        if r.focused {
            to += (arrows(ui) + PAGE * steps(ui, [Key::PageUp, Key::PageDown])) * step;
            for (key, end) in [(Key::Home, self.ends.0), (Key::End, self.ends.1)] {
                if ui.ctx.input.take_key(key) {
                    to = end;
                }
            }
        }
        let new = Asked::take(ui, r.id).apply(to, step);
        if new != now {
            *value = T::from_f64(self.allowed(new));
        }
    }

    /// How far a key moves the value.
    pub(super) fn key_step(&self) -> f64 {
        self.step.unwrap_or(self.span() / 40.0)
    }
}
