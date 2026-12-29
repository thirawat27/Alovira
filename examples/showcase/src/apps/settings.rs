//! System settings. The ones for appearance change the showcase itself.

use alovira::prelude::*;

use crate::shell::{over_wallpaper, wear};

/// The app.
pub struct Settings {
    name: String,
    password: String,
    about: String,
    airplane: bool,
    wifi: bool,
    bluetooth: bool,
    volume: f32,
    alerts: usize,
    badges: bool,
    copies: u32,
    line: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            name: "Nok".into(),
            password: "a long secret".into(),
            about: "Photographer and cyclist.\nLives by the river.".into(),
            airplane: false,
            wifi: true,
            bluetooth: true,
            volume: 0.6,
            alerts: 0,
            badges: true,
            copies: 3,
            line: 42.0,
        }
    }
}

impl Settings {
    /// Shows the app.
    pub fn ui(&mut self, ui: &mut Ui) {
        over_wallpaper(ui, |ui| {
            ui.section("Account", |ui| {
                ui.columns(&[Length::Fill(1.0), Length::Fill(1.0)], |ui, i| {
                    if i == 0 {
                        let name = TextField::new("Name", &mut self.name).icon(Icon::User);
                        ui.add(name.width(ui.available_width()));
                    } else {
                        let secret = TextField::new("Password", &mut self.password).password();
                        ui.add(secret.icon(Icon::Lock).width(ui.available_width()));
                    }
                });
                let about = TextField::new("About you", &mut self.about).rows(3);
                ui.add(about.width(ui.available_width()));
            });
            ui.section("Connections", |ui| self.connections(ui));
            ui.section("Appearance", appearance);
            ui.section("Notifications", |ui| {
                ui.row(|ui| {
                    ui.spacing = 22.0;
                    for (i, name) in ["Banners", "Sounds", "None"].into_iter().enumerate() {
                        ui.radio(name, &mut self.alerts, i);
                    }
                });
                ui.checkbox("Show badges on icons", &mut self.badges);
            });
            ui.section("Printing", |ui| {
                ui.setting("Copies", |ui| {
                    ui.label(self.copies.to_string());
                    ui.stepper("Copies", &mut self.copies, 1..=10);
                });
                ui.separator();
                ui.setting("Line height (drag sideways)", |ui| {
                    let line = DragValue::new("Line height", &mut self.line);
                    ui.add(line.speed(0.5).range(0.0..=100.0).suffix(" pt"));
                });
            });
        });
    }

    fn connections(&mut self, ui: &mut Ui) {
        let row = |title, icon, color| Setting::new(title).icon(icon, color);
        row("Airplane Mode", Icon::Airplane, Color::ORANGE)
            .show(ui, |ui| ui.toggle("", &mut self.airplane));
        ui.separator();
        ui.enabled(!self.airplane, |ui| {
            row("Wi-Fi", Icon::Wifi, Color::BLUE).show(ui, |ui| ui.toggle("", &mut self.wifi));
            ui.separator();
            row("Bluetooth", Icon::Bluetooth, Color::INDIGO)
                .show(ui, |ui| ui.toggle("", &mut self.bluetooth));
        });
        ui.separator();
        row("Volume", Icon::Speaker, Color::PINK).show(ui, |ui| {
            ui.add(Slider::new("", &mut self.volume, 0.0..=1.0).width(180.0).tint(Color::PINK))
        });
    }
}

/// Colors that suit the glass.
const ACCENTS: [Color; 6] =
    [Color::hex(0x0F9A6C), Color::BLUE, Color::INDIGO, Color::PINK, Color::ORANGE, Color::TEAL];

/// Whether something is made of this, whatever line goes around it.
fn is_made_of(finish: Finish, other: Finish) -> bool {
    let [light, dark] = other.border_colors;
    finish.bordered(other.border, light, dark) == other
}

fn appearance(ui: &mut Ui) {
    let mut accent = ui.ctx.theme.accent;
    ui.setting("Accent color", |ui| {
        ui.add(ColorPicker::new("Accent color", &mut accent).palette(&ACCENTS).hex_field())
    });
    ui.ctx.theme.accent = accent;
    ui.separator();
    let styles = Style::ALL.map(|s| s.name);
    let worn = |t: &Theme| {
        let is = |s: &Style| is_made_of(t.regular.finish, s.controls) && s.density == t.density;
        Style::ALL.iter().position(is).unwrap_or(0)
    };
    let mut style = worn(&ui.ctx.theme);
    ui.setting("Style of everything", |ui| {
        if ui.combo("Style of everything", &mut style, &styles).changed() {
            wear(ui.ctx, &Style::ALL[style]);
        }
    });
    ui.separator();
    let names = Finish::ALL.map(|f| f.0);
    let now = ui.ctx.theme.regular.finish;
    let mut made_of = Finish::ALL.iter().position(|f| is_made_of(now, f.1)).unwrap_or(0);
    ui.setting("Everything is made of", |ui| {
        if ui.combo("Everything is made of", &mut made_of, &names).changed() {
            ui.ctx.theme = ui.ctx.theme.clone().made_of(Finish::ALL[made_of].1);
        }
    });
    ui.separator();
    let mut roundness = ui.ctx.theme.roundness;
    ui.setting("Roundness of corners", |ui| {
        ui.add(Slider::new("Roundness of corners", &mut roundness, 0.0..=1.6).width(180.0))
    });
    ui.ctx.theme.roundness = roundness;
    ui.separator();
    let shapes = [CornerShape::Smooth, CornerShape::Round, CornerShape::Cut, CornerShape::Scoop];
    let mut shape = shapes.iter().position(|s| *s == ui.ctx.theme.corner_shape).unwrap_or(0);
    ui.setting("Shape of corners", |ui| {
        ui.combo("Shape of corners", &mut shape, &["Smooth", "Round", "Cut", "Scooped"])
    });
    ui.ctx.theme.corner_shape = shapes[shape];
    ui.separator();
    let finish = ui.ctx.theme.regular.finish;
    let mut line = finish.border;
    ui.setting("Line around everything", |ui| {
        if ui
            .add(Slider::new("Line around everything", &mut line, 0.0..=4.0).step(0.5).width(180.0))
            .changed()
        {
            // Glass has no line of its own, so it gets one in the color that counts.
            let own = Finish::ALL.iter().find(|f| is_made_of(finish, f.1)).map(|f| f.1);
            let accent = ui.ctx.theme.accent;
            let [light, dark] =
                own.filter(|f| f.border > 0.0).map_or([accent; 2], |f| f.border_colors);
            ui.ctx.theme = ui.ctx.theme.clone().bordered(line, light, dark);
        }
    });
    ui.separator();
    let languages = [&Words::ENGLISH, &Words::THAI];
    let now = ui.ctx.theme.words.close;
    let mut language = languages.iter().position(|w| w.close == now).unwrap_or(0);
    ui.setting("Language of the widgets", |ui| {
        if ui.segmented(&mut language, &["English", "ไทย"]).changed {
            ui.ctx.theme.words = languages[language];
        }
    });
    ui.separator();
    comfort(ui);
    rhythm(ui);
    ui.separator();
    let mut inspecting = ui.ctx.inspecting();
    ui.setting("Tell what the pointer is on", |ui| ui.toggle("", &mut inspecting));
    ui.ctx.set_inspecting(inspecting);
}

/// What makes everything easier to read.
fn comfort(ui: &mut Ui) {
    let mut size = ui.ctx.theme.body_size;
    ui.setting("Text size", |ui| {
        ui.label(format!("{size:.0}"));
        ui.stepper("", &mut size, 11.0..=18.0)
    });
    ui.ctx.theme.body_size = size;
    let t = &ui.ctx.theme;
    let mut on = [t.reduce_transparency, t.reduce_motion, t.increase_contrast, t.adaptive];
    let names = [
        "Reduce transparency",
        "Reduce motion",
        "Increase contrast",
        "Adapt glass to what is below",
    ];
    for (name, on) in names.into_iter().zip(&mut on) {
        ui.separator();
        ui.setting(name, |ui| ui.toggle("", on));
    }
    let t = &mut ui.ctx.theme;
    [t.reduce_transparency, t.reduce_motion, t.increase_contrast, t.adaptive] = on;
}

/// How fast and how lively things move, as far as they do.
fn rhythm(ui: &mut Ui) {
    let t = &ui.ctx.theme;
    let (mut speed, mut bounce, calm) = (t.motion_speed, t.motion_bounce, t.reduce_motion);
    ui.reveal("rhythm", !calm, |ui| {
        ui.separator();
        ui.setting("Speed of motion", |ui| {
            ui.add(Slider::new("Speed of motion", &mut speed, 0.25..=2.0).width(180.0))
        });
        ui.separator();
        ui.setting("Bounce", |ui| {
            ui.add(Slider::new("Bounce", &mut bounce, 0.0..=1.6).width(180.0))
        });
    });
    (ui.ctx.theme.motion_speed, ui.ctx.theme.motion_bounce) = (speed, bounce);
}
