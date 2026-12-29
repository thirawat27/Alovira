//! Turns outlines and lines into what the shader draws.

use alovira_core::paint::{Draw, Mask, Outline, Paint};
use alovira_core::{Color, Rect, Vec2, vec2};

use super::{FARTHEST, GpuOutline, GpuShape, grown, px};

pub(super) const FILL: u32 = 0;

const STROKE: u32 = 1;

const SHADOW: u32 = 2;

const LINE: u32 = 3;

const ARC: u32 = 4;

pub(super) const PICTURE: u32 = 5;

impl GpuOutline {
    pub(super) fn masking(m: &Mask, k: f32) -> Self {
        let f = m.feather;
        Self {
            outside: if m.outside { 1.0 } else { 0.0 },
            extra: [f.left, f.top, f.right, f.bottom].map(|v| v * k),
            ..gpu_outline(&m.outline, k)
        }
    }
}

pub(super) fn gpu_outline(o: &Outline, k: f32) -> GpuOutline {
    let (radii, exponent) = o.curve();
    let mut radii = [radii.x * k, radii.y * k];
    let mut exponent = exponent;
    if let Some((all, curve)) = o.corners.each(o.rect.size()) {
        // Two in a number, in quarters of a pixel. The shader knows it from the sign.
        let [a, b, c, d] = all.map(|r| (4.0 * r * k).round().clamp(0.0, 4095.0));
        (radii, exponent) = ([a * 4096.0 + b, d * 4096.0 + c], -curve);
    }
    let (mut c, mut h) = (o.rect.center() * k, o.rect.size() * (0.5 * k));
    if !(h.x < FARTHEST && h.y < FARTHEST) {
        // It may go on without an end, which has no center.
        let [x0, y0, x1, y1] = px(o.rect, k);
        (c, h) = (vec2(x0 + x1, y0 + y1) * 0.5, vec2(x1 - x0, y1 - y0) * 0.5);
    }
    GpuOutline {
        center: [c.x, c.y],
        half_size: [h.x.max(0.0), h.y.max(0.0)],
        radii,
        exponent,
        turn: [o.angle.cos(), o.angle.sin()],
        ..GpuOutline::default()
    }
}

/// Turns what is drawn at one place into shapes.
pub(super) struct Pen {
    pub(super) base: GpuShape,
    opacity: f32,
    /// Pixels per point.
    k: f32,
}

impl Pen {
    pub(super) fn new(draw: &Draw, k: f32) -> Self {
        let base = GpuShape { clip: px(draw.clip, k), ..GpuShape::default() };
        Self { base, opacity: draw.opacity, k }
    }

    pub(super) fn faded(&self, c: Color) -> [f32; 4] {
        let c = c.to_array();
        [c[0], c[1], c[2], c[3] * self.opacity]
    }

    pub(super) fn painted(&self, outline: &Outline, paint: &Paint) -> GpuShape {
        let k = self.k;
        let o = gpu_outline(outline, k);
        let mut s = GpuShape {
            area: grown(px(outline.bounds(), k), 1.0),
            place: [o.center[0], o.center[1], o.half_size[0], o.half_size[1]],
            form: [o.radii[0], o.radii[1], o.exponent, 0.0],
            turn: outline.angle,
            ..self.base
        };
        match paint {
            Paint::Solid(c) => s.color = self.faded(*c),
            Paint::Linear { from, to, start, end } => {
                let (center, half) = (vec2(s.place[0], s.place[1]), vec2(s.place[2], s.place[3]));
                let at =
                    |p: Vec2| center + vec2((2.0 * p.x - 1.0) * half.x, (2.0 * p.y - 1.0) * half.y);
                let (a, b) = (at(*start), at(*end));
                (s.color, s.color_end) = (self.faded(*from), self.faded(*to));
                s.extra = [a.x, a.y, b.x, b.y];
            }
            // `Paint` may get more kinds, and this has to learn each of them.
            _ => debug_assert!(false, "a paint that cannot be drawn: {paint:?}"),
        }
        s
    }

    pub(super) fn stroke(&self, outline: &Outline, width: f32, paint: &Paint) -> GpuShape {
        let mut s = GpuShape { kind: STROKE, ..self.painted(outline, paint) };
        s.form[3] = (width * self.k).max(0.75);
        s
    }

    pub(super) fn shadow(&self, outline: &Outline, radius: f32, color: Color) -> GpuShape {
        let mut s = GpuShape { kind: SHADOW, ..self.painted(outline, &color.into()) };
        s.form[3] = radius * self.k;
        s.area = grown(s.area, 2.5 * radius * self.k);
        s
    }

    pub(super) fn line(&self, (from, to): (Vec2, Vec2), width: f32, color: Color) -> GpuShape {
        let k = self.k;
        let (a, b, w) = (from * k, to * k, (width * k).max(0.7));
        let r = px(Rect::from_min_max(from.min(to), from.max(to)), k);
        GpuShape {
            kind: LINE,
            area: grown(r, 0.5 * w + 1.0),
            place: [a.x, a.y, b.x, b.y],
            form: [0.0, 0.0, 0.0, w],
            color: self.faded(color),
            ..self.base
        }
    }

    /// A `part` of a picture, in parts of its size.
    pub(super) fn picture(&self, outline: &Outline, part: &Rect, tint: Color) -> GpuShape {
        let extra = [part.min.x, part.min.y, part.max.x, part.max.y];
        GpuShape { kind: PICTURE, extra, ..self.painted(outline, &tint.into()) }
    }

    pub(super) fn arc(
        &self,
        (center, radius): (Vec2, f32),
        width: f32,
        (start, sweep): (f32, f32),
        colors: [Color; 2],
    ) -> GpuShape {
        let (c, r, w) = (center * self.k, radius * self.k, width * self.k);
        let reach = r + 0.5 * w + 1.0;
        GpuShape {
            kind: ARC,
            area: [c.x - reach, c.y - reach, c.x + reach, c.y + reach],
            place: [c.x, c.y, r, start],
            form: [0.0, 0.0, 0.0, w],
            color: self.faded(colors[0]),
            color_end: self.faded(colors[1]),
            extra: [sweep.min(std::f32::consts::TAU), 0.0, 0.0, 0.0],
            ..self.base
        }
    }
}
