//! Everything that can be drawn.

use std::sync::Arc;

use super::glass::Glass;
use super::outline::Outline;
use super::{ImageId, Paint};
use crate::color::Color;
use crate::geometry::{Rect, Vec2, vec2};
use crate::icon::Icon;
use crate::text::TextLayout;
use crate::transform::{Placement, turned};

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
            Self::Fill { outline, .. }
            | Self::Image { outline, .. }
            | Self::Stroke { outline, .. } => outline.bounds().expand(1.0),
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
    pub(super) fn place(mut self, to: &Placement) -> Self {
        let k = to.scale;
        match &mut self {
            // The picture itself is not mirrored.
            Self::Image { outline, .. } => *outline = outline.place(to),
            Self::Fill { outline, paint } => {
                *outline = outline.place(to);
                *paint = paint.place(to);
            }
            Self::Stroke { outline, width, paint } => {
                *outline = outline.place(to);
                *paint = paint.place(to);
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
            Self::Arc { center, radius, width, start, sweep, colors } => {
                *center = to.apply(*center);
                *radius *= k;
                *width *= k;
                if to.flip {
                    // It goes clockwise again, so it starts where it ended.
                    *start = -(*start + *sweep);
                    colors.swap(0, 1);
                }
                *start += to.angle;
            }
            Self::Icon { rect, icon, angle, .. } => {
                *rect = Rect::from_center_size(to.apply(rect.center()), rect.size() * k);
                *angle = to.turned(*angle) + to.angle;
                if to.flip {
                    *icon = icon.opposite();
                }
            }
            Self::Text { origin, layout, scale, angle, .. } => {
                // Letters keep their order in a mirror. Only the place of the text changes, whose left end is
                // where its right end was.
                let way = Placement::new(*angle, 1.0, Vec2::ZERO);
                let end = if to.flip { layout.size.x * *scale } else { 0.0 };
                *origin = to.apply(*origin + way.along(vec2(end, 0.0)));
                *scale *= k;
                *angle = to.turned(*angle) + to.angle;
            }
            Self::Glass(g) => {
                g.shapes.iter_mut().for_each(|(s, _)| *s = s.place(to));
                g.material = g.material.scaled(k);
                g.material.blur *= k;
                g.material.finish.weave_size *= k;
                g.material.finish.bevel_width *= k;
                g.fuse *= k;
                g.highlight_angle = to.turned(g.highlight_angle);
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
