//! What a frame looks like, as a list of things to draw.
//!
//! The list is plain data. A renderer reads it, and tests can look at it without one.

use std::borrow::Cow;
use std::sync::Arc;

use crate::color::Color;
use crate::geometry::{Corners, Insets, Rect, Vec2, rect, vec2};
use crate::icon::Icon;
use crate::id::Id;
use crate::material::Material;
use crate::text::TextLayout;
use crate::transform::{Placement, turned};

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
#[non_exhaustive]
pub struct Outline {
    /// Place and size.
    pub rect: Rect,
    /// Corner shape.
    pub corners: Corners,
    /// When set, the corners are made for this size and then stretched to the rectangle, so
    /// a squeezed capsule deforms as a whole. The number is the exponent of its curve.
    pub stretched: Option<(Vec2, f32)>,
    /// Turns the shape clockwise around its center, in radians.
    pub angle: f32,
}

impl Outline {
    /// A shape with corners.
    pub fn new(rect: Rect, corners: impl Into<Corners>) -> Self {
        Self { rect, corners: corners.into(), stretched: None, angle: 0.0 }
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

    /// The upright rectangle around the shape.
    pub fn bounds(&self) -> Rect {
        turned(self.rect, self.angle)
    }

    fn place(self, to: &Placement) -> Self {
        let k = to.scale;
        Self {
            rect: Rect::from_center_size(to.apply(self.rect.center()), self.rect.size() * k),
            corners: match self.corners {
                Corners::Round(r) => Corners::Round(r * k),
                Corners::Smooth(r) => Corners::Smooth(r * k),
                other => other,
            },
            stretched: self.stretched.map(|(base, exponent)| (base * k, exponent)),
            angle: self.angle + to.angle,
        }
    }

    /// Turns it clockwise around its center, in radians.
    pub const fn turned(mut self, angle: f32) -> Self {
        self.angle += angle;
        self
    }

    /// A capsule made for `base` and stretched to `rect`.
    pub const fn stretched_capsule(rect: Rect, base: Vec2, exponent: f32) -> Self {
        Self { rect, corners: Corners::Capsule, stretched: Some((base, exponent)), angle: 0.0 }
    }
}

/// Limits drawing to a shape, or to everything outside of it.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Mask {
    /// The shape.
    pub outline: Outline,
    /// Distance over which each side dissolves.
    pub feather: Insets,
    /// Keep the outside instead of the inside.
    pub outside: bool,
}

impl Mask {
    /// Keeps what is inside of a shape.
    pub fn inside(outline: Outline) -> Self {
        Self { outline, feather: Insets::default(), outside: false }
    }

    /// Keeps what is outside of a shape.
    pub fn outside(outline: Outline) -> Self {
        Self { outside: true, ..Self::inside(outline) }
    }

    /// Dissolves each side over a distance.
    pub fn feather(mut self, feather: impl Into<Insets>) -> Self {
        self.feather = feather.into();
        self
    }

    fn place(self, to: &Placement) -> Self {
        let f = self.feather;
        let k = to.scale;
        let feather =
            Insets { left: f.left * k, top: f.top * k, right: f.right * k, bottom: f.bottom * k };
        Self { outline: self.outline.place(to), feather, ..self }
    }
}

/// Glass made of one or more shapes that flow into each other.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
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
        self.shapes.iter().fold(Rect::ZERO, |r, (s, _)| r.union(s.bounds()))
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
#[doc(hidden)]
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
        /// Turns it clockwise around its center, in radians.
        angle: f32,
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
        /// Turns it clockwise around its origin, in radians.
        angle: f32,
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
            Self::Fill { outline, .. } | Self::Image { outline, .. } => {
                outline.bounds().expand(1.0)
            }
            Self::Stroke { outline, .. } => outline.bounds().expand(1.0),
            Self::Shadow { outline, radius, .. } => outline.bounds().expand(radius * 2.5 + 1.0),
            Self::Line { from, to, width, .. } => {
                Rect::from_min_max(from.min(*to), from.max(*to)).expand(width * 0.5 + 1.0)
            }
            Self::Arc { center, radius, width, .. } => {
                Rect::from_center_size(*center, Vec2::splat(2.0 * radius + width + 2.0))
            }
            Self::Icon { rect, angle, .. } => turned(*rect, *angle).expand(1.0),
            Self::Text { origin, layout, scale, angle, .. } => {
                let whole = Rect::from_min_size(Vec2::ZERO, layout.size);
                let to = Placement::new(*angle, *scale, *origin);
                // Letters may lean out of their line, and stand out of one that is tight.
                let row = layout.lines.first().map_or(0.0, |l| l.rect.height());
                let size = layout.glyphs.first().map_or(0.0, |g| g.size);
                let room = (0.5 * (1.4 * size - row)).max(4.0);
                to.area(whole).expand(room * scale.max(1.0))
            }
            Self::Glass(g) => g.reach(),
            Self::Blur { outline, .. } => outline.bounds().expand(1.0),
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

    /// The same drawing, turned, scaled and moved.
    fn place(mut self, to: &Placement) -> Self {
        let k = to.scale;
        match &mut self {
            Self::Fill { outline, .. } | Self::Image { outline, .. } => {
                *outline = outline.place(to)
            }
            Self::Stroke { outline, width, .. } => {
                *outline = outline.place(to);
                *width *= k;
            }
            Self::Shadow { outline, radius, .. } | Self::Blur { outline, radius, .. } => {
                *outline = outline.place(to);
                *radius *= k;
            }
            Self::Line { from, to: end, width, .. } => {
                (*from, *end) = (to.apply(*from), to.apply(*end));
                *width *= k;
            }
            Self::Arc { center, radius, width, start, .. } => {
                *center = to.apply(*center);
                *radius *= k;
                *width *= k;
                *start += to.angle;
            }
            Self::Icon { rect, angle, .. } => {
                *rect = Rect::from_center_size(to.apply(rect.center()), rect.size() * k);
                *angle += to.angle;
            }
            Self::Text { origin, scale, angle, .. } => {
                *origin = to.apply(*origin);
                *scale *= k;
                *angle += to.angle;
            }
            Self::Glass(g) => {
                g.shapes.iter_mut().for_each(|(s, _)| *s = s.place(to));
                g.material = g.material.scaled(k);
                g.material.blur *= k;
                g.fuse *= k;
                if let Some((at, _)) = &mut g.glow {
                    *at = to.apply(*at);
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
    fn range_of(&mut self, masks: &[Mask]) -> (u32, u32) {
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

/// What limits a [`Painter`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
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
    clip: Rect,
    /// Borrowed until there is one more, because most widgets have none of their own.
    masks: Cow<'a, [Mask]>,
    opacity: f32,
    hidden: bool,
    range: Option<(u32, u32)>,
}

impl<'a> Painter<'a> {
    /// A painter for a list.
    pub fn new(list: &'a mut DrawList, limits: Limits) -> Self {
        let Limits { clip, masks, opacity, hidden } = limits;
        Self { list, clip, masks: masks.into(), opacity, hidden, range: None }
    }

    /// A painter with the limits of a region.
    pub(crate) fn within(list: &'a mut DrawList, limits: &'a Limits) -> Self {
        let Limits { clip, ref masks, opacity, hidden } = *limits;
        Self { list, clip, masks: masks.into(), opacity, hidden, range: None }
    }

    /// The same painter with its opacity multiplied.
    pub fn faded(mut self, opacity: f32) -> Self {
        self.opacity *= opacity.clamp(0.0, 1.0);
        self
    }

    /// The same painter, also limited to a rectangle.
    pub fn clipped(mut self, clip: Rect) -> Self {
        self.clip = self.clip.intersect(clip);
        self
    }

    /// The same painter, also limited by a mask.
    pub fn masked(mut self, mask: Mask) -> Self {
        self.masks.to_mut().push(mask);
        self.range = None;
        self
    }

    /// The same painter, limited to the inside of a shape.
    pub fn inside(self, outline: Outline) -> Self {
        self.masked(Mask::inside(outline))
    }

    /// The same painter, limited to the outside of a shape.
    pub fn outside(self, outline: Outline) -> Self {
        self.masked(Mask::outside(outline))
    }

    /// Area the painter can draw in.
    pub fn clip(&self) -> Rect {
        self.clip
    }

    /// Adds a drawing. Invisible ones are left out.
    #[doc(hidden)]
    pub fn add(&mut self, op: Op) {
        let reach = op.reach();
        // A place that is no number is empty, and would count as everywhere in `intersects`.
        let nothing = self.hidden || self.opacity.is_nan() || self.opacity <= 0.0;
        if nothing || reach.is_empty() || !reach.intersects(self.clip) {
            return;
        }
        let range = *self.range.get_or_insert_with(|| self.list.range_of(&self.masks));
        self.list.draws.push(Draw { op, clip: self.clip, masks: range, opacity: self.opacity });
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
        if color.a > 0.0 && width > 0.0 && from.is_finite() && to.is_finite() {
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
            self.add(Op::Icon { rect, icon, color, angle: 0.0 });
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
            self.add(Op::Text { origin, layout: layout.clone(), color, scale, angle: 0.0 });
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
    fn letters_that_stand_out_of_their_line_are_drawn() {
        use crate::text::{TextEngine, TextStyle};
        let mut t = TextEngine::new();
        let style = TextStyle { line_height: 0.7, ..TextStyle::new(100.0) };
        let layout = t.layout("g", &style, None);
        let origin = vec2(20.0, -10.0 - layout.size.y);
        let (key, [_, y]) = layout.glyphs[0].place(origin, 1.0);
        let image = t.rasterize(key).expect("pixels");
        assert!(y - image.top + image.height as i32 > 2, "this font has no long g");
        let mut list = DrawList::default();
        Painter::new(&mut list, Limits::default()).clipped(rect(0.0, 0.0, 200.0, 200.0)).text(
            origin,
            &layout,
            Color::BLACK,
        );
        assert_eq!(list.draws.len(), 1);
    }

    #[test]
    fn what_is_no_number_is_not_drawn() {
        let mut list = DrawList::default();
        let (nan, r) = (f32::NAN, rect(f32::NAN, 0.0, 10.0, 10.0));
        let (at, red) = (vec2(nan, 5.0), Color::RED);
        let mut p = Painter::new(&mut list, Limits::default());
        p.stroke(r, 2.0, 1.0, red);
        p.shadow(r, 2.0, 4.0, red);
        p.line(at, vec2(5.0, 5.0), 1.0, red);
        p.arc(at, 5.0, 1.0, 0.0, 1.0, [red; 2]);
        p.icon(at, 10.0, Icon::Plus, red);
        p.faded(nan).fill(rect(0.0, 0.0, 10.0, 10.0), 0.0, red);
        assert!(list.draws.is_empty(), "{:?}", list.draws);
        // One without an end is still drawn.
        let endless = rect(0.0, 0.0, f32::INFINITY, 10.0);
        Painter::new(&mut list, Limits::default()).stroke(endless, 2.0, 1.0, red);
        assert_eq!(list.draws.len(), 1);
    }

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
