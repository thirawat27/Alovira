//! Where the values of a chart are, and how they are drawn.

use alovira_core::{Color, Corners, Paint, Painter, Rect, Ui, Vec2, vec2};

use super::axis::Axis;

/// Points of a line, at most a few per pixel. Of many values in one pixel the lowest and the
/// highest are kept, so no peak gets lost.
fn thinned(values: &[f32], x: impl Fn(usize) -> f32, pixels: f32) -> Vec<Vec<(f32, f32)>> {
    let bucket = (values.len() as f32 / pixels.max(1.0)).ceil().max(1.0) as usize;
    let mut runs = vec![Vec::new()];
    for (n, part) in values.chunks(bucket).enumerate() {
        let start = n * bucket;
        let finite = || part.iter().enumerate().filter(|(_, v)| v.is_finite());
        let low = finite().min_by(|a, b| a.1.total_cmp(b.1));
        let high = finite().max_by(|a, b| a.1.total_cmp(b.1));
        let Some(((a, low), (b, high))) = low.zip(high) else {
            runs.push(Vec::new());
            continue;
        };
        let mut both = [(a, *low), (b, *high)];
        both.sort_by_key(|p| p.0);
        let run = runs.last_mut().expect("there is always one");
        run.push((x(start + both[0].0), both[0].1));
        if a != b {
            run.push((x(start + both[1].0), both[1].1));
        }
    }
    runs.retain(|r| !r.is_empty());
    runs
}

/// Where the values of a chart go.
#[derive(Clone, Copy)]
pub(super) struct Plot {
    pub(super) rect: Rect,
    pub(super) axis: Axis,
    /// Places from left to right.
    pub(super) count: usize,
    /// Series of bars, which stand side by side at every place.
    pub(super) bars: usize,
    pub(super) dark: bool,
    pub(super) ppp: f32,
}

impl Plot {
    pub(super) fn y(&self, v: f32) -> f32 {
        self.rect.max.y - self.axis.part(v).clamp(0.0, 1.0) * self.rect.height()
    }

    /// The line of zero, or the end of the axis that is closest to it.
    fn base(&self) -> f32 {
        self.y(0f32.clamp(self.axis.low, self.axis.high))
    }

    fn band(&self) -> f32 {
        self.rect.width() / self.count.max(1) as f32
    }

    /// Lines alone reach from side to side. Bars stand in the middle of their place.
    fn reaches(&self) -> bool {
        self.bars == 0 && self.count > 1
    }

    pub(super) fn x(&self, i: usize) -> f32 {
        if self.reaches() {
            self.rect.min.x + self.rect.width() * i as f32 / (self.count - 1) as f32
        } else {
            self.rect.min.x + self.band() * (i as f32 + 0.5)
        }
    }

    /// The place that is closest to the pointer.
    pub(super) fn place(&self, x: f32) -> usize {
        let x = x - self.rect.min.x;
        let last = self.count.saturating_sub(1) as f32;
        let i = if self.reaches() {
            (x / self.rect.width() * last).round()
        } else {
            (x / self.band()).floor()
        };
        i.clamp(0.0, last) as usize
    }

    /// Lines at the edge are drawn in full.
    pub(super) fn clip(&self) -> Rect {
        self.rect.expand(6.0)
    }
}

/// The bars that are seen when `each` of them share a pixel: the one that goes up the most, and the
/// one that goes down the most.
fn longest(values: &[f32], each: usize) -> impl Iterator<Item = (usize, f32)> {
    values.chunks(each).enumerate().flat_map(move |(n, part)| {
        let mut ends: [Option<(usize, f32)>; 2] = [None; 2];
        for (i, v) in part.iter().enumerate().filter(|(_, v)| v.is_finite()) {
            let place = (n * each + i, *v);
            if ends[0].is_none_or(|e| *v > e.1) {
                ends[0] = Some(place);
            }
            if ends[1].is_none_or(|e| *v < e.1) {
                ends[1] = Some(place);
            }
        }
        if ends[0] == ends[1] {
            ends[1] = None;
        }
        ends.into_iter().flatten()
    })
}

/// Draws the bars of one series, which is the one at `n` of those with bars.
pub(super) fn draw_bars(
    ui: &mut Ui,
    plot: &Plot,
    n: usize,
    values: &[f32],
    color: Color,
    place: Option<usize>,
) {
    const MOST: f32 = 24.0;
    let (bars, base) = (plot.bars as f32, plot.base());
    let gap = if plot.bars > 1 { 2.0 } else { 0.0 };
    let room = plot.band() * 0.74 / bars - gap;
    let width = room.clamp(1.0 / plot.ppp, MOST);
    let left = (n as f32 - 0.5 * bars) * (width + gap) + 0.5 * gap;
    let pixels = (plot.rect.width() * plot.ppp).max(1.0) as usize;
    let each = values.len().div_ceil(pixels).max(1);
    for (i, v) in longest(values, each) {
        let (x, y) = (plot.x(i) + left, plot.y(v));
        let body = Rect::from_min_max(vec2(x, y.min(base)), vec2(x + width, y.max(base)));
        let body = if width > 3.0 { body.snap(plot.ppp) } else { body };
        if body.height() < 0.5 {
            continue;
        }
        // Only the end is round. The other corners lie behind the line of zero.
        let mut whole = body;
        if y <= base {
            whole.max.y += 8.0;
        } else {
            whole.min.y -= 8.0;
        }
        let calm = if place.is_some_and(|p| p / each != i / each) { 0.55 } else { 1.0 };
        let corners = Corners::Round(4f32.min(width * 0.4));
        let mut painter = ui.painter().clipped(plot.clip().intersect(body));
        painter.fill(whole, corners, color.fade(calm));
    }
}

/// Draws the line of one series, over a thin color when it is an area.
pub(super) fn draw_line(ui: &mut Ui, plot: &Plot, values: &[f32], color: Color, area: bool) {
    let mut painter = ui.painter().clipped(plot.clip());
    for run in &thinned(values, |i| plot.x(i), plot.rect.width()) {
        if area {
            wash(&mut painter, run, plot, color);
        }
        for pair in run.windows(2) {
            let [a, b] = [pair[0], pair[1]].map(|(x, v)| vec2(x, plot.y(v)));
            painter.line(a, b, 2.0, color);
        }
        // A value between two gaps is a dot.
        if let [(x, v)] = run[..] {
            let dot = Rect::from_center_size(vec2(x, plot.y(v)), Vec2::splat(5.0));
            painter.fill(dot, Corners::Capsule, color);
        }
    }
}

/// Fills the space between a line and the one of zero with a thin color, in narrow strips.
fn wash(painter: &mut Painter<'_>, run: &[(f32, f32)], plot: &Plot, color: Color) {
    let (Some(first), Some(last)) = (run.first(), run.last()) else { return };
    let base = plot.base();
    let strip = 2.0 / plot.ppp;
    let start = (first.0 / strip).ceil() as i64;
    let end = (last.0 / strip).floor() as i64;
    let mut at = 0;
    for n in start..end {
        let x = n as f32 * strip;
        let middle = x + 0.5 * strip;
        while at + 2 < run.len() && run[at + 1].0 < middle {
            at += 1;
        }
        let (a, b) = (run[at], run[(at + 1).min(run.len() - 1)]);
        let t = ((middle - a.0) / (b.0 - a.0).max(1e-6)).clamp(0.0, 1.0);
        let y = plot.y(a.1) + (plot.y(b.1) - plot.y(a.1)) * t;
        // Strong at the line, and gone where a line at the edge of the chart would end.
        let reach = plot.rect.height().max(1.0);
        let edge = 0.26 * ((y - base).abs() / reach).clamp(0.15, 1.0).sqrt();
        let (from, to) = (color.alpha(edge), color.alpha(0.02));
        let r = Rect::from_min_max(vec2(x, y.min(base)), vec2(x + strip, y.max(base)));
        let paint = if y <= base { Paint::vertical(from, to) } else { Paint::vertical(to, from) };
        painter.fill(r, Corners::Sharp, paint);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peaks_survive_and_gaps_stay() {
        let mut many = vec![0.0; 100_000];
        many[54_321] = 9.0;
        let runs = thinned(&many, |i| i as f32, 200.0);
        assert_eq!(runs.len(), 1);
        assert!(runs[0].len() <= 400 && runs[0].contains(&(54_321.0, 9.0)));
        assert!(runs[0].windows(2).all(|p| p[0].0 < p[1].0));
        let runs = thinned(&[1.0, f32::NAN, 2.0, 3.0, f32::INFINITY], |i| i as f32, 200.0);
        assert_eq!(runs, [vec![(0.0, 1.0)], vec![(2.0, 2.0), (3.0, 3.0)]]);
    }
}
