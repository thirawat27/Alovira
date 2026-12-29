//! A drum of options that turns, and the time picker made of it.

use std::fmt;

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::spring::Spring;
use alovira_core::{
    Corners, Cursor, Icon, Insets, Mask, Motion, Outline, Rect, Response, Sense, Ui, Vec2, Widget,
    vec2,
};

use crate::numbers::Asked;
use crate::popup::MenuButton;
use crate::press::rubber;
use crate::util::{Text, changed, medium, speed_by_hand};

/// A drum that turns to one of many options. Drag it, scroll over it, click an option, or use the
/// arrow keys.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::Wheel;
///
/// fn size(ui: &mut Ui, index: &mut usize) {
///     ui.add(Wheel::new("Size", index, &["Small", "Medium", "Large"]).rows(3));
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Wheel<'a, S> {
    name: Text<'a>,
    selected: &'a mut usize,
    labels: &'a [S],
    rows: usize,
    width: f32,
    wraps: bool,
}

#[derive(Clone, Copy)]
struct State {
    /// The option in the middle, also between two. Wheels that wrap count on and on.
    pos: Spring,
    target: i64,
    grab: f32,
    dragged: bool,
    speed: f32,
    scrolled: f32,
}

/// Distance of two options.
const PITCH: f32 = 32.0;
/// How far the drum turns from one option to the next, in radians.
const TURN: f32 = 0.34;

impl<'a, S: AsRef<str>> Wheel<'a, S> {
    /// A wheel with the index of the chosen option. The name is for screen readers.
    pub fn new(name: impl Into<Text<'a>>, selected: &'a mut usize, labels: &'a [S]) -> Self {
        Self { name: name.into(), selected, labels, rows: 5, width: 120.0, wraps: false }
    }

    /// How many options show at once, up to 7.
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.clamp(1, 7);
        self
    }

    /// Width in points.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// The first option follows the last one. Needs more than two of them.
    pub fn wrap(mut self) -> Self {
        self.wraps = true;
        self
    }

    fn draw(&self, ui: &mut Ui, r: Rect, pos: f32) {
        let (center, ink) = (r.center(), ui.surface);
        let n = self.labels.len() as i64;
        let band = Rect::from_center_size(center, vec2(self.width, PITCH));
        let corners = ui.ctx.theme.corners(Corners::Smooth(10.0), band.size());
        ui.painter().fill(band, corners, ink.fill());
        let mask = Mask::inside(Outline::new(r, Corners::Sharp))
            .feather(Insets::symmetric(0.0, if self.rows > 1 { 0.5 * PITCH } else { 0.0 }));
        let style = medium(ui.ctx.theme.body_size + 3.0).max_lines(1);
        let (middle, reach) = (pos.round() as i64, (1.5 / TURN) as i64);
        for i in middle - reach..=middle + reach {
            let away = i as f32 - pos;
            let turn = away * TURN;
            if !(self.wraps() || (0..n).contains(&i)) || turn.abs() > 1.5 {
                continue;
            }
            let label = self.labels[i.rem_euclid(n) as usize].as_ref();
            let text = ui.layout_text(label, &style, Some(self.width - 8.0));
            let near = (1.0 - away.abs()).clamp(0.0, 1.0);
            let color = ink.secondary().lerp(ink.text(), near).fade(turn.cos());
            let at = center + vec2(0.0, PITCH / TURN * turn.sin());
            let place = Rect::from_center_size(at, Vec2::ZERO);
            let mut painter = ui.painter().clipped(r).masked(mask);
            painter.text_centered(place, &text, color, turn.cos().sqrt());
        }
    }

    fn wraps(&self) -> bool {
        self.wraps && self.labels.len() > 2
    }
}

/// The options a wheel can stop at.
#[derive(Clone, Copy)]
struct Stops {
    count: i64,
    wraps: bool,
}

impl Stops {
    fn limit(self, v: i64) -> i64 {
        if self.wraps { v } else { v.clamp(0, self.count - 1) }
    }

    /// The turn of an option that is closest to `v`.
    fn closest(self, v: i64, option: i64) -> i64 {
        if self.wraps {
            let (n, way) = (self.count, option - v.rem_euclid(self.count));
            v + (way + n / 2).rem_euclid(n) - n / 2
        } else {
            option
        }
    }

    /// Pulls back a wheel that is turned past an end.
    fn held(self, at: f32) -> f32 {
        if self.wraps {
            return at;
        }
        let inside = at.clamp(0.0, (self.count - 1) as f32);
        inside + rubber(at - inside, 1.2)
    }
}

impl State {
    /// Turns the wheel with the pointer.
    fn turn(&mut self, ui: &mut Ui, r: &Response, stops: Stops) {
        let Some(p) = r.pointer else { return };
        if r.pressed {
            (self.grab, self.dragged, self.speed) = (self.pos.value + p.y / PITCH, false, 0.0);
        }
        self.dragged |= r.held && p.distance(ui.ctx.input.press_origin) > 4.0;
        if r.held && self.dragged {
            let (at, dt) = (stops.held(self.grab - p.y / PITCH), ui.ctx.dt());
            self.speed = speed_by_hand(self.speed, at - self.pos.value, dt);
            self.pos = Spring::new(at);
            self.target = stops.limit(at.round() as i64);
            ui.ctx.request_repaint();
        } else if r.released && self.dragged {
            // It rolls on for a while.
            self.target = stops.limit((self.pos.value + 0.16 * self.speed).round() as i64);
            self.pos.velocity = self.speed;
        } else if r.clicked && r.released {
            // A click of a key has no place.
            let turn = ((p.y - r.rect.center().y) * TURN / PITCH).clamp(-1.0, 1.0).asin();
            self.target = stops.limit((self.pos.value + turn / TURN).round() as i64);
        }
    }

    /// Turns the wheel with the keys, and for a screen reader.
    fn use_keys(&mut self, ui: &mut Ui, r: &Response, stops: Stops) {
        if r.focused {
            let start = self.target - self.target.rem_euclid(stops.count);
            let end = start + stops.count - 1;
            // Command with Up or Down goes to the first or last stop, as Home and End do.
            let command = ui.ctx.input.modifiers.command;
            for (key, by) in [(Key::Up, -1), (Key::Down, 1), (Key::PageUp, -5), (Key::PageDown, 5)]
            {
                while ui.ctx.input.take_key(key) {
                    self.target = match (command, key) {
                        (true, Key::Up) => start,
                        (true, Key::Down) => end,
                        _ => stops.limit(self.target + by),
                    };
                }
            }
            for (key, to) in [(Key::Home, start), (Key::End, end)] {
                if ui.ctx.input.take_key(key) {
                    self.target = to;
                }
            }
        }
        let now = self.target.rem_euclid(stops.count);
        // A screen reader may ask for any number, and more than one turn is never needed.
        let (now, most) = (now as f64, stops.count as f64);
        let way = (Asked::take(ui, r.id).apply(now, 1.0).round() - now).clamp(-most, most);
        self.target = stops.limit(self.target + way as i64);
    }
}

impl<S: AsRef<str>> Widget for Wheel<'_, S> {
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("wheel", &*self.name));
        let size = vec2(self.width, PITCH * self.rows as f32);
        let mut r = ui.allocate_response(id, size, Sense::Drag);
        let count = self.labels.len();
        if count == 0 {
            return r;
        }
        ui.focusable(&r);
        let stops = Stops { count: count as i64, wraps: self.wraps() };
        let now = (*self.selected).min(count - 1);
        let mut s = ui.ctx.try_get(id).unwrap_or(State {
            pos: Spring::new(now as f32),
            target: now as i64,
            grab: 0.0,
            dragged: false,
            speed: 0.0,
            scrolled: 0.0,
        });
        // The program may have picked another option, or changed how many there are.
        s.target = stops.closest(s.target, now as i64);
        if ui.is_enabled() {
            s.scrolled -= ui.ctx.wheel(id, r.rect.intersect(ui.clip()), false, true).y / 56.0;
        }
        s.target = stops.limit(s.target + s.scrolled.trunc() as i64);
        s.scrolled = s.scrolled.fract();
        s.turn(ui, &r, stops);
        s.use_keys(ui, &r, stops);
        if !(r.held && s.dragged) {
            let motion = ui.ctx.motion(Motion::new(0.34, 0.88));
            if s.pos.step(s.target as f32, motion, ui.ctx.dt()) {
                ui.ctx.request_repaint();
            }
        }
        let chosen = s.target.rem_euclid(stops.count) as usize;
        if chosen != now {
            *self.selected = chosen;
            r.changed = true;
            ui.ctx.request_repaint();
        }
        ui.ctx.set(id, s);
        if r.hovered {
            ui.ctx.set_cursor(Cursor::Grab);
        }

        self.draw(ui, r.rect, s.pos.value);
        let band = Rect::from_center_size(r.rect.center(), vec2(self.width, PITCH));
        let corners = ui.ctx.theme.corners(6.5, band.size());
        ui.focus_ring(id, band.shrink(3.5), corners);
        let value = self.labels[chosen].as_ref();
        ui.describe(|| {
            let node = AccessNode::new(id, Role::SpinButton, r.rect, self.name).value(value);
            node.number(chosen as f64, 0.0, (count - 1) as f64, 1.0)
        });
        r
    }
}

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
        let (r, picked) = button.show_with_button(ui, |ui| self.wheels(ui, before));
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
