//! The part of a picture to keep.

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::{
    Color, Corners, Cursor, ImageId, Rect, Response, Sense, Ui, Vec2, Widget, rect, vec2,
};

use crate::numbers::steps;
use crate::util::{Text, changed};

/// Lets the user choose a part of a picture, such as for a photo of a person. The part can be moved, and pulled
/// at its corners and edges. The arrow keys move it as well.
///
/// The part is in fractions of the picture, from 0 to 1. [`Crop::pixels`] tells which pixels these are.
///
/// ```
/// use alovira_core::{ImageId, Rect, Ui, vec2};
/// use alovira_widgets::Crop;
///
/// fn photo(ui: &mut Ui, photo: ImageId, part: &mut Rect) {
///     let size = vec2(1600.0, 900.0);
///     ui.add(Crop::new("Photo", photo, size, part).ratio(1.0).round());
///     let [x, y, width, height] = Crop::pixels(*part, size);
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Crop<'a> {
    name: Text<'a>,
    image: ImageId,
    size: Vec2,
    part: &'a mut Rect,
    ratio: Option<f32>,
    round: bool,
    height: f32,
}

/// What the pointer holds: which edges move, as -1 for the left or upper one, 1 for the other, and 0 for none.
type Hold = (i8, i8);

/// The least that is left of a picture, in fractions.
const LEAST: f32 = 0.04;

impl<'a> Crop<'a> {
    /// A picture with its size in pixels, and the part that is kept. A part that is empty becomes as large as
    /// it can be.
    pub fn new(name: impl Into<Text<'a>>, image: ImageId, size: Vec2, part: &'a mut Rect) -> Self {
        let size = size.max(Vec2::splat(1.0));
        Self { name: name.into(), image, size, part, ratio: None, round: false, height: 320.0 }
    }

    /// Keeps the width of the part this many times its height, such as 1 for a square or `16.0 / 9.0`.
    pub fn ratio(mut self, ratio: f32) -> Self {
        self.ratio = Some(ratio).filter(|r| r.is_finite() && *r > 0.0);
        self
    }

    /// Shows the part as a circle, or as an ellipse. It stays a rectangle.
    pub fn round(mut self) -> Self {
        self.round = true;
        self
    }

    /// Most height in points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(60.0);
        self
    }

    /// Left edge, upper edge, width and height of a part in whole pixels. It has at least one, and lies inside
    /// of the picture.
    pub fn pixels(part: Rect, size: Vec2) -> [u32; 4] {
        let part = if is_finite(part) { part } else { WHOLE };
        let axis = |from: f32, to: f32, size: f32| {
            let size = size.max(1.0).round();
            let from = (from * size).round().clamp(0.0, size - 1.0);
            let to = (to * size).round().clamp(from + 1.0, size);
            (from as u32, (to - from) as u32)
        };
        let (x, width) = axis(part.min.x, part.max.x, size.x);
        let (y, height) = axis(part.min.y, part.max.y, size.y);
        [x, y, width, height]
    }

    /// The ratio in fractions of the picture.
    fn shape(&self) -> Option<f32> {
        self.ratio.map(|r| r * self.size.y / self.size.x)
    }
}

const WHOLE: Rect = Rect::from_min_max(Vec2::ZERO, Vec2::splat(1.0));

fn is_finite(part: Rect) -> bool {
    [part.min.x, part.min.y, part.max.x, part.max.y].iter().all(|v| v.is_finite())
}

/// The part made right: inside of the picture, and with its shape.
fn mended(part: Rect, shape: Option<f32>) -> Rect {
    let good = is_finite(part) && part.width() > 0.0 && part.height() > 0.0;
    let part = if good { part } else { WHOLE };
    let mut size = part.size().min(Vec2::splat(1.0)).max(Vec2::splat(LEAST));
    if let Some(shape) = shape {
        // The largest with this shape that fits into it.
        size = vec2(size.x.min(size.y * shape), size.y.min(size.x / shape));
        let grow = (LEAST / size.x.min(size.y)).max(1.0);
        size = size * grow.min(1.0 / size.x).min(1.0 / size.y);
    }
    let least = size * 0.5;
    let center = part.center().max(least).min(Vec2::splat(1.0) - least);
    Rect::from_center_size(center, size)
}

/// Moves the edges that are held to where the pointer is.
fn pulled(part: Rect, (x, y): Hold, to: Vec2, shape: Option<f32>) -> Rect {
    let to = to.max(Vec2::ZERO).min(Vec2::splat(1.0));
    let side = |hold: i8, from: f32, till: f32, to: f32| match hold {
        -1 => (to.min(till - LEAST).max(0.0), till),
        1 => (from, to.max(from + LEAST).min(1.0)),
        _ => (from, till),
    };
    let (left, right) = side(x, part.min.x, part.max.x, to.x);
    let (top, bottom) = side(y, part.min.y, part.max.y, to.y);
    let Some(shape) = shape else {
        return Rect::from_min_max(vec2(left, top), vec2(right, bottom));
    };
    // The other side follows, and what is not held stays in its place.
    let wanted = match (x, y) {
        (0, _) => (bottom - top) * shape,
        (_, 0) => right - left,
        _ => (right - left).max((bottom - top) * shape),
    };
    let room = |hold: i8, from: f32, till: f32| match hold {
        -1 => till,
        1 => 1.0 - from,
        _ => 2.0 * (0.5 * (from + till)).min(1.0 - 0.5 * (from + till)),
    };
    let most = room(x, part.min.x, part.max.x).min(room(y, part.min.y, part.max.y) * shape);
    let wide = wanted.max(LEAST.max(LEAST * shape)).min(most);
    let place = |hold: i8, from: f32, till: f32, size: f32| match hold {
        -1 => till - size,
        1 => from,
        _ => 0.5 * (from + till - size),
    };
    let size = vec2(wide, wide / shape);
    let min =
        vec2(place(x, part.min.x, part.max.x, size.x), place(y, part.min.y, part.max.y, size.y));
    Rect::from_min_size(min, size)
}

/// What is held at a place of the screen.
fn hold_at(shown: Rect, at: Vec2, reach: f32) -> Option<Hold> {
    if !shown.expand(reach).contains(at) {
        return None;
    }
    // In a small part there still is room to move it.
    let near = |v: f32, from: f32, till: f32| {
        let inside = reach.min(0.25 * (till - from));
        if v < from + inside {
            -1
        } else if v > till - inside {
            1
        } else {
            0
        }
    };
    Some((near(at.x, shown.min.x, shown.max.x), near(at.y, shown.min.y, shown.max.y)))
}

/// The same part at another place inside of the picture.
fn moved(part: Rect, to: Vec2) -> Rect {
    let min = to.max(Vec2::ZERO).min(Vec2::splat(1.0) - part.size());
    Rect::from_min_size(min, part.size())
}

/// Where a part is on the screen.
fn on_screen(part: Rect, picture: Rect) -> Rect {
    let at = |p: Vec2| picture.min + vec2(p.x * picture.width(), p.y * picture.height());
    Rect::from_min_max(at(part.min), at(part.max))
}

/// Moves the part or its edges with the pointer. Returns what is held.
fn pull(
    ui: &mut Ui,
    r: &Response,
    part: &mut Rect,
    shape: Option<f32>,
    reach: f32,
) -> Option<Hold> {
    let to_part = |p: Vec2| {
        let at = p - r.rect.min;
        vec2(at.x / r.rect.width(), at.y / r.rect.height())
    };
    // What is held, and how far the pointer is from it.
    let mut held: Option<(Hold, Vec2)> = ui.ctx.take(r.id);
    if r.pressed {
        held = r.pointer.and_then(|p| {
            let hold = hold_at(on_screen(*part, r.rect), p, reach)?;
            let edge = |hold: i8, from: f32, till: f32| if hold > 0 { till } else { from };
            let x = edge(hold.0, part.min.x, part.max.x);
            let y = edge(hold.1, part.min.y, part.max.y);
            Some((hold, vec2(x, y) - to_part(p)))
        });
    }
    let (hold, off) = held.filter(|_| r.held)?;
    ui.ctx.set(r.id, (hold, off));
    // Without a move, rounding would still change it a little.
    if let Some(p) = r.pointer.filter(|_| r.delta != Vec2::ZERO) {
        let to = to_part(p) + off;
        *part = if hold == (0, 0) { moved(*part, to) } else { pulled(*part, hold, to, shape) };
    }
    Some(hold)
}

/// Shows which way something can be pulled.
fn cursor_of(hold: Hold) -> Cursor {
    match hold {
        (0, 0) => Cursor::Grab,
        (_, 0) => Cursor::ResizeHorizontal,
        (0, _) => Cursor::ResizeVertical,
        (a, b) if a == b => Cursor::ResizeDiagonal,
        _ => Cursor::ResizeAntiDiagonal,
    }
}

impl Crop<'_> {
    /// Draws the picture, dark but for the part, which has lines and corners.
    fn draw(&self, ui: &mut Ui, picture: Rect, part: Rect, held: bool) {
        const DIM: f32 = 0.55;
        let shown = on_screen(part, picture);
        let corners = if self.round { Corners::Capsule } else { Corners::Sharp };
        let accent = ui.ctx.theme.accent;
        let mut painter = ui.painter();
        painter.image(picture, Corners::Sharp, self.image);
        painter.fill(picture, Corners::Sharp, Color::BLACK.alpha(DIM));
        painter.image_part(shown, corners, self.image, part, Color::WHITE);
        let line = Color::WHITE.alpha(if held { 0.55 } else { 0.28 });
        let mut inside = painter.clipped(shown);
        for i in 1..3 {
            let k = i as f32 / 3.0;
            let (x, y) = (shown.min.x + k * shown.width(), shown.min.y + k * shown.height());
            if !self.round {
                inside.fill(rect(x - 0.5, shown.min.y, 1.0, shown.height()), 0.0, line);
                inside.fill(rect(shown.min.x, y - 0.5, shown.width(), 1.0), 0.0, line);
            }
        }
        let mut painter = ui.painter();
        if self.round {
            painter.stroke(shown, corners, 1.5, Color::WHITE);
        }
        painter.stroke(shown, Corners::Sharp, 1.0, Color::WHITE.alpha(0.8));
        let long = 18f32.min(0.3 * shown.width().min(shown.height()));
        for (x, right) in [(shown.min.x, 1.0), (shown.max.x, -1.0)] {
            for (y, down) in [(shown.min.y, 1.0), (shown.max.y, -1.0)] {
                let at = vec2(x, y);
                let across = Rect::from_min_max(at, at + vec2(right * long, down * 4.0));
                let along = Rect::from_min_max(at, at + vec2(right * 4.0, down * long));
                for bar in [across, along] {
                    let bar = Rect::from_min_max(bar.min.min(bar.max), bar.min.max(bar.max));
                    painter.fill(bar, 0.0, if held { accent } else { Color::WHITE });
                }
            }
        }
    }
}

impl Widget for Crop<'_> {
    /// The response tells whether the part changed.
    fn show(self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        let id = ui.name(("crop", &*self.name));
        let before = *self.part;
        let shape = self.shape();
        let mut part = mended(before, shape);
        // Rounding is no change.
        let near = |a: Rect, b: Rect| (a.min - b.min).length() + (a.max - b.max).length() < 1e-4;
        if near(part, before) {
            part = before;
        }
        let room = ui.available_width().max(1.0);
        let k = (room / self.size.x).min(self.height / self.size.y);
        let mut r = ui.allocate_response(id, self.size * k, Sense::Press);
        ui.focusable(&r);
        let picture = r.rect;
        let reach = if ui.ctx.input.touch { 26.0 } else { 14.0 };
        let held = pull(ui, &r, &mut part, shape, reach);
        if r.focused {
            let step = if ui.ctx.input.modifiers.shift { 0.1 } else { 0.01 };
            let x = steps(ui, [Key::Right, Key::Left]) as f32;
            let y = steps(ui, [Key::Down, Key::Up]) as f32;
            if x != 0.0 || y != 0.0 {
                part = moved(part, part.min + vec2(x, y) * step);
            }
        }
        let shown = on_screen(part, picture);
        let pointer = r.pointer.filter(|_| r.hovered || r.held);
        if let Some(hold) = held.or_else(|| hold_at(shown, pointer?, reach)) {
            ui.ctx.set_cursor(cursor_of(hold));
        }
        self.draw(ui, picture, part, held.is_some());
        ui.focus_ring(id, shown, Corners::Sharp);
        let new = part != before;
        *self.part = part;
        r = changed(r, new);
        ui.describe(|| {
            let [x, y, width, height] = Self::pixels(part, self.size);
            let said = format!("{width} \u{D7} {height}, {x}, {y}");
            AccessNode::new(id, Role::Image, picture, &*self.name).value(said)
        });
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Rect, b: Rect) -> bool {
        (a.min - b.min).length() + (a.max - b.max).length() < 1e-4
    }

    #[test]
    fn a_part_stays_in_the_picture_and_keeps_its_shape() {
        let all = rect(0.0, 0.0, 1.0, 1.0);
        assert!(close(mended(Rect::default(), None), all));
        assert!(close(mended(rect(0.0, 0.0, f32::NAN, 1.0), None), all));
        // A square of a picture that is twice as wide as high.
        assert!(close(mended(all, Some(0.5)), rect(0.25, 0.0, 0.5, 1.0)));
        assert!(close(mended(rect(0.8, 0.8, 0.5, 0.5), None), rect(0.5, 0.5, 0.5, 0.5)));
        let tiny = mended(rect(0.5, 0.5, 1e-9, 1e-9), Some(20.0));
        assert!(tiny.width() <= 1.0 && tiny.height() > 0.0 && tiny.min.x >= -1e-6, "{tiny:?}");
    }

    #[test]
    fn edges_follow_the_pointer() {
        let part = rect(0.2, 0.2, 0.4, 0.4);
        assert!(close(pulled(part, (1, 1), vec2(0.9, 2.0), None), rect(0.2, 0.2, 0.7, 0.8)));
        let least = pulled(part, (-1, 0), vec2(0.9, 0.0), None);
        assert!((least.width() - LEAST).abs() < 1e-5 && least.max.x == part.max.x);
        // With a shape, the corner at the other end does not move.
        let more = pulled(part, (-1, -1), vec2(0.1, 0.15), Some(1.0));
        assert!(close(more, rect(0.1, 0.1, 0.5, 0.5)), "{more:?}");
        for hold in [(-1, -1), (1, 1), (-1, 1), (0, 1), (1, 0)] {
            for to in [vec2(-3.0, 5.0), vec2(9.0, -2.0), vec2(0.3, 0.3)] {
                for shape in [None, Some(0.4), Some(3.0)] {
                    let p = pulled(mended(part, shape), hold, to, shape);
                    let inside =
                        p.min.x > -1e-4 && p.min.y > -1e-4 && p.max.x < 1.0001 && p.max.y < 1.0001;
                    assert!(inside && p.width() > 0.0 && p.height() > 0.0, "{hold:?} {to:?} {p:?}");
                    let kept = shape.is_none_or(|s| (p.width() / p.height() - s).abs() < 1e-3);
                    assert!(kept, "{hold:?} {to:?} {shape:?} {p:?}");
                }
            }
        }
    }

    #[test]
    fn pixels_are_whole_and_inside() {
        let size = vec2(101.0, 50.0);
        assert_eq!(Crop::pixels(rect(0.0, 0.0, 1.0, 1.0), size), [0, 0, 101, 50]);
        assert_eq!(Crop::pixels(rect(1.0, 1.0, 0.0, 0.0), size), [100, 49, 1, 1]);
    }
}
