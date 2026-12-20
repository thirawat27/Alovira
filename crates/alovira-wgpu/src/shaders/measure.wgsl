// Finds how bright and how busy the backdrop of a piece of glass is.

struct Job {
    // Left, top, right, bottom in pixels.
    area: vec4f,
    // Size of the scene and of the window.
    scene: vec2f,
    window: vec2f,
    level: f32,
    slot: u32,
    spare: vec2u,
}

@group(0) @binding(0) var backdrop: texture_2d<f32>;
@group(0) @binding(1) var smooth_sampler: sampler;
@group(0) @binding(2) var<storage, read> jobs: array<Job>;
@group(0) @binding(3) var<storage, read_write> results: array<vec2f>;

const SIDE = 8u;

@compute @workgroup_size(1)
fn measure(@builtin(workgroup_id) id: vec3u) {
    let job = jobs[id.x];
    // The backdrop may begin with half the size, see `glass.wgsl`.
    let level = job.level - (6.0 - f32(textureNumLevels(backdrop)));
    var sum = 0.0;
    var squares = 0.0;
    for (var i = 0u; i < SIDE * SIDE; i++) {
        let cell = (vec2f(f32(i % SIDE), f32(i / SIDE)) + 0.5) / f32(SIDE);
        let p = clamp(mix(job.area.xy, job.area.zw, cell), vec2f(0.5), job.window - 0.5);
        let c = textureSampleLevel(backdrop, smooth_sampler, p / job.scene, level);
        // Nobody knows what lies below a window, so it counts as neither light nor dark.
        let light = dot(c.rgb, vec3f(0.299, 0.587, 0.114)) + 0.5 * (1.0 - c.a);
        sum += light;
        squares += light * light;
    }
    let count = f32(SIDE * SIDE);
    let mean = sum / count;
    results[job.slot] = vec2f(mean, sqrt(max(squares / count - mean * mean, 0.0)));
}
