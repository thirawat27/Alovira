//! A conversation with an assistant that looks for a train. It answers by itself, without a network.

use alovira::icons;
use alovira::prelude::*;

use super::plate::{Lies, MINT, PEACH, Plates, SKY, plate};

pub struct Assistant {
    /// What was said, and whether the user said it.
    said: Vec<(String, bool)>,
    text: String,
    /// How high the field for a message was, which grows with its text.
    field: f32,
    bought: Option<bool>,
}

impl Default for Assistant {
    fn default() -> Self {
        let said = [
            ("Find me a train to Rome on Friday", true),
            (
                "**The 08:10 is the best one.** It needs an hour and a half and costs 39 €.\n\n\
                 - 08:10, direct, 39 €\n- 09:25, one change, 34 €\n- 11:10, direct, 52 €",
                false,
            ),
            ("Is there a seat at the window?", true),
            ("Yes, **seat 12A** is still free. It looks towards the hills.", false),
        ];
        let said = said.map(|(text, mine)| (text.into(), mine)).into();
        Self { said, text: String::new(), field: 110.0, bought: None }
    }
}

impl Assistant {
    pub fn ui(&mut self, ui: &mut Ui, plates: Plates) {
        let places = plates.take(ui);
        let words =
            ("Conversation", "Messages, answers that grow word by word, and a field to ask.");
        plate(ui, places[0], (SKY, Lies::Sheet), words, |ui| self.talk(ui));
        let words = ("Steps", "What the assistant did to find its answer.");
        plate(ui, places[1], (MINT, Lies::Low(168.0)), words, |ui| {
            let steps = [
                TraceStep::new("Read your question"),
                TraceStep::new("Looked at the timetable")
                    .icon(Icon::Search)
                    .detail("Florence to Rome, Friday"),
                TraceStep::new("Comparing prices").icon(icons::COINS).state(TraceState::Running),
                TraceStep::new("Choose a seat").state(TraceState::Waiting),
            ];
            ui.add(Trace::new("Steps", &steps));
        });
        let words = ("Permission", "It asks before it does something that counts.");
        plate(ui, places[2], (PEACH, Lies::Low(180.0)), words, |ui| self.permission(ui));
    }

    fn talk(&mut self, ui: &mut Ui) {
        let height = ui.available_height() - self.field;
        ChatList::new("Conversation").height(height).show(ui, |ui| {
            for (i, (text, mine)) in self.said.iter().enumerate() {
                ui.keyed(i, |ui| {
                    if *mine {
                        ui.add(ChatBubble::new(text.as_str()).mine());
                    } else {
                        ui.markdown(text.as_str());
                    }
                });
            }
        });
        let width = ui.available_width();
        let below = ui.column(width, |ui| {
            let input = ChatInput::new("Ask about your trip", &mut self.text);
            if input.show(ui) == Some(ChatEvent::Sent) {
                self.said.push((std::mem::take(&mut self.text), true));
                let answer = "This one only knows the way to Rome. Yours can ask a real model.";
                self.said.push((answer.into(), false));
            }
        });
        let field = below.rect.height() + ui.spacing;
        if (field - self.field).abs() > 0.5 {
            self.field = field;
            ui.ctx.request_repaint();
        }
    }

    fn permission(&mut self, ui: &mut Ui) {
        if let Some(yes) = self.bought {
            ui.space(34.0);
            ui.subheading(if yes { "Ticket bought" } else { "Nothing was bought" });
            if ui.button("Ask again").clicked() {
                self.bought = None;
            }
            return;
        }
        let ask = Approval::new("Buy this ticket?").text("Friday, 08:10, seat 12A");
        self.bought = ask.detail("39 € from your card").show(ui);
    }
}
