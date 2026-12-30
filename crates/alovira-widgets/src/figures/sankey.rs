//! What goes where, and how much of it.

use std::collections::HashMap;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, Rect, Response, Sense, Ui, Widget, rect, vec2};

use crate::chart::usual_color;
use crate::numbers::{digits, with_commas};
use crate::tooltip::tooltip;
use crate::util::{Text, medium, one_line, smoothstep, with};

/// What flows from one place to another, with bands as thick as the amounts: energy, money, or visitors.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::Sankey;
///
/// fn energy(ui: &mut Ui) {
///     let energy = Sankey::new("Energy")
///         .flow("Sun", "Battery", 40.0)
///         .flow("Grid", "House", 25.0)
///         .flow("Battery", "House", 30.0)
///         .flow("Battery", "Car", 10.0);
///     ui.add(energy.unit(" kWh"));
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Sankey<'a> {
    name: Text<'a>,
    /// The places, as they were named first.
    places: Vec<Text<'a>>,
    flows: Vec<(usize, usize, f32)>,
    unit: Text<'a>,
    height: f32,
}

/// Where everything lies, in an area of the size 1 by 1.
#[derive(Clone, Debug, PartialEq)]
struct Plan {
    /// Column, top and height of each place.
    places: Vec<(usize, f32, f32)>,
    columns: usize,
    /// Top at the start and at the end, and thickness of each flow.
    flows: Vec<[f32; 3]>,
}

impl<'a> Sankey<'a> {
    /// Without a flow yet. Screen readers say its name.
    pub fn new(name: impl Into<Text<'a>>) -> Self {
        let (places, flows) = (Vec::new(), Vec::new());
        Self { name: name.into(), places, flows, unit: "".into(), height: 260.0 }
    }

    fn place(&mut self, name: Text<'a>) -> usize {
        self.places.iter().position(|p| **p == *name).unwrap_or_else(|| {
            self.places.push(name);
            self.places.len() - 1
        })
    }

    /// Adds what flows from one place to another. Places with the same name are one. An amount that is not
    /// above zero is left out.
    pub fn flow(mut self, from: impl Into<Text<'a>>, to: impl Into<Text<'a>>, amount: f32) -> Self {
        if amount.is_finite() && amount > 0.0 {
            let ends = (self.place(from.into()), self.place(to.into()));
            self.flows.push((ends.0, ends.1, amount));
        }
        self
    }

    /// What follows the amounts.
    pub fn unit(mut self, unit: impl Into<Text<'a>>) -> Self {
        self.unit = unit.into();
        self
    }

    /// Height in points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(80.0);
        self
    }

    /// Which flows go back to a place that they come from, over others or at once.
    fn goes_back(&self) -> Vec<bool> {
        #[derive(Clone, Copy, PartialEq)]
        enum Seen {
            Not,
            OnTheWay,
            Done,
        }
        let mut back = vec![false; self.flows.len()];
        let mut seen = vec![Seen::Not; self.places.len()];
        for first in 0..self.places.len() {
            if seen[first] != Seen::Not {
                continue;
            }
            seen[first] = Seen::OnTheWay;
            // The way to a place, and which flow of each one on it comes next.
            let mut way = vec![(first, 0)];
            while let Some((place, next)) = way.last_mut() {
                let Some(i) = self.flows[*next..].iter().position(|f| f.0 == *place) else {
                    seen[*place] = Seen::Done;
                    way.pop();
                    continue;
                };
                let i = *next + i;
                *next = i + 1;
                let to = self.flows[i].1;
                match seen[to] {
                    Seen::Not => {
                        seen[to] = Seen::OnTheWay;
                        way.push((to, 0));
                    }
                    Seen::OnTheWay => back[i] = true,
                    Seen::Done => {}
                }
            }
        }
        back
    }

    /// The column of each place: behind all that it gets something from, but for what goes back.
    fn columns(&self) -> Vec<usize> {
        let mut columns = vec![0; self.places.len()];
        let back = self.goes_back();
        let on: Vec<_> = self.flows.iter().zip(back).filter(|(_, back)| !back).collect();
        let mut moved = true;
        while std::mem::take(&mut moved) {
            for ((from, to, _), _) in &on {
                if columns[*to] <= columns[*from] {
                    (columns[*to], moved) = (columns[*from] + 1, true);
                }
            }
        }
        columns
    }

    /// `gap` is the room between two places in a column.
    fn plan(&self, gap: f32) -> Plan {
        let places_of = self.columns();
        let columns = &places_of;
        let count = columns.iter().max().map_or(0, |c| c + 1);
        let mut sums = vec![[0f32; 2]; self.places.len()];
        for (from, to, amount) in &self.flows {
            sums[*from][0] += amount;
            sums[*to][1] += amount;
        }
        let sizes: Vec<f32> = sums.iter().map(|s| s[0].max(s[1])).collect();
        let of = |column: usize| (0..self.places.len()).filter(move |i| columns[*i] == column);
        // The column with the least room decides how thick everything is.
        let scales = (0..count).map(|c| {
            let (n, sum) = of(c).fold((0, 0.0), |(n, sum), i| (n + 1, sum + sizes[i]));
            (1.0 - gap * (n - 1) as f32).max(0.2) / sum
        });
        let scale = scales.fold(f32::INFINITY, f32::min);
        let scale = if scale.is_finite() { scale } else { 0.0 };
        let mut places = vec![(0, 0.0, 0.0); sizes.len()];
        for column in 0..count {
            // Beside those that it gets the most from, so that few bands cross.
            let mut order: Vec<(f32, usize)> = of(column)
                .map(|i| {
                    let into = self.flows.iter().filter(|f| f.1 == i && columns[f.0] < column);
                    let (sum, all) = into.fold((0.0, 0.0), |(sum, all), (from, _, amount)| {
                        let (_, top, height): (usize, f32, f32) = places[*from];
                        (sum + amount * (top + 0.5 * height), all + amount)
                    });
                    (if all > 0.0 { sum / all } else { 0.0 }, i)
                })
                .collect();
            order.sort_by(|a, b| a.0.total_cmp(&b.0));
            let taken: f32 = order.iter().map(|(_, i)| sizes[*i] * scale).sum();
            let gaps = gap * order.len().saturating_sub(1) as f32;
            let mut top = (0.5 * (1.0 - taken - gaps)).max(0.0);
            for (_, i) in order {
                places[i] = (column, top, sizes[i] * scale);
                top += sizes[i] * scale + gap;
            }
        }
        // Each end has its flows in the order in which the other ends lie.
        let mut flows = vec![[0f32; 3]; self.flows.len()];
        for end in 0..2 {
            let ends = |i: usize| {
                let (from, to, _) = self.flows[i];
                if end == 0 { (from, to) } else { (to, from) }
            };
            let mut order: Vec<usize> = (0..flows.len()).collect();
            order.sort_by(|a, b| places[ends(*a).1].1.total_cmp(&places[ends(*b).1].1));
            let mut used: HashMap<usize, f32> = HashMap::new();
            for i in order {
                let (here, thick) = (ends(i).0, self.flows[i].2 * scale);
                let used = used.entry(here).or_default();
                flows[i][end] = places[here].1 + *used;
                flows[i][2] = thick;
                *used += thick;
            }
        }
        Plan { places, columns: count, flows }
    }
}

/// How far down a band is after a part of its way.
fn down(from: f32, to: f32, part: f32) -> f32 {
    from + (to - from) * smoothstep(0.0, 1.0, part)
}

impl Widget for Sankey<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        const PLACE: f32 = 12.0;
        const GAP: f32 = 14.0;
        let id = ui.name(("sankey", &*self.name));
        let size = vec2(ui.available_width().max(1.0), self.height);
        let r = ui.allocate_response(id, size, Sense::Hover);
        let area = r.rect;
        let plan = self.plan(GAP / self.height);
        let dark = ui.surface.darkness > 0.5;
        let across = (area.width() - PLACE) / plan.columns.saturating_sub(1).max(1) as f32;
        let left = |column: usize| area.min.x + across * column as f32;
        let y = |part: f32| area.min.y + part * area.height();
        let ppp = ui.ctx.pixels_per_point();
        // One that is a pixel wide has a smooth edge. Very many of them get wider, to stay fast.
        const MOST_STRIPS: f32 = 12_000.0;
        let strips = plan.flows.len() as f32 * across * ppp;
        let strip = (strips / MOST_STRIPS).ceil().max(1.0) / ppp;
        let pointer = r.pointer.filter(|_| r.hovered);
        let mut under = None;
        for (i, ((from, to, _), [a, b, thick])) in self.flows.iter().zip(&plan.flows).enumerate() {
            let start = left(plan.places[*from].0) + PLACE;
            let end = left(plan.places[*to].0);
            // Those that go back or stay are not drawn, but the places show how much it is.
            if end <= start {
                continue;
            }
            let part = |x: f32| ((x - start) / (end - start)).clamp(0.0, 1.0);
            if let Some(p) = pointer.filter(|p| (start..end).contains(&p.x)) {
                let top = y(down(*a, *b, part(p.x)));
                if (top..top + thick * area.height()).contains(&p.y) {
                    under = Some(i);
                }
            }
        }
        for (i, ((from, to, _), [a, b, thick])) in self.flows.iter().zip(&plan.flows).enumerate() {
            let start = left(plan.places[*from].0) + PLACE;
            let end = left(plan.places[*to].0);
            if end <= start {
                continue;
            }
            let colors = [usual_color(*from, dark), usual_color(*to, dark)];
            let shade = if under == Some(i) { 0.55 } else { 0.3 };
            let seen = ui.clip();
            let mut x = ((start * ppp).round() / ppp).max(seen.min.x - strip);
            let tall = (thick * area.height()).max(1.0 / ppp);
            let mut painter = ui.painter();
            while x < end.min(seen.max.x) {
                let wide = strip.min(end - x);
                let part = ((x + 0.5 * wide - start) / (end - start)).clamp(0.0, 1.0);
                let color = Color::lerp(colors[0], colors[1], part).fade(shade);
                painter.fill(rect(x, y(down(*a, *b, part)), wide, tall), 0.0, color);
                x += strip;
            }
        }
        let (ink, quiet) = (ui.surface.text(), ui.surface.secondary());
        let say = |amount: f32| {
            let decimals = usize::from((amount - amount.round()).abs() > 0.05);
            format!("{}{}", with_commas(&digits(f64::from(amount), decimals)), self.unit)
        };
        let sum = |i: usize| {
            let out: f32 = self.flows.iter().filter(|f| f.0 == i).map(|f| f.2).sum();
            let into: f32 = self.flows.iter().filter(|f| f.1 == i).map(|f| f.2).sum();
            out.max(into)
        };
        for (i, (column, top, height)) in plan.places.iter().enumerate() {
            let bar = rect(left(*column), y(*top), PLACE, (height * area.height()).max(1.0));
            let corners = Corners::Round(3f32.min(0.5 * bar.height()));
            ui.painter().fill(bar, corners, usual_color(i, dark));
            // The names of the last column are at its left, where there is room.
            let last = column + 1 == plan.columns && plan.columns > 1;
            let room = (across - PLACE - 16.0).max(20.0);
            let name = one_line(ui, &self.places[i], &medium(12.5), room);
            let amount = one_line(ui, &say(sum(i)), &medium(11.0), room);
            let x = |width: f32| if last { bar.min.x - 7.0 - width } else { bar.max.x + 7.0 };
            let both = name.size.y + amount.size.y;
            let tall = bar.height() >= both;
            let from = bar.center().y - 0.5 * if tall { both } else { name.size.y };
            let mut painter = ui.painter();
            painter.text(vec2(x(name.size.x), from), &name, ink);
            if tall {
                painter.text(vec2(x(amount.size.x), from + name.size.y), &amount, quiet);
            }
        }
        if let Some((i, p)) = under.zip(pointer) {
            let (from, to, amount) = self.flows[i];
            let said = format!("{} → {}: {}", &*self.places[from], &*self.places[to], say(amount));
            let place = Rect::from_center_size(p, vec2(2.0, 24.0));
            let at = with(r, |r| (r.id, r.rect) = (id.with(i), place));
            tooltip(ui, &at, &said);
        }
        ui.describe(|| {
            let said = self.flows.iter().map(|(from, to, amount)| {
                format!("{} → {} {}", &*self.places[*from], &*self.places[*to], say(*amount))
            });
            let said = said.collect::<Vec<_>>().join(", ");
            AccessNode::new(id, Role::Image, r.rect, &*self.name).value(said)
        });
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_lie_behind_what_they_get() {
        let s = Sankey::new("").flow("a", "b", 4.0).flow("b", "c", 1.0).flow("a", "c", 2.0);
        let s = s.flow("a", "d", -1.0).flow("a", "e", f32::NAN);
        assert_eq!((s.places.len(), s.columns()), (3, vec![0, 1, 2]));
        let plan = s.plan(0.0);
        assert_eq!(plan.columns, 3);
        // The first column is full, and everything has the same scale.
        assert!((plan.places[0].2 - 1.0).abs() < 1e-5);
        assert!((plan.flows[0][2] - 4.0 / 6.0).abs() < 1e-5);
        // Both bands leave the first place one below the other.
        let tops = [plan.flows[0][0], plan.flows[2][0]];
        assert!((tops[0] - tops[1]).abs() > 0.3, "{tops:?}");
    }

    #[test]
    fn only_what_goes_back_is_left_out() {
        let s = Sankey::new("").flow("a", "b", 4.0).flow("b", "a", 1.0).flow("b", "c", 3.0);
        assert_eq!(s.columns(), [0, 1, 2]);
        let s = s.flow("c", "b", 1.0).flow("d", "a", 1.0).flow("c", "c", 1.0);
        assert_eq!(s.columns(), [1, 2, 3, 0]);
    }

    #[test]
    fn circles_and_nothing_do_no_harm() {
        let circle = Sankey::new("").flow("a", "b", 1.0).flow("b", "a", 1.0).flow("a", "a", 3.0);
        let plan = circle.plan(0.1);
        assert!(plan.places.iter().all(|(c, top, h)| *c < 2 && top.is_finite() && h.is_finite()));
        assert_eq!(Sankey::new("").plan(0.1).columns, 0);
    }
}
