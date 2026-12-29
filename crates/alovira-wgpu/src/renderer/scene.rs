//! The picture of the window, and what glass sees of it.

use super::setup::make_texture;
use super::{color_target, scissor};
use crate::encode::Encoded;
use crate::images::bind_picture;
use crate::plan::{Area, Capture, Plan, TILE};

/// Format of the scene: one with fine steps of color, and one that also has them for opacity.
pub(super) const fn scene_format(see_through: bool) -> wgpu::TextureFormat {
    if see_through { wgpu::TextureFormat::Rgba16Float } else { wgpu::TextureFormat::Rgb10a2Unorm }
}

/// Sizes of the blurred backdrop, from the full size down to 1/32.
const LEVELS: u32 = 6;
/// Frames after which the memory of a backdrop that nobody needs is freed.
const KEPT: u32 = 600;

pub(super) struct Backdrop {
    /// The whole backdrop, for glass.
    pub binding: wgpu::BindGroup,
    pub view: wgpu::TextureView,
    texture: wgpu::Texture,
    /// The first level it has: 0, or 1 when nobody looks at it in its full size. That takes a
    /// quarter of the memory.
    first: u32,
    /// Frames since it was used, and since its full size was.
    idle: (u32, u32),
    /// One view of each level to draw into, and one to read from.
    targets: Vec<wgpu::TextureView>,
    sources: Vec<wgpu::BindGroup>,
}

/// The picture of the window before it is shown.
pub(super) struct Scene {
    pub window: (u32, u32),
    /// Multiples of the tile size, so every level has whole pixels.
    pub size: (u32, u32),
    texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub binding: wgpu::BindGroup,
    /// The backdrops of the passes, where they have glass.
    pub backdrops: Vec<Option<Backdrop>>,
}

impl Scene {
    /// A scene for a window, in multiples of the tile size.
    pub fn new(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        window: (u32, u32),
        see_through: bool,
    ) -> Self {
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC;
        let (size, format) = (Self::size_for(window), scene_format(see_through));
        let texture = make_texture(device, "alovira scene", size, 1, format, usage);
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let binding = bind_picture(device, layout, &view);
        Self { window, size, texture, view, binding, backdrops: Vec::new() }
    }

    pub fn size_for(window: (u32, u32)) -> (u32, u32) {
        let tile = TILE as u32;
        (window.0.next_multiple_of(tile), window.1.next_multiple_of(tile))
    }

    pub fn whole(&self) -> Area {
        Area::new(0, 0, self.size.0 as i32, self.size.1 as i32)
    }

    /// What the glass of a pass sees, if it has some.
    pub fn backdrop(&self, pass: usize) -> Option<&Backdrop> {
        self.backdrops.get(pass)?.as_ref()
    }

    /// Gives every pass with glass a backdrop, and frees those that nobody needs any more. Returns
    /// whether one is new, and so still empty.
    pub fn keep_backdrops(
        &mut self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        plan: &Plan,
        encoded: &Encoded,
    ) -> bool {
        let mut created = false;
        if self.backdrops.len() < plan.passes.len() {
            self.backdrops.resize_with(plan.passes.len(), || None);
        }
        for (pass, slot) in self.backdrops.iter_mut().enumerate() {
            let list = plan.passes.get(pass).map_or(&[][..], Vec::as_slice);
            let mut reads = list.iter().filter_map(|i| encoded.items[*i as usize].glass);
            let (glass, sharp) = match reads.next() {
                Some(r) => (true, r.sharp || reads.any(|r| r.sharp)),
                None => (false, false),
            };
            let mut first = u32::from(!sharp);
            if let Some(b) = slot {
                b.idle = (
                    if glass { 0 } else { b.idle.0 + 1 },
                    if sharp { 0 } else { b.idle.1.saturating_add(1) },
                );
                if b.idle.0 > KEPT {
                    *slot = None;
                } else if b.first < first && b.idle.1 <= KEPT {
                    first = b.first;
                }
            }
            if glass && slot.as_ref().is_none_or(|b| b.first != first) {
                let kind = (self.size, self.texture.format(), first);
                *slot = Some(Backdrop::new(device, layout, kind));
                created = true;
            }
        }
        created
    }

    /// Copies what lies below the glass of a pass and blurs it into smaller and smaller sizes.
    /// `halve` draws one size from the one before, with the binding `glass`.
    pub fn capture(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        (halve, glass): (&wgpu::RenderPipeline, &wgpu::BindGroup),
        backdrop: &Backdrop,
        Capture { areas, level, sharp }: &Capture,
    ) {
        for a in areas.iter().filter(|_| *sharp) {
            let origin = wgpu::Origin3d { x: a.x0 as u32, y: a.y0 as u32, z: 0 };
            encoder.copy_texture_to_texture(
                wgpu::TexelCopyTextureInfo { origin, ..self.texture.as_image_copy() },
                wgpu::TexelCopyTextureInfo { origin, ..backdrop.texture.as_image_copy() },
                wgpu::Extent3d {
                    width: a.width() as u32,
                    height: a.height() as u32,
                    depth_or_array_layers: 1,
                },
            );
        }
        for l in 1..=(*level).min(LEVELS - 1) {
            // Without the full size, the first blur is made from the scene itself.
            let source = match l {
                1 if !sharp => &self.binding,
                _ => &backdrop.sources[(l - 1 - backdrop.first) as usize],
            };
            let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("alovira blur"),
                color_attachments: &[Some(color_target(
                    &backdrop.targets[(l - backdrop.first) as usize],
                    wgpu::LoadOp::Load,
                ))],
                ..Default::default()
            });
            rp.set_pipeline(halve);
            rp.set_bind_group(0, glass, &[]);
            rp.set_bind_group(1, source, &[]);
            for a in areas {
                let s = |v: i32| v >> l;
                scissor(&mut rp, Area::new(s(a.x0), s(a.y0), s(a.x1), s(a.y1)));
                rp.draw(0..3, 0..1);
            }
        }
    }
}

impl Backdrop {
    pub fn new(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        (size, format, first): ((u32, u32), wgpu::TextureFormat, u32),
    ) -> Self {
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_DST;
        let (size, levels) = ((size.0 >> first, size.1 >> first), LEVELS - first);
        let texture = make_texture(device, "alovira backdrop", size, levels, format, usage);
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let targets: Vec<_> = (0..levels)
            .map(|l| {
                texture.create_view(&wgpu::TextureViewDescriptor {
                    base_mip_level: l,
                    mip_level_count: Some(1),
                    ..Default::default()
                })
            })
            .collect();
        let sources = targets.iter().map(|v| bind_picture(device, layout, v)).collect();
        let binding = bind_picture(device, layout, &view);
        Self { binding, view, texture, first, idle: (0, 0), targets, sources }
    }
}
