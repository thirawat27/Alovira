//! Things that are dragged from one widget to another.

use std::any::Any;

use super::Context;
use crate::geometry::Rect;
use crate::id::Id;

pub(super) struct Dragged {
    pub(super) payload: Box<dyn Any>,
    pub(super) source: Id,
}

impl Context {
    /// Starts dragging a value.
    pub fn start_drag<T: 'static>(&mut self, source: Id, payload: T) {
        self.drag = Some(Dragged { payload: Box::new(payload), source });
        self.request_repaint();
    }

    /// Lets the user pull files out of the window, to a folder or into another program, which gets copies of them.
    /// Call it once while the button is down, when the user pulled far enough. The system takes over from there, and
    /// what was pressed is not clicked. `ResponseExt::drag_files` of the widgets does all of this.
    ///
    /// Windows and macOS can do it. Elsewhere, and when one of the files is not there, nothing happens.
    #[cfg(feature = "drag-files")]
    pub fn drag_files(&mut self, files: impl IntoIterator<Item = impl Into<std::path::PathBuf>>) {
        let files: Vec<_> = files.into_iter().map(Into::into).collect();
        if !files.is_empty() {
            self.cancel_drag();
            self.commands.push(super::Command::DragFiles(files));
        }
    }

    /// Stops dragging without a drop.
    pub fn cancel_drag(&mut self) {
        self.drag = None;
        self.active = None;
        self.request_repaint();
    }

    /// The widget a running drag started from.
    pub fn drag_source(&self) -> Option<Id> {
        self.drag.as_ref().map(|d| d.source)
    }

    /// The dragged value, when it has this type.
    pub fn dragged<T: 'static>(&self) -> Option<&T> {
        self.drag.as_ref()?.payload.downcast_ref()
    }

    /// Whether a value of this type is dragged over an area.
    pub fn is_dragged_over<T: 'static>(&self, area: Rect) -> bool {
        let over = |p| area.contains(p);
        !self.is_hidden() && self.dragged::<T>().is_some() && self.input.pointer.is_some_and(over)
    }

    /// Takes a value of this type that was let go over an area in this frame.
    pub fn take_drop<T: 'static>(&mut self, area: Rect) -> Option<T> {
        if !self.input.released
            || self.input.canceled
            || self.dropped
            || !self.is_dragged_over::<T>(area)
        {
            return None;
        }
        self.dropped = true;
        let payload = self.drag.take()?.payload;
        payload.downcast::<T>().ok().map(|b| *b)
    }
}
