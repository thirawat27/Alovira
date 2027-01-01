//! How values spread.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, Rect, Response, Sense, Ui, Vec2, Widget, vec2};

use super::axis::{Axis, draw_axis, number};
use super::usual_color;
use super::words::{TipLine, show_tip};
use crate::util::{Text, medium, one_line};

/// Shows how the values of each group spread: a box for the half in the middle with a line at the median, thin
/// lines for the rest, and dots for those far outside.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::BoxPlot;
///
/// fn waiting(ui: &mut Ui, monday: &[f32], friday: &[f32]) {
///     let waiting = BoxPlot::new("Waiting time").group("Monday", monday).group("Friday", friday);
///     ui.add(waiting.unit(" min"));
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct BoxPlot<'a> {
    name: Text<'a>,
    groups: Vec<(Text<'a>, &'a [f32], Option<Color>)>,
    unit: Text<'a>,
    height: f32,
}

/// What is drawn of a group.
#[derive(Clone, Debug, PartialEq)]
struct Spread {
    /// The lower end, the first quarter, the median, the third quarter and the upper end.
    marks: [f32; 5],
    outside: Vec<f32>,
}

impl Spread {
    /// `None` without a finite value.
    fn of(values: &[f32]) -> Option<Self> {
        let mut v: Vec<f32> = values.iter().copied().filter(|v| v.is_finite()).collect();
        let last = v.len().checked_sub(1)?;
        // Only these places are put in order, which takes much less time than all of them.
        let mut from = 0;
        let [low, middle, high] = [0.25, 0.5, 0.75].map(|p| {
            let at = p * last as f32;
            let i = (at as usize).min(last);
            let (_, here, above) = v[from..].select_nth_unstable_by(i - from, f32::total_cmp);
            from = i;
            let next = above.iter().copied().min_by(f32::total_cmp).unwrap_or(*here);
            *here + (next - *here) * at.fract()
        });
        // Farther out than one and a half boxes, a value is on its own.
        let room = 1.5 * (high - low);
        let near = |x: &f32| (low - room..=high + room).contains(x);
        let inside = || v.iter().copied().filter(near);
        let ends = [inside().reduce(f32::min)?.min(low), inside().reduce(f32::max)?.max(high)];
        let mut outside: Vec<f32> = v.iter().copied().filter(|x| !near(x)).collect();
        outside.sort_unstable_by(f32::total_cmp);
        Some(Self { marks: [ends[0], low, middle, high, ends[1]], outside })
    }
}

/// A group that was looked at in the last frame, because comparing it takes much less time than finding
/// its quarters.
#[derive(Default)]
struct Known {
    values: Vec<f32>,
    spread: Option<Spread>,
}

impl Known {
    fn update(&mut self, values: &[f32]) {
        // Whole parts are compared much faster than single numbers.
        const PART: usize = 64;
        let differs = |(a, b): (&[f32], &[f32])| {
            a.iter().zip(b).fold(0, |d, (a, b)| d | (a.to_bits() ^ b.to_bits())) != 0
        };
        let mut parts = self.values.chunks(PART).zip(values.chunks(PART));
        if self.values.len() != values.len() || parts.any(differs) {
            self.values.clear();
            self.values.extend_from_slice(values);
            self.spread = Spread::of(values);
        }
    }
}

impl<'a> BoxPlot<'a> {
    /// Without a group yet. Screen readers say its name.
    pub fn new(name: impl Into<Text<'a>>) -> Self {
        Self { name: name.into(), groups: Vec::new(), unit: "".into(), height: 220.0 }
    }

    /// Adds a group with all of its values.
    pub fn group(mut self, name: impl Into<Text<'a>>, values: &'a [f32]) -> Self {
        self.groups.push((name.into(), values, None));
        self
    }

    /// Color of the last group.
    pub fn tint(mut self, color: Color) -> Self {
        if let Some(last) = self.groups.last_mut() {
            last.2 = Some(color);
        }
        self
    }

    /// What follows the numbers, such as ` min`.
    pub fn unit(mut self, unit: impl Into<Text<'a>>) -> Self {
        self.unit = unit.into();
        self
    }

    /// Height in points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(80.0);
        self
    }
}

impl Widget for BoxPlot<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        let id = ui.name(("box plot", &*self.name));
        let size = vec2(ui.available_width().max(1.0), self.height);
        let r = ui.allocate_response(id, size, Sense::Hover);
        let mut known: Vec<Known> = ui.ctx.take(id).unwrap_or_default();
        known.resize_with(self.groups.len(), Known::default);
        known.iter_mut().zip(&self.groups).for_each(|(k, g)| k.update(g.1));
        let spreads = || known.iter().map(|k| &k.spread);
        let all = || spreads().flatten().flat_map(|s| s.marks.iter().chain(&s.outside));
        let low = all().copied().fold(f32::INFINITY, f32::min);
        let high = all().copied().fold(f32::NEG_INFINITY, f32::max);
        let (low, high) = if low <= high { (low, high) } else { (0.0, 1.0) };
        let axis = Axis::around(low, high, (self.height / 45.0).clamp(2.0, 6.0).floor());
        let plot = draw_axis(ui, r.rect, axis, &self.unit, 20.0);
        let step = plot.width() / self.groups.len().max(1) as f32;
        let y = |v: f32| plot.max.y - axis.part(v) * plot.height();
        let near = r.pointer.filter(|p| r.hovered && plot.contains(*p));
        let chosen = near.map(|p| ((p.x - plot.min.x) / step) as usize);
        let (ink, quiet) = (ui.surface.text(), ui.surface.secondary());
        let dark = ui.surface.darkness > 0.5;
        for (i, ((name, _, tint), spread)) in self.groups.iter().zip(spreads()).enumerate() {
            let x = plot.min.x + (i as f32 + 0.5) * step;
            let label = one_line(ui, name, &medium(11.0), step - 6.0);
            let at = vec2(x - 0.5 * label.size.x, plot.max.y + 5.0);
            ui.painter().text(at, &label, quiet);
            let Some(s) = spread else { continue };
            let color = tint.unwrap_or(usual_color(i, dark));
            let color = color.fade(if chosen.is_some_and(|c| c != i) { 0.55 } else { 1.0 });
            let half = (0.28 * step).clamp(3.0, 28.0);
            let [from, low, middle, high, to] = s.marks.map(y);
            let mut painter = ui.painter();
            for (end, side) in [(to, high), (from, low)] {
                painter.line(vec2(x, end), vec2(x, side), 1.5, color);
                painter.line(vec2(x - 0.5 * half, end), vec2(x + 0.5 * half, end), 1.5, color);
            }
            let body =
                Rect::from_min_max(vec2(x - half, high), vec2(x + half, low.max(high + 1.0)));
            let corners = Corners::Round(4f32.min(0.5 * body.height()));
            painter.fill(body, corners, color.fade(0.25));
            painter.stroke(body, corners, 1.5, color);
            painter.line(vec2(x - half + 1.0, middle), vec2(x + half - 1.0, middle), 2.5, ink);
            for v in &s.outside {
                let dot = Rect::from_center_size(vec2(x, y(*v)), Vec2::splat(5.0));
                painter.fill(dot, Corners::Capsule, color);
            }
        }
        let digits = axis.decimals() + 1;
        let say = |v: f32| format!("{}{}", number(v, digits), self.unit);
        if let Some(i) = chosen
            && let Some(Some(s)) = spreads().nth(i)
        {
            let color = self.groups[i].2.unwrap_or(usual_color(i, dark));
            // From the upper end down, as they are drawn.
            let lines: Vec<_> =
                s.marks.iter().rev().map(|v| TipLine::new(ui, color, &say(*v), "")).collect();
            let x = plot.min.x + (i as f32 + 0.5) * step;
            show_tip(ui, id, (plot, x), &self.groups[i].0, &lines);
        }
        ui.describe(|| {
            let said = self.groups.iter().zip(spreads()).filter_map(|((name, ..), s)| {
                Some(format!("{name} {}", say(s.as_ref()?.marks[2])))
            });
            let said = said.collect::<Vec<_>>().join(", ");
            AccessNode::new(id, Role::Image, r.rect, &*self.name).value(said)
        });
        ui.ctx.set(id, known);
        r
    }
}

#[cfg(test)]
mod tests {
    use super::{Known, Spread};

    #[test]
    fn values_far_outside_are_on_their_own() {
        let s = Spread::of(&[5.0, 1.0, 3.0, 2.0, 4.0, 90.0, f32::NAN]).expect("there are some");
        assert_eq!((s.marks, s.outside), ([1.0, 2.25, 3.5, 4.75, 5.0], vec![90.0]));
        let one = Spread::of(&[7.0]).expect("one is enough");
        assert_eq!((one.marks, one.outside.len()), ([7.0; 5], 0));
        assert_eq!(Spread::of(&[]), None);
        assert_eq!(Spread::of(&[f32::INFINITY]), None);
    }

    #[test]
    fn groups_that_change_are_looked_at_again() {
        let mut known = Known::default();
        let mut values: Vec<f32> = (0..300).map(|i| (i % 41) as f32).collect();
        for i in [0, 63, 64, 299] {
            for v in [500.0, f32::NAN, -0.0] {
                values[i] = v;
                known.update(&values);
                assert_eq!(known.spread, Spread::of(&values), "{v} at {i}");
            }
        }
        for less in [299, 128, 0] {
            values.truncate(less);
            known.update(&values);
            assert_eq!(known.spread, Spread::of(&values), "{less} values");
        }
    }

    /// Only some values are put in order, and the parts are those of the ordered list.
    #[test]
    fn parts_are_those_of_the_ordered_list() {
        for n in 1..200_usize {
            // The numbers come in another order, some of them twice.
            let v: Vec<f32> = (0..n).map(|i| (i * 7919 % 211 % 150) as f32).collect();
            let mut ordered = v.clone();
            ordered.sort_by(f32::total_cmp);
            let part = |p: f32| {
                let at = p * (n - 1) as f32;
                let (i, next) = (at as usize, (at as usize + 1).min(n - 1));
                ordered[i] + (ordered[next] - ordered[i]) * at.fract()
            };
            let s = Spread::of(&v).expect("there are some");
            assert_eq!(s.marks[1..4], [0.25, 0.5, 0.75].map(part), "{n} values");
            assert!(s.marks.is_sorted() && s.outside.is_sorted(), "{n} values: {s:?}");
        }
    }
}
