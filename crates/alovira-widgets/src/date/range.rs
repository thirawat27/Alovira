//! Chooses the first and the last day of some time.

use std::ops::RangeInclusive;

use alovira_core::CalendarNames;
use alovira_core::{Id, Response, Ui, Vec2, Widget};

use super::calendar::{Calendar, Look};
use super::calendar_options;
use super::day::{Date, say};
use super::{moved_by_keys, takes_enter};
use crate::popup::close_shown;
use crate::util::{Text, changed};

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

    /// Makes the button at least this wide, with the date at its start.
    pub fn width(mut self, width: f32) -> Self {
        self.calendar.width = width;
        self
    }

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

    /// Goes on with what was picked so far, or begins anew once the bubble was closed.
    fn load(&self, ui: &mut Ui, id: Id, dates: (Date, Date)) -> Picking {
        let frame = ui.ctx.frame();
        let usable = ui.is_enabled();
        let kept = ui.ctx.try_get::<Picking>(id).filter(|p| !usable || p.seen + 1 >= frame);
        let fresh =
            Picking { at: self.calendar.fit(dates.0), first: None, hovered: None, seen: frame };
        let mut p = kept.unwrap_or(fresh);
        if usable {
            p.seen = frame;
        }
        p
    }

    fn pick(&self, ui: &mut Ui, id: Id, dates: (Date, Date)) -> Option<(Date, Date)> {
        let mut p = self.load(ui, id, dates);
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
                ..Look::default()
            }
        };
        let (clicked, hovered) = self.calendar.show(ui, id.with("page"), p.at, by_keys, look);
        if ui.ctx.input.pointer_delta != Vec2::ZERO && hovered != p.hovered {
            p.hovered = hovered;
            ui.ctx.request_repaint();
        }
        let mut done = None;
        if let Some(d) = clicked.or(entered.then_some(p.at)) {
            done = p.take(ui, d);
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

impl Picking {
    /// Takes a day. Returns the range once it has both ends.
    fn take(&mut self, ui: &mut Ui, d: Date) -> Option<(Date, Date)> {
        self.at = d;
        let Some(first) = self.first.take() else {
            self.first = Some(d);
            return None;
        };
        close_shown(ui);
        Some((first.min(d), first.max(d)))
    }
}

impl Widget for DateRangePicker<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        Self::show(self, ui)
    }
}
