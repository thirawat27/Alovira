//! What the club does on which day.

use std::time::Duration;

use alovira::prelude::*;

use super::MEMBERS;

/// Something the club does.
struct Trip {
    name: String,
    place: &'static str,
    day: Date,
    from: Time,
    to: Time,
    color: Color,
}

/// The calendar of the club.
pub struct Plans {
    day: Date,
    today: Date,
    trips: Vec<Trip>,
}

/// The time that is marked, as nobody knows when somebody looks at this.
const NOW: (u8, u8) = (10, 20);

fn at(hour: u8, minute: u8) -> Time {
    Time::new(hour, minute).unwrap_or_default()
}

impl Default for Plans {
    fn default() -> Self {
        // A Wednesday.
        let today = Date::new(2027, 5, 12).unwrap_or(Date::MIN);
        let trip = |name: &str, place, days, (from, to), color| Trip {
            name: name.into(),
            place,
            day: today.add_days(days),
            from,
            to,
            color,
        };
        let trips = vec![
            trip("Paint the pier", "North pier", -2, (at(9, 0), at(12, 0)), Color::ORANGE),
            trip("First strokes", "Old mill", -1, (at(8, 30), at(10, 0)), Color::TEAL),
            trip("Rescue drill", "Old mill", 0, (at(9, 0), at(11, 0)), Color::RED),
            trip("Vests are washed", "Shed", 0, (at(10, 0), at(12, 30)), Color::BLUE),
            trip("Repairs", "Shed", 1, (at(13, 0), at(16, 0)), Color::ORANGE),
            trip("Mangroves", "Lotus bridge", 3, (at(8, 0), at(12, 30)), Color::GREEN),
            trip("Lanterns", "Lotus bridge", 4, (at(16, 0), at(18, 0)), Color::PURPLE),
            trip("Mist trip", "North pier", 10, (at(8, 0), at(10, 0)), Color::TEAL),
            trip("River race", "Old mill", 16, (at(9, 0), at(17, 0)), Color::RED),
        ];
        Self { day: today, today, trips }
    }
}

impl Plans {
    /// The Monday of the week that is shown.
    fn monday(&self) -> Date {
        self.day.add_days(-i64::from(self.day.weekday()))
    }

    /// Shows the month beside the week, or above it where there is less room.
    pub fn ui(&mut self, ui: &mut Ui) {
        const SIDE: f32 = 273.0;
        if ui.available_width() > 2.4 * SIDE {
            let widths = [Length::Fixed(SIDE), Length::Fill(1.0)];
            ui.columns(&widths, |ui, i| if i == 0 { self.month(ui) } else { self.week(ui) });
        } else {
            self.month(ui);
            self.week(ui);
        }
    }

    fn month(&mut self, ui: &mut Ui) {
        ui.spacing = 14.0;
        let mut day = self.day;
        let month = MonthView::new("Trips", &mut day).today(self.today);
        let month = self
            .trips
            .iter()
            .fold(month, |month, trip| month.mark(trip.day, trip.name.as_str()).tint(trip.color));
        ui.add(month);
        self.day = day;
        ui.strong("Until the river race");
        let race = Duration::from_secs(3 * 86_400 + 4 * 3600 + 25 * 60 + 40);
        let left = race.saturating_sub(Duration::from_secs_f64(ui.ctx.time()));
        ui.add(Countdown::new("Until the river race", left).font_size(22.0));
        ui.strong("Who leads this week");
        ui.row(|ui| {
            for (name, pier, last, _) in MEMBERS.into_iter().take(2) {
                let name_tag = ui.add(Chip::new(name).icon(Icon::User));
                name_tag.hover_card(ui, 250.0, |ui| {
                    ui.row(|ui| {
                        ui.add(Avatar::new(name).status(Color::GREEN));
                        ui.strong(name);
                    });
                    ui.facts(&[("Starts at", pier), ("Last out", last)]);
                });
            }
        });
    }

    fn week(&mut self, ui: &mut Ui) {
        let now = at(NOW.0, NOW.1);
        let week = WeekView::new("This week", self.monday()).now(self.today, now);
        let week = self.trips.iter().fold(week, |week, t| {
            week.event(t.name.as_str(), t.day, t.from, t.to).text(t.place).tint(t.color)
        });
        match week.height(500.0).show(ui) {
            Some(WeekClick::Event(i)) => {
                let trip = &self.trips[i];
                ui.toast(format!("{} starts at {}", trip.name, trip.from));
            }
            Some(WeekClick::Free(day, from)) => {
                let to = at((from.hour() + 1).min(23), from.minute());
                let (name, place) = ("New trip".into(), "North pier");
                self.trips.push(Trip { name, place, day, from, to, color: Color::INDIGO });
            }
            _ => {}
        }
    }
}
