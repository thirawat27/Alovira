//! Files that the user pulls out of the window, to a folder or into another program.

use std::path::{Path, PathBuf, absolute};

use drag::{DragItem, Image, Options, start_drag};
use winit::window::Window;

/// What the pointer carries: a sheet of paper.
const SHEET: &[u8] = include_bytes!("drag_files/sheet.png");

/// Where the files are, if all of them are there. Other programs start from other folders.
fn places(files: &[PathBuf]) -> Option<Vec<PathBuf>> {
    let there = !files.is_empty() && files.iter().all(|f| Path::exists(f));
    there.then(|| files.iter().map(absolute).collect::<Result<_, _>>().ok()).flatten()
}

/// Hands the files to the system. Windows comes back when the user let go, and macOS at once.
pub fn drag(window: &Window, files: Vec<PathBuf>) {
    let Some(files) = places(&files) else { return };
    let (item, image) = (DragItem::Files(files), Image::Raw(SHEET.to_vec()));
    // There is nobody to tell when the system does not want them.
    _ = start_drag(window, item, image, |_, _| {}, Options::default());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_files_that_are_there_leave_with_their_whole_path() {
        let own = PathBuf::from("Cargo.toml");
        let found = places(std::slice::from_ref(&own)).expect("it is there");
        assert!(found[0].is_absolute() && found[0].ends_with(&own), "{found:?}");
        assert_eq!(places(&[own, "no such file".into()]), None);
        assert_eq!(places(&[]), None);
    }

    /// macOS ends the program when it cannot read the picture.
    #[test]
    fn the_sheet_is_a_whole_picture() {
        assert!(SHEET.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert!(SHEET.ends_with(b"IEND\xaeB`\x82"));
    }
}
