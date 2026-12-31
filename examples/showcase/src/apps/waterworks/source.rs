//! Gets the pictures of the map from the server of OpenStreetMap, as its rules want it:
//! <https://operations.osmfoundation.org/policies/tiles/>. A picture that was seen stays on the disk, and only
//! those are asked for that somebody looks at in a window.

use std::path::{Path, PathBuf};
use std::time::Duration;

use alovira::MapTile;

/// For how long a picture is taken from the disk without asking.
const FRESH: Duration = Duration::from_secs(7 * 24 * 60 * 60);
/// No picture of a map is larger, in bytes.
const MOST: u64 = 2 << 20;

/// The server and the pictures that were seen.
pub(super) struct Server {
    agent: ureq::Agent,
    folder: Option<PathBuf>,
}

impl Server {
    pub(super) fn new() -> Self {
        let config = ureq::Agent::config_builder()
            .https_only(true)
            // The server wants to know which program asks.
            .user_agent(concat!("AloviraShowcase/", env!("CARGO_PKG_VERSION")))
            .timeout_global(Some(Duration::from_secs(20)));
        Self { agent: config.build().into(), folder: folder() }
    }

    /// One picture, from the disk or from the server.
    pub(super) fn tile(&self, t: MapTile) -> Option<(u32, u32, Vec<u8>)> {
        let name = format!("{}-{}-{}", t.zoom, t.x, t.y);
        let file = self.folder.as_ref().map(|f| f.join(name));
        let url = format!("https://tile.openstreetmap.org/{}/{}/{}.png", t.zoom, t.x, t.y);
        kept(file.as_deref(), decode, |has_old| self.ask(&url, file.as_deref(), has_old))
    }

    /// Where the shapes of OpenFreeMap are now. The address has the day in it when they were made.
    pub(super) fn shapes_address(&self) -> Option<String> {
        let mut answer = self.agent.get("https://tiles.openfreemap.org/planet").call().ok()?;
        let about = answer.body_mut().read_to_string().ok()?;
        let (_, address) = about.split_once(r#""tiles":[""#)?;
        let address = address.split_once('"')?.0;
        address.starts_with("https://tiles.openfreemap.org/").then(|| address.to_owned())
    }

    /// What `read` makes of the shapes of one tile, from the disk or from OpenFreeMap.
    pub(super) fn shapes<T>(
        &self,
        address: &str,
        t: MapTile,
        read: impl Fn(&[u8]) -> Option<T>,
    ) -> Option<T> {
        let file =
            self.folder.as_ref().map(|f| f.join(format!("shapes-{}-{}-{}", t.zoom, t.x, t.y)));
        let url = address
            .replace("{z}", &t.zoom.to_string())
            .replace("{x}", &t.x.to_string())
            .replace("{y}", &t.y.to_string());
        kept(file.as_deref(), read, |_| self.ask(&url, file.as_deref(), false))
    }

    /// Asks for a picture, or only whether there is a newer one than the one on the disk.
    fn ask(&self, url: &str, file: Option<&Path>, has_old: bool) -> Option<Vec<u8>> {
        let mark = file.map(|f| f.with_extension("etag"));
        let known = mark.as_deref().and_then(|m| std::fs::read_to_string(m).ok());
        let mut request = self.agent.get(url);
        if let Some(known) = known.filter(|k| has_old && !k.is_empty()) {
            request = request.header("If-None-Match", known);
        }
        let mut answer = request.call().ok()?;
        if answer.status() == 304 {
            // Still the same. It counts as new for the next days.
            let file = file?;
            let bytes = std::fs::read(file).ok()?;
            keep(file, &bytes);
            return Some(bytes);
        }
        let etag = answer.headers().get("etag").and_then(|e| e.to_str().ok()).map(str::to_owned);
        let bytes = answer.body_mut().with_config().limit(MOST).read_to_vec().ok()?;
        if let (Some(file), Some(mark)) = (file, mark) {
            // The mark comes last, as it must never belong to a newer picture than the one on the disk.
            keep(file, &bytes);
            keep(&mark, etag.unwrap_or_default().as_bytes());
        }
        Some(bytes)
    }
}

/// What `read` makes of a file, or of what the server gives. `ask` gets whether there is an old one.
fn kept<T>(
    file: Option<&Path>,
    read: impl Fn(&[u8]) -> Option<T>,
    ask: impl FnOnce(bool) -> Option<Vec<u8>>,
) -> Option<T> {
    // A broken one counts as none, or the server would say for ever that it is still the same.
    let old = file.and_then(|f| std::fs::read(f).ok()).and_then(|bytes| read(&bytes));
    if old.is_some() && file.is_some_and(is_fresh) {
        return old;
    }
    // Without a good answer an old one is better than none.
    ask(old.is_some()).and_then(|bytes| read(&bytes)).or(old)
}

/// Writes a file in one step, so that nobody ever sees half of it. Without a place on the disk it is asked
/// for again the next time.
fn keep(file: &Path, bytes: &[u8]) {
    let half = file.with_extension(format!("{}.half", std::process::id()));
    if std::fs::write(&half, bytes).and_then(|()| std::fs::rename(&half, file)).is_err() {
        _ = std::fs::remove_file(half);
    }
}

/// Where the pictures stay, in the folder of the system for such things.
fn folder() -> Option<PathBuf> {
    let var = |name| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let home = || var("HOME");
    let base = if cfg!(windows) {
        var("LOCALAPPDATA")
    } else if cfg!(target_os = "macos") {
        home().map(|h| h.join("Library/Caches"))
    } else {
        var("XDG_CACHE_HOME").or_else(|| home().map(|h| h.join(".cache")))
    };
    let folder = base?.join("alovira-showcase").join("map");
    std::fs::create_dir_all(&folder).ok()?;
    Some(folder)
}

fn is_fresh(file: &Path) -> bool {
    let changed = std::fs::metadata(file).and_then(|m| m.modified());
    changed.is_ok_and(|t| t.elapsed().is_ok_and(|age| age < FRESH))
}

fn decode(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let picture = image::load_from_memory(bytes).ok()?.into_rgba8();
    Some((picture.width(), picture.height(), picture.into_raw()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_broken_picture_is_no_picture() {
        let name = format!("alovira-showcase-test-{}", std::process::id());
        let file = std::env::temp_dir().join(name);
        let one = image::RgbaImage::from_pixel(1, 1, image::Rgba([9, 9, 9, 255]));
        let mut whole = std::io::Cursor::new(Vec::new());
        one.write_to(&mut whole, image::ImageFormat::Png).expect("a picture");
        let (whole, want) = (whole.into_inner(), Some((1, 1, vec![9, 9, 9, 255])));

        // The program ended while it wrote this one. It is asked for as if there were none.
        std::fs::write(&file, &whole[..20]).expect("a file");
        let mut asked = None;
        let got = kept(Some(&file), decode, |has_old| {
            asked = Some(has_old);
            Some(whole.clone())
        });
        assert_eq!((got, asked), (want.clone(), Some(false)));

        // An old one is better than a broken answer.
        std::fs::write(&file, &whole).expect("a file");
        let long_ago = std::time::SystemTime::now() - 2 * FRESH;
        let open = std::fs::File::options().write(true).open(&file).expect("the file");
        open.set_modified(long_ago).expect("another time");
        drop(open);
        assert_eq!(kept(Some(&file), decode, |_| Some(b"Busy".to_vec())), want);
        assert_eq!(kept(Some(&file), decode, |_| None), want);
        keep(&file, b"new");
        assert_eq!(std::fs::read(&file).expect("the file"), b"new");
        std::fs::remove_file(file).expect("it is still there");
    }
}
