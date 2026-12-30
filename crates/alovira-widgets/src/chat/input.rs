//! Where a message is written.

use std::path::{Path, PathBuf};

use alovira_core::input::Key;
use alovira_core::{Icon, Id, Ui};

use crate::button::Button;
use crate::field::{TextField, lines_of};
use crate::status::Chip;
use crate::util::Text;
use crate::widgets::Widgets;

/// What the user wants of a [`ChatInput`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ChatEvent {
    /// The message is ready. The program takes the text and the files.
    Sent,
    /// The answer shall stop. Only while it is [`ChatInput::busy`].
    Stopped,
    /// Files shall be chosen, in a window of the system for example.
    Attach,
}

/// A field for a message that grows with it. Enter sends it, and Shift with Enter begins a new line.
///
/// ```
/// use std::path::PathBuf;
/// use alovira_core::Ui;
/// use alovira_widgets::{ChatEvent, ChatInput};
///
/// fn write(ui: &mut Ui, text: &mut String, files: &mut Vec<PathBuf>, busy: &mut bool) {
///     match ChatInput::new("Ask anything", text).files(files).busy(*busy).show(ui) {
///         Some(ChatEvent::Sent) => {
///             let question = std::mem::take(text);
///             let with = std::mem::take(files);
///             *busy = true;
///         }
///         Some(ChatEvent::Stopped) => *busy = false,
///         _ => {}
///     }
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `show`"]
pub struct ChatInput<'a> {
    hint: Text<'a>,
    text: &'a mut String,
    files: Option<&'a mut Vec<PathBuf>>,
    busy: bool,
    rows: usize,
}

/// The name of a file without where it is.
fn name_of(path: &Path) -> String {
    path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned()
}

impl<'a> ChatInput<'a> {
    /// A field with a hint, which is also its name for screen readers.
    pub fn new(hint: impl Into<Text<'a>>, text: &'a mut String) -> Self {
        Self { hint: hint.into(), text, files: None, busy: false, rows: 8 }
    }

    /// Files that go with the message. Those that are dropped on the window are added, and a button asks for
    /// more with [`ChatEvent::Attach`].
    pub fn files(mut self, files: &'a mut Vec<PathBuf>) -> Self {
        self.files = Some(files);
        self
    }

    /// While an answer comes, the button stops it, and Enter sends nothing.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Most lines that are seen at once. A longer message scrolls.
    pub fn most_rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(2);
        self
    }

    /// Shows the field, the files and the buttons.
    pub fn show(self, ui: &mut Ui) -> Option<ChatEvent> {
        let id = ui.name(("chat input", &*self.hint));
        let Self { hint, text, mut files, busy, rows } = self;
        if let Some(files) = &mut files {
            show_files(ui, files);
        }
        let ready = !text.trim().is_empty() || files.as_ref().is_some_and(|f| !f.is_empty());
        let mut event = None;
        // The field would take Enter as a new line, so it is asked for before that.
        let field: Option<Id> = ui.ctx.try_get(id);
        let writes =
            field.is_some_and(|f| ui.ctx.focus() == Some(f)) && ui.ctx.input.composition.is_empty();
        if writes
            && ui.is_enabled()
            && !ui.ctx.input.modifiers.shift
            && ui.ctx.input.take_key(Key::Enter)
            && ready
            && !busy
        {
            event = Some(ChatEvent::Sent);
        }
        // How many lines it had the last time, as it knows only then where it wraps.
        let lines = field.map_or(1, |f| lines_of(ui, f));
        let width = ui.available_width();
        let r = ui.add(TextField::new(hint, text).rows(lines.clamp(2, rows)).width(width));
        ui.ctx.set(id, r.id);
        if lines_of(ui, r.id) != lines {
            ui.ctx.request_repaint();
        }
        let words = &ui.ctx.theme.words;
        let (attach, send, stop) = (words.attach, words.send, words.stop);
        ui.row(|ui| {
            if files.is_some() && ui.add(Button::icon_only(Icon::Plus).name(attach).clear()).clicked
            {
                event = Some(ChatEvent::Attach);
            }
            ui.row_right(|ui| {
                if busy {
                    if ui.add(Button::icon_only(Icon::Stop).name(stop)).clicked {
                        event = Some(ChatEvent::Stopped);
                    }
                } else {
                    let button = Button::icon_only(Icon::ArrowUp).name(send).prominent();
                    if ui.enabled(ready, |ui| ui.add(button)).clicked {
                        event = Some(ChatEvent::Sent);
                    }
                }
            });
        });
        event
    }
}

/// Takes the files that were dropped, and shows all of them.
fn show_files(ui: &mut Ui, files: &mut Vec<PathBuf>) {
    let behind = ui.ctx.is_covered() || !ui.ctx.has_keyboard();
    if ui.is_enabled() && !ui.ctx.is_hidden() && !behind && !ui.ctx.input.files.is_empty() {
        files.append(&mut ui.ctx.input.files);
        ui.ctx.request_repaint();
    }
    if files.is_empty() {
        return;
    }
    let mut gone = None;
    ui.flow(files.len(), |ui, i| {
        if ui.add(Chip::new(name_of(&files[i])).icon(Icon::Document).removable()).changed {
            gone = Some(i);
        }
    });
    if let Some(i) = gone {
        files.remove(i);
        ui.ctx.request_repaint();
    }
}
