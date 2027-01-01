//! A photo editor with floating tools.

use alovira::prelude::*;

use crate::shell::DOCK;

#[derive(Clone, Copy)]
struct Photo {
    cover: usize,
    favorite: bool,
    light: f32,
    strength: f32,
    tint: Color,
    round: f32,
    frame: bool,
    tilt: f32,
    zoom: f32,
}

/// The app.
pub struct Photos {
    photos: Vec<Photo>,
    open: usize,
    adjust: bool,
    filters: bool,
    deleting: bool,
}

impl Default for Photos {
    fn default() -> Self {
        let photo = |cover| Photo {
            cover,
            favorite: cover % 3 == 0,
            light: 0.0,
            strength: 0.0,
            tint: Color::ORANGE,
            round: 18.0,
            frame: false,
            tilt: 0.0,
            zoom: 1.0,
        };
        let photos = (0..12).map(photo).collect();
        Self { photos, open: 1, adjust: true, filters: true, deleting: false }
    }
}

impl Photos {
    /// Hides the small windows.
    pub fn close_tools(&mut self) {
        (self.adjust, self.filters) = (false, false);
    }

    /// Shows the app.
    pub fn ui(&mut self, ui: &mut Ui, covers: &[ImageId]) {
        let area = ui.area();
        let room = Insets { left: 24.0, top: 20.0, right: 24.0, bottom: DOCK - 16.0 };
        ui.padded(room, |ui| {
            ui.spacing = 14.0;
            self.tools(ui);
            let room = vec2(ui.available_width(), ui.available_height() - 112.0);
            let room = room.max(vec2(80.0, 80.0));
            match self.photos.get(self.open) {
                Some(p) => {
                    ui.transformed(Transform::turn(p.tilt).scaled(p.zoom), |ui| {
                        let place = ui.allocate(room);
                        draw(ui, p, place, covers);
                    });
                }
                None => {
                    ui.allocate(room);
                    ui.secondary("No pictures are left.");
                }
            }
            self.strip(ui, covers);
        });
        self.windows(ui, area);

        let buttons = ["Cancel", "Delete"];
        let text = "It is removed from all of your devices.";
        let answer = ui.alert(&mut self.deleting, "Delete Picture?", text, &buttons);
        if answer == Some(1) && self.open < self.photos.len() {
            self.photos.remove(self.open);
            self.open = self.open.min(self.photos.len().saturating_sub(1));
            ui.toast_with(Icon::Trash, "Picture deleted");
        }
    }

    fn tools(&mut self, ui: &mut Ui) {
        ui.row(|ui| {
            ui.heading("Photos");
            let ways = [
                (Icon::Mail, Color::BLUE),
                (Icon::Chat, Color::GREEN),
                (Icon::Link, Color::ORANGE),
            ];
            if let Some(i) = ui.split_button(Icon::Share, &ways) {
                ui.toast_with(ways[i].0, "Shared");
            }
            ui.row_right(|ui| {
                let count = self.photos.len();
                let Some(photo) = self.photos.get_mut(self.open) else { return };
                MenuButton::icon_only(Icon::More).show(ui, |ui| {
                    ui.item("Duplicate");
                    MenuItem::new("Export").icon(Icon::Download).submenu(ui, |ui| {
                        for kind in ["As JPEG", "As PNG", "As PDF"] {
                            if ui.item(kind).clicked() {
                                ui.toast_with(Icon::Download, "Exported");
                            }
                        }
                    });
                    let reset = MenuItem::new("Undo All Changes").icon(Icon::Refresh);
                    if ui.add(reset).clicked() {
                        (photo.light, photo.strength, photo.frame) = (0.0, 0.0, false);
                        (photo.tilt, photo.zoom) = (0.0, 1.0);
                    }
                    ui.separator();
                    let show = MenuItem::new("Show Adjust").checked(self.adjust).keep_open();
                    self.adjust ^= ui.add(show).clicked();
                    let show = MenuItem::new("Show Filters").checked(self.filters).keep_open();
                    self.filters ^= ui.add(show).clicked();
                    ui.separator();
                    let delete = MenuItem::new("Delete").icon(Icon::Trash).destructive();
                    self.deleting |= ui.add(delete).clicked();
                });
                let heart = Button::icon_only(Icon::Heart).selected(photo.favorite);
                photo.favorite ^= ui.add(heart).tooltip(ui, "Favorite").clicked();
                let steps = [(Icon::ChevronLeft, "Previous"), (Icon::ChevronRight, "Next")];
                match ui.button_group(&steps) {
                    Some(0) => self.open = (self.open + count - 1) % count,
                    Some(_) => self.open = (self.open + 1) % count,
                    None => {}
                }
            });
        });
    }

    fn strip(&mut self, ui: &mut Ui, covers: &[ImageId]) {
        let strip = Scroll::horizontal().id("strip").height(96.0).fade_sides(28.0, 28.0);
        strip.show(ui, |ui| {
            ui.spacing = 10.0;
            for (i, p) in self.photos.iter().enumerate() {
                let id = ui.name(("picture", i));
                let r = ui.allocate_response(id, vec2(76.0, 76.0), Sense::Click);
                ui.focusable(&r);
                let on = ui.ctx.animate(id, f32::from(u8::from(i == self.open)), Motion::SMOOTH);
                let place = r.rect.expand(4.0 * on);
                draw(ui, &Photo { round: 12.0, ..*p }, place, covers);
                let accent = ui.ctx.theme.accent.fade(on.clamp(0.0, 1.0));
                ui.painter().stroke(place.expand(3.0), 15.0, 2.5, accent);
                if p.favorite {
                    let at = place.max - vec2(14.0, 14.0);
                    ui.painter().icon(at, 14.0, Icon::Heart, Color::WHITE);
                }
                if r.clicked {
                    self.open = i;
                }
            }
        });
    }

    fn windows(&mut self, ui: &mut Ui, area: Rect) {
        let Some(photo) = self.photos.get_mut(self.open) else { return };
        let at = vec2(area.max.x - 326.0, area.min.y + 84.0);
        Window::new("Adjust").position(at).width(300.0).open(&mut self.adjust).show(ui, |ui| {
            ui.caption("Light");
            ui.slider("Light", &mut photo.light, -1.0..=1.0);
            ui.caption("Corners");
            ui.add(Slider::new("Corners", &mut photo.round, 0.0..=120.0).tint(Color::PURPLE));
            ui.caption("Tilt");
            ui.slider("Tilt", &mut photo.tilt, -0.4..=0.4);
            ui.caption("Size");
            ui.slider("Size", &mut photo.zoom, 0.3..=1.3);
            ui.toggle("Frame", &mut photo.frame);
        });
        let at = vec2(area.min.x + 30.0, area.min.y + 120.0);
        Window::new("Filters").position(at).width(236.0).open(&mut self.filters).show(ui, |ui| {
            const TINTS: [Color; 4] = [Color::RED, Color::ORANGE, Color::TEAL, Color::INDIGO];
            ui.grid(4, 8.0, |ui, i| {
                if ui.add(Button::icon_only(Icon::Drop).tint(TINTS[i])).clicked() {
                    photo.tint = TINTS[i];
                    photo.strength = photo.strength.max(0.35);
                }
            });
            ui.setting("Color", |ui| {
                ui.add(ColorPicker::new("Color", &mut photo.tint).palette(&TINTS).hex_field())
            });
            ui.caption("Strength");
            ui.add(Slider::new("Strength", &mut photo.strength, 0.0..=1.0).tint(photo.tint));
        });
    }
}

fn draw(ui: &mut Ui, p: &Photo, place: Rect, covers: &[ImageId]) {
    let Some(image) = covers.get(p.cover) else { return };
    let r = Rect::from_center_size(place.center(), Vec2::splat(place.width().min(place.height())));
    let mut painter = ui.painter();
    if p.frame {
        painter.shadow(r.translate(vec2(0.0, 6.0)), p.round, 20.0, Color::BLACK.alpha(0.25));
        painter.fill(r, p.round, Color::WHITE);
    }
    let r = if p.frame { r.shrink(r.width() * 0.05) } else { r };
    painter.image(r, p.round, *image);
    let light = if p.light > 0.0 { Color::WHITE } else { Color::BLACK };
    painter.fill(r, p.round, light.alpha(0.6 * p.light.abs()));
    painter.fill(r, p.round, p.tint.alpha(0.6 * p.strength));
}
