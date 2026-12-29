//! Smaller sizes of an image, which are used where it is drawn small.

use super::{FORMAT, bind_picture};
use crate::renderer::setup::render_pipeline;

/// Draws a level of a texture from the one before.
pub(super) struct Step {
    source: wgpu::BindGroup,
    target: wgpu::TextureView,
}

pub(super) fn steps(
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
pub(super) fn draw_steps(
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
        source: wgpu::ShaderSource::Wgsl(include_str!("../shaders/smaller.wgsl").into()),
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label,
        bind_group_layouts: &[Some(layout)],
        ..Default::default()
    });
    let entries = ("smaller_vertex", "smaller_fragment");
    render_pipeline(device, "alovira image", &layout, &module, entries, (FORMAT, None))
}

/// An image at half its size, each pixel the mean of up to four.
pub(super) fn halved((w, h): (u32, u32), pixels: &[u8]) -> ((u32, u32), Vec<u8>) {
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
