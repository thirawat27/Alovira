//! Small results that come back from the GPU some frames later.

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

const FREE: u8 = 0;
const WAITING: u8 = 1;
const READY: u8 = 2;
const FAILED: u8 = 3;

struct Slot<T> {
    buffer: wgpu::Buffer,
    state: Arc<AtomicU8>,
    tag: Option<(T, u64)>,
}

/// A few buffers that take turns, so nothing ever waits for the GPU.
pub struct Readback<T> {
    slots: Vec<Slot<T>>,
}

impl<T> Readback<T> {
    pub fn new(device: &wgpu::Device, label: &str, size: u64, count: usize) -> Self {
        let slots = (0..count)
            .map(|_| Slot {
                buffer: device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some(label),
                    size,
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                    mapped_at_creation: false,
                }),
                state: Arc::new(AtomicU8::new(FREE)),
                tag: None,
            })
            .collect();
        Self { slots }
    }

    /// A buffer nobody uses at the moment.
    pub fn free(&self) -> Option<usize> {
        let free = |s: &Slot<T>| s.tag.is_none() && s.state.load(Ordering::Acquire) == FREE;
        self.slots.iter().position(free)
    }

    /// Copies `bytes` of `source` into a free buffer.
    pub fn copy(
        &mut self,
        slot: usize,
        encoder: &mut wgpu::CommandEncoder,
        source: &wgpu::Buffer,
        bytes: u64,
        tag: T,
    ) {
        encoder.copy_buffer_to_buffer(source, 0, &self.slots[slot].buffer, 0, bytes);
        self.slots[slot].tag = Some((tag, bytes));
    }

    /// Starts reading what was copied. Call it after the commands were submitted.
    pub fn submitted(&mut self) {
        for s in &mut self.slots {
            let Some((_, bytes)) = s.tag else { continue };
            if s.state.load(Ordering::Acquire) == FREE {
                s.state.store(WAITING, Ordering::Release);
                let state = s.state.clone();
                s.buffer.map_async(wgpu::MapMode::Read, ..bytes, move |r| {
                    state.store(if r.is_ok() { READY } else { FAILED }, Ordering::Release);
                });
            }
        }
    }

    /// Whether something has not arrived yet.
    pub fn is_waiting(&self) -> bool {
        self.slots.iter().any(|s| s.tag.is_some())
    }

    /// Hands out what has arrived.
    pub fn take(&mut self, mut f: impl FnMut(T, &[u8])) {
        for s in &mut self.slots {
            let state = s.state.load(Ordering::Acquire);
            if state != READY && state != FAILED {
                continue;
            }
            if let Some((tag, bytes)) = s.tag.take()
                && state == READY
            {
                if let Ok(data) = s.buffer.get_mapped_range(..bytes) {
                    f(tag, &data);
                }
                s.buffer.unmap();
            }
            s.state.store(FREE, Ordering::Release);
        }
    }
}
