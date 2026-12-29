//! Glyphs, and the pixels that they are drawn with.

use cosmic_text::{CacheKey, CacheKeyFlags, SwashContent, fontdb};

use super::TextEngine;
use crate::color::Color;
use crate::geometry::Vec2;

/// One glyph of a [`TextLayout`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[doc(hidden)]
pub struct Glyph {
    /// Place on the baseline, relative to the top left corner of the layout.
    pub position: Vec2,
    /// Font size in points.
    pub size: f32,
    /// Its color, when a [`Mark`] gives it one of its own.
    pub color: Option<Color>,
    pub(super) font: fontdb::ID,
    pub(super) index: u16,
    pub(super) weight: fontdb::Weight,
    pub(super) flags: CacheKeyFlags,
}

/// Identifies the pixels of a glyph at one size and sub-pixel offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[doc(hidden)]
pub struct GlyphKey(CacheKey);

impl Glyph {
    /// Key of the pixels of this glyph, and the whole pixel they are placed at, when the
    /// layout is drawn at `origin` in physical pixels.
    pub fn place(&self, origin: Vec2, scale: f32) -> (GlyphKey, [i32; 2]) {
        // Baselines sit on whole pixels, so rows of text are equally sharp.
        let p = (origin.x + self.position.x * scale, (origin.y + self.position.y * scale).round());
        let (key, x, y) =
            CacheKey::new(self.font, self.index, self.size * scale, p, self.weight, self.flags);
        (GlyphKey(key), [x, y])
    }

    /// Key of the pixels of this glyph on a whole pixel.
    pub fn key(&self, scale: f32) -> GlyphKey {
        let size = self.size * scale;
        GlyphKey(CacheKey::new(self.font, self.index, size, (0.0, 0.0), self.weight, self.flags).0)
    }
}

/// Pixels of a glyph.
#[derive(Clone, Debug, PartialEq)]
#[doc(hidden)]
pub struct GlyphImage {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Offset from the glyph position to the left edge, in pixels.
    pub left: i32,
    /// Offset from the baseline up to the top edge, in pixels.
    pub top: i32,
    /// Whether the glyph brings its own colors, such as an emoji.
    pub colored: bool,
    /// Coverage with 1 byte per pixel, or RGBA with 4 when `colored`.
    pub data: Vec<u8>,
}

impl TextEngine {
    /// Draws one glyph into pixels. `None` for glyphs without any, such as a space.
    #[doc(hidden)]
    pub fn rasterize(&mut self, key: GlyphKey) -> Option<GlyphImage> {
        let image = self.raster.get_image_uncached(&mut self.fonts, key.0)?;
        let (width, height) = (image.placement.width, image.placement.height);
        if width == 0 || height == 0 {
            return None;
        }
        let (colored, data) = match image.content {
            SwashContent::Mask => (false, image.data),
            SwashContent::Color => (true, image.data),
            // Coverage per color channel is averaged: glass behind text has no fixed color
            // that sub-pixel rendering could rely on.
            SwashContent::SubpixelMask => {
                let gray = |p: &[u8]| ((p[0] as u16 + p[1] as u16 + p[2] as u16) / 3) as u8;
                (false, image.data.as_chunks::<4>().0.iter().map(|p| gray(p)).collect())
            }
        };
        let (left, top) = (image.placement.left, image.placement.top);
        Some(GlyphImage { width, height, left, top, colored, data })
    }
}
