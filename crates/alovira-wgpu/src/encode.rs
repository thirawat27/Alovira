//! Turns drawings in points into data for the shaders, in physical pixels.

mod again;
mod glass;

use alovira_core::context::Look;
use alovira_core::material::Material;
use alovira_core::paint::{Draw, Glass, Mask, Op, Outline, Paint};
use alovira_core::text::{Glyph, GlyphKey, TextEngine, TextLayout, TextLine};
use alovira_core::{Color, Icon, Id, Rect, Vec2, vec2};
use bytemuck::{Pod, Zeroable};

pub use self::again::Again;
use self::again::Start;
use self::glass::GpuGlass;
use crate::atlas::{Atlas, Full, Key, Slot};
use crate::plan::{Area, Item, hash_bytes, mix};

// The layouts of these must match the structs in the shaders.

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct GpuFrame {
    pub scene: [f32; 2],
    pub window: [f32; 2],
    pub clear: [f32; 4],
    pub scale: f32,
    pub thrift: u32,
    pub see_through: u32,
    pub spare: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct GpuOutline {
    center: [f32; 2],
    half_size: [f32; 2],
    radii: [f32; 2],
    exponent: f32,
    outside: f32,
    extra: [f32; 4],
    turn: [f32; 2],
    spare: [f32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct GpuShape {
    area: [f32; 4],
    clip: [f32; 4],
    place: [f32; 4],
    form: [f32; 4],
    color: [f32; 4],
    color_end: [f32; 4],
    extra: [f32; 4],
    kind: u32,
    masks: [u32; 2],
    turn: f32,
}

/// Most shapes of a frame. No more fit into the memory that a shader can read with the usual limits
/// of wgpu, so what comes later is left out.
const MOST_SHAPES: usize = (128 << 20) / size_of::<GpuShape>();

const FILL: u32 = 0;
const STROKE: u32 = 1;
const SHADOW: u32 = 2;
const LINE: u32 = 3;
const ARC: u32 = 4;
const PICTURE: u32 = 5;
const LETTER: u32 = 6;
const COLORED_LETTER: u32 = 7;

/// Where the data of an item is.
#[derive(Clone, Copy, Debug)]
pub enum Source {
    /// Shapes, and the image they need. 0 means that any image will do.
    Shapes { first: u32, count: u32, image: u64 },
    /// One piece of glass.
    Glass(u32),
    /// Glass that a finish covers in part.
    Coated(u32),
    /// A surface like glass that hides what lies behind.
    Solid(u32),
}

/// Glass whose backdrop should be measured.
#[derive(Clone, Copy, Debug)]
pub struct Measure {
    pub item: u32,
    pub id: Id,
    pub area: Area,
}

/// The data of a frame. The memory is reused.
#[derive(Default)]
pub struct Encoded {
    pub shapes: Vec<GpuShape>,
    pub glasses: Vec<GpuGlass>,
    pub outlines: Vec<GpuOutline>,
    pub masks: Vec<GpuOutline>,
    pub items: Vec<Item>,
    pub sources: Vec<Source>,
    pub measures: Vec<Measure>,
    /// Where the data of each drawing begins.
    starts: Vec<Start>,
}

/// What encoding needs besides the drawings.
pub struct Surroundings<'a> {
    pub queue: &'a wgpu::Queue,
    pub text: &'a mut TextEngine,
    pub letters: &'a mut Atlas,
    pub colored: &'a mut Atlas,
    pub look: Look,
    pub scale: f32,
    /// 0 is full quality, 1 leaves out shadows of glass, 2 also costly reads.
    pub thrift: u32,
    /// The state of an image, which changes when it gets new pixels.
    pub image_version: &'a dyn Fn(u64) -> u64,
}

/// Farthest that something reaches from the window, in pixels. Beyond it, numbers are not exact
/// enough any more.
const FARTHEST: f32 = 1e6;

fn px(r: Rect, k: f32) -> [f32; 4] {
    let c = |v: f32| (v * k).clamp(-FARTHEST, FARTHEST);
    [c(r.min.x), c(r.min.y), c(r.max.x), c(r.max.y)]
}

/// The whole pixels that a rectangle touches. Every letter asks for them, and without special
/// instructions of the processor `f32::floor` would be a call into a library.
fn outer(r: [f32; 4]) -> Area {
    let floor = |v: f32| (v as i32).saturating_sub((v < v as i32 as f32).into());
    let ceil = |v: f32| (v as i32).saturating_add((v > v as i32 as f32).into());
    Area::new(floor(r[0]), floor(r[1]), ceil(r[2]), ceil(r[3]))
}

fn cut(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])]
}

fn grown(a: [f32; 4], d: f32) -> [f32; 4] {
    [a[0] - d, a[1] - d, a[2] + d, a[3] + d]
}

impl GpuOutline {
    fn masking(m: &Mask, k: f32) -> Self {
        let f = m.feather;
        Self {
            outside: if m.outside { 1.0 } else { 0.0 },
            extra: [f.left, f.top, f.right, f.bottom].map(|v| v * k),
            ..gpu_outline(&m.outline, k)
        }
    }
}

fn gpu_outline(o: &Outline, k: f32) -> GpuOutline {
    let (radii, exponent) = o.curve();
    let (mut c, mut h) = (o.rect.center() * k, o.rect.size() * (0.5 * k));
    if !(h.x < FARTHEST && h.y < FARTHEST) {
        // It may go on without an end, which has no center.
        let [x0, y0, x1, y1] = px(o.rect, k);
        (c, h) = (vec2(x0 + x1, y0 + y1) * 0.5, vec2(x1 - x0, y1 - y0) * 0.5);
    }
    GpuOutline {
        center: [c.x, c.y],
        half_size: [h.x.max(0.0), h.y.max(0.0)],
        radii: [radii.x * k, radii.y * k],
        exponent,
        turn: [o.angle.cos(), o.angle.sin()],
        ..GpuOutline::default()
    }
}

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

/// Turns what is drawn at one place into shapes.
struct Pen {
    base: GpuShape,
    opacity: f32,
    /// Pixels per point.
    k: f32,
}

impl Pen {
    fn new(draw: &Draw, k: f32) -> Self {
        let base = GpuShape { clip: px(draw.clip, k), ..GpuShape::default() };
        Self { base, opacity: draw.opacity, k }
    }

    fn faded(&self, c: Color) -> [f32; 4] {
        let c = c.to_array();
        [c[0], c[1], c[2], c[3] * self.opacity]
    }

    fn painted(&self, outline: &Outline, paint: &Paint) -> GpuShape {
        let k = self.k;
        let o = gpu_outline(outline, k);
        let mut s = GpuShape {
            area: grown(px(outline.bounds(), k), 1.0),
            place: [o.center[0], o.center[1], o.half_size[0], o.half_size[1]],
            form: [o.radii[0], o.radii[1], o.exponent, 0.0],
            turn: outline.angle,
            ..self.base
        };
        match paint {
            Paint::Solid(c) => s.color = self.faded(*c),
            Paint::Linear { from, to, start, end } => {
                let (center, half) = (vec2(s.place[0], s.place[1]), vec2(s.place[2], s.place[3]));
                let at =
                    |p: Vec2| center + vec2((2.0 * p.x - 1.0) * half.x, (2.0 * p.y - 1.0) * half.y);
                let (a, b) = (at(*start), at(*end));
                (s.color, s.color_end) = (self.faded(*from), self.faded(*to));
                s.extra = [a.x, a.y, b.x, b.y];
            }
            // `Paint` may get more kinds, and this has to learn each of them.
            _ => debug_assert!(false, "a paint that cannot be drawn: {paint:?}"),
        }
        s
    }

    fn stroke(&self, outline: &Outline, width: f32, paint: &Paint) -> GpuShape {
        let mut s = GpuShape { kind: STROKE, ..self.painted(outline, paint) };
        s.form[3] = (width * self.k).max(0.75);
        s
    }

    fn shadow(&self, outline: &Outline, radius: f32, color: Color) -> GpuShape {
        let mut s = GpuShape { kind: SHADOW, ..self.painted(outline, &color.into()) };
        s.form[3] = radius * self.k;
        s.area = grown(s.area, 2.5 * radius * self.k);
        s
    }

    fn line(&self, (from, to): (Vec2, Vec2), width: f32, color: Color) -> GpuShape {
        let k = self.k;
        let (a, b, w) = (from * k, to * k, (width * k).max(0.7));
        let r = px(Rect::from_min_max(from.min(to), from.max(to)), k);
        GpuShape {
            kind: LINE,
            area: grown(r, 0.5 * w + 1.0),
            place: [a.x, a.y, b.x, b.y],
            form: [0.0, 0.0, 0.0, w],
            color: self.faded(color),
            ..self.base
        }
    }

    fn arc(
        &self,
        (center, radius): (Vec2, f32),
        width: f32,
        (start, sweep): (f32, f32),
        colors: [Color; 2],
    ) -> GpuShape {
        let (c, r, w) = (center * self.k, radius * self.k, width * self.k);
        let reach = r + 0.5 * w + 1.0;
        GpuShape {
            kind: ARC,
            area: [c.x - reach, c.y - reach, c.x + reach, c.y + reach],
            place: [c.x, c.y, r, start],
            form: [0.0, 0.0, 0.0, w],
            color: self.faded(colors[0]),
            color_end: self.faded(colors[1]),
            extra: [sweep.min(std::f32::consts::TAU), 0.0, 0.0, 0.0],
            ..self.base
        }
    }
}

impl Encoded {
    pub fn clear(&mut self) {
        self.shapes.clear();
        self.glasses.clear();
        self.outlines.clear();
        self.masks.clear();
        self.items.clear();
        self.sources.clear();
        self.measures.clear();
        self.starts.clear();
    }

    /// Encodes all drawings after the masks. Fails when an atlas is full, in which case it has to
    /// be emptied and everything encoded again.
    fn encode(&mut self, draws: &[Draw], env: &mut Surroundings<'_>) -> Result<(), Full> {
        draws.iter().try_for_each(|draw| self.add(draw, env))
    }

    fn mask_hash(&self, (a, b): (u32, u32)) -> u64 {
        hash_bytes(1, bytemuck::cast_slice(&self.masks[a as usize..b as usize]))
    }

    fn draw(&mut self, draw: &Draw, env: &mut Surroundings<'_>) -> Result<(), Full> {
        if self.shapes.len() >= MOST_SHAPES {
            return Ok(());
        }
        let first = self.shapes.len() as u32;
        let pen = Pen::new(draw, env.scale);
        let mut image = 0;
        match &draw.op {
            Op::Fill { outline, paint } => {
                self.shapes.push(GpuShape { kind: FILL, ..pen.painted(outline, paint) });
            }
            Op::Stroke { outline, width, paint } => {
                self.shapes.push(pen.stroke(outline, *width, paint));
            }
            Op::Shadow { outline, radius, color } => {
                self.shapes.push(pen.shadow(outline, *radius, *color));
            }
            Op::Line { from, to, width, color } => {
                self.shapes.push(pen.line((*from, *to), *width, *color));
            }
            Op::Arc { center, radius, width, start, sweep, colors } => {
                self.shapes.push(pen.arc((*center, *radius), *width, (*start, *sweep), *colors));
            }
            Op::Image { outline, image: id, part, tint } => {
                image = id.value();
                let s = pen.painted(outline, &(*tint).into());
                let extra = [part.min.x, part.min.y, part.max.x, part.max.y];
                self.shapes.push(GpuShape { kind: PICTURE, extra, ..s });
            }
            Op::Icon { rect, icon, color, angle } => {
                let color = pen.faded(*color);
                let s = GpuShape { kind: LETTER, color, turn: *angle, ..pen.base };
                self.icon(*rect, *icon, s, env)?;
            }
            Op::Text { origin, layout, color, scale, angle } => {
                let s = GpuShape { color: pen.faded(*color), turn: *angle, ..pen.base };
                let ink = |c: Color| pen.faded(c.fade(color.a));
                return self.lines(*origin, layout, *scale, (s, &ink), draw, env);
            }
            Op::Glass(g) => {
                self.glass(g, draw, env);
                return Ok(());
            }
            Op::Blur { outline, radius, amount } => {
                let mut g = Glass::new(*outline, Material::blurred(*radius));
                g.presence = *amount;
                self.glass(&g, draw, env);
                return Ok(());
            }
        }
        self.finish(first, draw, image, env);
        Ok(())
    }

    /// Every line is an item of its own, so typing only draws its line again. Lines out of sight
    /// are skipped at once, with room for letters that lean out.
    fn lines(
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

    /// Makes one item of all shapes from `first` on.
    fn finish(&mut self, first: u32, draw: &Draw, image: u64, env: &Surroundings<'_>) {
        // The item is hashed before it knows its masks, whose numbers may change from frame to
        // frame while they stay the same.
        let mut hash = mix(self.mask_hash(draw.masks), image);
        if image != 0 {
            hash = mix(hash, (env.image_version)(image));
        }
        let mut bounds = Area::default();
        for (i, s) in self.shapes[first as usize..].iter_mut().enumerate() {
            s.area = cut(s.area, s.clip);
            // Only text has more than one shape, and its letters have all but these in common.
            hash = if i == 0 {
                hash_bytes(hash, bytemuck::bytes_of(s))
            } else {
                let own = [s.area, s.place, s.extra, s.color];
                hash_bytes(mix(hash, s.kind.into()), bytemuck::cast_slice(&own))
            };
            s.masks = [draw.masks.0, draw.masks.1];
            bounds = bounds.union(outer(s.area));
        }
        let count = self.shapes.len() as u32 - first;
        if count > 0 {
            self.items.push(Item { bounds, hash, glass: None });
            self.sources.push(Source::Shapes { first, count, image });
        }
    }

    fn letter(&mut self, min: Vec2, size: Vec2, slot: Slot, atlas: u32, base: GpuShape) {
        if self.shapes.len() >= MOST_SHAPES {
            return;
        }
        let k = 1.0 / atlas as f32;
        // Scaled and turned images need room for their soft edge.
        let exact = size == vec2(slot.width as f32, slot.height as f32) && base.turn == 0.0;
        let soft = if exact { 0.0 } else { 1.0 };
        let area =
            Outline { angle: base.turn, ..Outline::new(Rect::from_min_size(min, size), 0.0) };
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

    fn icon(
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

    fn text(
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_pixels_are_those_of_the_library() {
        let special = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 4e9, -4e9, -0.0, 1e-20, -1e-20];
        let small = (-900..900).map(|i| i as f32 / 16.0);
        let large = (-90..90).map(|i| i as f32 * 11_003.7);
        for v in small.chain(large).chain(special) {
            let (down, up) = (v.floor() as i32, v.ceil() as i32);
            assert_eq!(outer([v; 4]), Area::new(down, down, up, up), "{v}");
        }
    }
}
