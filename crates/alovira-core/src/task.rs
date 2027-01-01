//! Slow work that the window does not wait for.

use std::any::type_name;
use std::fmt;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread;

use crate::Context;

type Work<T> = Box<dyn FnOnce() -> T + Send>;

enum State<T> {
    Idle,
    /// Another thread does it. It sends nothing if it fails.
    Away(Receiver<T>),
    /// There are no other threads. It waits until the frame after this one, which shows that
    /// something is going on.
    Here(Work<T>, u64),
    Done(T),
    Failed,
}

/// Slow work that is done while the window goes on, such as reading a large file.
///
/// Keep it with the state of the program, start it when something should happen, and ask for the
/// result in every frame:
///
/// ```
/// use alovira_core::{Task, Ui};
///
/// #[derive(Default)]
/// struct Report {
///     reading: Task<std::io::Result<String>>,
///     text: String,
/// }
///
/// fn report(ui: &mut Ui, r: &mut Report, open: bool) {
///     if open {
///         r.reading.start(ui.ctx, || std::fs::read_to_string("report.txt"));
///     }
///     if let Some(Ok(text)) = r.reading.take(ui.ctx) {
///         r.text = text;
///     }
///     if r.reading.is_running() {
///         // Show a spinner.
///     }
/// }
/// ```
///
/// A browser has no other threads. There the window does the work itself after it has drawn once,
/// and stands still until it is done. [`Headless`] does the same, so tests need not wait.
///
/// [`Headless`]: https://docs.rs/alovira/latest/alovira/struct.Headless.html
pub struct Task<T> {
    state: State<T>,
}

impl<T> Default for Task<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> fmt::Debug for Task<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let state = match self.state {
            State::Idle => "idle",
            State::Away(_) | State::Here(..) => "running",
            State::Done(_) => "done",
            State::Failed => "failed",
        };
        write!(f, "Task<{}>({state})", type_name::<T>())
    }
}

impl<T> Task<T> {
    /// A task with nothing to do yet.
    pub const fn new() -> Self {
        Self { state: State::Idle }
    }

    /// Whether the work goes on.
    pub fn is_running(&self) -> bool {
        matches!(self.state, State::Away(_) | State::Here(..))
    }

    /// Whether the work ended with a panic, so that there is no result. This stays until the next
    /// start. In a program that is built with `panic = "abort"` a panic ends everything instead.
    pub fn has_failed(&self) -> bool {
        matches!(self.state, State::Failed)
    }

    /// Forgets the work. What a thread has begun goes on to its end, but nobody gets the result.
    pub fn forget(&mut self) {
        self.state = State::Idle;
    }

    /// The result, once. Call it in every frame.
    pub fn take(&mut self, ctx: &mut Context) -> Option<T> {
        self.look(ctx);
        match std::mem::replace(&mut self.state, State::Idle) {
            State::Done(result) => Some(result),
            other => {
                self.state = other;
                None
            }
        }
    }

    fn look(&mut self, ctx: &mut Context) {
        match std::mem::replace(&mut self.state, State::Idle) {
            State::Away(from) => {
                self.state = match from.try_recv() {
                    Ok(result) => State::Done(result),
                    Err(TryRecvError::Empty) => State::Away(from),
                    Err(TryRecvError::Disconnected) => State::Failed,
                }
            }
            State::Here(work, since) if ctx.frame() > since + 1 => {
                self.state =
                    catch_unwind(AssertUnwindSafe(work)).map_or(State::Failed, State::Done);
            }
            other => self.state = other,
        }
        if matches!(self.state, State::Here(..)) {
            ctx.request_repaint();
        }
    }
}

impl<T: Send + 'static> Task<T> {
    /// Starts the work. If the one before still goes on, its result is forgotten.
    pub fn start(&mut self, ctx: &mut Context, work: impl FnOnce() -> T + Send + 'static) {
        // Only the window of a system has a waker.
        let waker = ctx.waker.clone().filter(|_| cfg!(not(target_family = "wasm")));
        let Some(waker) = waker else {
            self.state = State::Here(Box::new(work), ctx.frame());
            ctx.request_repaint();
            return;
        };
        let (done, from) = channel();
        let started = thread::Builder::new().name("alovira task".into()).spawn(move || {
            let result = catch_unwind(AssertUnwindSafe(work));
            if let Ok(result) = result {
                // Nobody waits for it after `forget`.
                _ = done.send(result);
            } else {
                drop(done);
            }
            waker.wake();
        });
        self.state = if started.is_ok() { State::Away(from) } else { State::Failed };
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::Sender;
    use std::time::Duration;

    use super::*;
    use crate::context::{Viewport, Waker};
    use crate::vec2;

    fn frame<R>(ctx: &mut Context, n: u32, f: impl Fn(&mut Context) -> R) -> R {
        let mut out = None;
        let view = Viewport::new(vec2(100.0, 100.0), 1.0);
        ctx.run(view, f64::from(n) / 60.0, [], |ctx| out = Some(f(ctx)));
        out.unwrap()
    }

    /// A context with a waker, and what it tells.
    fn awake() -> (Context, Receiver<()>) {
        let (tell, told) = channel();
        let tell = std::sync::Mutex::new(tell);
        let mut ctx = Context::default();
        ctx.waker = Some(Waker::new(move || _ = tell.lock().unwrap().send(())));
        (ctx, told)
    }

    const LONG: Duration = Duration::from_secs(20);

    #[test]
    fn a_thread_does_it_and_wakes_the_window() {
        let (mut ctx, told) = awake();
        let mut task = Task::new();
        assert!(!task.is_running() && task.take(&mut ctx).is_none());
        let (go, wait): (Sender<()>, _) = channel();
        task.start(&mut ctx, move || {
            wait.recv().unwrap();
            thread::current().id()
        });
        assert!(task.is_running() && task.take(&mut ctx).is_none());
        go.send(()).unwrap();
        told.recv_timeout(LONG).unwrap();
        let id = task.take(&mut ctx).expect("it is there when the window wakes");
        assert_ne!(id, thread::current().id());
        assert!(!task.is_running() && task.take(&mut ctx).is_none(), "only once");
    }

    #[test]
    fn a_new_start_forgets_the_old_work() {
        let (mut ctx, told) = awake();
        let mut task = Task::new();
        let (go, wait): (Sender<()>, _) = channel();
        task.start(&mut ctx, move || {
            _ = wait.recv();
            1
        });
        task.start(&mut ctx, || 2);
        told.recv_timeout(LONG).unwrap();
        go.send(()).unwrap();
        told.recv_timeout(LONG).unwrap();
        assert_eq!(task.take(&mut ctx), Some(2));
        task.start(&mut ctx, || 3);
        task.forget();
        told.recv_timeout(LONG).unwrap();
        assert!(!task.is_running() && task.take(&mut ctx).is_none());
    }

    #[test]
    fn a_panic_does_not_leave_it_running() {
        let (mut ctx, told) = awake();
        let mut task: Task<u8> = Task::new();
        task.start(&mut ctx, || panic!("this one is meant to be"));
        told.recv_timeout(LONG).unwrap();
        assert_eq!(task.take(&mut ctx), None);
        assert!(task.has_failed() && !task.is_running());
        task.start(&mut ctx, || 4);
        assert!(!task.has_failed());
        told.recv_timeout(LONG).unwrap();
        assert_eq!(task.take(&mut ctx), Some(4));
    }

    #[test]
    fn without_threads_one_frame_shows_that_it_runs() {
        let mut ctx = Context::default();
        let task = std::cell::RefCell::new(Task::new());
        frame(&mut ctx, 0, |ctx| task.borrow_mut().start(ctx, || 5));
        let mut seen = Vec::new();
        for n in 1..4 {
            seen.push(frame(&mut ctx, n, |ctx| {
                let mut task = task.borrow_mut();
                (task.take(ctx), task.is_running())
            }));
        }
        assert_eq!(seen, [(None, true), (Some(5), false), (None, false)]);
        frame(&mut ctx, 5, |ctx| task.borrow_mut().start(ctx, || panic!("meant to be")));
        for n in 6..8 {
            frame(&mut ctx, n, |ctx| assert_eq!(task.borrow_mut().take(ctx), None));
        }
        assert!(task.borrow().has_failed());
    }
}
