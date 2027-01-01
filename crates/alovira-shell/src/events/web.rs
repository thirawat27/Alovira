//! Opens web addresses in the browser.

#[cfg(not(any(target_family = "wasm", target_os = "ios")))]
use std::ffi::OsStr;
#[cfg(not(any(target_family = "wasm", target_os = "ios")))]
use std::path::{Path, PathBuf};

/// Opens web addresses only: the text may come from outside of the program.
pub fn open_url(url: &str) {
    if !is_web(url) {
        return;
    }
    #[cfg(target_family = "wasm")]
    show_in_tab(url);
    #[cfg(target_os = "ios")]
    crate::ios::open(&as_argument(url));
    // The address is one argument and never seen by a shell.
    #[cfg(not(any(target_family = "wasm", target_os = "ios")))]
    if let Ok(mut child) = opener(&as_argument(url)).spawn() {
        std::thread::spawn(move || child.wait());
    }
}

/// Opens an address in a new tab, which gets no hold of this one.
#[cfg(target_family = "wasm")]
fn show_in_tab(url: &str) {
    if let Some(window) = web_sys::window() {
        // The browser may keep it from opening, and tells the user.
        _ = window.open_with_url_and_target_and_features(url, "_blank", "noopener");
    }
}

/// Opens a file that this program wrote itself, with the program that the system has for it.
#[cfg(all(feature = "print", not(any(target_family = "wasm", target_os = "ios"))))]
pub fn open_file(path: &Path) -> std::io::Result<()> {
    let path = path.to_str().ok_or(std::io::ErrorKind::InvalidInput)?;
    let mut child = opener(path).spawn()?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

/// A browser has no files, and nothing in it writes one. An iPhone has no program for them.
#[cfg(all(feature = "print", any(target_family = "wasm", target_os = "ios")))]
pub fn open_file(_: &std::path::Path) -> std::io::Result<()> {
    Err(std::io::ErrorKind::Unsupported.into())
}

/// The program of the system that opens an address in the browser.
#[cfg(not(any(target_family = "wasm", target_os = "ios")))]
fn opener(url: &str) -> std::process::Command {
    use std::process::Command;
    if cfg!(windows) {
        // Not `explorer`, whose own options have commas between them, as an address may.
        let root = std::env::var_os("SystemRoot");
        let mut c = Command::new(program_of_windows(root.as_deref(), "rundll32.exe"));
        c.args(["url.dll,FileProtocolHandler", url]);
        return c;
    }
    let mut c = Command::new(if cfg!(target_os = "macos") { "open" } else { "xdg-open" });
    c.arg(url);
    c
}

/// The full path of a program of Windows. A bare name would first be looked for next to this program,
/// where somebody may have put another one.
#[cfg(not(any(target_family = "wasm", target_os = "ios")))]
fn program_of_windows(root: Option<&OsStr>, name: &str) -> PathBuf {
    root.map_or_else(|| name.into(), |root| Path::new(root).join("System32").join(name))
}

/// Spells out what has no place in an address, and could end the argument of a program that reads
/// its command line on its own.
#[cfg(not(target_family = "wasm"))]
fn as_argument(url: &str) -> String {
    let odd = |c: char| c.is_control() || c.is_whitespace() || c == '"';
    let spell = |c: char| {
        let mut bytes = [0; 4];
        let bytes = c.encode_utf8(&mut bytes).bytes();
        bytes.map(|b| format!("%{b:02X}")).collect::<String>()
    };
    url.chars().map(|c| if odd(c) { spell(c) } else { c.into() }).collect()
}

/// Whether an address starts with `http` or `https`, for which capitals do not matter.
fn is_web(url: &str) -> bool {
    let scheme = url.split_once("://").map(|(scheme, _)| scheme);
    scheme.is_some_and(|s| ["http", "https"].iter().any(|web| s.eq_ignore_ascii_case(web)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_of_windows_has_its_full_path() {
        let whole = program_of_windows(Some(OsStr::new("W")), "x.exe");
        assert_eq!(whole.iter().collect::<Vec<_>>(), ["W", "System32", "x.exe"]);
        assert_eq!(program_of_windows(None, "x.exe"), Path::new("x.exe"));
    }

    #[test]
    fn only_addresses_of_the_web_are_opened() {
        for url in ["https://a.b", "http://a.b", "HTTPS://A.B"] {
            assert!(is_web(url), "{url}");
        }
        for url in ["file:///c:/a.exe", "a.exe", "", "https:a", "-https://a", "calc://"] {
            assert!(!is_web(url), "{url}");
        }
    }

    /// `ci.yml` runs it on Windows.
    #[test]
    #[ignore = "opens a browser"]
    fn an_address_reaches_the_browser() {
        use std::io::{BufRead, BufReader, Write};
        use std::time::{Duration, Instant};

        let page = std::net::TcpListener::bind("127.0.0.1:0").expect("a free port");
        page.set_nonblocking(true).expect("a listener that does not wait");
        let path = "/a,b=c?d=e,f&g=%20h";
        open_url(&format!("http://{}{path}", page.local_addr().expect("an address")));
        let (begin, mut asked) = (Instant::now(), Vec::new());
        while begin.elapsed() < Duration::from_secs(90) {
            let Ok((mut browser, _)) = page.accept() else {
                std::thread::sleep(Duration::from_millis(50));
                continue;
            };
            // A browser may also connect without asking for anything.
            _ = browser.set_nonblocking(false);
            _ = browser.set_read_timeout(Some(Duration::from_secs(2)));
            let mut line = String::new();
            _ = BufReader::new(&browser).read_line(&mut line);
            _ = browser
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            if line.starts_with(&format!("GET {path} ")) {
                return;
            }
            asked.push(line);
        }
        panic!("the browser did not ask for the page, only for {asked:?}");
    }

    #[test]
    fn an_address_stays_one_argument() {
        let plain = "https://a.b/c?d=e,f&g=%20h#i";
        assert_eq!(as_argument(plain), plain);
        assert_eq!(as_argument("https://a.b/ c\"\n"), "https://a.b/%20c%22%0A");
        let c = opener(plain);
        assert_eq!(c.get_args().last().and_then(|a| a.to_str()), Some(plain));
    }
}
