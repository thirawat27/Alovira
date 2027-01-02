//! The numbers beside a chart.

use alovira_core::{Corners, Rect, Ui, Vec2, rect, vec2};

use crate::numbers::with_commas;

/// The numbers at the left side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Axis {
    pub(super) low: f32,
    pub(super) high: f32,
    pub(super) step: f32,
}

impl Axis {
    /// More steps than this have no number.
    pub(super) const MOST: usize = 50;

    /// An axis with round numbers that holds all values, with about `count` steps.
    pub(super) fn around(low: f32, high: f32, count: f32) -> Self {
        // One value alone gets some space around it.
        let (low, high) = if high - low > f32::EPSILON * high.abs().max(low.abs()).max(1e-30) {
            (low, high)
        } else {
            let room = if high == 0.0 { 1.0 } else { 0.5 * high.abs() };
            (low - room, high + room)
        };
        let step = Self::round_step((high - low) / count);
        Self { low: (low / step).floor() * step, high: (high / step).ceil() * step, step }
    }

    /// Exactly these limits.
    pub(super) fn exactly(low: f32, high: f32, count: f32) -> Self {
        Self { low, high, step: Self::round_step((high - low) / count) }
    }

    fn round_step(raw: f32) -> f32 {
        let power = 10f32.powf(raw.max(1e-30).log10().floor());
        let n = raw / power;
        let nice = [1.0, 2.0, 2.5, 5.0, 10.0].into_iter().find(|s| n <= s * 1.0001);
        nice.unwrap_or(10.0) * power
    }

    /// How far up a value is, from 0 to 1.
    pub(super) fn part(self, v: f32) -> f32 {
        (v - self.low) / (self.high - self.low)
    }

    pub(super) fn ticks(self) -> impl Iterator<Item = f32> {
        let first = (self.low / self.step - 1e-3).ceil();
        let count =
            ((self.high / self.step + 1e-3).floor() - first).clamp(0.0, Self::MOST as f32) as u32;
        (0..=count).map(move |i| (first + i as f32) * self.step)
    }

    /// Digits that tell neighbouring ticks apart.
    pub(super) fn decimals(self) -> usize {
        /// More would leave no room for the chart.
        const MOST: usize = 12;
        (0..MOST)
            .find(|d| {
                let scaled = self.step * 10f32.powi(*d as i32);
                // A step that rounds to nothing is not written yet.
                scaled > 0.5 && (scaled - scaled.round()).abs() < 1e-3 * scaled.max(1.0)
            })
            .unwrap_or(MOST)
    }
}

/// Writes a number with commas between thousands.
pub(super) fn number(v: f32, decimals: usize) -> String {
    // No number has more of them, and formatting takes no more than 65535.
    let decimals = decimals.min(149);
    with_commas(&format!("{v:.decimals$}"))
}

/// Writes a tick of an axis, short when the axis reaches large numbers.
pub(super) fn tick(v: f32, axis: Axis) -> String {
    let most = axis.low.abs().max(axis.high.abs());
    let sizes = [(1e9, "B"), (1e6, "M"), (1e3, "K")];
    match sizes.into_iter().find(|(size, _)| most >= 1e4 && most >= *size) {
        Some((size, letter)) if v != 0.0 => {
            let short = Axis { step: axis.step / size, ..axis };
            number(v / size, short.decimals()) + letter
        }
        Some(_) => "0".into(),
        None => number(v, axis.decimals()),
    }
}

/// Draws the numbers at the left side with their lines, and keeps some room below for names. Returns
/// the space that is left for the values.
pub(super) fn draw_axis(ui: &mut Ui, space: Rect, axis: Axis, unit: &str, below: f32) -> Rect {
    let (caption, soft) = (ui.ctx.theme.caption(), ui.surface.secondary());
    let ticks: Vec<_> = axis
        .ticks()
        .map(|v| (v, ui.layout_text(&(tick(v, axis) + unit), &caption, None)))
        .collect();
    let gutter = ticks.iter().map(|t| t.1.size.x).fold(0.0, f32::max) + 10.0;
    let min = space.min + vec2(gutter, 7.0);
    let max = vec2(space.max.x - 6.0, space.max.y - 7.0 - below);
    let left = Rect::from_min_max(min, max.max(min + Vec2::splat(1.0)));
    let ppp = ui.ctx.pixels_per_point();
    let line = ui.surface.separator();
    let mut painter = ui.painter();
    for (v, text) in &ticks {
        let y = left.max.y - axis.part(*v) * left.height();
        let rule = rect(left.min.x, y - 0.5, left.width(), 1.0).snap(ppp);
        painter.fill(rule, Corners::Sharp, line);
        let at = vec2(left.min.x - 10.0 - text.size.x, y - text.size.y * 0.5);
        painter.text(at, text, soft);
    }
    left
}

/// Draws numbers below a chart, as many as there is room for. With `lines` they go up through it.
pub(super) fn draw_axis_below(ui: &mut Ui, plot: Rect, axis: Axis, unit: &str, lines: bool) {
    let (caption, soft) = (ui.ctx.theme.caption(), ui.surface.secondary());
    let ticks: Vec<_> = axis
        .ticks()
        .map(|v| (v, ui.layout_text(&(tick(v, axis) + unit), &caption, None)))
        .collect();
    let widest = ticks.iter().map(|t| t.1.size.x).fold(0.0, f32::max) + 10.0;
    let pace = axis.part(axis.low + axis.step) * plot.width();
    let every = (widest / pace.max(0.01)).ceil().max(1.0) as usize;
    let ppp = ui.ctx.pixels_per_point();
    let line = ui.surface.separator();
    let mut painter = ui.painter();
    for (v, text) in ticks.iter().step_by(every) {
        let x = plot.min.x + axis.part(*v) * plot.width();
        if lines {
            let rule = rect(x - 0.5, plot.min.y, 1.0, plot.height()).snap(ppp);
            painter.fill(rule, Corners::Sharp, line.fade(0.6));
        }
        let at = (x - 0.5 * text.size.x).min(plot.max.x + 6.0 - text.size.x);
        painter.text(vec2(at, plot.max.y + 8.0), text, soft);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axes_have_round_numbers() {
        let said = |low, high| -> Vec<String> {
            let a = Axis::around(low, high, 4.0);
            a.ticks().map(|v| tick(v, a)).collect()
        };
        assert_eq!(said(0.0, 97.0), ["0", "25", "50", "75", "100"]);
        assert_eq!(said(-3.0, 4.0), ["\u{2212}4", "\u{2212}2", "0", "2", "4"]);
        assert_eq!(said(0.12, 0.31), ["0.10", "0.15", "0.20", "0.25", "0.30", "0.35"]);
        assert_eq!(said(0.0, 7200.0), ["0", "2,000", "4,000", "6,000", "8,000"]);
        assert_eq!(said(0.0, 0.002), ["0.0000", "0.0005", "0.0010", "0.0015", "0.0020", "0.0025"]);
        for (low, high) in [(10_000.0, 10_002.0), (0.0, 3e-8)] {
            let ticks = said(low, high);
            assert!(ticks.windows(2).all(|t| t[0] != t[1]), "{ticks:?}");
        }
        assert_eq!(said(0.0, 48_000.0), ["0", "20K", "40K", "60K"]);
        assert_eq!(said(5.0, 5.0), ["2", "4", "6", "8"], "one value gets space around it");
        assert!(!said(0.0, 0.0).is_empty());
        for (low, high) in [(1e30, 2e30), (-1e-20, 1e-20), (16_777_216.0, 16_777_217.0)] {
            let a = Axis::around(low, high, 4.0);
            assert!(a.low <= low && a.high >= high && a.ticks().count() < 60, "{a:?}");
        }
    }

    #[test]
    fn numbers_are_easy_to_read() {
        assert_eq!(number(1_234_567.0, 0), "1,234,567");
        assert_eq!(number(-1234.5, 1), "\u{2212}1,234.5");
        assert_eq!(number(-0.001, 1), "0.0", "there is no negative zero");
        assert_eq!(number(999.0, 0), "999");
    }
}
