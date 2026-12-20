//! One large texture for many small images.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

use alovira_core::Icon;
use alovira_core::text::GlyphKey;

use crate::plan::mix;

/// What an image in the atlas shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Glyph(GlyphKey),
    Icon(Icon, u32),
}

/// Place of an image, in pixels of the atlas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slot {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    /// Offset from the place of the glyph to the top left corner of the image.
    pub offset: [i32; 2],
}

/// Hashes the few numbers of a [`Key`]. Every letter is looked up in every frame, and the usual
/// hasher would take most of that time.
#[derive(Default)]
struct KeyHasher(u64);

impl Hasher for KeyHasher {
    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|b| self.write_u8(*b));
    }

    fn write_u8(&mut self, v: u8) {
        self.write_u64(v.into());
    }

    fn write_u16(&mut self, v: u16) {
        self.write_u64(v.into());
    }

    fn write_u32(&mut self, v: u32) {
        self.write_u64(v.into());
    }

    fn write_u64(&mut self, v: u64) {
        self.0 = mix(self.0, v);
    }

    fn write_usize(&mut self, v: usize) {
        self.write_u64(v as u64);
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

struct Shelf {
    y: u32,
    height: u32,
    used: u32,
}

/// The atlas has no room left.
#[derive(Debug)]
pub struct Full;

pub struct Atlas {
    pub view: wgpu::TextureView,
    texture: wgpu::Texture,
    format: wgpu::TextureFormat,
    pub size: u32,
    largest: u32,
    shelves: Vec<Shelf>,
    bottom: u32,
    /// Something did not fit.
    full: bool,
    /// `None` for images without pixels, such as a space.
    slots: HashMap<Key, Option<Slot>, BuildHasherDefault<KeyHasher>>,
}

impl Atlas {
    /// Empty pixels around every image, so neighbors do not bleed in when it is scaled.
    const GAP: u32 = 1;

    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        size: u32,
        largest: u32,
    ) -> Self {
        let largest = largest.min(device.limits().max_texture_dimension_2d);
        let size = size.min(largest);
        let texture = Self::texture(device, format, size);
        Self {
            view: texture.create_view(&wgpu::TextureViewDescriptor::default()),
            texture,
            format,
            size,
            largest,
            shelves: Vec::new(),
            bottom: 0,
            full: false,
            slots: HashMap::default(),
        }
    }

    fn texture(device: &wgpu::Device, format: wgpu::TextureFormat, size: u32) -> wgpu::Texture {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some("alovira atlas"),
            size: wgpu::Extent3d { width: size, height: size, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_DST
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    }

    pub fn get(&self, key: &Key) -> Option<Option<Slot>> {
        self.slots.get(key).copied()
    }

    /// Remembers that there is nothing to draw.
    pub fn insert_empty(&mut self, key: Key) {
        self.slots.insert(key, None);
    }

    /// Adds the pixels of an image.
    pub fn insert(
        &mut self,
        queue: &wgpu::Queue,
        key: Key,
        (width, height): (u32, u32),
        offset: [i32; 2],
        pixels: &[u8],
    ) -> Result<Option<Slot>, Full> {
        let depth = self.format.block_copy_size(None).unwrap_or(1) as usize;
        let (w, h) = (width + 2 * Self::GAP, height + 2 * Self::GAP);
        if w > self.largest || h > self.largest {
            // It would not fit into an empty atlas either.
            self.insert_empty(key);
            return Ok(None);
        }
        let Some((x, y)) = self.place(w, h) else {
            self.full = true;
            return Err(Full);
        };

        // The gap is written too, because an older image may have been here.
        let stride = w as usize * depth;
        let mut padded = vec![0; stride * h as usize];
        let gap = Self::GAP as usize;
        for (row, line) in pixels.chunks_exact((width as usize * depth).max(1)).enumerate() {
            let at = (row + gap) * stride + gap * depth;
            if let Some(to) = padded.get_mut(at..at + line.len()) {
                to.copy_from_slice(line);
            }
        }
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d { x, y, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            &padded,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(stride as u32),
                rows_per_image: None,
            },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        let slot = Slot { x: x + Self::GAP, y: y + Self::GAP, width, height, offset };
        self.slots.insert(key, Some(slot));
        Ok(Some(slot))
    }

    fn place(&mut self, w: u32, h: u32) -> Option<(u32, u32)> {
        // The lowest shelf that is high enough and does not waste much.
        let size = self.size;
        let shelf = self
            .shelves
            .iter_mut()
            .filter(|s| s.height >= h && s.height <= h + h / 4 + 2 && size - s.used >= w)
            .min_by_key(|s| s.height);
        if let Some(s) = shelf {
            let at = (s.used, s.y);
            s.used += w;
            return Some(at);
        }
        if size < w || size - self.bottom < h {
            return None;
        }
        let y = self.bottom;
        self.bottom += h;
        self.shelves.push(Shelf { y, height: h, used: w });
        Some((0, y))
    }

    /// Makes room after an image did not fit. Everything keeps its place while the atlas can
    /// still grow, and is gone once it cannot. Returns whether it is gone.
    pub fn make_room(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) -> bool {
        if !std::mem::take(&mut self.full) {
            return false;
        }
        if self.size >= self.largest {
            self.clear();
            return true;
        }
        let old = self.texture.clone();
        self.size = (self.size * 2).min(self.largest);
        self.texture = Self::texture(device, self.format, self.size);
        self.view = self.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let (from, to) = (old.as_image_copy(), self.texture.as_image_copy());
        encoder.copy_texture_to_texture(from, to, old.size());
        queue.submit([encoder.finish()]);
        false
    }

    pub fn clear(&mut self) {
        self.shelves.clear();
        self.bottom = 0;
        self.slots.clear();
    }
}
