//! Glass: what a material becomes under the settings of the theme, and how much of the backdrop it
//! looks at.

use alovira_core::context::Look;
use alovira_core::material::Material;
use alovira_core::paint::{Draw, Glass};
use alovira_core::{Id, Theme};
use bytemuck::{Pod, Zeroable};

use super::{Encoded, FARTHEST, Measure, Source, Surroundings, cut, gpu_outline, grown, outer, px};
use crate::plan::{Area, Item, Reads, hash_bytes, mix};

/// The layout must match the struct in the shader.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct GpuGlass {
    area: [f32; 4],
    clip: [f32; 4],
    bend: [f32; 4],
    pinch: [f32; 4],
    view: [f32; 4],
    tone: [f32; 4],
    rim: [f32; 4],
    light: [f32; 4],
    shadow: [f32; 4],
    middle: [f32; 2],
    toward_light: [f32; 2],
    glow: [f32; 4],
    finish: [f32; 4],
    sheen: [f32; 4],
    tint_follow: f32,
    fuse: f32,
    outlines: [u32; 2],
    masks: [u32; 2],
    weave: [f32; 2],
    contrast: f32,
    spare: [u32; 3],
}

impl GpuGlass {
    /// Follows its outlines to another place in their list.
    pub(super) fn move_outlines(&mut self, by: u32) {
        self.outlines = self.outlines.map(|i| i.wrapping_add(by));
    }

    /// Leaves out what is no number, and limits what goes on without an end. One such value would
    /// spread through everything that is blurred together with the glass.
    fn rein_in(&mut self) {
        // The numbers of outlines and masks are not known yet, and zero.
        for v in bytemuck::cast_slice_mut::<Self, f32>(std::slice::from_mut(self)) {
            *v = if v.is_nan() { 0.0 } else { v.clamp(-FARTHEST, FARTHEST) };
        }
    }

    pub(super) fn set_masks(&mut self, masks: [u32; 2]) {
        self.masks = masks;
    }
}

fn mix_f(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// How far the setting of the theme for glass reaches a material.
struct Setting {
    /// Toward frosted glass, 0 to 1.
    frost: f32,
    /// Toward clear glass, 0 to 1.
    clear: f32,
    /// 1 when the user wants less transparency.
    opaque: f32,
}

impl Setting {
    fn new(m: &Material, look: &Look) -> Self {
        let usual = Theme::DEFAULT_GLASS_TINT;
        let setting = look.glass_tint.clamp(0.0, 1.0);
        let response = m.responds_to_theme;
        Self {
            frost: ((setting - usual) / (1.0 - usual)).max(0.0) * response,
            clear: ((usual - setting) / usual).max(0.0) * response,
            opaque: if look.reduce_transparency { response } else { 0.0 },
        }
    }

    /// Between which brightnesses the backdrop is squeezed.
    fn range(&self, m: &Material, dark: f32) -> (f32, f32) {
        let mut low = mix_f(m.light_range.0, m.dark_range.0, dark);
        let mut high = mix_f(m.light_range.1, m.dark_range.1, dark);
        let dense = (0.9 * self.opaque).max(0.72 * self.frost);
        let colorless = m.tint.a <= 0.0;
        if colorless {
            low *= 1.0 - 0.05 * self.clear;
            high = mix_f(high, 1.0, 0.25 * self.clear);
        }
        if colorless || m.tint_follow > 0.5 {
            low = mix_f(low, mix_f(0.97, 0.13, dark), dense);
            high = mix_f(high, mix_f(1.0, 0.18, dark), dense);
        }
        (low, high)
    }

    /// Radius of the blur in points.
    fn blur(&self, m: &Material) -> f32 {
        m.blur * (1.0 + 1.5 * self.frost) * (1.0 - 0.62 * self.clear) + 12.0 * self.opaque
    }
}

/// A piece of glass on its way to the shader.
struct Pane<'a> {
    glass: &'a Glass,
    /// Pixels per point.
    k: f32,
    presence: f32,
    dark: f32,
    /// The curved edge never gets wider than the glass: 1 where there is room for it.
    fit: f32,
    /// How much of it the finish hides, 0 to 1.
    cover: f32,
    /// Strength of the shadow.
    shadow: f32,
    clip: [f32; 4],
}

impl Pane<'_> {
    /// Whether nothing can be seen through it.
    fn is_solid(&self) -> bool {
        self.cover >= 0.999
    }

    /// Applies the settings of the theme to the material.
    fn encode(&self, look: &Look) -> GpuGlass {
        let Self { glass: g, k, presence, dark, fit, cover, shadow, clip } = *self;
        let (m, f) = (&g.material, &g.material.finish);
        let setting = Setting::new(m, look);
        let (low, high) = setting.range(m, dark);
        let contrast = if look.increase_contrast && m.rim > 0.0 { 0.5 } else { 0.0 };
        // No light passes through it that could color the shadow.
        let shadow_tint = if self.is_solid() { 0.0 } else { m.shadow_tint };
        let body = g.body();
        let spread = 2.0 * m.shadow_radius + m.shadow_offset.abs();
        let spread = if shadow > 0.0 { spread } else { 0.0 };
        let middle = body.center() * k;
        let angle = look.light_angle + g.highlight_angle;
        let (glow_at, glow) = g.glow.unwrap_or((body.center(), 0.0));
        let glow_radius = (body.width().max(body.height()) * 0.5).clamp(22.0, 70.0);
        let color = f.color(dark);
        GpuGlass {
            area: cut(px(body.expand(spread + 3.0 + 0.3 * g.fuse), k), clip),
            clip,
            bend: [
                m.refraction * fit.max(0.35) * presence * k,
                m.depth.max(0.0) * fit * k,
                m.outer_refraction * fit * presence * k,
                m.outer_depth * fit * k,
            ],
            pinch: [
                m.pinch * fit * presence * k,
                m.pinch_width * fit * k,
                m.sideways,
                m.dispersion,
            ],
            view: [
                m.corner_dispersion,
                setting.blur(m) * k * presence.sqrt(),
                mix_f(1.0, m.magnify, presence),
                presence,
            ],
            tone: [dark, low, high, m.saturation],
            rim: [
                (m.rim * mix_f(1.0, 0.72, dark)).min(1.0),
                m.rim_width * k.max(1.0),
                m.rim_base,
                (m.dark_edge + contrast).min(0.9),
            ],
            light: [
                m.light_spill * presence,
                m.inner_glow * mix_f(1.0, 0.6, dark),
                m.inner_shadow,
                g.brightness,
            ],
            shadow: [shadow, m.shadow_radius * k, m.shadow_offset * k, shadow_tint],
            middle: [middle.x, middle.y],
            toward_light: [angle.sin(), -angle.cos()],
            finish: [color.r, color.g, color.b, cover],
            weave: [f.weave, f.weave_size.max(0.5)],
            sheen: [f.gloss, f.bevel, f.bevel_width * k, f.rainbow],
            contrast,
            glow: [glow_at.x * k, glow_at.y * k, glow.clamp(0.0, 1.0) * presence, glow_radius * k],
            tint_follow: m.tint_follow,
            fuse: g.fuse * k,
            ..GpuGlass::default()
        }
    }

    /// Radius of its softest look at the backdrop, which decides how many blur levels are needed,
    /// and how far beyond the glass they have to be right. It moves the backdrop by `moved`, and
    /// `half` is half of its smallest side. The numbers are those of `glass.wgsl`: they have to
    /// change together.
    fn softest(&self, gpu: &GpuGlass, moved: f32, half: f32) -> f32 {
        let (blur, spill, dark_edge) = (gpu.view[1], gpu.light[0], gpu.rim[3]);
        let k = self.k;
        // Where the edge squeezes many pixels into one, it takes them from a smaller level.
        let mut softest = blur.max((0.4 * moved).min(6.0));
        // A finish that hides more than half of the glass shows a soft backdrop in the rest.
        if self.cover >= 0.5 {
            softest = softest.max(4.0 * k);
        }
        if spill > 0.0 {
            softest = softest.max(14.0 * k);
        }
        if self.shadow > 0.0 && self.glass.material.shadow_tint > 0.0 {
            softest = softest.max((1.6 * half).max(10.0 * k));
        }
        if dark_edge > 0.0 {
            softest = softest.max((0.85 * half).max(6.0 * k));
        }
        softest
    }

    /// How much of the backdrop it looks at.
    fn reads(&self, gpu: &GpuGlass) -> Reads {
        let Self { glass: g, k, clip, shadow, .. } = *self;
        let blur = gpu.view[1];
        let edges = px(g.body(), k);
        let seen = outer(cut(grown(edges, 1.0), clip));
        // As thick as the shader knows it, which is more than what can be seen of it.
        let half = 0.5 * (edges[2] - edges[0]).min(edges[3] - edges[1]).max(0.0);
        let longest = seen.width().max(seen.height()) as f32;
        let moved = gpu.bend[2].abs() + gpu.bend[0].abs() + 1.6 * gpu.pinch[0].abs();
        let softest = self.softest(gpu, moved, half);
        let mut level = (1.0 + 0.75 * softest).log2().ceil();
        if g.measure.is_some() {
            level = level.max((longest / 8.0).max(1.0).log2().ceil().min(4.0));
        }
        let level = level.clamp(0.0, 5.0);
        let moved = moved * (1.0 + g.material.dispersion.abs());
        let reach = 4.0 * level.exp2() + 0.8 * gpu.bend[1] + moved + 6.0 * k;
        // Glass that makes things smaller shows more of them than lies below it.
        let more = 0.5 * (1.0 / gpu.view[2].max(0.05) - 1.0).max(0.0);
        let (wide, high) = (more * (edges[2] - edges[0]), more * (edges[3] - edges[1]));
        let [x0, y0, x1, y1] = [seen.x0, seen.y0, seen.x1, seen.y1].map(|v| v as f32);

        let mut shade = grown(edges, 0.55 * gpu.shadow[1]);
        shade[3] += gpu.shadow[2];
        Reads {
            body: seen,
            shadow: if shadow > 0.0 { outer(cut(shade, clip)) } else { Area::default() },
            read: outer(grown([x0 - wide, y0 - high, x1 + wide, y1 + high], reach)),
            level: level as u32,
            // At its edge, glass blurs least. Below this radius the shader starts to mix in the
            // backdrop in its full size.
            sharp: 0.45 * blur < 1.36 || (g.measure.is_some() && longest < 16.0),
        }
    }
}

impl Encoded {
    /// Encodes a piece of glass, and works out how much of the backdrop it can see.
    pub(super) fn glass(&mut self, g: &Glass, draw: &Draw, env: &Surroundings<'_>) {
        let (k, m, look) = (env.scale, &g.material, &env.look);
        let presence = g.presence.clamp(0.0, 1.0) * draw.opacity;
        if presence <= 0.001 || g.shapes.is_empty() {
            return;
        }
        let first = self.outlines.len() as u32;
        let thinnest = self.glass_outlines(g, k);
        let shadow = if env.thrift > 0 {
            0.0
        } else {
            (m.shadow * (1.0 + g.shadow_boost.clamp(0.0, 1.0))).min(0.6) * presence
        };
        let covers = look.reduce_transparency && m.finish.cover > 0.0;
        let pane = Pane {
            glass: g,
            k,
            presence,
            dark: g.darkness.clamp(0.0, 1.0),
            fit: (0.98 * thinnest / m.depth.max(0.1)).min(1.0),
            cover: if covers { 1.0 } else { m.finish.cover },
            shadow,
            clip: px(draw.clip, k),
        };
        let mut gpu = pane.encode(look);
        gpu.rein_in();

        let mut hash = self.mask_hash(draw.masks);
        hash = mix(hash, g.measure.map_or(0, Id::value));
        hash = hash_bytes(hash, bytemuck::bytes_of(&gpu));
        hash = hash_bytes(hash, bytemuck::cast_slice(&self.outlines[first as usize..]));
        gpu.outlines = [first, self.outlines.len() as u32];
        gpu.masks = [draw.masks.0, draw.masks.1];

        let (bounds, index) = (outer(gpu.area), self.glasses.len() as u32);
        // Solid glass looks at nothing, so for the planner it is a shape like any other.
        let reads = (!pane.is_solid()).then(|| pane.reads(&gpu));
        if let Some(id) = g.measure.filter(|_| reads.is_some()) {
            // Beyond its clip the backdrop is not copied, and may be from an older frame.
            let area = outer(cut(px(g.shapes[0].0.bounds(), k), pane.clip));
            if !area.is_empty() {
                self.measures.push(Measure { item: self.items.len() as u32, id, area });
            }
        }
        self.sources.push(match reads {
            None => Source::Solid(index),
            Some(_) if pane.cover > 0.0 => Source::Coated(index),
            Some(_) => Source::Glass(index),
        });
        self.items.push(Item { bounds, hash, glass: reads });
        self.glasses.push(gpu);
    }

    /// Encodes the outlines of a piece of glass. Returns half of its smallest side in points.
    fn glass_outlines(&mut self, g: &Glass, k: f32) -> f32 {
        let mut thinnest = f32::MAX;
        for (outline, tint) in &g.shapes {
            let mut o = gpu_outline(outline, k);
            o.half_size = o.half_size.map(|h| h.max(0.25 * k));
            thinnest = thinnest.min(o.half_size[0].min(o.half_size[1]) / k);
            o.extra = if tint.a > 0.0 { *tint } else { g.material.tint }.to_array();
            self.outlines.push(o);
        }
        thinnest
    }
}
