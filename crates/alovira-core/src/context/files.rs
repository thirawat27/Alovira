//! The windows of the system in which the user picks files.

use std::path::PathBuf;

use super::{Command, Context};

/// What the user picks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FileChoice {
    /// One file that exists.
    File,
    /// Any number of files that exist.
    Files,
    /// A folder.
    Folder,
    /// A place for a file to write. The system asks before it replaces one.
    Save,
}

/// A window of the system in which the user picks files. See [`Context::choose_files`].
///
/// ```
/// use alovira_core::FileDialog;
///
/// let photo = FileDialog::open("photo").title("Choose a photo").kind("Pictures", &["png", "jpg"]);
/// let export = FileDialog::save("export").file_name("order.csv").kind("Table", &["csv"]);
/// # assert_eq!((photo.kinds.len(), export.file_name.as_str()), (1, "order.csv"));
/// ```
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[must_use = "it only opens with `choose_files`"]
pub struct FileDialog {
    /// What the program asks for the answer with.
    pub name: String,
    /// What the user picks.
    pub choice: FileChoice,
    /// Text in its title bar. The system has its own when this is empty.
    pub title: String,
    /// Kinds of files to choose from, with their endings.
    pub kinds: Vec<(String, Vec<String>)>,
    /// Where it opens. Otherwise that is up to the system, which often remembers the last one.
    pub folder: Option<PathBuf>,
    /// Name of a new file, for the user to change.
    pub file_name: String,
}

impl FileDialog {
    fn new(name: impl Into<String>, choice: FileChoice) -> Self {
        Self {
            name: name.into(),
            choice,
            title: String::new(),
            kinds: Vec::new(),
            folder: None,
            file_name: String::new(),
        }
    }

    /// Picks a file to open.
    pub fn open(name: impl Into<String>) -> Self {
        Self::new(name, FileChoice::File)
    }

    /// Picks any number of files to open.
    pub fn open_many(name: impl Into<String>) -> Self {
        Self::new(name, FileChoice::Files)
    }

    /// Picks a folder.
    pub fn folder(name: impl Into<String>) -> Self {
        Self::new(name, FileChoice::Folder)
    }

    /// Picks where to write a file.
    pub fn save(name: impl Into<String>) -> Self {
        Self::new(name, FileChoice::Save)
    }

    /// Text in its title bar.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// Offers files with these endings, which go without a dot. Call it again for another kind.
    pub fn kind(mut self, name: impl Into<String>, endings: &[&str]) -> Self {
        self.kinds.push((name.into(), endings.iter().map(|e| (*e).to_owned()).collect()));
        self
    }

    /// Opens in this folder.
    pub fn starts_in(mut self, folder: impl Into<PathBuf>) -> Self {
        self.folder = Some(folder.into());
        self
    }

    /// Suggests a name for the file to write.
    pub fn file_name(mut self, name: impl Into<String>) -> Self {
        self.file_name = name.into();
        self
    }
}

impl Context {
    /// Opens a window of the system in which the user picks files. The program goes on meanwhile,
    /// and gets the answer from [`Context::chosen_files`] in a later frame:
    ///
    /// ```
    /// use alovira_core::{FileDialog, Ui};
    ///
    /// fn page(ui: &mut Ui, clicked: bool) {
    ///     if clicked {
    ///         ui.ctx.choose_files(FileDialog::open("photo").kind("Pictures", &["png", "jpg"]));
    ///     }
    ///     if let Some(files) = ui.ctx.chosen_files("photo") {
    ///         // Empty when the user changed their mind.
    ///         for file in files {
    ///             println!("{}", file.display());
    ///         }
    ///     }
    /// }
    /// ```
    pub fn choose_files(&mut self, dialog: FileDialog) {
        self.commands.push(Command::ChooseFiles(dialog));
    }

    /// The answer to the [`FileDialog`] with this name, once. It has no files when the user
    /// closed it without a choice. The answer goes to the window that asked.
    pub fn chosen_files(&mut self, name: &str) -> Option<Vec<PathBuf>> {
        let at = self.chosen.iter().position(|(n, _)| n == name)?;
        Some(self.chosen.swap_remove(at).1)
    }

    /// Answers a [`FileDialog`]. Windows do this, and tests that play the user.
    pub fn give_files(&mut self, name: impl Into<String>, files: Vec<PathBuf>) {
        let name = name.into();
        self.chosen.retain(|(n, _)| *n != name);
        self.chosen.push((name, files));
        self.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::Viewport;
    use crate::vec2;

    const VIEW: Viewport = Viewport { size: vec2(200.0, 100.0), pixels_per_point: 1.0 };

    #[test]
    fn answers_arrive_once_and_by_name() {
        let mut ctx = Context::default();
        ctx.give_files("photo", vec!["old.png".into()]);
        ctx.give_files("photo", vec!["a.png".into(), "b.png".into()]);
        ctx.give_files("export", Vec::new());
        let mut got = Vec::new();
        ctx.run(VIEW, 0.0, [], |ctx| {
            got.push(["photo", "photo", "export", "other"].map(|n| ctx.chosen_files(n)));
        });
        let photos = Some(vec!["a.png".into(), "b.png".into()]);
        assert_eq!(got[0], [photos, None, Some(Vec::new()), None]);
        // Nothing arrives again, however often the frame is described.
        assert!(got[1..].iter().flatten().all(Option::is_none));
    }

    #[test]
    fn a_dialog_is_asked_for() {
        let mut ctx = Context::default();
        let wanted = FileDialog::save("export").kind("Table", &["csv"]).starts_in("orders");
        let mut asked = Some(wanted.clone());
        let out = ctx.run(VIEW, 0.0, [], |ctx| {
            if let Some(d) = asked.take() {
                ctx.choose_files(d);
            }
        });
        assert_eq!(out.commands, [Command::ChooseFiles(wanted)]);
    }
}
