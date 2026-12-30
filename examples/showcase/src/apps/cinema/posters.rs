//! Pictures of the films, and the part of them that is printed.

use alovira::prelude::*;

/// Width by height of what is printed.
const SHAPES: [(&str, Option<f32>); 4] =
    [("Free", None), ("Square", Some(1.0)), ("Poster", Some(0.7)), ("Banner", Some(2.5))];
const PICTURE: Vec2 = vec2(480.0, 480.0);

/// The chosen picture and its part.
pub struct Posters {
    open: usize,
    shape: usize,
    round: bool,
    part: Rect,
}

impl Default for Posters {
    fn default() -> Self {
        Self { open: 3, shape: 2, round: false, part: rect(0.3, 0.12, 0.49, 0.7) }
    }
}

impl Posters {
    pub(super) fn ui(&mut self, ui: &mut Ui, covers: &[ImageId]) {
        ui.heading("Posters");
        ui.secondary("Pull the part that is printed at its corners, or move it.");
        Scroll::vertical().fade(8.0, 20.0).show(ui, |ui| {
            let Some(image) = covers.get(self.open).copied() else { return };
            ui.stacking(&[Length::Fill(1.0), Length::Fixed(260.0)], |ui, i| {
                if i == 0 {
                    let crop = Crop::new("Poster", image, PICTURE, &mut self.part).height(440.0);
                    let crop = match SHAPES[self.shape].1 {
                        Some(ratio) => crop.ratio(ratio),
                        None => crop,
                    };
                    ui.add(if self.round { crop.round() } else { crop });
                    return;
                }
                let names = SHAPES.map(|s| s.0);
                ui.add(ComboBox::new("Shape", &mut self.shape, &names).width(200.0));
                ui.add(Toggle::new("Round", &mut self.round));
                let [_, _, width, height] = Crop::pixels(self.part, PICTURE);
                ui.caption(&format!("{width} × {height} pixels"));
                ui.space(6.0);
                Masonry::new("Pictures", 76.0).gap(8.0).show(ui, covers.len(), |ui, i| {
                    let wide = ui.available_width();
                    let height = wide * [1.0, 1.4, 0.8, 1.2][i % 4];
                    let id = ui.name(("picture", i));
                    let r = ui.allocate_response(id, vec2(wide, height), Sense::Click);
                    let part = rect(0.0, 0.0, (wide / height).min(1.0), (height / wide).min(1.0));
                    ui.painter().image_part(r.rect, 10.0, covers[i], part, Color::WHITE);
                    if self.open == i {
                        let accent = ui.ctx.theme.accent;
                        ui.painter().stroke(r.rect.expand(2.0), 12.0, 2.0, accent);
                    }
                    if r.clicked {
                        self.open = i;
                    }
                });
            });
            ui.space(30.0);
        });
    }
}
