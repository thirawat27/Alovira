//! Areas in whole pixels, and how several of them become few.

use std::ops::Range;

use super::{MANY_AREAS, MAX_AREAS, TILE};

/// A rectangle in whole pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Area {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
}

impl Area {
    pub const fn new(x0: i32, y0: i32, x1: i32, y1: i32) -> Self {
        Self { x0, y0, x1, y1 }
    }

    pub const fn is_empty(self) -> bool {
        self.x1 <= self.x0 || self.y1 <= self.y0
    }

    pub const fn width(self) -> i32 {
        self.x1 - self.x0
    }

    pub const fn height(self) -> i32 {
        self.y1 - self.y0
    }

    pub const fn pixels(self) -> u64 {
        if self.is_empty() { 0 } else { self.width() as u64 * self.height() as u64 }
    }

    pub fn intersect(self, o: Self) -> Self {
        Self::new(self.x0.max(o.x0), self.y0.max(o.y0), self.x1.min(o.x1), self.y1.min(o.y1))
    }

    pub fn union(self, o: Self) -> Self {
        if self.is_empty() {
            return o;
        }
        if o.is_empty() {
            return self;
        }
        Self::new(self.x0.min(o.x0), self.y0.min(o.y0), self.x1.max(o.x1), self.y1.max(o.y1))
    }

    pub fn overlaps(self, o: Self) -> bool {
        !self.intersect(o).is_empty()
    }

    pub const fn grow(self, d: i32) -> Self {
        Self::new(self.x0 - d, self.y0 - d, self.x1 + d, self.y1 + d)
    }

    /// Grows to multiples of `step`.
    pub const fn align(self, step: i32) -> Self {
        Self::new(
            self.x0.div_euclid(step) * step,
            self.y0.div_euclid(step) * step,
            (self.x1 + step - 1).div_euclid(step) * step,
            (self.y1 + step - 1).div_euclid(step) * step,
        )
    }
}

/// The squares of a grid that an area touches, row by row.
pub(super) fn rows(a: Area, step: i32, width: i32) -> impl Iterator<Item = Range<usize>> + use<> {
    let g = a.align(step);
    let rows = if a.is_empty() { 0..0 } else { g.y0 / step..g.y1 / step };
    let stride = width / step;
    rows.map(move |y| {
        let start = y * stride;
        (start + g.x0 / step) as usize..(start + g.x1 / step) as usize
    })
}

/// Adds an area to a list and merges what touches, as long as the result lies inside one of
/// the `limits`.
pub(super) fn join(list: &mut Vec<Area>, mut new: Area, limits: &[Area]) {
    while let Some(i) = list.iter().position(|a| {
        let u = a.union(new);
        a.grow(TILE).overlaps(new) && limits.iter().any(|l| l.intersect(u) == u)
    }) {
        new = new.union(list.swap_remove(i));
    }
    list.push(new);
}

/// Joins the areas that start in the same part of the window.
fn neighbours(found: &[Area], stride: i32, rows: i32) -> Vec<Area> {
    const PARTS: i32 = 8;
    let mut parts = [Area::default(); (PARTS * PARTS) as usize];
    for a in found {
        let (x, y) = (a.x0 * PARTS / stride, a.y0 * PARTS / rows);
        let part = &mut parts[(y * PARTS + x) as usize];
        *part = part.union(*a);
    }
    parts.into_iter().filter(|a| !a.is_empty()).collect()
}

/// How much more one area has to cover than two. Those that overlap must always be merged.
fn waste(a: Area, b: Area) -> i64 {
    if a.overlaps(b) {
        return i64::MIN;
    }
    a.union(b).pixels() as i64 - a.pixels() as i64 - b.pixels() as i64
}

/// The smallest areas around marked tiles that touch each other. No tile is marked any more then.
fn connected(dirty: &mut [bool], stride: i32, rows: i32) -> Vec<Area> {
    let (mut found, mut todo) = (Vec::new(), Vec::new());
    for start in 0..dirty.len() {
        if !std::mem::take(&mut dirty[start]) {
            continue;
        }
        let mut area = Area::default();
        todo.push(start as i32);
        while let Some(i) = todo.pop() {
            let (x, y) = (i % stride, i / stride);
            area = area.union(Area::new(x, y, x + 1, y + 1));
            for (nx, ny) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                if nx >= 0 && ny >= 0 && nx < stride && ny < rows {
                    let n = ny * stride + nx;
                    if std::mem::take(&mut dirty[n as usize]) {
                        todo.push(n);
                    }
                }
            }
        }
        found.push(area);
    }
    found
}

/// Merges areas that cover no more together than on their own.
fn merge_free(found: &mut Vec<Area>) {
    let mut i = 0;
    while i < found.len() {
        match (0..i).find(|j| waste(found[i], found[*j]) <= 0) {
            Some(j) => {
                // The larger one may touch others that were already compared.
                found[j] = found[j].union(found[i]);
                found.swap_remove(i);
                i = j;
            }
            None => i += 1,
        }
    }
}

/// Merges the areas that waste the least, until there are few enough.
fn merge_cheapest(found: &mut Vec<Area>) {
    while found.len() > MAX_AREAS {
        let pairs = (0..found.len()).flat_map(|i| (0..i).map(move |j| (i, j)));
        let cheapest = pairs.min_by_key(|(i, j)| waste(found[*i], found[*j]));
        let Some((i, j)) = cheapest else { break };
        let mut both = found[j].union(found[i]);
        found.swap_remove(i);
        found.swap_remove(j);
        while let Some(i) = found.iter().position(|a| waste(*a, both) <= 0) {
            both = both.union(found.swap_remove(i));
        }
        found.push(both);
    }
}

/// Covers the marked tiles with a few areas that do not overlap.
pub(super) fn areas(dirty: &mut [bool], stride: i32) -> Vec<Area> {
    let rows = dirty.len() as i32 / stride.max(1);
    let mut found = connected(dirty, stride, rows);
    if found.len() > MANY_AREAS {
        found = neighbours(&found, stride, rows);
    }
    // What costs nothing to merge goes first, which mostly leaves only a few.
    merge_free(&mut found);
    merge_cheapest(&mut found);
    let to_px = |a: Area| Area::new(a.x0 * TILE, a.y0 * TILE, a.x1 * TILE, a.y1 * TILE);
    found.into_iter().map(to_px).collect()
}
