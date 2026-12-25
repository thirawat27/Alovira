//! What moves from one frame to the next.

use std::time::Duration;

use super::Context;
use crate::color::Color;
use crate::geometry::{Rect, Vec2};
use crate::id::Id;
use crate::spring::{Motion, Spring, SpringRect, SpringVec2};
use crate::track::{Blend, Track};

/// Where a [`Track`] is.
#[derive(Clone, Copy)]
struct Playing {
    seconds: f64,
    /// Time and number of the frame that showed it last.
    time: f64,
    frame: u64,
    /// No frame was asked for right after that one.
    asleep: bool,
    running: bool,
}

#[derive(Clone, Copy)]
pub(super) struct Morph {
    pub(super) view: Id,
    pub(super) spring: SpringRect,
    pub(super) target: Rect,
    pub(super) moving: bool,
    pub(super) frame: u64,
}

impl Context {
    /// The motion to use instead of this one, see [`Theme::motion`](crate::Theme::motion).
    pub fn motion(&self, m: Motion) -> Motion {
        self.theme.motion(m)
    }

    /// A number that follows `target`. It starts at the target the first time.
    pub fn animate(&mut self, id: Id, target: f32, motion: Motion) -> f32 {
        self.animate_within(id, target, motion, Spring::PRECISION)
    }

    /// Like [`Context::animate`], resting once the motion left is within `precision`.
    pub fn animate_within(&mut self, id: Id, target: f32, motion: Motion, precision: f32) -> f32 {
        let mut s = self.try_get::<Spring>(id).unwrap_or(Spring::new(target));
        if s.step_within(target, self.motion(motion), self.dt, precision) {
            self.request_repaint();
        }
        self.set(id, s);
        s.value
    }

    /// A point that follows `target`.
    pub fn animate_vec2(&mut self, id: Id, target: Vec2, motion: Motion) -> Vec2 {
        let mut s = self.try_get::<SpringVec2>(id).unwrap_or(SpringVec2::new(target));
        if s.step(target, self.motion(motion), self.dt) {
            self.request_repaint();
        }
        self.set(id, s);
        s.value()
    }

    /// A rectangle that follows `target`.
    pub fn animate_rect(&mut self, id: Id, target: Rect, motion: Motion) -> Rect {
        let center = self.animate_vec2(id.with("center"), target.center(), motion);
        let size = self.animate_vec2(id.with("size"), target.size(), motion);
        Rect::from_center_size(center, size.max(Vec2::ZERO))
    }

    /// A color that follows `target`.
    pub fn animate_color(&mut self, id: Id, target: Color, motion: Motion) -> Color {
        // Opacity weighs the colors, so something transparent adds no tint on the way.
        let k = target.a;
        let goal = [target.r * k, target.g * k, target.b * k, k];
        let mut parts = self.try_get(id).unwrap_or(goal.map(Spring::new));
        let (motion, dt) = (self.motion(motion), self.dt);
        let mut moving = false;
        for (part, goal) in parts.iter_mut().zip(goal) {
            moving |= part.step(goal, motion, dt);
        }
        self.set(id, parts);
        if !moving {
            return target;
        }
        self.request_repaint();
        let [r, g, b, a] = parts.map(|s| s.value);
        let part = |v: f32| if a > 0.0 { (v / a).clamp(0.0, 1.0) } else { 0.0 };
        Color::rgba(part(r), part(g), part(b), a.clamp(0.0, 1.0))
    }

    /// Plays a track and returns its value for this frame. It starts when it is shown for the first
    /// time, and again when it comes back after a frame without it.
    ///
    /// With [`Theme::reduce_motion`](crate::Theme::reduce_motion) it is over at once. Use
    /// [`Track::at`] with [`Context::time`] for what has to move even then.
    pub fn play<T: Blend>(&mut self, id: Id, track: &Track<T>) -> T {
        if self.is_hidden() {
            // It waits until somebody sees it.
            return if self.theme.reduce_motion { track.end() } else { track.at(0.0) };
        }
        let before = self.try_get::<Playing>(id).filter(|p| p.frame + 1 >= self.frame);
        let mut p = before.unwrap_or(Playing {
            seconds: 0.0,
            time: self.time,
            frame: self.frame,
            asleep: false,
            running: true,
        });
        if p.frame != self.frame {
            let passed = if p.asleep { self.time - p.time } else { f64::from(self.dt) };
            p.seconds += passed.max(0.0) * f64::from(self.theme.speed());
        }
        if self.theme.reduce_motion {
            p.seconds = track.total().unwrap_or(p.seconds);
        }
        let (mut value, still) = track.look(p.seconds);
        p.running = still != f64::INFINITY && !self.theme.reduce_motion;
        if self.theme.reduce_motion {
            value = track.end();
        }
        // Nothing has to be drawn while it waits.
        p.asleep = p.running && still > 0.1;
        if p.asleep {
            let wait = still / f64::from(self.theme.speed());
            // Something that long is not worth waking up for precisely.
            self.request_repaint_after(Duration::from_secs_f64(wait.min(3600.0)));
        } else if p.running {
            self.request_repaint();
        }
        (p.frame, p.time) = (self.frame, self.time);
        self.set(id, p);
        value
    }

    /// Lets a track start again.
    pub fn replay(&mut self, id: Id) {
        self.take::<Playing>(id);
        self.request_repaint();
    }

    /// Whether a track has not come to its end.
    pub fn is_playing(&mut self, id: Id) -> bool {
        self.try_get::<Playing>(id).is_some_and(|p| p.running && p.frame + 1 >= self.frame)
    }

    /// Moves something from the view that showed it to the view that shows it now, such as a
    /// cover that grows from a grid into a page. Returns where to draw it.
    pub fn morph(
        &mut self,
        key: impl std::hash::Hash,
        view: impl std::hash::Hash,
        r: Rect,
    ) -> Rect {
        if self.is_hidden() {
            return r;
        }
        let (key, view) = (Id::new(key), Id::new(view));
        let (dt, frame) = (self.dt, self.frame);
        let center = self.motion(Motion::new(0.38, 0.86));
        let size = self.motion(Motion::new(0.38, 0.94));
        let m = self.morphs.entry(key).or_insert(Morph {
            view,
            spring: SpringRect::new(r),
            target: r,
            moving: false,
            frame,
        });
        m.frame = frame;
        if m.view != view {
            m.view = view;
            m.moving = true;
        } else {
            // The target may move on the way, for example while the page scrolls.
            let d = r.center() - m.target.center();
            m.spring.center.x.value += d.x;
            m.spring.center.y.value += d.y;
        }
        m.target = r;
        if !m.moving {
            m.spring = SpringRect::new(r);
            return r;
        }
        m.moving = m.spring.step(r, center, size, dt) || dt == 0.0;
        let now = m.spring.value();
        self.request_repaint();
        now
    }

    /// Whether something is on its way between two views.
    pub fn is_morphing(&self, key: impl std::hash::Hash) -> bool {
        self.morphs.get(&Id::new(key)).is_some_and(|m| m.moving)
    }
}
