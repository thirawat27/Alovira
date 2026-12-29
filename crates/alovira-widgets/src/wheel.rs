//! A drum of options that turns, and the time picker made of it.

mod time;

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::spring::Spring;
use alovira_core::{
    Corners, Cursor, Insets, Mask, Motion, Outline, Rect, Response, Sense, Ui, Vec2, Widget, vec2,
};

pub use self::time::{Time, TimePicker};
use crate::numbers::Asked;
use crate::press::rubber;
use crate::util::{Text, medium, speed_by_hand};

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
            for (key, by) in [(Key::Up, -1), (Key::Down, 1), (Key::PageUp, -5), (Key::PageDown, 5)]
            {
                while ui.ctx.input.take_key(key) {
                    self.target = stops.limit(self.target + by);
                }
            }
            let start = self.target - self.target.rem_euclid(stops.count);
            for (key, to) in [(Key::Home, start), (Key::End, start + stops.count - 1)] {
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

impl State {
    /// A wheel that rests at an option.
    fn new(at: usize) -> Self {
        Self {
            pos: Spring::new(at as f32),
            target: at as i64,
            grab: 0.0,
            dragged: false,
            speed: 0.0,
            scrolled: 0.0,
        }
    }

    /// Follows the wheel of the mouse, from which small steps add up.
    fn scroll(&mut self, ui: &mut Ui, r: &Response, stops: Stops) {
        /// Points for one option.
        const STEP: f32 = 56.0;
        if ui.is_enabled() {
            let seen = r.rect.intersect(ui.clip());
            self.scrolled -= ui.ctx.wheel(r.id, seen, false, true).y / STEP;
        }
        self.target = stops.limit(self.target + self.scrolled.trunc() as i64);
        self.scrolled = self.scrolled.fract();
    }

    /// Turns on toward the option that it belongs to.
    fn settle(&mut self, ui: &mut Ui) {
        let motion = ui.ctx.motion(Motion::new(0.34, 0.88));
        if self.pos.step(self.target as f32, motion, ui.ctx.dt()) {
            ui.ctx.request_repaint();
        }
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
        let mut s = ui.ctx.try_get(id).unwrap_or(State::new(now));
        // The program may have picked another option, or changed how many there are.
        s.target = stops.closest(s.target, now as i64);
        s.scroll(ui, &r, stops);
        s.turn(ui, &r, stops);
        s.use_keys(ui, &r, stops);
        if !(r.held && s.dragged) {
            s.settle(ui);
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
