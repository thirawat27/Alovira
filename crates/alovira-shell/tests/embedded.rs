//! An interface inside of a program that draws by itself.

use alovira_core::context::Command;
use alovira_core::input::{Event, Key, Touch};
use alovira_core::{Cursor, Rect, Ui, Vec2, rect, vec2};
use alovira_shell::{Embedded, Program};
use alovira_wgpu::{Gpu, Power, read_pixels, wgpu};
use alovira_widgets::{Panel, Widgets};

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const SIZE: (u32, u32) = (400, 300);

fn texture(gpu: &Gpu) -> (wgpu::Texture, wgpu::TextureView) {
    let t = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: SIZE.0, height: SIZE.1, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = t.create_view(&wgpu::TextureViewDescriptor::default());
    (t, view)
}

/// What the game draws: one color everywhere.
fn play(gpu: &Gpu, view: &wgpu::TextureView, [r, g, b]: [f64; 3]) {
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: None,
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color { r, g, b, a: 1.0 }),
                store: wgpu::StoreOp::Store,
            },
        })],
        ..Default::default()
    });
    gpu.queue.submit([encoder.finish()]);
}

#[derive(Default)]
struct Menu {
    clicks: u32,
    button: Rect,
    field: Rect,
    text: String,
}

impl Program for Menu {
    fn ui(&mut self, ui: &mut Ui) {
        Panel::new("menu", rect(100.0, 50.0, 200.0, 200.0)).show(ui, |ui| {
            let r = ui.button("Resume");
            (self.clicks, self.button) = (self.clicks + u32::from(r.clicked), r.rect);
            self.field = ui.text_field("Name", &mut self.text).rect;
            if r.clicked {
                ui.ctx.command(Command::Close);
            }
        });
    }
}

#[test]
fn a_game_keeps_its_picture_and_its_input() {
    let Ok(gpu) = pollster::block_on(Gpu::without_window(Power::Low)) else {
        eprintln!("skipped: no graphics card");
        return;
    };
    let ((_, game), (target, screen)) = (texture(&gpu), texture(&gpu));
    let mut ui = Embedded::new(&gpu.device, &gpu.queue, FORMAT);
    let mut menu = Menu::default();
    let pixel = |x: u32, y: u32| {
        let p = read_pixels(&gpu.device, &gpu.queue, &target).expect("pixels");
        let at = ((y * SIZE.0 + x) * 4) as usize;
        [p[at], p[at + 1], p[at + 2]]
    };

    // The picture of the game arrives unchanged up to its edges, and glass takes its color.
    for (color, want) in [([1.0, 0.0, 0.0], [255, 0, 0]), ([0.0, 0.0, 1.0], [0, 0, 255])] {
        play(&gpu, &game, color);
        ui.set_backdrop(Some(&game));
        for _ in 0..2 {
            ui.draw(&screen, SIZE, 1.0, &mut menu);
        }
        for (x, y) in [(0, 0), (399, 0), (0, 299), (399, 299), (20, 150)] {
            assert_eq!(pixel(x, y), want, "at {x}, {y}");
        }
        let glass = pixel(280, 220);
        assert_ne!(glass, want);
        let (own, other) = if want[0] == 255 { (glass[0], glass[2]) } else { (glass[2], glass[0]) };
        assert!(own > other + 20, "{glass:?}");
    }

    let outside = vec2(20.0, 20.0);
    let step = |ui: &mut Embedded, menu: &mut Menu, e: Event| {
        let taken = ui.event(e);
        (taken, ui.draw(&screen, SIZE, 1.0, menu))
    };
    let press = |ui: &mut Embedded, menu: &mut Menu, at: Vec2| {
        let moved = step(ui, menu, Event::PointerMoved(at)).0;
        (moved, step(ui, menu, Event::PointerDown).0)
    };

    // A press on the game is for the game, also when it ends over the menu.
    assert_eq!(press(&mut ui, &mut menu, outside), (false, false));
    let button = menu.button.center();
    assert!(!step(&mut ui, &mut menu, Event::PointerMoved(button)).0);
    assert!(!step(&mut ui, &mut menu, Event::PointerUp).0);
    assert!(!step(&mut ui, &mut menu, Event::Key(Key::Char('w'))).0);
    assert_eq!(menu.clicks, 0);

    // And a press on the menu is not.
    assert_eq!(press(&mut ui, &mut menu, button), (true, true));
    assert!(ui.ctx.wants_pointer());
    assert!(step(&mut ui, &mut menu, Event::PointerMoved(outside)).0);
    assert!(step(&mut ui, &mut menu, Event::PointerMoved(button)).0);
    let (taken, painted) = step(&mut ui, &mut menu, Event::PointerUp);
    assert!(taken && menu.clicks == 1);
    assert_eq!(painted.commands, [Command::Close]);
    assert_eq!(painted.cursor, Cursor::Hand);

    // It is told at once when the pointer goes from one to the other, also without a frame between.
    assert!(!step(&mut ui, &mut menu, Event::PointerMoved(outside)).0);
    assert!(step(&mut ui, &mut menu, Event::PointerMoved(button)).0);
    assert!(!ui.event(Event::PointerMoved(outside)) && ui.event(Event::PointerMoved(button)));
    ui.event(Event::PointerLeft);
    assert!(!ui.event(Event::Scroll(vec2(0.0, 9.0))), "the pointer is not in the window");

    // The same goes for a finger.
    let mut touch = |what, at| step(&mut ui, &mut menu, Event::Touch(what, at)).0;
    assert!(!touch(Touch::Down, outside) && !touch(Touch::Moved, button));
    assert!(!touch(Touch::Up, button));
    assert!(touch(Touch::Down, button) && touch(Touch::Up, button));
    assert_eq!(menu.clicks, 2);

    // Keys belong to the menu while one writes into it.
    let field = menu.field.center();
    press(&mut ui, &mut menu, field);
    let (_, painted) = step(&mut ui, &mut menu, Event::PointerUp);
    assert!(painted.text_caret.is_some());
    assert!(step(&mut ui, &mut menu, Event::Text("w".into())).0);
    assert_eq!(menu.text, "w");
    #[cfg(feature = "clipboard-images")]
    {
        let image = alovira_core::ClipboardImage::new(1, 1, vec![255; 4]).expect("it is whole");
        assert!(step(&mut ui, &mut menu, Event::PasteImage(image)).0);
    }

    ui.set_backdrop(None);
    ui.ctx.clear = alovira_core::Color::WHITE;
    ui.draw(&screen, SIZE, 1.0, &mut menu);
    assert_eq!(pixel(0, 0), [255; 3]);
}
