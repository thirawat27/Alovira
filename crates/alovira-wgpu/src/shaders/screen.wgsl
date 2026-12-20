// Draws that cover a whole target: the blur levels of a backdrop, and the copy to the window.

@group(1) @binding(0) var source: texture_2d<f32>;

@vertex
fn screen_vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}

// Halves the size. Every sample lies between four pixels, so five of them see sixteen: the
// inner four count 5/32 each, the others 1/32.
@fragment
fn halve_fragment(@builtin(position) position: vec4f) -> @location(0) vec4f {
    let dot_size = 1.0 / vec2f(textureDimensions(source));
    let at = position.xy * 2.0 * dot_size;
    var sum = 4.0 * textureSampleLevel(source, smooth_sampler, at, 0.0);
    sum += textureSampleLevel(source, smooth_sampler, at + dot_size * vec2f(-1.0, -1.0), 0.0);
    sum += textureSampleLevel(source, smooth_sampler, at + dot_size * vec2f(1.0, -1.0), 0.0);
    sum += textureSampleLevel(source, smooth_sampler, at + dot_size * vec2f(-1.0, 1.0), 0.0);
    sum += textureSampleLevel(source, smooth_sampler, at + dot_size * vec2f(1.0, 1.0), 0.0);
    return sum / 8.0;
}

// Starts a part of the window over.
@fragment
fn wipe_fragment() -> @location(0) vec4f {
    return vec4f(frame.clear.rgb * frame.clear.a, frame.clear.a);
}

// The scene has finer steps than most windows. A little noise hides the difference.
@fragment
fn present_fragment(@builtin(position) position: vec4f) -> @location(0) vec4f {
    let p = position.xy;
    let noise = fract(52.9829189 * fract(dot(p, vec2f(0.06711056, 0.00583715)))) - 0.5;
    let c = textureLoad(source, vec2i(p), 0);
    let opacity = select(1.0, clamp(c.a, 0.0, 1.0), frame.see_through == 1u);
    return vec4f(min(c.rgb + noise / 255.0 * opacity, vec3f(opacity)), opacity);
}
