//! Choosing a whole week or a quarter of a year.

use std::ops::RangeInclusive;

use alovira_core::{CalendarNames, Icon, Id, Response, Ui, Widget, vec2};

use super::calendar::{Calendar, Look};
use super::day::Date;
use super::{Page, moved_by_keys, takes_enter, turn_id};
use crate::button::Button;
use crate::popup::close_shown;
use crate::util::{Text, changed, semibold};
use crate::window::corner_button;

/// The Monday of the week with a day.
fn monday(d: Date) -> Date {
    d.add_days(-i64::from(d.weekday()))
}

/// A button with a week that opens a calendar, in which whole weeks are chosen.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Date, WeekPicker};
///
/// fn plan(ui: &mut Ui, week: &mut Date) {
///     if ui.add(WeekPicker::new("Week", week)).changed {
///         // Now it is the Monday of the week that was chosen.
///         println!("{} is in week {}", week, week.week().1);
///     }
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct WeekPicker<'a> {
    name: Text<'a>,
    date: &'a mut Date,
    calendar: Calendar,
}

impl<'a> WeekPicker<'a> {
    /// A choice of the week with this day.
    pub fn new(name: impl Into<Text<'a>>, date: &'a mut Date) -> Self {
        Self { name: name.into(), date, calendar: Calendar::new() }
    }

    /// Days that can be clicked. A week counts when any of its days is one of them.
    pub fn range(mut self, range: RangeInclusive<Date>) -> Self {
        self.calendar.range = range;
        self
    }

    /// Marks a day as today.
    pub fn today(mut self, today: Date) -> Self {
        self.calendar.today = Some(today);
        self
    }

    /// Shows it in another language.
    pub fn names(mut self, names: CalendarNames) -> Self {
        self.calendar.names = Some(names);
        self
    }

    fn pick(&self, ui: &mut Ui, id: Id, first: Date) -> Option<Date> {
        let moved = moved_by_keys(ui, first);
        // One day on is still in the same week, but the key means the next one.
        let moved = if moved > first { moved.max(first.add_days(7)) } else { moved };
        let now = if moved == first { first } else { monday(self.calendar.fit(moved)) };
        if takes_enter(ui, id) {
            close_shown(ui);
        }
        let last = now.add_days(6);
        let look = |d: Date| {
            let within = d >= now && d <= last;
            Look {
                chosen: d == now || d == last,
                joined: [within && d > now, within && d < last],
                ..Look::default()
            }
        };
        let clicked = self.calendar.show(ui, id, now, now != first, look).0;
        if clicked.is_some() {
            close_shown(ui);
        }
        clicked.map(monday).or((now != first).then_some(now))
    }
}

impl Widget for WeekPicker<'_> {
    /// The response is `changed` when another week was chosen.
    fn show(self, ui: &mut Ui) -> Response {
        let before = monday(*self.date);
        let names = self.calendar.names(ui);
        let (year, week) = before.week();
        let word = ui.ctx.theme.words.week.replace("{}", &week.to_string());
        let label = format!("{word}, {}", year + names.year_offset);
        let id = ui.name(("week", &*self.name));
        let button = self.calendar.button(&self.name, label);
        let (r, picked) = button.show_with_button(ui, |ui| self.pick(ui, id, before));
        let picked = picked.flatten().filter(|d| *d != before);
        if let Some(d) = picked {
            *self.date = d;
            ui.ctx.request_repaint();
        }
        changed(r, picked.is_some())
    }
}

/// A button with a quarter of a year that opens the four of a year.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Date, QuarterPicker};
///
/// fn report(ui: &mut Ui, start: &mut Date) {
///     // After a choice it is the first day of the quarter.
///     ui.add(QuarterPicker::new("Report", start));
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct QuarterPicker<'a> {
    name: Text<'a>,
    date: &'a mut Date,
    calendar: Calendar,
}

/// The first day of a quarter.
fn first_day(year: i32, quarter: u8) -> Option<Date> {
    Date::new(year, (quarter - 1) * 3 + 1, 1)
}

impl<'a> QuarterPicker<'a> {
    /// A choice of the quarter with this day.
    pub fn new(name: impl Into<Text<'a>>, date: &'a mut Date) -> Self {
        Self { name: name.into(), date, calendar: Calendar::new() }
    }

    /// Days that count. A quarter can be chosen when any of its days is one of them.
    pub fn range(mut self, range: RangeInclusive<Date>) -> Self {
        self.calendar.range = range;
        self
    }

    /// Shows it in another language.
    pub fn names(mut self, names: CalendarNames) -> Self {
        self.calendar.names = Some(names);
        self
    }

    fn label(&self, ui: &Ui, d: Date) -> String {
        let word = ui.ctx.theme.words.quarter.replace("{}", &d.quarter().to_string());
        format!("{word} {}", d.year + self.calendar.names(ui).year_offset)
    }

    fn pick(&self, ui: &mut Ui, id: Id, now: Date) -> Option<Date> {
        let mut page = Calendar::page(ui, id, now, false);
        let names = self.calendar.names(ui);
        let head = ui.allocate(vec2(ui.available_width(), 38.0));
        let title = (page.year + names.year_offset).to_string();
        let title = ui.layout_text(&title, &semibold(15.0), None);
        let ink = ui.surface.text();
        ui.painter().text_centered(head, &title, ink, 1.0);
        let words = [(ui.ctx.theme.words.previous, -12), (ui.ctx.theme.words.next, 12)];
        let sides =
            [(head.min.x + 20.0, Icon::ChevronLeft), (head.max.x - 20.0, Icon::ChevronRight)];
        for ((x, icon), (name, step)) in sides.into_iter().zip(words) {
            let at = vec2(x, head.center().y);
            if corner_button(ui, turn_id(id, step), at, icon, name).clicked {
                page = page.add_months(step);
                ui.ctx.request_repaint();
            }
        }
        let (mut chosen, seen) = (None, ui.ctx.frame());
        ui.ctx.set(id, Page { month: page, seen });
        ui.grid(2, 8.0, |ui, column| {
            for quarter in [1 + column as u8, 3 + column as u8] {
                let Some(first) = first_day(page.year, quarter) else { continue };
                let last = first.add_months(3).add_days(-1);
                let allowed =
                    last >= *self.calendar.range.start() && first <= *self.calendar.range.end();
                let on = first.year == now.year && quarter == now.quarter();
                let months = &names.short_months[usize::from(first.month) - 1..][..3];
                let label = ui.ctx.theme.words.quarter.replace("{}", &quarter.to_string());
                let width = ui.available_width();
                let button = Button::new(label).width(width).selected(on);
                if ui.enabled(allowed, |ui| ui.add(button)).clicked {
                    chosen = Some(first);
                }
                let (style, soft) = (ui.ctx.theme.caption(), ui.surface.secondary());
                ui.text(&format!("{} – {}", months[0], months[2]), &style, soft);
                if quarter < 3 {
                    // The months belong to the button above them, not to the one below.
                    ui.space(6.0);
                }
            }
        });
        if chosen.is_some() {
            close_shown(ui);
        }
        chosen
    }
}

impl Widget for QuarterPicker<'_> {
    /// The response is `changed` when another quarter was chosen.
    fn show(self, ui: &mut Ui) -> Response {
        let before = *self.date;
        let label = self.label(ui, before);
        let id = ui.name(("quarter", &*self.name));
        let button = self.calendar.button(&self.name, label);
        let (r, picked) = button.show_with_button(ui, |ui| self.pick(ui, id, before));
        let same = |d: &Date| (d.year, d.quarter()) == (before.year, before.quarter());
        let picked = picked.flatten().filter(|d| !same(d));
        if let Some(d) = picked {
            *self.date = d;
            ui.ctx.request_repaint();
        }
        changed(r, picked.is_some())
    }
}
