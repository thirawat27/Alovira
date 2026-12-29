//! Builds a program again whenever its files change, and starts it anew once that worked.
//!
//! ```sh
//! cargo install alovira --features live
//! alovira-live                      # like `cargo run`
//! alovira-live --example form       # with any option of `cargo build`
//! alovira-live --watch assets -- in # with a folder that the program reads, and an option for it
//! ```
//!
//! It starts anew when something else was built, or when a file in a folder after `--watch` changed. Files
//! that the program writes elsewhere do not count.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode, Stdio};
use std::time::{Duration, SystemTime};

/// Between two looks at the files.
const PAUSE: Duration = Duration::from_millis(300);

#[derive(Debug, Default, PartialEq)]
struct Options {
    /// For `cargo build`.
    cargo: Vec<String>,
    /// For the program.
    program: Vec<String>,
    /// Folders with files that the program itself reads. A change there starts it anew in any case.
    folders: Vec<PathBuf>,
}

impl Options {
    fn read(words: impl IntoIterator<Item = String>) -> Result<Self, String> {
        let (mut new, mut words) = (Self::default(), words.into_iter());
        while let Some(word) = words.next() {
            match word.as_str() {
                "--" => new.program.extend(words.by_ref()),
                "--watch" => {
                    new.folders.push(words.next().ok_or("--watch needs a folder")?.into());
                }
                _ => new.cargo.push(word),
            }
        }
        Ok(new)
    }
}

/// When each file was changed the last time.
type Files = BTreeMap<PathBuf, SystemTime>;

/// Finds all files below a folder, but not what is built or hidden.
fn look(folder: &Path, files: &mut Files) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let (name, path) = (entry.file_name(), entry.path());
        let hidden = name.to_string_lossy().starts_with('.');
        // Does not follow links, which may go around in a circle.
        let Ok(kind) = entry.file_type() else { continue };
        if hidden || (kind.is_dir() && path.join("CACHEDIR.TAG").exists()) {
            continue;
        }
        if kind.is_dir() {
            look(&path, files);
        } else if let Ok(time) = entry.metadata().and_then(|m| m.modified()) {
            files.insert(path, time);
        }
    }
}

/// What cargo builds from, and what the program reads.
fn look_at_all(o: &Options) -> [Files; 2] {
    let mut files = [Files::new(), Files::new()];
    look(Path::new("."), &mut files[0]);
    o.folders.iter().for_each(|f| look(f, &mut files[1]));
    files
}

/// The program that a line of the messages of cargo tells about.
fn built(line: &str) -> Option<PathBuf> {
    let (_, rest) = line.split_once("\"executable\":\"")?;
    let (mut path, mut letters) = (String::new(), rest.chars());
    loop {
        match letters.next()? {
            '"' => return Some(path.into()),
            '\\' => match letters.next()? {
                'u' => {
                    let digits: String = letters.by_ref().take(4).collect();
                    path.push(char::from_u32(u32::from_str_radix(&digits, 16).ok()?)?);
                }
                c => path.push(c),
            },
            c => path.push(c),
        }
    }
}

/// Builds it. Mistakes are shown by cargo.
fn build(o: &Options) -> Option<PathBuf> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut c = Command::new(cargo);
    c.args(["build", "--message-format=json-render-diagnostics"]).args(&o.cargo);
    let out = match c.stderr(Stdio::inherit()).output() {
        Ok(out) => out,
        Err(e) => {
            eprintln!("alovira-live: cargo does not start: {e}");
            return None;
        }
    };
    if !out.status.success() {
        return None;
    }
    let programs =
        String::from_utf8_lossy(&out.stdout).lines().filter_map(built).collect::<Vec<_>>();
    if programs.len() > 1 {
        eprintln!("alovira-live: there are {} programs, use --bin to pick one", programs.len());
    }
    let last = programs.into_iter().next_back();
    if last.is_none() {
        eprintln!("alovira-live: this builds no program");
    }
    last
}

/// Name of the copy that runs. Windows lets nobody write to a program that runs, so cargo could not
/// build it again. Two names are enough, one for the old copy and one for the new.
fn copy_name(program: &Path, second: bool) -> PathBuf {
    let stem = program.file_stem().unwrap_or_default().to_string_lossy();
    let mut name = format!("{stem}-live-{}", u8::from(second));
    if let Some(end) = program.extension() {
        name = format!("{name}.{}", end.to_string_lossy());
    }
    program.with_file_name(name)
}

fn built_at(program: &Path) -> Option<SystemTime> {
    std::fs::metadata(program).and_then(|m| m.modified()).ok()
}

struct Running {
    child: Child,
    /// When the program was built that it is a copy of.
    built: Option<SystemTime>,
    copy: PathBuf,
}

impl Running {
    fn start(program: &Path, second: bool, words: &[String]) -> std::io::Result<Self> {
        let copy = copy_name(program, second);
        let built = built_at(program);
        std::fs::copy(program, &copy)?;
        let child = Command::new(&copy).args(words).spawn()?;
        Ok(Self { child, built, copy })
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        _ = self.child.kill();
        _ = self.child.wait();
        _ = std::fs::remove_file(&self.copy);
    }
}

fn main() -> ExitCode {
    let options = match Options::read(std::env::args().skip(1)) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("alovira-live: {e}");
            return ExitCode::FAILURE;
        }
    };
    let (mut running, mut second): (Option<Running>, bool) = (None, false);
    let mut known = [Files::new(), Files::new()];
    loop {
        // Before it builds, so that a change while it does so is not missed.
        let now = look_at_all(&options);
        if now != known {
            let read = now[1] != known[1];
            known = now;
            if let Some(program) = build(&options) {
                let same = running.as_ref().is_some_and(|r| r.built == built_at(&program));
                if same && !read {
                    continue;
                }
                // The new one comes first, so that there is always a window.
                match Running::start(&program, second, &options.program) {
                    Ok(new) => (running, second) = (Some(new), !second),
                    Err(e) => eprintln!("alovira-live: {} does not start: {e}", program.display()),
                }
            } else {
                eprintln!("alovira-live: waiting for a change");
            }
        }
        // The user closed the window.
        if let Some(status) = running.as_mut().and_then(|r| r.child.try_wait().ok().flatten()) {
            return if status.success() { ExitCode::SUCCESS } else { ended(&mut running) };
        }
        std::thread::sleep(PAUSE);
        if known[0].is_empty() {
            eprintln!("alovira-live: there are no files here");
            return ExitCode::FAILURE;
        }
    }
}

fn ended(running: &mut Option<Running>) -> ExitCode {
    eprintln!("alovira-live: the program ended with a mistake");
    *running = None;
    ExitCode::FAILURE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_go_where_they_belong() {
        let read = |s: &str| Options::read(s.split_whitespace().map(String::from));
        let o = read("--example a --watch b --release -- --watch c").expect("fine");
        assert_eq!(o.cargo, ["--example", "a", "--release"]);
        assert_eq!(o.program, ["--watch", "c"]);
        assert_eq!(o.folders, [PathBuf::from("b")]);
        assert!(read("--watch").is_err());
    }

    #[test]
    fn a_program_is_found_in_the_messages() {
        let line = r#"{"reason":"x","executable":"D:\\a \"b\"\\\u00e9.exe","fresh":true}"#;
        assert_eq!(built(line), Some(PathBuf::from("D:\\a \"b\"\\é.exe")));
        for odd in [r#"{"executable":null}"#, r#"{"executable":"a"#, "", r#""executable":"\u12"#] {
            assert_eq!(built(odd), None, "{odd}");
        }
    }

    #[test]
    fn copies_stand_beside_the_program() {
        assert_eq!(copy_name(Path::new("t/a.exe"), false), Path::new("t/a-live-0.exe"));
        assert_eq!(copy_name(Path::new("t/a"), true), Path::new("t/a-live-1"));
    }
}
