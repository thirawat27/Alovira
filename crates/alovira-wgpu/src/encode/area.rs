//! Areas in physical pixels, before they are whole ones.

use alovira_core::Rect;

use super::FARTHEST;
use crate::plan::Area;

pub(super) fn px(r: Rect, k: f32) -> [f32; 4] {
    let c = |v: f32| (v * k).clamp(-FARTHEST, FARTHEST);
    [c(r.min.x), c(r.min.y), c(r.max.x), c(r.max.y)]
}

/// The whole pixels that a rectangle touches. Every letter asks for them, and without special
/// instructions of the processor `f32::floor` would be a call into a library.
pub(super) fn outer(r: [f32; 4]) -> Area {
    let floor = |v: f32| (v as i32).saturating_sub((v < v as i32 as f32).into());
    let ceil = |v: f32| (v as i32).saturating_add((v > v as i32 as f32).into());
    Area::new(floor(r[0]), floor(r[1]), ceil(r[2]), ceil(r[3]))
}

pub(super) fn cut(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])]
}

pub(super) fn grown(a: [f32; 4], d: f32) -> [f32; 4] {
    [a[0] - d, a[1] - d, a[2] + d, a[3] + d]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_pixels_are_those_of_the_library() {
        let special = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 4e9, -4e9, -0.0, 1e-20, -1e-20];
        let small = (-900..900).map(|i| i as f32 / 16.0);
        let large = (-90..90).map(|i| i as f32 * 11_003.7);
        for v in small.chain(large).chain(special) {
            let (down, up) = (v.floor() as i32, v.ceil() as i32);
            assert_eq!(outer([v; 4]), Area::new(down, down, up, up), "{v}");
        }
    }
}
