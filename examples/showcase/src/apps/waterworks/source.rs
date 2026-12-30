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
        let old = file.as_deref().and_then(|f| std::fs::read(f).ok());
        if let (Some(file), Some(old)) = (&file, &old)
            && is_fresh(file)
            && let Some(picture) = decode(old)
        {
            return Some(picture);
        }
        let url = format!("https://tile.openstreetmap.org/{}/{}/{}.png", t.zoom, t.x, t.y);
        // Without the server an old picture is better than none.
        let new = self.ask(&url, file.as_deref(), old.is_some());
        decode(&new.or(old)?)
    }

    /// Where the shapes of OpenFreeMap are now. The address has the day in it when they were made.
    pub(super) fn shapes_address(&self) -> Option<String> {
        let mut answer = self.agent.get("https://tiles.openfreemap.org/planet").call().ok()?;
        let about = answer.body_mut().read_to_string().ok()?;
        let (_, address) = about.split_once(r#""tiles":[""#)?;
        let address = address.split_once('"')?.0;
        address.starts_with("https://tiles.openfreemap.org/").then(|| address.to_owned())
    }

    /// The shapes of one tile, from the disk or from OpenFreeMap.
    pub(super) fn shapes(&self, address: &str, t: MapTile) -> Option<Vec<u8>> {
        let file =
            self.folder.as_ref().map(|f| f.join(format!("shapes-{}-{}-{}", t.zoom, t.x, t.y)));
        if let Some(file) = file.as_deref().filter(|f| is_fresh(f)) {
            return std::fs::read(file).ok();
        }
        let url = address
            .replace("{z}", &t.zoom.to_string())
            .replace("{x}", &t.x.to_string())
            .replace("{y}", &t.y.to_string());
        self.ask(&url, file.as_deref(), false)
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
            _ = std::fs::write(file, &bytes);
            return Some(bytes);
        }
        let etag = answer.headers().get("etag").and_then(|e| e.to_str().ok()).map(str::to_owned);
        let bytes = answer.body_mut().with_config().limit(MOST).read_to_vec().ok()?;
        if let (Some(file), Some(mark)) = (file, mark) {
            // Without a place on the disk it is asked for again the next time.
            _ = std::fs::write(file, &bytes);
            _ = std::fs::write(mark, etag.unwrap_or_default());
        }
        Some(bytes)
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
