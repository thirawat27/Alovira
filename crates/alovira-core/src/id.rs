//! Stable identity of widgets across frames.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, DefaultHasher, Hash, Hasher};

/// Identifies a widget, region or animation from one frame to the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Id(u64);

impl Id {
    /// An id from anything that can be hashed.
    pub fn new(source: impl Hash) -> Self {
        Self::hash(0, source)
    }

    /// An id for a part of this one.
    pub fn with(self, child: impl Hash) -> Self {
        Self::hash(self.0, child)
    }

    /// An id from its raw number.
    pub const fn from_value(value: u64) -> Self {
        Self(value)
    }

    /// The raw number, never zero for ids made from names.
    pub const fn value(self) -> u64 {
        self.0
    }

    fn hash(seed: u64, source: impl Hash) -> Self {
        let mut h = DefaultHasher::new();
        seed.hash(&mut h);
        source.hash(&mut h);
        Self(h.finish().max(1))
    }
}

/// A map whose keys are made of ids.
pub(crate) type IdMap<K, V> = HashMap<K, V, BuildHasherDefault<IdHasher>>;

/// Hashes keys made of ids. These are hashes already, so they only have to be mixed.
#[derive(Default)]
pub(crate) struct IdHasher(u64);

impl Hasher for IdHasher {
    fn write_u64(&mut self, v: u64) {
        let x = (self.0.rotate_left(23) ^ v).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.0 = x ^ (x >> 32);
    }

    fn write(&mut self, bytes: &[u8]) {
        let (words, rest) = bytes.as_chunks::<8>();
        words.iter().for_each(|w| self.write_u64(u64::from_le_bytes(*w)));
        rest.iter().for_each(|b| self.write_u64(u64::from(*b)));
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn children_differ_by_parent_and_name() {
        let (a, b) = (Id::new("a"), Id::new("b"));
        assert_eq!(a.with(1), Id::new("a").with(1));
        assert_ne!(a.with(1), a.with(2));
        assert_ne!(a.with(1), b.with(1));
        assert_ne!(a, a.with("a"));
    }
}
