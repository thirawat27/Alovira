// Shared by all shaders: the data of a frame and the distance to rounded shapes.
// Distances are in physical pixels, negative inside. Colors stay in their sRGB encoding.

struct Frame {
    // Size of the scene texture, which is a little larger than the window.
    scene: vec2f,
    window: vec2f,
    clear: vec4f,
    // Physical pixels per point.
    scale: f32,
    // 0 is full quality, 1 leaves out shadows, 2 also leaves out the costly reads.
    thrift: u32,
    // 1 when the window shows what lies below it. Colors are multiplied with their opacity then.
    see_through: u32,
}

struct Outline {
    center: vec2f,
    half_size: vec2f,
    radii: vec2f,
    // 2 is a circle, more is softer, 1 a straight cut and 0 a curve that goes in. A negative one means that
    // `radii` holds four.
    exponent: f32,
    // 1 keeps the outside. Only masks use it.
    outside: f32,
    // Color of the glass, or the soft sides of a mask: left, top, right, bottom.
    extra: vec4f,
    // Cosine and sine of how far it is turned around its center.
    turn: vec2f,
    spare: vec2f,
}

@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var smooth_sampler: sampler;
@group(0) @binding(2) var<storage, read> masks: array<Outline>;

struct Edge {
    distance: f32,
    normal: vec2f,
}

const HALF_EDGE = 0.72;

// Turns a way back by an angle, of which the cosine and the sine are given.
fn turned_back(v: vec2f, turn: vec2f) -> vec2f {
    return vec2f(v.x * turn.x + v.y * turn.y, v.y * turn.x - v.x * turn.y);
}

// Where a pixel is on a shape before that is turned.
fn upright(o: Outline, p: vec2f) -> vec2f {
    return o.center + turned_back(p - o.center, o.turn);
}

fn coverage(distance: f32) -> f32 {
    return 1.0 - smoothstep(-HALF_EDGE, HALF_EDGE, distance);
}

// The point has to be upright.
fn edge_of(o: Outline, p: vec2f) -> Edge {
    let v = p - o.center;
    let side = select(vec2f(-1.0), vec2f(1.0), v >= vec2f(0.0));
    var radii = o.radii;
    if o.exponent < 0.0 {
        // Every corner has its own radius: the upper two in one number, the lower two in the other.
        let pair = select(o.radii.x, o.radii.y, v.y >= 0.0);
        let left = floor(pair / 4096.0);
        radii = vec2f(select(left, pair - left * 4096.0, v.x >= 0.0) / 4.0);
    } else if o.exponent < 0.5 {
        // The circle around the corner is taken away.
        let past = abs(v) - o.half_size;
        let d = o.radii.x - length(past);
        if d > max(past.x, past.y) {
            return Edge(d, side * -past / max(length(past), 1e-6));
        }
        radii = vec2f(0.0);
    }
    let r = clamp(radii, vec2f(0.001), max(o.half_size, vec2f(0.001)));
    let q = abs(v) - (o.half_size - r);
    if q.x > 0.0 && q.y > 0.0 {
        // In a corner the outline is a superellipse. Dividing its value by its slope gives
        // a good distance near the edge, which is where it matters.
        let u = q / r;
        let n = select(abs(o.exponent), 2.0, abs(o.exponent) < 0.5);
        let size = pow(pow(u.x, n) + pow(u.y, n), 1.0 / n);
        let slope = pow(u, vec2f(n - 1.0)) * pow(size, 1.0 - n) / r;
        let steep = max(length(slope), 1e-6);
        return Edge((size - 1.0) / steep, side * slope / steep);
    }
    let d = q - r;
    if d.x > d.y {
        return Edge(d.x, vec2f(side.x, 0.0));
    }
    return Edge(d.y, vec2f(0.0, side.y));
}

fn masked(first: u32, last: u32, at: vec2f) -> f32 {
    var left = 1.0;
    for (var i = first; i < last; i++) {
        let m = masks[i];
        let p = upright(m, at);
        var inside = coverage(edge_of(m, p).distance);
        let near = vec4f(p - (m.center - m.half_size), (m.center + m.half_size) - p);
        let soft = smoothstep(vec4f(0.0), max(m.extra, vec4f(0.001)), near.xyzw);
        let on = select(vec4f(1.0), soft, m.extra > vec4f(0.0));
        inside *= on.x * on.y * on.z * on.w;
        left *= mix(inside, 1.0 - inside, m.outside);
    }
    return left;
}

fn clipped(clip: vec4f, p: vec2f) -> bool {
    return any(p < clip.xy) || any(p > clip.zw);
}

// Corner `i` of a triangle strip that covers `area`.
fn corner_of(area: vec4f, i: u32) -> vec2f {
    return mix(area.xy, area.zw, vec2f(f32(i & 1u), f32(i >> 1u)));
}

fn to_screen(p: vec2f) -> vec4f {
    return vec4f(p / frame.scene * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0);
}
