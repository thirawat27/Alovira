//! The time that is left until something begins.

use std::sync::Arc;
use std::time::Duration;

use alovira_core::access::{AccessNode, Role};
use alovira_core::spring::Spring;
use alovira_core::{
    Color, Id, Motion, Rect, Response, Sense, TextLayout, TextStyle, Ui, Widget, rect, vec2,
};

use crate::util::{Text, medium, semibold};

/// Days, hours, minutes and seconds until something begins or ends, on tiles whose digits roll. It
/// draws itself again for every second.
///
/// ```
/// use std::time::{Duration, Instant};
///
/// use alovira_core::Ui;
/// use alovira_widgets::Countdown;
///
/// fn start(ui: &mut Ui, start: Instant) {
///     let left = start.saturating_duration_since(Instant::now());
///     ui.add(Countdown::new("Until the start", left));
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Countdown<'a> {
    name: Text<'a>,
    left: Duration,
    paused: bool,
    size: f32,
}

/// A digit, and the one before it while that rolls away.
#[derive(Clone, Copy)]
struct Roll {
    now: u8,
    before: u8,
    t: Spring,
}

/// Seconds as days, hours, minutes and seconds.
fn parts(seconds: u64) -> [u64; 4] {
    [seconds / 86_400, seconds / 3600 % 24, seconds / 60 % 60, seconds % 60]
}

/// The digits of a number, of which there are at least two.
fn digits_of(mut n: u64) -> Vec<u8> {
    let mut all = Vec::new();
    while n > 0 || all.len() < 2 {
        all.push((n % 10) as u8);
        n /= 10;
    }
    all.reverse();
    all
}

impl<'a> Countdown<'a> {
    /// The time that is left now. The name is what a screen reader says.
    pub fn new(name: impl Into<Text<'a>>, left: Duration) -> Self {
        Self { name: name.into(), left, paused: false, size: 28.0 }
    }

    /// The time stands still, so there is nothing to draw again.
    pub fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }

    /// Size of the digits in points.
    pub fn font_size(mut self, size: f32) -> Self {
        self.size = size.clamp(8.0, 200.0);
        self
    }

    /// Asks for the frame in which the next second is over.
    fn come_back(&self, ui: &mut Ui) {
        /// A frame that comes too early would still show the old one.
        const LATER: Duration = Duration::from_millis(4);
        if !self.paused && !self.left.is_zero() {
            let part = Duration::from_nanos(self.left.subsec_nanos().into());
            ui.ctx.request_repaint_after(part + LATER);
        }
    }
}

/// Shows digits beside each other in the middle of a tile.
pub(super) fn roll(
    ui: &mut Ui,
    id: Id,
    tile: Rect,
    digits: &[u8],
    (style, each, ink): (&TextStyle, f32, Color),
) {
    let still = ui.ctx.theme.reduce_motion;
    let left = tile.center().x - 0.5 * each * digits.len() as f32;
    for (i, digit) in digits.iter().enumerate() {
        // Counted from the right, so that one digit more changes nothing at the others.
        let id = id.with(digits.len() - i);
        let first = Roll { now: *digit, before: *digit, t: Spring::new(1.0) };
        let mut r = ui.ctx.try_get(id).unwrap_or(first);
        if r.now != *digit {
            r = Roll { now: *digit, before: r.now, t: Spring::new(0.0) };
        }
        if r.t.step(1.0, ui.ctx.motion(Motion::SMOOTH), ui.ctx.dt()) {
            ui.ctx.request_repaint();
        }
        ui.ctx.set(id, r);
        let place = rect(left + each * i as f32, tile.min.y, each, tile.height());
        let t = r.t.value.clamp(0.0, 1.0);
        let way = if still { 0.0 } else { 0.45 * tile.height() };
        let [new, old] = [r.now, r.before].map(|d| ui.layout_text(&d.to_string(), style, None));
        let mut painter = ui.painter().clipped(tile);
        let mut write = |text: &Arc<TextLayout>, down: f32, ink: Color| {
            painter.text_centered(place.translate(vec2(0.0, down)), text, ink, 1.0);
        };
        write(&new, way * (t - 1.0), ink.fade(t));
        if t < 1.0 {
            write(&old, way * t, ink.fade(1.0 - t));
        }
    }
}

impl Widget for Countdown<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        const GAP: f32 = 8.0;
        let id = ui.name(("countdown", &*self.name));
        let words = ui.ctx.theme.words;
        // A part of a second still counts, so that it ends at zero and not a second before.
        let whole = self.left.as_secs().saturating_add(u64::from(self.left.subsec_nanos() > 0));
        let names = [words.days, words.hours, words.minutes, words.seconds];
        let shown: Vec<_> = parts(whole).into_iter().zip(names).collect();
        // Days are only there while there are some.
        let shown = if shown[0].0 == 0 { &shown[1..] } else { &shown[..] };

        let style = semibold(self.size);
        let each = ui.layout_text("0", &style, None).size.x.max(0.6 * self.size);
        let labels: Vec<_> =
            shown.iter().map(|(_, name)| ui.layout_text(name, &medium(11.5), None)).collect();
        let height = 1.9 * self.size;
        let widths: Vec<f32> = shown
            .iter()
            .zip(&labels)
            .map(|((n, _), label)| {
                (each * digits_of(*n).len() as f32 + self.size).max(label.size.x)
            })
            .collect();
        let under = labels.iter().map(|l| l.size.y).fold(0.0, f32::max);
        let width = widths.iter().sum::<f32>() + GAP * (shown.len() - 1) as f32;
        let r = ui.allocate_response(id, vec2(width, height + 4.0 + under), Sense::Hover);

        let (s, mut x) = (ui.surface, r.rect.min.x);
        for (i, ((n, name), label)) in shown.iter().zip(&labels).enumerate() {
            let tile = rect(x, r.rect.min.y, widths[i], height);
            let corners = ui.ctx.theme.corners(0.42 * self.size, tile.size());
            let at = vec2(tile.center().x - 0.5 * label.size.x, tile.max.y + 4.0);
            let mut painter = ui.painter();
            painter.fill(tile, corners, s.fill());
            painter.text(at, label, s.secondary());
            let ink = ui.surface.text();
            roll(ui, id.with(name), tile, &digits_of(*n), (&style, each, ink));
            x = tile.max.x + GAP;
        }
        if r.rect.intersects(ui.clip()) {
            self.come_back(ui);
        }
        ui.describe(|| {
            let said: Vec<_> = shown.iter().map(|(n, name)| format!("{n} {name}")).collect();
            AccessNode::new(id, Role::Label, r.rect, &*self.name).value(said.join(", "))
        });
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seconds_become_days_and_digits() {
        assert_eq!(parts(0), [0; 4]);
        assert_eq!(parts(86_399), [0, 23, 59, 59]);
        assert_eq!(parts(2 * 86_400 + 3 * 3600 + 4 * 60 + 5), [2, 3, 4, 5]);
        assert_eq!(digits_of(0), [0, 0]);
        assert_eq!(digits_of(7), [0, 7]);
        assert_eq!(digits_of(120), [1, 2, 0]);
        assert_eq!(digits_of(u64::MAX).len(), 20);
    }
}
