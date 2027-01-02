//! Layouts that are kept for as long as they are shown, and a while longer.

use std::hash::Hasher;
use std::sync::Arc;

use cosmic_text::ShapeRunCache;

use super::layout::TextLayout;
use super::mark::Span;
use super::{Font, FontFeature, TextAlign, TextEngine, TextStyle, Weight};
use crate::id::IdHasher;

/// What a layout was made with, besides its text and marks.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct LayoutLook {
    size: u32,
    weight: Weight,
    font: Option<Font>,
    monospace: bool,
    italic: bool,
    line_height: u32,
    spacing: u32,
    align: TextAlign,
    features: &'static [FontFeature],
    max_lines: usize,
    width: Option<u32>,
    mirrored: bool,
}

impl LayoutLook {
    pub(super) fn new(style: &TextStyle, width: Option<f32>, mirrored: bool) -> Self {
        Self {
            size: style.size.to_bits(),
            weight: style.weight,
            font: style.font,
            monospace: style.monospace,
            italic: style.italic,
            line_height: style.line_height.to_bits(),
            spacing: style.letter_spacing.to_bits(),
            align: style.align,
            features: style.features,
            max_lines: style.max_lines,
            width: width.map(f32::to_bits),
            mirrored,
        }
    }

    /// The same for lines of any width that have room for all of a text.
    pub(super) fn with_room(self) -> Self {
        // No width has these bits, as it is a number.
        Self { width: Some(u32::MAX), ..self }
    }

    /// Where such a layout is in the cache.
    pub(super) fn key(&self, text: &str, parts: &[Span]) -> u64 {
        self.key_from(self.hash(text, parts))
    }

    /// The same, from the hash of everything but the width, which takes longer.
    pub(super) fn key_from(&self, mut hash: IdHasher) -> u64 {
        hash.write_u64(self.width.map_or(u64::MAX, u64::from));
        hash.finish()
    }

    /// A hash of everything but the width.
    pub(super) fn hash(&self, text: &str, parts: &[Span]) -> IdHasher {
        let pair = |a: u32, b: u32| u64::from(a) << 32 | u64::from(b);
        let mut h = IdHasher::default();
        h.write_u64(pair(self.size, self.line_height));
        let flags = u32::from(self.monospace) | u32::from(self.italic) << 1;
        let flags = flags | u32::from(self.mirrored) << 8;
        h.write_u64(pair(self.weight.number().into(), flags | (self.align as u32) << 2));
        h.write_u64(pair(self.spacing, self.features.len() as u32));
        for f in self.features {
            h.write_u64(pair(u32::from_be_bytes(f.tag), f.value));
        }
        if let Some(font) = self.font {
            h.write(font.name().as_bytes());
        }
        h.write_u64(self.max_lines as u64);
        h.write_u64(text.len() as u64);
        h.write(text.as_bytes());
        for p in parts {
            h.write_u64(p.range.end as u64);
            p.mark.bits().iter().for_each(|b| h.write_u64((*b).into()));
            if let Some(font) = p.mark.font {
                h.write(font.name().as_bytes());
            }
        }
        h
    }
}

pub(super) struct Cached {
    pub(super) layout: Arc<TextLayout>,
    pub(super) look: LayoutLook,
    pub(super) marks: Vec<(usize, [u32; 12], Option<Font>)>,
    pub(super) used: u64,
    pub(super) time: f64,
}

impl Cached {
    /// Whether it was made of this. Another text may have the same hash.
    pub(super) fn is_of(&self, text: &str, parts: &[Span], look: LayoutLook) -> bool {
        self.look == look
            && self.layout.text == text
            && self.marks.len() == parts.len()
            && self
                .marks
                .iter()
                .zip(parts)
                .all(|(m, p)| *m == (p.range.end, p.mark.bits(), p.mark.font))
    }
}

impl TextEngine {
    /// Bytes for layouts that nobody shows. This is some thousand short texts, which are enough to
    /// go back and forth. Without a limit, a long table that scrolls fills the memory.
    pub(super) const ROOM: usize = 8 << 20;

    /// Keeps unused layouts for this many frames and seconds, whichever is longer. When they need
    /// much memory, the oldest go earlier.
    pub fn set_retention(&mut self, frames: u64, seconds: f64) {
        self.retention = (frames, seconds);
    }

    /// Starts a frame at `now` seconds and drops layouts that were not used for long. Lines
    /// are a whole number of physical pixels high, so `pixels_per_point` is needed too.
    #[doc(hidden)]
    pub fn begin_frame(&mut self, now: f64, pixels_per_point: f32) {
        if self.pixels != pixels_per_point && pixels_per_point > 0.0 {
            self.pixels = pixels_per_point;
            self.forget_layouts();
        }
        self.frame += 1;
        self.now = now;
        if self.frame.is_multiple_of(64) {
            let (frame, (frames, seconds)) = (self.frame, self.retention);
            self.keep(|c| frame - c.used <= frames || now - c.time <= seconds);
        }
        if self.kept > self.room {
            self.drop_oldest();
        }
        if self.shaped > Self::MOST_SHAPED {
            self.forget_words();
        }
    }

    /// Bytes of text after which the words of older texts are forgotten.
    pub(super) const MOST_SHAPED: usize = 16 << 10;

    /// The same within one frame, in which a whole book would fill the memory.
    pub(super) const MOST_AT_ONCE: usize = 128 << 10;

    /// Forgets the glyphs of all words. Those that are needed again are found again.
    pub(super) fn forget_words(&mut self) {
        self.fonts.shape_run_cache = ShapeRunCache::default();
        self.shaped = 0;
    }

    fn keep(&mut self, wanted: impl Fn(&Cached) -> bool) {
        self.cache.retain(|_, c| wanted(c));
        self.kept = self.cache.values().map(|c| c.layout.bytes()).sum();
    }

    /// Drops layouts until those that nobody shows need half of their room.
    fn drop_oldest(&mut self) {
        // What the last frame has shown stays, however much it is.
        let last = self.frame - 1;
        let unused = self.cache.values().filter(|c| c.used < last);
        let mut unused: Vec<_> = unused.map(|c| (c.used, c.layout.bytes())).collect();
        unused.sort_unstable_by(|a, b| b.cmp(a));
        let mut left = Self::ROOM / 2;
        let too_much = unused.iter().find(|(_, bytes)| {
            let fits = *bytes <= left;
            left = left.saturating_sub(*bytes);
            !fits
        });
        if let Some(&(oldest, _)) = too_much {
            self.keep(|c| c.used > oldest);
        }
        let shown = self.cache.values().filter(|c| c.used >= last);
        self.room = shown.map(|c| c.layout.bytes()).sum::<usize>() + Self::ROOM;
    }

    pub(super) fn forget_layouts(&mut self) {
        self.weights = [None, None];
        self.named.clear();
        self.chosen.clear();
        self.forget_words();
        self.cache.clear();
        self.long.clear();
        (self.kept, self.room) = (0, Self::ROOM);
    }

    /// Bytes of all text that was ever shaped, for tests of how much work something makes.
    #[doc(hidden)]
    pub fn shaped_bytes(&self) -> u64 {
        self.shaped_ever
    }

    /// Number of remembered layouts.
    pub fn cached_layouts(&self) -> usize {
        self.cache.len()
    }
}
