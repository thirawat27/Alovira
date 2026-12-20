//! Colors with straight alpha in the sRGB space.

/// A color. Parts are sRGB encoded, alpha is not multiplied in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    /// Red, 0 to 1.
    pub r: f32,
    /// Green, 0 to 1.
    pub g: f32,
    /// Blue, 0 to 1.
    pub b: f32,
    /// Opacity, 0 to 1.
    pub a: f32,
}

impl Default for Color {
    fn default() -> Self {
        Self::TRANSPARENT
    }
}

#[allow(missing_docs)]
impl Color {
    pub const TRANSPARENT: Self = Self { r: 0.0, g: 0.0, b: 0.0, a: 0.0 };
    pub const BLACK: Self = Self::gray(0.0);
    pub const WHITE: Self = Self::gray(1.0);
    pub const RED: Self = Self::hex(0xFF3B30);
    pub const ORANGE: Self = Self::hex(0xFF9500);
    pub const YELLOW: Self = Self::hex(0xFFCC00);
    pub const GREEN: Self = Self::hex(0x34C759);
    pub const MINT: Self = Self::hex(0x16C2B0);
    pub const TEAL: Self = Self::hex(0x30B0C7);
    pub const BLUE: Self = Self::hex(0x0A84FF);
    pub const INDIGO: Self = Self::hex(0x5856D6);
    pub const PURPLE: Self = Self::hex(0xAF52DE);
    pub const PINK: Self = Self::hex(0xFF2D6F);
    pub const BROWN: Self = Self::hex(0x9C7E5E);
}

impl Color {
    /// An opaque color from parts between 0 and 1.
    pub const fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    /// A color with opacity.
    pub const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    /// An opaque gray.
    pub const fn gray(v: f32) -> Self {
        Self::rgb(v, v, v)
    }

    /// An opaque color from a number such as `0x0A84FF`.
    pub const fn hex(v: u32) -> Self {
        Self::rgb(
            ((v >> 16) & 255) as f32 / 255.0,
            ((v >> 8) & 255) as f32 / 255.0,
            (v & 255) as f32 / 255.0,
        )
    }

    /// The same color with another opacity.
    pub const fn alpha(self, a: f32) -> Self {
        Self { a, ..self }
    }

    /// The same color with its opacity multiplied.
    pub fn fade(self, k: f32) -> Self {
        Self { a: self.a * k, ..self }
    }

    /// Linear blend. Opacity weighs the colors, so a transparent end adds no tint.
    pub fn lerp(self, other: Self, t: f32) -> Self {
        let a = self.a + (other.a - self.a) * t;
        if a <= 0.0 {
            return Self { a: 0.0, ..self };
        }
        let mix = |x: f32, y: f32| (x * self.a * (1.0 - t) + y * other.a * t) / a;
        Self { r: mix(self.r, other.r), g: mix(self.g, other.g), b: mix(self.b, other.b), a }
    }

    /// Perceived brightness, 0 to 1, ignoring opacity.
    pub fn luma(self) -> f32 {
        0.2126 * self.r + 0.7152 * self.g + 0.0722 * self.b
    }

    /// Black or white, whichever suits a label on this color. White is preferred on
    /// saturated colors, where black would win by contrast ratio alone.
    pub fn contrasting(self) -> Self {
        if self.relative_luminance() > 0.45 { Self::BLACK } else { Self::WHITE }
    }

    /// Luminance in linear light, as used by contrast ratios.
    pub fn relative_luminance(self) -> f32 {
        let [r, g, b, _] = self.to_linear();
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    /// Contrast ratio between two opaque colors, 1 to 21.
    pub fn contrast(self, other: Self) -> f32 {
        let (a, b) = (self.relative_luminance() + 0.05, other.relative_luminance() + 0.05);
        a.max(b) / a.min(b)
    }

    /// Parts in linear light, with straight alpha.
    pub fn to_linear(self) -> [f32; 4] {
        let f = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
        [f(self.r), f(self.g), f(self.b), self.a]
    }

    /// Parts as stored, with straight alpha.
    pub const fn to_array(self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }

    /// A color from hue, saturation and value, each 0 to 1. The hue wraps around.
    pub fn from_hsv(h: f32, s: f32, v: f32) -> Self {
        let part = |n: f32| {
            let k = (n + h.rem_euclid(1.0) * 6.0) % 6.0;
            v - v * s * k.min(4.0 - k).clamp(0.0, 1.0)
        };
        Self::rgb(part(5.0), part(3.0), part(1.0))
    }

    /// Hue, saturation and value, each 0 to 1.
    pub fn to_hsv(self) -> [f32; 3] {
        let max = self.r.max(self.g).max(self.b);
        let d = max - self.r.min(self.g).min(self.b);
        let h = if d <= 0.0 {
            0.0
        } else if max == self.r {
            ((self.g - self.b) / d).rem_euclid(6.0)
        } else if max == self.g {
            (self.b - self.r) / d + 2.0
        } else {
            (self.r - self.g) / d + 4.0
        };
        [h / 6.0, if max > 0.0 { d / max } else { 0.0 }, max]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsv_round_trip() {
        for c in [Color::RED, Color::GREEN, Color::BLUE, Color::PINK, Color::gray(0.4)] {
            let [h, s, v] = c.to_hsv();
            let d = Color::from_hsv(h, s, v);
            assert!((c.r - d.r).abs() + (c.g - d.g).abs() + (c.b - d.b).abs() < 1e-4, "{c:?}");
        }
    }

    #[test]
    fn transparent_end_adds_no_tint() {
        let c = Color::WHITE.lerp(Color::TRANSPARENT, 0.5);
        assert_eq!((c.r, c.a), (1.0, 0.5));
    }

    #[test]
    fn labels_are_readable() {
        assert_eq!(Color::BLUE.contrasting(), Color::WHITE);
        assert_eq!(Color::YELLOW.contrasting(), Color::BLACK);
        assert!((Color::BLACK.contrast(Color::WHITE) - 21.0).abs() < 0.01);
    }
}
