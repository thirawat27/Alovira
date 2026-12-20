//! Draws with a real graphics card. The tests pass without one, and say that they did nothing.

use alovira_core::backdrop::Measurement;
use alovira_core::context::{FrameOutput, Viewport};
use alovira_core::paint::{DrawList, Limits, Mask, Outline, Painter};
use alovira_core::{
    Color, Context, Corners, Glass, Icon, Id, Insets, Material, Paint, Rect, TextEngine, TextStyle,
    Vec2, rect, vec2,
};
use alovira_wgpu::{Gpu, Power, Quality, Renderer, Stats, read_pixels, wgpu};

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
        let view =
            Viewport { size: vec2(width as f32, height as f32) / scale, pixels_per_point: scale };
        let ctx = Context::new(TextEngine::new());
        Some(Self { gpu, renderer, ctx, target, view, frame: 0 })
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
    let Some(mut whole) = Bench::new(1200, 800, 1.0) else { return };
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
            .masked(Mask {
                outline: Outline::new(r, 0.0),
                feather: Insets { left: 40.0, ..Default::default() },
                outside: false,
            })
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

/// Not a test: writes a picture to look at. Run it with `--ignored`.
#[test]
#[ignore = "writes a file"]
fn picture() {
    let Some(mut b) = Bench::new(960, 640, 2.0) else { return };
    b.show(|ctx| busy(ctx, 0.0));
    let path = std::env::var("ALOVIRA_PICTURE").unwrap_or("picture.rgba".into());
    std::fs::write(path, b.pixels()).expect("file");
}
