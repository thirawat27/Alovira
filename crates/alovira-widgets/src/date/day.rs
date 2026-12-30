//! Dates, and how they are said.

use alovira_core::CalendarNames;

/// A day of the Gregorian calendar, from the year 1 to 9999.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub(super) year: i32,
    pub(super) month: u8,
    pub(super) day: u8,
}

impl Date {
    /// First day.
    pub const MIN: Self = Self { year: 1, month: 1, day: 1 };
    /// Last day.
    pub const MAX: Self = Self { year: 9999, month: 12, day: 31 };

    pub(super) fn first_of_month(self) -> Self {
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
        #[cfg(not(target_family = "wasm"))]
        use std::time::{SystemTime, UNIX_EPOCH};
        #[cfg(target_family = "wasm")]
        use web_time::{SystemTime, UNIX_EPOCH};
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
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

    /// The week with this day: the year it belongs to, and its number from 1 on. As in ISO 8601, weeks begin on
    /// Monday, and belong to the year with their Thursday.
    pub fn week(self) -> (i32, u8) {
        let thursday = self.add_days(3 - i64::from(self.weekday()));
        let first = Self { year: thursday.year, month: 1, day: 1 };
        (thursday.year, ((thursday.days() - first.days()) / 7 + 1) as u8)
    }

    /// The quarter of the year with this day, from 1 to 4.
    pub fn quarter(self) -> u8 {
        (self.month - 1) / 3 + 1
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

pub(super) fn days_in(year: i32, month: u8) -> u8 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

pub(crate) fn say(names: &CalendarNames, d: Date, months: &[&str; 12]) -> String {
    format!("{} {} {}", d.day, months[usize::from(d.month) - 1], d.year + names.year_offset)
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
    fn weeks_belong_to_the_year_of_their_thursday() {
        for (y, m, d, week) in [
            (2026, 12, 30, (2026, 53)),
            (2027, 1, 3, (2026, 53)),
            (2027, 1, 4, (2027, 1)),
            (2024, 12, 30, (2025, 1)),
            (2026, 1, 1, (2026, 1)),
        ] {
            assert_eq!(date(y, m, d).week(), week, "{y}-{m}-{d}");
        }
        assert_eq!((Date::MIN.week(), Date::MAX.week().0), ((1, 1), 9999));
        assert_eq!([1, 3, 4, 12].map(|m| date(2026, m, 1).quarter()), [1, 1, 2, 4]);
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
        assert_eq!(say(&thai, date(2026, 12, 20), &thai.months), "20 ธันวาคม 2569");
    }
}
