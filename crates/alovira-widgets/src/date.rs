//! Dates and a calendar to pick them.

mod calendar;
mod day;
mod month;
mod period;
mod range;

use std::ops::RangeInclusive;

use alovira_core::input::Key;
use alovira_core::{CalendarNames, Id, Response, Ui, Widget};

use self::calendar::{Calendar, Look};
pub use self::day::Date;
pub(crate) use self::day::say;
pub use self::month::MonthView;
pub use self::period::{QuarterPicker, WeekPicker};
pub use self::range::DateRangePicker;
use crate::popup::close_shown;
use crate::util::{Text, changed};

/// A button with a date that opens a calendar. The week starts on Monday.
///
/// The arrow keys change the day while it is open, and Page Up and Page Down the month.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{CalendarNames, Date, DatePicker};
///
/// fn due(ui: &mut Ui, date: &mut Date) {
///     let today = Date::today(420);
///     DatePicker::new("Due", date)
///         .range(today..=Date::MAX)
///         .today(today)
///         .names(CalendarNames::THAI)
///         .show(ui);
/// }
/// ```
#[derive(Debug)]
#[must_use = "a date picker only appears with `show`"]
pub struct DatePicker<'a> {
    name: Text<'a>,
    date: &'a mut Date,
    calendar: Calendar,
}

/// The day that the arrow and page keys lead to.
fn moved_by_keys(ui: &mut Ui, mut date: Date) -> Date {
    if !ui.is_enabled() {
        return date;
    }
    let keys = [
        (Key::Left, -1, 0),
        (Key::Right, 1, 0),
        (Key::Up, -7, 0),
        (Key::Down, 7, 0),
        (Key::PageUp, 0, -1),
        (Key::PageDown, 0, 1),
    ];
    for (key, days, months) in keys {
        while ui.ctx.input.take_key(key) {
            date = date.add_days(days).add_months(months);
        }
    }
    date
}

/// Whether Enter picks a day, and does not turn the page.
fn takes_enter(ui: &mut Ui, id: Id) -> bool {
    let turns = [-1, 1].iter().any(|step| ui.ctx.shows_focus(turn_id(id, *step)));
    ui.is_enabled() && !turns && ui.ctx.input.take_key(Key::Enter)
}

/// The button that turns the page by a number of months.
fn turn_id(id: Id, step: i32) -> Id {
    id.with(step)
}

/// The month that is shown, by its first day.
#[derive(Clone, Copy)]
struct Page {
    month: Date,
    seen: u64,
}

/// What everything with a calendar lets the program choose about it.
macro_rules! calendar_options {
    () => {
        /// Days that can be picked.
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

        /// Starts the week on Sunday.
        pub fn from_sunday(mut self) -> Self {
            self.calendar.from_sunday = true;
            self
        }
    };
}
use calendar_options;

impl<'a> DatePicker<'a> {
    /// A picker for a date. The name is for screen readers.
    pub fn new(name: impl Into<Text<'a>>, date: &'a mut Date) -> Self {
        Self { name: name.into(), date, calendar: Calendar::new() }
    }

    calendar_options!();

    /// Makes the button at least this wide, with the date at its start.
    pub fn width(mut self, width: f32) -> Self {
        self.calendar.width = width;
        self
    }

    /// Shows the button. The response tells whether another day was picked.
    pub fn show(self, ui: &mut Ui) -> Response {
        let before = *self.date;
        let names = self.calendar.names(ui);
        let label = say(&names, before, &names.short_months);
        let button = self.calendar.button(&self.name, label);
        let id = ui.name(("date", &*self.name));
        let (r, picked) = button.show_with_button(ui, |ui| self.pick(ui, id, before));
        if let Some(d) = picked.flatten() {
            *self.date = d;
            ui.ctx.request_repaint();
        }
        changed(r, *self.date != before)
    }

    fn pick(&self, ui: &mut Ui, id: Id, date: Date) -> Option<Date> {
        let moved = moved_by_keys(ui, date);
        let now = if moved == date { date } else { self.calendar.fit(moved) };
        if takes_enter(ui, id) {
            close_shown(ui);
        }
        let look = |d| Look { chosen: d == now, ..Look::default() };
        let clicked = self.calendar.show(ui, id, now, moved != date, look).0;
        if clicked.is_some() {
            close_shown(ui);
        }
        clicked.or((now != date).then_some(now))
    }
}

impl Widget for DatePicker<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        Self::show(self, ui)
    }
}
