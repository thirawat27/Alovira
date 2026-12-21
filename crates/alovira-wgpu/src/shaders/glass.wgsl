// Glass. Each pixel finds its place on the curved edge, bends its view of the backdrop
// accordingly, and then adds the light that the surface catches.

struct Glass {
    area: vec4f,
    clip: vec4f,
    // Main bend and the ring at the outline: how far, how wide, how far, how wide.
    bend: vec4f,
    // Pinch: how far, how wide. Then how much only the sides bend, and the color fringes.
    pinch: vec4f,
    // Fringes in the corners, blur radius, magnification, presence.
    view: vec4f,
    // Darkness, darkest and brightest output, saturation.
    tone: vec4f,
    // Strength and width of the bright edge, its part on all sides, the dark line.
    rim: vec4f,
    // Light from outside, inner glow, inner shadow, added brightness.
    light: vec4f,
    // Opacity, radius, offset and color of the shadow.
    shadow: vec4f,
    // Middle of the element and the direction of the light.
    middle: vec2f,
    toward_light: vec2f,
    // Place, strength and radius of the press light.
    glow: vec4f,
    // Color of the finish, and how much of the glass it covers.
    finish: vec4f,
    // Gloss, strength and width of the raised edge, rainbow.
    sheen: vec4f,
    // How much the tint follows the backdrop, and how far shapes flow into each other.
    tint_follow: f32,
    fuse: f32,
    first_outline: u32,
    last_outline: u32,
    first_mask: u32,
    last_mask: u32,
    // Strength and width of the threads.
    weave: vec2f,
    // A dark line around finishes for more contrast.
    contrast: f32,
    spare_a: u32,
    spare_b: u32,
    spare_c: u32,
}

@group(0) @binding(3) var<storage, read> glasses: array<Glass>;
@group(0) @binding(4) var<storage, read> outlines: array<Outline>;
@group(1) @binding(0) var backdrop: texture_2d<f32>;

const WHITE = vec3f(1.0);
const LAST_LEVEL = 5.0;

struct Varying {
    @builtin(position) position: vec4f,
    @interpolate(flat) @location(0) index: u32,
}

@vertex
fn glass_vertex(@builtin(vertex_index) i: u32, @builtin(instance_index) index: u32) -> Varying {
    return Varying(to_screen(corner_of(glasses[index].area, i)), index);
}

fn brightness(c: vec3f) -> f32 {
    return dot(c, vec3f(0.299, 0.587, 0.114));
}

fn saturate_by(c: vec3f, amount: f32) -> vec3f {
    return max(mix(vec3f(brightness(c)), c, amount), vec3f(0.0));
}

fn bell(x: f32) -> f32 {
    return exp(-x * x);
}

// ---- The backdrop ----

fn level_of(radius: f32) -> f32 {
    return clamp(log2(1.0 + 0.75 * radius), 0.0, LAST_LEVEL);
}

// Backdrops that nobody looks at sharply begin with half the size.
fn missing_levels() -> f32 {
    return LAST_LEVEL + 1.0 - f32(textureNumLevels(backdrop));
}

fn sample_at(uv: vec2f, level: f32) -> vec3f {
    return textureSampleLevel(backdrop, smooth_sampler, uv, level - missing_levels()).rgb;
}

// Smooth enlargement of a small level with a cubic B-spline. Pairs of its sixteen weights are
// merged into one sample between two pixels.
fn sample_smooth(uv: vec2f, level: f32) -> vec3f {
    let size = vec2f(textureDimensions(backdrop, u32(max(level - missing_levels(), 0.0))));
    let at = uv * size - 0.5;
    let f = fract(at);
    let base = floor(at) + 0.5;
    let g = 1.0 - f;
    let w0 = g * g * g / 6.0;
    let w1 = (4.0 - 6.0 * f * f + 3.0 * f * f * f) / 6.0;
    let w3 = f * f * f / 6.0;
    let low = w0 + w1;
    let high = 1.0 - low;
    let a = (base - 1.0 + w1 / low) / size;
    let b = (base + 1.0 + w3 / high) / size;
    let top = sample_at(a, level) * low.x + sample_at(vec2f(b.x, a.y), level) * high.x;
    let bottom = sample_at(vec2f(a.x, b.y), level) * low.x + sample_at(b, level) * high.x;
    return top * low.y + bottom * high.y;
}

fn visible(p: vec2f) -> vec2f {
    return clamp(p, vec2f(0.5), frame.window - 0.5) / frame.scene;
}

// The backdrop at a pixel with any blur between sharp and very soft.
fn look(p: vec2f, radius: f32) -> vec3f {
    let uv = visible(p);
    if radius < 0.35 {
        return sample_at(uv, 0.0);
    }
    let level = level_of(radius);
    if frame.thrift > 1u {
        return sample_at(uv, level);
    }
    let low = floor(level);
    let part = level - low;
    if part < 0.02 {
        return sample_smooth(uv, low);
    }
    let soft = sample_smooth(uv, min(low + 1.0, LAST_LEVEL));
    if low == 0.0 {
        return mix(sample_at(uv, 0.0), soft, part);
    }
    return mix(sample_smooth(uv, low), soft, part);
}

// A cheap look at what is roughly there.
fn glance(p: vec2f, radius: f32) -> vec3f {
    let level = round(level_of(radius));
    if frame.thrift > 1u {
        return sample_at(visible(p), level);
    }
    return sample_smooth(visible(p), level);
}

// ---- The shape ----

struct Body {
    distance: f32,
    normal: vec2f,
    // Half of the thinner side.
    thickness: f32,
    // Multiplied with its alpha, so colorless shapes do not darken their neighbors.
    tint: vec4f,
}

fn body_of(o: Outline, p: vec2f) -> Body {
    let e = edge_of(o, upright(o, p));
    let normal = turned_back(e.normal, vec2f(o.turn.x, -o.turn.y));
    let tint = vec4f(o.extra.rgb * o.extra.a, o.extra.a);
    return Body(e.distance, normal, min(o.half_size.x, o.half_size.y), tint);
}

// Shapes that come close flow into each other.
fn body_at(g: Glass, p: vec2f) -> Body {
    var a = body_of(outlines[g.first_outline], p);
    let fuse = max(g.fuse, 0.001);
    for (var i = g.first_outline + 1u; i < g.last_outline; i++) {
        let b = body_of(outlines[i], p);
        let t = clamp(0.5 + 0.5 * (b.distance - a.distance) / fuse, 0.0, 1.0);
        a.distance = mix(b.distance, a.distance, t) - fuse * t * (1.0 - t);
        a.normal = mix(b.normal, a.normal, t);
        a.thickness = mix(b.thickness, a.thickness, t);
        a.tint = mix(b.tint, a.tint, t);
    }
    let long = length(a.normal);
    a.normal = select(vec2f(0.0, -1.0), a.normal / long, long > 1e-5);
    return a;
}

// ---- The lens ----

// Slope of an edge that is rounded like a quarter circle: 1 at the outline, 0 inside.
fn slope(t: f32) -> f32 {
    let u = 1.0 - clamp(t, 0.0, 1.0);
    return 1.0 - sqrt(max(1.0 - u * u, 0.0));
}

// How far the view moves along the normal at a depth. `hue` widens the bend for some colors.
fn shift(g: Glass, depth: f32, sideways: f32, hue: f32) -> f32 {
    let only_sides = g.pinch.z;
    let wide = clamp(1.0 + 1.5 * hue, 0.4, 3.0);
    let inward = mix(1.0, sideways, only_sides) * slope(depth / max(g.bend.y * wide, 0.5));
    var d = g.bend.z * slope(depth / max(g.bend.w, 0.5)) - g.bend.x * inward;
    if g.pinch.x > 0.0 {
        let wave = sin(3.14159265 * clamp(depth / max(g.pinch.y, 1.0), 0.0, 1.0));
        d += g.pinch.x * (1.0 + 0.3 * hue) * mix(1.0, 1.0 - sideways, only_sides) * wave * wave;
    }
    return d;
}

fn refracted(g: Glass, p: vec2f, body: Body, depth: f32, far: f32) -> vec3f {
    let n = body.normal;
    let sideways = n.x * n.x * n.x * n.x;
    let origin = g.middle + (p - g.middle) / max(g.view.z, 0.05);
    let here = shift(g, depth, sideways, 0.0);
    // Pixels of the backdrop per pixel of the window, along the normal.
    let before = shift(g, max(depth - 0.5, 0.0), sideways, 0.0);
    let squeeze = abs(1.0 - shift(g, depth + 0.5, sideways, 0.0) + before);
    // Glass is clearer at its edge.
    var blur = g.view.y * mix(0.45, 1.0, smoothstep(0.0, max(g.bend.y, 1.0), depth));

    let in_corners = g.view.x;
    let even = g.pinch.w * (1.0 - in_corners) * mix(1.0, -0.55, smoothstep(0.0, 0.5, far));
    let corner = 2.0 * g.pinch.w * n.x * n.y * in_corners;
    let reaches = select(0.0, 1.0, depth <= max(g.pinch.y, g.bend.y));
    let spread = abs(here * even) + 4.0 * abs(corner) * reaches;
    let splits = spread > 0.35 && frame.thrift < 2u;

    if frame.thrift < 2u && blur < 3.0 && (spread > 0.35 || squeeze > 1.3) {
        // Many samples, from red to blue. They are also spread over the depth of the pixel,
        // in another order, which smooths the squeezed rim.
        let count = select(8u, 16u, abs(corner) > 0.1);
        let soft = max(select(0.0, blur, blur >= 1.2), min(0.09 * squeeze, 2.0));
        var sum = vec3f(0.0);
        var weights = vec3f(0.0);
        for (var i = 0u; i < count; i++) {
            let t = (f32(i) + 0.5) / f32(count);
            let hue = 1.0 - 2.0 * t;
            let jitter = (f32((5u * i + 2u) % count) + 0.5) / f32(count) - 0.5;
            let d = shift(g, max(depth + jitter, 0.0), sideways, corner * hue);
            let w = max(1.0 - 1.9 * abs(t - vec3f(0.0, 0.5, 1.0)), vec3f(0.0));
            sum += w * look(origin + n * (d * (1.0 + even * hue) - jitter), soft);
            weights += w;
        }
        return sum / weights;
    }
    blur = max(blur, min(0.4 * (squeeze - 1.0), 6.0));
    let green = look(origin + n * here, blur);
    if splits {
        let red = look(origin + n * here * (1.0 + even), blur).r;
        let blue = look(origin + n * here * (1.0 - even), blur).b;
        return vec3f(red, green.g, blue);
    }
    return green;
}

// ---- The light ----

fn lit(g: Glass, p: vec2f, body: Body) -> vec3f {
    let scale = frame.scale;
    let presence = g.view.w;
    let dark = g.tone.x;
    let depth = max(-body.distance, 0.0);
    let n = body.normal;
    let facing = dot(n, g.toward_light);
    let near = max(facing, 0.0);
    let far = max(-facing, 0.0);

    var c = refracted(g, p, body, depth, far);

    // Light of the surroundings falls onto the edge.
    if g.light.x > 0.0 && frame.thrift < 2u {
        let reach = 0.8 * g.bend.y;
        let amount = g.light.x * (1.0 - 0.5 * dark) * exp(-depth / max(reach, 1.0));
        if amount > 0.008 {
            let outside = glance(p + n * (reach + 6.0 * scale), 14.0 * scale);
            c = mix(c, saturate_by(outside, 1.5), amount);
        }
    }

    // The backdrop is squeezed into a range that leaves contrast for labels.
    c = saturate_by(c, mix(1.0, g.tone.w, presence));
    let behind = brightness(c);
    let floor_value = presence * g.tone.y;
    c = floor_value + c * (mix(1.0, g.tone.z, presence) - floor_value);

    // Colored glass keeps a hint of the brightness behind it.
    if body.tint.a > 0.0 {
        let tint = body.tint.rgb / body.tint.a;
        let toned = tint * (0.86 + 0.26 * behind) + 0.05 * behind;
        c = mix(c, mix(tint, toned, g.tint_follow), body.tint.a * presence);
    }

    // The side towards the light is shaded, the other one glows.
    let deep = max(min(0.95 * body.thickness, 34.0 * scale), 1.0);
    let edge = 1.0 - smoothstep(0.0, deep, depth);
    c *= 1.0 - g.light.z * edge * edge * near * presence;
    c = mix(c, WHITE, g.light.y * edge * edge * far * presence);

    // A hairline that shows the color of the whole body.
    let line = bell(max(depth - 0.18 * scale, 0.0) / max(0.40 * scale, 0.7));
    if line > 0.01 && g.rim.w > 0.0 {
        let inner = mix(p - n * body.thickness, g.middle, 0.8);
        let all = saturate_by(glance(inner, max(0.85 * body.thickness, 6.0 * scale)), 10.0);
        let amount = g.rim.w * line * presence * (1.0 - 0.92 * smoothstep(0.1, 0.8, far));
        c = mix(c, 0.5 * all, amount);
    }

    // The surface turns away at its end.
    let band_width = max(min(0.55 * g.bend.y, 0.5 * body.thickness), 2.0 * scale);
    let band = 1.0 - smoothstep(0.0, band_width, depth);
    let has_rim = select(0.0, 1.0, g.rim.x > 0.0);
    c = mix(c, vec3f(dark), has_rim * band * band * 0.05 * (1.0 - dark) * presence);

    // The bright edge.
    let w = max(g.rim.y, 0.9);
    let fine = bell((-body.distance - 0.55 * w) / (0.68 * w));
    let fade = exp(-depth / (3.2 * w));
    let profile = 0.55 * fine + 0.45 * fade * (1.0 - 0.5 * dark);
    let sides = (1.0 - 0.9 * g.rim.w) * pow(near, 1.6) + pow(far, 1.2);
    let shown = g.rim.z + (1.0 - g.rim.z) * min(sides, 1.0);
    let halo = exp(-depth / max(2.0 * scale, 0.8)) * min(2.4 * g.light.y, 0.6)
        * smoothstep(0.0, 0.5, far);
    let rim_color = mix(WHITE, min(1.5 * saturate_by(c, 1.4) + 0.15, WHITE), 0.25);
    c = mix(c, rim_color, clamp(g.rim.x * (shown * profile + sides * halo), 0.0, 1.0) * presence);

    return touched(g, p, c, profile);
}

// What shows through a finish that covers most of the glass. Nobody would see a lens there.
fn milky(g: Glass, p: vec2f, body: Body) -> vec3f {
    let presence = g.view.w;
    let c = saturate_by(glance(p, max(g.view.y, 4.0 * frame.scale)), mix(1.0, g.tone.w, presence));
    let low = presence * g.tone.y;
    let toned = low + c * (mix(1.0, g.tone.z, presence) - low);
    let tint = body.tint.rgb / max(body.tint.a, 0.001);
    return mix(toned, tint, body.tint.a * presence);
}

// Feedback for a press: all of the body, and a spot under the pointer.
fn touched(g: Glass, p: vec2f, color: vec3f, profile: f32) -> vec3f {
    let presence = g.view.w;
    var c = mix(color, WHITE, g.light.w * presence);
    if g.glow.z > 0.001 {
        let u = (p - g.glow.xy) / max(g.glow.w, 1.0);
        let spot = g.glow.z * exp(-1.6 * dot(u, u));
        let amount = spot * mix(0.42, 0.30, g.tone.x) + 0.6 * spot * profile;
        c = mix(c, WHITE, clamp(amount, 0.0, 1.0) * presence);
    }
    return clamp(c, vec3f(0.0), WHITE);
}

// The shadow carries some color of the light that passed through. Premultiplied.
fn shadow_at(g: Glass, p: vec2f, body: Body) -> vec4f {
    if g.shadow.x <= 0.001 {
        return vec4f(0.0);
    }
    let scale = frame.scale;
    let moved = body_at(g, p - vec2f(0.0, g.shadow.z)).distance;
    let soft = 1.0 / (1.0 + exp(moved / max(0.38 * g.shadow.y, 0.1)));
    let outside = max(body.distance, 0.0);
    let contact = exp(-outside / (1.2 * scale)) * min(g.rim.w, 0.3) * 0.30;
    let alpha = clamp(g.shadow.x * soft + contact * g.view.w, 0.0, 1.0);
    var color = vec3f(0.0);
    if g.shadow.w > 0.0 && alpha > 0.004 && frame.thrift < 2u {
        let inner = p - body.normal * (outside + 0.95 * body.thickness);
        let seen = glance(mix(inner, g.middle, 0.55), max(1.6 * body.thickness, 10.0 * scale));
        let c = saturate_by(seen, 2.4);
        color = min(1.05 * c * c, WHITE) * g.shadow.w;
    }
    return vec4f(color * alpha, alpha);
}

// How opaque glass is in a window that shows what lies below it. Squeezing the backdrop into a
// range is the same as laying a veil over it, which then also lies over what is below.
fn density(g: Glass, p: vec2f, body: Body, color: vec3f) -> f32 {
    if frame.see_through == 0u {
        return 1.0;
    }
    let level = level_of(g.view.y) - missing_levels();
    let behind = textureSampleLevel(backdrop, smooth_sampler, visible(p), level).a;
    let presence = g.view.w;
    let range = mix(1.0, g.tone.z, presence) - presence * g.tone.y;
    let passes = range * (1.0 - body.tint.a * presence) * (1.0 - g.finish.a);
    let bright = max(color.r, max(color.g, color.b));
    return clamp(max(1.0 - passes * (1.0 - behind), bright), 0.0, 1.0);
}

// Glass, its shadow and its masks, once the color of the body is known.
fn composed(g: Glass, p: vec2f, body: Body, inside: f32, color: vec3f) -> vec4f {
    var out = vec4f(0.0);
    if inside < 1.0 {
        out = shadow_at(g, p, body);
    }
    if inside > 0.0 {
        let alpha = inside * smoothstep(0.0, 0.25, g.view.w);
        let cover = density(g, p, body, color) * alpha;
        out = vec4f(color * alpha, cover) + out * (1.0 - cover);
    }
    return out * masked(g.first_mask, g.last_mask, p);
}

@fragment
fn glass_fragment(in: Varying) -> @location(0) vec4f {
    let g = glasses[in.index];
    let p = in.position.xy;
    if clipped(g.clip, p) {
        return vec4f(0.0);
    }
    let body = body_at(g, p);
    let inside = coverage(body.distance);
    var color = vec3f(0.0);
    if inside > 0.0 {
        color = lit(g, p, body);
    }
    return composed(g, p, body, inside, color);
}

// Glass that a finish covers in part. It has its own shader, so plain glass stays quick.
@fragment
fn coated_fragment(in: Varying) -> @location(0) vec4f {
    let g = glasses[in.index];
    let p = in.position.xy;
    if clipped(g.clip, p) {
        return vec4f(0.0);
    }
    let body = body_at(g, p);
    let inside = coverage(body.distance);
    var color = vec3f(0.0);
    if inside > 0.0 {
        if g.finish.a < 0.5 {
            color = lit(g, p, body);
        } else {
            color = milky(g, p, body);
        }
        color = mix(color, finished(g, p, body), g.finish.a);
    }
    return composed(g, p, body, inside, color);
}
