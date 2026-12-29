//! Dates and a calendar to pick them.

mod day;

use std::ops::RangeInclusive;

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::{
    CalendarNames, Corners, Cursor, Icon, Id, Rect, Response, Sense, Ui, Vec2, Widget, vec2,
};

pub use self::day::Date;
use self::day::{days_in, say};
use crate::popup::{MenuButton, close_shown};
use crate::util::{Text, changed, fade, medium, semibold};
use crate::window::corner_button;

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

/// What a calendar shows, without what is picked.
#[derive(Clone, Debug)]
struct Calendar {
    range: RangeInclusive<Date>,
    today: Option<Date>,
    names: Option<CalendarNames>,
    from_sunday: bool,
    /// Width of the button.
    width: f32,
}

/// How a day looks.
#[derive(Clone, Copy, Default)]
struct Look {
    chosen: bool,
    /// Whether the days before and after it lie in the same range.
    joined: [bool; 2],
}

/// Size of a day in the calendar.
const CELL: Vec2 = vec2(39.0, 36.0);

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

impl Calendar {
    /// The button that opens the calendar and shows what is chosen.
    fn button<'n>(&self, name: &'n str, label: String) -> MenuButton<'n> {
        const MENU: f32 = 292.0;
        let button = MenuButton::new(label).name(name).icon(Icon::Calendar);
        button.min_width(self.width).exact_menu_width(MENU)
    }

    fn names(&self, ui: &Ui) -> CalendarNames {
        self.names.unwrap_or(ui.ctx.theme.words.calendar)
    }

    fn new() -> Self {
        Self {
            range: Date::MIN..=Date::MAX,
            today: None,
            names: None,
            from_sunday: false,
            width: 0.0,
        }
    }

    /// Shows a month, at first the one of `date`, and again when that was moved by the keys.
    /// Returns the days that were clicked and hovered.
    fn show(
        &self,
        ui: &mut Ui,
        id: Id,
        date: Date,
        moved: bool,
        look: impl Fn(Date) -> Look,
    ) -> (Option<Date>, Option<Date>) {
        let frame = ui.ctx.frame();
        // One that closes is on its way out, and starts anew when it opens again.
        let usable = ui.is_enabled();
        let kept = ui.ctx.try_get::<Page>(id);
        let page = kept.filter(|p| (!usable || p.seen + 1 >= frame) && !moved);
        let mut month = page.map_or(date.first_of_month(), |p| p.month);

        self.draw_head(ui, id, &mut month);
        let left = ui.cursor().x + (ui.available_width() - 7.0 * CELL.x) * 0.5;
        self.draw_weekdays(ui, left);
        let area = ui.allocate(vec2(ui.available_width(), 6.0 * CELL.y));
        let blank = (i64::from(month.weekday()) + i64::from(self.from_sunday)) % 7;
        let (mut clicked, mut hovered) = (None, None);
        for n in 0..i64::from(days_in(month.year, month.month)) {
            let d = Date { day: n as u8 + 1, ..month };
            let (column, line) = ((n + blank) % 7, (n + blank) / 7);
            let min = vec2(left + column as f32 * CELL.x, area.min.y + line as f32 * CELL.y);
            let r = self.day(ui, id, d, Rect::from_min_size(min, CELL), look(d));
            let allowed = self.range.contains(&d);
            clicked = clicked.or((r.clicked && allowed).then_some(d));
            hovered = hovered.or((r.hovered && allowed).then_some(d));
        }
        let seen = if usable { frame } else { kept.map_or(0, |p| p.seen) };
        ui.ctx.set(id, Page { month, seen });
        (clicked, hovered)
    }

    /// The name of the month between two buttons that turn the page.
    fn draw_head(&self, ui: &mut Ui, id: Id, month: &mut Date) {
        let head = ui.allocate(vec2(ui.available_width(), 38.0));
        let names = self.names(ui);
        let year = month.year + names.year_offset;
        let title = format!("{} {year}", names.months[usize::from(month.month) - 1]);
        let title = ui.layout_text(&title, &semibold(15.0), None);
        let ink = ui.surface.text();
        ui.painter().text_centered(head, &title, ink, 1.0);
        let y = head.center().y;
        let sides = [
            (head.min.x + 20.0, Icon::ChevronLeft, -1, names.turn[0]),
            (head.max.x - 20.0, Icon::ChevronRight, 1, names.turn[1]),
        ];
        for (x, icon, step, name) in sides {
            if corner_button(ui, turn_id(id, step), vec2(x, y), icon, name).clicked {
                *month = month.add_months(step).first_of_month();
                ui.ctx.request_repaint();
            }
        }
    }

    fn draw_weekdays(&self, ui: &mut Ui, left: f32) {
        let row = ui.allocate(vec2(ui.available_width(), 24.0));
        let names = self.names(ui);
        let (small, soft) = (ui.ctx.theme.caption(), ui.surface.secondary());
        let shift = usize::from(self.from_sunday) * 6;
        for i in 0..7 {
            let name = ui.layout_text(names.weekdays[(i + shift) % 7], &small, None);
            let min = vec2(left + i as f32 * CELL.x, row.min.y);
            let place = Rect::from_min_size(min, vec2(CELL.x, row.height()));
            ui.painter().text_centered(place, &name, soft, 1.0);
        }
    }

    fn day(&self, ui: &mut Ui, id: Id, d: Date, cell: Rect, look: Look) -> Response {
        let Look { chosen, joined } = look;
        let id = id.with(("day", d));
        let allowed = self.range.contains(&d);
        let r = ui.interact(id, cell, if allowed { Sense::Click } else { Sense::Hover });
        let disc = Rect::from_center_size(cell.center(), Vec2::splat(33.0));
        let hover = fade(ui.ctx, id.with("hover"), r.hovered && allowed);
        if r.hovered && allowed {
            ui.ctx.set_cursor(Cursor::Hand);
        }
        let (style, color) = match (chosen, allowed) {
            (true, _) => (semibold(14.0), ui.ctx.theme.accent.contrasting()),
            (_, true) => (medium(14.0), ui.surface.text()),
            (_, false) => (medium(14.0), ui.surface.tertiary()),
        };
        let number = ui.layout_text(&d.day.to_string(), &style, None);
        let accent = ui.ctx.theme.accent;
        let fill = if chosen { accent } else { ui.surface.fill().fade(hover) };
        let mut painter = ui.painter();
        // The band of a range goes from the middle of its first day to that of its last one.
        for (side, joined) in joined.into_iter().enumerate() {
            let half = match side {
                0 => Rect::from_min_max(cell.min, vec2(cell.center().x, cell.max.y)),
                _ => Rect::from_min_max(vec2(cell.center().x, cell.min.y), cell.max),
            };
            if joined {
                let band = half.expand2(vec2(0.0, 0.5 * (disc.height() - cell.height())));
                painter.fill(band, Corners::Sharp, accent.alpha(0.2));
            }
        }
        painter.fill(disc, Corners::Capsule, fill);
        if self.today == Some(d) && !chosen {
            painter.stroke(disc.shrink(1.0), Corners::Capsule, 1.5, accent);
        }
        painter.text_centered(disc, &number, color, 1.0);
        let names = self.names(ui);
        ui.describe(|| {
            let name = say(&names, d, &names.months);
            let within = joined != [false; 2];
            let node = AccessNode::new(id, Role::Button, cell, name).selected(chosen || within);
            node.disabled(!allowed)
        });
        r
    }

    fn fit(&self, d: Date) -> Date {
        d.min(*self.range.end()).max(*self.range.start())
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
