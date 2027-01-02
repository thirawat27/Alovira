//! Tasks along the days.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, Id, Rect, Sense, Ui, Vec2, rect, vec2};

use crate::chart::usual_color;
use crate::date::{Date, say};
use crate::scroll::Scroll;
use crate::tooltip::tooltip;
use crate::util::{LEAST_TARGET, Text, fade, is_idle_unseen, medium, offer_hand, one_line, widest};

/// When the tasks of a plan begin and end, and how far they are.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Date, Gantt};
///
/// fn plan(ui: &mut Ui, today: Date) {
///     let plan = Gantt::new("Boat house").today(today);
///     let plan = plan.task("Roof", today.add_days(-6), today.add_days(3)).progress(0.6);
///     if let Some(task) = plan.task("Paint", today.add_days(4), today.add_days(9)).show(ui) {
///         println!("{task} was clicked");
///     }
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `show`"]
pub struct Gantt<'a> {
    name: Text<'a>,
    tasks: Vec<Task<'a>>,
    today: Option<Date>,
    day: f32,
}

#[derive(Clone, Debug)]
struct Task<'a> {
    name: Text<'a>,
    /// Both days belong to it.
    days: (Date, Date),
    progress: f32,
    tint: Option<Color>,
}

const HEAD: f32 = 30.0;
const ROW: f32 = 34.0;
/// Between the names and the plan.
const BESIDE: f32 = 12.0;
/// Days shown at most, which is a little more than ten years.
const MOST: i64 = 3700;

impl<'a> Gantt<'a> {
    /// A plan without tasks yet.
    pub fn new(name: impl Into<Text<'a>>) -> Self {
        Self { name: name.into(), tasks: Vec::new(), today: None, day: 20.0 }
    }

    /// Adds a task with its first and its last day. A plan has room for about ten years, and only names the
    /// tasks that begin later.
    pub fn task(mut self, name: impl Into<Text<'a>>, first: Date, last: Date) -> Self {
        let days = (first.min(last), first.max(last));
        self.tasks.push(Task { name: name.into(), days, progress: 0.0, tint: None });
        self
    }

    /// How much of the last task is done, from 0 to 1.
    pub fn progress(mut self, progress: f32) -> Self {
        if let Some(task) = self.tasks.last_mut() {
            task.progress = if progress.is_finite() { progress.clamp(0.0, 1.0) } else { 0.0 };
        }
        self
    }

    /// Color of the last task.
    pub fn tint(mut self, color: Color) -> Self {
        if let Some(task) = self.tasks.last_mut() {
            task.tint = Some(color);
        }
        self
    }

    /// Marks this day.
    pub fn today(mut self, today: Date) -> Self {
        self.today = Some(today);
        self
    }

    /// Width of a day in points.
    pub fn day_width(mut self, width: f32) -> Self {
        self.day = width.clamp(1.0, 200.0);
        self
    }

    /// The first day that is shown, and how many there are.
    fn span(&self) -> (Date, i64) {
        /// Free days before the first task and after the last one.
        const FREE: i64 = 2;
        let first = self.tasks.iter().map(|t| t.days.0).min();
        let last = self.tasks.iter().map(|t| t.days.1).max();
        let (Some(first), Some(last)) = (first, last) else { return (Date::from_days(0), 0) };
        let first = first.add_days(-FREE);
        (first, (last.days() - first.days() + 1 + FREE).min(MOST))
    }

    /// Shows the plan. Returns the index of the task that was clicked.
    pub fn show(self, ui: &mut Ui) -> Option<usize> {
        let id = ui.name(("gantt", &*self.name));
        let height = HEAD + ROW * self.tasks.len() as f32;
        let all = ui.allocate(vec2(ui.available_width(), height));
        ui.describe(|| AccessNode::new(id, Role::Group, all, &*self.name));
        // Long names get more room, as far as the plan can spare it.
        let style = medium(13.0);
        let widest = widest(ui, self.tasks.iter().map(|t| &*t.name), &style) + BESIDE;
        let names = (0.3 * all.width()).min(150.0).max(widest.min(0.4 * all.width()));
        let (ink, seen) = (ui.surface.text(), ui.clip());
        for (i, task) in self.tasks.iter().enumerate() {
            let top = all.min.y + HEAD + ROW * i as f32;
            if top > seen.max.y || top + ROW < seen.min.y {
                continue;
            }
            let name = one_line(ui, &task.name, &style, names - BESIDE);
            let y = top + 0.5 * (ROW - name.size.y);
            ui.painter().text(vec2(all.min.x, y), &name, ink);
        }
        let (first, days) = self.span();
        let view = Rect::from_min_max(vec2(all.min.x + names, all.min.y), all.max);
        // A short plan fills the width.
        let day = self.day.max(view.width() / days.max(1) as f32);
        let mut clicked = None;
        ui.at(id.with("days"), view, |ui| {
            Scroll::horizontal().id("gantt").height(height).show(ui, |ui| {
                let table = ui.allocate(vec2(day * days as f32, height));
                self.draw_days(ui, table, (first, days, day));
                for (i, task) in self.tasks.iter().enumerate() {
                    let x = |d: Date| table.min.x + day * (d.days() - first.days()) as f32;
                    let top = table.min.y + HEAD + ROW * i as f32 + 6.0;
                    let (left, right) = (x(task.days.0), x(task.days.1) + day);
                    if left >= table.max.x {
                        continue;
                    }
                    let bar = rect(left, top, right - left, ROW - 12.0);
                    if self.show_task(ui, id.with(i), bar.intersect(table), i) {
                        clicked = Some(i);
                    }
                }
            });
        });
        clicked
    }

    /// Draws a line and a name for each week, and the mark for today.
    fn draw_days(&self, ui: &mut Ui, table: Rect, (first, days, day): (Date, i64, f32)) {
        /// Least room for the name of a week.
        const NAME: f32 = 52.0;
        let (line, quiet) = (ui.surface.separator(), ui.surface.secondary());
        let (names, clip) = (ui.ctx.theme.words.calendar, ui.clip());
        let every = (NAME / (7.0 * day)).ceil().max(1.0) as i64;
        for i in 0..days {
            let date = first.add_days(i);
            let x = table.min.x + day * i as f32;
            let week = date.days().div_euclid(7);
            if date.weekday() != 0 || week % every != 0 || x + NAME < clip.min.x || x > clip.max.x {
                continue;
            }
            let month = names.short_months[usize::from(date.month()) - 1];
            let text = ui.layout_text(&format!("{} {month}", date.day()), &medium(11.0), None);
            let mut painter = ui.painter();
            painter.fill(rect(x, table.min.y, 1.0, table.height()), Corners::Sharp, line);
            painter.text(vec2(x + 5.0, table.min.y + 6.0), &text, quiet);
        }
        let past = self.today.map(|t| t.days() - first.days()).filter(|d| (0..days).contains(d));
        if let Some(past) = past {
            let x = table.min.x + day * (past as f32 + 0.5);
            let accent = ui.ctx.theme.accent;
            let mark = rect(x - 1.0, table.min.y + HEAD - 6.0, 2.0, table.height() - HEAD + 6.0);
            ui.painter().fill(mark, Corners::Capsule, accent);
        }
    }

    /// Returns whether it was clicked.
    fn show_task(&self, ui: &mut Ui, id: Id, bar: Rect, i: usize) -> bool {
        let task = &self.tasks[i];
        // A single day may be too narrow to hit.
        let reach = Rect::from_center_size(bar.center(), bar.size().max(Vec2::splat(LEAST_TARGET)));
        let mut r = ui.interact(id, reach, Sense::Click);
        r.rect = bar;
        ui.focusable(&r);
        if is_idle_unseen(ui, &r) {
            return r.clicked;
        }
        offer_hand(ui, &r);
        let hover = fade(ui.ctx, id.with("hover"), r.hovered);
        let color = task.tint.unwrap_or(usual_color(i, ui.surface.darkness > 0.5));
        let corners = ui.ctx.theme.corners(8.0, bar.size());
        let done = rect(bar.min.x, bar.min.y, bar.width() * task.progress, bar.height());
        let mut painter = ui.painter();
        painter.fill(bar, corners, color.alpha(0.35 + 0.12 * hover));
        painter.clipped(done).fill(bar, corners, color);
        ui.focus_ring(id, bar, corners);
        let names = ui.ctx.theme.words.calendar;
        let [from, to] = [task.days.0, task.days.1].map(|d| say(&names, d, &names.short_months));
        let days = format!("{from} \u{2013} {to}, {:.0}%", 100.0 * task.progress);
        tooltip(ui, &r, &format!("{}: {days}", task.name));
        ui.describe(|| AccessNode::new(id, Role::Button, reach, &*task.name).value(days));
        r.clicked
    }
}
