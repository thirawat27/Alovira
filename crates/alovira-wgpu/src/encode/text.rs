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
        let origin = origin * env.scale;
        let turned = base.turn != 0.0;
        let resting = (scale - 1.0).abs() < 1e-3 && !turned;
        let (sin, cos) = base.turn.sin_cos();
        // Where something is after the text was turned around its origin.
        let turn = |p: Vec2| {
            let v = p - origin;
            origin + vec2(v.x * cos - v.y * sin, v.x * sin + v.y * cos)
        };
        let clip = base.clip;
        for glyph in glyphs {
            // Cheap test before anything is drawn: long texts are mostly out of sight.
            let size = glyph.size * env.scale * scale;
            let p = turn(origin + glyph.position * (env.scale * scale));
            let far = 2.0 * size;
            if p.y + far < clip[1]
                || p.y - far > clip[3]
                || p.x + far < clip[0]
                || p.x - far > clip[2]
            {
                continue;
            }
            // Growing and shrinking text uses letters of the next half pixel size and
            // stretches them. All letters move away from where they rest.
            let rest = glyph.size * env.scale;
            let drawn = if resting { rest } else { (size * 2.0).round().max(2.0) * 0.5 };
            let place = if resting {
                glyph.place(origin, env.scale)
            } else {
                (glyph.key(drawn / glyph.size), [0, 0])
            };
            let Some((slot, colored)) = find_letter(place.0, env)? else { continue };
            let size = vec2(slot.width as f32, slot.height as f32);
            let offset = vec2(slot.offset[0] as f32, slot.offset[1] as f32);
            let (min, size) = if resting {
                (vec2(place.1[0] as f32, place.1[1] as f32) + offset, size)
            } else {
                let stretch = glyph.size * env.scale * scale / drawn;
                let exact = glyph.position.y * env.scale;
                let line = if turned { exact } else { (origin.y + exact).round() - origin.y };
                let at = origin + vec2(glyph.position.x * env.scale, line) * scale;
                let (min, size) = (at + offset * stretch, size * stretch);
                (turn(min + size * 0.5) - size * 0.5, size)
            };
            let (kind, side) = if colored {
                (COLORED_LETTER, env.colored.size)
            } else {
                (LETTER, env.letters.size)
            };
            // Its corners reach further once it is turned.
            let room = if turned { size.length() } else { 0.0 };
            let quad = [min.x, min.y, min.x + size.x, min.y + size.y];
            if outer(cut(grown(quad, room), clip)).is_empty() {
                continue;
            }
            let color = glyph.color.map_or(base.color, ink);
            self.letter(min, size, slot, side, GpuShape { kind, color, ..base });
        }
        Ok(())
    }
}
