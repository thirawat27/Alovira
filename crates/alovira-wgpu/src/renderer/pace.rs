//! How long the GPU takes for a frame, and what that means for the quality.

use crate::readback::Readback;

/// Asks the GPU for the time of a frame.
pub(super) struct Timer {
    queries: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    /// With each result, whether it counts for the quality.
    results: Readback<bool>,
    /// Nanoseconds per tick.
    period: f32,
}

impl Timer {
    /// Bytes of two times, one before and one after the frame.
    const BYTES: u64 = 16;

    /// A timer, if the device can tell the time.
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Option<Self> {
        let label = "alovira time";
        device.features().contains(wgpu::Features::TIMESTAMP_QUERY).then(|| Self {
            queries: device.create_query_set(&wgpu::QuerySetDescriptor {
                label: Some(label),
                ty: wgpu::QueryType::Timestamp,
                count: 2,
            }),
            resolve: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: Self::BYTES,
                usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            }),
            results: Readback::new(device, label, Self::BYTES, 1),
            period: queue.get_timestamp_period(),
        })
    }

    /// Where the result of this frame goes, unless an earlier one is still on its way.
    pub fn free(&self) -> Option<usize> {
        self.results.free()
    }

    /// Notes the time when a pass begins or ends.
    pub fn stamp(&self, begin: bool, end: bool) -> wgpu::RenderPassTimestampWrites<'_> {
        wgpu::RenderPassTimestampWrites {
            query_set: &self.queries,
            beginning_of_pass_write_index: begin.then_some(0),
            end_of_pass_write_index: end.then_some(1),
        }
    }

    /// Fetches the two times after the last pass.
    pub fn finish(&mut self, slot: usize, encoder: &mut wgpu::CommandEncoder, counts: bool) {
        encoder.resolve_query_set(&self.queries, 0..2, &self.resolve, 0);
        self.results.copy(slot, encoder, &self.resolve, Self::BYTES, counts);
    }

    /// Call it after the commands were submitted.
    pub fn submitted(&mut self) {
        self.results.submitted();
    }

    /// Hands out the milliseconds of earlier frames, and whether they count for the quality.
    pub fn take(&mut self, mut f: impl FnMut(f32, bool)) {
        let period = self.period;
        self.results.take(|counts, data| {
            if let [start, end] = bytemuck::cast_slice::<u8, u64>(data) {
                f(end.saturating_sub(*start) as f32 * period / 1e6, counts);
            }
        });
    }
}

/// Lowers the quality while the GPU is too slow, and raises it again.
#[derive(Default)]
pub(super) struct Governor {
    /// Steps of quality that are left out.
    pub thrift: u32,
    slow: u32,
    fast: u32,
}

impl Governor {
    const TOO_SLOW: f32 = 14.0;

    pub fn observe(&mut self, ms: f32) {
        if ms > Self::TOO_SLOW {
            (self.slow, self.fast) = (self.slow + 1, 0);
        } else if ms < Self::TOO_SLOW / 1.8 {
            (self.slow, self.fast) = (0, self.fast + 1);
        } else {
            (self.slow, self.fast) = (0, 0);
        }
        if self.slow >= 3 && self.thrift < 2 {
            *self = Self { thrift: self.thrift + 1, ..Self::default() };
        } else if self.fast >= 120 && self.thrift > 0 {
            *self = Self { thrift: self.thrift - 1, ..Self::default() };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quality_follows_the_speed_of_the_gpu() {
        let mut g = Governor::default();
        for _ in 0..2 {
            g.observe(20.0);
        }
        g.observe(10.0);
        g.observe(20.0);
        assert_eq!(g.thrift, 0, "single slow frames do not count");
        for _ in 0..20 {
            g.observe(20.0);
        }
        assert_eq!(g.thrift, 2);
        for _ in 0..119 {
            g.observe(5.0);
        }
        assert_eq!(g.thrift, 2);
        g.observe(5.0);
        assert_eq!(g.thrift, 1);
    }
}
