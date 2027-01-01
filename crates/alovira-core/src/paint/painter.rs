//! Draws into a list, with what limits it.

use std::borrow::Cow;
use std::sync::Arc;

use super::glass::Glass;
use super::list::{Draw, DrawList};
use super::op::Op;
use super::outline::{Mask, Outline};
use super::{ImageId, Paint};
use crate::color::Color;
use crate::geometry::{Corners, Rect, Vec2, rect};
use crate::icon::Icon;
use crate::text::TextLayout;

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
        if glass.material.finish.flat {
            return self.flat(&glass);
        }
        // What is out of sight needs no copy.
        if glass.presence > 0.0 && !glass.body().is_empty() && glass.reach().intersects(self.clip) {
            // Of shapes that flow into each other only the renderer knows the edge.
            let line = match glass.shapes[..] {
                [(shape, _)] if glass.material.finish.border > 0.0 => {
                    Some((shape, glass.material.finish, glass.darkness, glass.presence))
                }
                _ => None,
            };
            self.add(Op::Glass(Box::new(glass)));
            if let Some((shape, finish, dark, presence)) = line {
                let before = self.opacity;
                self.opacity *= presence.clamp(0.0, 1.0);
                self.border(&shape, &finish, dark.clamp(0.0, 1.0));
                self.opacity = before;
            }
        }
    }

    /// Draws what is made of a flat finish, which takes a few shapes and no glass.
    fn flat(&mut self, g: &Glass) {
        let (f, dark) = (&g.material.finish, g.darkness.clamp(0.0, 1.0));
        let before = self.opacity;
        self.opacity *= g.presence.clamp(0.0, 1.0);
        for shadow in &f.shadows {
            let color = shadow.color(dark);
            for (shape, _) in &g.shapes {
                if color.a <= 0.0 {
                    break;
                }
                let outline = shape.translate(shadow.offset);
                match shadow.radius > 0.0 {
                    true => self.add(Op::Shadow { outline, radius: shadow.radius, color }),
                    false => self.fill_outline(outline, color),
                }
            }
        }
        // A press lights glass up. Here it goes a little towards the color of the text.
        let light = (2.0 * g.brightness + g.glow.map_or(0.0, |(_, s)| 0.12 * s)).clamp(0.0, 0.2);
        let ink = Color::BLACK.lerp(Color::WHITE, dark);
        for (shape, tint) in &g.shapes {
            let tint = if tint.a > 0.0 { *tint } else { g.material.tint };
            let body = f.color(dark).lerp(tint.alpha(1.0), tint.a).lerp(ink, light);
            self.fill_outline(*shape, body);
            self.border(shape, f, dark);
        }
        self.opacity = before;
    }

    fn border(&mut self, shape: &Outline, f: &crate::Finish, dark: f32) {
        let paint = Paint::from(f.border_color(dark));
        if f.border > 0.0 && !paint.is_invisible() && !shape.rect.is_empty() {
            self.add(Op::Stroke { outline: *shape, width: f.border, paint });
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
    use crate::geometry::vec2;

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
    fn flat_things_are_plain_shapes() {
        use crate::finish::{Finish, Shadow};
        use crate::material::Material;
        let ink = [Color::BLACK, Color::WHITE];
        let hard = Shadow::new(vec2(4.0, 4.0), 0.0, ink);
        let soft = Shadow::new(vec2(0.0, 2.0), 8.0, ink);
        let finish = Finish::flat(Color::WHITE, Color::BLACK)
            .bordered(2.0, Color::BLACK, Color::WHITE)
            .shadowed([soft, hard]);
        let shape = Outline::new(rect(10.0, 10.0, 50.0, 20.0), 4.0);
        let mut glass = Glass::new(shape, Material::REGULAR.made_of(finish));
        let mut list = DrawList::default();
        Painter::new(&mut list, Limits::default()).glass(glass.clone());
        let ops: Vec<&Op> = list.draws.iter().map(|d| &d.op).collect();
        assert!(matches!(ops[0], Op::Shadow { .. }) && matches!(ops[1], Op::Fill { .. }));
        assert!(matches!(ops[2], Op::Fill { paint: Paint::Solid(c), .. } if *c == Color::WHITE));
        assert!(matches!(ops[3], Op::Stroke { width: 2.0, .. }));
        assert_eq!(ops.len(), 4);
        glass.presence = 0.0;
        let mut list = DrawList::default();
        Painter::new(&mut list, Limits::default()).glass(glass);
        assert!(list.draws.is_empty());
    }

    #[test]
    fn a_line_goes_around_glass_too() {
        let shape = Outline::new(rect(10.0, 10.0, 50.0, 20.0), 4.0);
        let finish = crate::Finish::GLASS.bordered(2.0, Color::BLACK, Color::WHITE);
        let material = crate::Material::REGULAR.made_of(finish);
        let ops = |glass: Glass| {
            let mut list = DrawList::default();
            Painter::new(&mut list, Limits::default()).glass(glass);
            list.draws.len()
        };
        assert_eq!(ops(Glass::new(shape, material)), 2);
        assert_eq!(ops(Glass::group(vec![(shape, Color::RED); 2], material)), 1);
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
