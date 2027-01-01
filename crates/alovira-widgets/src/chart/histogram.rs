//! How often numbers of a size come up.

use std::ops::RangeInclusive;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, Rect, Response, Sense, Ui, Widget, rect, vec2};

use super::axis::{Axis, draw_axis, draw_axis_below, number};
use super::usual_color;
use super::words::{TipLine, show_tip};
use crate::util::Text;

/// Shows how often values of each size come up. The steps have round numbers.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::Histogram;
///
/// fn answers(ui: &mut Ui, times: &[f32]) {
///     ui.add(Histogram::new("Time to answer", times).steps(20).unit(" ms"));
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Histogram<'a> {
    name: Text<'a>,
    values: &'a [f32],
    steps: usize,
    range: Option<RangeInclusive<f32>>,
    unit: Text<'a>,
    height: f32,
    color: Option<Color>,
}

/// Steps and how many values lie in each.
fn count(values: &[f32], range: Option<&RangeInclusive<f32>>, steps: usize) -> (Axis, Vec<u32>) {
    let finite = || values.iter().copied().filter(|v| v.is_finite()).map(|v| v.clamp(-1e36, 1e36));
    let steps = steps.clamp(1, 500) as f32;
    let given = range.filter(|r| r.end() > r.start() && (r.end() - r.start()).is_finite());
    let axis = if let Some(r) = given {
        let round = Axis::exactly(*r.start(), *r.end(), steps);
        Axis { step: (round.high - round.low) / steps, ..round }
    } else {
        let (low, high) = finite().fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(v), h.max(v)));
        let (low, high) = if low > high { (0.0, 1.0) } else { (low, high) };
        Axis::around(low, high, steps)
    };
    let many = ((axis.high - axis.low) / axis.step).round().clamp(1.0, 1000.0) as usize;
    let mut counts = vec![0; many];
    for v in finite().filter(|v| (axis.low..=axis.high).contains(v)) {
        // The very last value belongs to the last step.
        let i = (axis.part(v) * many as f32) as usize;
        counts[i.min(many - 1)] += 1;
    }
    (axis, counts)
}

impl<'a> Histogram<'a> {
    /// Shows these values. Screen readers read the name.
    pub fn new(name: impl Into<Text<'a>>, values: &'a [f32]) -> Self {
        Self {
            name: name.into(),
            values,
            steps: 16,
            range: None,
            unit: "".into(),
            height: 180.0,
            color: None,
        }
    }

    /// About how many steps there are. Their number changes a little so that they are round.
    pub fn steps(mut self, steps: usize) -> Self {
        self.steps = steps;
        self
    }

    /// Only counts values in these limits, in as many steps as asked for.
    pub fn range(mut self, range: RangeInclusive<f32>) -> Self {
        self.range = Some(range);
        self
    }

    /// What follows every value, such as `" ms"`.
    pub fn unit(mut self, unit: impl Into<Text<'a>>) -> Self {
        self.unit = unit.into();
        self
    }

    /// Height in points, with everything.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Color of the bars.
    pub fn tint(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

impl Widget for Histogram<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        let id = ui.name(("histogram", &*self.name));
        let size = vec2(ui.available_width().max(1.0), self.height);
        let r = ui.allocate_response(id, size, Sense::Hover);
        let (below, counts) = count(self.values, self.range.as_ref(), self.steps);
        let most = counts.iter().copied().max().unwrap_or(0).max(1);
        // Nothing is counted in halves.
        let lines = (self.height / 45.0).clamp(2.0, 6.0).floor().min(most as f32);
        let axis = Axis::around(0.0, most as f32, lines);
        let plot = draw_axis(ui, r.rect, axis, "", 18.0);
        // An axis has no more numbers than this, and they are round where the steps are not.
        let names = counts.len().min(Axis::MOST) as f32;
        let names = Axis::exactly(below.low, below.high, names);
        draw_axis_below(ui, plot, names, &self.unit, false);

        let color = self.color.unwrap_or(usual_color(0, ui.surface.darkness > 0.5));
        let step = plot.width() / counts.len() as f32;
        let near = r.pointer.filter(|p| r.hovered && plot.expand(4.0).contains(*p));
        let place =
            near.map(|p| (((p.x - plot.min.x) / step).max(0.0) as usize).min(counts.len() - 1));
        let ppp = ui.ctx.pixels_per_point();
        let gap = if step > 4.0 { 1.0 } else { 0.0 };
        for (i, n) in counts.iter().enumerate().filter(|(_, n)| **n > 0) {
            let height = axis.part(*n as f32) * plot.height();
            let x = plot.min.x + i as f32 * step;
            let bar = rect(x, plot.max.y - height, step - gap, height);
            let bar = if step > 3.0 { bar.snap(ppp) } else { bar };
            let whole = Rect::from_min_max(bar.min, bar.max + vec2(0.0, 6.0));
            let calm = if place.is_some_and(|p| p != i) { 0.55 } else { 1.0 };
            let corners = Corners::Round(3f32.min(0.25 * step));
            ui.painter().clipped(bar).fill(whole, corners, color.fade(calm));
        }
        let digits = below.decimals();
        let edge = |i: usize| below.low + i as f32 * (below.high - below.low) / counts.len() as f32;
        let to = ui.ctx.theme.words.to;
        let say = |i: usize| {
            let (a, b) = (number(edge(i), digits), number(edge(i + 1), digits));
            format!("{a} {to} {b}{}", self.unit)
        };
        if let Some(i) = place {
            let line = TipLine::new(ui, color, &number(counts[i] as f32, 0), "");
            show_tip(ui, id, (plot, plot.min.x + (i as f32 + 0.5) * step), &say(i), &[line]);
        }
        ui.describe(|| {
            // The step with the most values says the most.
            let top = counts.iter().position(|n| *n == most).unwrap_or(0);
            let value = format!("{}: {}", say(top), number(counts[top] as f32, 0));
            AccessNode::new(id, Role::Image, r.rect, &*self.name).value(value)
        });
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_value_is_counted_once() {
        let values: Vec<f32> = (0..=100).map(|i| i as f32).collect();
        let (axis, counts) = count(&values, None, 10);
        assert_eq!((axis.low, axis.high), (0.0, 100.0));
        assert_eq!(counts, [10, 10, 10, 10, 10, 10, 10, 10, 10, 11]);
        let (_, counts) = count(&values, Some(&(10.0..=19.0)), 3);
        assert_eq!(counts, [3, 3, 4]);
        for odd in [&[][..], &[f32::NAN], &[5.0], &[f32::MAX, f32::MIN], &[f32::INFINITY, 0.0]] {
            let (_, counts) = count(odd, None, 0);
            let finite = odd.iter().filter(|v| v.is_finite()).count();
            assert_eq!(counts.iter().sum::<u32>() as usize, finite, "{odd:?}");
        }
    }
}
