//! How keys and screen readers change a number.

use alovira_core::access::AccessRequest;
use alovira_core::input::Key;
use alovira_core::{Id, Response, Ui};

use crate::util::asked;

/// What a screen reader asks of a widget with a number.
#[derive(Clone, Copy, Default)]
pub(crate) struct Asked {
    steps: f64,
    number: Option<f64>,
}

impl Asked {
    /// Takes what was asked since the last frame.
    pub(crate) fn take(ui: &mut Ui, id: Id) -> Self {
        let mut all = Self::default();
        let wanted = |q: &AccessRequest| {
            use AccessRequest::{Decrement, Increment, SetNumber};
            matches!(q, Increment | Decrement | SetNumber(_))
        };
        while let Some(q) = asked(ui, id, wanted) {
            match q {
                AccessRequest::Increment => all.steps += 1.0,
                AccessRequest::Decrement => all.steps -= 1.0,
                AccessRequest::SetNumber(v) if v.is_finite() => {
                    all = Self { steps: 0.0, number: Some(v) };
                }
                _ => {}
            }
        }
        all
    }

    /// What a number becomes that is `now`, and that a step changes by `step`.
    pub(crate) fn apply(self, now: f64, step: f64) -> f64 {
        self.number.unwrap_or(now) + self.steps * step
    }
}

/// How many steps up the arrow keys ask for. Take them for a widget that has the focus.
pub(crate) fn arrows(ui: &mut Ui) -> f64 {
    steps(ui, [Key::Right, Key::Left]) + steps(ui, [Key::Up, Key::Down])
}

/// How many steps up two keys ask for, of which the first one goes up.
pub(crate) fn steps(ui: &mut Ui, [up, down]: [Key; 2]) -> f64 {
    let mut steps = 0.0;
    for (key, by) in [(up, 1.0), (down, -1.0)] {
        while ui.ctx.input.take_key(key) {
            steps += by;
        }
    }
    steps
}

/// Steps of a page.
pub(crate) const PAGE: f64 = 10.0;

/// Moves a place between 0 and 1 with the keys, and for a screen reader, which knows it in percent.
/// A `step` is a part of the way as well.
pub(crate) fn part_by_keys(ui: &mut Ui, r: &Response, part: f32, step: f32) -> f32 {
    let mut to = f64::from(part);
    if r.focused {
        let pages = steps(ui, [Key::PageUp, Key::PageDown]);
        to += (arrows(ui) + 5.0 * pages) * f64::from(step);
        for (key, end) in [(Key::Home, 0.0), (Key::End, 1.0)] {
            if ui.ctx.input.take_key(key) {
                to = end;
            }
        }
    }
    let asked = Asked::take(ui, r.id).apply(100.0 * to, 100.0 * f64::from(step));
    (asked / 100.0).clamp(0.0, 1.0) as f32
}
