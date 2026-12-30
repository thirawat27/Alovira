//! What large programs have: data to look into, a terminal, and bars above and below a page.

use alovira::icons;
use alovira::prelude::*;

use super::plate::{Lies, MINT, PEACH, Plates, SKY, plate};

const ORDER: &str = r#"{
  "order": 5120,
  "paid": true,
  "customer": { "name": "Emma Stone", "city": "Oslo" },
  "items": [
    { "name": "Desk lamp", "price": 49.5, "count": 1 },
    { "name": "Bulb", "price": 6.0, "count": 3 }
  ]
}"#;

pub struct Tools {
    path: String,
    terminal: Terminal,
    line: String,
    bold: bool,
    italic: bool,
    saved: bool,
    text: String,
}

const PROMPT: &str = "\x1B[32m~/shop\x1B[0m \x1B[1m$\x1B[0m ";

impl Default for Tools {
    fn default() -> Self {
        let mut terminal = Terminal::new();
        terminal.write(PROMPT);
        terminal.write("cargo test\r\n");
        terminal.write("   \x1B[1;32mCompiling\x1B[0m shop v1.4.0\r\n");
        terminal
            .write("test basket ... \x1B[32mok\x1B[0m\r\ntest refund ... \x1B[32mok\x1B[0m\r\n");
        terminal.write(PROMPT);
        Self {
            path: "$.items[0].name".into(),
            terminal,
            line: String::new(),
            bold: true,
            italic: false,
            saved: true,
            text: "Dear Emma, your lamp is on its way.".into(),
        }
    }
}

impl Tools {
    pub fn ui(&mut self, ui: &mut Ui, plates: Plates) {
        let places = plates.take(ui);
        let words = ("JSON", "Fold it open, and click a line to get the way to it.");
        plate(ui, places[0], (MINT, Lies::Sheet), words, |ui| {
            let height = ui.available_height() - 46.0;
            if let Some(path) = JsonView::new("Order", ORDER).open(3).height(height).show(ui) {
                self.path = path;
            }
            ui.copyable(self.path.as_str());
        });
        let words = ("Terminal", "Shows what a shell writes, with its colors. Try to type.");
        plate(ui, places[1], (SKY, Lies::Sheet), words, |ui| {
            let height = ui.available_height();
            let typed = TerminalView::new("Terminal", &mut self.terminal).height(height).show(ui);
            self.write(&String::from_utf8_lossy(&typed));
        });
        let words =
            ("Toolbar and status bar", "What you can do above the page, and how it stands below.");
        plate(ui, places[2], (PEACH, Lies::Sheet), words, |ui| self.letter(ui));
    }

    /// A shell that only knows how to say things again.
    fn write(&mut self, typed: &str) {
        for c in typed.chars() {
            match c {
                '\r' => {
                    let line = std::mem::take(&mut self.line);
                    let answer = match line.trim() {
                        "" => String::new(),
                        "clear" => "\x1B[2J\x1B[H".into(),
                        other => format!("You wrote \x1B[36m{other}\x1B[0m\r\n"),
                    };
                    self.terminal.write(format!("\r\n{answer}{PROMPT}"));
                }
                '\x7F' if self.line.pop().is_some() => {
                    self.terminal.write(format!("\r\x1B[K{PROMPT}{}", self.line));
                }
                c if !c.is_control() => {
                    self.line.push(c);
                    self.terminal.write(c.to_string());
                }
                _ => {}
            }
        }
    }

    fn letter(&mut self, ui: &mut Ui) {
        ui.spacing = 6.0;
        let bar = Toolbar::new("Letter")
            .item(icons::SAVE, "Save")
            .labeled()
            .enabled(!self.saved)
            .separator()
            .item(icons::BOLD, "Bold")
            .on(self.bold)
            .item(icons::ITALIC, "Italic")
            .on(self.italic)
            .separator()
            .item(icons::PRINT, "Print");
        match bar.show(ui) {
            Some(0) => self.saved = true,
            Some(1) => (self.bold, self.saved) = (!self.bold, false),
            Some(2) => (self.italic, self.saved) = (!self.italic, false),
            Some(3) => ui.toast_with(Icon::Check, "Sent to the printer"),
            _ => {}
        }
        let place = ui.allocate(vec2(ui.available_width(), ui.available_height() - 34.0));
        let mut style = ui.ctx.theme.body();
        if self.bold {
            style = style.weight(Weight::Semibold);
        }
        if self.italic {
            style = style.italic();
        }
        let text = ui.layout_text(&self.text, &style, Some(place.width() - 20.0));
        let ink = ui.surface.text();
        let at = vec2(place.min.x + 10.0, place.center().y - 0.5 * text.size.y);
        ui.painter().text(at, &text, ink);
        let (saved, count) = (self.saved, self.text.split_whitespace().count());
        StatusBar::new().show(
            ui,
            |ui| ui.caption(if saved { "Saved" } else { "Not saved" }),
            |ui| ui.caption(format!("{count} words")),
        );
    }
}
