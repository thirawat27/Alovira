//! What the boxes and the till of the bakery look like.

use alovira::icons;
use alovira::prelude::*;

/// The looks.
pub struct Looks {
    icon: Icon,
    colors: Vec<(f32, Color)>,
    curve: [f32; 4],
    amount: String,
    password: String,
    keys: Option<Shortcut>,
}

impl Default for Looks {
    fn default() -> Self {
        Self {
            icon: icons::BREAD,
            colors: vec![
                (0.0, Color::hex(0xF6D9A8)),
                (0.55, Color::hex(0xD9814A)),
                (1.0, Color::hex(0x7A3B2E)),
            ],
            curve: [0.3, 1.35, 0.5, 1.0],
            amount: "12.5".into(),
            password: "flour4ever".into(),
            keys: Some(Shortcut::command(alovira::input::Key::Char('b'))),
        }
    }
}

impl Looks {
    /// Shows the page.
    pub fn ui(&mut self, ui: &mut Ui) {
        if self.keys.is_some_and(|keys| keys.is_pressed(ui)) {
            ui.toast_with(self.icon, "A new box, please");
        }
        ui.heading("Looks");
        ui.tiles(280.0, 3, |ui, i| match i {
            0 => self.bake_box(ui),
            1 => self.motion(ui),
            _ => self.till(ui),
        });
    }

    fn bake_box(&mut self, ui: &mut Ui) {
        ui.strong("The box");
        let place = ui.allocate(vec2(ui.available_width(), 120.0));
        let corners = ui.ctx.theme.corners(18.0, place.size());
        let color = |at| GradientEditor::color_at(&self.colors, at);
        ui.painter().fill(place, corners, Paint::diagonal(color(0.1), color(0.9)));
        let ink = color(0.5).contrasting();
        ui.painter().icon(place.center(), 56.0, self.icon, ink);
        ui.add(GradientEditor::new("Colors of the box", &mut self.colors));
        ui.row(|ui| {
            ui.add(IconPicker::new("Picture on the box", &mut self.icon, icons::ALL));
            ui.secondary("Picture on the box");
        });
    }

    fn motion(&mut self, ui: &mut Ui) {
        ui.strong("How the lid opens");
        ui.add(CurveEditor::new("How the lid opens", &mut self.curve).size(200.0));
        let [a, b, c, d] = self.curve;
        ui.secondary(format!("{a:.2}, {b:.2}, {c:.2}, {d:.2}"));
    }

    fn till(&mut self, ui: &mut Ui) {
        ui.strong("The till");
        let amount = if self.amount.is_empty() { "0" } else { &self.amount };
        ui.text(&format!("฿{amount}"), &ui.ctx.theme.heading(30.0), ui.surface.text());
        ui.add(NumberPad::new("Amount", &mut self.amount).decimals(2).max_length(9));
        ui.add(TextField::new("Password of the till", &mut self.password).password());
        ui.add(StrengthMeter::new("Strength", &self.password));
        ui.row(|ui| {
            ui.secondary("Order a box with");
            ui.add(ShortcutField::new("Order a box with", &mut self.keys).width(130.0));
        });
    }
}
