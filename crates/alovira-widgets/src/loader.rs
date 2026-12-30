//! Threads that prepare pictures while the window goes on.

use std::collections::HashMap;
use std::hash::Hash;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use alovira_core::context::Waker;
use alovira_core::{Context, ImageId};

/// Width, height and the pixels: 8 bit RGBA, row by row, not premultiplied.
pub(crate) type Pixels = (u32, u32, Vec<u8>);

/// Seconds until something that did not work is tried again.
const AGAIN: f64 = 15.0;

struct Queue<K> {
    /// What to do next is at the end.
    wanted: Vec<K>,
    stops: bool,
    waker: Option<Waker>,
}

struct Shared<K> {
    queue: Mutex<Queue<K>>,
    news: Condvar,
}

impl<K> Shared<K> {
    fn queue(&self) -> MutexGuard<'_, Queue<K>> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The side of a thread.
pub(crate) struct Desk<K> {
    shared: Arc<Shared<K>>,
    done: Sender<(K, Option<Pixels>)>,
    /// There is no other thread, so this one only does what waits, one picture at a time.
    alone: bool,
}

impl<K: Copy> Desk<K> {
    /// Does all work with this until nobody needs it any more.
    pub(crate) fn work(self, mut load: impl FnMut(K) -> Option<Pixels>) {
        loop {
            let mut queue = self.shared.queue();
            let next = loop {
                if queue.stops {
                    return;
                }
                if let Some(next) = queue.wanted.pop() {
                    break next;
                }
                if self.alone {
                    return;
                }
                queue = self.shared.news.wait(queue).unwrap_or_else(PoisonError::into_inner);
            };
            drop(queue);
            // Something wrong with one picture must not end the thread for the others.
            let made = catch_unwind(AssertUnwindSafe(|| load(next))).ok().flatten();
            if self.done.send((next, made)).is_err() {
                return;
            }
            let waker = self.shared.queue().waker.clone();
            if let Some(waker) = waker {
                waker.wake();
            }
            if self.alone {
                return;
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Entry {
    /// A thread has it, or will.
    Asked,
    /// It did not work at this time.
    Failed(f64),
    /// The picture, and the last frame that used it.
    Here(ImageId, u64),
}

/// Pictures by their keys, which come from other threads.
pub(crate) struct Loader<K> {
    shared: Arc<Shared<K>>,
    done: Receiver<(K, Option<Pixels>)>,
    entries: HashMap<K, Entry>,
    /// What this frame asked for, and which one that is.
    asked: Vec<K>,
    frame: u64,
    /// Pictures that are kept.
    most: usize,
    /// Prepares a picture on the thread of the window, where there are no others. `Desk::work` catches what
    /// goes wrong there, so the maps and files that have a loader stay safe to use after a panic.
    alone: Option<AssertUnwindSafe<Box<dyn Fn() + Send>>>,
}

impl<K: Copy + Eq + Hash + Send + 'static> Loader<K> {
    /// Starts some threads, each of which calls `run` once. A browser has none, and there the window
    /// itself prepares one picture after each frame.
    pub(crate) fn start(
        threads: usize,
        most: usize,
        run: impl Fn(Desk<K>) + Send + Sync + 'static,
    ) -> Self {
        let queue = Queue { wanted: Vec::new(), stops: false, waker: None };
        let shared = Arc::new(Shared { queue: Mutex::new(queue), news: Condvar::new() });
        let own = shared.clone();
        let (sender, done) = channel();
        let run = Arc::new(run);
        let desk = move |alone| Desk { shared: shared.clone(), done: sender.clone(), alone };
        let started = (0..threads).filter(|_| {
            let (desk, run) = (desk(false), run.clone());
            std::thread::Builder::new().spawn(move || run(desk)).is_ok()
        });
        let started = started.count();
        let work = move || run(desk(true));
        let alone = (started == 0).then(|| AssertUnwindSafe(Box::new(work) as Box<_>));
        Self {
            shared: own,
            done,
            entries: HashMap::new(),
            asked: Vec::new(),
            frame: 0,
            most,
            alone,
        }
    }

    /// Takes what is done, before anything is asked for in a frame.
    pub(crate) fn begin(&mut self, ctx: &mut Context) {
        self.frame = ctx.frame();
        self.asked.clear();
        while let Ok((key, made)) = self.done.try_recv() {
            let image = made.and_then(|(w, h, rgba)| ctx.add_image(w, h, rgba));
            let now = Entry::Failed(ctx.time());
            let entry = image.map_or(now, |id| Entry::Here(id, self.frame));
            if let Some(Entry::Here(old, _)) = self.entries.insert(key, entry) {
                ctx.remove_image(old);
            }
        }
    }

    /// The picture, or nothing until it is there. What is asked for first comes first.
    pub(crate) fn get(&mut self, ctx: &mut Context, key: K) -> Option<ImageId> {
        match self.entries.get_mut(&key) {
            Some(Entry::Here(id, used)) => {
                *used = self.frame;
                Some(*id)
            }
            Some(Entry::Failed(at)) if ctx.time() - *at < AGAIN => {
                let left = AGAIN - (ctx.time() - *at);
                ctx.request_repaint_after(Duration::from_secs_f64(left.max(0.0)));
                None
            }
            _ => {
                self.asked.push(key);
                None
            }
        }
    }

    /// The picture if it is there, without asking for it.
    pub(crate) fn peek(&mut self, key: K) -> Option<ImageId> {
        match self.entries.get_mut(&key) {
            Some(Entry::Here(id, used)) => {
                *used = self.frame;
                Some(*id)
            }
            _ => None,
        }
    }

    /// Hands over what is missing. What nobody asked for in this frame is left out, and the pictures
    /// that were not used for the longest time go.
    pub(crate) fn end(&mut self, ctx: &mut Context) {
        let mut queue = self.shared.queue();
        // Those that a thread works on are not in the queue any more, and stay as they are.
        for key in queue.wanted.drain(..) {
            self.entries.remove(&key);
        }
        for key in self.asked.drain(..).rev() {
            if !matches!(self.entries.get(&key), Some(Entry::Asked)) {
                self.entries.insert(key, Entry::Asked);
                queue.wanted.push(key);
            }
        }
        let new = !queue.wanted.is_empty();
        queue.waker.clone_from(&ctx.waker);
        drop(queue);
        if new {
            self.shared.news.notify_all();
            if let Some(work) = &self.alone {
                (work.0)();
            }
        }
        let here = |e: &Entry| if let Entry::Here(_, used) = e { Some(*used) } else { None };
        let mut used: Vec<(u64, K)> =
            self.entries.iter().filter_map(|(k, e)| Some((here(e)?, *k))).collect();
        let now = self.frame;
        if used.len() > self.most {
            used.sort_by_key(|u| u.0);
            let old = used.len() - self.most;
            for (_, key) in used.into_iter().take(old).take_while(|u| u.0 < now) {
                self.remove(ctx, key);
            }
        }
    }

    fn remove(&mut self, ctx: &mut Context, key: K) {
        if let Some(Entry::Here(id, _)) = self.entries.remove(&key) {
            ctx.remove_image(id);
        }
    }

    /// Whether a thread has something to do.
    pub(crate) fn is_busy(&self) -> bool {
        self.entries.values().any(|e| matches!(e, Entry::Asked))
    }

    /// Lets go of all pictures, to load them again.
    pub(crate) fn clear(&mut self, ctx: &mut Context) {
        let keys: Vec<K> = self.entries.keys().copied().collect();
        for key in keys {
            if !matches!(self.entries.get(&key), Some(Entry::Asked)) {
                self.remove(ctx, key);
                self.entries.remove(&key);
            }
        }
        ctx.request_repaint();
    }
}

impl<K> Drop for Loader<K> {
    fn drop(&mut self) {
        self.shared.queue().stops = true;
        self.shared.news.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use alovira_core::TextEngine;

    use super::*;

    #[test]
    fn without_threads_the_window_prepares_a_picture_after_each_frame() {
        let load = |k: u32| (k != 2).then(|| (1, 1, vec![k as u8; 4]));
        let mut l = Loader::start(0, 8, move |desk| desk.work(load));
        let mut ctx = Context::new(TextEngine::from_fonts([]));
        let mut frame = |l: &mut Loader<u32>| {
            l.begin(&mut ctx);
            let there = [1, 2, 3].map(|k| l.get(&mut ctx, k).is_some());
            l.end(&mut ctx);
            there
        };
        assert_eq!(frame(&mut l), [false; 3]);
        assert_eq!(frame(&mut l), [true, false, false], "what is asked for first comes first");
        assert_eq!(frame(&mut l), [true, false, false], "one that does not work holds nothing up");
        assert_eq!(frame(&mut l), [true, false, true]);
        assert!(!l.is_busy());
    }
}
