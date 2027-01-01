//! Takes changes of a program back.

use crate::context::Context;

/// Keeps what a program showed before, so that the user can go back with the usual keys: the command key and Z,
/// and with Shift or with Y to go forward again.
///
/// It compares the state after each frame, and keeps a copy of it for every step. One drag is one step, and so are
/// changes that follow each other within half a second. That suits plain data such as the cards of a board or the
/// shapes of a drawing. Put large things that never change into an [`Arc`](std::sync::Arc), so that a copy costs
/// nothing.
///
/// ```
/// use alovira_core::{History, Ui};
///
/// #[derive(Clone, Default, PartialEq)]
/// struct Drawing {
///     points: Vec<(f32, f32)>,
/// }
///
/// #[derive(Default)]
/// struct App {
///     drawing: Drawing,
///     history: History<Drawing>,
/// }
///
/// fn page(ui: &mut Ui, app: &mut App) {
///     // Show and change the drawing here. Fields of text take the keys first, because they come before.
///     app.history.follow(ui.ctx, &mut app.drawing);
/// }
/// ```
#[derive(Clone, Debug)]
pub struct History<T> {
    past: Vec<T>,
    future: Vec<T>,
    now: Option<T>,
    /// When the step that still goes on changed something last.
    open: Option<f64>,
    most: usize,
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self { past: Vec::new(), future: Vec::new(), now: None, open: None, most: 100 }
    }
}

impl<T> History<T> {
    /// Seconds without a change after which the next one is a step of its own.
    const PAUSE: f64 = 0.5;

    /// A history that knows nothing yet. It begins with the first state it sees.
    pub fn new() -> Self {
        Self::default()
    }

    /// How many steps are kept. A hundred are usual.
    pub fn most(mut self, steps: usize) -> Self {
        self.most = steps.max(1);
        self
    }

    /// Whether there is something to take back, for a button.
    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    /// Whether something was taken back that can come again.
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    /// Forgets everything, for example after another file was opened.
    pub fn clear(&mut self) {
        (self.now, self.open) = (None, None);
        self.past.clear();
        self.future.clear();
    }
}

impl<T: Clone + PartialEq> History<T> {
    /// Notes what changed in this frame, and does what the keys want. Call it once in every frame, after everything
    /// that changes the state. Returns whether it went back or forward.
    pub fn follow(&mut self, ctx: &mut Context, state: &mut T) -> bool {
        if ctx.input.pressed {
            self.open = None;
        }
        self.note(state, ctx.time(), ctx.input.down);
        if !ctx.has_keyboard() || !ctx.input.modifiers.command {
            return false;
        }
        let forward = ctx.input.modifiers.shift;
        let moved = if ctx.input.take_shortcut('z') {
            if forward { self.redo(state) } else { self.undo(state) }
        } else {
            ctx.input.take_shortcut('y') && self.redo(state)
        };
        if moved {
            // What was shown before is a frame behind.
            ctx.request_repaint();
        }
        moved
    }

    fn note(&mut self, state: &T, time: f64, down: bool) {
        if !down && self.open.is_some_and(|last| time - last > Self::PAUSE) {
            self.open = None;
        }
        if self.now.as_ref() == Some(state) {
            return;
        }
        let Some(before) = self.now.replace(state.clone()) else { return };
        if self.open.replace(time).is_none() {
            self.past.push(before);
            let extra = self.past.len().saturating_sub(self.most);
            self.past.drain(..extra);
        }
        self.future.clear();
    }

    /// Goes one step back. Returns whether there was one.
    pub fn undo(&mut self, state: &mut T) -> bool {
        self.open = None;
        let Some(before) = self.past.pop() else { return false };
        self.future.push(std::mem::replace(state, before));
        self.now = Some(state.clone());
        true
    }

    /// Goes forward again by one step. Returns whether there was one.
    pub fn redo(&mut self, state: &mut T) -> bool {
        self.open = None;
        let Some(after) = self.future.pop() else { return false };
        self.past.push(std::mem::replace(state, after));
        self.now = Some(state.clone());
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::Viewport;
    use crate::input::{Event, Key, Modifiers};
    use crate::vec2;

    struct Bench {
        ctx: Context,
        time: f64,
        value: i32,
        history: History<i32>,
    }

    impl Bench {
        fn new() -> Self {
            let (ctx, history) = (Context::default(), History::new().most(3));
            let mut new = Self { ctx, time: 0.0, value: 0, history };
            new.frame(0, []);
            new
        }

        fn frame(&mut self, value: i32, events: impl IntoIterator<Item = Event>) -> bool {
            self.time += 0.1;
            self.value = value;
            let (value, history) = (&mut self.value, &mut self.history);
            let view = Viewport::new(vec2(100.0, 100.0), 1.0);
            let mut moved = false;
            _ = self.ctx.run(view, self.time, events, |ctx| moved |= history.follow(ctx, value));
            moved
        }

        fn keys(&mut self, key: char, shift: bool) -> bool {
            let held = Modifiers { command: true, shift, ..Modifiers::default() };
            let moved =
                self.frame(self.value, [Event::Modifiers(held), Event::Key(Key::Char(key))]);
            self.frame(self.value, [Event::Modifiers(Modifiers::default())]);
            moved
        }
    }

    #[test]
    fn a_drag_is_one_step_and_a_pause_ends_one() {
        let mut b = Bench::new();
        b.frame(1, [Event::PointerDown]);
        for v in 2..20 {
            b.frame(v, []);
        }
        b.frame(20, [Event::PointerUp]);
        // The next press comes at once, and is a step of its own.
        b.frame(21, [Event::PointerDown]);
        b.frame(21, [Event::PointerUp]);
        assert!(b.keys('z', false) && b.value == 20);
        assert!(b.keys('z', false) && b.value == 0);
        assert!(!b.keys('z', false) && b.value == 0, "there is nothing before it");
        assert!(b.keys('y', false) && b.value == 20);
        assert!(b.keys('z', true) && b.value == 21);
        assert!(!b.history.can_redo());
    }

    #[test]
    fn something_new_ends_the_way_forward_and_old_steps_go() {
        let mut b = Bench::new();
        for v in 1..=5 {
            b.frame(v, []);
            (0..8).for_each(|_| _ = b.frame(v, []));
        }
        for v in [4, 3, 2] {
            assert!(b.keys('z', false) && b.value == v);
        }
        assert!(!b.history.can_undo(), "only three are kept");
        b.frame(9, []);
        assert!(!b.history.can_redo() && b.history.can_undo());
        b.history.clear();
        assert!(!b.history.can_undo());
    }
}
