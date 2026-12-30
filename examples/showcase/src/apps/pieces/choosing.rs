//! What stands in forms: questions, names, emojis, weeks and trees.

use alovira::icons;
use alovira::prelude::*;

use super::plate::{LEMON, LILAC, Lies, MINT, PEACH, Plates, SKY, plate};

const PEOPLE: [&str; 5] = ["Anna", "Ben", "Chloe", "David", "Emma"];

pub struct Choosing {
    answers: Vec<Answer>,
    note: String,
    emojis: Vec<&'static str>,
    day: Date,
    place: Option<&'static str>,
}

impl Default for Choosing {
    fn default() -> Self {
        Self {
            answers: vec![Answer::One(1)],
            note: "Lunch at one, @Anna and @Ben?".into(),
            emojis: vec!["👍", "🎉", "❤️"],
            day: Date::new(2026, 7, 6).expect("a day that exists"),
            place: Some("Kitchen"),
        }
    }
}

impl Choosing {
    pub fn ui(&mut self, ui: &mut Ui, plates: Plates) {
        let places = plates.take(ui);
        let words = ("Questionnaire", "One question at a time, with the way to the end in sight.");
        plate(ui, places[0], (LILAC, Lies::Low(352.0)), words, |ui| self.questions(ui));
        let words = ("Mentions", "Write @ and choose a person.");
        plate(ui, places[1], (SKY, Lies::Low(128.0)), words, |ui| {
            let width = ui.available_width();
            let field = MentionField::new("Write a message", &mut self.note, &PEOPLE);
            ui.add(field.rows(2).width(width));
            let told = MentionField::named(&self.note, '@', &PEOPLE);
            let told: Vec<_> = told.into_iter().map(|i| PEOPLE[i]).collect();
            ui.caption(if told.is_empty() {
                "Tells nobody".into()
            } else {
                format!("Tells {}", told.join(" and "))
            });
        });
        let words = ("Emojis", "Click the face to add one.");
        plate(ui, places[2], (LEMON, Lies::Low(106.0)), words, |ui| {
            ui.label("We found a flat!");
            ui.space(6.0);
            let mut gone = None;
            ui.flow(self.emojis.len() + 1, |ui, i| {
                if let Some(emoji) = self.emojis.get(i) {
                    if ui.keyed(i, |ui| ui.button(*emoji)).inner.clicked() {
                        gone = Some(i);
                    }
                } else if let Some(emoji) = EmojiPicker::new("Add an emoji").show(ui) {
                    self.emojis.push(emoji);
                }
            });
            if let Some(i) = gone {
                self.emojis.remove(i);
            }
        });
        let words = ("Weeks and quarters", "For plans by the week, not by the day.");
        plate(ui, places[3], (MINT, Lies::Low(112.0)), words, |ui| {
            ui.add(WeekPicker::new("Week", &mut self.day));
            ui.add(QuarterPicker::new("Quarter", &mut self.day));
        });
        let words = ("Choose from a tree", "Rooms in floors, folders in folders.");
        plate(ui, places[4], (PEACH, Lies::Low(104.0)), words, |ui| {
            let width = ui.available_width();
            ui.caption("Where does the lamp go?");
            let label = self.place.unwrap_or("Choose a room");
            let rooms = TreeSelect::new("Room", label, &mut self.place).width(width).open();
            rooms.show(ui, |t| {
                t.branch("Down", Icon::Home, "Ground floor", |t| {
                    t.leaf("Kitchen", icons::STOVE, "Kitchen");
                    t.leaf("Living room", icons::SOFA, "Living room");
                });
                t.branch("Up", icons::STAIRS, "Upstairs", |t| {
                    t.leaf("Bedroom", icons::BED, "Bedroom");
                    t.leaf("Bathroom", icons::BATH, "Bathroom");
                });
            });
        });
    }

    fn questions(&mut self, ui: &mut Ui) {
        let questions = [
            Question::one("How did you get here?", &["By train", "By bike", "By car", "On foot"])
                .text("The way you took for most of it."),
            Question::many("What did you like?", &["The food", "The rooms", "The people"])
                .optional(),
            Question::words("What should we change?").optional(),
        ];
        if Questionnaire::new("Your stay", &questions, &mut self.answers).show(ui) {
            self.answers.clear();
            ui.toast_with(Icon::Check, "Answers sent");
        }
    }
}
