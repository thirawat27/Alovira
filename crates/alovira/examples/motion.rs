//! A list whose items come and go, motion with a time of its own, and the rhythm of the theme.
//!
//! `cargo run --release -p alovira --example motion`

use alovira::prelude::*;

/// Rises to its place, one after the other.
fn entrance(i: usize) -> Track<f32> {
    Track::new(0.0).delay(0.07 * i as f32).to(1.0, 0.45, Easing::OVERSHOOT)
}

struct Song {
    id: u32,
    name: &'static str,
    color: Color,
    liked: bool,
}

struct Player {
    songs: Vec<Song>,
    added: u32,
    details: bool,
}

const NAMES: [(&str, Color); 5] = [
    ("Morning Tide", Color::TEAL),
    ("Paper Lanterns", Color::ORANGE),
    ("Slow Orbit", Color::INDIGO),
    ("เพลงของสายฝนที่ตกลงมาตลอดทั้งคืนในเมืองเล็กริมทะเล", Color::BLUE),
    ("Velvet Static", Color::PINK),
];

impl Default for Player {
    fn default() -> Self {
        let mut player = Self { songs: Vec::new(), added: 0, details: false };
        (0..3).for_each(|_| player.add());
        player
    }
}

impl Player {
    fn add(&mut self) {
        let (name, color) = NAMES[self.added as usize % NAMES.len()];
        self.songs.insert(0, Song { id: self.added, name, color, liked: false });
        self.added += 1;
    }

    fn ui(&mut self, ui: &mut Ui) {
        Scroll::vertical().insets(24.0, 24.0).show(ui, |ui| {
            ui.centered(420.0, |ui| ui.padded((20.0, 0.0), |ui| self.page(ui)));
        });
    }

    fn page(&mut self, ui: &mut Ui) {
        ui.row(|ui| {
            equalizer(ui);
            ui.heading("Up next");
        });
        ui.row(|ui| {
            if ui.button("Add").clicked() {
                self.add();
            }
            if ui.button("Turn around").clicked() {
                self.songs.reverse();
            }
            if ui.button("Bars again").clicked() {
                (0..5).for_each(|i| ui.ctx.replay(Id::new(("bar", i))));
            }
        });
        let mut gone = None;
        ui.list(
            "songs",
            &mut self.songs,
            |s| s.id,
            |ui, song| {
                if row(ui, song) {
                    gone = Some(song.id);
                }
            },
        );
        self.songs.retain(|s| Some(s.id) != gone);
        ui.collapsible("empty", self.songs.is_empty(), |ui| ui.secondary("Nothing to play."));

        ui.toggle("Rhythm of the window", &mut self.details);
        ui.collapsible("rhythm", self.details, |ui| {
            let theme = &ui.ctx.theme;
            let (mut speed, mut bounce) = (theme.motion_speed, theme.motion_bounce);
            let mut calm = theme.reduce_motion;
            ui.secondary("Speed");
            ui.slider("Speed", &mut speed, 0.25..=3.0);
            ui.secondary("Bounce");
            ui.slider("Bounce", &mut bounce, 0.0..=1.6);
            ui.toggle("Reduce motion", &mut calm);
            let theme = &mut ui.ctx.theme;
            (theme.motion_speed, theme.motion_bounce, theme.reduce_motion) = (speed, bounce, calm);
        });
    }
}

/// Five bars that rise when they are shown for the first time.
fn equalizer(ui: &mut Ui) {
    let place = ui.allocate(vec2(38.0, 30.0));
    for (i, height) in [0.45, 0.8, 1.0, 0.6, 0.3].into_iter().enumerate() {
        let rise = ui.ctx.play(Id::new(("bar", i)), &entrance(i));
        let size = vec2(5.0, (place.height() * height * rise).max(5.0));
        let min = vec2(place.min.x + 8.0 * i as f32, place.max.y - size.y);
        let accent = ui.ctx.theme.accent;
        ui.painter().fill(Rect::from_min_size(min, size), Corners::Capsule, accent);
    }
}

/// Returns whether the song should go.
fn row(ui: &mut Ui, song: &mut Song) -> bool {
    let place = ui.allocate(vec2(ui.available_width(), 48.0));
    let id = ui.name("song");
    let goal = if song.liked { song.color } else { ui.surface.fill() };
    let paper = ui.ctx.animate_color(id.with("paper"), goal, Motion::SMOOTH);
    ui.painter().fill(place, 14.0, paper);
    let mut go = false;
    ui.at(id, place.expand(-6.0), |ui| {
        ui.row_right(|ui| {
            let icon = if song.liked { Icon::Heart } else { Icon::Star };
            song.liked ^= ui.icon_button(icon).tooltip(ui, "Like").clicked();
            go = ui.icon_button(Icon::Close).tooltip(ui, "Remove").clicked();
        });
    });
    let ink = if song.liked { song.color.contrasting() } else { ui.surface.text() };
    let style = ui.ctx.theme.body().max_lines(1);
    let name = ui.layout_text(song.name, &style, Some((place.width() - 116.0).max(20.0)));
    let at = vec2(place.min.x + 14.0, place.center().y - name.size.y * 0.5);
    ui.painter().text(at, &name, ink);
    go
}

fn main() -> Result<(), Error> {
    let mut player = Player::default();
    App::new("Motion").size(520.0, 620.0).run(move |ui| player.ui(ui))
}
