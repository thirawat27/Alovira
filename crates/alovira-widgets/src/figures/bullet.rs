//! A number beside the one it should be.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, Motion, Response, Sense, Ui, Widget, rect, vec2};

use crate::numbers::{digits, with_commas};
use crate::util::{Text, medium, one_line, semibold};

/// A bar for a number, with a mark where it should be: sales beside their goal, or a load beside its limit.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::Bullet;
///
/// fn goals(ui: &mut Ui) {
///     ui.add(Bullet::new("Sales", 270.0, 250.0).bands(&[150.0, 225.0]).unit(" k"));
///     ui.add(Bullet::new("Complaints", 8.0, 12.0).less_is_better());
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Bullet<'a> {
    name: Text<'a>,
    value: f32,
    goal: f32,
    most: Option<f32>,
    bands: &'a [f32],
    unit: Text<'a>,
    less_is_better: bool,
    tint: Option<Color>,
}

impl<'a> Bullet<'a> {
    /// A name, the number, and what it should be.
    pub fn new(name: impl Into<Text<'a>>, value: f32, goal: f32) -> Self {
        Self {
            name: name.into(),
            value,
            goal,
            most: None,
            bands: &[],
            unit: "".into(),
            less_is_better: false,
            tint: None,
        }
    }

    /// Where the bar ends. Otherwise there is some room behind the largest number.
    pub fn most(mut self, most: f32) -> Self {
        self.most = Some(most).filter(|m| m.is_finite() && *m > 0.0);
        self
    }

    /// Where shades behind the bar end, from the smallest on, such as for poor and fair.
    pub fn bands(mut self, ends: &'a [f32]) -> Self {
        self.bands = ends;
        self
    }

    /// What follows the number.
    pub fn unit(mut self, unit: impl Into<Text<'a>>) -> Self {
        self.unit = unit.into();
        self
    }

    /// The goal is a limit, and a number below it is good.
    pub fn less_is_better(mut self) -> Self {
        self.less_is_better = true;
        self
    }

    /// Color of the bar while the goal is reached, instead of
    /// [`Theme::accent`](alovira_core::Theme::accent).
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }

    fn is_good(&self) -> bool {
        if self.less_is_better { self.value <= self.goal } else { self.value >= self.goal }
    }

    /// The number at the right end.
    fn end(&self) -> f32 {
        let all = [self.value, self.goal].into_iter().chain(self.bands.iter().copied());
        let largest = all.filter(|v| v.is_finite()).fold(0.0, f32::max);
        self.most.unwrap_or(1.15 * largest).max(f32::MIN_POSITIVE)
    }
}

impl Widget for Bullet<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        const BAR: f32 = 22.0;
        const WORDS: f32 = 20.0;
        let id = ui.name(("bullet", &*self.name));
        let size = vec2(ui.available_width().max(1.0), WORDS + BAR + 4.0);
        let r = ui.allocate_response(id, size, Sense::Hover);
        let (ink, quiet, fill) = (ui.surface.text(), ui.surface.secondary(), ui.surface.fill());
        let say = |v: f32| {
            let decimals = usize::from((v - v.round()).abs() > 0.05);
            format!("{}{}", with_commas(&digits(f64::from(v), decimals)), self.unit)
        };
        let goal = one_line(ui, &format!("/ {}", say(self.goal)), &medium(12.5), 0.3 * size.x);
        let value = one_line(ui, &say(self.value), &semibold(13.5), 0.3 * size.x);
        let taken = goal.size.x + value.size.x + 5.0;
        let name = one_line(ui, &self.name, &medium(13.0), size.x - taken - 10.0);
        let track = rect(r.rect.min.x, r.rect.min.y + WORDS, size.x, BAR);
        let end = self.end();
        let part = |v: f32| if v.is_finite() { (v / end).clamp(0.0, 1.0) } else { 0.0 };
        let shown = ui.ctx.animate(id.with("value"), part(self.value), Motion::new(0.5, 1.0));
        let good = self.tint.unwrap_or(ui.ctx.theme.accent);
        // Red only says something where the other colors do not.
        let color = if self.is_good() { good } else { ui.ctx.theme.danger };
        let corners = ui.ctx.theme.corners(7.0, track.size());
        let mut painter = ui.painter();
        painter.text(r.rect.min, &name, ink);
        let left = r.rect.max.x - taken;
        painter.text(vec2(left, r.rect.min.y), &value, ink);
        painter.text(vec2(r.rect.max.x - goal.size.x, r.rect.min.y + 1.0), &goal, quiet);
        let mut inside = painter.inside(alovira_core::Outline::new(track, corners));
        inside.fill(track, 0.0, fill);
        for band in self.bands {
            // One lies on the other, so the first is the darkest.
            inside.fill(
                rect(track.min.x, track.min.y, track.width() * part(*band), BAR),
                0.0,
                fill,
            );
        }
        let mut painter = ui.painter();
        let bar = rect(track.min.x, track.center().y - 4.0, track.width() * shown, 8.0);
        painter.fill(bar, Corners::Capsule, color);
        let x = (track.min.x + track.width() * part(self.goal)).min(track.max.x - 2.0);
        painter.fill(rect(x - 1.0, track.min.y + 2.0, 3.0, BAR - 4.0), Corners::Round(1.5), ink);
        ui.describe(|| {
            let said = format!("{} / {}", say(self.value), say(self.goal));
            AccessNode::new(id, Role::Meter, r.rect, &*self.name).value(said)
        });
        r
    }
}
