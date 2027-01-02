//! Draws with a real graphics card. The tests pass without one, and say that they did nothing.

use alovira_core::backdrop::Measurement;
use alovira_core::context::{Command, FrameOutput, Viewport};
use alovira_core::geometry::rounded_distance;
use alovira_core::paint::{DrawList, Limits, Mask, Outline, Painter};
use alovira_core::{
    Color, Context, Corners, Finish, Glass, Icon, Id, Insets, Material, Paint, Rect, TextEngine,
    TextStyle, Vec2, rect, vec2,
};
use alovira_wgpu::{Gpu, Power, Quality, Renderer, Stats, read_pixels, wgpu};

/// A value with some of its fields changed.
fn with<T>(mut value: T, change: impl FnOnce(&mut T)) -> T {
    change(&mut value);
    value
}

struct Bench {
    gpu: Gpu,
    renderer: Renderer,
    ctx: Context,
    target: wgpu::Texture,
    view: Viewport,
    frame: u32,
}

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

impl Bench {
    fn new(width: u32, height: u32, scale: f32) -> Option<Self> {
        let instance = Gpu::instance();
        let Ok(gpu) = pollster::block_on(Gpu::open(&instance, None, Power::Low)) else {
            eprintln!("skipped, there is no graphics card");
            return None;
        };
        Some(Self::on(gpu, width, height, scale))
    }

    /// A second one on the same card. Opening it again can end at another driver, and drivers
    /// round colors differently.
    fn beside(&self) -> Self {
        let size = self.target.size();
        Self::on(self.gpu.clone(), size.width, size.height, self.view.pixels_per_point)
    }

    fn on(gpu: Gpu, width: u32, height: u32, scale: f32) -> Self {
        let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let mut renderer = Renderer::new(&gpu.device, &gpu.queue, FORMAT);
        renderer.quality = Quality::Full;
        let view = Viewport::new(vec2(width as f32, height as f32) / scale, scale);
        let ctx = Context::new(TextEngine::new());
        Self { gpu, renderer, ctx, target, view, frame: 0 }
    }

    fn output(&mut self, f: impl FnMut(&mut Context)) -> FrameOutput {
        self.frame += 1;
        self.ctx.run(self.view, f64::from(self.frame) / 60.0, [], f)
    }

    fn show(&mut self, f: impl FnMut(&mut Context)) -> Stats {
        let out = self.output(f);
        out.commands.iter().for_each(|c| self.renderer.apply(c));
        let view = self.target.create_view(&wgpu::TextureViewDescriptor::default());
        self.renderer.render(&view, self.view, &out, &mut self.ctx.text)
    }

    fn pixels(&self) -> Vec<u8> {
        read_pixels(&self.gpu.device, &self.gpu.queue, &self.target).expect("pixels")
    }

    fn at(&self, pixels: &[u8], x: u32, y: u32) -> [u8; 4] {
        let i = ((y * self.target.width() + x) * 4) as usize;
        [pixels[i], pixels[i + 1], pixels[i + 2], pixels[i + 3]]
    }
}

fn painter(list: &mut DrawList) -> Painter<'_> {
    Painter::new(list, Limits::default())
}

fn near(a: [u8; 4], b: [u8; 3], by: i32) {
    for i in 0..3 {
        assert!((i32::from(a[i]) - i32::from(b[i])).abs() <= by, "{a:?} is not {b:?}");
    }
}

/// Colorful stripes and text, with glass of every kind on top. `t` moves some of it.
fn busy(ctx: &mut Context, t: f32) {
    let size = ctx.screen().size();
    let label = ctx.text.layout("Glass over words, 12 gy", &TextStyle::new(17.0), None);
    let list = ctx.draw_list();
    let mut p = painter(list);
    p.fill(
        Rect::from_min_size(Vec2::ZERO, size),
        0.0,
        Paint::diagonal(Color::hex(0x2B5BFF), Color::hex(0xFF8A5C)),
    );
    for i in 0..12 {
        let c = Color::from_hsv(i as f32 / 12.0, 0.8, 0.9);
        p.fill(rect(i as f32 * 40.0 + 6.0, 60.0, 22.0, 200.0), 8.0, c);
    }
    p.text(vec2(30.0, 100.0 + t), &label, Color::WHITE);
    p.icon(vec2(300.0, 230.0), 30.0, Icon::ALL[3], Color::BLACK);
    let bodies = [
        (rect(20.0, 80.0, 160.0, 44.0), Corners::Capsule, Material::REGULAR),
        (rect(200.0, 80.0, 180.0, 130.0), Corners::Smooth(24.0), Material::THICK),
        (rect(60.0 + t, 150.0, 60.0, 38.0), Corners::Capsule, Material::LENS),
        (rect(220.0, 100.0, 120.0, 40.0), Corners::Capsule, Material::BLOB),
    ];
    for (r, c, m) in bodies {
        p.glass(Glass::new(Outline::new(r, c), m));
    }
    for (i, (_, finish)) in Finish::ALL.into_iter().enumerate() {
        let r = rect(420.0 + 70.0 * i as f32 + t, 120.0, 60.0, 44.0);
        p.glass(Glass::new(Outline::new(r, 12.0), Material::REGULAR.made_of(finish)));
    }
    p.text(vec2(40.0, 90.0), &label, Color::BLACK);
    p.fill(rect(900.0 + t, 700.0, 30.0, 30.0), 6.0, Color::RED);
}

#[test]
fn colors_arrive_unchanged() {
    let Some(mut b) = Bench::new(64, 64, 1.0) else { return };
    b.ctx.clear = Color::hex(0x336699);
    b.show(|ctx| painter(ctx.draw_list()).fill(rect(16.0, 16.0, 32.0, 32.0), 0.0, Color::RED));
    let p = b.pixels();
    near(b.at(&p, 4, 4), [0x33, 0x66, 0x99], 1);
    near(b.at(&p, 30, 30), [0xFF, 0x3B, 0x30], 1);
}

#[test]
fn glass_shows_a_compressed_backdrop() {
    let Some(mut b) = Bench::new(256, 128, 1.0) else { return };
    b.show(|ctx| {
        let mut p = painter(ctx.draw_list());
        p.fill(rect(0.0, 0.0, 256.0, 128.0), 0.0, Color::BLACK);
        let body = Outline::new(rect(28.0, 14.0, 200.0, 100.0), 20.0);
        p.glass(Glass::new(body, Material::REGULAR));
    });
    let p = b.pixels();
    // Black becomes the darkest value that light glass allows, 0.62.
    near(b.at(&p, 128, 64), [158, 158, 158], 4);
    near(b.at(&p, 2, 2), [0, 0, 0], 2);
}

#[test]
fn drawing_parts_gives_the_same_picture_as_drawing_all() {
    let Some(mut parts) = Bench::new(1200, 800, 1.0) else { return };
    let mut whole = parts.beside();
    whole.renderer.full_redraw = true;
    let mut drawn_less = false;
    for t in [0.0, 0.0, 3.0, 3.5, 11.0, 11.0, 40.0, 0.0] {
        let s = parts.show(|ctx| busy(ctx, t));
        whole.show(|ctx| busy(ctx, t));
        drawn_less |= s.redrawn > 0 && s.redrawn < 1200 * 800;
        let (a, b) = (parts.pixels(), whole.pixels());
        let worst = a.iter().zip(&b).map(|(a, b)| a.abs_diff(*b)).max();
        assert_eq!(worst, Some(0), "at {t}");
    }
    assert!(drawn_less, "some frames changed only a part");
}

#[test]
fn blurred_glass_needs_no_sharp_copy_and_looks_the_same_in_parts() {
    let Some(mut parts) = Bench::new(960, 640, 1.5) else { return };
    let mut whole = parts.beside();
    whole.renderer.full_redraw = true;
    let scene = |ctx: &mut Context, t: f32, lens: bool| {
        let mut p = painter(ctx.draw_list());
        for i in 0..16 {
            let c = Color::from_hsv(i as f32 / 16.0, 0.9, 0.9);
            p.fill(rect(i as f32 * 40.0, 0.0, 22.0, 420.0), 0.0, c);
        }
        p.fill(rect(50.0 + t, 70.0, 40.0, 40.0), 8.0, Color::WHITE);
        p.glass(Glass::new(Outline::new(rect(20.0, 60.0, 300.0, 90.0), 24.0), Material::THICK));
        p.glass(Glass::new(Outline::new(rect(380.0, 60.0, 90.0, 44.0), 22.0), Material::REGULAR));
        if lens {
            let r = rect(30.0, 220.0 + t, 70.0, 44.0);
            p.glass(Glass::new(Outline::new(r, Corners::Capsule), Material::LENS));
        }
    };
    let mut copied = [0, 0];
    let steps = [(0.0, false), (2.0, false), (9.0, false), (9.0, true), (30.0, true), (3.0, false)];
    for (t, lens) in steps {
        copied[usize::from(lens)] += parts.show(|ctx| scene(ctx, t, lens)).captured;
        whole.show(|ctx| scene(ctx, t, lens));
        let (a, b) = (parts.pixels(), whole.pixels());
        let worst = a.iter().zip(&b).map(|(a, b)| a.abs_diff(*b)).max();
        assert_eq!(worst, Some(0), "at {t}, with lens: {lens}");
    }
    assert!(copied[0] > 0 && copied[0] * 2 < copied[1], "{copied:?}");
}

#[test]
fn a_frame_that_was_not_drawn_is_made_up_for() {
    let Some(mut b) = Bench::new(480, 320, 1.5) else { return };
    b.show(|ctx| busy(ctx, 0.0));
    let out = b.output(|ctx| busy(ctx, 5.0));
    assert!(b.renderer.prepare(b.view, &out, &mut b.ctx.text));
    // The window could not take it. The next frame has no changes of its own.
    let out = b.output(|ctx| busy(ctx, 5.0));
    assert!(b.renderer.prepare(b.view, &out, &mut b.ctx.text), "the change is not lost");
    let view = b.target.create_view(&wgpu::TextureViewDescriptor::default());
    assert!(b.renderer.draw(&view).redrawn > 0);
    let out = b.output(|ctx| busy(ctx, 5.0));
    assert!(!b.renderer.prepare(b.view, &out, &mut b.ctx.text));
}

#[test]
fn a_still_frame_costs_nothing() {
    let Some(mut b) = Bench::new(480, 320, 1.5) else { return };
    assert!(b.show(|ctx| busy(ctx, 0.0)).redrawn > 0);
    let s = b.show(|ctx| busy(ctx, 0.0));
    assert_eq!((s.redrawn, s.captured, s.shapes, s.passes), (0, 0, 0, 0));
}

#[test]
fn the_backdrop_is_measured() {
    let Some(mut b) = Bench::new(256, 256, 1.0) else { return };
    let id = Id::new("glass");
    b.show(|ctx| {
        let mut p = painter(ctx.draw_list());
        p.fill(rect(0.0, 0.0, 128.0, 256.0), 0.0, Color::BLACK);
        p.fill(rect(128.0, 0.0, 128.0, 256.0), 0.0, Color::WHITE);
        let mut g = Glass::new(Outline::new(rect(64.0, 64.0, 128.0, 64.0), 8.0), Material::CLEAR);
        g.measure = Some(id);
        p.glass(g);
    });
    b.gpu.device.poll(wgpu::PollType::wait_indefinitely()).expect("poll");
    let mut got = Vec::new();
    b.renderer.take_measurements(|i, m: Measurement| got.push((i, m)));
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].0, id);
    assert!((got[0].1.mean - 0.5).abs() < 0.03 && got[0].1.deviation > 0.4, "{got:?}");
    assert!(!b.renderer.is_measuring());
}

/// Also when there is more of it than in any usual window.
#[test]
fn the_backdrop_of_much_glass_is_measured() {
    const SIDE: u32 = 30;
    let Some(mut b) = Bench::new(300, 300, 1.0) else { return };
    let mut got = std::collections::HashMap::new();
    for _ in 0..4 {
        b.show(|ctx| {
            let mut p = painter(ctx.draw_list());
            p.fill(rect(0.0, 0.0, 300.0, 150.0), 0.0, Color::BLACK);
            p.fill(rect(0.0, 150.0, 300.0, 150.0), 0.0, Color::WHITE);
            for i in 0..SIDE * SIDE {
                let at = vec2((i % SIDE) as f32, (i / SIDE) as f32) * 10.0;
                let place = rect(at.x + 1.0, at.y + 1.0, 8.0, 8.0);
                let mut g = Glass::new(Outline::new(place, 2.0), Material::CLEAR);
                g.measure = Some(Id::new(i));
                p.glass(g);
            }
        });
        b.gpu.device.poll(wgpu::PollType::wait_indefinitely()).expect("poll");
        b.renderer.take_measurements(|i, m: Measurement| _ = got.insert(i, m.mean));
    }
    assert_eq!(got.len() as u32, SIDE * SIDE);
    assert!(got[&Id::new(0_u32)] < 0.1 && got[&Id::new(SIDE * SIDE - 1)] > 0.9);
}

#[test]
fn masks_and_clips_limit_drawing() {
    let Some(mut b) = Bench::new(128, 128, 1.0) else { return };
    b.ctx.clear = Color::WHITE;
    b.show(|ctx| {
        let r = rect(0.0, 0.0, 128.0, 128.0);
        let hole = Outline::new(rect(40.0, 40.0, 48.0, 48.0), 0.0);
        painter(ctx.draw_list())
            .clipped(rect(0.0, 0.0, 128.0, 100.0))
            .outside(hole)
            .masked(
                Mask::inside(Outline::new(r, 0.0))
                    .feather(Insets { left: 40.0, ..Default::default() }),
            )
            .fill(r, 0.0, Color::BLACK);
    });
    let p = b.pixels();
    near(b.at(&p, 64, 64), [255; 3], 1);
    near(b.at(&p, 110, 20), [0; 3], 1);
    near(b.at(&p, 110, 110), [255; 3], 1);
    near(b.at(&p, 20, 20), [128; 3], 12);
}

#[test]
fn images_are_shown_replaced_and_removed() {
    let Some(mut b) = Bench::new(64, 64, 1.0) else { return };
    b.ctx.clear = Color::WHITE;
    let id = b.ctx.add_image(2, 1, vec![255, 0, 0, 255, 0, 255, 0, 255]).expect("image");
    let full = rect(0.0, 0.0, 64.0, 64.0);
    b.show(|ctx| painter(ctx.draw_list()).image(full, 0.0, id));
    let p = b.pixels();
    near(b.at(&p, 8, 30), [255, 0, 0], 1);
    near(b.at(&p, 56, 30), [0, 255, 0], 1);
    b.ctx.remove_image(id);
    b.show(|ctx| painter(ctx.draw_list()).image(full, 0.0, id));
    near(b.at(&b.pixels(), 8, 30), [255; 3], 1);
}

#[test]
fn an_image_gets_new_pixels_and_only_its_place_is_drawn_again() {
    let Some(mut b) = Bench::new(512, 128, 1.0) else { return };
    let red = b.ctx.add_image(4, 4, [255, 0, 0, 255].repeat(16)).expect("image");
    let still = b.ctx.add_image(4, 4, [0, 0, 255, 255].repeat(16)).expect("image");
    let (left, right) = (rect(0.0, 0.0, 64.0, 64.0), rect(400.0, 0.0, 64.0, 64.0));
    let scene = |ctx: &mut Context| {
        let mut p = painter(ctx.draw_list());
        p.image(left, 0.0, red);
        p.image(right, 0.0, still);
    };
    b.show(scene);
    assert!(!b.ctx.update_image(red, 4, 4, vec![0; 63]), "a byte is missing");
    assert!(!b.ctx.update_image(red, 0, 0, vec![]));
    assert!(!b.ctx.update_image(red, u32::MAX, u32::MAX, vec![0; 4]));
    assert_eq!(b.show(scene).redrawn, 0);

    // Of two updates in one frame the last one counts.
    assert!(b.ctx.update_image(red, 4, 4, [9, 9, 9, 255].repeat(16)));
    assert!(b.ctx.update_image(red, 4, 4, [0, 255, 0, 255].repeat(16)));
    let stats = b.show(scene);
    assert!(stats.redrawn > 0 && stats.redrawn <= 128 * 128, "{}", stats.redrawn);
    near(b.at(&b.pixels(), 30, 30), [0, 255, 0], 1);
    near(b.at(&b.pixels(), 430, 30), [0, 0, 255], 1);

    // Another size, and half transparent over the black window.
    b.ctx.clear = Color::BLACK;
    assert!(b.ctx.update_image(red, 1, 7, [255, 255, 255, 128].repeat(7)));
    b.show(scene);
    near(b.at(&b.pixels(), 30, 30), [128; 3], 2);
}

#[test]
fn every_picture_of_a_film_arrives_in_all_sizes() {
    const COLORS: [[u8; 3]; 4] = [[240, 0, 0], [0, 240, 0], [0, 0, 240], [240, 240, 0]];
    let Some(mut b) = Bench::new(256, 128, 1.0) else { return };
    let color = |n: u32| COLORS[n as usize % 4];
    // A row of 67 pixels does not end where the rows of a buffer have to.
    let (width, height) = (67, 35);
    // Every other pixel is bright, so small versions are half as bright.
    let picture = |n: u32| -> Vec<u8> {
        let pixel =
            |i: u32| if (i % width + i / width).is_multiple_of(2) { [0; 3] } else { color(n) };
        (0..width * height).flat_map(|i| [pixel(i), [255; 3]].concat()[..4].to_vec()).collect()
    };
    let id = b.ctx.add_image(width, height, picture(0)).expect("image");
    let scene = |ctx: &mut Context| {
        let mut p = painter(ctx.draw_list());
        p.image(rect(0.0, 0.0, width as f32, height as f32), 0.0, id);
        p.image(rect(128.0, 0.0, 16.75, 8.75), 0.0, id);
    };
    for n in 0..80 {
        // It pauses for long enough to give its memory back.
        if !(8..75).contains(&n) {
            // Of two updates in one frame the last one counts, and so it does when the first one
            // came while the film was out of sight.
            assert!(b.ctx.update_image(id, width, height, picture(n + 1)));
            if n % 3 == 0 {
                b.show(|_| {});
            }
            assert!(b.ctx.update_image(id, width, height, picture(n)));
        }
        b.show(scene);
        if (8..75).contains(&n) {
            continue;
        }
        let (p, full) = (b.pixels(), color(n));
        near(b.at(&p, 2, 1), full, 1);
        near(b.at(&p, 63, 32), full, 1);
        near(b.at(&p, 62, 32), [0; 3], 1);
        near(b.at(&p, 135, 4), full.map(|c| c / 2), 3);
    }
}

#[test]
fn a_texture_of_the_program_around_is_bent_by_glass() {
    let Some(mut b) = Bench::new(256, 128, 1.0) else { return };
    let texture = b.gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: 256, height: 128, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let id = b.ctx.new_image();
    let scene = |ctx: &mut Context| {
        let mut p = painter(ctx.draw_list());
        p.image(rect(0.0, 0.0, 256.0, 128.0), 0.0, id);
        let body = Outline::new(rect(28.0, 14.0, 200.0, 100.0), 20.0);
        p.glass(Glass::new(body, Material::REGULAR));
    };
    b.show(scene);
    let mut seen = Vec::new();
    for color in [[0, 0, 0, 255], [200, 40, 40, 255]] {
        b.gpu.queue.write_texture(
            texture.as_image_copy(),
            &color.repeat(256 * 128),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(256 * 4),
                rows_per_image: None,
            },
            texture.size(),
        );
        b.renderer.set_texture(id, &view);
        b.show(scene);
        let p = b.pixels();
        near(b.at(&p, 3, 3), [color[0], color[1], color[2]], 1);
        seen.push(b.at(&p, 128, 64));
    }
    near(seen[0], [158; 3], 4);
    assert!(seen[1][0] > seen[1][1] + 10, "glass takes the color of the game: {seen:?}");
}

/// Not a test: writes a picture to look at. Run it with `--ignored`.
#[test]
#[ignore = "writes a file"]
fn picture() {
    let Some(mut b) = Bench::new(960, 640, 2.0) else { return };
    b.show(|ctx| busy(ctx, 0.0));
    let path = std::env::var("ALOVIRA_PICTURE").unwrap_or("picture.rgba".into());
    std::fs::write(path, b.pixels()).expect("file");
}

#[test]
fn solid_surfaces_copy_nothing_and_have_their_color() {
    let Some(mut b) = Bench::new(512, 128, 1.0) else { return };
    let mut show = |finish: Finish, tint: Color| {
        let stats = b.show(|ctx| {
            let mut p = painter(ctx.draw_list());
            p.fill(rect(0.0, 0.0, 512.0, 128.0), 0.0, Color::GREEN);
            let body = Outline::new(rect(28.0, 14.0, 400.0, 100.0), 20.0);
            p.glass(Glass::new(body, Material::REGULAR.made_of(finish).tinted(tint)));
        });
        let p = b.pixels();
        (stats, b.at(&p, 128, 64))
    };
    for (name, finish) in Finish::ALL.into_iter().filter(|f| f.1.is_opaque()) {
        let (stats, _) = show(finish, Color::TRANSPARENT);
        assert_eq!((stats.captured, stats.passes, stats.glass), (0, 1, 0), "{name}");
    }
    let gray = Finish::plain(Color::gray(0.5), Color::BLACK);
    near(show(gray, Color::TRANSPARENT).1, [128, 128, 128], 2);
    near(show(gray, Color::RED).1, [0xFF, 0x3B, 0x30], 2);
    let (stats, _) = show(Finish::ACRYLIC, Color::TRANSPARENT);
    assert!(stats.captured > 0 && stats.glass == 1, "acrylic lets light through");
}

#[test]
fn a_see_through_window_shows_what_is_behind_it() {
    let Some(mut b) = Bench::new(256, 64, 1.0) else { return };
    let scene = |ctx: &mut Context| {
        ctx.clear = Color::TRANSPARENT;
        let mut p = painter(ctx.draw_list());
        p.fill(rect(0.0, 0.0, 64.0, 64.0), 0.0, Color::WHITE);
        p.fill(rect(64.0, 0.0, 64.0, 64.0), 0.0, Color::WHITE.alpha(0.5));
        let body = |x| Outline::new(rect(x, 12.0, 40.0, 40.0), 10.0);
        p.glass(Glass::new(body(140.0), Material::REGULAR));
        p.glass(Glass::new(body(204.0), Material::REGULAR.made_of(Finish::CERAMIC)));
    };
    b.show(scene);
    let p = b.pixels();
    assert!(p.chunks(4).all(|c| c[3] == 255), "other windows stay opaque");

    b.renderer = Renderer::see_through(&b.gpu.device, &b.gpu.queue, FORMAT);
    b.renderer.quality = Quality::Full;
    b.show(scene);
    let p = b.pixels();
    assert_eq!(b.at(&p, 32, 32), [255; 4]);
    let half = b.at(&p, 96, 32);
    assert!((120..=136).contains(&half[3]), "{half:?}");
    for (i, c) in p.chunks(4).enumerate() {
        let most = c[..3].iter().max().copied().unwrap_or_default();
        assert!(most <= c[3].saturating_add(1), "{c:?} at {}, {}", i % 256, i / 256);
    }
    let shadow = b.at(&p, 196, 2);
    assert!(shadow[3] < 10, "only a shadow falls there: {shadow:?}");
    let glass = b.at(&p, 160, 32)[3];
    assert!((20..250).contains(&glass), "glass lets the desktop through: {glass}");
    assert_eq!(b.at(&p, 224, 32)[3], 255, "ceramic does not");
}

#[test]
fn letters_stay_when_their_store_grows() {
    let Some(mut b) = Bench::new(1024, 512, 1.0) else { return };
    // Letters on the left, and on the right more and more sizes until they need much room.
    let scene = |sizes: u32| {
        move |ctx: &mut Context| {
            let same = ctx.text.layout("Same words", &TextStyle::new(20.0), None);
            let emoji = ctx.text.layout("\u{1F30A}\u{1F34B}", &TextStyle::new(30.0), None);
            let many: Vec<_> = (0..sizes)
                .map(|i| TextStyle::new(40.0 + i as f32))
                .map(|s| ctx.text.layout("QWMB@\u{1F30A}", &s, None))
                .collect();
            let mut p = painter(ctx.draw_list());
            p.text(vec2(10.0, 20.0), &same, Color::WHITE);
            p.text(vec2(10.0, 80.0), &emoji, Color::WHITE);
            many.iter().for_each(|t| p.text(vec2(300.0, 100.0), t, Color::WHITE));
        }
    };
    let left = |p: Vec<u8>| -> Vec<u8> {
        p.chunks(1024 * 4).flat_map(|row| row[..200 * 4].to_vec()).collect()
    };
    b.show(scene(0));
    let before = left(b.pixels());
    assert!(before.chunks(4).any(|c| c[0] > 200), "there are letters");
    b.show(scene(120));
    assert!(left(b.pixels()) == before, "they were not drawn again");
    b.renderer.full_redraw = true;
    b.show(scene(0));
    assert!(left(b.pixels()) == before, "they are in the same place of the larger store");
}

#[test]
fn scaled_icons_show_nothing_of_what_was_in_their_place() {
    let Some(mut b) = Bench::new(256, 256, 1.0) else { return };
    let mut fresh = b.beside();
    (b.view.pixels_per_point, fresh.view.pixels_per_point) = (1.0, 2.0);
    // Letters that fill their images up to the edge.
    b.show(|ctx| {
        let sizes = (0..40).map(|i| TextStyle::new(20.0 + i as f32));
        let blocks: Vec<_> = sizes.map(|s| ctx.text.layout("\u{2588}", &s, None)).collect();
        let mut p = painter(ctx.draw_list());
        blocks.iter().for_each(|t| p.text(Vec2::ZERO, t, Color::WHITE));
    });
    // On a screen with another scale, all letters are made again, in the same store.
    b.view.pixels_per_point = 2.0;
    let icons = |ctx: &mut Context| {
        let mut p = painter(ctx.draw_list());
        p.fill(rect(0.0, 0.0, 256.0, 256.0), 0.0, Color::BLACK);
        for (i, icon) in Icon::ALL.iter().take(16).enumerate() {
            let at = vec2((i % 4) as f32 * 30.0 + 18.0, (i / 4) as f32 * 30.0 + 18.0);
            p.icon(at, 16.6 + 0.2 * i as f32, *icon, Color::WHITE);
        }
    };
    b.show(icons);
    fresh.show(icons);
    let (used, fresh) = (b.pixels(), fresh.pixels());
    let most = used.iter().zip(&fresh).map(|(a, b)| a.abs_diff(*b)).max();
    assert!(most <= Some(1), "old letters shine through by {most:?}");
}

/// Pixels that nobody draws do not pile up, as when a film plays in a part that is out of sight.
#[test]
fn images_that_are_not_drawn_do_not_fill_the_memory() {
    let Some(mut b) = Bench::new(64, 64, 1.0) else { return };
    let Some(before) = b.gpu.device.generate_allocator_report() else {
        eprintln!("skipped, this driver does not tell how much memory is in use");
        return;
    };
    let id = b.ctx.new_image();
    let pixels = [120, 80, 40, 255].repeat(512 * 512);
    for _ in 0..60 {
        let out = b.output(|_| {});
        b.renderer.apply(&Command::UploadImage {
            id,
            width: 512,
            height: 512,
            rgba: pixels.clone(),
        });
        if b.renderer.prepare(b.view, &out, &mut b.ctx.text) {
            let view = b.target.create_view(&wgpu::TextureViewDescriptor::default());
            b.renderer.draw(&view);
        }
        b.renderer.take_measurements(|_, _| {});
        _ = b.gpu.device.poll(wgpu::PollType::wait_indefinitely());
    }
    let after = b.gpu.device.generate_allocator_report().expect("a report");
    let grown = after.total_allocated_bytes.saturating_sub(before.total_allocated_bytes) >> 20;
    assert!(grown < 16, "{grown} MB are in use after 60 pictures of 1 MB");
}

/// A piece of glass much larger than the part of it that can be seen.
fn strip(ctx: &mut Context, below: Color, measure: Option<Id>) {
    let mut p = painter(ctx.draw_list());
    p.fill(rect(0.0, 0.0, 256.0, 256.0), 0.0, below);
    let mut p = p.clipped(rect(0.0, 120.0, 256.0, 10.0));
    let mut glass =
        Glass::new(Outline::new(rect(28.0, 28.0, 200.0, 200.0), 40.0), Material::REGULAR);
    glass.measure = measure;
    p.glass(glass);
}

#[test]
fn only_the_visible_part_of_glass_is_measured() {
    let Some(mut b) = Bench::new(64, 2048, 1.0) else { return };
    let id = Id::new("tall");
    b.show(|ctx| {
        let mut p = painter(ctx.draw_list());
        p.fill(rect(0.0, 0.0, 64.0, 2048.0), 0.0, Color::BLACK);
        p.fill(rect(0.0, 0.0, 64.0, 300.0), 0.0, Color::WHITE);
        let outline = Outline::new(rect(4.0, 4.0, 56.0, 2040.0), 8.0);
        let mut glass = Glass::new(outline, Material::REGULAR);
        glass.measure = Some(id);
        p.clipped(rect(0.0, 0.0, 64.0, 200.0)).glass(glass);
    });
    _ = b.gpu.device.poll(wgpu::PollType::wait_indefinitely());
    let mut means = Vec::new();
    b.renderer.take_measurements(|_, m| means.push(m.mean));
    assert!(means.len() == 1 && means[0] > 0.95, "all that can be seen is white: {means:?}");
}

/// What was measured last is what glass lies on in the end, also when the card falls behind.
#[test]
fn no_measurement_is_lost_while_the_card_is_busy() {
    let Some(mut b) = Bench::new(256, 256, 1.0) else { return };
    let id = Id::new("strip");
    for i in 0..8 {
        let below = if i == 7 { Color::WHITE } else { Color::gray(0.1 * i as f32) };
        b.show(|ctx| strip(ctx, below, Some(id)));
    }
    let mut last = None;
    for _ in 0..10 {
        _ = b.gpu.device.poll(wgpu::PollType::wait_indefinitely());
        b.renderer.take_measurements(|_, m| last = Some(m.mean));
        b.show(|ctx| strip(ctx, Color::WHITE, Some(id)));
    }
    assert!(last.is_some_and(|m| m > 0.95), "{last:?}");
}

#[test]
fn clipped_glass_looks_like_a_part_of_the_whole() {
    let Some(mut b) = Bench::new(256, 256, 1.0) else { return };
    let mut whole = b.beside();
    let warm = Color::rgb(0.9, 0.5, 0.2);
    b.show(|ctx| strip(ctx, warm, None));
    whole.show(|ctx| {
        let mut p = painter(ctx.draw_list());
        p.fill(rect(0.0, 0.0, 256.0, 256.0), 0.0, warm);
        p.glass(Glass::new(Outline::new(rect(28.0, 28.0, 200.0, 200.0), 40.0), Material::REGULAR));
    });
    let (a, b_) = (b.pixels(), whole.pixels());
    for x in 0..256 {
        let whole = b.at(&b_, x, 125);
        near(b.at(&a, x, 125), [whole[0], whole[1], whole[2]], 3);
    }
}

/// A window behind another one still prepares its frames, and nothing collects them for it.
#[test]
fn frames_that_nobody_sees_do_not_fill_the_memory() {
    let Some(mut b) = Bench::new(400, 300, 1.0) else { return };
    let mut hide = |frames: usize| {
        for n in 0..frames {
            // All of it moves, so nothing of the last frame can be used again.
            let out = b.output(|ctx| {
                let mut p = painter(ctx.draw_list());
                for i in 0..1500 {
                    let cell = vec2((i % 40) as f32, (i / 40) as f32) * 7.5;
                    let place =
                        Rect::from_min_size(cell + vec2((n % 7) as f32, 0.0), vec2(6.0, 6.0));
                    p.fill(place, 1.5, Color::BLACK);
                }
            });
            assert!(b.renderer.prepare(b.view, &out, &mut b.ctx.text));
            b.renderer.take_measurements(|_, _| {});
            _ = b.gpu.device.poll(wgpu::PollType::wait_indefinitely());
        }
        b.gpu.device.generate_allocator_report().map(|r| r.total_allocated_bytes)
    };
    let (Some(first), Some(last)) = (hide(12), hide(240)) else {
        eprintln!("skipped, this driver does not tell how much memory is in use");
        return;
    };
    let grown = last.saturating_sub(first) >> 20;
    assert!(grown < 8, "{grown} MB more after 240 frames");
}

/// Glass can show what lies far beside it. Without that in its copy, there would be black in it.
#[test]
fn glass_sees_everything_that_it_shows() {
    let Some(mut b) = Bench::new(900, 240, 1.0) else { return };
    let plain = with(Material::CLEAR, |m| {
        m.blur = 0.0;
        m.light_spill = 0.0;
        m.dark_edge = 0.0;
        m.rim = 0.0;
        m.shadow = 0.0;
    });
    let cases = [
        (
            "a lens that makes things smaller",
            with(plain, |m| {
                m.magnify = 0.55;
            }),
        ),
        (
            "a bend to the outside",
            with(plain, |m| {
                m.refraction = -70.0;
                m.depth = 36.0;
            }),
        ),
        ("both", with(plain, |m| (m.magnify, m.refraction, m.depth) = (0.7, -40.0, 30.0))),
        ("a bend to the inside", with(plain, |m| (m.refraction, m.depth) = (70.0, 36.0))),
    ];
    for (name, material) in cases {
        b.show(|ctx| {
            let mut p = painter(ctx.draw_list());
            p.fill(rect(0.0, 0.0, 900.0, 240.0), 0.0, Color::WHITE);
            p.glass(Glass::new(Outline::new(rect(230.0, 40.0, 440.0, 160.0), 12.0), material));
        });
        let pixels = b.pixels();
        let darkest = (234..666).map(|x| b.at(&pixels, x, 120)[1]).min();
        assert!(darkest > Some(250), "{name}: {darkest:?} on nothing but white");
    }
}

/// Glass that fades in needs less of the backdrop, but its finish shows the same as ever.
#[test]
fn a_faint_finish_shows_what_is_behind_it() {
    let Some(mut b) = Bench::new(400, 120, 1.0) else { return };
    let finish = Finish::ALL.map(|f| f.1).into_iter().find(|f| (0.5..1.0).contains(&f.cover));
    let plain = with(Material::REGULAR, |m| {
        m.light_spill = 0.0;
        m.dark_edge = 0.0;
        m.shadow = 0.0;
    });
    let material = plain.made_of(finish.expect("one that is half clear"));
    let mut center = |helped: bool| {
        let mut fresh = b.beside();
        std::mem::swap(&mut b, &mut fresh);
        b.show(|ctx| {
            let mut p = painter(ctx.draw_list());
            p.fill(rect(0.0, 0.0, 400.0, 120.0), 0.0, Color::WHITE);
            let glass = |x: f32, m| Glass::new(Outline::new(rect(x, 20.0, 80.0, 80.0), 12.0), m);
            p.glass(with(glass(20.0, material), |g| g.presence = 0.1));
            if helped {
                // It shares its copy of the backdrop, which has every softness then.
                p.glass(glass(300.0, Material::blurred(40.0)));
            }
        });
        b.at(&b.pixels(), 60, 60)
    };
    let [r, g, b, _] = center(true);
    near(center(false), [r, g, b], 1);
}

/// A shape without an end looks like a very long one, and what is no number counts as nothing.
#[test]
fn endless_and_undefined_numbers_look_like_something() {
    let Some(mut b) = Bench::new(200, 200, 1.0) else { return };
    let (end, m) = (f32::INFINITY, Material::REGULAR);
    let clear = with(m, |m| {
        m.refraction = 0.0;
    });
    let flat = with(m, |m| {
        m.depth = 0.0;
    });
    let sheet = |wide: f32, high: f32| rect(40.0, 40.0, wide, high);
    let cases = [
        ("wide", (m, sheet(end, 60.0)), (m, sheet(9000.0, 60.0))),
        ("high", (m, sheet(60.0, end)), (m, sheet(60.0, 9000.0))),
        (
            "bend",
            (with(m, |m| m.refraction = f32::NAN), sheet(90.0, 90.0)),
            (clear, sheet(90.0, 90.0)),
        ),
        (
            "edge",
            (
                with(m, |m| {
                    m.depth = -1e9;
                }),
                sheet(90.0, 90.0),
            ),
            (flat, sheet(90.0, 90.0)),
        ),
    ];
    let mut picture = |(material, place): (Material, Rect)| {
        b.show(|ctx| {
            let mut p = painter(ctx.draw_list());
            p.fill(rect(0.0, 0.0, 200.0, 200.0), 0.0, Color::WHITE);
            p.fill(rect(60.0, 60.0, 30.0, 110.0), 0.0, Color::RED);
            // A blend starts at the edge, so it only has to end somewhere.
            let paint = Paint::horizontal(Color::BLACK, Color::BLACK);
            p.fill(rect(0.0, 180.0, place.width(), 10.0), 0.0, paint);
            p.glass(Glass::new(Outline::new(place, 12.0), material));
            p.blur(Rect::from_min_max(vec2(120.0, 20.0), place.max), 0.0, 6.0, 1.0);
        });
        b.pixels()
    };
    for (name, odd, usual) in cases {
        let (odd, usual) = (picture(odd), picture(usual));
        let most = odd.iter().zip(&usual).map(|(a, b)| a.abs_diff(*b)).max();
        assert!(most <= Some(3), "{name}: {most:?}");
    }
}

/// Another window can open between two pictures of a film.
#[test]
fn a_window_that_opens_later_has_the_newest_picture() {
    let Some(mut first) = Bench::new(60, 60, 1.0) else { return };
    let mut second = first.beside();
    let id = first.ctx.new_image();
    let colors = [[250, 0, 0], [0, 250, 0], [0, 0, 250], [250, 250, 0]];
    for [r, g, b] in colors {
        let rgba = [r, g, b, 255].repeat(75 * 41);
        first.renderer.apply(&Command::UploadImage { id, width: 75, height: 41, rgba });
    }
    second.renderer.copy_images(&first.renderer);
    for bench in [&mut second, &mut first] {
        bench.show(|ctx| painter(ctx.draw_list()).image(rect(0.0, 0.0, 60.0, 60.0), 0.0, id));
        near(bench.at(&bench.pixels(), 31, 31), [250, 250, 0], 1);
    }
}

/// The pixels of the largest textures do not fit into one buffer.
#[test]
fn a_huge_picture_can_be_read() {
    const WIDTH: u32 = 8200;
    const HEIGHT: u32 = 8350;
    let Some(b) = Bench::new(1, 1, 1.0) else { return };
    if b.gpu.device.limits().max_texture_dimension_2d < WIDTH.max(HEIGHT) {
        eprintln!("skipped, this card has no textures of that size");
        return;
    }
    let mut b = Bench::on(b.gpu, WIDTH, HEIGHT, 1.0);
    let (w, h) = (WIDTH as f32, HEIGHT as f32);
    b.show(|ctx| {
        let mut p = painter(ctx.draw_list());
        p.fill(rect(0.0, 0.0, 6.0, 6.0), 0.0, Color::BLACK);
        p.fill(rect(w - 6.0, h - 6.0, 6.0, 6.0), 0.0, Color::RED);
    });
    let pixels = b.pixels();
    assert_eq!(pixels.len(), WIDTH as usize * HEIGHT as usize * 4);
    near(b.at(&pixels, 2, 2), [0, 0, 0], 1);
    near(b.at(&pixels, WIDTH - 3, HEIGHT - 3), [0xFF, 0x3B, 0x30], 1);
}

/// A program can ask for more than a shader can be given. The rest is left out, and that is all.
#[test]
fn more_shapes_than_fit_do_not_end_the_program() {
    let Some(mut b) = Bench::new(48, 48, 1.0) else { return };
    let mut draw = |count: usize| {
        let stats = b.show(|ctx| {
            let mut p = painter(ctx.draw_list());
            p.fill(rect(0.0, 0.0, 48.0, 48.0), 0.0, Color::RED);
            (0..count).for_each(|_| p.fill(rect(0.0, 40.0, 48.0, 1.0), 0.0, Color::BLACK));
        });
        near(b.at(&b.pixels(), 20, 20), [0xFF, 0x3B, 0x30], 1);
        stats.shapes
    };
    assert!(draw(1_200_000) > 1_000_000);
    assert_eq!(draw(3), 4, "the next frame is like any other");
}

/// The drawings of a frame that are like those of the last one are taken from there. What lies
/// behind them, such as pixels or the scale, can still be new.
#[test]
fn drawings_that_stay_show_what_is_new_behind_them() {
    let Some(mut b) = Bench::new(80, 80, 1.0) else { return };
    let id = b.ctx.new_image();
    let one_color = |[r, g, b]: [u8; 3]| Command::UploadImage {
        id,
        width: 4,
        height: 4,
        rgba: [r, g, b, 255].repeat(16),
    };
    let show = |b: &mut Bench| {
        let mut stats = Stats::default();
        for _ in 0..4 {
            stats = b.show(|ctx| {
                let word = ctx.text.layout("Same", &TextStyle::new(16.0), None);
                let mut p = painter(ctx.draw_list());
                p.image(rect(0.0, 0.0, 30.0, 30.0), 0.0, id);
                p.text(vec2(34.0, 40.0), &word, Color::BLACK);
            });
        }
        assert_eq!(stats.redrawn, 0, "it rests");
        b.pixels()
    };
    for color in [[200, 30, 30], [30, 200, 30]] {
        b.renderer.apply(&one_color(color));
        let pixels = show(&mut b);
        near(b.at(&pixels, 15, 15), color, 2);
    }
    b.ctx.clear = Color::hex(0x305070);
    let before = show(&mut b);
    near(b.at(&before, 70, 10), [0x30, 0x50, 0x70], 2);
    near(b.at(&before, 15, 15), [30, 200, 30], 2);
    b.renderer.quality = Quality::Low;
    assert!(show(&mut b) == before, "there is nothing here that gets worse");
    b.renderer.quality = Quality::Full;
    // The same points are more pixels, or fewer.
    let view = b.view;
    b.view.pixels_per_point = 2.0;
    b.view.size = view.size * 0.5;
    let twice = show(&mut b);
    near(b.at(&twice, 55, 55), [30, 200, 30], 2);
    b.view = view;
    assert!(show(&mut b) == before, "and back");
    b.renderer.apply(&Command::RemoveImage(id));
    let without = show(&mut b);
    assert_ne!(b.at(&without, 15, 15)[..3], [30, 200, 30], "the image is gone");
}

/// A page that changes in one place, in several, and in its order looks as if it was all new.
#[test]
fn a_frame_looks_the_same_whatever_came_before_it() {
    let Some(mut used) = Bench::new(240, 180, 1.5) else { return };
    let mut seed = 0x1234_5678_u32;
    let mut pick = |n: u32| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed % n
    };
    let mut cells = vec![0_u32; 24];
    for round in 0..25 {
        for _ in 0..pick(4) {
            let (i, kind) = (pick(24) as usize, pick(6));
            match pick(5) {
                0 => cells.rotate_left(i),
                1 => _ = cells.pop().map(|_| cells.insert(i.min(cells.len()), kind)),
                _ => cells[i] = kind,
            }
        }
        let scene = |ctx: &mut Context| {
            let word = ctx.text.layout("Ab", &TextStyle::new(13.0), None);
            for (i, kind) in cells.iter().enumerate() {
                let at = vec2((i % 6) as f32 * 26.0, (i / 6) as f32 * 29.0);
                let r = Rect::from_min_size(at, vec2(22.0, 24.0));
                let mut p = painter(ctx.draw_list());
                match kind {
                    0 => p.fill(r, 5.0, Color::BLUE),
                    1 => p.text(at, &word, Color::BLACK),
                    2 => p.icon(r.center(), 18.0, Icon::Star, Color::ORANGE),
                    3 => p.glass(Glass::new(Outline::new(r.expand(4.0), 8.0), Material::REGULAR)),
                    4 => p.clipped(r.shrink(6.0)).fill(r, 9.0, Color::GREEN),
                    _ => {}
                }
            }
        };
        let mut fresh = used.beside();
        used.show(scene);
        fresh.show(scene);
        let (a, b) = (used.pixels(), fresh.pixels());
        let most = a.iter().zip(&b).map(|(a, b)| a.abs_diff(*b)).max();
        assert!(most <= Some(2), "round {round} is off by {most:?}: {cells:?}");
    }
}

/// The same picture can be shown twice without another frame.
#[test]
fn a_picture_can_be_drawn_again_without_a_new_frame() {
    let Some(mut b) = Bench::new(256, 256, 1.0) else { return };
    b.show(|ctx| strip(ctx, Color::WHITE, Some(Id::new("strip"))));
    let before = b.pixels();
    let view = b.target.create_view(&wgpu::TextureViewDescriptor::default());
    assert_eq!(b.renderer.draw(&view).redrawn, 0);
    assert!(b.pixels() == before);
}

/// Glass that is gone needs no measurement any more, also when one was missed.
#[test]
fn a_missed_measurement_of_glass_that_is_gone_is_forgotten() {
    let Some(mut b) = Bench::new(256, 256, 1.0) else { return };
    // More frames than there are places for results, and nobody takes them.
    for i in 0..6 {
        b.show(|ctx| strip(ctx, Color::gray(0.1 * i as f32), Some(Id::new("strip"))));
    }
    let empty = |ctx: &mut Context| {
        painter(ctx.draw_list()).fill(rect(0.0, 0.0, 256.0, 256.0), 0.0, Color::WHITE);
    };
    b.show(empty);
    _ = b.gpu.device.poll(wgpu::PollType::wait_indefinitely());
    b.renderer.take_measurements(|_, _| {});
    b.show(empty);
    assert_eq!(b.show(empty).redrawn, 0, "nothing changes any more");
    assert!(!b.renderer.needs_another_frame());
}

/// Glass just beyond the edge still throws its shadow into the window.
#[test]
fn the_shadow_of_glass_beyond_the_edge_is_seen() {
    let Some(mut b) = Bench::new(256, 128, 1.0) else { return };
    b.show(|ctx| {
        let mut p = painter(ctx.draw_list());
        p.fill(rect(0.0, 0.0, 256.0, 128.0), 0.0, Color::WHITE);
        let body = rect(28.0, -44.0, 200.0, 42.0);
        p.glass(Glass::new(Outline::new(body, 12.0), Material::THICK));
    });
    let pixels = b.pixels();
    assert!(b.at(&pixels, 128, 3)[1] < 245, "{:?}", b.at(&pixels, 128, 3));
    assert!(b.at(&pixels, 128, 120)[1] > 250);
}

/// The shader and `rounded_distance` have to mean the same corners.
#[test]
fn every_kind_of_corner_is_where_it_was_computed() {
    let Some(mut b) = Bench::new(256, 256, 2.0) else { return };
    b.ctx.clear = Color::WHITE;
    let black = Finish::flat(Color::BLACK, Color::BLACK);
    let solid = Finish::plain(Color::BLACK, Color::BLACK);
    let r = rect(14.0, 24.0, 100.0, 80.0);
    for c in [
        Corners::Sharp,
        Corners::Round(20.0),
        Corners::Smooth(20.0),
        Corners::Capsule,
        Corners::Cut(20.0),
        Corners::Scoop(20.0),
        Corners::Each([0.0, 10.0, 20.0, 30.0]),
        Corners::Each([90.0, 0.0, 6.5, 0.0]),
    ] {
        for finish in [black, solid] {
            let mut material = Material::REGULAR.made_of(finish);
            (material.shadow, material.rim) = (0.0, 0.0);
            b.show(|ctx| {
                painter(ctx.draw_list()).glass(Glass::new(Outline::new(r, c), material));
            });
            let p = b.pixels();
            for (x, y) in (0..256).flat_map(|y| (0..256).map(move |x| (x, y))) {
                let at = vec2(x as f32 + 0.5, y as f32 + 0.5) * 0.5;
                let d = 2.0 * rounded_distance(r, c, at);
                let dark = b.at(&p, x, y)[0] < 128;
                // The edge itself may be anything, and a raised one is brighter.
                assert!(d.abs() < 1.2 || dark == (d < 0.0), "{c:?} at {at:?}, {d} away: {dark}");
            }
        }
    }
}

/// The backdrop is a new one when other glass needs it in full size, and has to be filled for all of them.
#[test]
fn glass_keeps_its_backdrop_when_other_glass_gets_sharp() {
    let Some(mut parts) = Bench::new(640, 640, 1.0) else { return };
    let mut whole = parts.beside();
    whole.renderer.full_redraw = true;
    let scene = |ctx: &mut Context, blur: f32, side: Color| {
        let mut p = painter(ctx.draw_list());
        p.fill(rect(0.0, 0.0, 640.0, 640.0), 0.0, Color::ORANGE);
        // Together with the upper glass it reaches all corners, so that all of the window is drawn again.
        p.fill(rect(608.0, 0.0, 32.0, 640.0), 0.0, side);
        for (r, blur) in
            [(rect(40.0, 400.0, 100.0, 60.0), 20.0), (rect(20.0, 20.0, 600.0, 60.0), blur)]
        {
            p.glass(Glass::new(Outline::new(r, 8.0), Material::blurred(blur)));
        }
    };
    for (blur, side) in [(20.0, Color::RED), (20.0, Color::RED), (0.0, Color::BLUE)] {
        parts.show(|ctx| scene(ctx, blur, side));
        whole.show(|ctx| scene(ctx, blur, side));
    }
    let (a, b) = (parts.pixels(), whole.pixels());
    assert_eq!(parts.at(&a, 90, 430), whole.at(&b, 90, 430));
    assert_eq!(a.iter().zip(&b).map(|(a, b)| a.abs_diff(*b)).max(), Some(0));
}

#[test]
fn letters_without_room_do_not_hide_what_follows_them() {
    let Some(mut b) = Bench::new(400, 400, 1.0) else { return };
    b.show(|ctx| {
        let text = "ABCDEFGH\nKLMNOPQR\nSTUVWXYZ";
        let text = ctx.text.layout(text, &TextStyle::new(2000.0), None);
        let mut p = painter(ctx.draw_list());
        p.text(vec2(-4000.0, -2500.0), &text, Color::BLACK);
        p.fill(rect(0.0, 0.0, 400.0, 400.0), 0.0, Color::RED);
    });
    near(b.at(&b.pixels(), 200, 200), [0xFF, 0x3B, 0x30], 1);
}
