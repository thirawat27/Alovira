//! Stable identity of widgets across frames.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hash, Hasher};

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
        let mut h = NameHasher(NameHasher::START);
        // On its own, or an id in another one would be the same as the other one in it.
        seed.hash(&mut h);
        source.hash(&mut h);
        Self(h.finish().max(1))
    }
}

/// Turns names into ids. Every widget has some of them in every frame, and the hasher of the standard
/// library, which also withstands attacks, would take a good part of the time of a page.
struct NameHasher(u64);

impl NameHasher {
    const START: u64 = 0x243F_6A88_85A3_08D3;

    /// Multiplies to twice the width and folds the halves, so every bit reaches all others. Values
    /// of other types get another `factor`: the number 1 is not the letter with this number.
    const fn fold(&mut self, value: u64, factor: u64) {
        let wide = (self.0 ^ value) as u128 * factor as u128;
        self.0 = (wide as u64 ^ (wide >> 64) as u64).wrapping_add(factor);
    }
}

impl Hasher for NameHasher {
    fn write(&mut self, bytes: &[u8]) {
        const WORD: u64 = 0x9E37_79B9_7F4A_7C15;
        const LAST: u64 = 0xA076_1D64_78BD_642F;
        let (words, rest) = bytes.as_chunks::<8>();
        words.iter().for_each(|w| self.fold(u64::from_le_bytes(*w), WORD));
        // The number of bytes stands above them, and there are fewer than eight.
        let last = rest.iter().rev().fold(rest.len() as u64, |all, b| all << 8 | u64::from(*b));
        self.fold(last, LAST);
    }

    fn write_u8(&mut self, v: u8) {
        self.fold(v.into(), 0xE703_7ED1_A0B4_28DB);
    }

    fn write_u16(&mut self, v: u16) {
        self.fold(v.into(), 0x8EBC_6AF0_9C88_C6E3);
    }

    fn write_u32(&mut self, v: u32) {
        self.fold(v.into(), 0x5899_65CC_7537_4CC3);
    }

    fn write_u64(&mut self, v: u64) {
        self.fold(v, 0x1D8E_4E27_C47D_124F);
    }

    fn write_usize(&mut self, v: usize) {
        self.fold(v as u64, 0xEB44_ACCA_B455_D165);
    }

    fn finish(&self) -> u64 {
        let mut end = Self(self.0);
        end.fold(0, 0xD6E8_FEB8_6659_FD93);
        end.0
    }
}

/// Counts how often each name was given in a region. There are very many regions and most have a few
/// names, so the first ones are kept in place.
#[derive(Default)]
pub(crate) struct Names {
    first: [(u64, u32); Self::PLACES],
    len: usize,
    others: Option<Box<IdMap<Id, u32>>>,
}

impl Names {
    const PLACES: usize = 6;

    /// Counts a name, and tells how often it was there before.
    pub fn count(&mut self, id: Id) -> u32 {
        let known = &mut self.first[..self.len];
        let uses = if let Some(at) = known.iter().position(|(name, _)| *name == id.0) {
            &mut self.first[at].1
        } else if self.len < Self::PLACES {
            self.len += 1;
            let new = &mut self.first[self.len - 1];
            new.0 = id.0;
            &mut new.1
        } else {
            self.others.get_or_insert_default().entry(id).or_default()
        };
        *uses += 1;
        *uses - 1
    }
}

/// A map whose keys are made of ids.
pub(crate) type IdMap<K, V> = HashMap<K, V, BuildHasherDefault<IdHasher>>;

/// Hashes keys made of ids. These are hashes already, so they only have to be mixed.
#[derive(Clone, Copy, Default)]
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

    #[test]
    fn every_name_is_counted_on_its_own() {
        for kinds in [1, 2, Names::PLACES, Names::PLACES + 1, 50] {
            let mut names = Names::default();
            for before in 0..5 {
                assert!((0..kinds).all(|i| names.count(Id::new(i)) == before), "{kinds}");
            }
        }
    }

    /// Names are often numbers or differ in one letter, and none of them may share an id.
    #[test]
    fn names_that_are_alike_get_other_ids() {
        let mut all = std::collections::HashSet::new();
        let mut add = |id: Id| assert!(all.insert(id), "twice the same");
        let roots = [Id::new("page"), Id::new("pagf"), Id::new(0.5_f32.to_bits()), Id::new('c')];
        for root in roots {
            add(root);
            for i in 0..20_000_u64 {
                add(root.with(i));
                add(root.with(i as u32));
                add(root.with(i as usize));
                add(root.with((i, 1_u64)));
                add(root.with((1_u64, i + 2)));
                add(root.with((i + 1) << 40));
                add(root.with(format!("row {i}")));
            }
            for other in roots {
                add(root.with(other));
            }
            for n in 0..40 {
                add(root.with("a".repeat(n)));
                add(root.with("\0".repeat(n + 1)));
            }
        }
        // Tables take the lowest bits, so they have to be as good as the others.
        let mut low = [0_u32; 256];
        all.iter().for_each(|id| low[(id.value() & 255) as usize] += 1);
        let usual = all.len() as u32 / 256;
        assert!(low.iter().all(|n| n.abs_diff(usual) < usual / 5), "{low:?}");
    }
}
