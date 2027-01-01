//! Which fonts there are, and which of them text gets.

use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use cosmic_text::{FontSystem, fontdb, skrifa};

use super::{Family, Font, TextEngine, TextStyle, Weight, system};

/// The weight that is closest to the wanted one. Of two, text gets the lighter one, and what stands
/// out gets the bolder one.
pub(super) fn near_weight(there: &[(f32, f32)], wanted: Weight) -> fontdb::Weight {
    nearest(there, f32::from(wanted.number()))
}

/// How many letters to remember fonts for.
const MOST_CHOSEN: usize = 10_000;

pub(super) fn is_named(face: &fontdb::FaceInfo, name: &str) -> bool {
    face.families.iter().any(|(n, _)| n == name)
}

/// Whether a font needs a picture for it. What joins letters or chooses their look has none.
fn is_visible(c: char) -> bool {
    let joins = matches!(c, '\u{200b}'..='\u{200f}' | '\u{2060}' | '\u{fe00}'..='\u{fe0f}');
    !c.is_control() && !c.is_whitespace() && !joins
}

pub(super) fn nearest(there: &[(f32, f32)], w: f32) -> fontdb::Weight {
    // They come from a file, which may have them the wrong way around.
    let inside = |(a, b): &(f32, f32)| w.clamp(a.min(*b), a.max(*b));
    let closest = there.iter().map(inside).min_by(|a, b| {
        let bolder = if w > 500.0 { b.total_cmp(a) } else { a.total_cmp(b) };
        (a - w).abs().total_cmp(&(b - w).abs()).then(bolder)
    });
    fontdb::Weight(closest.unwrap_or(w) as u16)
}

/// Whether a font is for emoji, by the same rule as the shaper has.
pub(super) fn is_emoji(face: &fontdb::FaceInfo) -> bool {
    face.post_script_name.contains("Emoji")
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
        "Droid Sans Mono",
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
        (new.asked, new.given) = (self.asked.clone(), self.given.clone());
        new.usual.clone_from(&self.usual);
        new.fallbacks.clone_from(&self.fallbacks);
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
        if !found.is_empty() {
            // Some of them may have had letters that only these fonts have.
            self.forget_words();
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
        for id in self.fonts.db().faces().map(|f| f.id) {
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
        let has = |name: &str| self.fonts.db().faces().any(|f| is_named(f, name));
        names.iter().find(|n| has(n)).map(|n| n.to_string())
    }

    /// Adds a font file and returns the names of its families. It counts before a font of the system
    /// with the same name.
    pub fn add_font(&mut self, file: Vec<u8>) -> Vec<String> {
        let ids = self.fonts.db_mut().load_font_source(fontdb::Source::Binary(Arc::new(file)));
        self.leave_out_same(&ids);
        let db = self.fonts.db();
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

    /// Leaves out the fonts of the system that these stand for. Android has a Noto Sans Thai without
    /// digits, and text would get some of its weights from there.
    fn leave_out_same(&mut self, added: &[fontdb::ID]) {
        let db = self.fonts.db();
        let added: Vec<_> = added
            .iter()
            .filter_map(|id| db.face(*id))
            .map(|f| (f.clone(), weights_of(db, f)))
            .collect();
        let same = |f: &&fontdb::FaceInfo| {
            let weight = f32::from(f.weight.0);
            !matches!(f.source, fontdb::Source::Binary(_))
                && added.iter().any(|(new, (light, bold))| {
                    new.style == f.style
                        && (light.min(*bold)..=light.max(*bold)).contains(&weight)
                        && new.families.iter().any(|(name, _)| is_named(f, name))
                })
        };
        for db in [self.fonts.db_mut(), &mut self.others] {
            let old: Vec<_> = db.faces().filter(same).map(|f| f.id).collect();
            old.into_iter().for_each(|id| db.remove_face(id));
        }
    }

    /// The best font with all digits that is not for emoji, and its weights.
    pub(super) fn font_with_digits(&self) -> Option<(String, Vec<(f32, f32)>)> {
        let db = self.fonts.db();
        let others = db.faces().filter(|f| !is_emoji(f)).filter_map(|f| f.families.first());
        let mut names = Self::FAMILIES.iter().copied().chain(others.map(|(name, _)| name.as_str()));
        let name = names.find(|name| self.covers(name, "0123456789"))?;
        let faces = db.faces().filter(|f| is_named(f, name));
        Some((name.to_owned(), faces.map(|f| weights_of(db, f)).collect()))
    }

    /// The names of all font families, those of the system and those that were added, in the order of
    /// the alphabet. It looks through all of them, so ask once and keep the list.
    pub fn families(&self) -> Vec<String> {
        let all = self.fonts.db().faces().chain(self.others.faces());
        // The first name is the English one. The system hides what begins with a dot.
        let names = all.filter_map(|f| f.families.first()).map(|(name, _)| name);
        let names: BTreeSet<_> = names.filter(|n| !n.starts_with(['.', '@'])).collect();
        let mut names: Vec<_> = names.into_iter().cloned().collect();
        names.sort_by_cached_key(|n| n.to_lowercase());
        names
    }

    /// Whether there is a font family with this name.
    pub fn has_family(&self, name: &str) -> bool {
        self.fonts.db().faces().chain(self.others.faces()).any(|f| is_named(f, name))
    }

    /// Family used for text, or `None` for the default of the font database.
    pub fn family(&self) -> Option<&str> {
        self.family.as_deref()
    }

    /// Switches to another font family.
    pub fn set_family(&mut self, name: impl Into<String>) {
        let name = name.into();
        self.bring_in(|f| is_named(f, &name));
        self.family = Some(name);
        self.forget_layouts();
    }

    /// Uses the fonts of the theme, for text and for code, or the usual ones again.
    pub(crate) fn follow(&mut self, wanted: [Option<&str>; 2], fallbacks: &[String]) {
        if !self.fallbacks.iter().map(|f| f.name()).eq(fallbacks) {
            self.fallbacks = fallbacks.iter().map(|name| Font::named(name)).collect();
            self.forget_layouts();
        }
        for (i, name) in wanted.into_iter().enumerate() {
            // The file of a better one may still come, and then there is a font more.
            let count = self.fonts.db().len() + self.others.len();
            let wanted = name.map(|n| (n, count));
            if self.asked[i].as_ref().map(|(n, count)| (n.as_str(), *count)) == wanted {
                continue;
            }
            self.asked[i] = wanted.map(|(n, count)| (n.to_owned(), count));
            let found = name.into_iter().flat_map(|names| names.split(',')).map(str::trim);
            let found = found.map(str::to_owned).find(|name| {
                let is = |f: &fontdb::FaceInfo| is_named(f, name);
                self.bring_in(is);
                self.fonts.db().faces().any(is)
            });
            if self.given[i] == found {
                continue;
            }
            let family = if i == 0 { &mut self.family } else { &mut self.mono_family };
            if self.given[i].is_none() {
                self.usual[i].clone_from(family);
            }
            *family = found.clone().or_else(|| self.usual[i].take());
            self.given[i] = found;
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
            let is = |f: &&fontdb::FaceInfo| family.as_ref().is_some_and(|n| is_named(f, n));
            *weights = Some(db.faces().filter(is).map(|f| weights_of(db, f)).collect());
        }
    }

    /// Makes a font ready that a text asks for. Returns whether it is there.
    fn find_named(&mut self, font: Font) -> bool {
        if let Some(known) = self.named.get(&font) {
            return known.is_some();
        }
        self.bring_in(|f| is_named(f, font.name()));
        let db = self.fonts.db();
        let faces = db.faces().filter(|f| is_named(f, font.name()));
        let weights: Vec<_> = faces.map(|f| weights_of(db, f)).collect();
        let there = !weights.is_empty();
        self.named.insert(font, there.then_some(weights));
        there
    }

    /// The font of a text, or of a part with a font and a width of its own.
    pub(super) fn family_of(
        &mut self,
        style: &TextStyle,
        (font, monospace): (Option<Font>, bool),
    ) -> Family {
        let asked = if monospace { [font, None] } else { [font, style.font] };
        let mut found = None;
        for font in asked.into_iter().flatten() {
            // Several names may stand there, the best first.
            let names = font.name().split(',').map(str::trim);
            let more = names.clone().nth(1).is_some();
            found = match more {
                true => names.map(Font::named).find(|f| self.find_named(*f)),
                false => Some(font).filter(|f| self.find_named(*f)),
            };
            if found.is_some() {
                break;
            }
        }
        let usual = Family::Usual { monospace: monospace || style.monospace };
        found.map_or(usual, Family::Named)
    }

    /// The weights that a font has.
    pub(super) fn weights_in(&self, family: Family) -> &[(f32, f32)] {
        let weights = match family {
            Family::Usual { monospace } => &self.weights[usize::from(monospace)],
            Family::Named(font) => self.named.get(&font).unwrap_or(&None),
        };
        weights.as_deref().unwrap_or_default()
    }

    /// Whether the theme names fonts for letters that others lack.
    pub(super) fn has_fallbacks(&self) -> bool {
        !self.fallbacks.is_empty()
    }

    /// The font of the theme for a letter with its marks that `family` lacks. `None` is for one that it
    /// has, and for one that none of them has.
    pub(super) fn fallback_for(&mut self, family: Family, letter: &str) -> Option<Font> {
        let key = (family, Box::from(letter));
        if let Some(known) = self.chosen.get(&key) {
            return *known;
        }
        let name = match family {
            Family::Usual { monospace: false } => self.family.as_deref(),
            Family::Usual { monospace: true } => self.mono_family.as_deref(),
            Family::Named(font) => Some(font.name()),
        };
        let has = name.is_some_and(|name| self.covers(name, letter));
        let found = if has {
            None
        } else {
            let fonts = self.fallbacks.clone();
            fonts.into_iter().find(|f| self.find_named(*f) && self.covers(f.name(), letter))
        };
        // Texts from elsewhere may have any number of odd letters.
        if self.chosen.len() >= MOST_CHOSEN {
            self.chosen.clear();
        }
        self.chosen.insert(key, found);
        found
    }

    /// Whether a font has all that can be seen of a letter.
    fn covers(&self, name: &str, letter: &str) -> bool {
        use skrifa::MetadataProvider;
        let db = self.fonts.db();
        let mut visible = letter.chars().filter(|c| is_visible(*c)).peekable();
        if visible.peek().is_none() {
            return true;
        }
        let face = db.faces().find(|f| is_named(f, name));
        let found = face.and_then(|f| {
            db.with_face_data(f.id, |data, index| {
                let map = skrifa::FontRef::from_index(data, index).ok()?.charmap();
                Some(visible.all(|c| map.map(c).is_some()))
            })
        });
        found.flatten().unwrap_or(false)
    }
}
