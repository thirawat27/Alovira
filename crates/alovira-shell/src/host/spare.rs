//! When a program gives back memory that it does not use.

use crate::time::{Duration, Instant};

/// Most memory of a small program belongs to the driver of the graphics card, which fills it while
/// it starts and hardly looks at it again.
#[derive(Default)]
pub struct Spare {
    /// When the start is over, as soon as there is a picture.
    ready: Option<Instant>,
    /// Memory was given back after the start.
    started: bool,
    /// Memory was given back since nobody sees the program.
    hidden: bool,
}

impl Spare {
    /// How long after the first picture the start is over.
    const START: Duration = Duration::from_secs(4);

    /// Whether now is a good time to give memory back. `rests` means that no frame is needed, and
    /// `hidden` that no window can be seen.
    pub fn look(&mut self, now: Instant, rests: bool, hidden: bool) -> bool {
        let ready = *self.ready.get_or_insert(now + Self::START) <= now;
        let after_start = ready && rests && !self.started;
        let when_hidden = ready && hidden && !self.hidden;
        self.started |= after_start || when_hidden;
        self.hidden = hidden && (self.hidden || when_hidden);
        after_start || when_hidden
    }

    /// When to look again although nothing happens.
    pub fn wake_at(&self) -> Option<Instant> {
        self.ready.filter(|_| !self.started)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_goes_back_once_after_the_start_and_when_hidden() {
        let (mut s, start) = (Spare::default(), Instant::now());
        let at = |seconds| start + Duration::from_secs(seconds);
        assert_eq!(s.wake_at(), None, "there is no picture yet");
        assert!(!s.look(at(0), true, false));
        assert_eq!(s.wake_at(), Some(at(4)));
        assert!(!s.look(at(5), false, false), "not while something moves");
        assert!(s.look(at(6), true, false));
        assert_eq!(s.wake_at(), None);
        assert!(!s.look(at(7), true, false), "only once");
        for round in [10, 20] {
            assert!(s.look(at(round), true, true));
            assert!(!s.look(at(round + 1), true, true));
            assert!(!s.look(at(round + 2), false, false), "it is back");
        }
    }

    #[test]
    fn hidden_right_away() {
        let (mut s, start) = (Spare::default(), Instant::now());
        assert!(!s.look(start, true, true));
        assert!(s.look(start + Duration::from_secs(4), true, true));
        assert!(!s.look(start + Duration::from_secs(5), true, false), "that was the start too");
    }
}
