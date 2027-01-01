//! Times of the day, and the wheels that choose one.

use std::fmt;

use alovira_core::{Icon, Response, Ui, Widget};

use super::Wheel;
use crate::popup::MenuButton;
use crate::util::{Text, changed};

/// A time of the day, to the minute.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Time {
    hour: u8,
    minute: u8,
}

impl Time {
    /// A time from 0:00 to 23:59, or `None` when there is no such time.
    pub const fn new(hour: u8, minute: u8) -> Option<Self> {
        if hour < 24 && minute < 60 { Some(Self { hour, minute }) } else { None }
    }

    /// The hour, 0 to 23.
    pub const fn hour(self) -> u8 {
        self.hour
    }

    /// The minute, 0 to 59.
    pub const fn minute(self) -> u8 {
        self.minute
    }
}

impl fmt::Display for Time {
    /// Writes hours and minutes, such as `09:05`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.hour, self.minute)
    }
}

/// A button with a time that opens wheels to change it. Days have 24 hours unless told otherwise.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Time, TimePicker};
///
/// fn alarm(ui: &mut Ui, time: &mut Time) {
///     TimePicker::new("Alarm", time).step(5).show(ui);
/// }
/// ```
#[derive(Debug)]
#[must_use = "a time picker only appears with `show`"]
pub struct TimePicker<'a> {
    name: Text<'a>,
    time: &'a mut Time,
    step: u8,
    halves: Option<[&'a str; 2]>,
    names: Option<[&'a str; 2]>,
}

impl<'a> TimePicker<'a> {
    /// A picker for a time. The name is for screen readers.
    pub fn new(name: impl Into<Text<'a>>, time: &'a mut Time) -> Self {
        Self { name: name.into(), time, step: 1, halves: None, names: None }
    }

    /// Offers only every fifth minute, or any other step up to 30. A time between two steps stays
    /// until the minutes are changed.
    pub fn step(mut self, minutes: u8) -> Self {
        self.step = minutes.clamp(1, 30);
        self
    }

    /// Two halves of twelve hours, with these names, such as `["AM", "PM"]`.
    pub fn twelve_hours(mut self, halves: [&'a str; 2]) -> Self {
        self.halves = Some(halves);
        self
    }

    /// What screen readers call the wheels, in another language.
    pub fn names(mut self, hour: &'a str, minute: &'a str) -> Self {
        self.names = Some([hour, minute]);
        self
    }

    fn say(&self, t: Time) -> String {
        match self.halves {
            None => t.to_string(),
            Some(halves) => {
                let hour = (t.hour + 11) % 12 + 1;
                format!("{hour}:{:02} {}", t.minute, halves[usize::from(t.hour / 12)])
            }
        }
    }

    /// Shows the button. The response tells whether the time changed.
    pub fn show(self, ui: &mut Ui) -> Response {
        let before = *self.time;
        let width = if self.halves.is_some() { 248.0 } else { 184.0 };
        let button = MenuButton::new(self.say(before)).name(&*self.name).icon(Icon::Clock);
        let button = button.menu_width(width);
        let (r, picked) = button.show_with_button(ui, |ui| {
            // A clock is read from the left everywhere.
            ui.left_to_right(|ui| self.wheels(ui, before))
        });
        if let Some(t) = picked.filter(|t| *t != before) {
            *self.time = t;
            ui.ctx.request_repaint();
        }
        changed(r, *self.time != before)
    }

    fn wheels(&self, ui: &mut Ui, mut t: Time) -> Time {
        let words = ui.ctx.theme.words;
        let names = self.names.unwrap_or([words.hour, words.minute]);
        let hours: Vec<String> = match self.halves {
            None => (0..24).map(|h| format!("{h:02}")).collect(),
            Some(_) => (0..12).map(|h| ((h + 11) % 12 + 1).to_string()).collect(),
        };
        let minutes: Vec<String> =
            (0..60).step_by(self.step.into()).map(|m| format!("{m:02}")).collect();
        ui.spacing = 8.0;
        ui.row_centered(|ui| {
            let length = hours.len() as u8;
            let mut hour = usize::from(t.hour % length);
            let wheel = Wheel::new(names[0], &mut hour, &hours).width(72.0).wrap();
            if ui.add(wheel).changed {
                t.hour = t.hour / length * length + hour as u8;
            }
            let mut minute = usize::from(t.minute / self.step);
            let wheel = Wheel::new(names[1], &mut minute, &minutes).width(72.0).wrap();
            if ui.add(wheel).changed {
                t.minute = minute as u8 * self.step;
            }
            if let Some(halves) = self.halves {
                let mut half = usize::from(t.hour / 12);
                let name = format!("{}/{}", halves[0], halves[1]);
                if ui.add(Wheel::new(name, &mut half, &halves).width(60.0)).changed {
                    t.hour = t.hour % 12 + 12 * half as u8;
                }
            }
        });
        t
    }
}

impl Widget for TimePicker<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        Self::show(self, ui)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_are_said_as_people_do() {
        let time = |h, m| Time::new(h, m).expect("a time");
        assert_eq!((Time::new(24, 0), Time::new(0, 60)), (None, None));
        assert_eq!(time(9, 5).to_string(), "09:05");
        assert!(time(9, 59) < time(10, 0));
        let mut any = Time::default();
        let picker = TimePicker::new("t", &mut any).twelve_hours(["AM", "PM"]);
        let said = [(0, 0), (11, 59), (12, 0), (13, 7)].map(|(h, m)| picker.say(time(h, m)));
        assert_eq!(said, ["12:00 AM", "11:59 AM", "12:00 PM", "1:07 PM"]);
    }
}
