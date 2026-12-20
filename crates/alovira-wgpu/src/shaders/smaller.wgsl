// Draws an image at half its size, each pixel the mean of up to four.

@group(0) @binding(0) var source: texture_2d<f32>;

@vertex
fn smaller_vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}

@fragment
fn smaller_fragment(@builtin(position) position: vec4f) -> @location(0) vec4f {
    let a = vec2i(position.xy) * 2;
    let b = min(a + 1, vec2i(textureDimensions(source)) - 1);
    return (textureLoad(source, a, 0) + textureLoad(source, b, 0)
        + textureLoad(source, vec2i(a.x, b.y), 0) + textureLoad(source, vec2i(b.x, a.y), 0)) / 4.0;
}
