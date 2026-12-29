//! What is left after each step.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Motion, Rect, Response, Sense, Ui, Widget, rect, vec2};

use super::percent;
use crate::util::{Text, medium, one_line, semibold};

/// How many are left after each step, such as from a visit to an order.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::Funnel;
///
/// fn sales(ui: &mut Ui) {
///     let sales = Funnel::new("Sales").step("Looked", 1840).step("Asked", 420);
///     ui.add(sales.step("Bought", 96));
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Funnel<'a> {
    name: Text<'a>,
    steps: Vec<(Text<'a>, u64)>,
    tint: Option<Color>,
}

impl<'a> Funnel<'a> {
    /// Without a step yet.
    pub fn new(name: impl Into<Text<'a>>) -> Self {
        Self { name: name.into(), steps: Vec::new(), tint: None }
    }

    /// Adds a step, and how many reached it.
    pub fn step(mut self, name: impl Into<Text<'a>>, count: u64) -> Self {
        self.steps.push((name.into(), count));
        self
    }

    /// Color of the bars, instead of [`Theme::accent`](alovira_core::Theme::accent).
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }
}

impl Widget for Funnel<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        const ROW: f32 = 34.0;
        const GAP: f32 = 4.0;
        let id = ui.name(("funnel", &*self.name));
        let height = ((ROW + GAP) * self.steps.len() as f32 - GAP).max(0.0);
        let r = ui.allocate_response(id, vec2(ui.available_width(), height), Sense::Hover);
        // Names and numbers have their own columns, so that they never lie on a bar.
        let side = (0.28 * r.rect.width()).min(150.0);
        let bars = r.rect.width() - 2.0 * side;
        let most = self.steps.iter().map(|s| s.1).max().unwrap_or(0).max(1) as f32;
        let first = self.steps.first().map_or(1, |s| s.1).max(1) as f32;
        let tint = self.tint.unwrap_or(ui.ctx.theme.accent);
        let (ink, quiet) = (ui.surface.text(), ui.surface.secondary());
        for (i, (name, count)) in self.steps.iter().enumerate() {
            let row =
                rect(r.rect.min.x, r.rect.min.y + (ROW + GAP) * i as f32, r.rect.width(), ROW);
            let part = ui.ctx.animate(id.with(i), *count as f32 / most, Motion::new(0.5, 1.0));
            let bar = Rect::from_center_size(row.center(), vec2((bars * part).max(3.0), ROW));
            let name = one_line(ui, name, &medium(13.0), side - 10.0);
            let count = one_line(ui, &count.to_string(), &semibold(13.0), 0.5 * side);
            let share = percent(self.steps[i].1 as f32 / first);
            let share = one_line(ui, &share, &medium(12.0), 0.5 * side);
            let corners = ui.ctx.theme.corners(7.0, bar.size());
            let c = row.center().y;
            let right = r.rect.max.x;
            let mut painter = ui.painter();
            painter.fill(bar, corners, tint.fade(1.0 - 0.6 * i as f32 / self.steps.len() as f32));
            painter.text(vec2(row.min.x, c - 0.5 * name.size.y), &name, ink);
            let at = vec2(right - 46.0 - count.size.x, c - 0.5 * count.size.y);
            painter.text(at, &count, ink);
            painter.text(vec2(right - share.size.x, c - 0.5 * share.size.y), &share, quiet);
        }
        ui.describe(|| {
            let said: Vec<_> = self.steps.iter().map(|(n, c)| format!("{n} {c}")).collect();
            AccessNode::new(id, Role::Image, r.rect, &*self.name).value(said.join(", "))
        });
        r
    }
}
