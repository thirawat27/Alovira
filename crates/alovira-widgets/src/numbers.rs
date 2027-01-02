//! Controls for numbers.

mod drag;
mod keys;
mod knob;
mod range;
mod scale;
mod stepper;
mod text;

use std::ops::RangeInclusive;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    Color, Corners, Cursor, Motion, Rect, Response, Sense, Ui, Vec2, Widget, rect, vec2,
};

pub use self::drag::DragValue;
pub(crate) use self::drag::whole_range;
pub(crate) use self::keys::{Asked, PAGE, arrows, part_by_keys, steps};
pub use self::knob::Knob;
pub use self::range::RangeSlider;
use self::scale::Scale;
pub use self::stepper::Stepper;
pub(crate) use self::text::{in_text, written};
use crate::thumb::{Flex, Goal, Thumb, thumb_glass};
use crate::util::{Text, is_unseen, sealed, smoothstep, usual_width};

/// A number that a slider can change: every number type of Rust. No other type can
/// be one.
pub trait Number: Copy + PartialEq + sealed::Sealed {
    /// The same number as `f64`.
    fn to_f64(self) -> f64;
    /// The closest number of this type.
    fn from_f64(v: f64) -> Self;
    /// Whether it only has whole values.
    const WHOLE: bool;
}

macro_rules! numbers {
    ($whole:literal: $($t:ty)*) => {$(
        impl sealed::Sealed for $t {}
        impl Number for $t {
            const WHOLE: bool = $whole;
            fn to_f64(self) -> f64 {
                self as f64
            }
            fn from_f64(v: f64) -> Self {
                (if $whole { v.round() } else { v }) as $t
            }
        }
    )*};
}
numbers!(true: i8 i16 i32 i64 isize u8 u16 u32 u64 usize);
numbers!(false: f32 f64);

/// The ends of a range, of which the first one is never the larger one.
pub(crate) fn limits<T: Number>(range: &RangeInclusive<T>) -> (f64, f64) {
    let (lo, hi) = (range.start().to_f64(), range.end().to_f64());
    // One that is no number limits nothing, but a scale has to start somewhere.
    let lo = if lo.is_nan() { hi.min(0.0) } else { lo };
    (lo, hi.max(lo))
}

/// What sliders with one thumb and with two let the program choose in the same way.
macro_rules! track_options {
    () => {
        /// Width in points. Otherwise it fills the space, up to 420.
        pub fn width(mut self, width: f32) -> Self {
            self.width = Some(width);
            self
        }

        /// Enlarges the track and what is on it.
        pub fn scale(mut self, scale: f32) -> Self {
            self.scale = scale.max(0.1);
            self
        }

        /// Color of a thumb at rest.
        pub fn thumb(mut self, color: Color) -> Self {
            self.thumb = Some(color);
            self
        }

        /// Color of the track where it is empty.
        pub fn track(mut self, color: Color) -> Self {
            self.track = Some(color);
            self
        }
    };
}
use track_options;

/// Chooses a number in a range by dragging a thumb. Whole number types move in whole steps.
#[must_use = "a slider only appears with `ui.add`"]
pub struct Slider<'a, T> {
    name: Text<'a>,
    value: &'a mut T,
    range: RangeInclusive<T>,
    step: Option<f64>,
    width: Option<f32>,
    scale: f32,
    tint: Option<Color>,
    thumb: Option<Color>,
    track: Option<Color>,
}

impl<'a, T: Number> Slider<'a, T> {
    /// A slider. The name is not drawn, but screen readers say it.
    pub fn new(name: impl Into<Text<'a>>, value: &'a mut T, range: RangeInclusive<T>) -> Self {
        Self {
            name: name.into(),
            value,
            range,
            step: usual_step::<T>(None),
            width: None,
            scale: 1.0,
            tint: None,
            thumb: None,
            track: None,
        }
    }

    /// Only allows values this far apart.
    pub fn step(mut self, step: T) -> Self {
        self.step = usual_step::<T>(Some(step.to_f64()));
        self
    }

    track_options!();

    /// Color of the filled part.
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }
}

/// Room for a track of a `scale`. A small one can still be hit.
fn track_height(ui: &Ui, scale: f32) -> f32 {
    (32.0 * scale).max(ui.ctx.theme.control_height.min(32.0))
}

/// Replaces what is no number, which would never be equal to itself.
pub(crate) fn mend<T: Number>(value: &mut T, (lo, hi): (f64, f64)) {
    if value.to_f64().is_nan() {
        *value = T::from_f64(0.0_f64.clamp(lo, hi));
    }
}

impl<T: Number> Slider<'_, T> {
    /// Draws the track, filled up to `at`, with dots for a few steps.
    fn draw_track(&self, ui: &mut Ui, r: Rect, at: f32, scale: &Scale) {
        let (k, y, left) = (self.scale, r.center().y, r.min.x);
        let line = 7.2 * k;
        let track = rect(left, y - line * 0.5, r.width(), line);
        let filled = rect(left, track.min.y, at.clamp(line, r.width().max(line)), line);
        let tint = self.tint.unwrap_or(ui.ctx.theme.accent);
        let empty = self.track.unwrap_or(ui.surface.strong_fill());
        let corners = ui.ctx.theme.pill(Vec2::splat(line));
        let mut painter = ui.painter();
        painter.fill(track, corners, empty);
        painter.fill(filled, corners, tint);
        let Some(step) = scale.step else { return };
        let n = (scale.span() / step).round();
        if (1.0..=12.0).contains(&n) {
            for i in 0..=n as u32 {
                let x = left + scale.position(scale.ends.0 + i as f64 * step);
                let dot = Rect::from_center_size(vec2(x, y), Vec2::splat(2.0 * k));
                painter.fill(dot, Corners::Capsule, Color::BLACK.alpha(0.16));
            }
        }
    }
}

/// The step that a number has when the program asks for this one. Whole numbers always have one.
fn usual_step<T: Number>(asked: Option<f64>) -> Option<f64> {
    asked.filter(|s| *s > 0.0).or(T::WHOLE.then_some(1.0))
}

impl<T: Number> Widget for Slider<'_, T> {
    fn show(self, ui: &mut Ui) -> Response {
        let k = self.scale;
        let id = ui.name(("slider", &*self.name));
        let width = self.width.unwrap_or(usual_width(ui, 80.0));
        let height = track_height(ui, k);
        let (rest, lifted) = (vec2(37.0, 24.0) * k, vec2(50.4, 34.6) * k);
        let mut r = ui.allocate_response(id, vec2(width, height), Sense::Drag);
        ui.focusable(&r);
        if r.hovered || r.held {
            ui.ctx.set_cursor(Cursor::Grab);
        }

        let scale = Scale::new(limits(&self.range), self.step, (width, rest.x));
        let before = *self.value;
        mend(self.value, scale.ends);
        let mut t = Thumb::load(ui.ctx, id, scale.position(self.value.to_f64()));
        let over = scale.drag(self.value, &mut t, &r, (0.24 * lifted.x, k));
        scale.use_keys(ui, self.value, &r);
        r.changed = *self.value != before;
        let (now, (lo, hi)) = (self.value.to_f64(), scale.ends);
        ui.describe(|| {
            let node = AccessNode::new(id, Role::Slider, r.rect, &*self.name);
            node.number(now, lo, hi, scale.key_step())
        });
        if is_unseen(ui, &r) {
            Thumb::forget(ui.ctx, id);
            return r;
        }

        let target = scale.position(self.value.to_f64()) + over;
        if !r.held && !r.released && !r.changed {
            t.nudge(target);
        }
        let gap = (t.position() - target).abs() / lifted.x;
        let follow = if r.held && self.step.is_none() {
            Motion::new(0.085 + 0.16 * smoothstep(0.4, 1.6, gap), 0.92)
        } else {
            Motion::new(0.30, 0.82)
        };
        let flex = Flex::thumb(rest.y).liquid(ui.ctx.theme.lens.liquidity);
        let goal = Goal { target, follow, raised: r.held, rest, lifted, flex };
        t.step(&goal, &ui.ctx.theme, ui.ctx.dt());

        self.draw_track(ui, r.rect, t.position(), &scale);
        let thumb = t.rect(r.rect.min.x, r.rect.center().y, ui.ctx.pixels_per_point());
        let g = thumb_glass(ui, &t, thumb, k, self.thumb.unwrap_or(ui.surface.thumb()));
        ui.painter().glass(g);
        ui.focus_ring(id, thumb, ui.ctx.theme.pill(thumb.size()));
        t.save(ui.ctx, id);
        r
    }
}

/// Puts commas between the thousands of a whole number that is written out.
pub(crate) fn thousands(whole: &str) -> String {
    let mut out = String::with_capacity(whole.len() + whole.len() / 3);
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Puts commas between the thousands of a number that is written out, and gives it a real minus sign.
/// Nothing is below zero.
pub(crate) fn with_commas(written: &str) -> String {
    let plain = written.trim_start_matches('-');
    let (whole, rest) = plain.split_at(plain.find('.').unwrap_or(plain.len()));
    let below = plain.len() < written.len() && plain.bytes().any(|b| (b'1'..=b'9').contains(&b));
    let sign = if below { "\u{2212}" } else { "" };
    format!("{sign}{}{rest}", thousands(whole))
}

/// Writes a number with some decimals. One that is rounded to zero is not below it.
pub(crate) fn digits(v: f64, decimals: usize) -> String {
    // No number has more of them, and formatting takes no more than 65535.
    let decimals = decimals.min(1074);
    let mut text = format!("{v:.decimals$}");
    if text.starts_with('-') && !text.bytes().any(|b| (b'1'..=b'9').contains(&b) || b == b'i') {
        text.remove(0);
    }
    text
}
