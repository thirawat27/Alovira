//! A music player: one record is playing, the others wait on a shelf.

use std::time::Duration;

use alovira::context::Order;
use alovira::prelude::*;
use alovira::{AccessNode, Role, Surface};

use crate::shell::DOCK;

const RECORDS: [(&str, &str); 10] = [
    ("Monsoon Radio", "Sala Blue"),
    ("Kite Season", "Pran and the Wind"),
    ("Canal Houses", "Moonsoi"),
    ("Nine Evenings", "Chao Nam"),
    ("Umbrella Street", "Orn"),
    ("Tin Roof", "The Klongs"),
    ("Mango Hours", "Fah Sai"),
    ("Temple Cats", "Ten Baht"),
    ("Blue Tuk-Tuk", "Soi Nine"),
    ("Letters on Leaves", "Lamai"),
];
const LENGTH: f64 = 210.0;

/// The app.
pub struct Music {
    playing: usize,
    /// When the song would have begun, while it plays.
    started: Option<f64>,
    position: f64,
    volume: f32,
    loved: [bool; RECORDS.len()],
    /// What plays next: a number of its own, and the record.
    queue: Vec<(u32, usize)>,
    queued: u32,
}

impl Default for Music {
    fn default() -> Self {
        let loved = std::array::from_fn(|i| i % 4 == 1);
        Self {
            playing: 1,
            started: None,
            position: 42.0,
            volume: 0.6,
            loved,
            queue: Vec::new(),
            queued: 0,
        }
    }
}

fn time(seconds: f64) -> String {
    format!("{}:{:02}", seconds as u64 / 60, seconds as u64 % 60)
}

impl Music {
    /// Shows the app.
    pub fn ui(&mut self, ui: &mut Ui, covers: &[ImageId]) {
        let now = ui.ctx.time();
        if let Some(t) = self.started {
            self.position = now - t;
            if self.position >= LENGTH {
                self.next(now);
            }
            // The time changes once a second, so there is nothing to draw in between.
            let wait = 1.0 - self.position.fract();
            ui.ctx.request_repaint_after(Duration::from_secs_f64(wait.max(0.01)));
        }
        let height = ui.area().height();
        Scroll::vertical().insets(28.0, DOCK).show(ui, |ui| {
            ui.padded((32.0, 0.0), |ui| {
                let size = (height - DOCK - 300.0).clamp(170.0, 380.0);
                ui.row(|ui| {
                    ui.spacing = 34.0;
                    let place = ui.allocate(Vec2::splat(size));
                    if let Some(image) = covers.get(self.playing) {
                        // A cover that flies brings its own shadow.
                        if !ui.ctx.is_morphing(("cover", self.playing)) {
                            let shade = place.translate(vec2(0.0, 10.0));
                            ui.painter().shadow(shade, 20.0, 30.0, Color::BLACK.alpha(0.22));
                        }
                        cover(ui, self.playing, "playing", place, 20.0, *image);
                    }
                    let width = ui.available_width().clamp(120.0, 460.0);
                    ui.column(width, |ui| {
                        self.controls(ui);
                        self.up_next(ui, covers);
                    });
                });
                ui.space(26.0);
                ui.subheading("On the shelf");
                self.shelf(ui, covers);
            });
        });
    }

    fn play(&mut self, record: usize, now: f64) {
        (self.playing, self.started, self.position) = (record, Some(now), 0.0);
    }

    fn next(&mut self, now: f64) {
        let queued = (!self.queue.is_empty()).then(|| self.queue.remove(0).1);
        self.play(queued.unwrap_or((self.playing + 1) % RECORDS.len()), now);
    }

    fn add_to_queue(&mut self, record: usize) {
        self.queue.push((self.queued, record));
        self.queued += 1;
    }

    /// The records that wait for their turn.
    fn up_next(&mut self, ui: &mut Ui, covers: &[ImageId]) {
        let mut gone = None;
        ui.reveal("up next", !self.queue.is_empty(), |ui| {
            ui.space(8.0);
            ui.strong("Up next");
        });
        ui.spacing = 6.0;
        ui.list(
            "queue",
            &self.queue,
            |q| q.0,
            |ui, (n, record)| {
                let (title, artist) = RECORDS[*record];
                let place = ui.allocate(vec2(ui.available_width(), 44.0));
                let (fill, ink, soft) =
                    (ui.surface.fill(), ui.surface.text(), ui.surface.secondary());
                let body = ui.ctx.theme.body().max_lines(1);
                let width = Some((place.width() - 100.0).max(20.0));
                let title_text = ui.layout_text(title, &body.weight(Weight::Semibold), width);
                let artist = ui.layout_text(artist, &ui.ctx.theme.caption().max_lines(1), width);
                let mut painter = ui.painter();
                painter.fill(place, 12.0, fill);
                let picture = Rect::from_min_size(place.min + vec2(6.0, 6.0), Vec2::splat(32.0));
                if let Some(image) = covers.get(*record) {
                    painter.image(picture, 8.0, *image);
                }
                painter.text(place.min + vec2(48.0, 5.0), &title_text, ink);
                painter.text(place.min + vec2(48.0, 23.0), &artist, soft);
                let id = ui.name("queued");
                ui.describe(|| AccessNode::new(id, Role::ListItem, place, title));
                let end = rect(place.max.x - 40.0, place.min.y + 6.0, 32.0, 32.0);
                ui.at(id.with("remove"), end, |ui| {
                    let remove = Button::icon_only(Icon::Close).small().plain();
                    if ui.add(remove).tooltip(ui, "Do not play").clicked() {
                        gone = Some(*n);
                    }
                });
            },
        );
        self.queue.retain(|q| Some(q.0) != gone);
    }

    fn controls(&mut self, ui: &mut Ui) {
        let now = ui.ctx.time();
        let width = ui.available_width();
        let (title, artist) = RECORDS[self.playing];
        ui.spacing = 10.0;
        ui.heading(title);
        ui.secondary(artist);
        ui.space(8.0);
        let mut at = self.position;
        if ui.add(Slider::new("Position", &mut at, 0.0..=LENGTH).width(width)).changed() {
            self.position = at;
            self.started = self.started.map(|_| now - at);
        }
        ui.row(|ui| {
            ui.caption(time(at));
            ui.row_right(|ui| ui.caption(format!("-{}", time(LENGTH - at))));
        });
        ui.row(|ui| {
            ui.spacing = 12.0;
            let n = RECORDS.len();
            if ui.icon_button(Icon::Backward).clicked() {
                self.play((self.playing + n - 1) % n, now);
            }
            let icon = if self.started.is_some() { Icon::Pause } else { Icon::Play };
            if ui.add(Button::icon_only(icon).prominent().large().id("play")).clicked() {
                self.started = if self.started.is_some() { None } else { Some(now - at) };
            }
            if ui.icon_button(Icon::Forward).clicked() {
                self.next(now);
            }
            let loved = &mut self.loved[self.playing];
            let heart = Button::icon_only(Icon::Heart).selected(*loved);
            *loved ^= ui.add(heart).tooltip(ui, "Love this song").clicked();
        });
        ui.row(|ui| {
            let ink = ui.surface.secondary();
            let icon = ui.allocate(Vec2::splat(20.0));
            ui.painter().icon(icon.center(), 18.0, Icon::Speaker, ink);
            let width = (width - 30.0).min(220.0);
            ui.add(Slider::new("Volume", &mut self.volume, 0.0..=1.0).width(width));
        });
    }

    fn shelf(&mut self, ui: &mut Ui, covers: &[ImageId]) {
        const SIZE: f32 = 124.0;
        let shelf = Scroll::horizontal().id("shelf").height(SIZE + 66.0).fade_sides(24.0, 24.0);
        shelf.show(ui, |ui| {
            ui.spacing = 18.0;
            for (i, image) in covers.iter().enumerate() {
                let (title, artist) = RECORDS[i];
                ui.keyed(i, |ui| {
                    ui.column(SIZE, |ui| {
                        ui.spacing = 3.0;
                        let id = ui.name("record");
                        let r = ui.allocate_response(id, Vec2::splat(SIZE), Sense::Click);
                        ui.focusable(&r);
                        ui.describe(|| AccessNode::new(id, Role::Button, r.rect, title));
                        if i == self.playing {
                            // Its place stays free until it comes back.
                            let line = ui.surface.separator();
                            ui.painter().stroke(r.rect, 14.0, 1.5, line);
                        } else {
                            cover(ui, i, "shelf", r.rect, 14.0, *image);
                            if r.hovered {
                                ui.ctx.set_cursor(Cursor::Hand);
                            }
                            if r.clicked {
                                self.play(i, ui.ctx.time());
                            }
                        }
                        ui.focus_ring(id, r.rect, 14.0);
                        r.context_menu(ui, |ui| {
                            if ui.add(MenuItem::new("Play later").icon(Icon::Plus)).clicked() {
                                self.add_to_queue(i);
                            }
                        });
                        if i != self.playing
                            && ui.ctx.input.pointer.is_some_and(|p| r.rect.contains(p))
                        {
                            let corner = vec2(r.rect.max.x - 38.0, r.rect.min.y + 8.0);
                            let corner = Rect::from_min_size(corner, Vec2::splat(30.0));
                            ui.at(id.with("later"), corner, |ui| {
                                let later = Button::icon_only(Icon::Plus).small();
                                if ui.add(later).tooltip(ui, "Play later").clicked() {
                                    self.add_to_queue(i);
                                }
                            });
                        }
                        ui.space(4.0);
                        let (ink, soft) = (ui.surface.text(), ui.surface.secondary());
                        let body = ui.ctx.theme.body().max_lines(1);
                        ui.text(title, &body.weight(Weight::Semibold), ink);
                        ui.text(artist, &ui.ctx.theme.caption().max_lines(1), soft);
                    });
                });
            }
        });
    }
}

/// Draws a cover, which flies over the page while it is on its way to another place.
fn cover(ui: &mut Ui, i: usize, view: &str, place: Rect, corners: f32, image: ImageId) {
    let now = ui.ctx.morph(("cover", i), view, place);
    if !ui.ctx.is_morphing(("cover", i)) {
        ui.painter().image(place, corners, image);
        return;
    }
    let left = now.center().distance(place.center()) + (now.size() - place.size()).length();
    let lift = (left / 60.0).min(1.0);
    let id = Id::new(("flying cover", i));
    ui.layer(Order::Content, id, now, Surface::glass(0.0), |ui| {
        let shadow = now.translate(vec2(0.0, 8.0 * lift));
        ui.painter().shadow(shadow, corners, 24.0, Color::BLACK.alpha(0.25 * lift));
        ui.painter().image(now, corners, image);
    });
}
