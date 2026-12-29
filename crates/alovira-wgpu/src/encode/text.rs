//! Turns text and icons into letters of the atlas.

use alovira_core::paint::{Draw, Outline};
use alovira_core::text::{Glyph, GlyphKey, TextLayout, TextLine};
use alovira_core::{Color, Icon, Rect, Vec2, vec2};

use super::{Encoded, GpuShape, MOST_SHAPES, Surroundings, cut, grown, outer, px};
use crate::atlas::{Full, Key, Slot};

pub(super) const LETTER: u32 = 6;

const COLORED_LETTER: u32 = 7;

/// Finds the image of a glyph, or makes it. Returns whether it has colors of its own, and `None`
/// for glyphs without pixels, such as a space.
fn find_letter(glyph: GlyphKey, env: &mut Surroundings<'_>) -> Result<Option<(Slot, bool)>, Full> {
    let key = Key::Glyph(glyph);
    match env.letters.get(&key) {
        Some(Some(slot)) => return Ok(Some((slot, false))),
        // A glyph that is not in the first atlas may be in the other one.
        Some(None) => return Ok(env.colored.get(&key).flatten().map(|slot| (slot, true))),
        None => {}
    }
    let Some(i) = env.text.rasterize(glyph) else {
        env.letters.insert_empty(key);
        return Ok(None);
    };
    let atlas = if i.colored { &mut *env.colored } else { &mut *env.letters };
    let slot = atlas.insert(env.queue, key, (i.width, i.height), [i.left, -i.top], &i.data)?;
    if i.colored {
        env.letters.insert_empty(key);
    }
    Ok(slot.map(|slot| (slot, i.colored)))
}

/// How a text is shown.
struct Pose {
    /// Where it begins, in pixels.
    origin: Vec2,
    /// Pixels per point.
    dots: f32,
    /// How much larger it is than it was laid out.
    scale: f32,
    /// How far it is turned around its origin: sine and cosine.
    turn: (f32, f32),
    turned: bool,
}

impl Pose {
    fn new(origin: Vec2, dots: f32, scale: f32, turn: f32) -> Self {
        let turned = turn != 0.0;
        Self { origin: origin * dots, dots, scale, turn: turn.sin_cos(), turned }
    }

    /// Whether its letters are as they were laid out, each on whole pixels.
    fn is_resting(&self) -> bool {
        (self.scale - 1.0).abs() < 1e-3 && !self.turned
    }

    /// Where something is after the text was turned.
    fn turn(&self, p: Vec2) -> Vec2 {
        let (v, (sin, cos)) = (p - self.origin, self.turn);
        self.origin + vec2(v.x * cos - v.y * sin, v.x * sin + v.y * cos)
    }

    /// Cheap test before anything is drawn: long texts are mostly out of sight.
    fn is_out_of_sight(&self, glyph: &Glyph, clip: [f32; 4]) -> bool {
        let k = self.dots * self.scale;
        let (p, far) = (self.turn(self.origin + glyph.position * k), 2.0 * glyph.size * k);
        p.y + far < clip[1] || p.y - far > clip[3] || p.x + far < clip[0] || p.x - far > clip[2]
    }

    /// The size in pixels in which a letter is drawn. Growing and shrinking text uses letters of
    /// the next half pixel size and stretches them.
    fn drawn_size(&self, glyph: &Glyph) -> f32 {
        let size = glyph.size * self.dots;
        if self.is_resting() { size } else { (size * self.scale * 2.0).round().max(2.0) * 0.5 }
    }

    /// The picture of a letter, and the pixel at which it goes while the text rests.
    fn picture(&self, glyph: &Glyph) -> (GlyphKey, [i32; 2]) {
        if self.is_resting() {
            glyph.place(self.origin, self.dots)
        } else {
            (glyph.key(self.drawn_size(glyph) / glyph.size), [0, 0])
        }
    }

    /// Where the picture of a letter goes, and its size there. All letters of text that grows move
    /// away from where they rest.
    fn place(&self, glyph: &Glyph, slot: Slot, pixel: [i32; 2]) -> (Vec2, Vec2) {
        let size = vec2(slot.width as f32, slot.height as f32);
        let offset = vec2(slot.offset[0] as f32, slot.offset[1] as f32);
        if self.is_resting() {
            return (vec2(pixel[0] as f32, pixel[1] as f32) + offset, size);
        }
        let stretch = glyph.size * self.dots * self.scale / self.drawn_size(glyph);
        let exact = glyph.position.y * self.dots;
        let y = self.origin.y;
        let line = if self.turned { exact } else { (y + exact).round() - y };
        let at = self.origin + vec2(glyph.position.x * self.dots, line) * self.scale;
        let (min, size) = (at + offset * stretch, size * stretch);
        (self.turn(min + size * 0.5) - size * 0.5, size)
    }
}

impl Encoded {
    /// Every line is an item of its own, so typing only draws its line again. Lines out of sight
    /// are skipped at once, with room for letters that lean out.
    pub(super) fn lines(
        &mut self,
        origin: Vec2,
        layout: &TextLayout,
        scale: f32,
        (base, ink): (GpuShape, &dyn Fn(Color) -> [f32; 4]),
        draw: &Draw,
        env: &mut Surroundings<'_>,
    ) -> Result<(), Full> {
        let k = env.scale * scale;
        let room = layout.glyphs.first().map_or(0.0, |g| 2.0 * g.size * k);
        let top = origin.y * env.scale;
        let end = |l: &TextLine| top + (l.rect.max.y + l.rect.height()) * k + room;
        let upright = base.turn == 0.0;
        let start = layout.lines.partition_point(|l| upright && end(l) < base.clip[1]);
        for l in &layout.lines[start..] {
            if upright && top + (l.rect.min.y - l.rect.height()) * k - room > base.clip[3] {
                break;
            }
            let first = self.shapes.len() as u32;
            self.text(origin, &layout.glyphs[l.glyphs.clone()], scale, (base, ink), env)?;
            self.finish(first, draw, 0, env);
        }
        Ok(())
    }

    fn letter(&mut self, min: Vec2, size: Vec2, slot: Slot, atlas: u32, base: GpuShape) {
        if self.shapes.len() >= MOST_SHAPES {
            return;
        }
        let k = 1.0 / atlas as f32;
        // Scaled and turned images need room for their soft edge.
        let exact = size == vec2(slot.width as f32, slot.height as f32) && base.turn == 0.0;
        let soft = if exact { 0.0 } else { 1.0 };
        let area = Outline::new(Rect::from_min_size(min, size), 0.0).turned(base.turn);
        self.shapes.push(GpuShape {
            area: grown(px(area.bounds(), 1.0), soft),
            place: [min.x, min.y, size.x, size.y],
            extra: [
                slot.x as f32 * k,
                slot.y as f32 * k,
                (slot.x + slot.width) as f32 * k,
                (slot.y + slot.height) as f32 * k,
            ],
            ..base
        });
    }

    pub(super) fn icon(
        &mut self,
        r: Rect,
        icon: Icon,
        base: GpuShape,
        env: &mut Surroundings<'_>,
    ) -> Result<(), Full> {
        let size = r.width() * env.scale;
        // Icons that change their size do not need an image for every step.
        let side = if size <= 32.0 { size.ceil() } else { (size / 8.0).ceil() * 8.0 };
        let side = (side as u32).clamp(1, 1024);
        let key = Key::Icon(icon, side);
        let slot = match env.letters.get(&key) {
            Some(s) => s,
            None => {
                let pixels = icon.rasterize(side);
                env.letters.insert(env.queue, key, (side, side), [0, 0], &pixels)?
            }
        };
        if let Some(slot) = slot {
            let mut min = r.min * env.scale;
            if (size - side as f32).abs() < 0.02 && base.turn == 0.0 {
                min = vec2(min.x.round(), min.y.round());
            }
            self.letter(min, Vec2::splat(size), slot, env.letters.size, base);
        }
        Ok(())
    }

    pub(super) fn text(
        &mut self,
        origin: Vec2,
        glyphs: &[Glyph],
        scale: f32,
        (base, ink): (GpuShape, &dyn Fn(Color) -> [f32; 4]),
        env: &mut Surroundings<'_>,
    ) -> Result<(), Full> {
        let pose = Pose::new(origin, env.scale, scale, base.turn);
        for glyph in glyphs {
            if pose.is_out_of_sight(glyph, base.clip) {
                continue;
            }
            let (key, pixel) = pose.picture(glyph);
            let Some((slot, colored)) = find_letter(key, env)? else { continue };
            let (min, size) = pose.place(glyph, slot, pixel);
            let (kind, side) = if colored {
                (COLORED_LETTER, env.colored.size)
            } else {
                (LETTER, env.letters.size)
            };
            // Its corners reach further once it is turned.
            let room = if pose.turned { size.length() } else { 0.0 };
            let quad = [min.x, min.y, min.x + size.x, min.y + size.y];
            if outer(cut(grown(quad, room), base.clip)).is_empty() {
                continue;
            }
            let color = glyph.color.map_or(base.color, ink);
            self.letter(min, size, slot, side, GpuShape { kind, color, ..base });
        }
        Ok(())
    }
}
