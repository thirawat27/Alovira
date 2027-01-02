//! A number between two buttons.

use std::ops::RangeInclusive;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Corners, Icon, Id, Part, Rect, Response, Sense, Ui, Vec2, Widget, rect, vec2};

use super::keys::{Asked, arrows};
use super::{Number, limits, mend};
use crate::button::control_surface;
use crate::press::{Press, brighter, press, pressed_light};
use crate::util::{Text, is_unseen, offer_hand};

/// Minus and plus buttons that change a number by one, or by a [`Stepper::step`].
#[must_use = "it only appears with `ui.add`"]
pub struct Stepper<'a, T> {
    name: Text<'a>,
    value: &'a mut T,
    range: RangeInclusive<T>,
    step: f64,
}

impl<'a, T: Number> Stepper<'a, T> {
    /// Buttons for a number. The name is not drawn, but screen readers say it.
    pub fn new(name: impl Into<Text<'a>>, value: &'a mut T, range: RangeInclusive<T>) -> Self {
        Self { name: name.into(), value, range, step: 1.0 }
    }

    /// How far a click moves the number.
    pub fn step(mut self, step: T) -> Self {
        self.step = Some(step.to_f64()).filter(|s| *s > 0.0).unwrap_or(1.0);
        self
    }
}

impl<T: Number> Widget for Stepper<'_, T> {
    fn show(self, ui: &mut Ui) -> Response {
        stepper(ui, &self.name, self.value, self.range, self.step)
    }
}

/// Draws both halves, each with its icon. One that is `at_end` can go no further.
fn draw_stepper(ui: &mut Ui, id: Id, place: Rect, halves: [(Id, Press); 2], at_end: [bool; 2]) {
    let [minus, plus] = halves.map(|h| h.1);
    let mut body = place;
    for p in [minus, plus] {
        if p.amount.abs() > 0.001 {
            body = body.union(p.rect);
        }
    }
    let light = (pressed_light(minus.amount.max(plus.amount)), brighter(minus.glow, plus.glow));
    let regular = ui.ctx.theme.material_of(Part::Button);
    let ink = control_surface(ui, id, body, ui.ctx.theme.pill(body.size()), regular, light).text();
    let mut painter = ui.painter();
    let line = rect(place.center().x - 0.5, place.min.y + 8.0, 1.0, 16.0);
    painter.fill(line, Corners::Sharp, ink.alpha(0.16 * ink.a));
    for ((p, icon), at_end) in [(minus, Icon::Minus), (plus, Icon::Plus)].into_iter().zip(at_end) {
        let ink = if at_end { ink.fade(0.3) } else { ink };
        painter.icon(p.rect.center(), 16.0 * p.scale, icon, ink);
    }
    for (part, p) in halves {
        let corners = ui.ctx.theme.corners(Corners::Capsule, p.rect.size());
        ui.focus_ring(part, p.rect.shrink(3.0), corners);
    }
}

/// Size of the two halves of a stepper together.
const STEPPER: Vec2 = vec2(92.0, 32.0);

pub(super) fn stepper<T: Number>(
    ui: &mut Ui,
    name: &str,
    value: &mut T,
    range: RangeInclusive<T>,
    step: f64,
) -> Response {
    let id = ui.name(("stepper", name));
    let mut r = ui.allocate_response(id, STEPPER, Sense::Hover);
    let (lo, hi) = limits(&range);
    let before = *value;
    mend(value, (lo, hi));
    let held = *value;
    let mut now = held.to_f64();
    ui.describe(|| AccessNode::new(id, Role::SpinButton, r.rect, name).number(now, lo, hi, step));

    now = Asked::take(ui, id).apply(now, step);
    let words = ui.ctx.theme.words;
    let halves = [(-1.0, words.decrease), (1.0, words.increase)];
    let pressed = halves.map(|(d, label)| {
        let x = if d < 0.0 { r.rect.min.x } else { r.rect.center().x };
        let half = rect(x, r.rect.min.y, 0.5 * STEPPER.x, STEPPER.y);
        let part = ui.interact(id.with(d > 0.0), half, Sense::Click);
        ui.focusable(&part);
        offer_hand(ui, &part);
        if part.clicked {
            now += d * step;
        }
        if part.focused {
            now += arrows(ui) * step;
        }
        ui.describe(|| AccessNode::new(part.id, Role::Button, half, label));
        (!is_unseen(ui, &part)).then(|| (part.id, press(ui, &part, 1.0)))
    });
    if now != value.to_f64() {
        *value = T::from_f64(now.clamp(lo, hi));
    }
    r.changed = *value != before;
    if *value != held {
        // The number was already shown and described in this frame.
        ui.ctx.request_repaint();
    }

    let v = value.to_f64();
    if let [Some(less), Some(more)] = pressed {
        draw_stepper(ui, id, r.rect, [less, more], [v <= lo, v >= hi]);
    }
    r
}
