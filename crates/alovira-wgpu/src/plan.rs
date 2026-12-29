//! Decides in which pass things are drawn and which part of the window changes.
//!
//! Glass looks through to what was drawn before it, so it has to wait for a later pass than
//! everything below. Things that do not overlap share a pass, which keeps passes few.
//! Nothing in here needs a GPU.

use std::ops::Range;
use std::sync::Arc;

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

/// What the planner knows about something to draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item {
    /// Pixels it can change.
    pub bounds: Area,
    /// Changes whenever it looks different.
    pub hash: u64,
    /// Set for things that look through to what lies below.
    pub glass: Option<Reads>,
}

/// How glass uses what lies below.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reads {
    /// The glass without its shadow.
    pub body: Area,
    /// Where its shadow can be seen.
    pub shadow: Area,
    /// Pixels it looks at.
    pub read: Area,
    /// Most blurred level it needs.
    pub level: u32,
    /// Whether it also looks at the backdrop in its full size.
    pub sharp: bool,
}

/// What a pass copies for its glass.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Capture {
    pub areas: Vec<Area>,
    /// Deepest blur level.
    pub level: u32,
    /// Whether the full size is needed, and not only the blurred ones.
    pub sharp: bool,
}

/// Most passes of a frame. Deeper stacks of glass share the last one.
pub const MAX_PASSES: usize = 64;
/// Size of the squares that are compared between frames. The smallest blur level has one
/// pixel for each.
pub const TILE: i32 = 32;
const CELL: i32 = 8;
/// Most areas that are redrawn separately.
const MAX_AREAS: usize = 4;
/// Most areas that are all compared with each other to find out which to join. The time that takes
/// grows with the cube of their number.
const MANY_AREAS: usize = 64;

/// Folds a value into a hash. The order matters.
pub const fn mix(hash: u64, value: u64) -> u64 {
    let x = (hash.rotate_left(23) ^ value).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^ (x >> 29)
}

/// Folds a hash into another one, in an order that matters. Processors do this for several tiles
/// at once, which they cannot do with [`mix`]. It takes values that are mixed well already.
const fn follow(hash: u64, value: u64) -> u64 {
    hash.wrapping_add(hash << 3).wrapping_add(value)
}

/// Hash of a row of tiles.
fn digest(tiles: &[u64]) -> u64 {
    const LANES: usize = 4;
    let (blocks, rest) = tiles.as_chunks::<LANES>();
    let mut lanes = [tiles.len() as u64; LANES];
    for block in blocks {
        for (lane, t) in lanes.iter_mut().zip(block) {
            *lane = follow(*lane, *t);
        }
    }
    lanes.iter().chain(rest).fold(0, |all, v| mix(all, *v))
}

/// Hash of raw data.
pub fn hash_bytes(seed: u64, bytes: &[u8]) -> u64 {
    let mut h = mix(seed, bytes.len() as u64);
    let (words, rest) = bytes.as_chunks::<8>();
    for w in words {
        h = mix(h, u64::from_le_bytes(*w));
    }
    for b in rest {
        h = mix(h, u64::from(*b));
    }
    h
}

/// What to draw in a frame.
#[derive(Debug, Default, PartialEq)]
pub struct Plan {
    /// Items of each pass, in drawing order.
    pub passes: Arc<Vec<Vec<u32>>>,
    /// Parts of the window to draw again. They do not overlap.
    pub redraw: Vec<Area>,
    /// For each pass what to copy for its glass.
    pub captures: Vec<Capture>,
    /// Whether glass looks at its backdrop again, by item.
    pub rereads: Vec<bool>,
}

/// Plans frames and remembers the last one.
#[derive(Default)]
pub struct Planner {
    size: (i32, i32),
    /// The items of the last frame, and the passes they came into.
    items: Vec<Item>,
    passes: Arc<Vec<Vec<u32>>>,
    tiles: Vec<u64>,
    old_tiles: Vec<u64>,
    /// What each glass and all below it looked like, in order.
    looks: Vec<u64>,
    old_looks: Vec<u64>,
    /// How many passes have drawn into each cell.
    drawn: Vec<u8>,
    /// The last pass with a shadow over each cell.
    shadows: Vec<u8>,
}

impl Planner {
    /// Forgets the last frame, so the next one is drawn in full.
    pub fn invalidate(&mut self) {
        self.old_tiles.clear();
    }

    /// The plan of a frame that looks like the last one.
    pub fn still(&self) -> Plan {
        Plan {
            passes: self.passes.clone(),
            captures: vec![Capture::default(); self.passes.len()],
            rereads: vec![false; self.items.len()],
            redraw: Vec::new(),
        }
    }

    /// Plans a frame. `size` is a multiple of [`TILE`].
    pub fn plan(&mut self, size: (i32, i32), items: &[Item]) -> Plan {
        if self.size != size {
            self.size = size;
            self.items.clear();
            self.invalidate();
        }
        // The passes only depend on the places, and most frames change nothing but a few colors.
        let stays = |(old, new): (&Item, &Item)| old.bounds == new.bounds && old.glass == new.glass;
        let placed = self.items.len() == items.len() && self.items.iter().zip(items).all(stays);
        if placed && !self.old_tiles.is_empty() && self.items == items {
            return self.still();
        }
        if !placed {
            self.passes = Arc::new(self.assign_passes(items));
        }
        let rereads = vec![false; items.len()];
        let mut plan = Plan { passes: self.passes.clone(), rereads, ..Plan::default() };
        self.find_changes(items, &mut plan);
        self.items.clear();
        self.items.extend_from_slice(items);
        plan
    }

    fn screen(&self) -> Area {
        Area::new(0, 0, self.size.0, self.size.1)
    }

    fn cells_in(&self, a: Area) -> impl Iterator<Item = Range<usize>> + use<> {
        rows(a, CELL, self.size.0)
    }

    fn tiles_in(&self, a: Area) -> impl Iterator<Item = Range<usize>> + use<> {
        rows(a, TILE, self.size.0)
    }

    fn assign_passes(&mut self, items: &[Item]) -> Vec<Vec<u32>> {
        let mut passes: Vec<Vec<u32>> = Vec::new();
        let count = ((self.size.0 / CELL) * (self.size.1 / CELL)) as usize;
        for cells in [&mut self.drawn, &mut self.shadows] {
            cells.clear();
            cells.resize(count, 0);
        }
        let screen = self.screen();
        // Large items cover most cells, so whole rows are looked at and filled at once.
        let most = |cells: &[u8]| cells.iter().fold(0, |most: u8, c| most.max(*c));
        let top = |p: &Self, a: Area| {
            p.cells_in(a).fold((0, 0), |(d, s), row| {
                (d.max(most(&p.drawn[row.clone()])), s.max(most(&p.shadows[row])))
            })
        };
        for (index, item) in items.iter().enumerate() {
            let bounds = item.bounds.intersect(screen);
            if bounds.is_empty() {
                continue;
            }
            let pass = match item.glass {
                None => {
                    let (drawn, shadow) = top(self, bounds);
                    let pass = drawn.saturating_sub(1).max(shadow);
                    for row in self.cells_in(bounds) {
                        self.drawn[row].fill(pass + 1);
                    }
                    pass
                }
                Some(g) => {
                    let shade = g.shadow.intersect(bounds);
                    let body = g.body.intersect(bounds);
                    // Of glass beyond the edge, only the shadow is seen.
                    let body = if body.is_empty() { shade } else { body };
                    if body.is_empty() {
                        continue;
                    }
                    let (drawn, shadow) = top(self, body);
                    // The shadow falls onto what was drawn before, like any other shape.
                    let below = top(self, shade).0.saturating_sub(1);
                    let pass = drawn.max(shadow).max(below).clamp(1, MAX_PASSES as u8 - 1);
                    for row in self.cells_in(shade) {
                        self.shadows[row].iter_mut().for_each(|s| *s = pass.max(*s));
                    }
                    for row in self.cells_in(body) {
                        self.drawn[row].fill(pass + 1);
                    }
                    pass
                }
            } as usize;
            if passes.len() <= pass {
                passes.resize_with(pass + 1, Vec::new);
            }
            passes[pass].push(index as u32);
        }
        passes
    }

    fn find_changes(&mut self, items: &[Item], plan: &mut Plan) {
        let screen = self.screen();
        let count = ((self.size.0 / TILE) * (self.size.1 / TILE)) as usize;
        self.tiles.clear();
        self.tiles.resize(count, 0);
        let full = self.old_tiles.len() != count;
        self.looks.clear();
        let mut dirty = vec![false; count];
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

        if full {
            plan.redraw.push(screen);
        } else {
            for (d, (a, b)) in dirty.iter_mut().zip(self.tiles.iter().zip(&self.old_tiles)) {
                *d |= a != b;
            }
            plan.redraw = areas(&mut dirty, self.size.0 / TILE);
        }

        for list in plan.passes.iter() {
            let mut capture = Capture::default();
            for &i in list.iter().filter(|i| plan.rereads[**i as usize]) {
                if let Some(g) = items[i as usize].glass {
                    capture.level = capture.level.max(g.level);
                    capture.sharp |= g.sharp;
                    // What is copied has to be drawn again in this frame, or it would show
                    // things that lie above the glass.
                    // The window ends at whole tiles, and glass may be larger than numbers can say.
                    let read = g.read.intersect(screen).align(TILE);
                    if !read.is_empty() {
                        join(&mut capture.areas, read, &plan.redraw);
                    }
                }
            }
            plan.captures.push(capture);
        }
        std::mem::swap(&mut self.tiles, &mut self.old_tiles);
        self.looks.sort_unstable();
        std::mem::swap(&mut self.looks, &mut self.old_looks);
    }
}

/// The squares of a grid that an area touches, row by row.
fn rows(a: Area, step: i32, width: i32) -> impl Iterator<Item = Range<usize>> + use<> {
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
fn join(list: &mut Vec<Area>, mut new: Area, limits: &[Area]) {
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

/// Covers the marked tiles with a few areas that do not overlap.
fn areas(dirty: &mut [bool], stride: i32) -> Vec<Area> {
    let mut found: Vec<Area> = Vec::new();
    let rows = dirty.len() as i32 / stride.max(1);
    let mut todo = Vec::new();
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
    if found.len() > MANY_AREAS {
        found = neighbours(&found, stride, rows);
    }
    // What costs nothing to merge goes first, which mostly leaves only a few.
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
    let to_px = |a: Area| Area::new(a.x0 * TILE, a.y0 * TILE, a.x1 * TILE, a.y1 * TILE);
    found.into_iter().map(to_px).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: (i32, i32) = (640, 640);

    fn shape(x: i32, y: i32, w: i32, h: i32, hash: u64) -> Item {
        Item { bounds: Area::new(x, y, x + w, y + h), hash, glass: None }
    }

    fn glass(x: i32, y: i32, w: i32, h: i32, hash: u64) -> Item {
        let body = Area::new(x, y, x + w, y + h);
        Item {
            bounds: body.grow(10),
            hash,
            glass: Some(Reads { body, shadow: body, read: body.grow(20), level: 2, sharp: true }),
        }
    }

    fn passes(items: &[Item]) -> Vec<Vec<u32>> {
        Planner::default().plan(SIZE, items).passes.to_vec()
    }

    #[test]
    fn glass_side_by_side_shares_a_pass() {
        let p = passes(&[
            shape(0, 0, 640, 640, 1),
            glass(50, 50, 50, 50, 2),
            glass(200, 50, 50, 50, 3),
        ]);
        assert_eq!(p, [vec![0], vec![1, 2]]);
    }

    #[test]
    fn stacked_glass_needs_a_pass_each() {
        let p = passes(&[
            shape(0, 0, 640, 640, 1),
            glass(50, 50, 100, 100, 2),
            shape(60, 60, 10, 10, 3),
            glass(60, 60, 50, 50, 4),
        ]);
        assert_eq!(p, [vec![0], vec![1, 2], vec![3]], "a label goes with the glass below it");
    }

    #[test]
    fn sliders_side_by_side_need_two_passes() {
        let items: Vec<_> = (0..5)
            .flat_map(|i| [shape(20, 40 + i * 100, 200, 8, 1), glass(50, 30 + i * 100, 30, 24, 2)])
            .collect();
        assert_eq!(passes(&items).len(), 2);
    }

    #[test]
    fn things_on_a_shadow_are_drawn_after_it() {
        let mut g = glass(100, 100, 50, 50, 1);
        if let Some(r) = &mut g.glass {
            r.shadow = r.body.grow(32);
        }
        g.bounds = g.bounds.grow(40);
        assert_eq!(passes(&[g, shape(160, 160, 8, 8, 2)]), [vec![], vec![0, 1]]);
    }

    #[test]
    fn a_shadow_falls_onto_everything_drawn_before_it() {
        let mut over = glass(160, 110, 50, 30, 3);
        if let Some(r) = &mut over.glass {
            r.shadow = r.body.grow(40);
        }
        over.bounds = over.bounds.grow(40);
        // Glass, glass on it, and glass beside both whose shadow reaches them.
        let p = passes(&[glass(100, 100, 50, 50, 1), glass(110, 110, 30, 30, 2), over]);
        assert_eq!(p, [vec![], vec![0], vec![1, 2]]);
    }

    #[test]
    fn a_shadow_is_planned_when_its_glass_is_outside() {
        let mut g = glass(100, -60, 50, 50, 1);
        if let Some(r) = &mut g.glass {
            r.shadow = r.body.grow(32);
        }
        g.bounds = g.bounds.grow(32);
        assert_eq!(passes(&[g]), [vec![], vec![0]]);
    }

    #[test]
    fn nothing_outside_the_window_is_planned() {
        assert!(passes(&[glass(-200, 0, 50, 50, 1), shape(700, 0, 5, 5, 1)]).is_empty());
    }

    #[test]
    fn deep_stacks_end_in_the_last_pass() {
        let items: Vec<_> = (0..100).map(|i| glass(50, 50, 100, 100, i)).collect();
        assert_eq!(passes(&items).len(), MAX_PASSES);
    }

    /// The passes as they are meant, one cell after the other.
    fn passes_by_cell(items: &[Item]) -> Vec<Vec<u32>> {
        let screen = Area::new(0, 0, SIZE.0, SIZE.1);
        let mut cells = vec![(0_u8, 0_u8); ((SIZE.0 / CELL) * (SIZE.1 / CELL)) as usize];
        let inside = |a: Area| {
            let g = if a.is_empty() { Area::default() } else { a.align(CELL) };
            let (columns, rows) = (g.x0 / CELL..g.x1 / CELL, g.y0 / CELL..g.y1 / CELL);
            rows.flat_map(move |y| columns.clone().map(move |x| (y * SIZE.0 / CELL + x) as usize))
        };
        let mut out: Vec<Vec<u32>> = Vec::new();
        for (index, item) in items.iter().enumerate() {
            let bounds = item.bounds.intersect(screen);
            let body = item.glass.map_or(bounds, |g| g.body.intersect(bounds));
            let shade = item.glass.map_or(Area::default(), |g| g.shadow.intersect(bounds));
            let body = if body.is_empty() { shade } else { body };
            if body.is_empty() {
                continue;
            }
            let drawn = inside(body).map(|i| cells[i].0).max().unwrap_or(0);
            let shadow = inside(body).map(|i| cells[i].1).max().unwrap_or(0);
            let below = inside(shade).map(|i| cells[i].0).max().unwrap_or(0).saturating_sub(1);
            let pass = match item.glass {
                None => drawn.saturating_sub(1).max(shadow),
                Some(_) => drawn.max(shadow).max(below).clamp(1, MAX_PASSES as u8 - 1),
            };
            inside(shade).for_each(|i| cells[i].1 = cells[i].1.max(pass));
            inside(body).for_each(|i| cells[i].0 = pass + 1);
            out.resize_with(out.len().max(pass as usize + 1), Vec::new);
            out[pass as usize].push(index as u32);
        }
        out
    }

    #[test]
    fn whole_rows_give_the_same_passes_as_single_cells() {
        let mut state = 1;
        let mut random = |most: i32| {
            state = mix(state, 7);
            (state % most as u64) as i32
        };
        let mut planner = Planner::default();
        for round in 0..200 {
            let items: Vec<Item> = (0..40)
                .map(|i| {
                    let most = if random(4) == 0 { 700 } else { 90 };
                    let (x, y) = (random(720) - 60, random(720) - 60);
                    let (w, h) = (random(most), random(most));
                    if random(3) > 0 {
                        return shape(x, y, w, h, i);
                    }
                    let mut g = glass(x, y, w, h, i);
                    if let Some(r) = &mut g.glass {
                        r.shadow = r.body.grow(random(40));
                    }
                    g.bounds = g.bounds.grow(random(40));
                    g
                })
                .collect();
            // The same planner every time, which must not remember the cells of the last frame.
            assert_eq!(*planner.plan(SIZE, &items).passes, passes_by_cell(&items), "round {round}");
        }
    }

    #[test]
    fn a_still_window_draws_nothing() {
        let items = [shape(0, 0, 640, 640, 1), glass(50, 50, 50, 50, 2)];
        let mut p = Planner::default();
        assert_eq!(p.plan(SIZE, &items).redraw, [Area::new(0, 0, 640, 640)]);
        let again = p.plan(SIZE, &items);
        assert!(again.redraw.is_empty() && again.captures.iter().all(|c| c.areas.is_empty()));
    }

    /// A planner that remembers its last frame plans the same as one that forgets its items, and
    /// only knows what the tiles looked like.
    #[test]
    fn remembering_the_items_changes_no_plan() {
        let mut state = 9;
        let mut random = |most: usize| {
            state = mix(state, 5);
            (state % most as u64) as usize
        };
        let mut items: Vec<Item> = (0..36)
            .map(|i| {
                let (x, y) = (i % 6 * 100, i / 6 * 95);
                let hash = mix(1, i as u64);
                if i % 4 == 0 { glass(x, y, 70, 50, hash) } else { shape(x, y, 130, 80, hash) }
            })
            .collect();
        let (mut quick, mut thorough) = (Planner::default(), Planner::default());
        let (mut still, mut moved) = (0, 0);
        for round in 0..600 {
            let (a, b) = (random(items.len()), random(items.len()));
            match random(7) {
                0 => items[a].hash = mix(2, random(6) as u64),
                1 => {
                    let by = random(50) as i32 - 25;
                    let area = &mut items[a].bounds;
                    (area.y0, area.y1) = (area.y0 + by, area.y1 + by);
                }
                2 => items.swap(a, b),
                3 if items.len() > 12 => _ = items.remove(a),
                4 => items.insert(a, items[b]),
                5 if round % 4 == 0 => {
                    quick.invalidate();
                    thorough.invalidate();
                }
                _ => {}
            }
            thorough.items.clear();
            let plan = quick.plan(SIZE, &items);
            assert_eq!(plan, thorough.plan(SIZE, &items), "round {round}");
            if plan.redraw.is_empty() { still += 1 } else { moved += 1 }
        }
        assert!(still > 60 && moved > 200, "{still} {moved}");
    }

    #[test]
    fn endless_glass_copies_the_whole_window() {
        let mut item = glass(0, 0, 640, 640, 1);
        item.bounds = Area::new(i32::MIN, i32::MIN, i32::MAX, i32::MAX);
        item.glass = item.glass.map(|g| Reads { read: item.bounds, ..g });
        let plan = Planner::default().plan(SIZE, &[shape(0, 0, 640, 640, 2), item]);
        assert_eq!(plan.captures[1].areas, [Area::new(0, 0, 640, 640)]);
    }

    #[test]
    fn the_order_of_what_lies_on_a_tile_matters() {
        let items = [shape(0, 0, 20, 20, mix(1, 1)), shape(0, 0, 20, 20, mix(1, 2))];
        let mut p = Planner::default();
        p.plan(SIZE, &items);
        let swapped = [items[1], items[0]];
        assert_eq!(p.plan(SIZE, &swapped).redraw, [Area::new(0, 0, 32, 32)]);
    }

    #[test]
    fn far_changes_are_drawn_separately() {
        let mut items =
            [shape(0, 0, 640, 640, 1), shape(5, 5, 10, 10, 2), shape(600, 600, 10, 10, 3)];
        let mut p = Planner::default();
        p.plan(SIZE, &items);
        items[1].hash = 8;
        items[2].hash = 9;
        let r = p.plan(SIZE, &items).redraw;
        assert_eq!(r, [Area::new(0, 0, 32, 32), Area::new(576, 576, 640, 640)]);
    }

    #[test]
    fn glass_looks_again_only_when_something_below_changes() {
        let mut items = [
            shape(0, 0, 640, 640, 1),
            shape(60, 60, 10, 10, 2),
            glass(50, 50, 100, 100, 3),
            glass(80, 80, 40, 40, 4),
            glass(400, 400, 40, 40, 5),
            shape(410, 410, 5, 5, 6),
        ];
        let mut p = Planner::default();
        p.plan(SIZE, &items);
        items[5].hash = 7;
        assert_eq!(p.plan(SIZE, &items).rereads, [false; 6], "a label above does not matter");
        items[1].hash = 8;
        let plan = p.plan(SIZE, &items);
        assert_eq!(plan.rereads, [false, false, true, true, false, false]);
        for capture in &plan.captures {
            for c in &capture.areas {
                assert!(plan.redraw.iter().any(|r| r.intersect(*c) == *c));
            }
        }
    }

    #[test]
    fn redrawn_areas_never_overlap() {
        let mut seed = 7u64;
        let mut random = |n: u64| {
            seed = mix(seed, 1);
            (seed % n) as usize
        };
        for round in 0..200 {
            // Every other time there are very many of them.
            let (side, most) = if round % 2 == 0 { (20, 40) } else { (60, 1500) };
            let mut dirty = vec![false; side * side];
            for _ in 0..random(most) {
                dirty[random((side * side) as u64)] = true;
            }
            let wanted = dirty.clone();
            let found = areas(&mut dirty, side as i32);
            assert!(found.len() <= MAX_AREAS);
            for (i, a) in found.iter().enumerate() {
                assert!(found[..i].iter().all(|b| !a.overlaps(*b)));
            }
            for (i, _) in wanted.iter().enumerate().filter(|w| *w.1) {
                let (x, y) = ((i % side) as i32 * 32, (i / side) as i32 * 32);
                let t = Area::new(x, y, x + 32, y + 32);
                assert!(found.iter().any(|a| a.intersect(t) == t));
            }
        }
    }

    #[test]
    fn many_small_changes_are_joined_at_once() {
        // Every other tile of a window of 3840 by 2160 points.
        let mut dirty: Vec<bool> = (0..120 * 68).map(|i| (i % 120 + i / 120) % 2 == 0).collect();
        let start = std::time::Instant::now();
        let found = areas(&mut dirty, 120);
        assert!(start.elapsed().as_millis() < 500, "{:?}", start.elapsed());
        assert!(found.len() <= MAX_AREAS);
    }
}
