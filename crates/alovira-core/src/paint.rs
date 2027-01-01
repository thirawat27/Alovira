//! What a frame looks like, as a list of things to draw.
//!
//! The list is plain data. A renderer reads it, and tests can look at it without one.

mod glass;
mod list;
mod op;
mod outline;
mod painter;

pub use self::glass::Glass;
pub use self::list::{Draw, DrawList};
pub use self::op::Op;
pub use self::outline::{Mask, Outline};
pub use self::painter::{Limits, Painter};
use crate::color::Color;
use crate::geometry::{Vec2, vec2};
use crate::transform::Placement;

/// An image that was uploaded to the renderer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ImageId(pub(crate) u64);

impl ImageId {
    /// The raw number.
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// How an area is colored.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Paint {
    /// One color.
    Solid(Color),
    /// A blend between two colors along a line. The points are fractions of the area.
    Linear {
        /// Color at the start.
        from: Color,
        /// Color at the end.
        to: Color,
        /// Start of the line.
        start: Vec2,
        /// End of the line.
        end: Vec2,
    },
}

impl Paint {
    /// A blend from top to bottom.
    pub const fn vertical(from: Color, to: Color) -> Self {
        Self::Linear { from, to, start: vec2(0.0, 0.0), end: vec2(0.0, 1.0) }
    }

    /// A blend from left to right.
    pub const fn horizontal(from: Color, to: Color) -> Self {
        Self::Linear { from, to, start: vec2(0.0, 0.0), end: vec2(1.0, 0.0) }
    }

    /// A blend from the top left to the bottom right corner.
    pub const fn diagonal(from: Color, to: Color) -> Self {
        Self::Linear { from, to, start: vec2(0.0, 0.0), end: vec2(1.0, 1.0) }
    }

    /// The same blend on a shape that is placed somewhere.
    fn place(self, to: &Placement) -> Self {
        let across = |p: Vec2| if to.flip { vec2(1.0 - p.x, p.y) } else { p };
        match self {
            Self::Solid(_) => self,
            Self::Linear { from, to, start, end } => {
                Self::Linear { from, to, start: across(start), end: across(end) }
            }
        }
    }

    /// Whether nothing of it can be seen.
    pub fn is_invisible(&self) -> bool {
        match self {
            Self::Solid(c) => c.a <= 0.0,
            Self::Linear { from, to, .. } => from.a <= 0.0 && to.a <= 0.0,
        }
    }
}

impl From<Color> for Paint {
    fn from(c: Color) -> Self {
        Self::Solid(c)
    }
}
