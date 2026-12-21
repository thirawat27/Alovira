//! Dates and a calendar to pick them.

use std::ops::RangeInclusive;

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::{Color, Corners, Cursor, Icon, Id, Rect, Response, Sense, Ui, Vec2, vec2};

use crate::popup::{MenuButton, close_shown};
use crate::util::{Text, fade, medium, semibold};
use crate::window::corner_button;

/// A day of the Gregorian calendar, from the year 1 to 9999.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i32,
    month: u8,
    day: u8,
}

impl Date {
    /// First day.
    pub const MIN: Self = Self { year: 1, month: 1, day: 1 };
    /// Last day.
    pub const MAX: Self = Self { year: 9999, month: 12, day: 31 };

    fn first_of_month(self) -> Self {
        Self { day: 1, ..self }
    }

    /// A day, or `None` when there is no such one. January is 1.
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        let exists = (1..=9999).contains(&year)
            && (1..=12).contains(&month)
            && (1..=days_in(year, month)).contains(&day);
        exists.then_some(Self { year, month, day })
    }

    /// The day with so many days since 1 January 1970. Days outside of the calendar become the
    /// first or last one.
    pub fn from_days(days: i64) -> Self {
        let days = days.clamp(Self::MIN.days(), Self::MAX.days());
        // Counted in years that start in March, so the leap day is the last of a year.
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let of_era = z.rem_euclid(146_097);
        let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
        let of_year = of_era - (365 * year + year / 4 - year / 100);
        let month = (5 * of_year + 2) / 153;
        let day = of_year - (153 * month + 2) / 5 + 1;
        let month = if month < 10 { month + 3 } else { month - 9 };
        let year = year + era * 400 + i64::from(month <= 2);
        Self { year: year as i32, month: month as u8, day: day as u8 }
    }

    /// Today, at a distance from Greenwich in minutes: 420 in Bangkok. The time zone is not
    /// looked up.
    pub fn today(offset_minutes: i32) -> Self {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        let seconds = now.map_or(0, |d| d.as_secs() as i64) + 60 * i64::from(offset_minutes);
        Self::from_days(seconds.div_euclid(86_400))
    }

    /// Days since 1 January 1970.
    pub fn days(self) -> i64 {
        let (m, d) = (i64::from(self.month), i64::from(self.day));
        let y = i64::from(self.year) - i64::from(m <= 2);
        let (era, of_era) = (y.div_euclid(400), y.rem_euclid(400));
        let of_year = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
        era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468
    }

    /// Year, such as 2026.
    pub fn year(self) -> i32 {
        self.year
    }

    /// Month, from 1 to 12.
    pub fn month(self) -> u8 {
        self.month
    }

    /// Day of the month, from 1.
    pub fn day(self) -> u8 {
        self.day
    }

    /// Day of the week: 0 is Monday, 6 is Sunday.
    pub fn weekday(self) -> u8 {
        (self.days() + 3).rem_euclid(7) as u8
    }

    /// A day before or after this one.
    pub fn add_days(self, days: i64) -> Self {
        Self::from_days(self.days().saturating_add(days))
    }

    /// The same day of another month, or the last one of a shorter month.
    pub fn add_months(self, months: i32) -> Self {
        let n = i64::from(self.year) * 12 + i64::from(self.month) - 1 + i64::from(months);
        let (year, month) = (n.div_euclid(12), n.rem_euclid(12) as u8 + 1);
        if year < 1 {
            return Self::MIN;
        }
        if year > 9999 {
            return Self::MAX;
        }
        let year = year as i32;
        Self { year, month, day: self.day.min(days_in(year, month)) }
    }
}

impl std::fmt::Display for Date {
    /// Writes it as `2026-12-31`.
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

fn days_in(year: i32, month: u8) -> u8 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Words of a calendar, and how it counts years.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarNames {
    /// Months, from January.
    pub months: [&'static str; 12],
    /// Short months.
    pub short_months: [&'static str; 12],
    /// Days of the week, from Monday.
    pub weekdays: [&'static str; 7],
    /// What is added to the year: 543 for the Buddhist Era.
    pub year_offset: i32,
    /// Names of the buttons for the month before and after.
    pub turn: [&'static str; 2],
}

impl CalendarNames {
    /// English, with years of the Common Era.
    pub const ENGLISH: Self = Self {
        months: [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ],
        short_months: [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ],
        weekdays: ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"],
        year_offset: 0,
        turn: ["Previous month", "Next month"],
    };

    /// Thai, with years of the Buddhist Era.
    pub const THAI: Self = Self {
        months: [
            "มกราคม",
            "กุมภาพันธ์",
            "มีนาคม",
            "เมษายน",
            "พฤษภาคม",
            "มิถุนายน",
            "กรกฎาคม",
            "สิงหาคม",
            "กันยายน",
            "ตุลาคม",
            "พฤศจิกายน",
            "ธันวาคม",
        ],
        short_months: [
            "ม.ค.",
            "ก.พ.",
            "มี.ค.",
            "เม.ย.",
            "พ.ค.",
            "มิ.ย.",
            "ก.ค.",
            "ส.ค.",
            "ก.ย.",
            "ต.ค.",
            "พ.ย.",
            "ธ.ค.",
        ],
        weekdays: ["จ.", "อ.", "พ.", "พฤ.", "ศ.", "ส.", "อา."],
        year_offset: 543,
        turn: ["เดือนก่อน", "เดือนถัดไป"],
    };

    fn say(&self, d: Date, months: &[&str; 12]) -> String {
        format!("{} {} {}", d.day, months[usize::from(d.month) - 1], d.year + self.year_offset)
    }
}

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
    names: CalendarNames,
    from_sunday: bool,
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

/// The month that is shown, by its first day.
#[derive(Clone, Copy)]
struct Page {
    month: Date,
    seen: u64,
}

impl<'a> DatePicker<'a> {
    /// A picker for a date. The name is for screen readers.
    pub fn new(name: impl Into<Text<'a>>, date: &'a mut Date) -> Self {
        Self { name: name.into(), date, calendar: Calendar::new() }
    }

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
        self.calendar.names = names;
        self
    }

    /// Starts the week on Sunday.
    pub fn from_sunday(mut self) -> Self {
        self.calendar.from_sunday = true;
        self
    }

    /// Shows the button. Returns whether another day was picked.
    pub fn show(self, ui: &mut Ui) -> bool {
        let before = *self.date;
        let names = &self.calendar.names;
        let label = names.say(before, &names.short_months);
        let button =
            MenuButton::new(label).name(&*self.name).icon(Icon::Calendar).menu_width(292.0);
        let id = ui.name(("date", &*self.name));
        let picked = button.show(ui, |ui| self.pick(ui, id, before)).flatten();
        if let Some(d) = picked {
            *self.date = d;
            ui.ctx.request_repaint();
        }
        *self.date != before
    }

    fn pick(&self, ui: &mut Ui, id: Id, date: Date) -> Option<Date> {
        let moved = moved_by_keys(ui, date);
        let now = if moved == date { date } else { self.calendar.fit(moved) };
        if ui.ctx.input.take_key(Key::Enter) {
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

impl Calendar {
    fn new() -> Self {
        Self {
            range: Date::MIN..=Date::MAX,
            today: None,
            names: CalendarNames::ENGLISH,
            from_sunday: false,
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
        let page = ui.ctx.try_get::<Page>(id).filter(|p| p.seen + 1 >= frame && !moved);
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
        ui.ctx.set(id, Page { month, seen: frame });
        (clicked, hovered)
    }

    /// The name of the month between two buttons that turn the page.
    fn draw_head(&self, ui: &mut Ui, id: Id, month: &mut Date) {
        let head = ui.allocate(vec2(ui.available_width(), 38.0));
        let year = month.year + self.names.year_offset;
        let title = format!("{} {year}", self.names.months[usize::from(month.month) - 1]);
        let title = ui.layout_text(&title, &semibold(15.0), None);
        let ink = ui.surface.text();
        ui.painter().text_centered(head, &title, ink, 1.0);
        let y = head.center().y;
        let sides = [
            (head.min.x + 20.0, Icon::ChevronLeft, -1, self.names.turn[0]),
            (head.max.x - 20.0, Icon::ChevronRight, 1, self.names.turn[1]),
        ];
        for (x, icon, step, name) in sides {
            if corner_button(ui, id.with(step), vec2(x, y), icon, name).clicked {
                *month = month.add_months(step).first_of_month();
                ui.ctx.request_repaint();
            }
        }
    }

    fn draw_weekdays(&self, ui: &mut Ui, left: f32) {
        let row = ui.allocate(vec2(ui.available_width(), 24.0));
        let (small, soft) = (ui.ctx.theme.caption(), ui.surface.secondary());
        let shift = usize::from(self.from_sunday) * 6;
        for i in 0..7 {
            let name = ui.layout_text(self.names.weekdays[(i + shift) % 7], &small, None);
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
            (true, _) => (semibold(14.0), Color::WHITE),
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
        ui.describe(|| {
            let name = self.names.say(d, &self.names.months);
            let within = joined != [false; 2];
            AccessNode::new(id, Role::Button, cell, name).selected(chosen || within)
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
        self.calendar.names = names;
        self
    }

    /// Starts the week on Sunday.
    pub fn from_sunday(mut self) -> Self {
        self.calendar.from_sunday = true;
        self
    }

    /// Shows the button. Returns whether another range was picked.
    pub fn show(self, ui: &mut Ui) -> bool {
        let before = *self.dates;
        let names = &self.calendar.names;
        let say = |d| names.say(d, &names.short_months);
        let label = format!("{} – {}", say(before.0), say(before.1));
        let button =
            MenuButton::new(label).name(&*self.name).icon(Icon::Calendar).menu_width(292.0);
        let id = ui.name(("date range", &*self.name));
        let picked = button.show(ui, |ui| self.pick(ui, id, before)).flatten();
        if let Some(dates) = picked {
            *self.dates = dates;
            ui.ctx.request_repaint();
        }
        *self.dates != before
    }

    fn pick(&self, ui: &mut Ui, id: Id, dates: (Date, Date)) -> Option<(Date, Date)> {
        let frame = ui.ctx.frame();
        let kept = ui.ctx.try_get::<Picking>(id).filter(|p| p.seen + 1 >= frame);
        let fresh = Picking { at: dates.0, first: None, hovered: None, seen: frame };
        let mut p = kept.unwrap_or(fresh);
        p.seen = frame;
        let moved = moved_by_keys(ui, p.at);
        let by_keys = moved != p.at;
        if by_keys {
            (p.at, p.hovered) = (self.calendar.fit(moved), None);
        }
        let entered = ui.ctx.input.take_key(Key::Enter);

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

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u8, d: u8) -> Date {
        Date::new(y, m, d).expect("a day that exists")
    }

    #[test]
    fn every_day_follows_the_one_before() {
        let (mut d, mut weekday) = (Date::MIN, Date::MIN.weekday());
        for n in Date::MIN.days()..=Date::MAX.days() {
            let next = Date::from_days(n);
            assert_eq!(next.days(), n);
            assert_eq!(Date::new(next.year, next.month, next.day), Some(next));
            assert!(n == Date::MIN.days() || next > d);
            assert_eq!(next.weekday(), weekday);
            (d, weekday) = (next, (weekday + 1) % 7);
        }
        assert_eq!(d, Date::MAX);
    }

    #[test]
    fn known_days() {
        assert_eq!(date(1970, 1, 1).days(), 0);
        assert_eq!(date(1970, 1, 1).weekday(), 3, "a Thursday");
        assert_eq!(date(2000, 2, 29).days(), 11_016);
        assert_eq!(date(2026, 12, 20).weekday(), 6, "a Sunday");
        assert_eq!(date(2026, 12, 20).to_string(), "2026-12-20");
    }

    #[test]
    fn days_that_do_not_exist() {
        for (y, m, d) in [(2026, 2, 29), (1900, 2, 29), (2026, 4, 31), (2026, 13, 1), (0, 1, 1)] {
            assert_eq!(Date::new(y, m, d), None);
        }
        assert_eq!(Date::new(2026, 0, 1), None);
        assert_eq!(Date::new(2026, 1, 0), None);
    }

    #[test]
    fn months_end_where_they_do() {
        assert_eq!(date(2026, 1, 31).add_months(1), date(2026, 2, 28));
        assert_eq!(date(2028, 1, 31).add_months(1), date(2028, 2, 29));
        assert_eq!(date(2026, 1, 15).add_months(-1), date(2025, 12, 15));
        assert_eq!(Date::MIN.add_months(-1), Date::MIN);
        assert_eq!(Date::MAX.add_days(i64::MAX), Date::MAX);
    }

    #[test]
    fn thai_years_count_from_the_buddha() {
        let thai = CalendarNames::THAI;
        assert_eq!(thai.say(date(2026, 12, 20), &thai.months), "20 ธันวาคม 2569");
    }
}
