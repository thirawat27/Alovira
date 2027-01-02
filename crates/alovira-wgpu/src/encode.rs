//! Turns drawings in points into data for the shaders, in physical pixels.

mod again;
mod area;
mod glass;
mod pen;
mod text;

use alovira_core::context::Look;
use alovira_core::material::Material;
use alovira_core::paint::{Draw, Glass, Op};
use alovira_core::text::TextEngine;
use alovira_core::{Color, Id};
use bytemuck::{Pod, Zeroable};

pub use self::again::Again;
use self::again::Start;
use self::area::{cut, grown, outer, px};
use self::glass::GpuGlass;
use self::pen::{FILL, Pen, gpu_outline};
use self::text::LETTER;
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
    /// There is no room to be made any more, so what does not fit into an atlas is left out.
    pub is_last: bool,
    /// Whether that happened.
    pub left_out: bool,
}

impl Surroundings<'_> {
    /// Adds the pixels of an image to one of the atlases.
    fn insert(
        &mut self,
        colored: bool,
        key: Key,
        size: (u32, u32),
        offset: [i32; 2],
        pixels: &[u8],
    ) -> Result<Option<Slot>, Full> {
        let atlas = if colored { &mut *self.colored } else { &mut *self.letters };
        match atlas.insert(self.queue, key, size, offset, pixels) {
            Err(Full) if self.is_last => {
                self.left_out = true;
                Ok(None)
            }
            done => done,
        }
    }
}

/// Farthest that something reaches from the window, in pixels. Beyond it, numbers are not exact
/// enough any more.
const FARTHEST: f32 = 1e6;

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
                self.shapes.push(pen.picture(outline, part, *tint));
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
}
