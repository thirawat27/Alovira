//! A number on a dial.

use std::f32::consts::TAU;
use std::ops::RangeInclusive;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, Cursor, Motion, Rect, Response, Sense, Ui, Vec2, Widget, vec2};

use super::scale::Scale;
use super::{Number, limits, mend, usual_step};
use crate::util::{Text, changed, fade, is_unseen};

/// Chooses a number on a dial, for many of them in little room. It is dragged up or to the right
/// for more, and down or to the left for less.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::Knob;
///
/// fn tone(ui: &mut Ui, bass: &mut f32, steps: &mut u8) {
///     ui.add(Knob::new("Bass", bass, -12.0..=12.0).step(0.5));
///     ui.add(Knob::new("Steps", steps, 0..=8).diameter(40.0));
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Knob<'a, T> {
    name: Text<'a>,
    value: &'a mut T,
    range: RangeInclusive<T>,
    step: Option<f64>,
    diameter: f32,
    tint: Option<Color>,
}

impl<'a, T: Number> Knob<'a, T> {
    /// Where the ring begins, clockwise from the top, and how far it goes. It is open at the bottom.
    const START: f32 = 0.625 * TAU;
    const SWEEP: f32 = 0.75 * TAU;

    /// A dial. The name is not drawn, but screen readers say it.
    pub fn new(name: impl Into<Text<'a>>, value: &'a mut T, range: RangeInclusive<T>) -> Self {
        let step = usual_step::<T>(None);
        Self { name: name.into(), value, range, step, diameter: 56.0, tint: None }
    }

    /// Only allows values this far apart.
    pub fn step(mut self, step: T) -> Self {
        self.step = usual_step::<T>(Some(step.to_f64()));
        self
    }

    /// Size in points.
    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter.max(16.0);
        self
    }

    /// Color of the ring, instead of [`Theme::accent`](alovira_core::Theme::accent).
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }

    /// Follows the hand. The number is always counted from where the press began, so small steps do
    /// not get lost.
    fn drag(&mut self, ui: &mut Ui, r: &Response, scale: &Scale) {
        /// Points from one end to the other.
        const WAY: f32 = 180.0;
        if r.pressed {
            ui.ctx.set(r.id, self.value.to_f64());
        }
        let Some(p) = r.pointer.filter(|_| r.held && r.delta != Vec2::ZERO) else { return };
        let way = p - ui.ctx.input.press_origin;
        let part = f64::from((way.x - way.y) / WAY);
        let from: f64 = ui.ctx.get(r.id);
        *self.value = T::from_f64(scale.allowed(from + part * scale.span()));
    }

    /// Draws the dial with its hand at a part of the way.
    fn draw(&self, ui: &mut Ui, r: Rect, at: f32, hover: f32) {
        let (d, center) = (r.width(), r.center());
        let width = (0.075 * d).max(2.0);
        let ring = 0.5 * (d - width);
        let tint = self.tint.unwrap_or(ui.ctx.theme.accent);
        let (s, theme_dark) = (ui.surface, ui.surface.darkness);
        let face = Rect::from_center_size(center, Vec2::splat(d - 4.0 * width));
        let paper = Color::WHITE.lerp(Color::gray(0.30), theme_dark);
        let mut painter = ui.painter();
        painter.arc(center, ring, width, Self::START, Self::SWEEP, [s.strong_fill(); 2]);
        painter.arc(center, ring, width, Self::START, Self::SWEEP * at, [tint; 2]);
        let below = face.translate(vec2(0.0, 0.03 * d));
        painter.shadow(below, Corners::Capsule, 0.1 * d, Color::BLACK.alpha(0.22));
        painter.fill(face, Corners::Capsule, paper.lerp(tint, 0.08 * hover));
        let (sin, cos) = (Self::START + Self::SWEEP * at).sin_cos();
        let way = vec2(sin, -cos) * (0.5 * face.width());
        painter.line(center + way * 0.45, center + way * 0.78, width, tint);
    }
}

impl<T: Number> Widget for Knob<'_, T> {
    fn show(mut self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        let id = ui.name(("knob", &*self.name));
        let r = ui.allocate_response(id, Vec2::splat(self.diameter), Sense::Drag);
        ui.focusable(&r);
        if r.hovered || r.held {
            ui.ctx.set_cursor(Cursor::Grab);
        }
        let ends = limits(&self.range);
        let scale = Scale::new(ends, self.step, (1.0, 0.0));
        let before = *self.value;
        mend(self.value, ends);
        self.drag(ui, &r, &scale);
        scale.use_keys(ui, self.value, &r);

        let now = self.value.to_f64();
        let (step, name) = (scale.key_step(), &*self.name);
        ui.describe(|| {
            AccessNode::new(id, Role::Slider, r.rect, name).number(now, ends.0, ends.1, step)
        });
        if is_unseen(ui, &r) {
            return changed(r, *self.value != before);
        }
        let part = scale.position(now);
        let motion = if r.held { Motion::new(0.08, 1.0) } else { Motion::SMOOTH };
        let at = ui.ctx.animate(id.with("at"), part, motion).clamp(0.0, 1.0);
        let hover = fade(ui.ctx, id.with("hover"), r.hovered || r.held);
        self.draw(ui, r.rect, at, hover);
        ui.focus_ring(id, r.rect, Corners::Capsule);
        changed(r, *self.value != before)
    }
}
