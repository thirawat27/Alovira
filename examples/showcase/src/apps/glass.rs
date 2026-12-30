//! A studio for glass: drops to move around, and everything they are made of.

use alovira::paint::{Glass, Outline};
use alovira::prelude::*;
use alovira::{Spring, SpringVec2};

use crate::shell::DOCK;

type Field = (&'static str, fn(&mut Material) -> &mut f32, f32, f32);

const GROUPS: [(&str, &[Field]); 4] = [
    (
        "Bending",
        &[
            ("Refraction", |m| &mut m.refraction, 0.0, 80.0),
            ("Depth", |m| &mut m.depth, 1.0, 60.0),
            ("Outer ring", |m| &mut m.outer_refraction, 0.0, 20.0),
            ("Dispersion", |m| &mut m.dispersion, 0.0, 0.5),
            ("Blur", |m| &mut m.blur, 0.0, 24.0),
            ("Magnify", |m| &mut m.magnify, 0.6, 2.0),
        ],
    ),
    (
        "Light",
        &[
            ("Saturation", |m| &mut m.saturation, 0.0, 2.5),
            ("Darkest", |m| &mut m.light_range.0, 0.0, 0.95),
            ("Rim", |m| &mut m.rim, 0.0, 1.0),
            ("Rim width", |m| &mut m.rim_width, 0.3, 4.0),
            ("Dark edge", |m| &mut m.dark_edge, 0.0, 1.0),
            ("Spill", |m| &mut m.light_spill, 0.0, 1.0),
            ("Inner glow", |m| &mut m.inner_glow, 0.0, 1.0),
            ("Inner shade", |m| &mut m.inner_shadow, 0.0, 0.5),
        ],
    ),
    (
        "Shadow",
        &[
            ("Strength", |m| &mut m.shadow, 0.0, 0.6),
            ("Color", |m| &mut m.shadow_tint, 0.0, 1.0),
            ("Size", |m| &mut m.shadow_radius, 2.0, 60.0),
        ],
    ),
    ("Motion", &[("Liquidity", |m| &mut m.liquidity, 0.0, 1.0)]),
];

struct Drop {
    /// Place in the area, where 1 is its whole width and height.
    target: Vec2,
    center: Option<SpringVec2>,
    /// Width and height as a part of the size.
    shape: Vec2,
    corners: f32,
}

/// The app.
pub struct Studio {
    material: Material,
    size: f32,
    drops: [Drop; 3],
}

impl Default for Studio {
    fn default() -> Self {
        let drop = |x, y, shape, corners| Drop { target: vec2(x, y), center: None, shape, corners };
        Self {
            material: Material::CLEAR,
            size: 150.0,
            drops: [
                drop(0.30, 0.30, vec2(1.25, 1.25), 0.5),
                drop(0.68, 0.46, vec2(0.95, 1.5), 0.3),
                drop(0.36, 0.74, vec2(1.9, 0.62), 0.5),
            ],
        }
    }
}

impl Studio {
    /// Shows the app.
    pub fn ui(&mut self, ui: &mut Ui, mark: Option<ImageId>) {
        let area = ui.area();
        let side = 292.0;
        let room = Rect::from_min_max(area.min, area.max - vec2(side + 16.0, DOCK));
        for i in 0..self.drops.len() {
            self.drop(ui, i, room, mark.filter(|_| i == 0));
        }
        let panel = rect(area.max.x - side, area.min.y, side, area.height() - DOCK);
        Panel::new("material", panel).padding((16.0, 14.0)).show(ui, |ui| self.controls(ui));
    }

    fn drop(&mut self, ui: &mut Ui, i: usize, room: Rect, mark: Option<ImageId>) {
        let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let l = self.material.liquidity;
        let drop = &mut self.drops[i];
        let size = drop.shape * self.size;
        let at = |t: Vec2| room.min + vec2(t.x * room.width(), t.y * room.height());
        let mut spring = drop.center.unwrap_or(SpringVec2::new(at(drop.target)));
        let id = ui.name(("drop", i));
        let r = ui.interact(id, Rect::from_center_size(spring.value(), size), Sense::Drag);
        if r.hovered {
            ui.ctx.set_cursor(Cursor::Grab);
        }
        if r.held && room.width() > 1.0 && room.height() > 1.0 {
            let by = vec2(r.delta.x / room.width(), r.delta.y / room.height());
            drop.target = (drop.target + by).max(Vec2::ZERO).min(vec2(1.0, 1.0));
        }
        let motion = ui.ctx.motion(Motion::new(mix(0.14, 0.30, l), mix(1.0, 0.38, l)));
        let dt = ui.ctx.dt();
        if spring.step_within(at(drop.target), motion, dt, Spring::PRECISION * 5.0) {
            ui.ctx.request_repaint();
        }
        drop.center = Some(spring);

        // It stretches along its way and gets thinner across it.
        let v = spring.velocity();
        let pull = |v: f32| (v.abs() / 5000.0 * 2.0 * l).min(0.1 + 0.2 * l);
        let (x, y) = (pull(v.x), pull(v.y));
        let size = vec2(size.x * (1.0 + x - 0.6 * y), size.y * (1.0 + y - 0.6 * x));
        let place = Rect::from_center_size(spring.value(), size);
        let corners = drop.corners * size.x.min(size.y);
        let mut glass = Glass::new(Outline::new(place, corners), self.material);
        glass.highlight_angle = (v.x / 2500.0).clamp(-0.5, 0.5);
        ui.glass(id, glass, true);
        if let Some(mark) = mark {
            let place = Rect::from_center_size(place.center(), Vec2::splat(self.size * 0.6));
            ui.painter().image(place, 0.0, mark);
        }
    }

    /// Buttons for the materials of the theme.
    fn presets(&mut self, ui: &mut Ui) {
        let theme = ui.ctx.theme.clone();
        let presets = [
            ("Regular", theme.regular),
            ("Clear", theme.clear),
            ("Thick", theme.thick),
            ("Lens", theme.lens),
        ];
        let spacing = std::mem::replace(&mut ui.spacing, 6.0);
        ui.flow(presets.len(), |ui, i| {
            let (name, material) = presets[i];
            if ui.add(Button::new(name).small()).clicked() {
                self.material = material.made_of(self.material.finish);
            }
        });
        ui.spacing = spacing;
    }

    fn controls(&mut self, ui: &mut Ui) {
        self.presets(ui);
        let names = Finish::ALL.map(|f| f.0);
        let now = self.material.finish;
        let mut made_of = Finish::ALL.iter().position(|f| f.1 == now).unwrap_or(0);
        let width = ui.available_width();
        if ui.combo_sized("Made of", &mut made_of, &names, width).changed() {
            self.material.finish = Finish::ALL[made_of].1;
        }
        let height = (ui.available_height() - 44.0).max(60.0);
        Scroll::vertical().height(height).fade(16.0, 16.0).bar_inset(0.0).show(ui, |ui| {
            ui.padded(Insets { right: 10.0, ..Insets::default() }, |ui| {
                ui.spacing = 8.0;
                for (i, (title, fields)) in GROUPS.iter().enumerate() {
                    let show = |ui: &mut Ui| {
                        ui.spacing = 2.0;
                        for (name, field, from, to) in *fields {
                            slider(ui, name, field(&mut self.material), *from, *to);
                        }
                        if i == 3 {
                            slider(ui, "Size", &mut self.size, 60.0, 220.0);
                        }
                    };
                    if i == 0 || i == 3 {
                        ui.collapsing_open(*title, show);
                    } else {
                        ui.collapsing(*title, show);
                    }
                }
            });
        });
        show_cost(ui);
    }
}

/// Tells what the last frame cost.
fn show_cost(ui: &mut Ui) {
    let p = &ui.ctx.performance;
    let gpu = p.gpu_ms.map_or("not measured".into(), |t| format!("{t:.1} ms"));
    let text = format!(
        "UI {:.2} ms, graphics {gpu}\n{} passes, {} pieces of glass",
        p.ui_ms, p.passes, p.glass
    );
    ui.caption(text);
}

fn slider(ui: &mut Ui, name: &str, value: &mut f32, from: f32, to: f32) {
    ui.row(|ui| {
        ui.column(76.0, |ui| ui.caption(name));
        let width = ui.available_width();
        ui.add(Slider::new(name, value, from..=to).width(width));
    });
}
