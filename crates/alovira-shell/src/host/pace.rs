//! When a window draws its next frame.

use std::time::{Duration, Instant};

use alovira_core::context::Repaint;

/// Decides when a frame is needed, and when the system is asked for a chance to draw it.
///
/// It never looks at the clock itself.
#[derive(Debug)]
pub struct Pace {
    /// A frame is needed.
    needed: bool,
    /// The system was asked for a chance to draw, and has not given one yet.
    waits: bool,
    /// When the program wants a frame, if nothing happens before.
    wake_at: Option<Instant>,
    /// No frame before this. Frames that are not shown do not wait for the screen, and would
    /// follow each other as fast as the processor can.
    rest_until: Option<Instant>,
}

impl Pace {
    /// A new window needs its first frame.
    pub fn new() -> Self {
        Self { needed: true, waits: false, wake_at: None, rest_until: None }
    }

    /// Something changed that a frame has to show.
    pub fn need(&mut self) {
        self.needed = true;
    }

    /// Like [`Pace::need`] when `changed`, and nothing otherwise.
    pub fn need_if(&mut self, changed: bool) {
        self.needed |= changed;
    }

    /// Whether a frame is needed.
    pub fn is_needed(&self) -> bool {
        self.needed
    }

    /// The program is run for a frame, which takes care of all that was asked for until now.
    pub fn describe(&mut self) {
        (self.needed, self.wake_at, self.rest_until) = (false, None, None);
    }

    /// Notes when the program wants its next frame, after one that began at `begin`.
    pub fn follow(&mut self, repaint: Repaint, begin: Instant) {
        match repaint {
            Repaint::Now => self.needed = true,
            // No clock reaches the end of time, so nothing waits for it.
            Repaint::After(wait) => self.wake_at = begin.checked_add(wait),
            Repaint::Wait => {}
        }
    }

    /// The frame that began at `begin` was not shown, so the screen does not hold back the next.
    pub fn rest(&mut self, begin: Instant, frame_time: Duration) {
        self.rest_until = Some(begin + frame_time);
    }

    /// Some time has passed.
    pub fn tick(&mut self, now: Instant) {
        if self.wake_at.is_some_and(|t| t <= now) {
            // Once is enough, even when nothing can be drawn for a while.
            (self.needed, self.wake_at) = (true, None);
        }
    }

    /// Whether to ask the system for a chance to draw. A window that nobody can see gets none,
    /// so asking for it would never end.
    pub fn ask(&mut self, now: Instant, can_draw: bool) -> bool {
        let ask = self.needed && can_draw && self.resting(now).is_none();
        self.waits |= ask;
        ask
    }

    /// Whether the system still owes a chance to draw.
    pub fn waits(&self) -> bool {
        self.waits
    }

    /// The system gives a chance to draw. Without being asked it does so because the window has
    /// lost its picture, or a part of it. Then this is `true`, and a frame is needed.
    pub fn has_lost_picture(&mut self) -> bool {
        self.needed |= !self.waits;
        !self.waits
    }

    /// The system gave a chance to draw.
    pub fn take_turn(&mut self) {
        self.waits = false;
    }

    /// When to look again if nothing happens before.
    pub fn next_look(&self, now: Instant) -> Option<Instant> {
        self.wake_at.into_iter().chain(self.resting(now)).min()
    }

    /// Until when a frame that is needed has to wait.
    fn resting(&self, now: Instant) -> Option<Instant> {
        self.rest_until.filter(|t| self.needed && *t > now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Duration = Duration::from_millis(16);

    /// A window that has drawn its first frame and has nothing to do.
    fn idle(now: Instant) -> Pace {
        let mut p = Pace::new();
        assert!(p.ask(now, true), "the first frame comes without asking");
        p.take_turn();
        p.describe();
        p.follow(Repaint::Wait, now);
        p
    }

    #[test]
    fn an_idle_window_asks_for_nothing() {
        let now = Instant::now();
        let mut p = idle(now);
        p.tick(now + Duration::from_secs(60));
        p.need_if(false);
        assert!(!p.is_needed() && !p.ask(now, true) && !p.waits());
        assert_eq!(p.next_look(now), None);
    }

    #[test]
    fn a_timed_frame_comes_once_and_not_early() {
        let now = Instant::now();
        let mut p = idle(now);
        let at = now + Duration::from_millis(500);
        p.follow(Repaint::After(Duration::from_millis(500)), now);
        assert_eq!(p.next_look(now), Some(at));
        p.tick(at - Duration::from_nanos(1));
        assert!(!p.ask(now, true), "it is too early");
        p.tick(at);
        assert!(p.ask(at, true));
        // Nothing keeps the loop awake when the window cannot draw for a while.
        assert_eq!(p.next_look(at), None);
    }

    #[test]
    fn a_frame_takes_care_of_an_older_wish() {
        let now = Instant::now();
        let mut p = idle(now);
        p.follow(Repaint::After(FRAME), now);
        p.need();
        p.describe();
        p.tick(now + FRAME);
        assert!(!p.is_needed());
    }

    #[test]
    fn frames_that_are_not_shown_keep_the_pace_of_the_screen() {
        let now = Instant::now();
        let mut p = idle(now);
        // Something moves, but the picture stays the same.
        p.rest(now, FRAME);
        p.follow(Repaint::Now, now);
        assert!(!p.ask(now, true) && !p.waits());
        assert_eq!(p.next_look(now), Some(now + FRAME));
        assert!(p.ask(now + FRAME, true));
        assert_eq!(p.next_look(now + FRAME), None);
    }

    #[test]
    fn a_rest_alone_wakes_nobody() {
        let now = Instant::now();
        let mut p = idle(now);
        p.rest(now, FRAME);
        assert_eq!(p.next_look(now), None);
    }

    #[test]
    fn the_earlier_of_two_times_counts() {
        let now = Instant::now();
        let mut p = idle(now);
        p.follow(Repaint::After(FRAME * 4), now);
        p.rest(now, FRAME);
        p.need();
        assert_eq!(p.next_look(now), Some(now + FRAME));
        p.follow(Repaint::After(FRAME / 2), now);
        assert_eq!(p.next_look(now), Some(now + FRAME / 2));
    }

    #[test]
    fn a_window_that_cannot_draw_keeps_its_wish_without_asking() {
        let now = Instant::now();
        let mut p = idle(now);
        p.need();
        assert!(!p.ask(now, false) && !p.waits());
        assert_eq!(p.next_look(now), None, "the loop would never rest");
        assert!(p.is_needed() && p.ask(now, true), "it draws as soon as it can");
    }

    #[test]
    fn a_turn_that_nobody_asked_for_means_a_lost_picture() {
        let now = Instant::now();
        let mut p = idle(now);
        p.need();
        assert!(p.ask(now, true) && !p.has_lost_picture(), "it asked for this one");
        p.take_turn();
        p.describe();
        assert!(p.has_lost_picture());
        p.take_turn();
        assert!(!p.ask(now, false), "it is minimized");
        assert!(p.ask(now, true), "the picture is still missing when it comes back");
    }

    #[test]
    fn it_waits_until_the_system_gives_a_turn() {
        let now = Instant::now();
        let mut p = idle(now);
        p.need();
        assert!(p.ask(now, true) && p.waits());
        assert!(!p.ask(now, false) && p.waits(), "it was hidden after it asked");
        p.take_turn();
        assert!(!p.waits() && p.is_needed(), "only a frame takes care of it");
    }

    #[test]
    fn a_wait_without_an_end_is_no_wait() {
        let now = Instant::now();
        let mut p = idle(now);
        p.follow(Repaint::After(Duration::MAX), now);
        assert_eq!(p.next_look(now), None);
        p.tick(now + Duration::from_secs(3600));
        assert!(!p.is_needed());
    }
}
