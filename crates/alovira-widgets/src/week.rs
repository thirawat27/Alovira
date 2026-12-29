//! Days beside each other, with what happens on them.

use std::ops::Range;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    CalendarNames, Color, Corners, Id, Rect, Response, Sense, Ui, Vec2, rect, vec2,
};

use crate::date::{Date, say};
use crate::scroll::Scroll;
use crate::tooltip::tooltip;
use crate::util::{Text, fade, joined, medium, offer_hand, one_line, readable, semibold};
use crate::wheel::Time;

/// A few days beside each other, with what happens on them at its time. Things at the same time
/// share the width of the day.
///
/// ```
/// use alovira_core::{Color, Ui};
/// use alovira_widgets::{Date, Time, WeekClick, WeekView};
///
/// fn week(ui: &mut Ui, monday: Date, plans: &mut Vec<(String, Date, Time, Time)>) {
///     let mut week = WeekView::new("This week", monday).hours(8..18).height(420.0);
///     for (name, day, from, to) in plans.iter() {
///         week = week.event(name, *day, *from, *to).tint(Color::TEAL);
///     }
///     match week.show(ui) {
///         Some(WeekClick::Event(i)) => _ = plans.remove(i),
///         Some(WeekClick::Free(day, from)) => {
///             let to = Time::new(from.hour() + 1, from.minute()).unwrap_or(from);
///             plans.push(("New".into(), day, from, to));
///         }
///         _ => {}
///     }
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `show`"]
pub struct WeekView<'a> {
    name: Text<'a>,
    first: Date,
    days: u8,
    events: Vec<Event<'a>>,
    hours: Range<u8>,
    hour_height: f32,
    height: Option<f32>,
    now: Option<(Date, Time)>,
    names: Option<CalendarNames>,
}

/// What was clicked in a [`WeekView`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum WeekClick {
    /// Something that happens, by the order it was added in.
    Event(usize),
    /// A free place: the day, and the full or half hour.
    Free(Date, Time),
}

#[derive(Clone, Debug)]
struct Event<'a> {
    name: Text<'a>,
    text: Text<'a>,
    date: Date,
    /// Minutes of the day.
    from: u32,
    to: u32,
    color: Option<Color>,
}

impl Event<'_> {
    /// Where its place ends, as something that takes no time can still be seen.
    fn end(&self) -> u32 {
        /// Minutes that have a height.
        const LEAST: u32 = 15;
        self.to.max(self.from + LEAST)
    }
}

/// Minutes from midnight on.
fn minutes(t: Time) -> u32 {
    u32::from(t.hour()) * 60 + u32::from(t.minute())
}

/// Where some times of one day are beside each other: the lane of each, and how many lanes there
/// are at that time. Those that touch no other have the whole width.
fn lanes(times: &[Range<u32>]) -> Vec<(usize, usize)> {
    let mut order: Vec<usize> = (0..times.len()).collect();
    order.sort_by_key(|i| (times[*i].start, std::cmp::Reverse(times[*i].end)));
    let mut places = vec![(0, 1); times.len()];
    // The end of the last one in each lane, and those that began since all of them were free.
    let (mut ends, mut group): (Vec<u32>, Vec<usize>) = (Vec::new(), Vec::new());
    let mut close = |group: &mut Vec<usize>, ends: &mut Vec<u32>| {
        for i in group.drain(..) {
            places[i].1 = ends.len();
        }
        ends.clear();
    };
    let mut in_lane = vec![0; times.len()];
    for i in order {
        let time = &times[i];
        if ends.iter().all(|end| *end <= time.start) {
            close(&mut group, &mut ends);
        }
        let lane = ends.iter().position(|end| *end <= time.start).unwrap_or(ends.len());
        if lane == ends.len() {
            ends.push(0);
        }
        ends[lane] = time.end;
        in_lane[i] = lane;
        group.push(i);
    }
    close(&mut group, &mut ends);
    for (place, lane) in places.iter_mut().zip(in_lane) {
        place.0 = lane;
    }
    places
}

/// Where the days and the hours are.
#[derive(Clone, Copy)]
struct Table {
    /// Of all hours of the days, without what is beside and above them.
    area: Rect,
    day: f32,
    hour: f32,
    first_hour: u8,
}

impl Table {
    fn x(&self, day: usize) -> f32 {
        self.area.min.x + self.day * day as f32
    }

    fn y(&self, minutes: u32) -> f32 {
        let hours = minutes as f32 / 60.0 - f32::from(self.first_hour);
        (self.area.min.y + hours * self.hour).clamp(self.area.min.y, self.area.max.y)
    }

    /// The full or half hour at a height.
    fn time(&self, y: f32) -> Time {
        let halves = ((y - self.area.min.y) / self.hour * 2.0).max(0.0) as u32;
        let halves = (halves + 2 * u32::from(self.first_hour)).min(47);
        Time::new((halves / 2) as u8, (halves % 2 * 30) as u8).unwrap_or_default()
    }
}

/// Room for the hours at the left.
const GUTTER: f32 = 46.0;
/// Height of the names of the days.
const HEAD: f32 = 46.0;
/// Above the first hour, so that its name is not cut off.
const ABOVE: f32 = 8.0;

impl<'a> WeekView<'a> {
    /// Seven days from the first one on. The name is for screen readers.
    pub fn new(name: impl Into<Text<'a>>, first: Date) -> Self {
        Self {
            name: name.into(),
            first,
            days: 7,
            events: Vec::new(),
            hours: 8..18,
            hour_height: 44.0,
            height: None,
            now: None,
            names: None,
        }
    }

    /// Another number of days, from 1 to 14.
    pub fn days(mut self, days: u8) -> Self {
        self.days = days.clamp(1, 14);
        self
    }

    /// Hours that are shown, instead of `8..18`. There are more when something happens before or
    /// after them.
    pub fn hours(mut self, hours: Range<u8>) -> Self {
        let from = hours.start.min(23);
        self.hours = from..hours.end.clamp(from + 1, 24);
        self
    }

    /// Height of an hour in points.
    pub fn hour_height(mut self, height: f32) -> Self {
        self.hour_height = height.clamp(16.0, 400.0);
        self
    }

    /// Height of the whole in points. The hours scroll where they need more.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(HEAD + 40.0));
        self
    }

    /// Marks this day, and the time with a line.
    pub fn now(mut self, date: Date, time: Time) -> Self {
        self.now = Some((date, time));
        self
    }

    /// Shows it in another language.
    pub fn names(mut self, names: CalendarNames) -> Self {
        self.names = Some(names);
        self
    }

    /// Adds something that happens on a day. What would end before it begins takes no time.
    pub fn event(mut self, name: impl Into<Text<'a>>, date: Date, from: Time, to: Time) -> Self {
        let (from, to) = (minutes(from), minutes(to).max(minutes(from)));
        let (name, text) = (name.into(), "".into());
        self.events.push(Event { name, text, date, from, to, color: None });
        self
    }

    /// Text below the last one, such as a place.
    pub fn text(mut self, text: impl Into<Text<'a>>) -> Self {
        if let Some(event) = self.events.last_mut() {
            event.text = text.into();
        }
        self
    }

    /// Color of the last one, instead of [`Theme::accent`](alovira_core::Theme::accent).
    pub fn tint(mut self, color: Color) -> Self {
        if let Some(event) = self.events.last_mut() {
            event.color = Some(color);
        }
        self
    }

    /// Whether something happens on one of the days that are shown.
    fn is_shown(&self, e: &Event<'_>) -> bool {
        (0..i64::from(self.days)).contains(&(e.date.days() - self.first.days()))
    }

    /// The hours that show everything.
    fn all_hours(&self) -> Range<u8> {
        let there = self.events.iter().filter(|e| self.is_shown(e));
        there.fold(self.hours.clone(), |hours, e| {
            let (from, to) = ((e.from / 60) as u8, e.end().div_ceil(60).min(24) as u8);
            hours.start.min(from)..hours.end.max(to)
        })
    }

    /// Shows it. Returns what the user clicked.
    pub fn show(self, ui: &mut Ui) -> Option<WeekClick> {
        let id = ui.name(("week", &*self.name));
        let hours = self.all_hours();
        let count = f32::from(hours.end - hours.start);
        let table = count * self.hour_height + 2.0 * ABOVE;
        let height = self.height.map_or(HEAD + table, |h| h.min(HEAD + table));
        let all = ui.allocate(vec2(ui.available_width(), height));
        let day = ((all.width() - GUTTER) / f32::from(self.days)).max(1.0);
        ui.describe(|| AccessNode::new(id, Role::Group, all, &*self.name));
        self.draw_head(
            ui,
            id,
            rect(all.min.x + GUTTER, all.min.y, all.width() - GUTTER, HEAD),
            day,
        );
        let body = Rect::from_min_max(vec2(all.min.x, all.min.y + HEAD), all.max);
        ui.at(id.with("body"), body, |ui| {
            Scroll::vertical().height(body.height()).show(ui, |ui| {
                let place = ui.allocate(vec2(body.width(), table));
                let area = Rect::from_min_max(
                    vec2(place.min.x + GUTTER, place.min.y + ABOVE),
                    place.max - vec2(0.0, ABOVE),
                );
                let table = Table { area, day, hour: self.hour_height, first_hour: hours.start };
                self.draw_hours(ui, &table, hours);
                let free = self.show_days(ui, id, &table);
                // It would cross out the names on top of them.
                self.draw_now(ui, &table);
                self.show_events(ui, id, &table).or(free)
            })
        })
        .inner
    }

    fn date(&self, day: usize) -> Date {
        self.first.add_days(day as i64)
    }

    fn calendar_names(&self, ui: &Ui) -> CalendarNames {
        self.names.unwrap_or(ui.ctx.theme.words.calendar)
    }

    /// Draws the names of the days above them.
    fn draw_head(&self, ui: &mut Ui, id: Id, area: Rect, day: f32) {
        const DISC: f32 = 26.0;
        let (s, accent) = (ui.surface, ui.ctx.theme.accent);
        let names = self.calendar_names(ui);
        for i in 0..usize::from(self.days) {
            let date = self.date(i);
            let today = self.now.is_some_and(|n| n.0 == date);
            let place = rect(area.min.x + day * i as f32, area.min.y, day, area.height());
            let name = names.weekdays[usize::from(date.weekday())];
            let name = one_line(ui, name, &medium(11.5), day);
            let number = ui.layout_text(&date.day().to_string(), &semibold(14.0), None);
            let middle = vec2(place.center().x, place.min.y + 14.0 + 0.5 * DISC);
            let disc = Rect::from_center_size(middle, Vec2::splat(DISC));
            let above = vec2(middle.x - 0.5 * name.size.x, place.min.y);
            let mut painter = ui.painter();
            painter.text(above, &name, if today { accent } else { s.secondary() });
            if today {
                painter.fill(disc, Corners::Capsule, accent);
            }
            let ink = if today { accent.contrasting() } else { s.text() };
            painter.text_centered(disc, &number, ink, 1.0);
            ui.describe(|| {
                let says = say(&names, date, &names.months);
                AccessNode::new(id.with(("name", i)), Role::Heading, place, says)
            });
        }
    }

    /// Draws a line for each hour, and between the days.
    fn draw_hours(&self, ui: &mut Ui, table: &Table, hours: Range<u8>) {
        let (s, area) = (ui.surface, table.area);
        for hour in hours.start..=hours.end {
            let y = table.y(u32::from(hour) * 60);
            let text = ui.layout_text(&format!("{hour}:00"), &medium(11.0), None);
            let at = vec2(area.min.x - 8.0 - text.size.x, y - 0.5 * text.size.y);
            let mut painter = ui.painter();
            painter.fill(rect(area.min.x, y - 0.5, area.width(), 1.0), 0.0, s.separator());
            painter.text(at, &text, s.secondary());
        }
        for day in 1..usize::from(self.days) {
            let line = rect(table.x(day) - 0.5, area.min.y, 1.0, area.height());
            ui.painter().fill(line, 0.0, s.separator());
        }
    }

    /// Takes clicks on free places.
    fn show_days(&self, ui: &mut Ui, id: Id, table: &Table) -> Option<WeekClick> {
        let mut clicked = None;
        for day in 0..usize::from(self.days) {
            let place = rect(table.x(day), table.area.min.y, table.day, table.area.height());
            let r = ui.interact(id.with(("day", day)), place, Sense::Click);
            if let Some(p) = r.pointer.filter(|_| r.clicked) {
                clicked = Some(WeekClick::Free(self.date(day), table.time(p.y)));
            }
        }
        clicked
    }

    fn show_events(&self, ui: &mut Ui, id: Id, table: &Table) -> Option<WeekClick> {
        const GAP: f32 = 2.0;
        let mut clicked = None;
        for day in 0..usize::from(self.days) {
            let date = self.date(day);
            let here: Vec<_> =
                self.events.iter().enumerate().filter(|(_, e)| e.date == date).collect();
            let times: Vec<_> = here.iter().map(|(_, e)| e.from..e.end()).collect();
            for ((i, event), (lane, lanes)) in here.into_iter().zip(lanes(&times)) {
                let width = (table.day - 2.0 * GAP) / lanes as f32;
                let left = table.x(day) + GAP + width * lane as f32;
                let (top, end) = (table.y(event.from), table.y(event.end()));
                let place =
                    rect(left, top + 1.0, (width - 1.0).max(1.0), (end - top - 2.0).max(4.0));
                if self.show_event(ui, id.with(("event", i)), event, place).clicked {
                    clicked = Some(WeekClick::Event(i));
                }
            }
        }
        clicked
    }

    fn show_event(&self, ui: &mut Ui, id: Id, event: &Event<'_>, place: Rect) -> Response {
        const BAR: f32 = 3.0;
        const PADDING: f32 = 4.0;
        const LINE: f32 = 15.0;
        const LEAST_ROOM: f32 = 18.0;
        let r = ui.interact(id, place, Sense::Click);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let hover = fade(ui.ctx, id.with("hover"), r.hovered);
        let tint = event.color.unwrap_or(ui.ctx.theme.accent);
        let ink = readable(ui, tint);
        let corners = ui.ctx.theme.corners(6.0, place.size());
        // What is behind it shines through, but not so much that lines cross the words.
        let paper = if ui.surface.darkness > 0.5 { Color::gray(0.13) } else { Color::WHITE };
        let write = |m: u32| format!("{}:{:02}", m / 60, m % 60);
        let mut time = write(event.from);
        if event.to > event.from {
            time = format!("{time} – {}", write(event.to));
        }
        let room = place.width() - BAR - 2.0 * PADDING;
        let bold = semibold(12.0);
        // A name goes on in a second line where that is free.
        let lines = if place.height() < 2.0 * LINE + 2.0 * PADDING { 1 } else { 2 };
        let name = ui.layout_text(&event.name, &bold.max_lines(lines), Some(room.max(8.0)));
        let small = medium(11.0);
        let whole = ui.layout_text(&time, &small, None).size.x <= room;
        let time_here = if whole { time.clone() } else { write(event.from) };
        let below = [&*time_here, &*event.text].map(|t| one_line(ui, t, &small, room));
        // Less than a few letters say nothing.
        let readable_here = room >= LEAST_ROOM;

        let mut painter = ui.painter();
        painter.fill(place, corners, paper.lerp(tint, 0.18 + 0.10 * hover));
        let mut inside = painter.clipped(place);
        let bar = rect(place.min.x, place.min.y, BAR, place.height());
        inside.fill(bar, Corners::Round(0.5 * BAR), tint);
        let left = place.min.x + BAR + PADDING;
        // A short one has its name in the middle.
        let mut y = place.min.y + PADDING.min((0.5 * (place.height() - name.size.y)).max(-1.0));
        if readable_here {
            inside.text(vec2(left, y), &name, ink);
        }
        y += name.size.y + 1.0;
        for line in below.iter().filter(|_| readable_here) {
            if line.size.x > 0.0 && y + line.size.y <= place.max.y - 1.0 {
                inside.text(vec2(left, y), line, ink.fade(0.85));
                y += line.size.y;
            }
        }
        ui.focus_ring(id, place, corners);
        tooltip(ui, &r, &joined([&event.name, &time, &event.text]));
        let names = self.calendar_names(ui);
        ui.describe(|| {
            let date = say(&names, event.date, &names.months);
            AccessNode::new(id, Role::Button, place, &*event.name).value(joined([
                &date,
                &time,
                &event.text,
            ]))
        });
        r
    }

    /// Draws a line at the time that it is now.
    fn draw_now(&self, ui: &mut Ui, table: &Table) {
        const DOT: f32 = 8.0;
        let Some((date, time)) = self.now else { return };
        let day = date.days() - self.first.days();
        let hour = f32::from(time.hour()) + f32::from(time.minute()) / 60.0;
        let hours = f32::from(table.first_hour)
            ..=f32::from(table.first_hour) + table.area.height() / table.hour;
        if !(0..i64::from(self.days)).contains(&day) || !hours.contains(&hour) {
            return;
        }
        let (x, y) = (table.x(day as usize), table.y(minutes(time)));
        let color = ui.ctx.theme.danger;
        let dot = Rect::from_center_size(vec2(x, y), Vec2::splat(DOT));
        let mut painter = ui.painter();
        painter.fill(rect(x, y - 0.75, table.day, 1.5), 0.0, color);
        painter.fill(dot, Corners::Capsule, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_happens_at_the_same_time_is_beside_each_other() {
        assert_eq!(lanes(&[]), []);
        assert_eq!(lanes(&[60..120, 120..180]), [(0, 1), (0, 1)], "one after the other");
        assert_eq!(lanes(&[60..120, 90..180]), [(0, 2), (1, 2)]);
        // The third one goes where the first one is over, and belongs to both.
        assert_eq!(lanes(&[60..90, 60..180, 100..120, 200..220]), [(1, 2), (0, 2), (1, 2), (0, 1)]);
        let many: Vec<_> = (0..30).map(|i| i * 7..i * 7 + 40).collect();
        let places = lanes(&many);
        for (i, a) in many.iter().enumerate() {
            assert!(places[i].0 < places[i].1);
            for (j, b) in many.iter().enumerate().skip(i + 1) {
                let meet = a.start < b.end && b.start < a.end;
                assert!(!meet || places[i].0 != places[j].0, "{i} covers {j}");
            }
        }
    }

    #[test]
    fn a_height_is_a_half_hour() {
        let area = rect(0.0, 100.0, 70.0, 400.0);
        let table = Table { area, day: 10.0, hour: 40.0, first_hour: 8 };
        let at = |y| table.time(y).to_string();
        assert_eq!(
            [at(100.0), at(119.0), at(121.0), at(9e9)],
            ["08:00", "08:00", "08:30", "23:30"]
        );
        assert_eq!([table.y(8 * 60), table.y(0), table.y(9 * 60 + 30)], [100.0, 100.0, 160.0]);
    }
}
