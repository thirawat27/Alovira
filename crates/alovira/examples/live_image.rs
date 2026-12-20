//! A film whose frames come from the processor, under controls of glass.
//!
//! `cargo run --release -p alovira --example live_image`

use alovira::Context;
use alovira::prelude::*;

const SIZE: (u32, u32) = (320, 200);

/// Drops of color that rise and sink. A decoder or a camera would fill the same pixels.
struct Lamp {
    image: Option<ImageId>,
    time: f32,
    speed: f32,
    warm: bool,
    plays: bool,
}

impl Default for Lamp {
    fn default() -> Self {
        Self { image: None, time: 4.0, speed: 1.0, warm: false, plays: true }
    }
}

impl Lamp {
    fn picture(&self) -> Vec<u8> {
        let drops: [Vec2; 7] = std::array::from_fn(|i| {
            let n = i as f32;
            let x = 0.8 + 0.23 * (self.time * 0.31 + n * 1.7).sin() + 0.11 * (n - 3.0);
            vec2(x, 0.5 + 0.46 * (self.time * (0.22 + 0.05 * n) + n * 2.4).sin())
        });
        let (low, high) = match self.warm {
            true => (Color::hex(0x3A1230), Color::hex(0xFF9A4D)),
            false => (Color::hex(0x06302E), Color::hex(0x9BE8A4)),
        };
        let mut rgba = Vec::with_capacity((SIZE.0 * SIZE.1 * 4) as usize);
        for y in 0..SIZE.1 {
            for x in 0..SIZE.0 {
                let p = vec2(x as f32, y as f32) / SIZE.1 as f32;
                let near = |d: &Vec2| (p.x - d.x).powi(2) + (p.y - d.y).powi(2);
                let field: f32 = drops.iter().map(|d| 0.011 / (near(d) + 0.002)).sum();
                let t = ((field - 0.5) * 0.9).clamp(0.0, 1.0);
                let c = low.lerp(high, t * t * (3.0 - 2.0 * t)).lerp(low, 0.35 * p.y);
                rgba.extend([c.r, c.g, c.b, 1.0].map(|v| (v * 255.0) as u8));
            }
        }
        rgba
    }
}

impl Program for Lamp {
    fn setup(&mut self, ctx: &mut Context) {
        self.image = ctx.add_image(SIZE.0, SIZE.1, self.picture());
    }

    fn images_lost(&mut self, ctx: &mut Context) {
        if let Some(image) = self.image {
            ctx.update_image(image, SIZE.0, SIZE.1, self.picture());
        }
    }

    fn ui(&mut self, ui: &mut Ui) {
        let Some(image) = self.image else { return };
        if self.plays {
            self.time += ui.ctx.dt() * self.speed;
            // This also asks for the next frame. Paused, the window sleeps.
            ui.ctx.update_image(image, SIZE.0, SIZE.1, self.picture());
        }
        ui.wallpaper(image, (SIZE.0 as f32, SIZE.1 as f32));

        let screen = ui.ctx.screen();
        let width = (screen.width() - 32.0).min(460.0);
        let place = rect(screen.center().x - 0.5 * width, screen.max.y - 92.0, width, 68.0);
        Panel::new("controls", place).corners(34.0).padding((16.0, 14.0)).show(ui, |ui| {
            ui.row_centered(|ui| {
                let icon = if self.plays { Icon::Pause } else { Icon::Play };
                if ui.icon_button(icon).clicked() {
                    self.plays = !self.plays;
                }
                let space = ui.available_width() - 120.0;
                ui.add(Slider::new("Speed", &mut self.speed, 0.2..=4.0).width(space));
                if ui.toggle("Warm", &mut self.warm).changed() {
                    ui.ctx.update_image(image, SIZE.0, SIZE.1, self.picture());
                }
            });
        });
    }
}

fn main() -> Result<(), Error> {
    App::new("Lamp").size(800.0, 500.0).min_size(420.0, 260.0).run_program(Lamp::default())
}
