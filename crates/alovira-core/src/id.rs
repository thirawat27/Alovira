//! Stable identity of widgets across frames.

use std::hash::{DefaultHasher, Hash, Hasher};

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
