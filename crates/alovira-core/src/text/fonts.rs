//! Which fonts there are, and which of them text gets.

use std::collections::HashSet;
use std::sync::Arc;

use cosmic_text::{FontSystem, fontdb, skrifa};

use super::{TextEngine, Weight, system};

/// The weight that is closest to the wanted one. Of two, text gets the lighter one, and what stands
/// out gets the bolder one.
pub(super) fn near_weight(there: &Option<Vec<(f32, f32)>>, wanted: Weight) -> fontdb::Weight {
    nearest(there.as_deref().unwrap_or_default(), f32::from(wanted.number()))
}

pub(super) fn nearest(there: &[(f32, f32)], w: f32) -> fontdb::Weight {
    let closest = there.iter().map(|(low, high)| w.clamp(*low, *high)).min_by(|a, b| {
        let bolder = if w > 500.0 { b.total_cmp(a) } else { a.total_cmp(b) };
        (a - w).abs().total_cmp(&(b - w).abs()).then(bolder)
    });
    fontdb::Weight(closest.unwrap_or(w) as u16)
}

/// The lightest and the boldest weight of a font.
pub(super) fn weights_of(db: &fontdb::Database, face: &fontdb::FaceInfo) -> (f32, f32) {
    use skrifa::MetadataProvider;
    let variable = db.with_face_data(face.id, |data, index| {
        let font = skrifa::FontRef::from_index(data, index).ok()?;
        let axis = font.axes().get_by_tag(skrifa::Tag::new(b"wght"))?;
        Some((axis.min_value(), axis.max_value()))
    });
    variable.flatten().unwrap_or((f32::from(face.weight.0), f32::from(face.weight.0)))
}

impl TextEngine {
    /// Interface fonts to look for, the best first.
    pub(super) const FAMILIES: &[&str] = if cfg!(target_os = "macos") || cfg!(target_os = "ios") {
        &[".SF NS", "SF Pro Text", "Helvetica Neue"]
    } else if cfg!(target_os = "windows") {
        &["Segoe UI Variable Text", "Segoe UI Variable", "Segoe UI"]
    } else {
        &["Inter", "Cantarell", "Ubuntu", "Roboto", "Noto Sans", "DejaVu Sans"]
    };

    pub(super) const MONO_FAMILIES: &[&str] = &[
        "SF Mono",
        "Menlo",
        "Cascadia Mono",
        "Consolas",
        "JetBrains Mono",
        "Noto Sans Mono",
        "DejaVu Sans Mono",
    ];

    /// Families that the shaper looks for when the main font lacks a character. One that is
    /// missing here is still found, only later.
    const FALLBACKS: &[&str] = &[
        "Segoe UI",
        "Noto Sans",
        "Noto Serif Tibetan",
        "Noto Color Emoji",
        "DejaVu Sans",
        "FreeSans",
        "FreeMono",
        "Apple Color Emoji",
        "Arial Unicode MS",
        "Geneva",
        "Leelawadee UI",
        "Nirmala UI",
        "Microsoft YaHei UI",
        "Microsoft JhengHei UI",
        "Microsoft Himalaya",
        "Microsoft Yi Baiti",
        "MingLiU_HKSCS",
        "Yu Gothic",
        "Malgun Gothic",
        "Ebrima",
        "Gadugi",
        "Javanese Text",
        "Mongolian Baiti",
        "Myanmar Text",
        "MV Boli",
        "PingFang",
        "Hiragino Sans",
        "Apple SD Gothic Neo",
        "Geeza Pro",
        "Ayuthaya",
        "Euphemia UCAS",
        "InaiMathi",
        "Kailasa",
        "Kefa",
        "Open Sans",
    ];

    /// An engine with the fonts of the system. It looks through all of them, so windows do this
    /// on another thread.
    pub fn new() -> Self {
        let (locale, system) = system::language_and_fonts();
        // Names such as "Noto Sans Thai" and "PingFang SC" begin with their family.
        let usual = |f: &fontdb::FaceInfo| {
            f.families.iter().any(|(name, _)| {
                Self::FAMILIES.contains(&name.as_str())
                    || Self::MONO_FAMILIES.contains(&name.as_str())
                    || Self::FALLBACKS.iter().any(|n| name.starts_with(n))
            })
        };
        let (mut near, mut others) = (fontdb::Database::new(), fontdb::Database::new());
        for face in system.faces() {
            let db = if usual(face) { &mut near } else { &mut others };
            db.push_face_info(face.clone());
        }
        if near.is_empty() {
            std::mem::swap(&mut near, &mut others);
        }
        // The same defaults as the shaper has on its own.
        near.set_monospace_family("Noto Sans Mono");
        near.set_sans_serif_family("Open Sans");
        near.set_serif_family("DejaVu Serif");
        let mut engine = Self::with_fonts(FontSystem::new_with_locale_and_db(locale, near));
        engine.others = others;
        engine.open_fonts();
        engine
    }

    /// Opens all usual fonts, which then stay open. For every weight and style that it meets for the
    /// first time, the shaper looks into each of them, and it would open the files again every time.
    /// That takes longer than a frame.
    fn open_fonts(&mut self) {
        let faces: Vec<_> = self.fonts.db().faces().map(|f| (f.id, f.weight)).collect();
        for (id, weight) in faces {
            // One that does not open is left out by the shaper as well.
            _ = self.fonts.get_font(id, weight);
        }
    }

    /// Another engine with the same fonts, for another window. The files are not read again.
    pub fn same_fonts(&self) -> Self {
        let (locale, db) = (self.fonts.locale().to_owned(), self.fonts.db().clone());
        let mut new = Self::with_fonts(FontSystem::new_with_locale_and_db(locale, db));
        new.others = self.others.clone();
        new.hopeless.clone_from(&self.hopeless);
        (new.family, new.mono_family) = (self.family.clone(), self.mono_family.clone());
        (new.asked, new.usual) = (self.asked.clone(), self.usual.clone());
        new.retention = self.retention;
        new
    }

    /// Moves fonts from the rest of the system to the ones in use.
    fn bring_in(&mut self, wanted: impl Fn(&fontdb::FaceInfo) -> bool) -> bool {
        let found: Vec<_> = self.others.faces().filter(|f| wanted(f)).cloned().collect();
        for face in &found {
            self.others.remove_face(face.id);
            self.fonts.db_mut().push_face_info(face.clone());
        }
        !found.is_empty()
    }

    /// Looks for fonts with characters that were missing. Returns whether there is a new one.
    pub(super) fn find_missing(&mut self, text: &str) -> bool {
        use skrifa::MetadataProvider;
        let visible = |c: &char| !c.is_control() && !c.is_whitespace();
        let mut missing: HashSet<char> =
            text.chars().filter(|c| visible(c) && !self.hopeless.contains(c)).collect();
        let covers = |db: &fontdb::Database, id, missing: &mut HashSet<char>| {
            let found = db.with_face_data(id, |data, index| {
                let Ok(font) = skrifa::FontRef::from_index(data, index) else { return false };
                let map = font.charmap();
                let before = missing.len();
                missing.retain(|c| map.map(*c).is_none());
                missing.len() < before
            });
            found == Some(true)
        };
        for id in self.fonts.db().faces().map(|f| f.id).collect::<Vec<_>>() {
            if missing.is_empty() {
                return false;
            }
            covers(self.fonts.db(), id, &mut missing);
        }
        let mut families = HashSet::new();
        for f in self.others.faces() {
            if missing.is_empty() {
                break;
            }
            if covers(&self.others, f.id, &mut missing) {
                families.extend(f.families.iter().map(|(name, _)| name.clone()));
            }
        }
        self.hopeless.extend(missing);
        !families.is_empty()
            && self.bring_in(|f| f.families.iter().any(|(name, _)| families.contains(name)))
    }

    /// An engine that only knows the given font files, for the same result on every machine.
    pub fn from_fonts(files: impl IntoIterator<Item = Vec<u8>>) -> Self {
        let files = files.into_iter().map(|f| fontdb::Source::Binary(Arc::new(f)));
        let mut db = fontdb::Database::new();
        files.for_each(|f| {
            db.load_font_source(f);
        });
        Self::with_fonts(FontSystem::new_with_locale_and_db("en-US".into(), db))
    }

    pub(super) fn first_installed(&self, names: &[&str]) -> Option<String> {
        let has =
            |name: &str| self.fonts.db().faces().any(|f| f.families.iter().any(|(n, _)| n == name));
        names.iter().find(|n| has(n)).map(|n| n.to_string())
    }

    /// Adds a font file and returns the names of its families.
    pub fn add_font(&mut self, file: Vec<u8>) -> Vec<String> {
        let db = self.fonts.db_mut();
        let ids = db.load_font_source(fontdb::Source::Binary(Arc::new(file)));
        let mut names: Vec<String> = ids
            .iter()
            .filter_map(|id| db.face(*id))
            .flat_map(|f| f.families.iter().map(|(n, _)| n.clone()))
            .collect();
        names.sort();
        names.dedup();
        self.forget_layouts();
        names
    }

    /// Family used for text, or `None` for the default of the font database.
    pub fn family(&self) -> Option<&str> {
        self.family.as_deref()
    }

    /// Switches to another font family.
    pub fn set_family(&mut self, name: impl Into<String>) {
        let name = name.into();
        self.bring_in(|f| f.families.iter().any(|(n, _)| *n == name));
        self.family = Some(name);
        self.forget_layouts();
    }

    /// Uses the fonts of the theme, for text and for code, or the usual ones again.
    pub(crate) fn follow(&mut self, wanted: [Option<&str>; 2]) {
        for (i, name) in wanted.into_iter().enumerate() {
            if self.asked[i].as_deref() == name {
                continue;
            }
            if let Some(name) = name {
                let is = |f: &fontdb::FaceInfo| f.families.iter().any(|(n, _)| n == name);
                self.bring_in(is);
                // Its file may still come.
                if !self.fonts.db().faces().any(is) {
                    continue;
                }
            }
            let family = if i == 0 { &mut self.family } else { &mut self.mono_family };
            if self.asked[i].is_none() {
                self.usual[i].clone_from(family);
            }
            *family = name.map_or_else(|| self.usual[i].take(), |n| Some(n.to_owned()));
            self.asked[i] = name.map(str::to_owned);
            self.forget_layouts();
        }
    }

    /// Finds out which weights the fonts have, so that a weight they do not have is not taken from
    /// another font.
    pub(super) fn find_weights(&mut self) {
        let db = self.fonts.db();
        for (weights, family) in self.weights.iter_mut().zip([&self.family, &self.mono_family]) {
            if weights.is_some() {
                continue;
            }
            let is =
                |f: &&fontdb::FaceInfo| f.families.iter().any(|(n, _)| Some(n) == family.as_ref());
            *weights = Some(db.faces().filter(is).map(|f| weights_of(db, f)).collect());
        }
    }
}
