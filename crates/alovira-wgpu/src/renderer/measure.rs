//! Measures how bright the backdrop of glass is, so that text on it can be told from it.

use alovira_core::Id;
use alovira_core::backdrop::Measurement;
use bytemuck::{Pod, Zeroable};
use wgpu::util::{BufferInitDescriptor, DeviceExt};

use super::scene::{Backdrop, Scene};
use super::setup::bind;
use crate::encode::{Encoded, Measure};
use crate::plan::{Area, Plan};
use crate::readback::Readback;

/// Pieces of glass that there is always room for. More of them get more room.
const USUAL: usize = 512;
/// Most pieces that are measured in one frame, which is how many jobs any graphics card takes at once.
const MOST: usize = 65_535;
/// Bytes of a result: mean and deviation.
const RESULT: u64 = 8;

#[repr(C)]
#[derive(Clone, Copy, Default, Pod, Zeroable)]
struct GpuJob {
    area: [f32; 4],
    scene: [f32; 2],
    window: [f32; 2],
    level: f32,
    slot: u32,
    spare: [u32; 2],
}

/// What to measure in a frame.
#[derive(Default)]
pub(super) struct Jobs {
    buffer: Option<wgpu::Buffer>,
    /// Offset and number of the jobs of each pass.
    passes: Vec<(u64, u32)>,
    ids: Vec<Id>,
    /// There was something to measure, and no place for the results.
    missed: bool,
}

/// Keeps what was measured until it has come back from the GPU.
pub(super) struct Meter {
    results: wgpu::Buffer,
    /// How many results there is room for, and how many this frame needs.
    room: usize,
    needed: usize,
    arriving: Readback<Vec<Id>>,
    /// The last frame should have measured something and could not.
    missed: bool,
}

impl GpuJob {
    /// Looks at an area of the window, and writes what it finds to a place among the results.
    fn new(a: Area, scene: &Scene, slot: u32) -> Self {
        let long = a.width().max(a.height()).max(1) as f32;
        Self {
            area: [a.x0 as f32, a.y0 as f32, a.x1 as f32, a.y1 as f32],
            scene: [scene.size.0 as f32, scene.size.1 as f32],
            window: [scene.window.0 as f32, scene.window.1 as f32],
            level: (long / 8.0).log2().clamp(0.0, 4.0),
            slot,
            spare: [0; 2],
        }
    }
}

impl Meter {
    pub fn new(device: &wgpu::Device) -> Self {
        Self::with_room(device, USUAL)
    }

    fn with_room(device: &wgpu::Device, room: usize) -> Self {
        let (label, size) = ("alovira measured", room as u64 * RESULT);
        let results = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let arriving = Readback::new(device, label, size, 3);
        Self { results, room, needed: 0, arriving, missed: false }
    }

    /// Makes room for all glass of a frame. What is still on its way would be lost, so that has to arrive first,
    /// and nothing else is measured until then.
    pub fn make_room(&mut self, device: &wgpu::Device, encoded: &Encoded) {
        self.needed = encoded.measures.len().min(MOST);
        if self.needed > self.room && !self.arriving.is_waiting() {
            let room = self.needed.next_power_of_two().min(MOST);
            *self =
                Self { needed: self.needed, missed: self.missed, ..Self::with_room(device, room) };
        }
    }

    /// Whether the results of this frame have a place.
    fn has_room(&self) -> bool {
        self.needed <= self.room && self.arriving.free().is_some()
    }

    /// Finds the glass that looks at its backdrop again, unless all results are still on their way.
    pub fn jobs(
        &self,
        device: &wgpu::Device,
        plan: &Plan,
        encoded: &Encoded,
        scene: &Scene,
    ) -> Jobs {
        let mut jobs = Jobs { passes: vec![(0, 0); plan.passes.len()], ..Jobs::default() };
        let mut again = encoded.measures.iter().map(|m| plan.rereads[m.item as usize]);
        if !again.any(|again| again) {
            // What was missed still counts, as long as there is glass in the window that asks.
            let seen =
                |m: &Measure| plan.passes.iter().any(|items| items.binary_search(&m.item).is_ok());
            jobs.missed = self.missed && encoded.measures.iter().any(seen);
            return jobs;
        }
        if !self.has_room() {
            jobs.missed = true;
            return jobs;
        }
        let align = device.limits().min_storage_buffer_offset_alignment as usize;
        let mut data = Vec::new();
        for (items, range) in plan.passes.iter().zip(&mut jobs.passes) {
            data.resize(data.len().next_multiple_of(align), 0);
            range.0 = data.len() as u64;
            // The items of a pass are in order.
            let here = |m: &&Measure| {
                plan.rereads[m.item as usize] && items.binary_search(&m.item).is_ok()
            };
            for m in encoded.measures.iter().filter(here).take(self.room - jobs.ids.len()) {
                let job = GpuJob::new(m.area, scene, jobs.ids.len() as u32);
                data.extend_from_slice(bytemuck::bytes_of(&job));
                jobs.ids.push(m.id);
                range.1 += 1;
            }
        }
        jobs.buffer = (!jobs.ids.is_empty()).then(|| {
            device.create_buffer_init(&BufferInitDescriptor {
                label: Some("alovira jobs"),
                contents: &data,
                usage: wgpu::BufferUsages::STORAGE,
            })
        });
        jobs
    }

    /// Does the jobs of all passes at once, after the last one. Every pass has a backdrop of its
    /// own, which still shows what its glass saw.
    pub fn measure(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        (pipeline, layout): (&wgpu::ComputePipeline, &wgpu::BindGroupLayout),
        sampler: &wgpu::Sampler,
        (jobs, backdrops): (&Jobs, &[Option<Backdrop>]),
    ) {
        let Some(buffer) = &jobs.buffer else { return };
        let mut cp = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
        cp.set_pipeline(pipeline);
        for (&(offset, count), backdrop) in jobs.passes.iter().zip(backdrops) {
            let Some(backdrop) = backdrop.as_ref().filter(|_| count > 0) else { continue };
            let size = std::num::NonZeroU64::new(u64::from(count) * size_of::<GpuJob>() as u64);
            let resources = [
                wgpu::BindingResource::TextureView(&backdrop.view),
                wgpu::BindingResource::Sampler(sampler),
                wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer, offset, size }),
                self.results.as_entire_binding(),
            ];
            cp.set_bind_group(0, &bind(device, layout, resources, []), &[]);
            cp.dispatch_workgroups(count, 1, 1);
        }
    }

    /// Fetches the results after the last pass.
    pub fn finish(&mut self, encoder: &mut wgpu::CommandEncoder, jobs: Jobs) {
        self.missed = jobs.missed;
        if let (Some(slot), false) = (self.arriving.free(), jobs.ids.is_empty()) {
            let bytes = jobs.ids.len() as u64 * RESULT;
            self.arriving.copy(slot, encoder, &self.results, bytes, jobs.ids);
        }
    }

    /// Call it after the commands were submitted.
    pub fn submitted(&mut self) {
        self.arriving.submitted();
    }

    pub fn is_waiting(&self) -> bool {
        self.arriving.is_waiting()
    }

    /// Whether something was missed that can be measured now.
    pub fn can_catch_up(&self) -> bool {
        let has_room = self.needed <= self.room || !self.arriving.is_waiting();
        self.missed && has_room && self.arriving.free().is_some()
    }

    /// Hands out what has arrived.
    pub fn take(&mut self, mut f: impl FnMut(Id, Measurement)) {
        self.arriving.take(|ids, data| {
            let values: &[[f32; 2]] = bytemuck::cast_slice(data);
            for (id, v) in ids.into_iter().zip(values) {
                f(id, Measurement { mean: v[0], deviation: v[1] });
            }
        });
    }
}
