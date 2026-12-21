//! A form that tells what is missing before it can be sent.
//!
//! `cargo run --release -p alovira --example form`

use alovira::prelude::*;

const CITIES: [&str; 6] = ["Bangkok", "Chiang Mai", "Hat Yai", "Khon Kaen", "Phuket", "Rayong"];

struct Booking {
    name: String,
    mail: String,
    city: usize,
    days: (Date, Date),
    guests: u32,
    wishes: Vec<String>,
    agreed: bool,
    /// The user tried to send it, so what is missing is shown.
    tried: bool,
}

impl Booking {
    fn new() -> Self {
        // Minutes from Greenwich. This is the time in Thailand.
        let today = Date::today(7 * 60);
        Self {
            name: String::new(),
            mail: String::new(),
            city: 0,
            days: (today, today),
            guests: 2,
            wishes: Vec::new(),
            agreed: false,
            tried: false,
        }
    }

    /// What is wrong with a field, if anything.
    fn problems(&self) -> [Option<&'static str>; 3] {
        let (user, host) = self.mail.trim().split_once('@').unwrap_or_default();
        [
            self.name.trim().is_empty().then_some("Please write your name"),
            (user.is_empty() || !host.contains('.')).then_some("This is not an address"),
            (!self.agreed).then_some("Please agree to the rules"),
        ]
    }
}

/// A line below a field, once it is needed.
fn problem(ui: &mut Ui, text: Option<&str>) {
    if let Some(text) = text {
        ui.add(RichText::default().marked(text, Mark::color(Color::RED)));
    }
}

impl Program for Booking {
    fn ui(&mut self, ui: &mut Ui) {
        let problems = self.problems();
        let shown = problems.map(|p| p.filter(|_| self.tried));
        ui.scroll(|ui| {
            ui.padded(24.0, |ui| {
                ui.centered(460.0, |ui| {
                    ui.heading("Book a room");
                    let width = ui.available_width();
                    ui.add(TextField::new("Name", &mut self.name).icon(Icon::User).width(width));
                    problem(ui, shown[0]);
                    ui.add(TextField::new("E-mail", &mut self.mail).icon(Icon::Mail).width(width));
                    problem(ui, shown[1]);

                    ui.setting("City", |ui| {
                        ComboBox::new("City", &mut self.city, &CITIES).width(200.0).show(ui)
                    });
                    ui.setting("From and to", |ui| {
                        DateRangePicker::new("From and to", &mut self.days).show(ui)
                    });
                    ui.setting("Guests", |ui| {
                        ui.label(self.guests.to_string());
                        ui.stepper("Guests", &mut self.guests, 1..=8)
                    });
                    ui.add(TagField::new("Add a wish", &mut self.wishes));

                    ui.markdown("Rooms are free until **noon**. Animals are *welcome*.");
                    ui.checkbox("I follow the rules of the house", &mut self.agreed);
                    problem(ui, shown[2]);

                    if ui.prominent_button("Send").clicked() {
                        self.tried = true;
                        if problems.iter().all(Option::is_none) {
                            ui.toast_with(Icon::Check, format!("Thank you, {}", self.name.trim()));
                            *self = Self::new();
                        }
                    }
                });
            });
        });
    }
}

fn main() -> Result<(), Error> {
    App::new("Booking").size(560.0, 680.0).run_program(Booking::new())
}
