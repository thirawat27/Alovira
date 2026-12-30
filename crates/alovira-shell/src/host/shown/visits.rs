//! Does what agents want of a window.

use std::collections::VecDeque;

use super::frames::Frame;
use super::{Common, Shown};
use crate::Program;
use crate::mcp::{Ask, Finish, Sight, Visit, describe};
use crate::time::{Duration, Instant};

/// The wishes of agents, one after the other.
#[derive(Default)]
pub(super) struct Visits {
    all: VecDeque<Visit>,
    /// When to run a frame without the system, which does not ask a window that nobody can see.
    due: Option<Instant>,
}

impl Visits {
    /// How long the system may take to ask for the next frame.
    const PATIENCE: Duration = Duration::from_millis(100);
    /// Time between frames that nobody sees.
    const FRAME: Duration = Duration::from_millis(16);

    pub fn due(&self) -> Option<Instant> {
        self.due
    }
}

impl Shown {
    /// Takes the wish of an agent.
    pub fn welcome(&mut self, ask: Ask) {
        self.visits.all.push_back(Visit::new(ask));
        self.visits.due.get_or_insert(Instant::now() + Visits::PATIENCE);
        self.pace.need();
    }

    /// Whether an agent waits for a frame that the system does not ask for.
    pub fn is_overdue(&self, now: Instant) -> bool {
        self.open.is_some() && self.visits.due.is_some_and(|t| t <= now)
    }

    /// Does the next step for an agent before a frame.
    pub(super) fn act(&mut self) {
        let now = Instant::now();
        self.visits.all.retain(|v| !v.is_too_late(now));
        if self.visits.all.is_empty() {
            self.visits.due = None;
        }
        if let Some(visit) = self.visits.all.front_mut() {
            self.ctx.set_accessibility(true);
            visit.next().into_iter().for_each(|e| self.events.push((e, now)));
        }
    }

    /// Looks at a frame for the agent, and answers when it was the last one.
    pub(super) fn follow_visit(&mut self, c: &Common<impl Program>, frame: &Frame, seen: bool) {
        let Some(visit) = self.visits.all.front_mut() else { return };
        let (now, size) = ((frame.begin - self.start).as_secs_f64(), frame.viewport.size);
        if let Some(finish) = visit.follow(&frame.out, frame.viewport, now) {
            let answer = finish.and_then(|finish| match finish {
                Finish::Describe => {
                    let here = self.ctx.window();
                    let others: Vec<_> = c.names.iter().filter(|n| *n != here).cloned().collect();
                    let (title, dark) = (&self.options.title, self.ctx.theme.dark);
                    Ok(Sight::Text(describe(title, dark, &others, &frame.out, size)))
                }
                Finish::Shoot(scale) => {
                    let picture = self.picture.as_mut().ok_or("The graphics card is gone.")?;
                    let text = &mut self.ctx.text;
                    Ok(Sight::Picture(picture.shoot((size, scale), &frame.out, text)))
                }
            });
            if let Some(visit) = self.visits.all.pop_front() {
                visit.answer(answer);
            }
        }
        let wait = if seen { Visits::PATIENCE } else { Visits::FRAME };
        self.visits.due = (!self.visits.all.is_empty()).then(|| Instant::now() + wait);
        self.pace.need();
    }
}
