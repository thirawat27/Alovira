//! What a picture in the atlas is found by.

use std::hash::Hasher;

use alovira_core::Icon;
use alovira_core::text::GlyphKey;

use crate::plan::mix;

/// What an image in the atlas shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Glyph(GlyphKey),
    Icon(Icon, u32),
}

/// Hashes the few numbers of a [`Key`]. Every letter is looked up in every frame, and the usual
/// hasher would take most of that time.
#[derive(Default)]
pub(super) struct KeyHasher(u64);

impl Hasher for KeyHasher {
    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|b| self.write_u8(*b));
    }

    fn write_u8(&mut self, v: u8) {
        self.write_u64(v.into());
    }

    fn write_u16(&mut self, v: u16) {
        self.write_u64(v.into());
    }

    fn write_u32(&mut self, v: u32) {
        self.write_u64(v.into());
    }

    fn write_u64(&mut self, v: u64) {
        self.0 = mix(self.0, v);
    }

    fn write_usize(&mut self, v: usize) {
        self.write_u64(v as u64);
    }

    fn finish(&self) -> u64 {
        self.0
    }
}
