//! Numbers that tell whether something changed.

/// Folds a value into a hash. The order matters.
pub const fn mix(hash: u64, value: u64) -> u64 {
    let x = (hash.rotate_left(23) ^ value).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^ (x >> 29)
}

/// Folds a hash into another one, in an order that matters. Processors do this for several tiles
/// at once, which they cannot do with [`mix`]. It takes values that are mixed well already.
pub(super) const fn follow(hash: u64, value: u64) -> u64 {
    hash.wrapping_add(hash << 3).wrapping_add(value)
}

/// Hash of a row of tiles.
pub(super) fn digest(tiles: &[u64]) -> u64 {
    const LANES: usize = 4;
    let (blocks, rest) = tiles.as_chunks::<LANES>();
    let mut lanes = [tiles.len() as u64; LANES];
    for block in blocks {
        for (lane, t) in lanes.iter_mut().zip(block) {
            *lane = follow(*lane, *t);
        }
    }
    lanes.iter().chain(rest).fold(0, |all, v| mix(all, *v))
}

/// Hash of raw data.
pub fn hash_bytes(seed: u64, bytes: &[u8]) -> u64 {
    let mut h = mix(seed, bytes.len() as u64);
    let (words, rest) = bytes.as_chunks::<8>();
    for w in words {
        h = mix(h, u64::from_le_bytes(*w));
    }
    for b in rest {
        h = mix(h, u64::from(*b));
    }
    h
}
