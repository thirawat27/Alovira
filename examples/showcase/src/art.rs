//! Pictures that are computed, so the showcase needs no files.

use std::f32::consts::{PI, TAU};

use alovira::prelude::*;

/// Names of the wallpapers, and whether they are dark.
pub const WALLPAPERS: [(&str, bool); 6] = [
    ("Aloe", false),
    ("Lagoon", false),
    ("Cut Paper", false),
    ("City Lights", true),
    ("Woven", true),
    ("Linen", false),
];

/// Size of a wallpaper in pixels.
pub const SIZE: (u32, u32) = (1800, 1200);

/// Width and height of a cover in pixels.
pub const COVER: u32 = 480;

/// How many covers there are.
pub const COVERS: usize = 10;

fn step(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A number from 0 to 1 that looks random.
fn noise(n: f32, k: f32) -> f32 {
    ((n * 127.1 + k * 311.7).sin() * 43_758.547).fract().abs()
}

fn bytes(c: Color) -> [u8; 4] {
    let v = |x: f32| (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    [v(c.r), v(c.g), v(c.b), 255]
}

/// Blends evenly through colors, from 0 to 1.
fn blend(colors: &[Color], t: f32) -> Color {
    let t = t.clamp(0.0, 1.0) * (colors.len() - 1) as f32;
    let i = (t as usize).min(colors.len() - 2);
    colors[i].lerp(colors[i + 1], t - i as f32)
}

/// Computes a picture on all processor cores. `f` gets coordinates divided by the height.
fn picture(width: u32, height: u32, f: impl Fn(f32, f32) -> Color + Sync) -> Vec<u8> {
    let mut out = vec![0; (width * height * 4) as usize];
    let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
    let rows = (height as usize).div_ceil(cores);
    std::thread::scope(|s| {
        for (band, part) in out.chunks_mut(rows * width as usize * 4).enumerate() {
            let f = &f;
            s.spawn(move || {
                for (i, pixel) in part.chunks_mut(4).enumerate() {
                    let (x, y) = (i % width as usize, i / width as usize + band * rows);
                    let k = height as f32;
                    pixel.copy_from_slice(&bytes(f(x as f32 / k, y as f32 / k)));
                }
            });
        }
    });
    out
}

/// Computes a wallpaper.
pub fn wallpaper(index: usize) -> Vec<u8> {
    let paint: fn(f32, f32) -> Color = match index {
        0 => aloe,
        1 => lagoon,
        2 => cut_paper,
        3 => city_lights,
        4 => woven,
        _ => |_, _| Color::hex(0xDFE5DD),
    };
    picture(SIZE.0, SIZE.1, paint)
}

/// Leaves that spread from below the window.
fn aloe(x: f32, y: f32) -> Color {
    let back = [0xF7F4E3, 0xDDF0DC, 0xB4E0CB].map(Color::hex);
    let mut c = blend(&back, 0.25 * x + 0.65 * y);
    // From the outer leaves to the one in the middle, which covers the others.
    for i in (0..11).rev() {
        let n = i as f32;
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let turn = side * (n + 1.0) * 0.5 * 0.27;
        let (sin, cos) = turn.sin_cos();
        let (dx, dy) = (x - 0.78, 1.16 - y);
        // Along the leaf and across it. It bends outwards a little.
        let along = dx * sin + dy * cos;
        let across = dx * cos - dy * sin - side * 0.10 * along * along;
        let t = along / (1.22 - 0.045 * n);
        if !(0.0..1.0).contains(&t) {
            continue;
        }
        let half = 0.125 * (1.0 - t).powf(0.8) * (0.72 + 0.9 * t * (1.0 - t));
        let d = across / half;
        if across > 0.0 {
            c = c.lerp(Color::hex(0x0A4A3C), 0.28 * (1.0 - t) * step(half + 0.05, half, across));
        }
        if d.abs() > 1.03 {
            continue;
        }
        let tones = [0x0B6B55, 0x1E9C76, 0x8FE0AE].map(Color::hex);
        let leaf = blend(&tones, 0.12 + 0.8 * t + 0.10 * noise(n, 3.0));
        let leaf = leaf.lerp(Color::hex(0x074237), 0.35 * step(-0.1, 1.0, d));
        let leaf = leaf.lerp(Color::WHITE, 0.30 * (-((d + 0.55) / 0.16).powi(2)).exp());
        let leaf = leaf.lerp(Color::hex(0xE9FFE9), 0.65 * step(0.93, 0.99, d.abs()));
        c = c.lerp(leaf, step(1.03, 0.99, d.abs()));
    }
    c
}

/// Sunlight on the ground of shallow water.
fn lagoon(x: f32, y: f32) -> Color {
    let water = [0xBDF0E1, 0x5FD3CF, 0x2BA7C4, 0x1C7FA8].map(Color::hex);
    let depth = 0.5 * (x * 0.66) + 0.5 * y + 0.07 * (x * 3.0 + y * 2.0).sin();
    let mut c = blend(&water, depth);
    let (mut u, mut v, mut light) = (x * 7.0, y * 7.0, 0.0);
    for i in 1..=4 {
        let n = i as f32;
        let (a, b) = (u + (v * 0.9 + n * 1.7).sin(), v + (u * 1.1 - n * 1.3).cos());
        light += 1.0 / (0.35 + 9.0 * ((a + b * 0.6).sin() * 0.5 + (b - a * 0.5).cos() * 0.5).abs());
        (u, v) = (a * 1.18, b * 1.18);
    }
    let light = (light / 4.0 - 0.35).clamp(0.0, 1.0);
    c = c.lerp(Color::hex(0xF4FFF2), 0.55 * light * (1.0 - 0.5 * depth));
    c
}

/// Sheets of paper with holes, stacked on each other.
fn cut_paper(x: f32, y: f32) -> Color {
    let height = |x: f32, y: f32| {
        0.5 + 0.22 * (x * 3.1 + 1.0).sin() * (y * 3.7).cos()
            + 0.16 * (x * 5.3 - y * 4.1 + 2.0).sin()
            + 0.10 * (y * 7.9 + x * 2.2).cos()
    };
    let paper = [0xF6E7CF, 0xF0C9A0, 0xE79F78, 0xCE6F5A, 0x9A4A55, 0x5F3350].map(Color::hex);
    let n = paper.len() as f32;
    let level = |h: f32| (h * n).clamp(0.0, n - 0.01).floor();
    let here = level(height(x, y));
    let mut c = paper[here as usize];
    // The sheet above, towards the light, throws a soft shadow.
    for i in 1..=8 {
        let d = 0.0035 * i as f32;
        if level(height(x - d, y - d)) < here {
            c = c.lerp(Color::hex(0x3A1630), 0.34 * (1.0 - i as f32 / 9.0));
            break;
        }
    }
    let fiber = noise((x * 900.0).floor(), (y * 900.0).floor()) - 0.5;
    c.lerp(if fiber > 0.0 { Color::WHITE } else { Color::BLACK }, 0.05 * fiber.abs())
}

/// Lamps far out of focus.
fn city_lights(x: f32, y: f32) -> Color {
    let sky = [0x0B1020, 0x151A33, 0x0D2230].map(Color::hex);
    let mut c = blend(&sky, y);
    let lamps = [0xFFB45C, 0xFF7A59, 0x4FE0B0, 0x6EA8FF, 0xFFE3A3].map(Color::hex);
    for i in 0..54 {
        let n = i as f32 + 1.0;
        let center = vec2(noise(n, 1.0) * 1.6 - 0.05, 0.30 + 0.72 * noise(n, 2.0).sqrt());
        let radius = 0.025 + 0.085 * noise(n, 3.0).powi(2);
        let d = center.distance(vec2(x, y)) / radius;
        if d > 1.1 {
            continue;
        }
        let lamp = lamps[(noise(n, 4.0) * 4.99) as usize];
        let body = 0.16 + 0.30 * noise(n, 5.0) + 0.16 * step(0.72, 0.97, d);
        let k = body * step(1.04, 0.97, d);
        let add = |a: f32, b: f32| a + b * k * (1.0 - a * 0.6);
        c = Color::rgb(add(c.r, lamp.r), add(c.g, lamp.g), add(c.b, lamp.b));
    }
    c
}

/// A dark basket with a few green strands.
fn woven(x: f32, y: f32) -> Color {
    let (u, v) = ((x + y) * 13.0, (x - y) * 13.0 + 40.0);
    let (i, j) = (u.floor(), v.floor());
    let (fu, fv) = (u - i, v - j);
    let over = (i + j).rem_euclid(2.0) < 1.0;
    let (across, along, strand) = if over { (fu, fv, i) } else { (fv, fu, j + 500.0) };
    let tones = [0x26302F, 0x2F3B39, 0x1F2827].map(Color::hex);
    let base = if noise(strand, 6.0) > 0.86 {
        Color::hex(0x14906A)
    } else {
        tones[(noise(strand, 2.0) * 2.99) as usize]
    };
    let round = (across * PI).sin().max(0.0);
    let arch = (along * PI).sin().max(0.0);
    let c = base.lerp(Color::BLACK, 0.72 * (1.0 - round).powi(2) + 0.45 * (1.0 - arch).powi(3));
    c.lerp(Color::WHITE, 0.13 * round.powi(4) * arch)
}

/// Computes one of the covers.
pub fn cover(index: usize) -> Vec<u8> {
    const PALETTES: [[u32; 4]; 5] = [
        [0xF3EAD7, 0x0F6B55, 0xE2703A, 0x1D2B2A],
        [0x16324F, 0xF2C14E, 0xE9F1F7, 0x3FA7A0],
        [0xE85D4A, 0xFBE3C0, 0x3B1C32, 0xF7A072],
        [0xD8EBDD, 0x2E8F6E, 0xF6C453, 0x244B5A],
        [0x2B2140, 0xB08CF0, 0xFF8FA3, 0xF8EFDF],
    ];
    let p = PALETTES[(index * 3 + index / 5) % PALETTES.len()].map(Color::hex);
    let seed = index as f32;
    let soft = 2.0 / COVER as f32;
    picture(COVER, COVER, move |x, y| match index % 5 {
        // Quarter circles on tiles.
        0 => {
            let (i, j) = ((x * 4.0).floor(), (y * 4.0).floor());
            let n = i + 4.0 * j + 31.0 * seed;
            let mut q = vec2(x * 4.0 - i, y * 4.0 - j);
            if noise(n, 1.0) > 0.5 {
                q.x = 1.0 - q.x;
            }
            if noise(n, 2.0) > 0.5 {
                q.y = 1.0 - q.y;
            }
            let tone = p[1 + (noise(n, 3.0) * 2.99) as usize];
            p[0].lerp(tone, step(1.0, 1.0 - 4.0 * soft, q.length()))
        }
        // A rosette of pointed leaves.
        1 => {
            let d = vec2(x - 0.5, y - 0.5);
            let (r, a) = (d.length(), d.y.atan2(d.x));
            let mut c = p[0];
            for ring in 0..3 {
                let n = ring as f32;
                let reach = 0.44 - 0.13 * n;
                let turn = (a / TAU * 8.0 + 0.5 * n + 0.25 * seed).rem_euclid(1.0) - 0.5;
                let t = r / reach;
                let half = 0.46 * (1.0 - t).max(0.0).powf(0.6);
                let tone = p[1 + ring].lerp(p[0], if turn > 0.0 { 0.0 } else { 0.22 });
                c = c.lerp(tone, step(half, half - 0.03, turn.abs()) * step(1.0, 0.985, t));
            }
            c
        }
        // Houses at a canal.
        2 => {
            let column = (x * 7.0).floor();
            let roof = 0.28 + 0.34 * noise(column, seed + 2.0);
            let mirrored = if y > 0.70 { 1.40 - y } else { y };
            let house = mirrored > roof;
            let (fx, fy) = ((x * 7.0).fract(), (mirrored * 16.0).fract());
            let lit = noise(column + 9.0 * (mirrored * 16.0).floor(), seed) > 0.45;
            let window = (0.3..0.7).contains(&fx) && (0.3..0.75).contains(&fy) && lit;
            let wall = p[if (column as usize).is_multiple_of(2) { 2 } else { 3 }];
            let c = if house && window && y < 0.69 {
                p[1]
            } else if house {
                wall
            } else {
                p[0]
            };
            if y > 0.70 { c.lerp(p[0], 0.55) } else { c }
        }
        // The moon on nine evenings.
        3 => {
            let (i, j) = ((x * 3.0).floor(), (y * 3.0).floor());
            let q = vec2(x * 3.0 - i - 0.5, y * 3.0 - j - 0.5);
            let phase = (i + 3.0 * j) / 8.0 * 1.5 - 0.75;
            let moon = step(0.33, 0.33 - 3.0 * soft, q.length());
            let shade = step(0.33, 0.33 - 3.0 * soft, (q - vec2(phase, 0.0)).length());
            p[0].lerp(p[3].lerp(p[1], 1.0 - shade), moon)
        }
        // Rain on umbrellas.
        _ => {
            let mut c = p[0];
            let (u, v) =
                (x * 22.0 + y * 5.0, y * 9.0 + noise((x * 22.0 + y * 5.0).floor(), seed) * 5.0);
            if u.fract() < 0.16 && v.fract() < 0.55 {
                c = c.lerp(p[3], 0.55);
            }
            for i in 0..3 {
                let n = i as f32;
                let center = vec2(0.24 + 0.27 * n, 0.80 - 0.13 * ((i * 2 + 1) % 3) as f32);
                let d = vec2(x, y) - center;
                let under = (d.x * 12.5).sin().abs() * 0.022;
                if d.y < -under && d.length() < 0.2 {
                    c = p[1 + i].lerp(Color::WHITE, 0.16 * step(0.0, -0.1, d.x));
                } else if d.x.abs() < 0.006 && (0.0..0.16).contains(&(d.y + under)) {
                    c = p[2];
                }
            }
            c
        }
    })
}
