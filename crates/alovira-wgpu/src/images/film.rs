//! Images that get new pixels again and again, such as a film.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use super::rows;
use super::smaller::Step;

/// What an image keeps that gets new pixels again and again.
pub(super) struct Film {
    pub(super) steps: Vec<Step>,
    pub(super) buffer: Option<Buffer>,
    /// The newest pixels are in the buffer, and not yet in the texture.
    pub(super) waits: bool,
    pub(super) idle: u32,
}

/// Memory that the graphics card reads pixels from. Getting new memory for every picture of a film
/// takes longer than filling it.
pub(super) struct Buffer {
    pub(super) buffer: wgpu::Buffer,
    /// The card is done with it, and it can be written to.
    pub(super) free: Arc<AtomicBool>,
    /// It was written to since it was free.
    pub(super) used: bool,
}

impl Film {
    /// Puts the pixels into the buffer. Returns `false` when that is not possible, such as while
    /// the card still reads from it. Then they have to go into the texture on another way.
    pub(super) fn write(
        &mut self,
        device: &wgpu::Device,
        texture: &wgpu::Texture,
        pixels: &[u8],
    ) -> bool {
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

    /// Copies pixels that wait in the buffer into a texture.
    pub(super) fn copy(&self, encoder: &mut wgpu::CommandEncoder, texture: &wgpu::Texture) {
        let Some(b) = self.buffer.as_ref().filter(|_| self.waits) else { return };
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
