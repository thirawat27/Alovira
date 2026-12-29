//! The sign in the window of the bakery, which shows what can be done with text.

use alovira::FontFeature;
use alovira::prelude::*;

const ALIGNS: [(&str, TextAlign); 4] = [
    ("Left", TextAlign::Start),
    ("Middle", TextAlign::Center),
    ("Right", TextAlign::End),
    ("Edges", TextAlign::Justify),
];

const WEIGHTS: [(&str, Weight); 4] = [
    ("Light", Weight::Light),
    ("Regular", Weight::Regular),
    ("Bold", Weight::Bold),
    ("Black", Weight::Black),
];

const TEXT: &str = "Our bread needs a night to rise, an hour to bake, and about four minutes to be gone. \
Come early, bring a bag, and tell us how it was. ขนมปังอบใหม่ทุกเช้า";

/// The sign.
pub struct Sign {
    title: String,
    font: Option<String>,
    size: f32,
    spacing: f32,
    height: f32,
    weight: usize,
    align: usize,
    italic: bool,
}

impl Default for Sign {
    fn default() -> Self {
        Self {
            title: "Fresh since four".into(),
            font: None,
            size: 38.0,
            spacing: 0.0,
            height: 1.4,
            weight: 2,
            align: 1,
            italic: false,
        }
    }
}

impl Sign {
    /// Shows the sign and what it is made of.
    pub fn ui(&mut self, ui: &mut Ui) {
        ui.heading("Window sign");
        ui.stacking(&[Length::Fill(1.5), Length::Fill(1.0)], |ui, i| {
            if i == 0 { self.show(ui) } else { self.choices(ui) }
        });
        ui.strong("What fonts can do");
        ui.tiles(210.0, 4, |ui, i| {
            let (s, large) = (ui.surface, TextStyle::new(20.0));
            match i {
                0 => {
                    ui.secondary("Small and raised");
                    let text = RichText::new("E = mc").marked("2", Mark::SUPERSCRIPT).push(", H");
                    text.marked("2", Mark::SUBSCRIPT).push("O").style(large).show(ui);
                }
                1 => {
                    ui.secondary("Digits of one width");
                    for price in ["111.10", "808.48"] {
                        let digits = large.features(&[FontFeature::TABULAR_DIGITS]);
                        ui.text(price, &digits, s.text());
                    }
                }
                2 => {
                    ui.secondary("Room between letters");
                    ui.text("OPEN", &large.letter_spacing(0.35), s.text());
                }
                _ => {
                    ui.secondary("Goes past when it is long");
                    let news = "Closed on Mondays, open on every other day, and late on Fridays.";
                    ui.add(Marquee::new(news).style(large));
                }
            }
        });
    }

    fn show(&self, ui: &mut Ui) {
        ui.card(|ui| {
            ui.spacing = 10.0;
            let ink = ui.surface.text();
            let font = self.font.as_deref().map(Font::named);
            let dressed = |style: TextStyle| match font {
                Some(font) => style.font(font),
                None => style,
            };
            let (align, weight) = (ALIGNS[self.align].1, WEIGHTS[self.weight].1);
            let title = dressed(TextStyle::new(self.size)).weight(weight).align(align);
            let title = title.letter_spacing(self.spacing);
            let title = if self.italic { title.italic() } else { title };
            ui.text(&self.title, &title, ink);
            let text = dressed(ui.ctx.theme.body()).align(align).line_height(self.height);
            ui.text(TEXT, &text, ink);
        });
    }

    fn choices(&mut self, ui: &mut Ui) {
        ui.spacing = 10.0;
        ui.text_field("Title", &mut self.title);
        ui.add(FontPicker::new("Font", &mut self.font));
        ui.segmented(&mut self.align, &ALIGNS.map(|a| a.0));
        ui.segmented(&mut self.weight, &WEIGHTS.map(|w| w.0));
        let sliders = [
            ("Size", &mut self.size, 16.0..=64.0),
            ("Between letters", &mut self.spacing, -0.05..=0.5),
            ("Height of a line", &mut self.height, 0.9..=2.4),
        ];
        for (name, value, range) in sliders {
            ui.row_centered(|ui| {
                ui.column(112.0, |ui| ui.label(name));
                ui.slider(name, value, range);
            });
        }
        ui.toggle("Italic", &mut self.italic);
    }
}
