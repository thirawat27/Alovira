//! What a renderer makes once: pipelines, the layouts of their bindings, and buffers.

use std::ops::Range;

/// How the resources of the shaders are bound.
pub(super) struct Layouts {
    pub shape: wgpu::BindGroupLayout,
    pub glass: wgpu::BindGroupLayout,
    pub picture: wgpu::BindGroupLayout,
    pub measure: wgpu::BindGroupLayout,
}

impl Layouts {
    pub fn new(device: &wgpu::Device) -> Self {
        let results = buffer_entry(3, wgpu::BufferBindingType::Storage { read_only: false });
        let computes =
            |e| wgpu::BindGroupLayoutEntry { visibility: wgpu::ShaderStages::COMPUTE, ..e };
        Self {
            shape: layout(
                device,
                "alovira shapes",
                &[uniform(0), sampler_entry(1), storage(2), storage(3), texture(4), texture(5)],
            ),
            glass: layout(
                device,
                "alovira glass",
                &[uniform(0), sampler_entry(1), storage(2), storage(3), storage(4)],
            ),
            picture: layout(device, "alovira picture", &[texture(0)]),
            measure: layout(
                device,
                "alovira measure",
                &[texture(0), sampler_entry(1), storage(2), results].map(computes),
            ),
        }
    }
}

pub(super) fn make_sampler(device: &wgpu::Device) -> wgpu::Sampler {
    device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("alovira"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        ..Default::default()
    })
}

/// A buffer that grows with what is written to it.
pub(super) struct Storage {
    label: &'static str,
    pub buffer: wgpu::Buffer,
    /// What the buffer holds.
    data: Vec<u8>,
}

impl Storage {
    pub fn new(device: &wgpu::Device, label: &'static str, size: u64) -> Self {
        Self { label, buffer: Self::buffer(device, label, size), data: Vec::new() }
    }

    fn buffer(device: &wgpu::Device, label: &str, size: u64) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    /// Writes what differs from the data of the last call. Returns whether the buffer had to be
    /// replaced by a larger one.
    pub fn write(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, data: &[u8]) -> bool {
        let grows = data.len() as u64 > self.buffer.size();
        if grows {
            let size = (data.len() as u64).next_power_of_two();
            self.buffer = Self::buffer(device, self.label, size);
            self.data.clear();
        }
        let changed = difference(&self.data, data);
        if !changed.is_empty() {
            queue.write_buffer(&self.buffer, changed.start as u64, &data[changed.clone()]);
            let kept = self.data.len().min(data.len());
            self.data.truncate(data.len());
            self.data.extend_from_slice(&data[kept..]);
            let old = changed.start..changed.end.min(kept);
            self.data[old.clone()].copy_from_slice(&data[old]);
        }
        grows
    }
}

/// The part of the new data that has to be written over the old one, in whole blocks.
fn difference(old: &[u8], new: &[u8]) -> Range<usize> {
    const BLOCK: usize = 256;
    let same = |(a, b): &(&[u8], &[u8])| a == b;
    let both = old.len().min(new.len());
    // What the buffer holds beyond the new data does not matter.
    let blocks = old[..both].chunks(BLOCK).zip(new[..both].chunks(BLOCK));
    let first = (blocks.clone().take_while(same).count() * BLOCK).min(both);
    if new.len() > both || first == both {
        return first..new.len();
    }
    let last = blocks.rev().take_while(same).count();
    first..((both.div_ceil(BLOCK) - last) * BLOCK).min(both)
}

pub(super) struct Pipelines {
    pub shape: wgpu::RenderPipeline,
    pub glass: wgpu::RenderPipeline,
    pub coated: wgpu::RenderPipeline,
    pub solid: wgpu::RenderPipeline,
    pub halve: wgpu::RenderPipeline,
    pub wipe: wgpu::RenderPipeline,
    pub present: wgpu::RenderPipeline,
    pub measure: wgpu::ComputePipeline,
}

struct Shaders {
    shape: wgpu::ShaderModule,
    glass: wgpu::ShaderModule,
    screen: wgpu::ShaderModule,
    measure: wgpu::ShaderModule,
}

impl Shaders {
    fn new(device: &wgpu::Device) -> Self {
        const COMMON: &str = include_str!("../shaders/common.wgsl");
        const FINISH: &str = include_str!("../shaders/finish.wgsl");
        let module = |label, parts: &[&str]| {
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(parts.concat().into()),
            })
        };
        Self {
            shape: module("alovira shape", &[COMMON, include_str!("../shaders/shape.wgsl")]),
            glass: module(
                "alovira glass",
                &[COMMON, include_str!("../shaders/glass.wgsl"), FINISH],
            ),
            screen: module("alovira screen", &[COMMON, include_str!("../shaders/screen.wgsl")]),
            measure: module("alovira measure", &[include_str!("../shaders/measure.wgsl")]),
        }
    }
}

/// The pipeline that finds how bright the backdrop of glass is.
fn measure_pipeline(
    device: &wgpu::Device,
    module: &wgpu::ShaderModule,
    layout: &wgpu::PipelineLayout,
) -> wgpu::ComputePipeline {
    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("alovira measure"),
        layout: Some(layout),
        module,
        entry_point: Some("measure"),
        compilation_options: Default::default(),
        cache: None,
    })
}

impl Pipelines {
    pub fn new(
        device: &wgpu::Device,
        (scene, target): (wgpu::TextureFormat, wgpu::TextureFormat),
        layouts: &Layouts,
    ) -> Self {
        let code = Shaders::new(device);
        let pipeline_layout = |groups: &[Option<&wgpu::BindGroupLayout>]| {
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("alovira"),
                bind_group_layouts: groups,
                ..Default::default()
            })
        };
        let shape_group = pipeline_layout(&[Some(&layouts.shape), Some(&layouts.picture)]);
        let glass_group = pipeline_layout(&[Some(&layouts.glass), Some(&layouts.picture)]);
        let over = Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING);
        let on_glass = |label, code, entries, format, blend| Recipe {
            label,
            layout: &glass_group,
            code,
            entries,
            output: (format, blend),
        };
        let glass =
            |label, entry| on_glass(label, &code.glass, ("glass_vertex", entry), scene, over);
        let screen = |label, entry, format| {
            on_glass(label, &code.screen, ("screen_vertex", entry), format, None)
        };
        let recipes = [
            Recipe {
                label: "alovira shape",
                layout: &shape_group,
                code: &code.shape,
                entries: ("shape_vertex", "shape_fragment"),
                output: (scene, over),
            },
            glass("alovira glass", "glass_fragment"),
            glass("alovira coated glass", "coated_fragment"),
            glass("alovira solid", "solid_fragment"),
            screen("alovira blur", "halve_fragment", scene),
            screen("alovira wipe", "wipe_fragment", scene),
            screen("alovira present", "present_fragment", target),
        ];
        let [shape, glass, coated, solid, halve, wipe, present] = make_all(device, recipes);
        let layout = pipeline_layout(&[Some(&layouts.measure)]);
        let measure = measure_pipeline(device, &code.measure, &layout);
        Self { shape, glass, coated, solid, halve, wipe, present, measure }
    }
}

/// What [`render_pipeline`] needs for one pipeline.
struct Recipe<'a> {
    label: &'static str,
    layout: &'a wgpu::PipelineLayout,
    code: &'a wgpu::ShaderModule,
    entries: (&'static str, &'static str),
    output: (wgpu::TextureFormat, Option<wgpu::BlendState>),
}

impl Recipe<'_> {
    fn make(self, device: &wgpu::Device) -> wgpu::RenderPipeline {
        render_pipeline(device, self.label, self.layout, self.code, self.entries, self.output)
    }
}

/// Makes the pipelines on a thread each. A driver takes most of a second to compile them for a
/// program that it does not know yet.
#[cfg(not(target_family = "wasm"))]
fn make_all<const N: usize>(
    device: &wgpu::Device,
    recipes: [Recipe<'_>; N],
) -> [wgpu::RenderPipeline; N] {
    // Only one thread at a time can use OpenGL, and wgpu gives up when another has to wait long.
    if device.adapter_info().backend == wgpu::Backend::Gl {
        return recipes.map(|r| r.make(device));
    }
    std::thread::scope(|s| {
        let threads = recipes.map(|r| s.spawn(|| r.make(device)));
        // What went wrong there goes wrong here, as without the threads.
        threads.map(|t| t.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
    })
}

/// Makes the pipelines one after the other, because there are no threads.
#[cfg(target_family = "wasm")]
fn make_all<const N: usize>(
    device: &wgpu::Device,
    recipes: [Recipe<'_>; N],
) -> [wgpu::RenderPipeline; N] {
    recipes.map(|r| r.make(device))
}

/// A pipeline that draws strips of triangles, with the names of its shaders.
pub(crate) fn render_pipeline(
    device: &wgpu::Device,
    label: &str,
    layout: &wgpu::PipelineLayout,
    code: &wgpu::ShaderModule,
    entries: (&str, &str),
    (format, blend): (wgpu::TextureFormat, Option<wgpu::BlendState>),
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: code,
            entry_point: Some(entries.0),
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
            module: code,
            entry_point: Some(entries.1),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

fn layout(
    device: &wgpu::Device,
    label: &str,
    entries: &[wgpu::BindGroupLayoutEntry],
) -> wgpu::BindGroupLayout {
    device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some(label), entries })
}

fn entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    let visibility = wgpu::ShaderStages::VERTEX_FRAGMENT;
    wgpu::BindGroupLayoutEntry { binding, visibility, ty, count: None }
}

fn buffer_entry(binding: u32, ty: wgpu::BufferBindingType) -> wgpu::BindGroupLayoutEntry {
    entry(
        binding,
        wgpu::BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None },
    )
}

fn uniform(binding: u32) -> wgpu::BindGroupLayoutEntry {
    buffer_entry(binding, wgpu::BufferBindingType::Uniform)
}

fn storage(binding: u32) -> wgpu::BindGroupLayoutEntry {
    buffer_entry(binding, wgpu::BufferBindingType::Storage { read_only: true })
}

fn sampler_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    entry(binding, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering))
}

fn texture(binding: u32) -> wgpu::BindGroupLayoutEntry {
    entry(
        binding,
        wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
    )
}

pub(crate) fn make_texture(
    device: &wgpu::Device,
    label: &str,
    (width, height): (u32, u32),
    levels: u32,
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: levels,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

/// Binds resources in order, starting at 0.
pub(super) fn bind<'a, const N: usize, const M: usize>(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    common: [wgpu::BindingResource<'a>; N],
    own: [wgpu::BindingResource<'a>; M],
) -> wgpu::BindGroup {
    let entries: Vec<_> = (0..)
        .zip(common.into_iter().chain(own))
        .map(|(binding, resource)| wgpu::BindGroupEntry { binding, resource })
        .collect();
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("alovira"),
        layout,
        entries: &entries,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writing only the difference leaves the same in the buffer as writing everything.
    #[test]
    fn a_difference_is_all_that_has_to_be_written() {
        let mut state = 5;
        let mut random = |most: usize| {
            state = crate::plan::mix(state, 3);
            (state % most as u64) as usize
        };
        let mut buffer: Vec<u8> = Vec::new();
        let mut data: Vec<u8> = Vec::new();
        let mut written = 0;
        for round in 0..2000 {
            let old = data.clone();
            if random(3) == 0 {
                data.resize(4 * random(600), 1);
            }
            for _ in 0..random(3).min(data.len()) {
                let at = random(data.len());
                data[at] = random(256) as u8;
            }
            let part = difference(&old, &data);
            assert!(
                part.start.is_multiple_of(4) && part.len().is_multiple_of(4),
                "round {round}: {part:?}"
            );
            written += part.len();
            buffer.resize(buffer.len().max(data.len()), 0);
            buffer[part.clone()].copy_from_slice(&data[part]);
            assert!(buffer.starts_with(&data), "round {round}");
        }
        assert!(written < 2000 * 1000, "{written} bytes are nearly everything");
        assert!(difference(&data, &data).is_empty());
    }
}
