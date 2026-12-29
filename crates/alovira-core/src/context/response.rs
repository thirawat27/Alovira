//! What a widget asks of the pointer, and what it learns.

use crate::geometry::{Rect, Vec2};
use crate::id::Id;

/// What a widget reacts to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Sense {
    /// Nothing, but it still covers what lies below.
    Hover,
    /// A click, when the button is let go over it.
    Click,
    /// The moment the button goes down.
    Press,
    /// Dragging, and a click when the button is let go over it.
    Drag,
}

/// Shape of the pointer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(missing_docs)]
#[non_exhaustive]
pub enum Cursor {
    #[default]
    Arrow,
    Hand,
    Grab,
    Text,
    ResizeHorizontal,
    ResizeVertical,
    /// From the top left to the bottom right.
    ResizeDiagonal,
    /// From the top right to the bottom left.
    ResizeAntiDiagonal,
    Crosshair,
    Forbidden,
}

/// What happened to a widget in this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Response {
    /// The widget.
    pub id: Id,
    /// Where it was placed.
    pub rect: Rect,
    /// The pointer is over it.
    pub hovered: bool,
    /// The button is down and went down on it.
    pub held: bool,
    /// The button went down on it in this frame.
    pub pressed: bool,
    /// A press that began on it ended in this frame.
    pub released: bool,
    /// It was clicked, also from the keyboard or by a screen reader.
    pub clicked: bool,
    /// The press of this frame is the second of a double click.
    pub double_clicked: bool,
    /// The secondary button was clicked on it.
    pub secondary_clicked: bool,
    /// It has the keyboard focus.
    pub focused: bool,
    /// Its value changed in this frame.
    pub changed: bool,
    /// Movement of the pointer while held.
    pub delta: Vec2,
    /// Pointer position.
    pub pointer: Option<Vec2>,
}

impl Response {
    /// A response to nothing.
    pub fn idle(id: Id, rect: Rect) -> Self {
        Self {
            id,
            rect,
            hovered: false,
            held: false,
            pressed: false,
            released: false,
            clicked: false,
            double_clicked: false,
            secondary_clicked: false,
            focused: false,
            changed: false,
            delta: Vec2::ZERO,
            pointer: None,
        }
    }

    /// Whether it was clicked.
    pub const fn clicked(&self) -> bool {
        self.clicked
    }

    /// Whether its value changed.
    pub const fn changed(&self) -> bool {
        self.changed
    }

    /// Whether the pointer is over it.
    pub const fn hovered(&self) -> bool {
        self.hovered
    }
}
