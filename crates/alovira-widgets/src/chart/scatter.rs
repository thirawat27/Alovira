//! Points with two numbers each.

use std::ops::RangeInclusive;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, Id, Rect, Response, Sense, Ui, Vec2, Widget, vec2};

use super::axis::{Axis, draw_axis, draw_axis_below, number};
use super::usual_color;
use super::view::{View, Views};
use super::words::{TipLine, draw_names, show_tip};
use crate::util::Text;

/// The smallest part of the whole that can be looked at.
const LEAST: f32 = 0.002;

#[derive(Clone, Debug)]
struct Group<'a> {
    name: Text<'a>,
    points: &'a [(f32, f32)],
    color: Option<Color>,
}

/// Shows how two numbers belong together, with a dot for each pair. Every group has its color.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::Scatter;
///
/// fn plants(ui: &mut Ui, basil: &[(f32, f32)], mint: &[(f32, f32)]) {
///     let light = Scatter::new("Light and height").points("Basil", basil).points("Mint", mint);
///     ui.add(light.units(" h", " cm").zooms());
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Scatter<'a> {
    name: Text<'a>,
    groups: Vec<Group<'a>>,
    units: [Text<'a>; 2],
    ranges: [Option<RangeInclusive<f32>>; 2],
    height: f32,
    size: f32,
    zooms: bool,
}

impl<'a> Scatter<'a> {
    /// A chart without any points yet. Screen readers read its name.
    pub fn new(name: impl Into<Text<'a>>) -> Self {
        Self {
            name: name.into(),
            groups: Vec::new(),
            units: ["".into(), "".into()],
            ranges: [None, None],
            height: 240.0,
            size: 7.0,
            zooms: false,
        }
    }

    /// Adds a group of points, each with how far to the right and how far up it is. Those with a
    /// number that is not finite are left out.
    pub fn points(mut self, name: impl Into<Text<'a>>, points: &'a [(f32, f32)]) -> Self {
        self.groups.push(Group { name: name.into(), points, color: None });
        self
    }

    /// Color of the group that was added last.
    pub fn tint(mut self, color: Color) -> Self {
        if let Some(g) = self.groups.last_mut() {
            g.color = Some(color);
        }
        self
    }

    /// What follows the numbers below, and those at the side.
    pub fn units(mut self, below: impl Into<Text<'a>>, side: impl Into<Text<'a>>) -> Self {
        self.units = [below.into(), side.into()];
        self
    }

    /// Limits of the numbers below. Otherwise they follow the points.
    pub fn range_x(mut self, range: RangeInclusive<f32>) -> Self {
        self.ranges[0] = Some(range);
        self
    }

    /// Limits of the numbers at the side. Otherwise they follow the points.
    pub fn range_y(mut self, range: RangeInclusive<f32>) -> Self {
        self.ranges[1] = Some(range);
        self
    }

    /// Height in points, with everything.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Size of the dots. Usually 7.
    pub fn dots(mut self, size: f32) -> Self {
        self.size = if size.is_finite() { size.clamp(1.0, 60.0) } else { 7.0 };
        self
    }

    /// Lets the user look at a part, in the same way as [`Chart::zooms`](crate::Chart::zooms).
    pub fn zooms(mut self) -> Self {
        self.zooms = true;
        self
    }

    fn color_of(&self, i: usize, dark: bool) -> Color {
        self.groups[i].color.unwrap_or(usual_color(i, dark))
    }

    /// The points that can be shown.
    fn known(&self) -> impl Iterator<Item = (usize, usize, Vec2)> {
        self.groups.iter().enumerate().flat_map(|(n, g)| {
            let finite = |p: &(f32, f32)| p.0.is_finite() && p.1.is_finite();
            let points = g.points.iter().enumerate().filter(move |(_, p)| finite(p));
            points.map(move |(i, p)| (n, i, vec2(p.0.clamp(-1e36, 1e36), p.1.clamp(-1e36, 1e36))))
        })
    }

    /// The numbers along one side, for the part that is seen.
    fn axis(&self, side: usize, view: View, count: f32) -> Axis {
        let given = self.ranges[side].as_ref();
        let given = given.filter(|r| r.end() > r.start() && (r.end() - r.start()).is_finite());
        let whole = if let Some(r) = given {
            Axis::exactly(*r.start(), *r.end(), count)
        } else {
            let of = |p: Vec2| if side == 0 { p.x } else { p.y };
            let ends = self.known().map(|p| of(p.2));
            let (low, high) = ends.fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(v), h.max(v)));
            let (low, high) = if low > high { (0.0, 1.0) } else { (low, high) };
            Axis::around(low, high, count)
        };
        if view.is_whole() {
            return whole;
        }
        let long = whole.high - whole.low;
        let low = whole.low + view.from * long;
        Axis::exactly(low, low + view.size * long, count)
    }
}

/// Which small squares of a place have a dot already, each in one bit.
struct Cells {
    corner: Vec2,
    /// Squares in a point.
    scale: f32,
    row: usize,
    bits: Vec<u64>,
}

impl Cells {
    fn new(place: Rect, scale: f32) -> Self {
        let along = |length: f32| (length.max(0.0) * scale).ceil() as usize + 1;
        let (row, rows) = (along(place.width()), along(place.height()));
        Self { corner: place.min, scale, row, bits: vec![0; (row * rows).div_ceil(64)] }
    }

    /// Takes the square around a point. Returns whether it was free.
    fn take(&mut self, at: Vec2) -> bool {
        let cell = (at - self.corner) * self.scale;
        let i = cell.y as usize * self.row + cell.x as usize;
        let Some(bits) = self.bits.get_mut(i / 64) else { return true };
        let before = *bits;
        *bits |= 1 << (i % 64);
        *bits != before
    }

    fn clear(&mut self) {
        self.bits.fill(0);
    }
}

/// Where the points are drawn.
struct Room {
    plot: Rect,
    /// The plot with the dots at its edge.
    clip: Rect,
    below: Axis,
    side: Axis,
}

impl Room {
    fn place(&self, p: Vec2) -> Vec2 {
        let (x, y) = (self.below.part(p.x), self.side.part(p.y));
        vec2(self.plot.min.x + x * self.plot.width(), self.plot.max.y - y * self.plot.height())
    }
}

/// The point next to the pointer: its group, its place in that, and where it is drawn.
type Nearest = (usize, usize, Vec2);

impl Scatter<'_> {
    /// Draws the dots, and finds the one next to the pointer.
    fn draw_dots(&self, ui: &mut Ui, room: &Room, pointer: Option<Vec2>) -> Option<Nearest> {
        /// How far the pointer may be from the edge of a dot.
        const REACH: f32 = 14.0;
        /// More points than this are drawn differently.
        const MANY: usize = 400;
        let dark = ui.surface.darkness > 0.5;
        let mut nearest: Option<(f32, Nearest)> = None;
        let many = self.groups.iter().map(|g| g.points.len()).sum::<usize>() > MANY;
        // Where many lie over each other it is darker.
        let ink = if many { 0.5 } else { 0.8 };
        // Of points in the same half of a dot one is enough, or a million of them would take long.
        let mut taken = Cells::new(room.clip, 4.0 / self.size.max(2.0));
        let mut group = 0;
        for (n, i, p) in self.known() {
            let at = room.place(p);
            if !room.clip.contains(at) {
                continue;
            }
            if let Some(pointer) = pointer {
                let far = (at - pointer).length();
                if far < REACH + 0.5 * self.size && nearest.is_none_or(|b| far < b.0) {
                    nearest = Some((far, (n, i, at)));
                }
            }
            if n != group {
                taken.clear();
                group = n;
            }
            if many && !taken.take(at) {
                continue;
            }
            let dot = Rect::from_center_size(at, Vec2::splat(self.size));
            let color = self.color_of(n, dark).fade(ink);
            ui.painter().clipped(room.clip).fill(dot, Corners::Capsule, color);
        }
        nearest.map(|n| n.1)
    }

    /// Marks a point and tells its numbers.
    fn tell(&self, ui: &mut Ui, id: Id, room: &Room, (n, i, at): Nearest) {
        let color = self.color_of(n, ui.surface.darkness > 0.5);
        let dot = Rect::from_center_size(at, Vec2::splat(self.size + 6.0));
        ui.painter().stroke(dot, Corners::Capsule, 2.0, color);
        let (x, y) = self.groups[n].points[i];
        let say = |v: f32, axis: Axis, unit: &str| number(v, axis.decimals() + 1) + unit;
        let (x, y) = (say(x, room.below, &self.units[0]), say(y, room.side, &self.units[1]));
        let title = if self.groups.len() > 1 { &*self.groups[n].name } else { "" };
        let lines = [TipLine::new(ui, color, &y, &x)];
        show_tip(ui, id, (room.plot, at.x), title, &lines);
    }
}

impl Widget for Scatter<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        let id = ui.name(("scatter", &*self.name));
        let size = vec2(ui.available_width().max(1.0), self.height);
        let sense = if self.zooms { ui.ctx.drag_sense() } else { Sense::Hover };
        let r = ui.allocate_response(id, size, sense);
        let dark = ui.surface.darkness > 0.5;
        let mut views: Views = ui.ctx.take(id).unwrap_or_default();
        if self.zooms {
            ui.focusable(&r);
            views.follow(ui, &r, (LEAST, Some(LEAST)));
        } else {
            views = Views::default();
        }
        let mut space = r.rect;
        if self.groups.len() > 1 {
            let names: Vec<_> = (self.groups.iter().enumerate())
                .map(|(i, g)| (&*g.name, self.color_of(i, dark)))
                .collect();
            space.min.y += draw_names(ui, space, &names);
            space.min.y = space.min.y.min(space.max.y - 1.0);
        }
        let side = self.axis(1, views.y, (self.height / 45.0).clamp(2.0, 8.0).floor());
        let below = self.axis(0, views.x, (size.x / 90.0).clamp(2.0, 10.0).floor());
        let plot = draw_axis(ui, space, side, &self.units[1], 18.0);
        draw_axis_below(ui, plot, below, &self.units[0], true);

        let room = Room { plot, clip: plot.expand(0.5 * self.size + 1.0), below, side };
        let pointer = r.pointer.filter(|p| r.hovered && !r.held && room.clip.contains(*p));
        if let Some(nearest) = self.draw_dots(ui, &room, pointer) {
            self.tell(ui, id, &room, nearest);
        }
        if self.zooms {
            views.plot = plot;
            views.way_back(ui, id);
            ui.ctx.set(id, views);
            ui.focus_ring(id, r.rect, 8.0);
        }
        ui.describe(|| {
            let say = |g: &Group| format!("{}: {}", g.name, number(g.points.len() as f32, 0));
            let value: Vec<_> = self.groups.iter().map(say).collect();
            AccessNode::new(id, Role::Image, r.rect, &*self.name).value(value.join("; "))
        });
        r
    }
}
