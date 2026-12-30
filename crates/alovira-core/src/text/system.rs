//! The fonts and the language of the system.

use cosmic_text::fontdb;

/// The language of the system and all its fonts.
#[cfg(not(any(windows, target_os = "android", target_os = "ios")))]
pub fn language_and_fonts() -> (String, fontdb::Database) {
    cosmic_text::FontSystem::new().into_locale_and_db()
}

/// The language of the system and all its fonts. The font database does not know where phones keep
/// theirs.
#[cfg(any(target_os = "android", target_os = "ios"))]
pub fn language_and_fonts() -> (String, fontdb::Database) {
    let (language, mut db) = cosmic_text::FontSystem::new().into_locale_and_db();
    let folder = if cfg!(target_os = "ios") { "/System/Library/Fonts" } else { "/system/fonts" };
    db.load_fonts_dir(folder);
    #[cfg(target_os = "android")]
    leave_new_emoji(&mut db);
    (language, db)
}

/// The colors of the emoji in newer versions of Android are of a kind that cannot be drawn. Next to
/// them are the older ones of the same name.
#[cfg(target_os = "android")]
fn leave_new_emoji(db: &mut fontdb::Database) {
    let find = |name: &str| {
        let mut faces = db.faces();
        faces
            .find(|f| matches!(&f.source, fontdb::Source::File(p) if p.ends_with(name)))
            .map(|f| f.id)
    };
    if let (Some(new), Some(_)) = (find("NotoColorEmoji.ttf"), find("NotoColorEmojiLegacy.ttf")) {
        db.remove_face(new);
    }
}

/// The language of the system and all its fonts.
///
/// The names in each file have to be read, and some computers have more than a thousand of them.
/// Several threads do that at the same time, which the font database does not do on its own.
#[cfg(windows)]
pub fn language_and_fonts() -> (String, fontdb::Database) {
    // The same default as the shaper has.
    let language = sys_locale::get_locale().unwrap_or_else(|| "en-US".into());
    (language, windows::fonts())
}

#[cfg(windows)]
mod windows {
    use std::collections::HashSet;
    use std::path::{Path, PathBuf};
    use std::{env, fs, panic, thread};

    use super::fontdb::Database;

    /// More threads than this hardly make it faster.
    const MOST_THREADS: usize = 8;

    /// All fonts, in the order of their folders. It decides between fonts that fit equally well.
    pub fn fonts() -> Database {
        let files = files();
        let threads = thread::available_parallelism().map_or(4, |n| n.get()).min(MOST_THREADS);
        let read = |files: &[PathBuf]| {
            let mut db = Database::new();
            for file in files {
                // What cannot be read is no font that anybody could use.
                _ = db.load_font_file(file);
            }
            db
        };
        let parts: Vec<Database> = thread::scope(|s| {
            let parts = files.chunks(files.len().div_ceil(threads).max(1));
            let threads: Vec<_> = parts.map(|part| s.spawn(move || read(part))).collect();
            // What went wrong there goes wrong here, as without the threads.
            let join = |t: thread::ScopedJoinHandle<'_, _>| {
                t.join().unwrap_or_else(|e| panic::resume_unwind(e))
            };
            threads.into_iter().map(join).collect()
        });
        let mut all = Database::new();
        for face in parts.iter().flat_map(Database::faces) {
            all.push_face_info(face.clone());
        }
        all
    }

    /// The files in the folders for fonts of the system and of the user.
    fn files() -> Vec<PathBuf> {
        let system = env::var_os("SYSTEMROOT").map_or_else(|| r"C:\Windows".into(), PathBuf::from);
        let mut folders = vec![system.join("Fonts")];
        if let Some(home) = env::var_os("USERPROFILE").map(PathBuf::from) {
            folders.push(home.join(r"AppData\Local\Microsoft\Windows\Fonts"));
            folders.push(home.join(r"AppData\Roaming\Microsoft\Windows\Fonts"));
        }
        let (mut files, mut links) = (Vec::new(), HashSet::new());
        folders.iter().for_each(|f| find(f, &mut files, &mut links));
        files
    }

    /// Finds the files of fonts in a folder and in those inside of it. Each link is followed once,
    /// because one may lead back to where it is.
    fn find(folder: &Path, files: &mut Vec<PathBuf>, links: &mut HashSet<PathBuf>) {
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            // The folder knows the kind already. Asking for each file takes longer than reading it.
            let Ok(mut kind) = entry.file_type() else { continue };
            let mut path = entry.path();
            if kind.is_symlink() {
                let Ok(target) = fs::canonicalize(&path) else { continue };
                let Ok(there) = fs::metadata(&target) else { continue };
                if !links.insert(target.clone()) {
                    continue;
                }
                (path, kind) = (target, there.file_type());
            }
            if kind.is_dir() {
                find(&path, files, links);
            } else if is_font(&path) {
                files.push(path);
            }
        }
    }

    fn is_font(file: &Path) -> bool {
        let ending = file.extension().and_then(|e| e.to_str()).unwrap_or_default();
        ["ttf", "ttc", "otf", "otc"].iter().any(|e| ending.eq_ignore_ascii_case(e))
    }

    #[cfg(test)]
    mod tests {
        use cosmic_text::FontSystem;

        use super::super::language_and_fonts;
        use super::*;

        /// The same fonts in the same order as the font database finds, and the same language.
        #[test]
        fn many_threads_find_what_one_finds() {
            let ((language, fonts), usual) = (language_and_fonts(), FontSystem::new());
            assert_eq!(language, usual.locale());
            let list = |db: &Database| -> Vec<String> {
                db.faces()
                    .map(|f| format!("{:?} {} {:?} {:?}", f.source, f.index, f.families, f.weight))
                    .collect()
            };
            assert_eq!(list(&fonts), list(usual.db()));
        }

        #[test]
        fn folders_inside_are_searched_and_other_files_left_out() {
            let folder = env::temp_dir().join(format!("alovira-fonts-{}", std::process::id()));
            let inside = folder.join("deep/deeper");
            fs::create_dir_all(&inside).unwrap();
            for file in [folder.join("a.ttf"), folder.join("b.txt"), inside.join("c.OTF")] {
                fs::write(file, "").unwrap();
            }
            let (mut files, mut links) = (Vec::new(), HashSet::new());
            find(&folder, &mut files, &mut links);
            find(&folder.join("missing"), &mut files, &mut links);
            files.sort();
            fs::remove_dir_all(&folder).unwrap();
            assert_eq!(files, [folder.join("a.ttf"), inside.join("c.OTF")]);
        }
    }
}
