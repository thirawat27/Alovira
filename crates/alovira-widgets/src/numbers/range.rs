//! A slider that chooses the lowest and the highest number of a range.

use std::ops::RangeInclusive;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    Color, Corners, Cursor, Id, Motion, Rect, Response, Sense, Ui, Vec2, Widget, rect, vec2,
};

use super::scale::Scale;
use super::track_options;
use super::{Number, limits, mend, track_height};
use crate::thumb::{Flex, Goal, Thumb, thumb_glass};
use crate::util::{Text, is_idle_unseen, usual_width, with};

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
        let step = super::usual_step::<T>(self.step.map(T::to_f64));
        let scale = Scale::new(limits(&self.range), step, (width, rest.x));
        let before = *self.value;
        mend(&mut self.value.0, scale.ends);
        mend(&mut self.value.1, scale.ends);
        let mut now = [self.value.0.to_f64(), self.value.1.to_f64()].map(|v| scale.clamp(v));
        now[1] = now[1].max(now[0]);
        let start = now;

        let halves = halves(area, now.map(|v| scale.position(v)));
        let mut thumbs = [0, 1].map(|i| {
            let part = id.with(i);
            let r = with(ui.interact(part, halves[i], Sense::Drag), |r| r.rect = area);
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

        if is_idle_unseen(ui, &all) {
            [0, 1].into_iter().for_each(|i| Thumb::forget(ui.ctx, id.with(i)));
            return all;
        }
        step_thumbs(ui, &mut thumbs, (&scale, now), all.changed, (rest, lifted));
        self.draw(ui, area, &scale, now, thumbs.map(|(r, t, _)| (r.id, t)));
        all
    }
}

/// Parts of a track for two thumbs, which are `at` these places from its left end. Each owns the
/// track up to the middle between them.
fn halves(area: Rect, at: [f32; 2]) -> [Rect; 2] {
    let first = area.min.x + 1.0;
    let middle = area.min.x + 0.5 * (at[0] + at[1]);
    let middle = middle.clamp(first, (area.max.x - 1.0).max(first));
    let left = Rect::from_min_max(area.min, vec2(middle, area.max.y));
    [left, Rect::from_min_max(vec2(middle, area.min.y), area.max)]
}

/// Moves the thumbs on toward the numbers `now`, one of which may have `changed`. They have a size
/// at `rest` and one while they are `lifted`.
fn step_thumbs(
    ui: &mut Ui,
    thumbs: &mut [(Response, Thumb, f32); 2],
    (scale, now): (&Scale, [f64; 2]),
    changed: bool,
    (rest, lifted): (Vec2, Vec2),
) {
    let flex = Flex::thumb(rest.y).liquid(ui.ctx.theme.lens.liquidity);
    for ((r, t, over), v) in thumbs.iter_mut().zip(now) {
        let free = scale.position(v);
        // One that is stopped by the other does not give way.
        let target = if now[0] == now[1] { free } else { free + *over };
        if !r.held && !r.released && !changed {
            t.nudge(target);
        }
        let follow = Motion::new(if r.held { 0.12 } else { 0.30 }, 0.88);
        let goal = Goal { target, follow, raised: r.held, rest, lifted, flex };
        t.step(&goal, &ui.ctx.theme, ui.ctx.dt());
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
        let corners = ui.ctx.theme.pill(track.size());
        ui.painter().fill(track, corners, empty);
        ui.painter().fill(filled, Corners::Sharp, tint);
        let words = [ui.ctx.theme.words.from, ui.ctx.theme.words.to];
        for (i, (id, t)) in thumbs.into_iter().enumerate() {
            let thumb = t.rect(area.min.x, y, ui.ctx.pixels_per_point());
            let g =
                thumb_glass(ui, &t, thumb, self.scale, self.thumb.unwrap_or(ui.surface.thumb()));
            ui.painter().glass(g);
            ui.focus_ring(id, thumb, ui.ctx.theme.pill(thumb.size()));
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
