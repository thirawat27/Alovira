//! Controls for numbers.

use std::ops::RangeInclusive;

use alovira_core::access::{AccessNode, AccessRequest, Role};
use alovira_core::input::Key;
use alovira_core::{
    Color, Corners, Cursor, Icon, Id, Motion, Rect, Response, Sense, Ui, Vec2, Widget, rect, vec2,
};

use crate::button::control_surface;
use crate::press::{brighter, press, pressed_light, rubber};
use crate::thumb::{Flex, Goal, Thumb, thumb_glass};
use crate::util::{
    Text, asked, medium, offer_hand, one_line, room, sealed, smoothstep, usual_width, with,
};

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

/// A step that leads from one number to another. No steps of an endless size are no number, which
/// would take the place of the value.
pub(crate) fn usable_step<T: Number>(step: T) -> Option<f64> {
    Some(step.to_f64()).filter(|s| *s > 0.0 && s.is_finite())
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
        self.step = usable_step(step);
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
    /// For a track of this `width`, whose ends a thumb of a `rest` width does not pass.
    fn new(ends: (f64, f64), step: Option<f64>, (width, rest): (f32, f32)) -> Self {
        let first = rest * 0.5;
        Self { ends, track: (first, (width - first).max(first)), step }
    }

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
        let (x0, x1) = self.track;
        let at = ((x - x0) / (x1 - x0).max(1.0)).clamp(0.0, 1.0) as f64;
        self.allowed(self.ends.0 + self.span() * at)
    }

    /// The closest value that a step reaches, for the pointer, the keys and screen readers alike.
    fn allowed(&self, v: f64) -> f64 {
        /// Of a step. Ten times 0.1 is a little less than one.
        const SLACK: f64 = 1e-6;
        let (lo, hi) = self.ends;
        let v = v.clamp(lo, hi);
        let Some(step) = self.step else { return v };
        let most = ((hi - lo) / step + SLACK).floor();
        (lo + ((v - lo) / step).round().min(most) * step).clamp(lo, hi)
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
    scale: f32,
    tint: Option<Color>,
    thumb: Option<Color>,
    track: Option<Color>,
    ends: Option<[Text<'a>; 2]>,
}

impl<'a, T: Number> RangeSlider<'a, T> {
    /// A slider for the lowest and the highest number. The name is not drawn, but screen readers
    /// say it.
    pub fn new(name: impl Into<Text<'a>>, value: &'a mut (T, T), range: RangeInclusive<T>) -> Self {
        Self {
            name: name.into(),
            value,
            range,
            step: None,
            width: None,
            scale: 1.0,
            tint: None,
            thumb: None,
            track: None,
            ends: None,
        }
    }

    /// Only allows values this far apart.
    pub fn step(mut self, step: T) -> Self {
        self.step = Some(step);
        self
    }

    track_options!();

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
        let width = self.width.unwrap_or(usual_width(ui, 100.0));
        let k = self.scale;
        let height = track_height(ui, k);
        let (rest, lifted) = (vec2(30.0, 24.0) * k, vec2(42.0, 34.6) * k);
        let mut all = ui.allocate_response(id, vec2(width, height), Sense::Hover);
        let area = all.rect;
        let step = self.step.and_then(usable_step);
        let step = step.or(T::WHOLE.then_some(1.0));
        let scale = Scale::new(limits(&self.range), step, (width, rest.x));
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
            let r = with(ui.interact(part, half, Sense::Drag), |r| r.rect = area);
            ui.focusable(&r);
            if r.hovered || r.held {
                ui.ctx.set_cursor(Cursor::Grab);
            }
            let mut t = Thumb::load(ui.ctx, part, scale.position(now[i]));
            let mut v = T::from_f64(now[i]);
            let over = scale.drag(&mut v, &mut t, &r, (0.24 * lifted.x, k));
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

        self.draw(ui, area, &scale, now, thumbs.map(|(r, t, _)| (r.id, t)));
        all
    }
}

impl<T: Number> RangeSlider<'_, T> {
    fn draw(
        &self,
        ui: &mut Ui,
        area: Rect,
        scale: &Scale,
        now: [f64; 2],
        thumbs: [(Id, Thumb); 2],
    ) {
        let (line, y) = (7.2 * self.scale, area.center().y);
        let track = rect(area.min.x, y - line * 0.5, area.width(), line);
        let at = [0, 1].map(|i: usize| area.min.x + thumbs[i].1.position());
        let filled = rect(at[0], track.min.y, (at[1] - at[0]).max(0.0), line);
        let empty = self.track.unwrap_or(ui.surface.strong_fill());
        let tint = self.tint.unwrap_or(ui.ctx.theme.accent);
        ui.painter().fill(track, Corners::Capsule, empty);
        ui.painter().fill(filled, Corners::Sharp, tint);
        let words = [ui.ctx.theme.words.from, ui.ctx.theme.words.to];
        for (i, (id, t)) in thumbs.into_iter().enumerate() {
            let thumb = t.rect(area.min.x, y, ui.ctx.pixels_per_point());
            let g =
                thumb_glass(ui, &t, thumb, self.scale, self.thumb.unwrap_or(ui.surface.thumb()));
            ui.painter().glass(g);
            ui.focus_ring(id, thumb, Corners::Capsule);
            t.save(ui.ctx, id);
            let (lo, hi) = if i == 0 { (scale.ends.0, now[1]) } else { (now[0], scale.ends.1) };
            ui.describe(|| {
                let end = self.ends.as_ref().map_or(words[i], |ends| &ends[i]);
                let name = format!("{} {end}", self.name);
                let node = AccessNode::new(id, Role::Slider, thumb, name.trim());
                node.number(now[i], lo, hi, scale.key_step())
            });
        }
    }
}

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
        self.step = usable_step(step).unwrap_or(1.0);
        self
    }
}

impl<T: Number> Widget for Stepper<'_, T> {
    fn show(self, ui: &mut Ui) -> Response {
        stepper(ui, &self.name, self.value, self.range, self.step)
    }
}

/// Size of the two halves of a stepper together.
const STEPPER: Vec2 = vec2(92.0, 32.0);

fn stepper<T: Number>(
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
    let halves = [(-1.0, words.decrease, Icon::Minus), (1.0, words.increase, Icon::Plus)];
    let pressed = halves.map(|(d, label, _)| {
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
        (part.id, press(ui, &part, 1.0))
    });
    if now != value.to_f64() {
        *value = T::from_f64(now.clamp(lo, hi));
    }
    r.changed = *value != before;
    if *value != held {
        // The number was already shown and described in this frame.
        ui.ctx.request_repaint();
    }

    let [minus, plus] = [pressed[0].1, pressed[1].1];
    let mut body = r.rect;
    for p in [minus, plus] {
        if p.amount.abs() > 0.001 {
            body = body.union(p.rect);
        }
    }
    let light = (pressed_light(minus.amount.max(plus.amount)), brighter(minus.glow, plus.glow));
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
    prefix: Text<'a>,
    suffix: Text<'a>,
    width: Option<f32>,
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
        // No movement times an endless speed is no number, which would take the place of the value.
        if speed.is_finite() {
            self.speed = speed;
        }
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

        let p = press(ui, &r, 0.6);
        let shown = show(*self.value);
        let layout = one_line(ui, &shown, &style, room);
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
                .number(v, lo, hi, step)
        });
        r
    }
}
