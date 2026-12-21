// Everything that is not glass: paper, rubber, ceramic, cloth and so on. The pattern is
// computed from the place on the surface, so it moves along with it and needs no images.

// A number from 0 to 1 for a cell of a grid.
fn scatter(cell: vec2f) -> f32 {
    let i = vec2i(cell);
    var h = (bitcast<u32>(i.x) * 0x9E3779B1u) ^ (bitcast<u32>(i.y) * 0x85EBCA77u);
    h = (h ^ (h >> 15u)) * 0xC2B2AE3Du;
    h = (h ^ (h >> 13u)) * 0x27D4EB2Fu;
    return f32((h ^ (h >> 16u)) >> 8u) / 16777216.0;
}

fn noise(p: vec2f) -> f32 {
    let cell = floor(p);
    let f = p - cell;
    let u = f * f * (3.0 - 2.0 * f);
    let top = mix(scatter(cell), scatter(cell + vec2f(1.0, 0.0)), u.x);
    let bottom = mix(scatter(cell + vec2f(0.0, 1.0)), scatter(cell + vec2f(1.0, 1.0)), u.x);
    return mix(top, bottom, u.y);
}

fn finished(g: Glass, p: vec2f, body: Body) -> vec3f {
    let scale = frame.scale;
    let dark = g.tone.x;
    let depth = max(-body.distance, 0.0);
    let facing = dot(body.normal, g.toward_light);
    // Place on the surface in points, and as a part of its size from -1 to 1.
    let way = turned_back(p - g.middle, outlines[g.first_outline].turn);
    let at = way / scale;
    let part = way / max(outlines[g.first_outline].half_size, vec2f(1.0));

    var c = g.finish.rgb;
    if body.tint.a > 0.0 {
        c = mix(c, body.tint.rgb / body.tint.a, body.tint.a);
    }

    // Cloth: threads go over and under each other in turn.
    let weave = g.weave.x;
    if weave > 0.0 {
        let thread = at / g.weave.y;
        let cell = floor(thread);
        let round = sin(3.14159265 * (thread - cell));
        let over = select(round.y, round.x, (i32(cell.x + cell.y) & 1) == 0);
        c *= 1.0 + weave * (over - 0.64);
    }

    // Foil: the color depends on the place and on the light.
    let rainbow = g.sheen.w;
    if rainbow > 0.0 {
        let path = 0.0042 * at.x + 0.0075 * at.y + 0.45 * noise(0.011 * at) + 0.5 * g.toward_light.x;
        let film = 0.5 + 0.5 * cos(6.2831853 * (path + vec3f(0.0, 0.33, 0.67)));
        // Some places show silver, as if the film were thicker there.
        let silver = 0.35 + 0.65 * noise(0.016 * at + 31.0);
        let foil = 0.80 * c + (film - 0.15) * (0.07 + 0.19 * brightness(c));
        c = mix(c, foil, rainbow * silver);
    }

    // A smooth coat mirrors the light of the room on the side it comes from.
    let near = max(facing, 0.0);
    let far = max(-facing, 0.0);
    let gloss = g.sheen.x;
    if gloss > 0.0 {
        let light = turned_back(g.toward_light, outlines[g.first_outline].turn);
        let height = dot(part, light) - 0.16 * part.x * part.x;
        let window = smoothstep(0.06, 0.14, height) * mix(0.35, 1.0, smoothstep(0.1, 1.0, height));
        let glint = bell((depth - 2.2 * scale) / (0.9 * scale)) * near * near;
        c = mix(c, WHITE, gloss * (mix(0.34, 0.13, dark) * window + 0.6 * glint));
    }

    // The raised edge.
    let width = max(min(g.sheen.z, 0.7 * body.thickness), 1.0);
    let edge = g.sheen.y * (1.0 - smoothstep(0.0, width, depth));
    c = mix(c, WHITE, edge * near * mix(0.85, 0.30, dark));
    c *= 1.0 - edge * (0.06 + 0.40 * far);
    // In the dark, shadows cannot tell a button from the surface below it.
    c = mix(c, WHITE, 0.13 * dark * bell(depth / (0.9 * scale)) * (1.0 - 0.5 * far));
    c = mix(c, vec3f(dark), g.contrast * bell(depth / max(0.8 * scale, 0.8)));
    return touched(g, p, max(c, vec3f(0.0)), bell(depth / (2.0 * scale)));
}

// Surfaces that hide what lies behind them need nothing of the lens.
@fragment
fn solid_fragment(in: Varying) -> @location(0) vec4f {
    let g = glasses[in.index];
    let p = in.position.xy;
    if clipped(g.clip, p) {
        return vec4f(0.0);
    }
    let body = body_at(g, p);
    let inside = coverage(body.distance);
    var out = vec4f(0.0);
    if inside < 1.0 {
        out = shadow_at(g, p, body);
    }
    if inside > 0.0 {
        let alpha = inside * g.view.w;
        out = vec4f(finished(g, p, body) * alpha, alpha) + out * (1.0 - alpha);
    }
    return out * masked(g.first_mask, g.last_mask, p);
}
