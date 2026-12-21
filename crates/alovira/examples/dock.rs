//! Panes that the user arranges, and that are where they were when the program runs again.
//!
//! `cargo run --release -p alovira --example dock`

use std::fs;
use std::path::{Path, PathBuf};

use alovira::Context;
use alovira::prelude::*;

#[derive(Clone, Copy, Hash)]
enum Tool {
    Outline,
    Text,
    Preview,
}

impl Tool {
    const ALL: [Self; 3] = [Self::Outline, Self::Text, Self::Preview];

    fn name(self) -> &'static str {
        match self {
            Self::Outline => "Outline",
            Self::Text => "Text",
            Self::Preview => "Preview",
        }
    }
}

const TEXT: &str = "# Walk to the river

Take **water** and a *hat*. The path is on the [map](https://www.openstreetmap.org).

- [x] Ask Mali
- [ ] Charge the lamp

## On the way

1. The old mill
2. The bridge, where `tide > 2 m` means turning back

> Leave before the rain.";

struct Desk {
    dock: Dock<Tool>,
    text: String,
    /// Where the arrangement is kept.
    file: PathBuf,
}

impl Desk {
    fn new(folder: &Path) -> Self {
        let file = folder.join("dock.txt");
        let find = |name: &str| Tool::ALL.into_iter().find(|t| t.name() == name);
        let kept = fs::read_to_string(&file).ok().and_then(|t| Dock::from_text(&t, find));
        let dock = kept.unwrap_or_else(|| {
            let right = Dock::beside(0.5, Dock::tabs([Tool::Text]), Dock::tabs([Tool::Preview]));
            Dock::beside(0.22, Dock::tabs([Tool::Outline]), right)
        });
        Self { dock, text: TEXT.into(), file }
    }
}

impl Program for Desk {
    fn ui(&mut self, ui: &mut Ui) {
        // Ctrl+I tells what the pointer is on.
        if ui.ctx.input.take_shortcut('i') {
            let on = ui.ctx.inspecting();
            ui.ctx.set_inspecting(!on);
        }
        let text = &mut self.text;
        ui.padded(10.0, |ui| {
            let title = |t: &Tool| t.name().into();
            DockArea::new("desk").show(ui, &mut self.dock, title, |ui, tool| match tool {
                Tool::Outline => ui.scroll(|ui| {
                    for line in text.lines().filter(|l| l.starts_with('#')) {
                        ui.label(line.trim_start_matches(['#', ' ']));
                    }
                }),
                Tool::Text => {
                    let size = ui.available();
                    let rows = ((size.height() - 26.0) / 18.0).max(1.0) as usize;
                    ui.add(TextField::new("Text", text).rows(rows).width(size.width()));
                }
                Tool::Preview => ui.scroll(|ui| ui.markdown(text.as_str())),
            });
        });
    }

    fn close_requested(&mut self, _: &mut Context) -> bool {
        let text = self.dock.to_text(|t| t.name().into());
        if let Err(e) = fs::write(&self.file, text) {
            eprintln!("the arrangement is not kept: {e}");
        }
        true
    }
}

fn main() -> Result<(), Error> {
    // A real program has a folder of its own for this.
    let folder = std::env::temp_dir().join("alovira-dock-example");
    if let Err(e) = fs::create_dir_all(&folder) {
        eprintln!("nothing can be kept: {e}");
    }
    let app = App::new("Desk").size(960.0, 600.0).remember(folder.join("window.txt"));
    app.run_program(Desk::new(&folder))
}
