//! What is drawn in a frame, in its order.

use super::Limits;
use super::op::Op;
use super::outline::{Mask, Outline};
use crate::color::Color;
use crate::geometry::{Corners, Insets, Rect, Vec2};
use crate::transform::Placement;

/// A drawing with everything that limits it.
#[derive(Clone, Debug, PartialEq)]
#[doc(hidden)]
pub struct Draw {
    /// What is drawn.
    pub op: Op,
    /// Nothing is drawn outside of this rectangle.
    pub clip: Rect,
    /// First and one past the last of its masks in [`DrawList::masks`].
    pub masks: (u32, u32),
    /// Multiplied with the opacity of the drawing.
    pub opacity: f32,
}

impl Draw {
    /// Area that can change on screen.
    pub fn reach(&self) -> Rect {
        self.op.reach().intersect(self.clip)
    }
}

/// Drawings from back to front.
#[derive(Clone, Debug, Default, PartialEq)]
#[doc(hidden)]
pub struct DrawList {
    /// The drawings.
    pub draws: Vec<Draw>,
    /// Masks that drawings refer to.
    pub masks: Vec<Mask>,
}

impl DrawList {
    /// Removes everything and keeps the memory.
    pub fn clear(&mut self) {
        self.draws.clear();
        self.masks.clear();
    }

    /// Adds the drawings of another list on top.
    pub fn append(&mut self, other: &mut Self) {
        let base = self.masks.len() as u32;
        self.masks.append(&mut other.masks);
        let first = self.draws.len();
        self.draws.append(&mut other.draws);
        if base > 0 {
            for d in &mut self.draws[first..] {
                d.masks = (d.masks.0 + base, d.masks.1 + base);
            }
        }
    }
}

impl DrawList {
    /// Where these masks are in the list. Neighbors mostly have the same.
    pub(super) fn range_of(&mut self, masks: &[Mask]) -> (u32, u32) {
        let last = self.draws.last().map(|d| d.masks);
        let of = |(from, to): (u32, u32)| self.masks.get(from as usize..to as usize);
        last.filter(|r| of(*r) == Some(masks)).unwrap_or_else(|| {
            let start = self.masks.len() as u32;
            self.masks.extend_from_slice(masks);
            (start, self.masks.len() as u32)
        })
    }

    /// Turns, scales and moves all drawings from `from` on, whose own limit was the rectangle
    /// `within`, and then limits them.
    pub(crate) fn place(&mut self, from: usize, to: &Placement, within: Rect, limits: &Limits) {
        let Self { draws, masks } = self;
        // Neighbors mostly have the same limits.
        let mut last = None;
        for d in draws.iter_mut().skip(from) {
            let clip = Some(d.clip).filter(|c| *c != within && !c.contains_rect(d.op.reach()));
            // A rectangle that is turned does not cut like a clip.
            let cut = clip.filter(|_| to.angle != 0.0);
            let range = match last {
                Some((was, c, range)) if was == d.masks && c == cut => range,
                _ => {
                    let start = masks.len() as u32;
                    masks.extend_from_slice(&limits.masks);
                    for i in d.masks.0..d.masks.1 {
                        masks.push(masks[i as usize].place(to));
                    }
                    let edge = |r| Mask {
                        outline: Outline::new(r, Corners::Sharp).place(to),
                        feather: Insets::default(),
                        outside: false,
                    };
                    masks.extend(cut.map(edge));
                    (start, masks.len() as u32)
                }
            };
            last = Some((d.masks, cut, range));
            d.op = std::mem::replace(
                &mut d.op,
                Op::Line {
                    from: Vec2::ZERO,
                    to: Vec2::ZERO,
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
            )
            .place(to);
            d.masks = range;
            d.clip = clip.map_or(limits.clip, |c| limits.clip.intersect(to.area(c)));
        }
    }
}
