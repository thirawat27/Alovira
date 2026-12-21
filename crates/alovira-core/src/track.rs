//! Motion along a path that is known beforehand, with a time for each part.
//!
//! A [`Spring`](crate::Spring) is better for whatever follows the user, because it can change its
//! mind on the way. A track is for what plays by itself: an entrance, a pulse, a hint.

use crate::color::Color;
use crate::geometry::{Rect, Vec2};

/// How something speeds up and slows down on its way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Easing {
    x: [f32; 2],
    y: [f32; 2],
}

impl Easing {
    /// The same speed all the way.
    pub const LINEAR: Self = Self::bezier(0.0, 0.0, 1.0, 1.0);
    /// Starts slowly. For what leaves.
    pub const IN: Self = Self::bezier(0.42, 0.0, 1.0, 1.0);
    /// Ends slowly. For what arrives.
    pub const OUT: Self = Self::bezier(0.0, 0.0, 0.58, 1.0);
    /// Starts and ends slowly. For what moves from one place to another.
    pub const IN_OUT: Self = Self::bezier(0.42, 0.0, 0.58, 1.0);
    /// Goes a little too far and comes back.
    pub const OVERSHOOT: Self = Self::bezier(0.34, 1.56, 0.64, 1.0);

    /// A curve with the two control points of `cubic-bezier` in CSS. The time of each stays
    /// between 0 and 1.
    pub const fn bezier(x1: f32, y1: f32, x2: f32, y2: f32) -> Self {
        Self { x: [x1.clamp(0.0, 1.0), x2.clamp(0.0, 1.0)], y: [y1, y2] }
    }

    /// How far it is, 0 to 1, after a part of the time, 0 to 1.
    pub fn at(self, time: f32) -> f32 {
        if time.is_nan() || time <= 0.0 {
            return 0.0;
        }
        if time >= 1.0 {
            return 1.0;
        }
        if self == Self::LINEAR {
            return time;
        }
        let curve = |[a, b]: [f32; 2], t: f32| {
            let s = 1.0 - t;
            3.0 * s * s * t * a + 3.0 * s * t * t * b + t * t * t
        };
        // The time only ever grows along the curve, so halving always finds it.
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..20 {
            let middle = (low + high) * 0.5;
            if curve(self.x, middle) < time { low = middle } else { high = middle }
        }
        curve(self.y, (low + high) * 0.5)
    }
}

/// What can be between two values.
pub trait Blend: Copy {
    /// The value at `t` on the way to `other`. `t` can lie a little outside of 0 to 1.
    fn blend(self, other: Self, t: f32) -> Self;
}

impl Blend for f32 {
    fn blend(self, other: Self, t: f32) -> Self {
        self + (other - self) * t
    }
}

impl Blend for Vec2 {
    fn blend(self, other: Self, t: f32) -> Self {
        self.lerp(other, t)
    }
}

impl Blend for Rect {
    fn blend(self, other: Self, t: f32) -> Self {
        self.lerp(other, t)
    }
}

impl Blend for Color {
    fn blend(self, other: Self, t: f32) -> Self {
        self.lerp(other, t.clamp(0.0, 1.0))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Step<T> {
    to: T,
    seconds: f64,
    easing: Easing,
    /// Nothing changes during it, so the window can sleep.
    waits: bool,
}

/// Values and the time from each to the next. [`Context::play`](crate::Context::play) plays it.
///
/// ```
/// use alovira_core::{Easing, Track};
///
/// // Appears, stays for a second and fades away.
/// let hint = Track::new(0.0)
///     .to(1.0, 0.2, Easing::OUT)
///     .wait(1.0)
///     .to(0.0, 0.4, Easing::IN);
/// assert_eq!(hint.at(0.7), 1.0);
/// assert_eq!(hint.duration(), 1.6);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Track<T> {
    start: T,
    steps: Vec<Step<T>>,
    delay: f64,
    /// Nothing goes on forever.
    runs: Option<u32>,
    mirrored: bool,
}

/// Seconds that can be counted with. Rounded, because `0.2` is not quite `0.2` in an `f32`.
fn seconds(s: f32) -> f64 {
    if s.is_finite() { (f64::from(s.max(0.0)) * 1e6).round() / 1e6 } else { 0.0 }
}

impl<T: Blend> Track<T> {
    /// A track that starts with this value.
    pub const fn new(start: T) -> Self {
        Self { start, steps: Vec::new(), delay: 0.0, runs: Some(1), mirrored: false }
    }

    /// Goes on to another value. It jumps there if the time is zero.
    pub fn to(mut self, value: T, time: f32, easing: Easing) -> Self {
        self.steps.push(Step { to: value, seconds: seconds(time), easing, waits: false });
        self
    }

    /// Stays where it is.
    pub fn wait(mut self, time: f32) -> Self {
        let (to, easing) = (self.last(), Easing::LINEAR);
        self.steps.push(Step { to, seconds: seconds(time), easing, waits: true });
        self
    }

    /// Starts later, and only once if it repeats. Give each thing of a group a little more to let
    /// them come one after the other.
    pub fn delay(mut self, time: f32) -> Self {
        self.delay = seconds(time);
        self
    }

    /// Runs this many times.
    pub fn repeat(mut self, times: u32) -> Self {
        self.runs = Some(times.max(1));
        self
    }

    /// Runs until it is not shown any more.
    pub fn forever(mut self) -> Self {
        self.runs = None;
        self
    }

    /// Goes back the same way every second time, instead of jumping to the start.
    pub fn back_and_forth(mut self) -> Self {
        self.mirrored = true;
        self
    }

    fn last(&self) -> T {
        self.steps.last().map_or(self.start, |s| s.to)
    }

    /// Seconds of one run, without the delay.
    pub fn duration(&self) -> f64 {
        self.steps.iter().map(|s| s.seconds).sum()
    }

    /// Seconds until everything is over, or nothing if it goes on forever.
    pub fn total(&self) -> Option<f64> {
        let one = self.duration();
        // Without any time there is nothing to repeat.
        if one <= 0.0 {
            return Some(self.delay);
        }
        self.runs.map(|n| self.delay + one * f64::from(n))
    }

    /// The value that is left when it is over. One that goes on forever has that of its first run.
    pub fn end(&self) -> T {
        let back = self.mirrored && self.runs.is_some_and(|n| n % 2 == 0);
        if back { self.start } else { self.last() }
    }

    /// The value after some seconds.
    pub fn at(&self, time: f64) -> T {
        self.look(time).0
    }

    /// The value after some seconds, and for how many more it stays the same.
    pub(crate) fn look(&self, time: f64) -> (T, f64) {
        if self.total().is_some_and(|end| time >= end) {
            return (self.end(), f64::INFINITY);
        }
        let t = time - self.delay;
        if !t.is_finite() || t < 0.0 {
            return (self.start, (-t).max(0.0));
        }
        let one = self.duration();
        let (run, mut t) = ((t / one).floor(), t % one);
        let back = self.mirrored && run % 2.0 == 1.0;
        if back {
            t = one - t;
        }
        let mut from = self.start;
        for s in &self.steps {
            if t < s.seconds || (back && t <= s.seconds) {
                let still = match (s.waits, back) {
                    (false, _) => 0.0,
                    (true, false) => s.seconds - t,
                    (true, true) => t,
                };
                let k = if s.seconds > 0.0 { t / s.seconds } else { 1.0 };
                return (from.blend(s.to, s.easing.at(k as f32)), still);
            }
            t -= s.seconds;
            from = s.to;
        }
        (from, 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::vec2;

    #[test]
    fn curves_start_and_end_where_they_should() {
        use Easing as E;
        for e in [E::LINEAR, E::IN, E::OUT, E::IN_OUT, E::OVERSHOOT, E::bezier(9.0, 0.0, -9.0, 1.0)]
        {
            assert_eq!((e.at(0.0), e.at(1.0)), (0.0, 1.0));
            assert_eq!((e.at(-5.0), e.at(5.0), e.at(f32::NAN)), (0.0, 1.0, 0.0));
            assert!(e.at(0.001).abs() < 0.02 && (e.at(0.999) - 1.0).abs() < 0.02, "{e:?}");
        }
        // Numbers of `cubic-bezier` in browsers.
        assert!((E::IN.at(0.5) - 0.315).abs() < 0.002, "{}", E::IN.at(0.5));
        assert!((E::OUT.at(0.5) - 0.685).abs() < 0.002);
        assert!((E::IN_OUT.at(0.5) - 0.5).abs() < 0.002);
        assert!((1..100).any(|i| E::OVERSHOOT.at(i as f32 / 100.0) > 1.05));
    }

    #[test]
    fn goes_from_value_to_value() {
        let t = Track::new(10.0)
            .delay(1.0)
            .to(20.0, 2.0, Easing::LINEAR)
            .wait(1.0)
            .to(0.0, 0.0, Easing::LINEAR)
            .to(5.0, 1.0, Easing::LINEAR);
        let seen: Vec<f32> =
            [-1.0, 0.5, 1.0, 2.0, 3.5, 4.0, 4.5, 5.0, 99.0].map(|s| t.at(s)).to_vec();
        assert_eq!(seen, [10.0, 10.0, 10.0, 15.0, 20.0, 0.0, 2.5, 5.0, 5.0]);
        assert_eq!((t.duration(), t.total(), t.end()), (4.0, Some(5.0), 5.0));
        assert_eq!(t.look(3.25).1, 0.75, "it waits");
        assert_eq!(t.look(0.25).1, 0.75, "it has not started");
        assert_eq!(t.look(2.0).1, 0.0);
    }

    #[test]
    fn repeats_and_turns_around() {
        let t = Track::new(0.0).to(1.0, 1.0, Easing::LINEAR).wait(1.0);
        let run = |t: &Track<f32>, at: &[f64]| at.iter().map(|s| t.at(*s)).collect::<Vec<_>>();
        let at = [0.5, 1.5, 2.5, 3.5, 4.0, 4.5];
        assert_eq!(run(&t.clone().repeat(2), &at), [0.5, 1.0, 0.5, 1.0, 1.0, 1.0]);
        assert_eq!(run(&t.clone().forever(), &at), [0.5, 1.0, 0.5, 1.0, 0.0, 0.5]);
        let both = t.clone().repeat(2).back_and_forth();
        assert_eq!(run(&both, &at), [0.5, 1.0, 1.0, 0.5, 0.0, 0.0]);
        assert_eq!(both.look(2.25).1, 0.75, "it waits on the way back as well");
        assert_eq!(t.clone().forever().total(), None);
        assert_eq!(t.repeat(0).total(), Some(2.0), "once is the least");
        let week = 7.0 * 24.0 * 3600.0;
        let pulse = Track::new(0.0).to(1.0, 0.7, Easing::LINEAR).forever();
        assert!((pulse.at(week + 0.1) - pulse.at(week) - 0.1 / 0.7).abs() < 1e-3);
    }

    #[test]
    fn survives_odd_numbers() {
        let empty = Track::new(3.0);
        let stuck = Track::new(1.0).to(2.0, 0.0, Easing::IN).forever();
        let odd = Track::new(1.0).to(2.0, f32::NAN, Easing::IN).wait(-4.0).delay(f32::INFINITY);
        for time in [f64::NAN, f64::NEG_INFINITY, -1.0, 0.0, 1.0, 1e300, f64::INFINITY] {
            assert_eq!(empty.at(time), 3.0);
            assert!([1.0, 2.0].contains(&stuck.at(time)), "{time}");
            assert!([1.0, 2.0].contains(&odd.at(time)), "{time}");
            let long = Track::new(0.0).to(1.0, 0.3, Easing::IN).forever().at(time);
            assert!((0.0..=1.0).contains(&long), "{time} gave {long}");
        }
        assert_eq!(stuck.at(0.0), 2.0, "it cannot go on forever without any time");
    }

    #[test]
    fn blends_places_and_colors() {
        let t = Track::new(Color::RED).to(Color::BLUE, 1.0, Easing::OVERSHOOT);
        for i in 0..=100 {
            let c = t.at(f64::from(i) / 100.0).to_array();
            assert!(c.iter().all(|v| (0.0..=1.0).contains(v)), "{c:?}");
        }
        let t = Track::new(Vec2::ZERO).to(vec2(4.0, 8.0), 1.0, Easing::LINEAR);
        assert_eq!(t.at(0.5), vec2(2.0, 4.0));
    }
}
