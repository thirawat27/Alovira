//! The passes in which a frame is drawn.

use std::ops::Range;

use super::brush::Brush;
use super::measure::Jobs;
use super::pace::Timer;
use super::scene::Scene;
use super::{Renderer, Stats};
use crate::encode::Source;
use crate::plan::{Area, Plan};

pub(super) fn scissor(pass: &mut wgpu::RenderPass<'_>, a: Area) {
    pass.set_scissor_rect(a.x0 as u32, a.y0 as u32, a.width() as u32, a.height() as u32);
}

pub(super) fn color_target(
    view: &wgpu::TextureView,
    load: wgpu::LoadOp<wgpu::Color>,
) -> wgpu::RenderPassColorAttachment<'_> {
    wgpu::RenderPassColorAttachment {
        view,
        depth_slice: None,
        resolve_target: None,
        ops: wgpu::Operations { load, store: wgpu::StoreOp::Store },
    }
}

impl Renderer {
    /// The second half of [`Renderer::render`]: draws what was prepared into `target`.
    pub fn draw(&mut self, target: &wgpu::TextureView) -> Stats {
        let (plan, thrift) = self.ready.take().unwrap_or_else(|| {
            (self.planner.still(), self.last_clear.map_or(0, |(_, thrift)| thrift))
        });
        let glass = |s: &&Source| matches!(s, Source::Glass(_) | Source::Coated(_));
        let mut stats = Stats {
            thrift,
            gpu_ms: self.gpu_ms,
            glass: self.encoded.sources.iter().filter(glass).count() as u32,
            ..Stats::default()
        };
        let Some(whole) = self.scene.as_ref().map(Scene::whole) else { return stats };
        stats.redrawn = plan.redraw.iter().map(|a| a.pixels()).sum();

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("alovira") });
        self.pictures.finish(&mut encoder);
        let slot = self.timer.as_ref().and_then(Timer::free);
        let timer = self.timer.as_ref().filter(|_| slot.is_some());
        let jobs = self.draw_passes(&mut encoder, timer, &plan, &mut stats);
        self.present(&mut encoder, timer.map(|t| t.stamp(plan.redraw.is_empty(), true)), target);
        self.meter.finish(&mut encoder, jobs);
        if let (Some(slot), Some(t)) = (slot, &mut self.timer) {
            // Only frames that draw much say something about the quality.
            t.finish(slot, &mut encoder, stats.redrawn * 4 >= whole.pixels());
        }
        self.queue.submit([encoder.finish()]);
        self.queued = false;
        self.pictures.submitted();
        self.meter.submitted();
        if let Some(t) = &mut self.timer {
            t.submitted();
        }
        stats
    }

    /// Draws what has changed into the scene. Returns what was measured on the way.
    fn draw_passes(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        timer: Option<&Timer>,
        plan: &Plan,
        stats: &mut Stats,
    ) -> Jobs {
        let (Some(scene), Some(shapes), Some(glass)) =
            (&self.scene, &self.shape_binding, &self.glass_binding)
        else {
            return Jobs::default();
        };
        let jobs = self.meter.jobs(&self.device, plan, &self.encoded, scene);
        if plan.redraw.is_empty() {
            return jobs;
        }
        stats.passes = plan.passes.len().max(1) as u32;
        let count = plan.passes.len().max(1);
        let looks = |pass: &usize| plan.captures.get(*pass).is_some_and(|c| !c.areas.is_empty());
        let mut next = 0;
        while next < count {
            let pass = next;
            // Glass that does not look again needs no pass of the graphics card for itself, and
            // each of those takes the processor longer than all that is drawn in it.
            next = (pass + 1..count).find(looks).unwrap_or(count);
            if let (Some(b), Some(c)) = (scene.backdrop(pass), plan.captures.get(pass))
                && !c.areas.is_empty()
            {
                scene.capture(encoder, (&self.pipelines.halve, glass), b, c);
                let part = if c.sharp { 1 } else { 4 };
                stats.captured += c.areas.iter().map(|a| a.pixels()).sum::<u64>() / part;
            }

            // Nothing is cleared by the GPU itself: it may round the color differently than
            // a shader does, and redrawn parts would differ from the rest by a shade.
            let load = wgpu::LoadOp::Load;
            let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("alovira scene"),
                color_attachments: &[Some(color_target(&scene.view, load))],
                timestamp_writes: timer.filter(|_| pass == 0).map(|t| t.stamp(true, false)),
                ..Default::default()
            });
            stats.shapes += self.draw_items(&mut rp, scene, plan, pass..next, (shapes, glass));
        }
        let measure = (&self.pipelines.measure, &self.layouts.measure);
        let found = (&jobs, scene.backdrops.as_slice());
        self.meter.measure(&self.device, encoder, measure, &self.sampler, found);
        jobs
    }

    /// Draws the items of these passes. Returns how many shapes that were.
    fn draw_items(
        &self,
        rp: &mut wgpu::RenderPass<'_>,
        scene: &Scene,
        plan: &Plan,
        passes: Range<usize>,
        bindings: (&wgpu::BindGroup, &wgpu::BindGroup),
    ) -> u32 {
        let mut drawn = 0;
        // The areas do not overlap, so each can be finished before the next one.
        for area in &plan.redraw {
            scissor(rp, *area);
            let mut brush = Brush::new(self, rp, bindings);
            if passes.start == 0 {
                brush.wipe();
            }
            for pass in passes.clone() {
                brush.backdrop = scene.backdrop(pass);
                for &i in plan.passes.get(pass).map_or(&[][..], Vec::as_slice) {
                    if self.encoded.items[i as usize].bounds.overlaps(*area) {
                        brush.item(self.encoded.sources[i as usize]);
                    }
                }
            }
            brush.flush();
            drawn += brush.drawn;
        }
        drawn
    }

    /// Copies the scene into the target.
    fn present(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        timestamp_writes: Option<wgpu::RenderPassTimestampWrites<'_>>,
        target: &wgpu::TextureView,
    ) {
        let (Some(scene), Some(glass)) = (&self.scene, &self.glass_binding) else { return };
        let load = wgpu::LoadOp::Clear(wgpu::Color::BLACK);
        let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("alovira present"),
            color_attachments: &[Some(color_target(target, load))],
            timestamp_writes,
            ..Default::default()
        });
        rp.set_pipeline(&self.pipelines.present);
        rp.set_bind_group(0, glass, &[]);
        rp.set_bind_group(1, &scene.binding, &[]);
        rp.draw(0..3, 0..1);
    }
}
