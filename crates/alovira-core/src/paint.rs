//! What a frame looks like, as a list of things to draw.
//!
//! The list is plain data. A renderer reads it, and tests can look at it without one.

use std::sync::Arc;

use crate::color::Color;
use crate::geometry::{Corners, Insets, Rect, Vec2, rect, vec2};
use crate::icon::Icon;
use crate::id::Id;
use crate::material::Material;
use crate::text::TextLayout;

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

/// Outline of a shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outline {
    /// Place and size.
    pub rect: Rect,
    /// Corner shape.
    pub corners: Corners,
    /// When set, the corners are made for this size and then stretched to the rectangle, so
    /// a squeezed capsule deforms as a whole. The number is the exponent of its curve.
    pub stretched: Option<(Vec2, f32)>,
}

impl Outline {
    /// A shape with corners.
    pub fn new(rect: Rect, corners: impl Into<Corners>) -> Self {
        Self { rect, corners: corners.into(), stretched: None }
    }

    /// Radii and exponent of the corner curve, see [`Corners::curve`].
    pub fn curve(&self) -> (Vec2, f32) {
        let Some((base, exponent)) = self.stretched else {
            return self.corners.curve(self.rect.size());
        };
        let (r, _) = self.corners.curve(base);
        let k = self.rect.size();
        (vec2(r.x * k.x / base.x.max(0.1), r.y * k.y / base.y.max(0.1)), exponent)
    }

    /// Moves the shape.
    pub fn translate(self, by: Vec2) -> Self {
        Self { rect: self.rect.translate(by), ..self }
    }

    /// A capsule made for `base` and stretched to `rect`.
    pub const fn stretched_capsule(rect: Rect, base: Vec2, exponent: f32) -> Self {
        Self { rect, corners: Corners::Capsule, stretched: Some((base, exponent)) }
    }
}

/// Limits drawing to a shape, or to everything outside of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mask {
    /// The shape.
    pub outline: Outline,
    /// Distance over which each side dissolves.
    pub feather: Insets,
    /// Keep the outside instead of the inside.
    pub outside: bool,
}

/// Glass made of one or more shapes that flow into each other.
#[derive(Clone, Debug, PartialEq)]
pub struct Glass {
    /// The shapes, each with its own tint. A transparent tint uses the one of the material.
    pub shapes: Vec<(Outline, Color)>,
    /// How the glass looks.
    pub material: Material,
    /// How far shapes reach out to each other, in points.
    pub fuse: f32,
    /// 0 for light glass, 1 for dark glass.
    pub darkness: f32,
    /// Fades the whole element, 0 to 1.
    pub presence: f32,
    /// Light added evenly to the body.
    pub brightness: f32,
    /// Turns the highlights, in radians.
    pub highlight_angle: f32,
    /// Light where a finger or pointer presses: its place and strength.
    pub glow: Option<(Vec2, f32)>,
    /// Extra shadow over a busy backdrop, 0 to 1.
    pub shadow_boost: f32,
    /// Name under which the renderer reports what lies behind the glass.
    pub measure: Option<Id>,
}

impl Glass {
    /// Glass of one shape.
    pub fn new(outline: Outline, material: Material) -> Self {
        Self::group(vec![(outline, Color::TRANSPARENT)], material)
    }

    /// Glass of several shapes.
    pub fn group(shapes: Vec<(Outline, Color)>, material: Material) -> Self {
        Self {
            shapes,
            material,
            fuse: 12.0,
            darkness: 0.0,
            presence: 1.0,
            brightness: 0.0,
            highlight_angle: 0.0,
            glow: None,
            shadow_boost: 0.0,
            measure: None,
        }
    }

    /// Area of the body, without the shadow.
    pub fn body(&self) -> Rect {
        self.shapes.iter().fold(Rect::ZERO, |r, (s, _)| r.union(s.rect))
    }

    /// Area the element can change, including its shadow.
    pub fn reach(&self) -> Rect {
        let m = &self.material;
        let shadow = 2.0 * m.shadow_radius + m.shadow_offset.abs();
        let shadow = if m.shadow > 0.0 { shadow } else { 0.0 };
        self.body().expand(shadow + 3.0 + 0.3 * self.fuse)
    }
}

/// One kind of drawing.
#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    /// A filled shape.
    Fill {
        /// The shape.
        outline: Outline,
        /// Its color.
        paint: Paint,
    },
    /// A line along the inside of the edge of a shape.
    Stroke {
        /// The shape.
        outline: Outline,
        /// Thickness in points.
        width: f32,
        /// Its color.
        paint: Paint,
    },
    /// A soft shadow of a shape.
    Shadow {
        /// The shape that casts it.
        outline: Outline,
        /// Blur radius in points.
        radius: f32,
        /// Its color.
        color: Color,
    },
    /// A line with round ends.
    Line {
        /// Start.
        from: Vec2,
        /// End.
        to: Vec2,
        /// Thickness in points.
        width: f32,
        /// Its color.
        color: Color,
    },
    /// Part of a ring with round ends, clockwise from the top.
    Arc {
        /// Center of the ring.
        center: Vec2,
        /// Distance from the center to the middle of the stroke.
        radius: f32,
        /// Thickness in points.
        width: f32,
        /// Start angle in radians, 0 is the top.
        start: f32,
        /// Length in radians.
        sweep: f32,
        /// Colors at the start and at the end.
        colors: [Color; 2],
    },
    /// An uploaded image.
    Image {
        /// Place and corners.
        outline: Outline,
        /// Which image.
        image: ImageId,
        /// The part to show, in fractions of the image.
        part: Rect,
        /// Multiplied with the image.
        tint: Color,
    },
    /// An icon.
    Icon {
        /// Square it is drawn in.
        rect: Rect,
        /// Which icon.
        icon: Icon,
        /// Its color.
        color: Color,
    },
    /// Text.
    Text {
        /// Top left corner.
        origin: Vec2,
        /// Shaped text.
        layout: Arc<TextLayout>,
        /// Its color.
        color: Color,
        /// Size relative to the layout.
        scale: f32,
    },
    /// Glass over everything drawn before.
    Glass(Box<Glass>),
    /// Blurs everything drawn before.
    Blur {
        /// Area to blur.
        outline: Outline,
        /// Blur radius in points.
        radius: f32,
        /// How much of the blur shows, 0 to 1.
        amount: f32,
    },
}

impl Op {
    /// Area the drawing can change.
    pub fn reach(&self) -> Rect {
        match self {
            Self::Fill { outline, .. } | Self::Image { outline, .. } => outline.rect.expand(1.0),
            Self::Stroke { outline, .. } => outline.rect.expand(1.0),
            Self::Shadow { outline, radius, .. } => outline.rect.expand(radius * 2.5 + 1.0),
            Self::Line { from, to, width, .. } => {
                Rect::from_min_max(from.min(*to), from.max(*to)).expand(width * 0.5 + 1.0)
            }
            Self::Arc { center, radius, width, .. } => {
                Rect::from_center_size(*center, Vec2::splat(2.0 * radius + width + 2.0))
            }
            Self::Icon { rect, .. } => rect.expand(1.0),
            // Letters may lean out of their line.
            Self::Text { origin, layout, scale, .. } => {
                Rect::from_min_size(*origin, layout.size * *scale).expand(4.0 * scale.max(1.0))
            }
            Self::Glass(g) => g.reach(),
            Self::Blur { outline, .. } => outline.rect.expand(1.0),
        }
    }

    /// The same drawing in another place.
    pub fn translate(mut self, by: Vec2) -> Self {
        match &mut self {
            Self::Fill { outline, .. }
            | Self::Stroke { outline, .. }
            | Self::Shadow { outline, .. }
            | Self::Image { outline, .. }
            | Self::Blur { outline, .. } => *outline = outline.translate(by),
            Self::Line { from, to, .. } => (*from, *to) = (*from + by, *to + by),
            Self::Arc { center, .. } => *center += by,
            Self::Icon { rect, .. } => *rect = rect.translate(by),
            Self::Text { origin, .. } => *origin += by,
            Self::Glass(g) => {
                g.shapes.iter_mut().for_each(|(s, _)| *s = s.translate(by));
                if let Some((at, _)) = &mut g.glow {
                    *at += by;
                }
            }
        }
        self
    }

    /// Whether it needs to read what was drawn before.
    pub fn reads_backdrop(&self) -> bool {
        matches!(self, Self::Glass(_) | Self::Blur { .. })
    }
}

/// A drawing with everything that limits it.
#[derive(Clone, Debug, PartialEq)]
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
        self.draws.extend(other.draws.drain(..).map(|mut d| {
            d.masks.0 += base;
            d.masks.1 += base;
            d
        }));
    }
}

/// What limits a [`Painter`].
#[derive(Clone, Debug, PartialEq)]
pub struct Limits {
    /// Nothing is drawn outside of this rectangle.
    pub clip: Rect,
    /// All of these apply together.
    pub masks: Vec<Mask>,
    /// Multiplied with the opacity of every drawing.
    pub opacity: f32,
    /// Drops every drawing.
    pub hidden: bool,
}

impl Default for Limits {
    fn default() -> Self {
        Self { clip: Rect::EVERYTHING, masks: Vec::new(), opacity: 1.0, hidden: false }
    }
}

/// Adds drawings to a list.
pub struct Painter<'a> {
    list: &'a mut DrawList,
    limits: Limits,
    range: Option<(u32, u32)>,
}

impl<'a> Painter<'a> {
    /// A painter for a list.
    pub fn new(list: &'a mut DrawList, limits: Limits) -> Self {
        Self { list, limits, range: None }
    }

    /// The same painter with its opacity multiplied.
    pub fn faded(mut self, opacity: f32) -> Self {
        self.limits.opacity *= opacity.clamp(0.0, 1.0);
        self
    }

    /// The same painter, also limited to a rectangle.
    pub fn clipped(mut self, clip: Rect) -> Self {
        self.limits.clip = self.limits.clip.intersect(clip);
        self
    }

    /// The same painter, also limited by a mask.
    pub fn masked(mut self, mask: Mask) -> Self {
        self.limits.masks.push(mask);
        self.range = None;
        self
    }

    /// The same painter, limited to the inside of a shape.
    pub fn inside(self, outline: Outline) -> Self {
        self.masked(Mask { outline, feather: Insets::default(), outside: false })
    }

    /// The same painter, limited to the outside of a shape.
    pub fn outside(self, outline: Outline) -> Self {
        self.masked(Mask { outline, feather: Insets::default(), outside: true })
    }

    /// Area the painter can draw in.
    pub fn clip(&self) -> Rect {
        self.limits.clip
    }

    /// Adds a drawing. Invisible ones are left out.
    pub fn add(&mut self, op: Op) {
        let l = &self.limits;
        if l.hidden || l.opacity <= 0.0 || !op.reach().intersects(l.clip) {
            return;
        }
        let range = *self.range.get_or_insert_with(|| {
            let start = self.list.masks.len() as u32;
            self.list.masks.extend_from_slice(&l.masks);
            (start, self.list.masks.len() as u32)
        });
        self.list.draws.push(Draw { op, clip: l.clip, masks: range, opacity: l.opacity });
    }

    /// Fills a shape.
    pub fn fill(&mut self, r: Rect, corners: impl Into<Corners>, paint: impl Into<Paint>) {
        self.fill_outline(Outline::new(r, corners), paint);
    }

    /// Fills an outline.
    pub fn fill_outline(&mut self, outline: Outline, paint: impl Into<Paint>) {
        let paint = paint.into();
        if !paint.is_invisible() && !outline.rect.is_empty() {
            self.add(Op::Fill { outline, paint });
        }
    }

    /// Draws a line along the inside of the edge of a shape.
    pub fn stroke(
        &mut self,
        r: Rect,
        corners: impl Into<Corners>,
        width: f32,
        paint: impl Into<Paint>,
    ) {
        let paint = paint.into();
        if !paint.is_invisible() && width > 0.0 {
            self.add(Op::Stroke { outline: Outline::new(r, corners), width, paint });
        }
    }

    /// Draws a soft shadow of a shape.
    pub fn shadow(&mut self, r: Rect, corners: impl Into<Corners>, radius: f32, color: Color) {
        if color.a > 0.0 {
            self.add(Op::Shadow { outline: Outline::new(r, corners), radius, color });
        }
    }

    /// Draws a line with round ends.
    pub fn line(&mut self, from: Vec2, to: Vec2, width: f32, color: Color) {
        if color.a > 0.0 && width > 0.0 {
            self.add(Op::Line { from, to, width, color });
        }
    }

    /// Draws part of a ring with round ends, clockwise from the top. Angles are in radians.
    pub fn arc(
        &mut self,
        center: Vec2,
        radius: f32,
        width: f32,
        start: f32,
        sweep: f32,
        colors: [Color; 2],
    ) {
        if sweep > 0.0 && width > 0.0 && radius > 0.0 {
            self.add(Op::Arc { center, radius, width, start, sweep, colors });
        }
    }

    /// Draws a whole image.
    pub fn image(&mut self, r: Rect, corners: impl Into<Corners>, image: ImageId) {
        self.image_part(r, corners, image, rect(0.0, 0.0, 1.0, 1.0), Color::WHITE);
    }

    /// Draws a part of an image, given in fractions of it, multiplied with a tint.
    pub fn image_part(
        &mut self,
        r: Rect,
        corners: impl Into<Corners>,
        image: ImageId,
        part: Rect,
        tint: Color,
    ) {
        if !r.is_empty() {
            self.add(Op::Image { outline: Outline::new(r, corners), image, part, tint });
        }
    }

    /// Draws an icon of a size around a point.
    pub fn icon(&mut self, center: Vec2, size: f32, icon: Icon, color: Color) {
        if size > 0.0 && color.a > 0.0 {
            let rect = Rect::from_center_size(center, Vec2::splat(size));
            self.add(Op::Icon { rect, icon, color });
        }
    }

    /// Draws text with its top left corner at `origin`.
    pub fn text(&mut self, origin: Vec2, layout: &Arc<TextLayout>, color: Color) {
        self.text_scaled(origin, layout, color, 1.0);
    }

    /// Draws text at another size than it was laid out for.
    pub fn text_scaled(
        &mut self,
        origin: Vec2,
        layout: &Arc<TextLayout>,
        color: Color,
        scale: f32,
    ) {
        if color.a > 0.0 && scale > 0.0 && !layout.glyphs.is_empty() {
            self.decorate(origin, layout, color, scale, true);
            self.add(Op::Text { origin, layout: layout.clone(), color, scale });
            self.decorate(origin, layout, color, scale, false);
        }
    }

    fn decorate(&mut self, at: Vec2, l: &TextLayout, color: Color, scale: f32, behind: bool) {
        for d in l.decorations.iter().filter(|d| d.behind == behind) {
            let area = Rect::from_min_max(at + d.area.min * scale, at + d.area.max * scale);
            let corners = if behind { Corners::Round(4.0 * scale) } else { Corners::Sharp };
            // Fading text takes all of it along.
            self.fill(area, corners, d.color.map_or(color, |c| c.fade(color.a)));
        }
    }

    /// Draws text in the middle of a rectangle.
    pub fn text_centered(&mut self, r: Rect, layout: &Arc<TextLayout>, color: Color, scale: f32) {
        self.text_scaled(r.center() - layout.size * (scale * 0.5), layout, color, scale);
    }

    /// Draws glass over everything drawn before.
    pub fn glass(&mut self, glass: Glass) {
        if glass.presence > 0.0 && !glass.body().is_empty() {
            self.add(Op::Glass(Box::new(glass)));
        }
    }

    /// Blurs everything drawn before, inside a shape.
    pub fn blur(&mut self, r: Rect, corners: impl Into<Corners>, radius: f32, amount: f32) {
        if radius >= 0.5 && amount > 0.001 && !r.is_empty() {
            self.add(Op::Blur { outline: Outline::new(r, corners), radius, amount });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_invisible_is_drawn() {
        let mut list = DrawList::default();
        let r = rect(0.0, 0.0, 10.0, 10.0);
        Painter::new(&mut list, Limits::default()).fill(r, 2.0, Color::TRANSPARENT);
        Painter::new(&mut list, Limits::default()).faded(0.0).fill(r, 2.0, Color::RED);
        Painter::new(&mut list, Limits::default()).clipped(rect(50.0, 0.0, 5.0, 5.0)).fill(
            r,
            2.0,
            Color::RED,
        );
        assert!(list.draws.is_empty());
        Painter::new(&mut list, Limits::default()).fill(r, 2.0, Color::RED);
        assert_eq!(list.draws.len(), 1);
    }

    #[test]
    fn masks_add_up_and_move_with_their_list() {
        let r = rect(0.0, 0.0, 10.0, 10.0);
        let outline = Outline::new(r, 2.0);
        let mut low = DrawList::default();
        Painter::new(&mut low, Limits::default()).inside(outline).fill(r, 0.0, Color::RED);
        let mut top = DrawList::default();
        let mut p = Painter::new(&mut top, Limits::default()).inside(outline).outside(outline);
        p.fill(r, 0.0, Color::RED);
        p.fill(r, 0.0, Color::BLUE);
        low.append(&mut top);
        assert_eq!(low.masks.len(), 3);
        assert_eq!(low.draws[1].masks, (1, 3));
        assert_eq!(low.draws[2].masks, (1, 3), "drawings of one painter share their masks");
    }
}
