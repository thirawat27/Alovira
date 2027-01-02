//! Uses programs by the names of their widgets.

use alovira_core::context::Command;
use alovira_core::input::Key;
use alovira_core::{Task, Ui, vec2};
use alovira_shell::{Program, Tester};
use alovira_widgets::{MenuItem, ResponseExt, Scroll, Shortcut, TextField, Widgets};

#[derive(Default)]
struct Page {
    name: String,
    notes: String,
    clicks: usize,
    picked: usize,
    asks: bool,
    work: Task<u32>,
    result: Option<u32>,
}

impl Program for Page {
    fn ui(&mut self, ui: &mut Ui) {
        ui.padded(16.0, |ui| {
            ui.text_field("Name", &mut self.name);
            ui.add(TextField::new("Notes", &mut self.notes).rows(3));
            if ui.button("Copy").tooltip(ui, "Copies the name").clicked {
                ui.ctx.copy_text(self.name.as_str());
            }
            if ui.button("Ask").clicked {
                self.asks = true;
            }
            if ui.button("Work").clicked {
                self.work.start(ui.ctx, || 42);
            }
            self.result = self.work.take(ui.ctx).or(self.result);
            if let Some(n) = self.result {
                ui.label(format!("Result {n}"));
            }
            ui.menu("More", |ui| {
                MenuItem::new("Export").submenu(ui, |ui| {
                    self.picked += usize::from(ui.item("Picture").clicked);
                });
            });
            Scroll::vertical().height(120.0).show(ui, |ui| {
                for i in 0..40 {
                    self.clicks += i * usize::from(ui.button(format!("Row {i}")).clicked);
                }
            });
        });
        ui.modal("sure", &mut self.asks, 300.0, |ui| ui.button("Yes"));
    }
}

#[test]
fn a_person_writes_clicks_and_copies() {
    let mut t = Tester::new(Page::default());
    t.write("Name", "Ada");
    t.write("Name", "Grace");
    assert_eq!(t.program.name, "Grace");
    assert_eq!(t.focused().map(|n| &*n.name), Some("Name"));
    t.write("Notes", "one\ntwo");
    assert_eq!(t.program.notes, "one\ntwo");
    t.click("Copy");
    t.click("Notes");
    t.press(Shortcut::command(Key::Char('v')));
    assert!(t.program.notes.contains("Grace"), "{:?}", t.program.notes);
    t.write("Notes", "");
    assert_eq!(t.program.notes, "");
    assert!(t.sees("Copies the name"));
    t.hover("Copy");
    assert_eq!(t.find("Copy").and_then(|n| n.hint.as_deref()), Some("Copies the name"));
    assert!(t.commands.iter().all(|c| !matches!(c, Command::Copy(_) | Command::Paste)));
}

#[test]
fn a_person_finds_what_is_out_of_sight_and_in_menus() {
    let mut t = Tester::with_size(Page::default(), 500.0, 600.0);
    t.click("Row 30");
    assert_eq!(t.program.clicks, 30);
    t.scroll("Row 30", vec2(0.0, -5000.0));
    t.click("Row 1");
    assert_eq!(t.program.clicks, 31);
    // Less fits into the window when everything in it is larger.
    let width = t.ctx.screen().width();
    t.ctx.set_zoom(1.25);
    t.settle();
    assert_eq!(t.ctx.screen().width() * 1.25, width);
    t.click("Row 30");
    assert_eq!(t.program.clicks, 61);
    t.click("More");
    t.click("Export");
    t.click("Picture");
    assert_eq!(t.program.picked, 1);
    assert!(t.find("Export").is_none());
    t.click("Work");
    t.wait_for("Result 42");
}

#[test]
#[should_panic(expected = "is covered")]
fn what_lies_under_a_dialog_cannot_be_clicked() {
    let mut t = Tester::new(Page::default());
    t.click("Ask");
    assert!(t.sees("Yes"));
    t.click("Copy");
}

#[test]
#[should_panic(expected = "nothing has this name")]
fn a_name_that_is_not_there_ends_the_test() {
    Tester::new(Page::default()).click("Save");
}

#[cfg(feature = "clipboard-images")]
#[test]
fn a_picture_is_copied_and_pasted() {
    use alovira_core::ClipboardImage;

    let mut pasted = Vec::new();
    let mut t = Tester::new(|ui: &mut Ui| {
        if ui.button("Copy picture").clicked {
            ui.ctx.copy_image(1, 2, vec![7; 8]);
        }
        if ui.button("Copy text").clicked {
            ui.ctx.copy_text("words");
        }
        if ui.button("Paste").clicked {
            ui.ctx.command(Command::Paste);
        }
        pasted.extend(ui.ctx.pasted_image());
    });
    t.press(Shortcut::command(Key::Char('v')));
    t.click("Copy picture");
    t.press(Shortcut::command(Key::Char('v')));
    t.click("Paste");
    // Only what was copied last is there.
    t.click("Copy text");
    t.click("Paste");
    drop(t);
    let image = ClipboardImage::new(1, 2, vec![7; 8]).expect("it fits");
    assert_eq!(pasted, [image.clone(), image]);
}
