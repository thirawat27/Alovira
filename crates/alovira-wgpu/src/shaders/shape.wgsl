// Everything that is not glass.

struct Shape {
    // Pixels it can change: left, top, right, bottom.
    area: vec4f,
    clip: vec4f,
    // Center and half size, or the two ends of a line, or center, radius and start of an arc.
    place: vec4f,
    // Corner radii and exponent. The last one is the width of a stroke or the softness.
    form: vec4f,
    color: vec4f,
    color_end: vec4f,
    // Ends of the color blend, or the part of the picture, or the sweep of an arc.
    extra: vec4f,
    kind: u32,
    first_mask: u32,
    last_mask: u32,
    // Angle by which it is turned around its center.
    turn: f32,
}

@group(0) @binding(3) var<storage, read> shapes: array<Shape>;
@group(0) @binding(4) var letters: texture_2d<f32>;
@group(0) @binding(5) var colored_letters: texture_2d<f32>;
@group(1) @binding(0) var picture: texture_2d<f32>;

const FILL = 0u;
const STROKE = 1u;
const SHADOW = 2u;
const LINE = 3u;
const ARC = 4u;
const PICTURE = 5u;
const LETTER = 6u;
const COLORED_LETTER = 7u;
const TAU = 6.2831853;

struct Varying {
    @builtin(position) position: vec4f,
    @interpolate(flat) @location(0) index: u32,
}

@vertex
fn shape_vertex(@builtin(vertex_index) i: u32, @builtin(instance_index) index: u32) -> Varying {
    return Varying(to_screen(corner_of(shapes[index].area, i)), index);
}

fn premultiplied(c: vec4f) -> vec4f {
    return vec4f(c.rgb * c.a, c.a);
}

fn line_distance(a: vec2f, b: vec2f, p: vec2f) -> f32 {
    let d = b - a;
    let t = clamp(dot(p - a, d) / max(dot(d, d), 1e-6), 0.0, 1.0);
    return distance(p, a + d * t);
}

// Where a pixel of a letter is in the store. Beyond the edge of its image it stays in the middle of
// the empty gap, because the soft edge of a scaled one reaches further, up to the next image.
fn place_in_store(s: Shape, p: vec2f, size: vec2u) -> vec2f {
    let gap = 0.5 / vec2f(size);
    let at = mix(s.extra.xy, s.extra.zw, (p - s.place.xy) / s.place.zw);
    return clamp(at, s.extra.xy - gap, s.extra.zw + gap);
}

@fragment
fn shape_fragment(in: Varying) -> @location(0) vec4f {
    let s = shapes[in.index];
    let at_pixel = in.position.xy;
    if clipped(s.clip, at_pixel) {
        return vec4f(0.0);
    }
    var p = at_pixel;
    if s.turn != 0.0 {
        let is_letter = s.kind == LETTER || s.kind == COLORED_LETTER;
        let center = s.place.xy + select(vec2f(0.0), 0.5 * s.place.zw, is_letter);
        p = center + turned_back(p - center, vec2f(cos(s.turn), sin(s.turn)));
    }
    var color = s.color;
    var cover = 0.0;
    switch s.kind {
        case LETTER: {
            let at = place_in_store(s, p, textureDimensions(letters));
            cover = textureSampleLevel(letters, smooth_sampler, at, 0.0).r;
        }
        case COLORED_LETTER: {
            let at = place_in_store(s, p, textureDimensions(colored_letters));
            let c = textureSampleLevel(colored_letters, smooth_sampler, at, 0.0);
            return c * s.color.a * masked(s.first_mask, s.last_mask, at_pixel);
        }
        case LINE: {
            cover = coverage(line_distance(s.place.xy, s.place.zw, p) - 0.5 * s.form.w);
        }
        case ARC: {
            let v = p - s.place.xy;
            let radius = s.place.z;
            let start = s.place.w;
            let sweep = s.extra.x;
            var angle = atan2(v.x, -v.y) - start;
            angle -= floor(angle / TAU) * TAU;
            var d = abs(length(v) - radius);
            var t = angle / sweep;
            if angle > sweep {
                let from_start = distance(v, radius * vec2f(sin(start), -cos(start)));
                let stop = start + sweep;
                let from_end = distance(v, radius * vec2f(sin(stop), -cos(stop)));
                d = min(from_start, from_end);
                t = select(0.0, 1.0, from_end < from_start);
            }
            color = mix(s.color, s.color_end, clamp(t, 0.0, 1.0));
            cover = coverage(d - 0.5 * s.form.w);
        }
        default: {
            let o = Outline(s.place.xy, s.place.zw, s.form.xy, s.form.z, 0.0, vec4f(0.0),
                vec2f(1.0, 0.0), vec2f(0.0));
            let d = edge_of(o, p).distance;
            if s.kind == SHADOW {
                cover = 1.0 / (1.0 + exp(d / max(0.42 * s.form.w, 0.1)));
            } else if s.kind == STROKE {
                cover = coverage(abs(d + 0.5 * s.form.w) - 0.5 * s.form.w);
            } else {
                cover = coverage(d);
            }
            if s.kind == PICTURE {
                let part = (p - s.place.xy) / (2.0 * s.place.zw) + 0.5;
                let at = mix(s.extra.xy, s.extra.zw, clamp(part, vec2f(0.0), vec2f(1.0)));
                let dots = abs(s.extra.zw - s.extra.xy) * vec2f(textureDimensions(picture));
                let shrink = dots / max(2.0 * s.place.zw, vec2f(1.0));
                let level = log2(max(max(shrink.x, shrink.y), 1.0));
                let c = textureSampleLevel(picture, smooth_sampler, at, level);
                let tint = vec4f(s.color.rgb * s.color.a, s.color.a);
                return c * tint * cover * masked(s.first_mask, s.last_mask, at_pixel);
            }
            let way = s.extra.zw - s.extra.xy;
            let long = dot(way, way);
            if long > 0.0 {
                let t = clamp(dot(p - s.extra.xy, way) / long, 0.0, 1.0);
                color = mix(s.color, s.color_end, t);
            }
        }
    }
    return premultiplied(color) * cover * masked(s.first_mask, s.last_mask, at_pixel);
}
