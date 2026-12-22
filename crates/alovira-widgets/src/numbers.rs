//! Controls for numbers.

use std::ops::RangeInclusive;

use alovira_core::access::{AccessNode, AccessRequest, Role};
use alovira_core::input::Key;
use alovira_core::{
    Color, Corners, Cursor, Icon, Motion, Rect, Response, Sense, Ui, Vec2, Widget, rect, vec2,
};

use crate::button::control_surface;
use crate::press::{brighter, press, rubber};
use crate::thumb::{Flex, Goal, Thumb, thumb_glass};
use crate::util::{Text, medium, smoothstep};

/// A number that a slider can change: every number type of Rust.
pub trait Number: Copy + PartialEq {
    /// The same number as `f64`.
    fn to_f64(self) -> f64;
    /// The closest number of this type.
    fn from_f64(v: f64) -> Self;
    /// Whether it only has whole values.
    const WHOLE: bool;
}

macro_rules! numbers {
    ($whole:literal: $($t:ty)*) => {$(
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

fn limits<T: Number>(range: &RangeInclusive<T>) -> (f64, f64) {
    let (lo, hi) = (range.start().to_f64(), range.end().to_f64());
    (lo, hi.max(lo))
}

/// Takes a number that a screen reader asks for.
fn requested(ui: &mut Ui, id: alovira_core::Id) -> Option<f64> {
    match ui.ctx.take_access(id, |r| matches!(r, AccessRequest::SetNumber(_))) {
        Some(AccessRequest::SetNumber(v)) if v.is_finite() => Some(v),
        _ => None,
    }
}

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
            step: T::WHOLE.then_some(1.0),
            width: None,
            scale: 1.0,
            tint: None,
            thumb: None,
            track: None,
        }
    }

    /// Only allows values this far apart.
    pub fn step(mut self, step: T) -> Self {
        self.step = Some(step.to_f64()).filter(|s| *s > 0.0);
        self
    }

    /// Width in points. Otherwise it fills the space, up to 420.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Enlarges track and thumb.
    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale.max(0.1);
        self
    }

    /// Color of the filled part.
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }

    /// Color of the thumb at rest.
    pub fn thumb(mut self, color: Color) -> Self {
        self.thumb = Some(color);
        self
    }

    /// Color of the empty part.
    pub fn track(mut self, color: Color) -> Self {
        self.track = Some(color);
        self
    }
}

/// Replaces what is no number, which would never be equal to itself.
fn mend<T: Number>(value: &mut T, (lo, hi): (f64, f64)) {
    if value.to_f64().is_nan() {
        *value = T::from_f64(0.0_f64.clamp(lo, hi));
    }
}

/// Where the values of a slider are along its track.
#[derive(Clone, Copy)]
struct Scale {
    /// Smallest and largest value.
    ends: (f64, f64),
    /// Positions of these two.
    track: (f32, f32),
    step: Option<f64>,
}

impl Scale {
    fn span(&self) -> f64 {
        let span = self.ends.1 - self.ends.0;
        if span > 0.0 { span } else { 1.0 }
    }

    fn position(&self, v: f64) -> f32 {
        let (x0, x1) = self.track;
        x0 + (x1 - x0) * ((v - self.ends.0) / self.span()).clamp(0.0, 1.0) as f32
    }

    /// The closest value that is allowed at a position.
    fn value(&self, x: f32) -> f64 {
        let ((lo, hi), (x0, x1)) = (self.ends, self.track);
        let at = ((x - x0) / (x1 - x0).max(1.0)).clamp(0.0, 1.0) as f64;
        let v = lo + self.span() * at;
        match self.step {
            Some(s) => (lo + ((v - lo) / s).round() * s).clamp(lo, hi),
            None => v.clamp(lo, hi),
        }
    }

    fn clamp(&self, v: f64) -> f64 {
        v.clamp(self.ends.0, self.ends.1)
    }

    /// Moves the value with the pointer. Grabbing the thumb keeps it in place, pressing the track
    /// moves it there. `reach` is how far the thumb goes past an end, and `k` is its scale. Returns
    /// how far it is pulled past an end.
    fn drag<T: Number>(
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
    fn use_keys<T: Number>(&self, ui: &mut Ui, value: &mut T, r: &Response) {
        if r.focused {
            let mut by = 0.0;
            for (key, d) in
                [(Key::Right, 1.0), (Key::Up, 1.0), (Key::Left, -1.0), (Key::Down, -1.0)]
            {
                while ui.ctx.input.take_key(key) {
                    by += d;
                }
            }
            for (asked, d) in [(AccessRequest::Increment, 1.0), (AccessRequest::Decrement, -1.0)] {
                if ui.ctx.take_access(r.id, |q| *q == asked).is_some() {
                    by += d;
                }
            }
            if by != 0.0 {
                let v = value.to_f64() + by * self.key_step();
                *value = T::from_f64(self.clamp(v));
            }
        }
        if let Some(v) = requested(ui, r.id) {
            *value = T::from_f64(self.clamp(v));
        }
    }

    /// How far a key moves the value.
    fn key_step(&self) -> f64 {
        self.step.unwrap_or(self.span() / 40.0)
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
        let mut painter = ui.painter();
        painter.fill(track, Corners::Round(line * 0.5), empty);
        painter.fill(filled, Corners::Round(line * 0.5), tint);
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

impl<T: Number> Widget for Slider<'_, T> {
    fn show(self, ui: &mut Ui) -> Response {
        let k = self.scale;
        let id = ui.name(("slider", &*self.name));
        let width = self.width.unwrap_or(ui.available_width().clamp(80.0, 420.0));
        let height = (32.0 * k).max(ui.ctx.theme.control_height.min(32.0));
        let (rest, lifted) = (vec2(37.0, 24.0) * k, vec2(50.4, 34.6) * k);
        let mut r = ui.allocate_response(id, vec2(width, height), Sense::Drag);
        ui.focusable(&r);
        if r.hovered || r.held {
            ui.ctx.set_cursor(Cursor::Grab);
        }

        let scale = Scale {
            ends: limits(&self.range),
            track: (rest.x * 0.5, (width - rest.x * 0.5).max(rest.x * 0.5)),
            step: self.step,
        };
        let before = *self.value;
        mend(self.value, scale.ends);
        let mut t = Thumb::load(ui.ctx, id, scale.position(self.value.to_f64()));
        let over = scale.drag(self.value, &mut t, &r, (0.24 * lifted.x, k));
        scale.use_keys(ui, self.value, &r);
        r.changed = *self.value != before;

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
        ui.focus_ring(id, thumb, Corners::Capsule);
        t.save(ui.ctx, id);
        let (now, (lo, hi)) = (self.value.to_f64(), scale.ends);
        ui.describe(|| {
            let node = AccessNode::new(id, Role::Slider, r.rect, self.name);
            node.number(now, lo, hi, scale.key_step())
        });
        r
    }
}

/// Chooses the lowest and the highest number of a range by dragging two thumbs, which never pass
/// each other.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::RangeSlider;
///
/// fn price(ui: &mut Ui, price: &mut (u32, u32)) {
///     ui.add(RangeSlider::new("Price", price, 0..=5000).step(100));
/// }
/// ```
#[must_use = "a slider only appears with `ui.add`"]
pub struct RangeSlider<'a, T> {
    name: Text<'a>,
    value: &'a mut (T, T),
    range: RangeInclusive<T>,
    step: Option<T>,
    width: Option<f32>,
    tint: Option<Color>,
    ends: Option<[Text<'a>; 2]>,
}

impl<'a, T: Number> RangeSlider<'a, T> {
    /// A slider for the lowest and the highest number. The name is not drawn, but screen readers
    /// say it.
    pub fn new(name: impl Into<Text<'a>>, value: &'a mut (T, T), range: RangeInclusive<T>) -> Self {
        Self { name: name.into(), value, range, step: None, width: None, tint: None, ends: None }
    }

    /// Only allows values this far apart.
    pub fn step(mut self, step: T) -> Self {
        self.step = Some(step);
        self
    }

    /// Width in points. Otherwise it fills the space, up to 420.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Color between the thumbs.
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }

    /// What screen readers call the two thumbs, after the name.
    pub fn ends(mut self, from: impl Into<Text<'a>>, to: impl Into<Text<'a>>) -> Self {
        self.ends = Some([from.into(), to.into()]);
        self
    }
}

impl<T: Number> Widget for RangeSlider<'_, T> {
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("range slider", &*self.name));
        let width = self.width.unwrap_or(ui.available_width().clamp(100.0, 420.0));
        let height = ui.ctx.theme.control_height.min(32.0);
        let (rest, lifted) = (vec2(30.0, 24.0), vec2(42.0, 34.6));
        let mut all = ui.allocate_response(id, vec2(width, height), Sense::Hover);
        let area = all.rect;
        let step = self.step.map(T::to_f64).filter(|s| *s > 0.0);
        let scale = Scale {
            ends: limits(&self.range),
            track: (rest.x * 0.5, (width - rest.x * 0.5).max(rest.x * 0.5)),
            step: step.or(T::WHOLE.then_some(1.0)),
        };
        let words = [ui.ctx.theme.words.from, ui.ctx.theme.words.to];
        let before = *self.value;
        mend(&mut self.value.0, scale.ends);
        mend(&mut self.value.1, scale.ends);
        let mut now = [self.value.0.to_f64(), self.value.1.to_f64()].map(|v| scale.clamp(v));
        now[1] = now[1].max(now[0]);
        let start = now;

        // Each thumb owns the track up to the middle between them.
        let middle = area.min.x + 0.5 * (scale.position(now[0]) + scale.position(now[1]));
        let first = area.min.x + 1.0;
        let middle = middle.clamp(first, (area.max.x - 1.0).max(first));
        let mut thumbs = [0, 1].map(|i| {
            let part = id.with(i);
            let half = match i {
                0 => Rect::from_min_max(area.min, vec2(middle, area.max.y)),
                _ => Rect::from_min_max(vec2(middle, area.min.y), area.max),
            };
            let r = Response { rect: area, ..ui.interact(part, half, Sense::Drag) };
            ui.focusable(&r);
            if r.hovered || r.held {
                ui.ctx.set_cursor(Cursor::Grab);
            }
            let mut t = Thumb::load(ui.ctx, part, scale.position(now[i]));
            let mut v = T::from_f64(now[i]);
            let over = scale.drag(&mut v, &mut t, &r, (0.24 * lifted.x, 1.0));
            scale.use_keys(ui, &mut v, &r);
            let v = v.to_f64();
            now[i] = if i == 0 { v.min(now[1]) } else { v.max(now[0]) };
            all.held |= r.held;
            all.pressed |= r.pressed;
            all.released |= r.released;
            all.focused |= r.focused;
            (r, t, over)
        });
        if now != start {
            *self.value = (T::from_f64(now[0]), T::from_f64(now[1]));
        }
        all.changed = *self.value != before;

        let flex = Flex::thumb(rest.y).liquid(ui.ctx.theme.lens.liquidity);
        for (i, (r, t, over)) in thumbs.iter_mut().enumerate() {
            let free = scale.position(now[i]);
            let stopped = now[0] == now[1];
            let target = if stopped { free } else { free + *over };
            if !r.held && !r.released && !all.changed {
                t.nudge(target);
            }
            let follow = Motion::new(if r.held { 0.12 } else { 0.30 }, 0.88);
            let goal = Goal { target, follow, raised: r.held, rest, lifted, flex };
            t.step(&goal, &ui.ctx.theme, ui.ctx.dt());
        }

        let (line, y) = (7.2, area.center().y);
        let track = rect(area.min.x, y - line * 0.5, width, line);
        let at = [0, 1].map(|i: usize| area.min.x + thumbs[i].1.position());
        let filled = rect(at[0], track.min.y, (at[1] - at[0]).max(0.0), line);
        let (empty, tint) = (ui.surface.strong_fill(), self.tint.unwrap_or(ui.ctx.theme.accent));
        ui.painter().fill(track, Corners::Capsule, empty);
        ui.painter().fill(filled, Corners::Sharp, tint);
        for (i, (r, t, _)) in thumbs.into_iter().enumerate() {
            let thumb = t.rect(area.min.x, y, ui.ctx.pixels_per_point());
            let g = thumb_glass(ui, &t, thumb, 1.0, ui.surface.thumb());
            ui.painter().glass(g);
            ui.focus_ring(r.id, thumb, Corners::Capsule);
            t.save(ui.ctx, r.id);
            let (lo, hi) = if i == 0 { (scale.ends.0, now[1]) } else { (now[0], scale.ends.1) };
            ui.describe(|| {
                let end = self.ends.as_ref().map_or(words[i], |ends| &ends[i]);
                let name = format!("{} {end}", self.name);
                let node = AccessNode::new(r.id, Role::Slider, thumb, name.trim());
                node.number(now[i], lo, hi, scale.key_step())
            });
        }
        all
    }
}

/// Shows minus and plus buttons that change a whole number by one.
pub(crate) fn stepper<T: Number>(
    ui: &mut Ui,
    name: &str,
    value: &mut T,
    range: RangeInclusive<T>,
) -> Response {
    let id = ui.name(("stepper", name));
    let mut r = ui.allocate_response(id, vec2(92.0, 32.0), Sense::Hover);
    let (lo, hi) = limits(&range);
    let before = *value;
    mend(value, (lo, hi));
    let mut now = value.to_f64();
    ui.describe(|| AccessNode::new(id, Role::SpinButton, r.rect, name).number(now, lo, hi, 1.0));

    let words = ui.ctx.theme.words;
    let halves = [(-1.0, words.decrease, Icon::Minus), (1.0, words.increase, Icon::Plus)];
    let pressed = halves.map(|(d, label, _)| {
        let x = if d < 0.0 { r.rect.min.x } else { r.rect.center().x };
        let half = rect(x, r.rect.min.y, 46.0, 32.0);
        let part = ui.interact(id.with(d > 0.0), half, Sense::Click);
        ui.focusable(&part);
        if part.hovered {
            ui.ctx.set_cursor(Cursor::Hand);
        }
        let asked = if d < 0.0 { AccessRequest::Decrement } else { AccessRequest::Increment };
        if part.clicked || ui.ctx.take_access(id, |q| *q == asked).is_some() {
            now += d;
        }
        ui.describe(|| AccessNode::new(part.id, Role::Button, half, label));
        (part.id, press(ui, &part, 1.0))
    });
    if let Some(v) = requested(ui, id) {
        now = v.round();
    }
    if now != value.to_f64() {
        *value = T::from_f64(now.clamp(lo, hi));
    }
    r.changed = *value != before;

    let [minus, plus] = [pressed[0].1, pressed[1].1];
    let mut body = r.rect;
    for p in [minus, plus] {
        if p.amount.abs() > 0.001 {
            body = body.union(p.rect);
        }
    }
    let light = (0.02 * minus.amount.max(plus.amount), brighter(minus.glow, plus.glow));
    let regular = ui.ctx.theme.regular;
    let ink = control_surface(ui, id, body, Corners::Capsule, regular, light).text();
    let mut painter = ui.painter();
    let (c, v) = (r.rect.center(), value.to_f64());
    painter.fill(
        rect(c.x - 0.5, r.rect.min.y + 8.0, 1.0, 16.0),
        Corners::Sharp,
        ink.alpha(0.16 * ink.a),
    );
    for ((d, _, icon), p) in halves.into_iter().zip([minus, plus]) {
        let at_end = if d < 0.0 { v <= lo } else { v >= hi };
        let ink = if at_end { ink.fade(0.3) } else { ink };
        painter.icon(p.rect.center(), 16.0 * p.scale, icon, ink);
    }
    for (part, p) in pressed {
        let corners = ui.ctx.theme.corners(Corners::Capsule, p.rect.size());
        ui.focus_ring(part, p.rect.shrink(3.0), corners);
    }
    r
}

/// A compact number that changes by dragging sideways.
#[must_use = "it only appears with `ui.add`"]
pub struct DragValue<'a, T> {
    name: Text<'a>,
    value: &'a mut T,
    speed: f64,
    range: (f64, f64),
    decimals: usize,
    suffix: Text<'a>,
}

impl<'a, T: Number> DragValue<'a, T> {
    /// A number to drag. The name is not drawn, but screen readers say it.
    pub fn new(name: impl Into<Text<'a>>, value: &'a mut T) -> Self {
        let (speed, decimals) = if T::WHOLE { (0.25, 0) } else { (0.1, 1) };
        // Saturating casts give the limits of the type.
        let range = (T::from_f64(f64::MIN).to_f64(), T::from_f64(f64::MAX).to_f64());
        let range = if T::WHOLE { range } else { (f64::MIN, f64::MAX) };
        Self { name: name.into(), value, speed, range, decimals, suffix: "".into() }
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

    /// Text after the number, such as a unit.
    pub fn suffix(mut self, suffix: impl Into<Text<'a>>) -> Self {
        self.suffix = suffix.into();
        self
    }
}

impl<T: Number> Widget for DragValue<'_, T> {
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("drag value", &*self.name));
        let style = medium(ui.ctx.theme.body_size);
        let show = |v: T| format!("{:.*}{}", self.decimals, v.to_f64(), self.suffix);
        let before = *self.value;
        mend(self.value, self.range);
        let held = *self.value;
        let wide = ui.layout_text(&show(held), &style, None).size.x;
        let size = vec2((wide + 26.0).max(64.0), 30.0);
        let mut r = ui.allocate_response(id, size, Sense::Drag);
        ui.focusable(&r);
        if r.hovered || r.held {
            ui.ctx.set_cursor(Cursor::ResizeHorizontal);
        }

        let (lo, hi) = self.range;
        // Keeps the fractions of a slow drag, which whole numbers would lose.
        let exact = id.with("exact");
        let mut now = held.to_f64();
        if r.held {
            if !r.pressed {
                let kept = ui.ctx.try_get::<f64>(exact).unwrap_or(now);
                now = if T::from_f64(kept) == held { kept } else { now };
            }
            now = (now + r.delta.x as f64 * self.speed).clamp(lo, hi);
            ui.ctx.set(exact, now);
        }
        if r.focused {
            let step = if T::WHOLE { self.speed.abs().max(1.0) } else { self.speed };
            let up = ui.ctx.take_access(id, |q| *q == AccessRequest::Increment).is_some();
            let down = ui.ctx.take_access(id, |q| *q == AccessRequest::Decrement).is_some();
            let mut by = i32::from(up) - i32::from(down);
            while ui.ctx.input.take_key(Key::Right) {
                by += 1;
            }
            while ui.ctx.input.take_key(Key::Left) {
                by -= 1;
            }
            now += by as f64 * step;
        }
        now = requested(ui, id).unwrap_or(now);
        if now != held.to_f64() {
            *self.value = T::from_f64(now.clamp(lo, hi));
        }
        r.changed = *self.value != before;

        let p = press(ui, &r, 0.6);
        let shown = show(*self.value);
        let layout = ui.layout_text(&shown, &style, None);
        let (fill, ink) = (ui.surface.fill().fade(1.0 + 0.6 * p.hover), ui.surface.text());
        let corners = ui.ctx.theme.corners(9.0, p.rect.size());
        let mut painter = ui.painter();
        painter.fill(p.rect, corners, fill);
        painter.text_centered(p.rect, &layout, ink, p.scale);
        ui.focus_ring(id, p.rect, corners);
        let v = self.value.to_f64();
        ui.describe(|| {
            AccessNode::new(id, Role::SpinButton, r.rect, self.name)
                .value(shown)
                .number(v, lo, hi, self.speed)
        });
        r
    }
}
