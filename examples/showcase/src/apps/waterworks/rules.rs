//! What the pumps are told, as a small program.

use alovira::prelude::*;

const RULES: &str = r#"// Runs once a minute. The lake must never fall below its mark.
const MARK: f32 = 2.4;

struct City {
    lake: f32,
    tank: f32,
    night: bool,
}

/// How hard each pump works, from 0 to 1.
fn pumps(v: &City) -> [f32; 3] {
    if v.lake < MARK {
        alarm("The lake is low");
        return [0.0; 3];
    }
    // Power is cheap at night, so the tank fills up then.
    let wanted = if v.night { 0.95 } else { 0.40 };
    let missing = (wanted - v.tank).clamp(0.0, 1.0);
    [missing, missing * 0.5, if missing > 0.6 { 1.0 } else { 0.0 }]
}

fn alarm(why: &str) {
    println!("{why}: call the harbor at {}", 4180);
}
"#;

/// The languages, for a look at others.
const SYNTAXES: [&Syntax; 3] = [&Syntax::RUST, &Syntax::PYTHON, &Syntax::PLAIN];

/// The rules.
pub struct Rules {
    text: String,
    sent: String,
    syntax: usize,
}

impl Default for Rules {
    fn default() -> Self {
        Self { text: RULES.into(), sent: RULES.into(), syntax: 0 }
    }
}

impl Rules {
    pub(super) fn ui(&mut self, ui: &mut Ui) {
        ui.heading("Rules");
        ui.row(|ui| {
            ui.segmented(&mut self.syntax, &["Rust", "Python", "Plain"]);
            let changed = self.text != self.sent;
            ui.enabled(changed, |ui| {
                if ui.button("Send to the pumps").clicked() {
                    self.sent.clone_from(&self.text);
                    ui.toast("The pumps know");
                }
            });
        });
        let height = ui.available_height();
        let editor = CodeEditor::new("Rules", &mut self.text).syntax(SYNTAXES[self.syntax]);
        ui.add(editor.mark(12..=15).height(height));
    }
}
