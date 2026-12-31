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

/// What a thread made for a key, in which round.
struct Made<K> {
    key: K,
    round: u32,
    pixels: Option<Pixels>,
}

/// Seconds until something that did not work is tried again.
const AGAIN: f64 = 15.0;

struct Queue<K> {
    /// What to do next is at the end.
    wanted: Vec<K>,
    stops: bool,
    /// How often everything was let go of. What was asked for before is not wanted any more.
    round: u32,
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
    done: Sender<Made<K>>,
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
            let round = queue.round;
            drop(queue);
            // Something wrong with one picture must not end the thread for the others.
            let made = catch_unwind(AssertUnwindSafe(|| load(next))).ok().flatten();
            if self.done.send(Made { key: next, round, pixels: made }).is_err() {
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
    /// The picture, the last frame that used it, and how many bytes it has.
    Here(ImageId, u64, usize),
}

/// Pictures by their keys, which come from other threads.
pub(crate) struct Loader<K> {
    shared: Arc<Shared<K>>,
    done: Receiver<Made<K>>,
    entries: HashMap<K, Entry>,
    /// What this frame asked for, and which one that is.
    asked: Vec<K>,
    frame: u64,
    /// Pictures that are kept, and their bytes.
    most: usize,
    room: usize,
    /// Prepares a picture on the thread of the window, where there are no others. `Desk::work` catches what
    /// goes wrong there, so the maps and files that have a loader stay safe to use after a panic.
    alone: Option<AssertUnwindSafe<Box<dyn Fn() + Send>>>,
}

impl<K: Copy + Eq + Hash + Send + 'static> Loader<K> {
    /// Starts some threads, each of which calls `run` once. A browser has none, and there the window
    /// itself prepares one picture after each frame. So many pictures are kept, and so many bytes of them,
    /// but always those that are in sight.
    pub(crate) fn start(
        threads: usize,
        (most, room): (usize, usize),
        run: impl Fn(Desk<K>) + Send + Sync + 'static,
    ) -> Self {
        let queue = Queue { wanted: Vec::new(), stops: false, round: 0, waker: None };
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
            room,
            alone,
        }
    }

    /// Takes what is done, before anything is asked for in a frame.
    pub(crate) fn begin(&mut self, ctx: &mut Context) {
        self.frame = ctx.frame();
        self.asked.clear();
        let now = self.shared.queue().round;
        while let Ok(Made { key, round, pixels }) = self.done.try_recv() {
            if round != now {
                continue;
            }
            let bytes = pixels.as_ref().map_or(0, |p| p.2.len());
            let image = pixels.and_then(|(w, h, rgba)| ctx.add_image(w, h, rgba));
            let failed = Entry::Failed(ctx.time());
            let entry = image.map_or(failed, |id| Entry::Here(id, self.frame, bytes));
            if let Some(Entry::Here(old, ..)) = self.entries.insert(key, entry) {
                ctx.remove_image(old);
            }
        }
    }

    /// The picture, or nothing until it is there. What is asked for first comes first.
    pub(crate) fn get(&mut self, ctx: &mut Context, key: K) -> Option<ImageId> {
        match self.entries.get_mut(&key) {
            Some(Entry::Here(id, used, _)) => {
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
            Some(Entry::Here(id, used, _)) => {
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
        // Later nothing depends on them any more.
        let time = ctx.time();
        self.entries.retain(|_, e| !matches!(e, Entry::Failed(at) if time - *at >= AGAIN));
        let here = |(key, e): (&K, &Entry)| match e {
            Entry::Here(_, used, bytes) => Some((*used, *bytes, *key)),
            _ => None,
        };
        let mut kept: Vec<(u64, usize, K)> = self.entries.iter().filter_map(here).collect();
        let (mut count, mut bytes) = (kept.len(), kept.iter().map(|k| k.1).sum::<usize>());
        if count > self.most || bytes > self.room {
            kept.sort_by_key(|k| k.0);
            for (used, size, key) in kept {
                if used >= self.frame || (count <= self.most && bytes <= self.room) {
                    break;
                }
                self.remove(ctx, key);
                (count, bytes) = (count - 1, bytes - size);
            }
        }
    }

    fn remove(&mut self, ctx: &mut Context, key: K) {
        if let Some(Entry::Here(id, ..)) = self.entries.remove(&key) {
            ctx.remove_image(id);
        }
    }

    /// Whether a thread has something to do.
    pub(crate) fn is_busy(&self) -> bool {
        self.entries.values().any(|e| matches!(e, Entry::Asked))
    }

    /// Lets go of all pictures, to load them again.
    pub(crate) fn clear(&mut self, ctx: &mut Context) {
        let mut queue = self.shared.queue();
        queue.wanted.clear();
        queue.round = queue.round.wrapping_add(1);
        drop(queue);
        for (_, entry) in self.entries.drain() {
            if let Entry::Here(id, ..) = entry {
                ctx.remove_image(id);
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
    fn what_was_asked_for_before_all_was_let_go_of_does_not_come() {
        let (begun, begins) = channel();
        let (go, wait) = channel::<u8>();
        let (begun, wait) = (Mutex::new(begun), Mutex::new(wait));
        let mut l = Loader::start(1, (8, usize::MAX), move |desk| {
            desk.work(|_: u32| {
                begun.lock().ok()?.send(()).ok()?;
                let v = wait.lock().ok()?.recv().ok()?;
                Some((1, 1, vec![v; 4]))
            });
        });
        let mut ctx = Context::new(TextEngine::from_fonts([]));
        let mut frame = |l: &mut Loader<u32>| {
            l.begin(&mut ctx);
            let there = l.get(&mut ctx, 1).is_some();
            l.end(&mut ctx);
            there
        };
        assert!(!frame(&mut l));
        begins.recv().expect("the thread began");
        l.clear(&mut Context::new(TextEngine::from_fonts([])));
        assert!(!frame(&mut l));
        go.send(1).expect("it waits");
        // It begins again after it is done with the old one.
        begins.recv().expect("it was asked again");
        assert!(!frame(&mut l), "that is the old one");
        assert!(l.is_busy());
        go.send(2).expect("it waits");
        for _ in 0..500 {
            if frame(&mut l) {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("the new one never came");
    }

    #[test]
    fn what_did_not_work_is_forgotten_after_a_while() {
        let mut l = Loader::start(0, (8, usize::MAX), |desk| desk.work(|_: u32| None));
        let mut ctx = Context::new(TextEngine::from_fonts([]));
        let view = alovira_core::context::Viewport::new(alovira_core::vec2(9.0, 9.0), 1.0);
        for key in 0..50 {
            // Each frame wants another one, as a map does that is moved.
            ctx.run(view, f64::from(key), [], |ctx| {
                l.begin(ctx);
                l.get(ctx, key);
                l.end(ctx);
            });
        }
        assert!(l.entries.len() < 20, "{}", l.entries.len());
    }

    #[test]
    fn large_pictures_leave_room_for_fewer() {
        // Each has 64 bytes, so two of them fit.
        let load = |k: u32| Some((4, 4, vec![k as u8; 64]));
        let mut l = Loader::start(0, (8, 150), move |desk| desk.work(load));
        let mut ctx = Context::new(TextEngine::from_fonts([]));
        let view = alovira_core::context::Viewport::new(alovira_core::vec2(9.0, 9.0), 1.0);
        let mut time = 0.0;
        let mut show = |l: &mut Loader<u32>, keys: &[u32]| {
            for _ in 0..6 {
                time += 1.0;
                ctx.run(view, time, [], |ctx| {
                    l.begin(ctx);
                    keys.iter().for_each(|k| _ = l.get(ctx, *k));
                    l.end(ctx);
                });
            }
            let mut there: Vec<_> = l.entries.keys().copied().collect();
            there.sort_unstable();
            there
        };
        assert_eq!(show(&mut l, &[1]), [1]);
        assert_eq!(show(&mut l, &[2]), [1, 2]);
        assert_eq!(show(&mut l, &[3]), [2, 3], "the oldest one goes");
        assert_eq!(show(&mut l, &[4, 5, 6]), [4, 5, 6], "what is in sight stays");
    }

    #[test]
    fn without_threads_the_window_prepares_a_picture_after_each_frame() {
        let load = |k: u32| (k != 2).then(|| (1, 1, vec![k as u8; 4]));
        let mut l = Loader::start(0, (8, usize::MAX), move |desk| desk.work(load));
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
