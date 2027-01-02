//! Uses the data of the last frame again. Most drawings look the same from frame to frame, even
//! while something moves: only what differs is encoded, and the rest is copied as it is.

use std::ops::Range;
use std::sync::Arc;

use alovira_core::context::Look;
use alovira_core::paint::{Draw, DrawList, Op};

use super::{Encoded, GpuOutline, MOST_SHAPES, Source, Surroundings};
use crate::atlas::Full;

/// Where the data of a drawing begins. It ends where that of the next one does.
#[derive(Clone, Copy, Debug, Default)]
pub struct Start {
    shapes: u32,
    glasses: u32,
    outlines: u32,
    items: u32,
    measures: u32,
    /// The state of the image that it shows.
    version: u64,
}

/// The drawings of the last frame, and what was made of them.
#[derive(Default)]
pub struct Again {
    draws: Vec<Draw>,
    data: Encoded,
    /// Masks of the frame on its way.
    masks: Vec<GpuOutline>,
    /// What the data was made for: pixels per point, and what only glass depends on. `None` when
    /// nothing of it can be used.
    scale: Option<f32>,
    glass: Option<(Look, u32)>,
}

impl Again {
    /// Encodes everything the next time. The atlases call for it, because letters know their
    /// place in there.
    pub fn forget(&mut self) {
        self.scale = None;
    }

    /// Encodes a frame into `data`, which has to be what the last call left there.
    pub fn encode(
        &mut self,
        data: &mut Encoded,
        list: &DrawList,
        env: &mut Surroundings<'_>,
    ) -> Result<(), Full> {
        let known = self.scale.take() == Some(env.scale);
        let glass = Some((env.look, env.thrift));
        let same_glass = std::mem::replace(&mut self.glass, glass) == glass;
        self.masks.clear();
        self.masks.extend(list.masks.iter().map(|m| GpuOutline::masking(m, env.scale)));
        if known {
            self.update(data, &list.draws, same_glass, env)?;
        } else {
            data.clear();
            std::mem::swap(&mut data.masks, &mut self.masks);
            data.encode(&list.draws, env)?;
            self.draws.clone_from(&list.draws);
        }
        // Whatever was left out for want of room may fit the next time.
        let is_whole = data.shapes.len() < MOST_SHAPES && !env.left_out;
        self.scale = is_whole.then_some(env.scale);
        Ok(())
    }

    fn update(
        &mut self,
        data: &mut Encoded,
        draws: &[Draw],
        same_glass: bool,
        env: &mut Surroundings<'_>,
    ) -> Result<(), Full> {
        let (olds, news) = (self.draws.len(), draws.len());
        std::mem::swap(data, &mut self.data);
        let compare = Compare { old: &self.data, masks: &self.masks, same_glass };
        let least = olds.min(news);
        let same = |old: usize, new: usize, env: &Surroundings<'_>| {
            compare.is_same(old, &self.draws[old], &draws[new], env)
        };
        let before = (0..least).take_while(|i| same(*i, *i, env)).count();
        if before == olds && before == news && self.masks == self.data.masks {
            std::mem::swap(data, &mut self.data);
            return Ok(());
        }
        let after = (1..=least - before).take_while(|i| same(olds - i, news - i, env)).count();

        data.clear();
        data.masks.extend_from_slice(&self.masks);
        data.copy(&self.data, 0..before, &self.draws, draws);
        let (mut old, old_end, new_end) = (before, olds - after, news - after);
        let aligned = olds == news;
        let mut new = before;
        while new < new_end {
            // With as many as before, each is compared with the one in its place. Otherwise some
            // came or went, and what is known may be a little further on.
            const AHEAD: usize = 4;
            let ahead = if aligned { 1 } else { AHEAD };
            let found = (old..old_end.min(old + ahead)).find(|o| same(*o, new, env));
            let Some(found) = found else {
                data.add(&draws[new], env)?;
                new += 1;
                let came = !aligned && old < old_end && new < new_end && same(old, new, env);
                old += usize::from(!came);
                continue;
            };
            let most = (old_end - found).min(new_end - new);
            let count = 1 + (1..most).take_while(|i| same(found + i, new + i, env)).count();
            data.copy(&self.data, found..found + count, &self.draws, &draws[new..]);
            (old, new) = (found + count, new + count);
        }
        data.copy(&self.data, old_end..olds, &self.draws, &draws[new_end..]);
        self.keep(draws, before..old_end, before..new_end);
        Ok(())
    }

    /// Remembers the drawings of this frame, of which only those at `new` took the place of `old`.
    fn keep(&mut self, draws: &[Draw], old: Range<usize>, new: Range<usize>) {
        if old == new {
            for (old, new) in self.draws[old].iter_mut().zip(&draws[new]) {
                if !looks_same(old, new) {
                    old.clone_from(new);
                }
            }
        } else {
            self.draws.splice(old, draws[new].iter().cloned());
        }
        // What looks the same may still have its masks at another place of their list.
        self.draws.iter_mut().zip(draws).for_each(|(old, new)| old.masks = new.masks);
    }
}

/// Tells whether the data of a drawing can be used again.
struct Compare<'a> {
    old: &'a Encoded,
    masks: &'a [GpuOutline],
    same_glass: bool,
}

impl Compare<'_> {
    fn is_same(&self, index: usize, old: &Draw, new: &Draw, env: &Surroundings<'_>) -> bool {
        looks_same(old, new)
            && part(&self.old.masks, old.masks) == part(self.masks, new.masks)
            && match &new.op {
                Op::Glass(_) | Op::Blur { .. } => self.same_glass,
                Op::Image { image, .. } => {
                    self.old.starts[index].version == (env.image_version)(image.value())
                }
                _ => true,
            }
    }
}

fn part<T>(all: &[T], (from, to): (u32, u32)) -> &[T] {
    &all[from as usize..to as usize]
}

/// Whether two drawings are the same apart from their masks.
fn looks_same(a: &Draw, b: &Draw) -> bool {
    a.clip == b.clip
        && a.opacity == b.opacity
        && match (&a.op, &b.op) {
            // A text is the same object as long as nothing about it changed. To compare its letters
            // would take as long as to encode them.
            (
                Op::Text { origin, layout, color, scale, angle },
                Op::Text { origin: o, layout: l, color: c, scale: s, angle: t },
            ) => Arc::ptr_eq(layout, l) && (origin, color, scale, angle) == (o, c, s, t),
            (a, b) => a == b,
        }
}

impl Start {
    /// The same numbers, changed one by one. The version stays.
    fn with(self, o: &Self, f: fn(u32, u32) -> u32) -> Self {
        Self {
            shapes: f(self.shapes, o.shapes),
            glasses: f(self.glasses, o.glasses),
            outlines: f(self.outlines, o.outlines),
            items: f(self.items, o.items),
            measures: f(self.measures, o.measures),
            version: self.version,
        }
    }

    /// How far it is after another one, which may be less than nothing.
    fn after(self, from: &Self) -> Self {
        self.with(from, u32::wrapping_sub)
    }

    fn moved(self, by: &Self) -> Self {
        self.with(by, u32::wrapping_add)
    }
}

impl Encoded {
    /// Where the data of the next drawing begins.
    fn start(&self) -> Start {
        Start {
            shapes: self.shapes.len() as u32,
            glasses: self.glasses.len() as u32,
            outlines: self.outlines.len() as u32,
            items: self.items.len() as u32,
            measures: self.measures.len() as u32,
            version: 0,
        }
    }

    fn start_of(&self, draw: usize) -> Start {
        self.starts.get(draw).copied().unwrap_or_else(|| self.start())
    }

    /// Encodes one more drawing.
    pub(super) fn add(&mut self, draw: &Draw, env: &mut Surroundings<'_>) -> Result<(), Full> {
        let version = match &draw.op {
            Op::Image { image, .. } => (env.image_version)(image.value()),
            _ => 0,
        };
        self.starts.push(Start { version, ..self.start() });
        self.draw(draw, env)
    }

    /// Adds the data of drawings that look like some of the last frame. `draws` begins with what
    /// they are now.
    fn copy(&mut self, old: &Self, range: Range<usize>, olds: &[Draw], draws: &[Draw]) {
        if range.is_empty() {
            return;
        }
        let (from, to, here) = (old.start_of(range.start), old.start_of(range.end), self.start());
        // What names others by their number has to follow them. These may go below zero, and wrap
        // around then.
        let moved = Start { version: 0, ..here.after(&from) };
        self.shapes.extend_from_slice(part(&old.shapes, (from.shapes, to.shapes)));
        self.glasses.extend_from_slice(part(&old.glasses, (from.glasses, to.glasses)));
        self.outlines.extend_from_slice(part(&old.outlines, (from.outlines, to.outlines)));
        self.items.extend_from_slice(part(&old.items, (from.items, to.items)));
        self.sources.extend(part(&old.sources, (from.items, to.items)).iter().map(|s| match *s {
            Source::Shapes { first, count, image } => {
                Source::Shapes { first: first.wrapping_add(moved.shapes), count, image }
            }
            Source::Glass(i) => Source::Glass(i.wrapping_add(moved.glasses)),
            Source::Coated(i) => Source::Coated(i.wrapping_add(moved.glasses)),
            Source::Solid(i) => Source::Solid(i.wrapping_add(moved.glasses)),
        }));
        self.measures.extend(
            part(&old.measures, (from.measures, to.measures))
                .iter()
                .map(|m| super::Measure { item: m.item.wrapping_add(moved.items), ..*m }),
        );
        if moved.outlines != 0 {
            let glasses = &mut self.glasses[here.glasses as usize..];
            glasses.iter_mut().for_each(|g| g.move_outlines(moved.outlines));
        }
        self.starts.extend(old.starts[range.clone()].iter().map(|s| s.moved(&moved)));
        let first = self.starts.len() - range.len();
        for (i, (a, b)) in olds[range].iter().zip(draws).enumerate() {
            if a.masks != b.masks {
                self.set_masks(first + i, [b.masks.0, b.masks.1]);
            }
        }
    }

    /// Lets a drawing that is encoded already look at other masks.
    fn set_masks(&mut self, index: usize, masks: [u32; 2]) {
        let (from, to) = (self.starts[index], self.start_of(index + 1));
        let shapes = &mut self.shapes[from.shapes as usize..to.shapes as usize];
        shapes.iter_mut().for_each(|s| s.masks = masks);
        let glasses = &mut self.glasses[from.glasses as usize..to.glasses as usize];
        glasses.iter_mut().for_each(|g| g.set_masks(masks));
    }
}
