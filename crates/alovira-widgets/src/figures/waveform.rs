//! Sound as bars, with a place to play from.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, Response, Sense, Ui, Widget, rect, vec2};

use crate::numbers::part_by_keys;
use crate::player::clock;
use crate::util::{Text, changed, fade, offer_hand};

/// How loud a recording is all the way, and how far it was played. A click or a drag goes to
/// another place.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::Waveform;
///
/// fn voice(ui: &mut Ui, loudness: &[f32], at: &mut f32) {
///     if ui.add(Waveform::new("Voice message", loudness, at).seconds(48.0)).changed() {
///         // Go on from there.
///     }
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Waveform<'a> {
    name: Text<'a>,
    loudness: &'a [f32],
    at: &'a mut f32,
    seconds: Option<f32>,
    height: f32,
    tint: Option<Color>,
}

/// The loudest of some values, from 0 to 1. What is no number is silent.
fn loudest(values: &[f32]) -> f32 {
    values.iter().fold(0.0, |most: f32, v| most.max(v.abs())).min(1.0)
}

/// The loudness of bar `i` of `bars`. Each has at least one value, also when there are fewer of them.
fn bar(values: &[f32], i: usize, bars: usize) -> f32 {
    let from = i * values.len() / bars;
    let to = ((i + 1) * values.len()).div_ceil(bars);
    loudest(values.get(from..to).unwrap_or_default())
}

impl<'a> Waveform<'a> {
    /// How loud each part is, from 0 to 1, and how far it was played, from 0 to 1. The name is for
    /// screen readers.
    pub fn new(name: impl Into<Text<'a>>, loudness: &'a [f32], at: &'a mut f32) -> Self {
        Self { name: name.into(), loudness, at, seconds: None, height: 40.0, tint: None }
    }

    /// How long all of it takes. The arrow keys then go five seconds, and screen readers say the time.
    pub fn seconds(mut self, seconds: f32) -> Self {
        self.seconds = Some(seconds).filter(|s| s.is_finite() && *s > 0.0);
        self
    }

    /// Height in points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(8.0);
        self
    }

    /// Color of what was played, instead of [`Theme::accent`](alovira_core::Theme::accent).
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }

    fn draw(&self, ui: &mut Ui, r: &Response, at: f32) {
        const BAR: f32 = 3.0;
        const PITCH: f32 = 5.0;
        let area = r.rect;
        let bars = ((area.width() + PITCH - BAR) / PITCH).max(1.0) as usize;
        // They go to both edges, whatever is left of the width.
        let pitch = (area.width() - BAR) / (bars.max(2) - 1) as f32;
        let hover = fade(ui.ctx, r.id.with("hover"), r.hovered || r.held);
        let (s, tint) = (ui.surface, self.tint.unwrap_or(ui.ctx.theme.accent));
        let rest = s.strong_fill().lerp(s.tertiary(), 0.5 * hover);
        let played = at * area.width();
        let mut painter = ui.painter();
        for i in 0..bars {
            let x = pitch * i as f32;
            let height = (bar(self.loudness, i, bars) * area.height()).max(BAR);
            let place = rect(area.min.x + x, area.center().y - 0.5 * height, BAR, height);
            let done = ((played - x) / BAR).clamp(0.0, 1.0);
            painter.fill(place, Corners::Capsule, rest.lerp(tint, done));
        }
    }
}

impl Widget for Waveform<'_> {
    /// The response is `changed` when the user went to another place.
    fn show(self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        const STEP: f32 = 0.05;
        const STEP_SECONDS: f32 = 5.0;
        let id = ui.name(("waveform", &*self.name));
        let r = ui.allocate_response(id, vec2(ui.available_width(), self.height), Sense::Drag);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let kept = if self.at.is_nan() { 0.0 } else { self.at.clamp(0.0, 1.0) };
        let mut at = kept;
        let moves = r.pressed || r.held && r.delta.x != 0.0;
        if let Some(p) = r.pointer.filter(|_| moves && r.rect.width() > 0.0) {
            at = ((p.x - r.rect.min.x) / r.rect.width()).clamp(0.0, 1.0);
        }
        let step = self.seconds.map_or(STEP, |s| (STEP_SECONDS / s).min(1.0));
        at = part_by_keys(ui, &r, at, step);
        self.draw(ui, &r, at);
        ui.focus_ring(id, r.rect.expand(2.0), 8.0);
        ui.describe(|| {
            let node = AccessNode::new(id, Role::Slider, r.rect, &*self.name);
            let node = node.number(f64::from(100.0 * at), 0.0, 100.0, f64::from(100.0 * step));
            match self.seconds {
                Some(all) => node.value(format!("{} / {}", clock(at * all), clock(all))),
                None => node,
            }
        });
        let moved = at != kept;
        if moved {
            *self.at = at;
            ui.ctx.request_repaint();
        }
        changed(r, moved)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_value_is_in_a_bar_and_every_bar_has_a_value() {
        let one_loud = |n: usize, loud: usize| -> Vec<f32> {
            (0..n).map(|i| if i == loud { 0.7 } else { 0.1 }).collect()
        };
        for (n, bars) in [(1, 9), (7, 3), (10, 10), (1000, 37)] {
            for loud in 0..n {
                let values = one_loud(n, loud);
                let heights: Vec<f32> = (0..bars).map(|i| bar(&values, i, bars)).collect();
                assert!(heights.contains(&0.7), "{loud} of {n} is lost in {bars}");
                assert!(heights.iter().all(|h| *h >= 0.1));
            }
        }
        assert_eq!(bar(&[], 0, 4), 0.0);
        assert_eq!(loudest(&[f32::NAN, -0.4, 0.2]), 0.4);
        assert_eq!(loudest(&[f32::INFINITY]), 1.0);
    }
}
