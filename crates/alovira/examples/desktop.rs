//! What a program can ask of the desktop: a second window, the windows in which files are picked,
//! an icon in the tray and messages of the system. It stays in the tray when its window closes.
//!
//! `cargo run -p alovira --example desktop --all-features`

use std::path::PathBuf;

use alovira::prelude::*;
use alovira::{App, Error, FileDialog, Tray};

#[derive(Default)]
struct Notes {
    text: StyledText,
    pictures: Vec<PathBuf>,
    paused: bool,
    said: String,
}

impl Notes {
    fn ui(&mut self, ui: &mut Ui) {
        match ui.ctx.window() {
            "settings" => ui.padded(20.0, |ui| self.settings(ui)),
            _ => ui.padded(20.0, |ui| ui.scroll(|ui| self.main(ui))),
        };
    }

    fn main(&mut self, ui: &mut Ui) {
        if ui.ctx.tray_item_clicked("pause") {
            self.paused = !self.paused;
        }
        ui.heading("Notes");
        let width = ui.available_width();
        ui.add(TextField::styled("What is on your mind?", &mut self.text).rows(8).width(width));
        ui.flow(5, |ui, i| match i {
            0 => {
                if ui.button("Save as").clicked() {
                    let dialog = FileDialog::save("note").file_name("note.txt");
                    ui.ctx.choose_files(dialog.kind("Text", &["txt"]));
                }
            }
            1 => {
                if ui.button("Add pictures").clicked() {
                    let dialog = FileDialog::open_many("pictures").title("Add pictures");
                    ui.ctx.choose_files(dialog.kind("Pictures", &["png", "jpg", "jpeg"]));
                }
            }
            2 => {
                if ui.button("Copy a picture").clicked() {
                    // Red grows to the right, and blue to the bottom.
                    let pixels =
                        (0..100).flat_map(|y| (0..160).flat_map(move |x| [x, 90, 2 * y, 255]));
                    ui.ctx.copy_image(160, 100, pixels.collect());
                    self.said = "Copied a picture of 160 x 100 pixels".into();
                }
            }
            3 => {
                if ui.button("Remind me").clicked() {
                    ui.ctx.notify("Notes", "You wanted to be reminded.");
                }
            }
            _ => {
                if ui.button("Settings").clicked() {
                    let window = NewWindow::new("settings").title("Settings of the notes");
                    ui.ctx.open_window(window.size(360.0, 200.0).fixed_size());
                }
            }
        });
        // The list is empty when the user changed their mind.
        if let Some(file) = ui.ctx.chosen_files("note").and_then(|files| files.into_iter().next()) {
            self.said = match std::fs::write(&file, self.text.text()) {
                Ok(()) => format!("Saved as {}", file.display()),
                Err(e) => format!("Not saved: {e}"),
            };
        }
        if let Some(files) = ui.ctx.chosen_files("pictures") {
            self.pictures.extend(files);
        }
        if !self.said.is_empty() {
            ui.caption(self.said.as_str());
        }
        for file in &self.pictures {
            // It can be pulled out again, to a folder or into another program.
            ui.button(file.display().to_string()).drag_files(ui, || [file]);
        }
        if let Some(new) = ui.ctx.pasted_image() {
            self.said = format!("Pasted a picture of {} x {} pixels", new.width, new.height);
        }
    }

    fn settings(&mut self, ui: &mut Ui) {
        ui.heading("Settings");
        ui.toggle("Paused", &mut self.paused);
        if ui.button("Done").clicked() {
            ui.ctx.close_window("settings");
        }
    }
}

fn main() -> Result<(), Error> {
    let tray = Tray::new("Notes")
        .show("Open the notes")
        .item("pause", "Pause or go on")
        .separator()
        .quit("Quit")
        .keep_running();
    let mut notes = Notes::default();
    App::new("Notes").size(520.0, 440.0).tray(tray).run(move |ui| notes.ui(ui))
}
