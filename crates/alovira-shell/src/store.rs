//! What a program remembers from one start to the next.

use std::collections::BTreeMap;
use std::fmt::Display;
use std::io;
use std::path::PathBuf;
use std::str::FromStr;

/// What a program remembers from one start to the next, such as the choices of the user.
///
/// It has a text for each name, and takes everything that can be written as text and read from it:
///
/// ```
/// use alovira_shell::Store;
///
/// # let folder = std::env::temp_dir().join(format!("alovira-doc-{}", std::process::id()));
/// # let file = folder.join("settings.txt");
/// // `Store::open("My program")` finds the folder that the system has for this.
/// let mut store = Store::at(&file);
/// let volume: f32 = store.get("volume").unwrap_or(0.5);
/// assert_eq!(volume, 0.5);
/// store.set("volume", 0.8);
/// store.save()?;
///
/// assert_eq!(Store::at(&file).get("volume"), Some(0.8));
/// # std::fs::remove_dir_all(folder)?;
/// # Ok::<(), std::io::Error>(())
/// ```
///
/// Anyone who uses the computer can read it, so passwords do not belong here.
#[derive(Debug)]
pub struct Store {
    /// Where it is kept, if the system has a place.
    place: Option<PathBuf>,
    values: BTreeMap<String, String>,
    changed: bool,
    /// Why what was there could not be read. Nothing is written over it then.
    unread: Option<io::ErrorKind>,
}

impl Store {
    /// Opens what the program with this name has kept: `settings.txt` in its
    /// [`folder`](Self::folder), or what a browser keeps for the address of the page.
    ///
    /// It is empty at the first start. If the file cannot be read, it is empty too, and
    /// [`save`](Self::save) tells why.
    pub fn open(program: &str) -> Self {
        let place = if cfg!(target_family = "wasm") {
            Some(PathBuf::from(format!("alovira/{}", file_name(program))))
        } else {
            Self::folder(program).map(|f| f.join("settings.txt"))
        };
        Self::from_place(place)
    }

    /// Opens a file of your own choice. A browser takes it as a name.
    pub fn at(file: impl Into<PathBuf>) -> Self {
        Self::from_place(Some(file.into()))
    }

    /// The folder in which the system keeps the settings of the program with this name, which may
    /// not exist yet. There is none in a browser.
    ///
    /// | | |
    /// |---|---|
    /// | Windows | `%APPDATA%\name` |
    /// | macOS, iOS | `~/Library/Application Support/name` |
    /// | Linux | `~/.config/name`, or in `$XDG_CONFIG_HOME` |
    /// | Android | the folder of the app |
    pub fn folder(program: &str) -> Option<PathBuf> {
        system_folder().map(|f| f.join(file_name(program)))
    }

    fn from_place(place: Option<PathBuf>) -> Self {
        let mut store = Self { place, values: BTreeMap::new(), changed: false, unread: None };
        match store.place.as_ref().map(read) {
            Some(Ok(Some(text))) => store.values = from_text(&text),
            Some(Err(e)) => store.unread = Some(e.kind()),
            Some(Ok(None)) | None => {}
        }
        store
    }

    /// The value with this name, if there is one and it can be read as a `T`.
    pub fn get<T: FromStr>(&self, name: &str) -> Option<T> {
        self.values.get(name)?.parse().ok()
    }

    /// Changes a value. It is only in memory until [`save`](Self::save).
    pub fn set(&mut self, name: &str, value: impl Display) {
        let value = value.to_string();
        if self.values.get(name) != Some(&value) {
            self.values.insert(name.into(), value);
            self.changed = true;
        }
    }

    /// Forgets a value.
    pub fn remove(&mut self, name: &str) {
        self.changed |= self.values.remove(name).is_some();
    }

    /// Writes what has changed since the last time, or does nothing. Call it when the user is done
    /// with a change, such as when a slider is let go. A phone may end the program without a word.
    ///
    /// The file is replaced as a whole, so a crash leaves the old or the new one. If two programs
    /// have it open, the last one that saves wins.
    ///
    /// # Errors
    ///
    /// If the file cannot be written, if the system has no place for it, or if there was one that
    /// could not be read, which stays as it is.
    pub fn save(&mut self) -> io::Result<()> {
        if !self.changed {
            return Ok(());
        }
        if let Some(kind) = self.unread {
            return Err(io::Error::new(kind, "the settings that are there could not be read"));
        }
        let none = || io::Error::new(io::ErrorKind::NotFound, "there is no place for settings");
        write(self.place.as_ref().ok_or_else(none)?, &to_text(&self.values))?;
        self.changed = false;
        Ok(())
    }
}

/// Saves what is left.
impl Drop for Store {
    fn drop(&mut self) {
        _ = self.save();
    }
}

/// The name of a program without what a file must not have in its name.
fn file_name(program: &str) -> String {
    let odd = |c: char| c.is_control() || r#"<>:"/\|?*"#.contains(c);
    let name = program.replace(odd, "-");
    let name = name.trim().trim_end_matches(['.', ' ']);
    if name.is_empty() { "alovira".into() } else { name.into() }
}

/// An absolute path that the system tells in a variable.
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
fn told(variable: &str) -> Option<PathBuf> {
    std::env::var_os(variable).map(PathBuf::from).filter(|p| p.is_absolute())
}

#[cfg(windows)]
fn system_folder() -> Option<PathBuf> {
    told("APPDATA")
}

#[cfg(target_vendor = "apple")]
fn system_folder() -> Option<PathBuf> {
    told("HOME").map(|h| h.join("Library/Application Support"))
}

#[cfg(all(target_os = "android", feature = "android"))]
fn system_folder() -> Option<PathBuf> {
    crate::android::folder()
}

#[cfg(any(target_family = "wasm", all(target_os = "android", not(feature = "android"))))]
fn system_folder() -> Option<PathBuf> {
    None
}

#[cfg(not(any(windows, target_vendor = "apple", target_os = "android", target_family = "wasm")))]
fn system_folder() -> Option<PathBuf> {
    told("XDG_CONFIG_HOME").or_else(|| told("HOME").map(|h| h.join(".config")))
}

/// What is there, or nothing if there is no such file.
#[cfg(not(target_family = "wasm"))]
fn read(place: &PathBuf) -> io::Result<Option<String>> {
    match std::fs::read_to_string(place) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

#[cfg(not(target_family = "wasm"))]
fn write(place: &PathBuf, text: &str) -> io::Result<()> {
    use std::io::Write;

    if let Some(folder) = place.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut new = place.clone().into_os_string();
    new.push(format!(".{}.new", std::process::id()));
    let written = std::fs::File::create(&new).and_then(|mut file| {
        file.write_all(text.as_bytes())?;
        file.sync_all()
    });
    let moved = written.and_then(|()| std::fs::rename(&new, place));
    if moved.is_err() {
        _ = std::fs::remove_file(&new);
    }
    moved
}

/// What a browser keeps for the address of the page.
#[cfg(target_family = "wasm")]
fn kept_by_page() -> io::Result<web_sys::Storage> {
    let storage = web_sys::window().and_then(|w| w.local_storage().ok().flatten());
    storage
        .ok_or_else(|| io::Error::new(io::ErrorKind::PermissionDenied, "the browser keeps nothing"))
}

#[cfg(target_family = "wasm")]
fn read(place: &PathBuf) -> io::Result<Option<String>> {
    let text = kept_by_page()?.get_item(&place.to_string_lossy());
    text.map_err(|_| io::Error::other("the browser did not read it"))
}

#[cfg(target_family = "wasm")]
fn write(place: &PathBuf, text: &str) -> io::Result<()> {
    let done = kept_by_page()?.set_item(&place.to_string_lossy(), text);
    done.map_err(|_| io::Error::new(io::ErrorKind::StorageFull, "the browser did not keep it"))
}

/// One line for each value: `name = value`.
fn to_text(values: &BTreeMap<String, String>) -> String {
    let line = |(name, value): (&String, &String)| {
        format!("{} = {}\n", escaped(name).replace('=', "\\e"), escaped(value))
    };
    values.iter().map(line).collect()
}

fn from_text(text: &str) -> BTreeMap<String, String> {
    let line = |line: &str| {
        let (name, value) = line.split_once('=')?;
        let name = name.strip_suffix(' ').unwrap_or(name);
        let value = value.strip_prefix(' ').unwrap_or(value);
        Some((plain(name), plain(value)))
    };
    text.trim_start_matches('\u{feff}').lines().filter_map(line).collect()
}

/// Text that fits on one line.
fn escaped(text: &str) -> String {
    text.replace('\\', "\\\\").replace('\n', "\\n").replace('\r', "\\r")
}

/// What was there before [`escaped`].
fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('e') => out.push('='),
            Some('\\') | None => out.push('\\'),
            // Somebody wrote it by hand.
            Some(other) => out.extend(['\\', other]),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    /// A folder of its own for a test, which goes with it.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let name = format!("alovira-store-{name}-{}", std::process::id());
            Self(std::env::temp_dir().join(name))
        }

        fn file(&self) -> PathBuf {
            self.0.join("deep/settings.txt")
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn values_come_back() {
        let folder = Folder::new("back");
        let odd = ["", " ", "a = b", "two\nlines\r\n", r"C:\new\e", "\\", "ก ไก่ \u{1F980}", "="];
        let mut store = Store::at(folder.file());
        assert_eq!(store.get::<String>("none"), None);
        for (i, text) in odd.iter().enumerate() {
            store.set(&i.to_string(), text);
            store.set(&format!("name {text}"), i);
        }
        store.set("on", true);
        store.set("part", 0.1_f64 + 0.2);
        store.save().unwrap();
        let store = Store::at(folder.file());
        for (i, text) in odd.iter().enumerate() {
            assert_eq!(store.get::<String>(&i.to_string()).as_deref(), Some(*text), "{text:?}");
            assert_eq!(store.get(&format!("name {text}")), Some(i), "{text:?}");
        }
        assert_eq!(store.get("on"), Some(true));
        assert_eq!(store.get("part"), Some(0.1_f64 + 0.2));
        assert_eq!(store.get::<u8>("on"), None, "it is no number");
    }

    #[test]
    fn it_only_writes_what_changed() {
        let folder = Folder::new("changed");
        let mut store = Store::at(folder.file());
        store.save().unwrap();
        assert!(!folder.file().exists(), "there is nothing to keep yet");
        store.set("a", 1);
        drop(store);
        let mut store = Store::at(folder.file());
        assert_eq!(store.get("a"), Some(1), "the end of the program saves");
        fs::remove_file(folder.file()).unwrap();
        store.set("a", 1);
        store.remove("b");
        store.save().unwrap();
        assert!(!folder.file().exists(), "nothing changed");
        store.remove("a");
        store.save().unwrap();
        assert_eq!(fs::read_to_string(folder.file()).unwrap(), "");
        let left = fs::read_dir(folder.file().parent().unwrap()).unwrap().count();
        assert_eq!(left, 1, "no half of a file stays behind");
    }

    #[test]
    fn files_by_hand_are_read() {
        let values = from_text("\u{feff}a=1\r\nb = 2\r\nno value\n\nc =  3\nd = \\x\nb = 4\n");
        let text = |n: &str| values.get(n).map(String::as_str);
        assert_eq!(
            [text("a"), text("b"), text("c"), text("d")],
            [Some("1"), Some("4"), Some(" 3"), Some("\\x")]
        );
        assert_eq!(values.len(), 4);
    }

    #[test]
    fn what_cannot_be_read_is_not_written_over() {
        let folder = Folder::new("unread");
        fs::create_dir_all(folder.file().parent().unwrap()).unwrap();
        let bytes = [b'a', b'=', 0xff, 0xfe];
        fs::write(folder.file(), bytes).unwrap();
        let mut store = Store::at(folder.file());
        store.set("a", 1);
        assert_eq!(store.get("a"), Some(1));
        assert!(store.save().is_err());
        drop(store);
        assert_eq!(fs::read(folder.file()).unwrap(), bytes);
    }

    #[test]
    fn names_of_programs_become_names_of_folders() {
        for (name, file) in [
            ("My program", "My program"),
            ("a/b\\c:d", "a-b-c-d"),
            ("..", "alovira"),
            (" end. ", "end"),
            ("", "alovira"),
            ("../../etc", "..-..-etc"),
        ] {
            assert_eq!(file_name(name), file, "{name:?}");
        }
        if let Some(folder) = Store::folder("My program") {
            assert!(folder.is_absolute() && folder.ends_with("My program"));
        }
    }
}
