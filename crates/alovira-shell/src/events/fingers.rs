//! What one finger does, and what two do together.

use alovira_core::Vec2;
use alovira_core::input::{Event, Pinch, Touch};
use winit::event::TouchPhase;

/// The fingers on the screen.
#[derive(Debug, Default)]
pub(super) struct Fingers {
    /// Each with the place where it was seen last. A third one is not kept.
    on: Vec<(u64, Vec2)>,
    /// Two are on the screen, or were, and not all of them have gone. The one that is left does
    /// nothing then, so that nothing jumps or is clicked when a hand lifts.
    pinching: bool,
}

impl Fingers {
    pub(super) fn follow(
        &mut self,
        id: u64,
        phase: TouchPhase,
        p: Vec2,
        mut push: impl FnMut(Event),
    ) {
        let known = self.on.iter().position(|f| f.0 == id);
        match (phase, known) {
            (TouchPhase::Started, None) if self.on.len() < 2 => {
                if let [(_, first)] = self.on[..] {
                    if !self.pinching {
                        // It does not click or drag any more.
                        push(Event::Touch(Touch::Canceled, first));
                    }
                    self.pinching = true;
                } else {
                    push(Event::Touch(Touch::Down, p));
                }
                self.on.push((id, p));
            }
            (TouchPhase::Moved, Some(i)) => {
                let before = self.spread();
                self.on[i].1 = p;
                match (before, self.spread()) {
                    (Some(a), Some(b)) => push(Event::Pinch(Pinch {
                        center: b.0,
                        scale: b.1 / a.1,
                        moved: b.0 - a.0,
                    })),
                    _ if !self.pinching => push(Event::Touch(Touch::Moved, p)),
                    _ => {}
                }
            }
            (TouchPhase::Ended | TouchPhase::Cancelled, Some(i)) => {
                self.on.remove(i);
                if !self.pinching {
                    let ended = phase == TouchPhase::Ended;
                    push(Event::Touch(if ended { Touch::Up } else { Touch::Canceled }, p));
                }
                self.pinching &= !self.on.is_empty();
            }
            _ => {}
        }
    }

    /// The middle between two fingers, and how far apart they are.
    fn spread(&self) -> Option<(Vec2, f32)> {
        /// Closer ones would make everything huge with the smallest movement.
        const LEAST: f32 = 24.0;
        match self.on[..] {
            [(_, a), (_, b)] => Some(((a + b) * 0.5, a.distance(b).max(LEAST))),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alovira_core::vec2;
    use winit::event::TouchPhase::{Cancelled, Ended, Moved, Started};

    fn with(f: &mut Fingers, id: u64, phase: TouchPhase, x: f32) -> Vec<Event> {
        let mut new = Vec::new();
        f.follow(id, phase, vec2(x, 20.0), |e| new.push(e));
        new
    }

    #[test]
    fn one_finger_is_like_a_pointer() {
        let f = &mut Fingers::default();
        let one = |what, x| vec![Event::Touch(what, vec2(x, 20.0))];
        assert_eq!(with(f, 7, Started, 5.0), one(Touch::Down, 5.0));
        assert_eq!(with(f, 7, Moved, 6.0), one(Touch::Moved, 6.0));
        assert_eq!(with(f, 7, Ended, 7.0), one(Touch::Up, 7.0));
        assert_eq!(with(f, 7, Moved, 8.0), []);
        assert_eq!(with(f, 9, Started, 10.0), one(Touch::Down, 10.0));
        assert_eq!(with(f, 9, Cancelled, 10.0), one(Touch::Canceled, 10.0));
        assert_eq!(with(f, 9, Ended, 10.0), []);
    }

    #[test]
    fn two_fingers_pinch() {
        let f = &mut Fingers::default();
        with(f, 1, Started, 100.0);
        // The first one lets go of what it held.
        let let_go = vec![Event::Touch(Touch::Canceled, vec2(100.0, 20.0))];
        assert_eq!(with(f, 2, Started, 200.0), let_go);
        let pinch = |x, scale, moved| {
            let (center, moved) = (vec2(x, 20.0), vec2(moved, 0.0));
            vec![Event::Pinch(Pinch { center, scale, moved })]
        };
        assert_eq!(with(f, 2, Moved, 300.0), pinch(200.0, 2.0, 50.0));
        assert_eq!(with(f, 1, Moved, 200.0), pinch(250.0, 0.5, 50.0));
        // A third one changes nothing.
        assert_eq!(with(f, 3, Started, 400.0), []);
        assert_eq!(with(f, 3, Moved, 500.0), []);
        assert_eq!(with(f, 3, Ended, 500.0), []);
        // The one that is left does nothing, and another may come back.
        assert_eq!(with(f, 1, Ended, 200.0), []);
        assert_eq!(with(f, 2, Moved, 310.0), []);
        assert_eq!(with(f, 4, Started, 410.0), []);
        assert_eq!(with(f, 4, Moved, 510.0), pinch(410.0, 2.0, 50.0));
        assert_eq!(with(f, 4, Ended, 510.0), []);
        assert_eq!(with(f, 2, Ended, 310.0), []);
        assert_eq!(with(f, 5, Started, 1.0), vec![Event::Touch(Touch::Down, vec2(1.0, 20.0))]);
    }

    #[test]
    fn fingers_on_one_spot_do_not_explode() {
        let f = &mut Fingers::default();
        with(f, 1, Started, 100.0);
        with(f, 2, Started, 100.0);
        let new = with(f, 2, Moved, 101.0);
        assert!(matches!(new[..], [Event::Pinch(Pinch { scale: 1.0, .. })]));
    }
}
