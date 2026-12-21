//! The pixels of images: uploading them, and the smaller versions for when an image is drawn
//! small.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Frames without a new picture after which a film gives its buffer back.
const PAUSE: u32 = 60;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// An image that can be drawn.
pub struct Picture {
    pub binding: wgpu::BindGroup,
    /// The pixels, unless they belong to the program around.
    texture: Option<wgpu::Texture>,
    /// Never the same for two contents.
    pub version: u64,
    film: Option<Film>,
}

/// What an image keeps that gets new pixels again and again.
struct Film {
    steps: Vec<Step>,
    buffer: Option<Buffer>,
    /// The newest pixels are in the buffer, and not yet in the texture.
    waits: bool,
    idle: u32,
}

/// Draws a level of a texture from the one before.
struct Step {
    source: wgpu::BindGroup,
    target: wgpu::TextureView,
}

/// Memory that the graphics card reads pixels from. Getting new memory for every picture of a film
/// takes longer than filling it.
struct Buffer {
    buffer: wgpu::Buffer,
    /// The card is done with it, and it can be written to.
    free: Arc<AtomicBool>,
    /// It was written to since it was free.
    used: bool,
}

/// All images by the value of their id.
pub struct Images {
    device: wgpu::Device,
    queue: wgpu::Queue,
    layout: wgpu::BindGroupLayout,
    /// Made when the first image needs it.
    smaller: Option<wgpu::RenderPipeline>,
    pictures: HashMap<u64, Picture>,
    /// Images whose other sizes have to be drawn with the next frame.
    changed: Vec<u64>,
    version: u64,
}

impl Images {
    /// `layout` is that of a binding with one texture.
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, layout: &wgpu::BindGroupLayout) -> Self {
        let mut new = Self {
            device: device.clone(),
            queue: queue.clone(),
            layout: layout.clone(),
            smaller: None,
            pictures: HashMap::new(),
            changed: Vec::new(),
            version: 0,
        };
        new.upload(0, (1, 1), &[255; 4]);
        new
    }

    pub fn get(&self, id: u64) -> Option<&Picture> {
        self.pictures.get(&id)
    }

    pub fn remove(&mut self, id: u64) {
        self.pictures.remove(&id);
    }

    /// Shows a texture of the program around.
    pub fn set_texture(&mut self, id: u64, view: &wgpu::TextureView) {
        self.version += 1;
        let binding = bind_picture(&self.device, &self.layout, view);
        let picture = Picture { binding, texture: None, version: self.version, film: None };
        self.pictures.insert(id, picture);
    }

    /// Copies all images that belong to others, which have to be on the same graphics card.
    /// Textures of the program around stay where they are.
    pub fn copy_from(&mut self, others: &Self) {
        let label = Some("alovira images");
        let mut encoder =
            self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label });
        let own = others.pictures.iter().filter(|(id, _)| **id != 0);
        for (id, from) in own.filter_map(|(id, p)| Some((*id, p.texture.as_ref()?))) {
            let size = (from.width(), from.height());
            let texture = self.new_texture(size);
            // The smaller sizes are drawn anew, because these may not be there yet.
            let (from, to) = (from.as_image_copy(), texture.as_image_copy());
            encoder.copy_texture_to_texture(from, to, texture.size());
            self.insert(id, texture);
        }
        self.queue.submit([encoder.finish()]);
    }

    fn new_texture(&self, (width, height): (u32, u32)) -> wgpu::Texture {
        self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("alovira image"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: width.max(height).ilog2() + 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_DST
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    }

    /// Keeps a texture as an image whose smaller sizes are drawn with the next frame.
    fn insert(&mut self, id: u64, texture: wgpu::Texture) {
        self.version += 1;
        if !self.changed.contains(&id) {
            self.changed.push(id);
        }
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let binding = bind_picture(&self.device, &self.layout, &view);
        let picture =
            Picture { binding, texture: Some(texture), version: self.version, film: None };
        self.pictures.insert(id, picture);
    }

    /// Takes the pixels of an image, row by row.
    pub fn upload(&mut self, id: u64, size: (u32, u32), rgba: &[u8]) {
        let most = self.device.limits().max_texture_dimension_2d;
        let bytes = u64::from(size.0) * u64::from(size.1) * 4;
        if bytes == 0 || bytes != rgba.len() as u64 {
            return;
        }
        // Images are multiplied with their alpha, so transparent pixels do not leave a dark or
        // colored edge when the image is scaled.
        let (mut size, mut pixels) = (size, Cow::Borrowed(rgba));
        if !is_opaque(rgba) {
            for p in pixels.to_mut().as_chunks_mut::<4>().0 {
                let a = u32::from(p[3]);
                for c in &mut p[..3] {
                    *c = ((u32::from(*c) * a + 127) / 255) as u8;
                }
            }
        }
        while size.0.max(size.1) > most {
            let (smaller, data) = halved(size, &pixels);
            (size, pixels) = (smaller, data.into());
        }
        // Films bring a picture of the same size again and again.
        if let Some(p) = self.pictures.get_mut(&id)
            && let Some(t) = p.texture.as_ref().filter(|t| (t.width(), t.height()) == size)
        {
            self.version += 1;
            p.version = self.version;
            if !self.changed.contains(&id) {
                self.changed.push(id);
            }
            if !p.film.as_mut().is_some_and(|f| f.write(&self.device, t, &pixels)) {
                write(&self.queue, t, &pixels);
            }
            let film = p.film.get_or_insert_with(|| Film {
                steps: steps(&self.device, &self.layout, t),
                buffer: None,
                waits: false,
                idle: 0,
            });
            film.idle = 0;
            return;
        }

        let texture = self.new_texture(size);
        write(&self.queue, &texture, &pixels);
        self.insert(id, texture);
    }

    /// Call it once per frame, so that films which have stopped give their memory back.
    pub fn next_frame(&mut self) {
        for p in self.pictures.values_mut() {
            if let Some(film) = &mut p.film {
                film.idle += 1;
                if film.idle > PAUSE && !film.waits {
                    p.film = None;
                }
            }
        }
    }

    /// Finishes the images that are new, before something draws them. A part of the commands of the
    /// frame, because commands of their own take the driver some megabytes.
    pub fn finish(&mut self, encoder: &mut wgpu::CommandEncoder) {
        for id in self.changed.drain(..) {
            let Some(p) = self.pictures.get_mut(&id) else { continue };
            let Some(texture) = &p.texture else { continue };
            if let Some(film) = &mut p.film {
                film.copy(encoder, texture);
                draw_steps(&self.device, &self.layout, &mut self.smaller, encoder, &film.steps);
            } else {
                let steps = steps(&self.device, &self.layout, texture);
                draw_steps(&self.device, &self.layout, &mut self.smaller, encoder, &steps);
            }
        }
    }

    /// Call it after the commands of [`Images::finish`] were submitted.
    pub fn submitted(&mut self) {
        for film in self.pictures.values_mut().filter_map(|p| p.film.as_mut()) {
            if let Some(b) = film.buffer.as_mut().filter(|b| b.used && !film.waits) {
                b.used = false;
                let free = b.free.clone();
                b.buffer.map_async(wgpu::MapMode::Write, .., move |r| {
                    free.store(r.is_ok(), Ordering::Release);
                });
            }
        }
    }
}

impl Film {
    /// Puts the pixels into the buffer. Returns `false` when that is not possible, such as while
    /// the card still reads from it. Then they have to go into the texture on another way.
    fn write(&mut self, device: &wgpu::Device, texture: &wgpu::Texture, pixels: &[u8]) -> bool {
        // What the buffer has is older than these pixels.
        self.waits = false;
        let (row, stride) = rows(texture);
        let size = u64::from(stride) * u64::from(texture.height());
        if size > device.limits().max_buffer_size {
            return false;
        }
        let b = self.buffer.get_or_insert_with(|| Buffer {
            buffer: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("alovira film"),
                size,
                usage: wgpu::BufferUsages::MAP_WRITE | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: true,
            }),
            free: Arc::new(AtomicBool::new(true)),
            used: false,
        });
        if !b.free.load(Ordering::Acquire) {
            return false;
        }
        let Ok(mut to) = b.buffer.get_mapped_range_mut(..) else { return false };
        if row == stride {
            to.copy_from_slice(pixels);
        } else {
            for (y, line) in pixels.chunks_exact(row as usize).enumerate() {
                let at = y * stride as usize;
                to.slice(at..at + line.len()).copy_from_slice(line);
            }
        }
        drop(to);
        b.buffer.unmap();
        b.free.store(false, Ordering::Release);
        (b.used, self.waits) = (true, true);
        true
    }

    /// Copies the pixels from the buffer into the texture.
    fn copy(&mut self, encoder: &mut wgpu::CommandEncoder, texture: &wgpu::Texture) {
        let Some(b) = self.buffer.as_ref().filter(|_| self.waits) else { return };
        self.waits = false;
        encoder.copy_buffer_to_texture(
            wgpu::TexelCopyBufferInfo {
                buffer: &b.buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(rows(texture).1),
                    rows_per_image: None,
                },
            },
            texture.as_image_copy(),
            texture.size(),
        );
    }
}

/// Bytes in a row of an image, and from one row to the next in a buffer.
fn rows(texture: &wgpu::Texture) -> (u32, u32) {
    let row = texture.width() * 4;
    (row, row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT))
}

/// Whether no pixel lets anything through. Goes block by block, which the compiler turns into
/// steps of many pixels.
fn is_opaque(rgba: &[u8]) -> bool {
    let all = |block: &[u8]| {
        block.as_chunks::<4>().0.iter().fold(u32::MAX, |all, p| all & u32::from_le_bytes(*p))
    };
    rgba.chunks(4096).all(|block| all(block).to_le_bytes()[3] == 255)
}

pub fn bind_picture(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    view: &wgpu::TextureView,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("alovira picture"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::TextureView(view),
        }],
    })
}

/// Writes the full size of an image.
fn write(queue: &wgpu::Queue, texture: &wgpu::Texture, pixels: &[u8]) {
    let layout = wgpu::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(texture.width() * 4),
        rows_per_image: None,
    };
    queue.write_texture(texture.as_image_copy(), pixels, layout, texture.size());
}

fn steps(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    texture: &wgpu::Texture,
) -> Vec<Step> {
    let level = |l| {
        texture.create_view(&wgpu::TextureViewDescriptor {
            base_mip_level: l,
            mip_level_count: Some(1),
            ..Default::default()
        })
    };
    let step = |l| Step { source: bind_picture(device, layout, &level(l - 1)), target: level(l) };
    (1..texture.mip_level_count()).map(step).collect()
}

/// Draws the smaller versions of an image.
fn draw_steps(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    pipeline: &mut Option<wgpu::RenderPipeline>,
    encoder: &mut wgpu::CommandEncoder,
    steps: &[Step],
) {
    if steps.is_empty() {
        return;
    }
    let pipeline = pipeline.get_or_insert_with(|| smaller_pipeline(device, layout));
    for step in steps {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("alovira image"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &step.target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &step.source, &[]);
        pass.draw(0..3, 0..1);
    }
}

fn smaller_pipeline(device: &wgpu::Device, layout: &wgpu::BindGroupLayout) -> wgpu::RenderPipeline {
    let label = Some("alovira image");
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label,
        source: wgpu::ShaderSource::Wgsl(include_str!("shaders/smaller.wgsl").into()),
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label,
        bind_group_layouts: &[Some(layout)],
        ..Default::default()
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label,
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("smaller_vertex"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleStrip,
            ..Default::default()
        },
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("smaller_fragment"),
            compilation_options: Default::default(),
            targets: &[Some(FORMAT.into())],
        }),
        multiview_mask: None,
        cache: None,
    })
}

/// An image at half its size, each pixel the mean of up to four.
fn halved((w, h): (u32, u32), pixels: &[u8]) -> ((u32, u32), Vec<u8>) {
    let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
    let stride = w as usize * 4;
    let mut out = Vec::with_capacity(nw as usize * nh as usize * 4);
    let row = |y: u32| pixels[y as usize * stride..][..stride].as_chunks::<4>().0;
    let mean = |a: [u8; 4], b: [u8; 4], c: [u8; 4], d: [u8; 4]| {
        let sum = |i: usize| u32::from(a[i]) + u32::from(b[i]) + u32::from(c[i]) + u32::from(d[i]);
        std::array::from_fn::<u8, 4, _>(|i| ((sum(i) + 2) / 4) as u8)
    };
    for y in 0..nh {
        let (top, bottom) = (row(y * 2), row((y * 2 + 1).min(h - 1)));
        if w == 1 {
            out.extend(mean(top[0], top[0], bottom[0], bottom[0]));
            continue;
        }
        let pairs = top.as_chunks::<2>().0.iter().zip(bottom.as_chunks::<2>().0);
        out.extend(pairs.flat_map(|([a, b], [c, d])| mean(*a, *b, *c, *d)));
    }
    ((nw, nh), out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smaller_images_keep_their_mean() {
        let pixels = [0, 0, 0, 0, 100, 0, 0, 0, 0, 0, 0, 0, 100, 0, 0, 255];
        assert_eq!(halved((2, 2), &pixels), ((1, 1), vec![50, 0, 0, 64]));
        assert_eq!(halved((4, 1), &[8; 16]).0, (2, 1));
    }
}
