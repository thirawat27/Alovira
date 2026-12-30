//! The windows of the system in which the user picks files.

use std::path::PathBuf;

#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
use alovira_core::FileChoice;
use alovira_core::FileDialog;
#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
use rfd::{AsyncFileDialog, FileHandle};
use winit::window::Window;

/// Phones and browsers hand out files without a path, which this cannot take yet. It is as if the user
/// closed the dialog.
#[cfg(any(target_os = "android", target_os = "ios", target_family = "wasm"))]
pub fn open(_: FileDialog, _: &Window, answer: impl FnOnce(Vec<PathBuf>) + Send + 'static) {
    answer(Vec::new());
}

/// Opens a dialog in front of a window. `answer` gets the files on another thread, or none when
/// the user closed it. This has to be called on the thread of the window.
#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
pub fn open(d: FileDialog, window: &Window, answer: impl FnOnce(Vec<PathBuf>) + Send + 'static) {
    let mut new = AsyncFileDialog::new().set_parent(window);
    if !d.title.is_empty() {
        new = new.set_title(d.title);
    }
    for (name, endings) in &d.kinds {
        new = new.add_filter(name, endings);
    }
    if let Some(folder) = d.folder {
        new = new.set_directory(folder);
    }
    if !d.file_name.is_empty() {
        new = new.set_file_name(d.file_name);
    }
    let path = |f: FileHandle| f.path().to_owned();
    let one = move |f: Option<FileHandle>| f.map(path).into_iter().collect();
    match d.choice {
        FileChoice::Files => {
            let files = new.pick_files();
            std::thread::spawn(move || {
                let files = pollster::block_on(files).unwrap_or_default();
                answer(files.into_iter().map(path).collect());
            });
        }
        FileChoice::Folder => {
            let folder = new.pick_folder();
            std::thread::spawn(move || answer(one(pollster::block_on(folder))));
        }
        FileChoice::Save => {
            let file = new.save_file();
            std::thread::spawn(move || answer(one(pollster::block_on(file))));
        }
        _ => {
            let file = new.pick_file();
            std::thread::spawn(move || answer(one(pollster::block_on(file))));
        }
    }
}
