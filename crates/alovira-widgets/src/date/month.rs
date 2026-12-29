//! A month that stays on the page.

use std::ops::RangeInclusive;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{CalendarNames, Color, Response, Ui, Widget};

use super::calendar::{CELL, Calendar, Look, day_id};
use super::day::Date;
use super::{calendar_options, moved_by_keys};
use crate::util::{Text, changed};

/// A month on the page, in which one day is chosen and others can have marks. The week starts on
/// Monday.
///
/// The arrow keys change the day, and Page Up and Page Down the month.
///
/// ```
/// use alovira_core::{Color, Ui};
/// use alovira_widgets::{Date, MonthView};
///
/// fn garden(ui: &mut Ui, day: &mut Date, watered: &[Date]) {
///     let month = MonthView::new("Garden", day).today(Date::today(420));
///     let month = watered.iter().fold(month, |m, d| m.mark(*d, "Watered").tint(Color::BLUE));
///     ui.add(month);
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct MonthView<'a> {
    name: Text<'a>,
    date: &'a mut Date,
    calendar: Calendar,
    marks: Vec<Mark<'a>>,
}

#[derive(Clone, Debug)]
struct Mark<'a> {
    date: Date,
    name: Text<'a>,
    color: Option<Color>,
}

impl<'a> MonthView<'a> {
    /// A month with the chosen day in it. The name is for screen readers.
    pub fn new(name: impl Into<Text<'a>>, date: &'a mut Date) -> Self {
        Self { name: name.into(), date, calendar: Calendar::new(), marks: Vec::new() }
    }

    /// Puts a dot below a day. The pointer and screen readers tell its name. Of many marks on one
    /// day, only the first three have a dot.
    pub fn mark(mut self, date: Date, name: impl Into<Text<'a>>) -> Self {
        self.marks.push(Mark { date, name: name.into(), color: None });
        self
    }

    /// Color of the last mark, instead of [`Theme::accent`](alovira_core::Theme::accent).
    pub fn tint(mut self, color: Color) -> Self {
        if let Some(mark) = self.marks.last_mut() {
            mark.color = Some(color);
        }
        self
    }

    calendar_options!();

    /// How a day looks while `now` is chosen and the Tab key stops at `stop`.
    fn look(&self, d: Date, now: Date, stop: Date, accent: Color) -> Look {
        /// More of them do not fit below a number.
        const DOTS: usize = 3;
        let marks: Vec<_> = self.marks.iter().filter(|m| m.date == d).collect();
        let names: Vec<&str> = marks.iter().map(|m| &*m.name).filter(|n| !n.is_empty()).collect();
        Look {
            chosen: d == now,
            dots: marks.iter().take(DOTS).map(|m| m.color.unwrap_or(accent)).collect(),
            about: names.join(", "),
            stop: d == stop,
            ..Look::default()
        }
    }
}

impl Widget for MonthView<'_> {
    /// The response is `changed` when another day was chosen.
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("month", &*self.name));
        let pages = id.with("pages");
        let before = *self.date;
        // Where the user turned to another month, the keys go on from its first day.
        let stop_in = |page: Date, date: Date| {
            if date.first_of_month() == page { date } else { page }
        };
        // The page also follows when the program chose another day.
        let elsewhere = ui.ctx.try_get::<Date>(id).is_some_and(|d| d != before);
        let page = Calendar::page(ui, pages, before, elsewhere);
        let stop = stop_in(page, before);
        let has_focus = ui.ctx.focus() == Some(day_id(pages, stop));
        let moved = if has_focus { moved_by_keys(ui, stop) } else { stop };
        let by_keys = moved != stop;
        let now = if by_keys { self.calendar.fit(moved) } else { before };
        let turned = by_keys || elsewhere;
        let page = Calendar::page(ui, pages, now, turned);
        let stop = stop_in(page, now);
        if by_keys {
            ui.ctx.set_focus(Some(day_id(pages, stop)));
        }

        let accent = ui.ctx.theme.accent;
        let placed = ui.column(7.0 * CELL.x, |ui| {
            ui.spacing = 2.0;
            let look = |d| self.look(d, now, stop, accent);
            self.calendar.show(ui, pages, now, turned, look).0
        });
        let now = placed.inner.unwrap_or(now);
        if placed.inner.is_some() {
            ui.ctx.set_focus(Some(day_id(pages, now)));
        }
        ui.ctx.set(id, now);
        if now != before {
            *self.date = now;
            ui.ctx.request_repaint();
        }
        ui.describe(|| AccessNode::new(id, Role::Group, placed.rect, &*self.name));
        changed(Response::idle(id, placed.rect), now != before)
    }
}
