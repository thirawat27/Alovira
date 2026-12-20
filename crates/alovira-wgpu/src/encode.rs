//! Turns drawings in points into data for the shaders, in physical pixels.

use alovira_core::context::Look;
use alovira_core::material::Material;
use alovira_core::paint::{Draw, DrawList, Glass, Mask, Op, Outline, Paint};
use alovira_core::text::{Glyph, TextEngine, TextLine};
use alovira_core::{Color, Icon, Id, Rect, Theme, Vec2, vec2};
use bytemuck::{Pod, Zeroable};

use crate::atlas::{Atlas, Full, Key, Slot};
use crate::plan::{Area, Item, Reads, hash_bytes, mix};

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
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct GpuOutline {
    center: [f32; 2],
    half_size: [f32; 2],
    radii: [f32; 2],
    exponent: f32,
    outside: f32,
    extra: [f32; 4],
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
    spare: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct GpuGlass {
    area: [f32; 4],
    clip: [f32; 4],
    bend: [f32; 4],
    pinch: [f32; 4],
    view: [f32; 4],
    tone: [f32; 4],
    rim: [f32; 4],
    light: [f32; 4],
    shadow: [f32; 4],
    middle: [f32; 2],
    toward_light: [f32; 2],
    glow: [f32; 4],
    finish: [f32; 4],
    sheen: [f32; 4],
    tint_follow: f32,
    fuse: f32,
    outlines: [u32; 2],
    masks: [u32; 2],
    weave: [f32; 2],
    contrast: f32,
    spare: [u32; 3],
}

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

fn px(r: Rect, k: f32) -> [f32; 4] {
    // Very large clips must stay exact enough in pixels.
    let c = |v: f32| (v * k).clamp(-1e6, 1e6);
    [c(r.min.x), c(r.min.y), c(r.max.x), c(r.max.y)]
}

fn outer(r: [f32; 4]) -> Area {
    Area::new(r[0].floor() as i32, r[1].floor() as i32, r[2].ceil() as i32, r[3].ceil() as i32)
}

fn cut(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])]
}

fn grown(a: [f32; 4], d: f32) -> [f32; 4] {
    [a[0] - d, a[1] - d, a[2] + d, a[3] + d]
}

fn gpu_outline(o: &Outline, k: f32) -> GpuOutline {
    let (radii, exponent) = o.curve();
    let (c, h) = (o.rect.center() * k, o.rect.size() * (0.5 * k));
    GpuOutline {
        center: [c.x, c.y],
        half_size: [h.x.max(0.0), h.y.max(0.0)],
        radii: [radii.x * k, radii.y * k],
        exponent,
        ..GpuOutline::default()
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
    }

    /// Encodes a whole frame. Fails when an atlas is full, in which case it has to be emptied
    /// and everything encoded again.
    pub fn encode(&mut self, list: &DrawList, env: &mut Surroundings<'_>) -> Result<(), Full> {
        self.clear();
        self.masks.extend(list.masks.iter().map(|m: &Mask| {
            let f = m.feather;
            GpuOutline {
                outside: if m.outside { 1.0 } else { 0.0 },
                extra: [f.left, f.top, f.right, f.bottom].map(|v| v * env.scale),
                ..gpu_outline(&m.outline, env.scale)
            }
        }));
        for draw in &list.draws {
            self.draw(draw, env)?;
        }
        Ok(())
    }

    fn mask_hash(&self, (a, b): (u32, u32)) -> u64 {
        hash_bytes(1, bytemuck::cast_slice(&self.masks[a as usize..b as usize]))
    }

    fn draw(&mut self, draw: &Draw, env: &mut Surroundings<'_>) -> Result<(), Full> {
        let k = env.scale;
        let clip = px(draw.clip, k);
        let first = self.shapes.len() as u32;
        let base = GpuShape { clip, ..GpuShape::default() };
        let faded = |c: Color| {
            let c = c.to_array();
            [c[0], c[1], c[2], c[3] * draw.opacity]
        };
        let painted = |outline: &Outline, paint: &Paint| {
            let o = gpu_outline(outline, k);
            let mut s = GpuShape {
                area: grown(px(outline.rect, k), 1.0),
                place: [o.center[0], o.center[1], o.half_size[0], o.half_size[1]],
                form: [o.radii[0], o.radii[1], o.exponent, 0.0],
                ..base
            };
            match paint {
                Paint::Solid(c) => s.color = faded(*c),
                Paint::Linear { from, to, start, end } => {
                    let r = outline.rect;
                    let at = |p: Vec2| (r.min + vec2(p.x * r.width(), p.y * r.height())) * k;
                    let (a, b) = (at(*start), at(*end));
                    (s.color, s.color_end) = (faded(*from), faded(*to));
                    s.extra = [a.x, a.y, b.x, b.y];
                }
            }
            s
        };
        let mut image = 0;
        match &draw.op {
            Op::Fill { outline, paint } => {
                self.shapes.push(GpuShape { kind: FILL, ..painted(outline, paint) });
            }
            Op::Stroke { outline, width, paint } => {
                let mut s = GpuShape { kind: STROKE, ..painted(outline, paint) };
                s.form[3] = (width * k).max(0.75);
                self.shapes.push(s);
            }
            Op::Shadow { outline, radius, color } => {
                let mut s = GpuShape { kind: SHADOW, ..painted(outline, &(*color).into()) };
                s.form[3] = radius * k;
                s.area = grown(s.area, 2.5 * radius * k);
                self.shapes.push(s);
            }
            Op::Line { from, to, width, color } => {
                let (a, b, w) = (*from * k, *to * k, (width * k).max(0.7));
                let r = px(Rect::from_min_max(from.min(*to), from.max(*to)), k);
                self.shapes.push(GpuShape {
                    kind: LINE,
                    area: grown(r, 0.5 * w + 1.0),
                    place: [a.x, a.y, b.x, b.y],
                    form: [0.0, 0.0, 0.0, w],
                    color: faded(*color),
                    ..base
                });
            }
            Op::Arc { center, radius, width, start, sweep, colors } => {
                let (c, r, w) = (*center * k, radius * k, width * k);
                let reach = r + 0.5 * w + 1.0;
                self.shapes.push(GpuShape {
                    kind: ARC,
                    area: [c.x - reach, c.y - reach, c.x + reach, c.y + reach],
                    place: [c.x, c.y, r, *start],
                    form: [0.0, 0.0, 0.0, w],
                    color: faded(colors[0]),
                    color_end: faded(colors[1]),
                    extra: [sweep.min(std::f32::consts::TAU), 0.0, 0.0, 0.0],
                    ..base
                });
            }
            Op::Image { outline, image: id, part, tint } => {
                image = id.value();
                let mut s = GpuShape { kind: PICTURE, ..painted(outline, &(*tint).into()) };
                s.extra = [part.min.x, part.min.y, part.max.x, part.max.y];
                self.shapes.push(s);
            }
            Op::Icon { rect, icon, color } => {
                let s = GpuShape { kind: LETTER, color: faded(*color), ..base };
                self.icon(*rect, *icon, s, env)?;
            }
            Op::Text { origin, layout, color, scale } => {
                let s = GpuShape { color: faded(*color), ..base };
                // Every line is an item of its own, so typing only draws its line again. Lines
                // out of sight are skipped at once, with room for letters that lean out.
                let k = k * scale;
                let room = layout.glyphs.first().map_or(0.0, |g| 2.0 * g.size * k);
                let top = origin.y * env.scale;
                let hidden = |l: &TextLine| top + (l.rect.max.y + l.rect.height()) * k + room;
                let start = layout.lines.partition_point(|l| hidden(l) < clip[1]);
                for l in &layout.lines[start..] {
                    if top + (l.rect.min.y - l.rect.height()) * k - room > clip[3] {
                        break;
                    }
                    let first = self.shapes.len() as u32;
                    self.text(*origin, &layout.glyphs[l.glyphs.clone()], *scale, s, env)?;
                    self.finish(first, draw, 0, env);
                }
                return Ok(());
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
                let own = [s.area, s.place, s.extra];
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
        let k = 1.0 / atlas as f32;
        let area = [min.x, min.y, min.x + size.x, min.y + size.y];
        // Scaled images need room for their soft edge.
        let soft = if size == vec2(slot.width as f32, slot.height as f32) { 0.0 } else { 1.0 };
        self.shapes.push(GpuShape {
            area: grown(area, soft),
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
            if (size - side as f32).abs() < 0.02 {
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
        base: GpuShape,
        env: &mut Surroundings<'_>,
    ) -> Result<(), Full> {
        let origin = origin * env.scale;
        let resting = (scale - 1.0).abs() < 1e-3;
        let clip = base.clip;
        for glyph in glyphs {
            // Cheap test before anything is drawn: long texts are mostly out of sight.
            let size = glyph.size * env.scale * scale;
            let p = origin + glyph.position * (env.scale * scale);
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
            let key = Key::Glyph(place.0);
            let (slot, colored) = match env.letters.get(&key) {
                Some(Some(s)) => (s, false),
                // A glyph that is not in the first atlas may be in the other one.
                Some(None) => match env.colored.get(&key) {
                    Some(Some(s)) => (s, true),
                    _ => continue,
                },
                None => match env.text.rasterize(place.0) {
                    None => {
                        env.letters.insert_empty(key);
                        continue;
                    }
                    Some(i) => {
                        let at = [i.left, -i.top];
                        let size = (i.width, i.height);
                        let atlas = if i.colored { &mut *env.colored } else { &mut *env.letters };
                        let slot = atlas.insert(env.queue, key, size, at, &i.data)?;
                        if i.colored {
                            env.letters.insert_empty(key);
                        }
                        match slot {
                            Some(s) => (s, i.colored),
                            None => continue,
                        }
                    }
                },
            };
            let size = vec2(slot.width as f32, slot.height as f32);
            let offset = vec2(slot.offset[0] as f32, slot.offset[1] as f32);
            let (min, size) = if resting {
                (vec2(place.1[0] as f32, place.1[1] as f32) + offset, size)
            } else {
                let stretch = glyph.size * env.scale * scale / drawn;
                let baseline = (origin.y + glyph.position.y * env.scale).round() - origin.y;
                let at = origin + vec2(glyph.position.x * env.scale, baseline) * scale;
                (at + offset * stretch, size * stretch)
            };
            let (kind, side) = if colored {
                (COLORED_LETTER, env.colored.size)
            } else {
                (LETTER, env.letters.size)
            };
            let quad = [min.x, min.y, min.x + size.x, min.y + size.y];
            if outer(cut(quad, clip)).is_empty() {
                continue;
            }
            self.letter(min, size, slot, side, GpuShape { kind, ..base });
        }
        Ok(())
    }

    /// Applies the settings of the theme to the material, and works out how much of the
    /// backdrop the glass can see.
    fn glass(&mut self, g: &Glass, draw: &Draw, env: &Surroundings<'_>) {
        let k = env.scale;
        let (m, look) = (&g.material, &env.look);
        let presence = g.presence.clamp(0.0, 1.0) * draw.opacity;
        if presence <= 0.001 || g.shapes.is_empty() {
            return;
        }
        let dark = g.darkness.clamp(0.0, 1.0);
        let mix_f = |a: f32, b: f32, t: f32| a + (b - a) * t;

        let usual = Theme::DEFAULT_GLASS_TINT;
        let setting = look.glass_tint.clamp(0.0, 1.0);
        let response = m.responds_to_theme;
        let frost = ((setting - usual) / (1.0 - usual)).max(0.0) * response;
        let clear = ((usual - setting) / usual).max(0.0) * response;
        let opaque = if look.reduce_transparency { response } else { 0.0 };

        let outline_start = self.outlines.len() as u32;
        let mut thinnest = f32::MAX;
        for (outline, tint) in &g.shapes {
            let mut o = gpu_outline(outline, k);
            o.half_size = o.half_size.map(|h| h.max(0.25 * k));
            thinnest = thinnest.min(o.half_size[0].min(o.half_size[1]) / k);
            o.extra = if tint.a > 0.0 { *tint } else { m.tint }.to_array();
            self.outlines.push(o);
        }
        // The curved edge never gets wider than the glass.
        let fit = (0.98 * thinnest / m.depth.max(0.1)).min(1.0);

        let mut low = mix_f(m.light_range.0, m.dark_range.0, dark);
        let mut high = mix_f(m.light_range.1, m.dark_range.1, dark);
        let dense = (0.9 * opaque).max(0.72 * frost);
        let colorless = m.tint.a <= 0.0;
        if colorless {
            low *= 1.0 - 0.05 * clear;
            high = mix_f(high, 1.0, 0.25 * clear);
        }
        if colorless || m.tint_follow > 0.5 {
            low = mix_f(low, mix_f(0.97, 0.13, dark), dense);
            high = mix_f(high, mix_f(1.0, 0.18, dark), dense);
        }
        let blur_pt = m.blur * (1.0 + 1.5 * frost) * (1.0 - 0.62 * clear) + 12.0 * opaque;
        let blur = blur_pt * k * presence.sqrt();
        let contrast = if look.increase_contrast && m.rim > 0.0 { 0.5 } else { 0.0 };
        let dark_edge = (m.dark_edge + contrast).min(0.9);
        let shadow = if env.thrift > 0 {
            0.0
        } else {
            (m.shadow * (1.0 + g.shadow_boost.clamp(0.0, 1.0))).min(0.6) * presence
        };

        let f = &m.finish;
        let cover = if look.reduce_transparency && f.cover > 0.0 { 1.0 } else { f.cover };
        let solid = cover >= 0.999;
        let color = f.color(dark);

        // No light passes through it that could color the shadow.
        let shadow_tint = if solid { 0.0 } else { m.shadow_tint };
        let body = g.body();
        let spread = 2.0 * m.shadow_radius + m.shadow_offset.abs();
        let spread = if shadow > 0.0 { spread } else { 0.0 };
        let clip = px(draw.clip, k);
        let area = cut(px(body.expand(spread + 3.0 + 0.3 * g.fuse), k), clip);
        let middle = body.center() * k;
        let angle = look.light_angle + g.highlight_angle;
        let spill = m.light_spill * presence;
        let bend = [
            m.refraction * fit.max(0.35) * presence * k,
            m.depth * fit * k,
            m.outer_refraction * fit * presence * k,
            m.outer_depth * fit * k,
        ];
        let pinch = [m.pinch * fit * presence * k, m.pinch_width * fit * k];
        let (glow_at, glow) = g.glow.unwrap_or((body.center(), 0.0));
        let glow_radius = (body.width().max(body.height()) * 0.5).clamp(22.0, 70.0);
        let mut gpu = GpuGlass {
            area,
            clip,
            bend,
            pinch: [pinch[0], pinch[1], m.sideways, m.dispersion],
            view: [m.corner_dispersion, blur, mix_f(1.0, m.magnify, presence), presence],
            tone: [dark, low, high, m.saturation],
            rim: [
                (m.rim * mix_f(1.0, 0.72, dark)).min(1.0),
                m.rim_width * k.max(1.0),
                m.rim_base,
                dark_edge,
            ],
            light: [spill, m.inner_glow * mix_f(1.0, 0.6, dark), m.inner_shadow, g.brightness],
            shadow: [shadow, m.shadow_radius * k, m.shadow_offset * k, shadow_tint],
            middle: [middle.x, middle.y],
            toward_light: [angle.sin(), -angle.cos()],
            finish: [color.r, color.g, color.b, cover],
            weave: [f.weave, f.weave_size.max(0.5)],
            sheen: [f.gloss, f.bevel, f.bevel_width * k, f.rainbow],
            contrast,
            glow: [glow_at.x * k, glow_at.y * k, glow.clamp(0.0, 1.0) * presence, glow_radius * k],
            tint_follow: m.tint_follow,
            fuse: g.fuse * k,
            ..GpuGlass::default()
        };

        let edges = px(body, k);
        let seen = outer(cut(grown(edges, 1.0), clip));
        let half = 0.5 * seen.width().min(seen.height()).max(0) as f32;
        let longest = seen.width().max(seen.height()) as f32;
        // The softest look at the backdrop decides how many blur levels are needed, and how far
        // beyond the glass they have to be right.
        let mut softest = blur;
        if spill > 0.0 {
            softest = softest.max(14.0 * k);
        }
        if shadow > 0.0 && m.shadow_tint > 0.0 {
            softest = softest.max((1.6 * half).max(10.0 * k));
        }
        if dark_edge > 0.0 {
            softest = softest.max((0.85 * half).max(6.0 * k));
        }
        let mut level = (1.0 + 0.75 * softest).log2().ceil();
        if g.measure.is_some() {
            level = level.max((longest / 8.0).max(1.0).log2().ceil().min(4.0));
        }
        let level = level.clamp(0.0, 5.0);
        let moved = (bend[2] + bend[0] + 1.6 * pinch[0]) * (1.0 + m.dispersion.abs());
        let reach = 4.0 * level.exp2() + 0.8 * bend[1] + moved + 6.0 * k;

        let mut hash = self.mask_hash(draw.masks);
        hash = mix(hash, g.measure.map_or(0, Id::value));
        hash = hash_bytes(hash, bytemuck::bytes_of(&gpu));
        hash = hash_bytes(hash, bytemuck::cast_slice(&self.outlines[outline_start as usize..]));
        gpu.outlines = [outline_start, self.outlines.len() as u32];
        gpu.masks = [draw.masks.0, draw.masks.1];

        if solid {
            // It looks at nothing, so for the planner it is a shape like any other.
            self.items.push(Item { bounds: outer(area), hash, glass: None });
            self.sources.push(Source::Solid(self.glasses.len() as u32));
            self.glasses.push(gpu);
            return;
        }

        let mut shade = grown(edges, 0.55 * gpu.shadow[1]);
        shade[3] += gpu.shadow[2];
        let reads = Reads {
            body: seen,
            shadow: if shadow > 0.0 { outer(cut(shade, clip)) } else { Area::default() },
            read: outer(grown([seen.x0, seen.y0, seen.x1, seen.y1].map(|v| v as f32), reach)),
            level: level as u32,
            // At its edge, glass blurs least. Below this radius the shader starts to mix in the
            // backdrop in its full size.
            sharp: 0.45 * blur < 1.36 || (g.measure.is_some() && longest < 16.0),
        };
        if let Some(id) = g.measure {
            let area = outer(px(g.shapes[0].0.rect, k));
            self.measures.push(Measure { item: self.items.len() as u32, id, area });
        }
        self.items.push(Item { bounds: outer(area), hash, glass: Some(reads) });
        let index = self.glasses.len() as u32;
        self.sources.push(if cover > 0.0 { Source::Coated(index) } else { Source::Glass(index) });
        self.glasses.push(gpu);
    }
}
