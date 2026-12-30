//! Where a guest without a phone writes a name, and gets a ticket.

use alovira::prelude::*;

/// What was written so far.
pub struct Counter {
    name: String,
    phone: String,
}

impl Default for Counter {
    fn default() -> Self {
        Self { name: "Khun Somsri".into(), phone: "000-123".into() }
    }
}

impl Counter {
    pub(super) fn ui(&mut self, ui: &mut Ui) {
        ui.heading("Counter");
        ui.secondary("For a screen that guests touch, without a keyboard.");
        Scroll::vertical().fade(8.0, 20.0).show(ui, |ui| {
            ui.stacking(&[Length::Fill(1.0), Length::Fixed(300.0)], |ui, i| match i {
                0 => {
                    ui.strong("Who is coming?");
                    ui.add(TextField::new("Name", &mut self.name));
                    let phone = MaskField::new("Phone", MaskField::THAI_PHONE, &mut self.phone);
                    ui.add(phone);
                    let full = MaskField::is_full(MaskField::THAI_PHONE, &self.phone);
                    ui.caption(if full { "Thank you" } else { "The lines come by themselves" });
                }
                _ => {
                    let text = format!("https://example.com/ticket/0042?name={}", self.name);
                    ui.row(|ui| {
                        ui.add(QrCode::new("Ticket", text).size(132.0));
                        ui.column(ui.available_width(), |ui| {
                            ui.strong("Row D, 5 and 6");
                            ui.caption("Rice and Rain, 19:00");
                        });
                    });
                    ui.add(Barcode::new("Number", "TICKET-0042").height(44.0));
                }
            });
            ui.space(8.0);
            let layouts = [KeyLayout::English, KeyLayout::Thai];
            let keys = ScreenKeyboard::new("Name", &mut self.name).layouts(&layouts);
            if ui.add(keys.max_length(30)).submitted(ui) {
                ui.toast_with(Icon::Check, "The ticket is printed");
            }
            ui.space(30.0);
        });
    }
}
