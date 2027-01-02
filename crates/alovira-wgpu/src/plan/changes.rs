//! Finds out which parts of the window have to be drawn again.

use super::area::{Area, areas, join};
use super::hash::{digest, follow, mix};
use super::{Capture, Item, Plan, Planner, TILE};

/// What a pass with these items copies for the glass that looks again.
fn what_to_copy(list: &[u32], items: &[Item], plan: &Plan, screen: Area) -> Capture {
    let mut capture = Capture::default();
    let again = list.iter().filter(|i| plan.rereads[**i as usize]);
    for g in again.filter_map(|i| items[*i as usize].glass) {
        capture.level = capture.level.max(g.level);
        capture.sharp |= g.sharp;
        // What is copied has to be drawn again in this frame, or it would show things that lie
        // above the glass. The window ends at whole tiles, and glass may be larger than numbers
        // can say.
        let read = g.read.intersect(screen).align(TILE);
        if !read.is_empty() {
            join(&mut capture.areas, read, &plan.redraw);
        }
    }
    capture
}

impl Planner {
    pub(super) fn find_changes(&mut self, items: &[Item], plan: &mut Plan) {
        let screen = self.screen();
        let count = ((self.size.0 / TILE) * (self.size.1 / TILE)) as usize;
        self.tiles.clear();
        self.tiles.resize(count, 0);
        let full = self.old_tiles.len() != count;
        plan.full = full;
        let mut dirty = vec![false; count];
        self.find_rereads(items, plan, &mut dirty, full);
        if full {
            plan.redraw.push(screen);
        } else {
            for (d, (a, b)) in dirty.iter_mut().zip(self.tiles.iter().zip(&self.old_tiles)) {
                *d |= a != b;
            }
            plan.redraw = areas(&mut dirty, self.size.0 / TILE);
        }
        plan.captures =
            plan.passes.iter().map(|list| what_to_copy(list, items, plan, screen)).collect();
        std::mem::swap(&mut self.tiles, &mut self.old_tiles);
        self.looks.sort_unstable();
        std::mem::swap(&mut self.looks, &mut self.old_looks);
    }

    /// Finds the glass that has to look at its backdrop again, which is all of it when the frame is
    /// drawn in `full`. Marks what it reads and covers as `dirty`, and notes what is in each tile.
    fn find_rereads(&mut self, items: &[Item], plan: &mut Plan, dirty: &mut [bool], full: bool) {
        let screen = self.screen();
        self.looks.clear();
        // Glass that changed, by its area. Glass above it has to look again.
        let mut changed: Vec<Area> = Vec::new();

        for (pass, list) in plan.passes.iter().enumerate() {
            let before = changed.len();
            for &i in list {
                let item = &items[i as usize];
                let Some(g) = item.glass else { continue };
                let read = g.read.intersect(screen);
                let mut below = mix(item.hash, pass as u64);
                for row in self.tiles_in(read) {
                    below = mix(below, digest(&self.tiles[row]));
                }
                self.looks.push(below);
                let again = full
                    || self.old_looks.binary_search(&below).is_err()
                    || changed[..before].iter().any(|a| a.overlaps(read));
                if again {
                    plan.rereads[i as usize] = true;
                    let bounds = item.bounds.intersect(screen);
                    changed.push(bounds);
                    for row in self.tiles_in(read).chain(self.tiles_in(bounds)) {
                        dirty[row].fill(true);
                    }
                }
            }
            for &i in list {
                let item = &items[i as usize];
                for row in self.tiles_in(item.bounds.intersect(screen)) {
                    self.tiles[row].iter_mut().for_each(|t| *t = follow(*t, item.hash));
                }
            }
        }
    }
}
