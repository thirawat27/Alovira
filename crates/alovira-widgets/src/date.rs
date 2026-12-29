//! Dates and a calendar to pick them.

mod calendar;
mod day;

use std::ops::RangeInclusive;

use alovira_core::input::Key;
use alovira_core::{CalendarNames, Id, Response, Ui, Vec2, Widget};

use self::calendar::{Calendar, Look};
pub use self::day::Date;
use self::day::say;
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

/// What both pickers let the program choose about their calendar.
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

        /// Makes the button at least this wide, with the date at its start.
        pub fn width(mut self, width: f32) -> Self {
            self.calendar.width = width;
            self
        }
    };
}

impl<'a> DatePicker<'a> {
    /// A picker for a date. The name is for screen readers.
    pub fn new(name: impl Into<Text<'a>>, date: &'a mut Date) -> Self {
        Self { name: name.into(), date, calendar: Calendar::new() }
    }

    calendar_options!();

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

/// A button with two dates that opens a calendar. The first click picks where the range begins,
/// the second one where it ends.
///
/// The arrow keys move while it is open, and Enter picks.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Date, DateRangePicker};
///
/// fn stay(ui: &mut Ui, stay: &mut (Date, Date)) {
///     let today = Date::today(420);
///     DateRangePicker::new("Stay", stay).range(today..=Date::MAX).today(today).show(ui);
/// }
/// ```
#[derive(Debug)]
#[must_use = "a date picker only appears with `show`"]
pub struct DateRangePicker<'a> {
    name: Text<'a>,
    dates: &'a mut (Date, Date),
    calendar: Calendar,
}

/// A range that is being picked.
#[derive(Clone, Copy)]
struct Picking {
    /// The day that the keys are on.
    at: Date,
    /// The first of both, once it was picked.
    first: Option<Date>,
    /// The day under the pointer.
    hovered: Option<Date>,
    seen: u64,
}

impl<'a> DateRangePicker<'a> {
    /// A picker for the first and the last day of something. The name is for screen readers.
    pub fn new(name: impl Into<Text<'a>>, dates: &'a mut (Date, Date)) -> Self {
        Self { name: name.into(), dates, calendar: Calendar::new() }
    }

    calendar_options!();

    /// Shows the button. The response tells whether another range was picked.
    pub fn show(self, ui: &mut Ui) -> Response {
        let before = *self.dates;
        let names = self.calendar.names(ui);
        let say = |d| say(&names, d, &names.short_months);
        let label = format!("{} – {}", say(before.0), say(before.1));
        let button = self.calendar.button(&self.name, label);
        let id = ui.name(("date range", &*self.name));
        let (r, picked) = button.show_with_button(ui, |ui| self.pick(ui, id, before));
        if let Some(dates) = picked.flatten() {
            *self.dates = dates;
            ui.ctx.request_repaint();
        }
        changed(r, *self.dates != before)
    }

    fn pick(&self, ui: &mut Ui, id: Id, dates: (Date, Date)) -> Option<(Date, Date)> {
        let frame = ui.ctx.frame();
        let usable = ui.is_enabled();
        let kept = ui.ctx.try_get::<Picking>(id).filter(|p| !usable || p.seen + 1 >= frame);
        let fresh =
            Picking { at: self.calendar.fit(dates.0), first: None, hovered: None, seen: frame };
        let mut p = kept.unwrap_or(fresh);
        if usable {
            p.seen = frame;
        }
        let moved = moved_by_keys(ui, p.at);
        let by_keys = moved != p.at;
        if by_keys {
            (p.at, p.hovered) = (self.calendar.fit(moved), None);
        }
        let entered = takes_enter(ui, id.with("page"));

        let other = p.hovered.unwrap_or(p.at);
        let (from, to) = p.first.map_or(dates, |f| (f.min(other), f.max(other)));
        let keys = by_keys || ui.ctx.focus().is_some_and(|f| ui.ctx.shows_focus(f));
        let look = |d: Date| {
            let within = (from..=to).contains(&d);
            Look {
                chosen: d == from || d == to || (keys && d == p.at),
                joined: [within && d != from, within && d != to],
            }
        };
        let (clicked, hovered) = self.calendar.show(ui, id.with("page"), p.at, by_keys, look);
        if ui.ctx.input.pointer_delta != Vec2::ZERO && hovered != p.hovered {
            p.hovered = hovered;
            ui.ctx.request_repaint();
        }
        let mut done = None;
        if let Some(d) = clicked.or(entered.then_some(p.at)) {
            p.at = d;
            match p.first.take() {
                Some(f) => {
                    done = Some((f.min(d), f.max(d)));
                    close_shown(ui);
                }
                None => p.first = Some(d),
            }
            ui.ctx.request_repaint();
        }
        if done.is_some() {
            // The bubble closes for a moment, and shows what was picked until then.
            p = Picking { first: None, hovered: None, ..p };
        }
        ui.ctx.set(id, p);
        done
    }
}

impl Widget for DateRangePicker<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        Self::show(self, ui)
    }
}
