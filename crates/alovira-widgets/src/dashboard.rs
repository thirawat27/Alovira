//! Tiles that the user moves and resizes.

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::spring::SpringVec2;
use alovira_core::{
    Color, Corners, Cursor, Id, Motion, Part, Rect, Response, Sense, Surface, Ui, Vec2, rect, vec2,
};

use crate::numbers::steps;
use crate::util::{Text, changed, fade, glass};

/// A tile of a [`Dashboard`]: its name, and its place in cells.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Tile {
    /// What it shows. No two tiles of a dashboard have the same name.
    pub name: String,
    /// Cells from the left.
    pub x: usize,
    /// Cells from the top.
    pub y: usize,
    /// Width in cells.
    pub width: usize,
    /// Height in cells.
    pub height: usize,
}

impl Tile {
    /// A tile of this many cells. It comes below all others until it gets a place with
    /// [`Tile::at`].
    pub fn new(name: impl Into<String>, width: usize, height: usize) -> Self {
        Self { name: name.into(), x: 0, y: usize::MAX, width, height }
    }

    /// Puts it at a cell, counted from 0.
    pub fn at(mut self, x: usize, y: usize) -> Self {
        (self.x, self.y) = (x, y);
        self
    }

    fn touches(&self, o: &Self) -> bool {
        self.x < o.x + o.width
            && o.x < self.x + self.width
            && self.y < o.y + o.height
            && o.y < self.y + self.height
    }
}

/// Rows that a tile may be high.
const TALLEST: usize = 100;

/// Fits all tiles into the columns, without any two over each other and as far up as they go. The one
/// at `first` gets its place before those that begin in the same row.
fn settle(tiles: &mut [Tile], columns: usize, first: Option<usize>) {
    for t in tiles.iter_mut() {
        t.width = t.width.clamp(1, columns);
        t.height = t.height.clamp(1, TALLEST);
        t.x = t.x.min(columns - t.width);
    }
    let mut order: Vec<usize> = (0..tiles.len()).collect();
    order.sort_by_key(|i| (tiles[*i].y, first != Some(*i), tiles[*i].x));
    for (n, i) in order.iter().enumerate() {
        let done = &order[..n];
        let bottom = done.iter().map(|o| tiles[*o].y + tiles[*o].height).max().unwrap_or(0);
        let mut t = tiles[*i].clone();
        t.y = t.y.min(bottom);
        let free = |t: &Tile| done.iter().all(|o| !tiles[*o].touches(t));
        while !free(&t) {
            t.y += 1;
        }
        while t.y > 0 {
            t.y -= 1;
            if !free(&t) {
                t.y += 1;
                break;
            }
        }
        tiles[*i].y = t.y;
    }
}

/// Cards in a grid, which the user moves and resizes. The others make room and close gaps by
/// themselves. Keep the tiles to show the same arrangement again.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Dashboard, Tile, Widgets};
///
/// fn start() -> Vec<Tile> {
///     vec![Tile::new("Sales", 8, 3).at(0, 0), Tile::new("Visitors", 4, 3).at(8, 0)]
/// }
///
/// fn home(ui: &mut Ui, tiles: &mut Vec<Tile>) {
///     Dashboard::new("Home").show(ui, tiles, |ui, tile| {
///         ui.heading(tile.name.as_str());
///     });
/// }
/// ```
///
/// With the keys the arrows move a tile, and with Shift they resize it. Where a cell would be narrower
/// than [`Dashboard::least`], the tiles lie below each other and stay where they are.
#[derive(Clone, Debug)]
#[must_use = "it only appears with `show`"]
pub struct Dashboard<'a> {
    name: Text<'a>,
    columns: usize,
    row: f32,
    gap: f32,
    least: f32,
    fixed: bool,
}

/// What the user does with a tile.
#[derive(Clone, Debug)]
struct Hold {
    tile: usize,
    resizes: bool,
    /// How far the pointer went.
    way: Vec2,
    /// All tiles before that.
    before: Vec<Tile>,
}

/// Sizes of the cells in points.
#[derive(Clone, Copy)]
struct Cells {
    min: Vec2,
    pace: Vec2,
    gap: f32,
}

impl Cells {
    fn place(self, t: &Tile) -> Rect {
        let min = self.min + vec2(t.x as f32 * self.pace.x, t.y as f32 * self.pace.y);
        let size = vec2(t.width as f32 * self.pace.x, t.height as f32 * self.pace.y);
        Rect::from_min_size(min, size - Vec2::splat(self.gap))
    }

    /// Where a tile is while the pointer has it.
    fn pulled(self, hold: &Hold) -> Rect {
        let from = self.place(&hold.before[hold.tile]);
        if !hold.resizes {
            return from.translate(hold.way);
        }
        let least = Vec2::splat(self.pace.y.min(self.pace.x) - self.gap).max(Vec2::splat(24.0));
        Rect::from_min_size(from.min, (from.size() + hold.way).max(least))
    }

    /// The tile after a drag this far.
    fn moved(self, t: &Tile, hold: &Hold, columns: usize) -> Tile {
        let cells = (hold.way.x / self.pace.x, hold.way.y / self.pace.y);
        let cells = (cells.0.round() as isize, cells.1.round() as isize);
        moved(t, cells, hold.resizes, columns)
    }
}

impl Hold {
    /// Whether it is more than a click.
    fn moves(&self) -> bool {
        self.way.length() > 3.0
    }
}

impl<'a> Dashboard<'a> {
    /// A dashboard with twelve columns. Screen readers read its name.
    pub fn new(name: impl Into<Text<'a>>) -> Self {
        Self { name: name.into(), columns: 12, row: 72.0, gap: 12.0, least: 44.0, fixed: false }
    }

    /// How many cells there are from left to right.
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = columns.clamp(1, 100);
        self
    }

    /// Height of a cell in points, with the gap below. Usually 72.
    pub fn row_height(mut self, height: f32) -> Self {
        self.row = height.max(20.0);
        self
    }

    /// Points between tiles. Usually 12.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.clamp(0.0, 64.0);
        self
    }

    /// Width of a cell in points below which the tiles lie one below the other. Usually 44.
    pub fn least(mut self, width: f32) -> Self {
        self.least = width.max(0.0);
        self
    }

    /// Keeps all tiles where they are.
    pub fn fixed(mut self) -> Self {
        self.fixed = true;
        self
    }

    /// What the user still holds of these tiles from the last frame.
    fn kept(&self, ui: &mut Ui, id: Id, tiles: &[Tile]) -> Option<Hold> {
        let mut hold = ui.ctx.take::<Option<Hold>>(id).flatten().filter(|h| {
            let same = |(a, b): (&Tile, &Tile)| a.name == b.name;
            h.before.len() == tiles.len() && h.before.iter().zip(tiles).all(same)
        })?;
        // There may be fewer columns than when it was taken.
        settle(&mut hold.before, self.columns, None);
        if ui.ctx.take_escape() {
            ui.ctx.request_repaint();
            return None;
        }
        Some(hold)
    }

    /// Shows what is in each tile. The response tells whether the user changed the arrangement.
    pub fn show(
        self,
        ui: &mut Ui,
        tiles: &mut [Tile],
        mut content: impl FnMut(&mut Ui, &Tile),
    ) -> Response {
        let id = ui.name(("dashboard", &*self.name));
        let width = ui.available_width();
        settle(tiles, self.columns, None);
        let mut pace = vec2((width + self.gap) / self.columns as f32, self.row);
        let mut shown = tiles.to_vec();
        let narrow = pace.x < self.least;
        if narrow {
            pace.x = width + self.gap;
            stack(&mut shown);
        }
        let movable = !self.fixed && !narrow && ui.is_enabled();
        let mut hold = if movable { self.kept(ui, id, tiles) } else { None };
        let cells = Cells { min: ui.cursor(), pace, gap: self.gap };
        if let Some(h) = &hold {
            shown.clone_from(&h.before);
            shown[h.tile] = cells.moved(&h.before[h.tile], h, self.columns);
            settle(&mut shown, self.columns, Some(h.tile));
        }
        let rows = shown.iter().map(|t| t.y + t.height).max().unwrap_or(0);
        let whole = ui.allocate(vec2(width, (rows as f32 * pace.y - self.gap).max(0.0)));
        ui.describe(|| AccessNode::new(id, Role::Group, whole, &*self.name));

        // The one that is held lies above the others.
        let held = hold.as_ref().map(|h| h.tile);
        let mut order: Vec<usize> = (0..shown.len()).filter(|i| Some(*i) != held).collect();
        order.extend(held);
        let mut new = None;
        for i in order {
            let goal = cells.place(&shown[i]);
            let tile = id.with(("tile", &shown[i].name));
            let mine = hold.as_ref().filter(|h| h.tile == i);
            let pulled = mine.filter(|h| h.moves()).map(|h| cells.pulled(h));
            let place = place_now(ui, tile, goal, pulled, whole.min);
            let lifted = mine.is_some_and(|h| h.moves() && !h.resizes);
            let surface = draw_back(ui, tile, place, lifted);
            let name = &shown[i].name;
            let back = take_back(ui, tile, place, name, movable);
            ui.at(tile.with("content"), place.shrink(16.0), |ui| {
                ui.clipped(place, |ui| ui.on_surface(surface, |ui| content(ui, &shown[i])));
            });
            if !movable {
                continue;
            }
            ui.focus_ring(tile, place, ui.ctx.theme.corners_of(Part::Card, 20.0, place.size()));
            let near = back.hovered || back.focused || ui.ctx.input.touch || mine.is_some();
            let near = fade(ui.ctx, tile.with("near"), near);
            let grip = grip(ui, tile.with("grip"), place, near);
            let corner = corner(ui, tile.with("corner"), place, near, surface.secondary());
            for (r, resizes) in [(back, false), (grip, false), (corner, true)] {
                if r.pressed {
                    let before = tiles.to_vec();
                    hold = Some(Hold { tile: i, resizes, way: Vec2::ZERO, before });
                }
                if let Some(h) = hold.as_mut().filter(|h| h.tile == i && h.resizes == resizes) {
                    if r.held {
                        h.way += r.delta;
                    } else if r.released {
                        let dropped = h.moves() && !ui.ctx.input.canceled;
                        new = dropped.then(|| shown.clone());
                        hold = None;
                    }
                }
            }
            if back.focused && hold.is_none() {
                new = new.or(moved_by_keys(ui, tiles, i, self.columns));
            }
        }
        let is_new = new.as_ref().is_some_and(|new| new != tiles);
        if let Some(new) = new.filter(|_| is_new) {
            tiles.clone_from_slice(&new);
            ui.ctx.request_repaint();
        }
        ui.ctx.set(id, hold);
        changed(Response::idle(id, whole), is_new)
    }
}

/// Lays the tiles below each other, each as wide as there is room for.
fn stack(tiles: &mut [Tile]) {
    let mut order: Vec<&mut Tile> = tiles.iter_mut().collect();
    order.sort_by_key(|t| (t.y, t.x));
    let mut y = 0;
    for t in order {
        (t.x, t.y, t.width) = (0, y, 1);
        y += t.height;
    }
}

/// Where a tile is now: where the user pulls it, or on its way to its cells. `page` is the corner of the
/// dashboard, from which it is measured, so that nothing lags behind when that scrolls.
fn place_now(ui: &mut Ui, tile: Id, goal: Rect, pulled: Option<Rect>, page: Vec2) -> Rect {
    let Some(place) = pulled else {
        return ui.ctx.animate_rect(tile, goal.translate(-page), Motion::SMOOTH).translate(page);
    };
    let corners = ui.ctx.theme.corners_of(Part::Card, 20.0, goal.size());
    let accent = ui.ctx.theme.accent;
    ui.painter().fill(goal, corners, accent.alpha(0.18));
    // It goes on from there when it is let go.
    let on_page = place.translate(-page);
    ui.ctx.set(tile.with("center"), SpringVec2::new(on_page.center()));
    ui.ctx.set(tile.with("size"), SpringVec2::new(on_page.size()));
    place
}

/// The surface of a tile, with a shadow while it is lifted.
fn draw_back(ui: &mut Ui, id: Id, place: Rect, lifted: bool) -> Surface {
    let corners = ui.ctx.theme.corners_of(Part::Card, 20.0, place.size());
    let lift = fade(ui.ctx, id.with("lift"), lifted);
    if lift > 0.01 {
        let shade = Color::BLACK.alpha(0.25 * lift);
        ui.painter().shadow(place.translate(vec2(0.0, 8.0)), corners, 24.0, shade);
    }
    let material = ui.ctx.theme.material_of(Part::Card);
    if !material.finish.is_glass() {
        return ui.glass(id.with("back"), glass(place, corners, material), false);
    }
    let color = if ui.surface.darkness > 0.5 { Color::gray(0.13) } else { Color::WHITE };
    ui.painter().fill(place, corners, color.alpha(0.9));
    ui.surface
}

/// Dots at the top that a finger pulls.
fn grip(ui: &mut Ui, id: Id, place: Rect, near: f32) -> Response {
    let spot = rect(place.max.x - 30.0, place.min.y + 4.0, 26.0, 26.0);
    let r = ui.interact(id, spot, Sense::Drag);
    if r.hovered || r.held {
        ui.ctx.set_cursor(Cursor::Grab);
    }
    let ink = ui.surface.tertiary().fade(near);
    for i in 0..6 {
        let at = vec2((i % 2) as f32 - 0.5, (i / 2) as f32 - 1.0) * 5.0;
        let dot = Rect::from_center_size(spot.center() + at, Vec2::splat(2.4));
        ui.painter().fill(dot, Corners::Capsule, ink);
    }
    r
}

/// The corner that resizes a tile.
fn corner(ui: &mut Ui, id: Id, place: Rect, near: f32, ink: Color) -> Response {
    let spot = rect(place.max.x - 22.0, place.max.y - 22.0, 22.0, 22.0);
    let r = ui.interact(id, spot, Sense::Drag);
    if r.hovered || r.held {
        ui.ctx.set_cursor(Cursor::ResizeDiagonal);
    }
    let ink = ink.fade(near * if r.hovered || r.held { 1.0 } else { 0.6 });
    let end = place.max - Vec2::splat(6.0);
    for size in [5.0, 9.0] {
        ui.painter().line(end - vec2(size, 0.0), end - vec2(0.0, size), 1.5, ink);
    }
    r
}

/// Where the arrow keys move a tile, or how large they make it with Shift.
fn moved_by_keys(ui: &mut Ui, tiles: &[Tile], i: usize, columns: usize) -> Option<Vec<Tile>> {
    let resizes = ui.ctx.input.modifiers.shift;
    let x = steps(ui, [Key::Right, Key::Left]) as isize;
    let y = steps(ui, [Key::Down, Key::Up]) as isize;
    if (x, y) == (0, 0) {
        return None;
    }
    let mut all = tiles.to_vec();
    all[i] = moved(&tiles[i], (x, y), resizes, columns);
    // It goes past the tile that is below or above, or it would come back.
    let t = &tiles[i];
    let beside = tiles.iter().filter(|o| o.x < t.x + t.width && t.x < o.x + o.width);
    let next = if y > 0 {
        beside.filter(|o| o.y >= t.y + t.height).map(|o| o.y + 1).min()
    } else {
        beside.filter(|o| y < 0 && o.y + o.height == t.y).map(|o| o.y).min()
    };
    if let Some(y) = next.filter(|_| !resizes) {
        all[i].y = y;
    }
    settle(&mut all, columns, Some(i));
    Some(all)
}

/// A tile some cells further, or larger.
fn moved(t: &Tile, (x, y): (isize, isize), resizes: bool, columns: usize) -> Tile {
    let mut t = t.clone();
    if resizes {
        t.width = t.width.saturating_add_signed(x).clamp(1, columns - t.x);
        t.height = t.height.saturating_add_signed(y).clamp(1, TALLEST);
    } else {
        t.x = t.x.saturating_add_signed(x).min(columns - t.width);
        t.y = t.y.saturating_add_signed(y);
    }
    t
}

/// Takes the pointer and the focus for a tile. A finger scrolls the page there, and pulls the grip.
fn take_back(ui: &mut Ui, id: Id, place: Rect, name: &str, movable: bool) -> Response {
    ui.describe(|| AccessNode::new(id, Role::Group, place, name));
    if !movable {
        return Response::idle(id, place);
    }
    let sense = ui.ctx.drag_sense();
    let mut r = ui.interact(id, place, sense);
    ui.focusable(&r);
    if ui.ctx.has_finger() {
        (r.pressed, r.held, r.released) = (false, false, false);
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    fn places(tiles: &[Tile]) -> Vec<(usize, usize)> {
        tiles.iter().map(|t| (t.x, t.y)).collect()
    }

    #[test]
    fn tiles_never_lie_over_each_other() {
        let mut seed = 7u32;
        let mut random = |most: u32| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 16) as usize % most as usize
        };
        for _ in 0..300 {
            let mut tiles: Vec<Tile> = (0..8)
                .map(|i| Tile::new(i.to_string(), random(9), random(5)).at(random(20), random(9)))
                .collect();
            settle(&mut tiles, 6, Some(random(8)));
            for (i, a) in tiles.iter().enumerate() {
                assert!(a.width > 0 && a.height > 0 && a.x + a.width <= 6);
                assert!(tiles[i + 1..].iter().all(|b| !a.touches(b)), "{tiles:?}");
            }
            let before = tiles.clone();
            settle(&mut tiles, 6, None);
            assert_eq!(tiles, before, "it stays as it is");
        }
    }

    #[test]
    fn others_make_room_and_close_gaps() {
        let mut t =
            [Tile::new("a", 2, 2).at(0, 0), Tile::new("b", 2, 1).at(2, 0), Tile::new("c", 9, 1)];
        settle(&mut t, 4, None);
        assert_eq!(places(&t), [(0, 0), (2, 0), (0, 2)]);
        // Over the first one.
        t[1] = moved(&t[1], (-2, 0), false, 4);
        settle(&mut t, 4, Some(1));
        assert_eq!(places(&t), [(0, 1), (0, 0), (0, 3)]);
        t[0] = moved(&t[0], (99, -99), true, 4);
        settle(&mut t, 4, Some(0));
        assert_eq!((t[0].width, t[0].height, t[2].y), (4, 1, 2));
        settle(&mut [], 4, None);
    }
}
