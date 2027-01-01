//! State that widgets keep from one frame to the next.

use std::any::{Any, TypeId};

use super::Context;
use crate::id::Id;

pub(super) struct Stored {
    value: Box<dyn Any>,
    pub(super) frame: u64,
    pub(super) time: f64,
}

impl Context {
    /// Reads the state stored under an id, or its default.
    pub fn get<T: Clone + Default + 'static>(&mut self, id: Id) -> T {
        self.try_get(id).unwrap_or_default()
    }

    /// Reads the state stored under an id.
    pub fn try_get<T: Clone + 'static>(&mut self, id: Id) -> Option<T> {
        let s = self.state.get_mut(&(id, TypeId::of::<T>()))?;
        (s.frame, s.time) = (self.frame, self.time);
        s.value.downcast_ref::<T>().cloned()
    }

    /// Takes the state stored under an id. Use it with [`Context::set`] for state that is
    /// expensive to copy.
    pub fn take<T: 'static>(&mut self, id: Id) -> Option<T> {
        let s = self.state.remove(&(id, TypeId::of::<T>()))?;
        s.value.downcast::<T>().ok().map(|v| *v)
    }

    /// Stores state under an id. Each type has its own place.
    pub fn set<T: 'static>(&mut self, id: Id, value: T) {
        let (frame, time) = (self.frame, self.time);
        if let Some(s) = self.state.get_mut(&(id, TypeId::of::<T>()))
            && let Some(old) = s.value.downcast_mut::<T>()
        {
            *old = value;
            (s.frame, s.time) = (frame, time);
            return;
        }
        let stored = Stored { value: Box::new(value), frame, time };
        self.state.insert((id, TypeId::of::<T>()), stored);
    }

    /// Number of states that are kept, for tests of how much work something makes.
    #[doc(hidden)]
    pub fn kept_states(&self) -> usize {
        self.state.len()
    }

    /// Keeps unused state for this many frames and seconds, whichever is longer.
    pub fn set_retention(&mut self, frames: u64, seconds: f64) {
        self.retention = (frames, seconds);
    }
}
