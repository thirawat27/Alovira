//! Reads GIF files. The pictures stay packed until they are shown, as a film would need far too much memory.

use std::ops::Range;
use std::time::Duration;

/// What happens to a picture before the next one comes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum After {
    Stays,
    Cleared,
    /// The one before comes back.
    Undone,
}

#[derive(Clone, Debug)]
struct Frame {
    /// Left, top, width and height.
    place: [usize; 4],
    /// Where its colors are in the file, and where the packed pixels begin.
    colors: Option<Range<usize>>,
    data: usize,
    interlaced: bool,
    clear: Option<u8>,
    after: After,
    wait: Duration,
}

/// A GIF file and the picture of it that is shown.
#[derive(Clone, Debug)]
pub(super) struct Gif {
    bytes: Vec<u8>,
    pub width: usize,
    pub height: usize,
    frames: Vec<Frame>,
    /// How often it plays. Zero is for ever.
    pub plays: u32,
    canvas: Vec<u8>,
    before: Vec<u8>,
    /// The picture that the canvas has.
    shown: Option<usize>,
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let part = self.bytes.get(self.at..self.at.checked_add(n)?)?;
        self.at += n;
        Some(part)
    }

    fn byte(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }

    fn number(&mut self) -> Option<usize> {
        self.take(2).map(|b| usize::from(u16::from_le_bytes([b[0], b[1]])))
    }

    /// Colors, if the flags say that there are some.
    fn colors(&mut self, flags: u8) -> Option<Option<Range<usize>>> {
        if flags & 0x80 == 0 {
            return Some(None);
        }
        let from = self.at;
        self.take(3 << ((flags & 7) + 1))?;
        Some(Some(from..self.at))
    }

    /// Goes behind the blocks that begin here.
    fn skip_blocks(&mut self) -> Option<()> {
        loop {
            match self.byte()? {
                0 => return Some(()),
                n => _ = self.take(usize::from(n))?,
            }
        }
    }
}

impl Gif {
    /// More pixels than this are no picture for a screen, but a way to take all memory.
    const MOST: usize = 1 << 26;

    /// `None` if it is no GIF file with a picture. One that ends too early has the pictures until there.
    pub fn new(bytes: Vec<u8>) -> Option<Self> {
        let mut r = Reader { bytes: &bytes, at: 0 };
        if !matches!(r.take(6)?, b"GIF87a" | b"GIF89a") {
            return None;
        }
        let (width, height) = (r.number()?, r.number()?);
        if width == 0 || height == 0 || width * height > Self::MOST {
            return None;
        }
        let flags = r.byte()?;
        r.take(2)?;
        let all_colors = r.colors(flags)?;
        let mut frames = Vec::new();
        // Without a word about it, a film plays once.
        let mut plays = 1;
        while read_block(&mut r, all_colors.as_ref(), &mut frames, &mut plays) == Some(true) {}
        if frames.is_empty() {
            return None;
        }
        let canvas = vec![0; width * height * 4];
        let before = Vec::new();
        Some(Self { bytes, width, height, frames, plays, canvas, before, shown: None })
    }

    pub fn count(&self) -> usize {
        self.frames.len()
    }

    pub fn wait(&self, i: usize) -> Duration {
        self.frames[i].wait
    }

    /// The pixels of a picture. Going back begins at the first one, as each only has what changed.
    pub fn picture(&mut self, i: usize) -> &[u8] {
        let i = i.min(self.frames.len() - 1);
        let from = self.shown.filter(|s| *s <= i).map_or(0, |s| s + 1);
        if from == 0 {
            self.canvas.fill(0);
        }
        for next in from..=i {
            if next > 0 {
                self.finish(next - 1);
            }
            if self.frames[next].after == After::Undone {
                self.before.clone_from(&self.canvas);
            }
            self.draw(next);
        }
        self.shown = Some(i);
        &self.canvas
    }

    fn finish(&mut self, i: usize) {
        let frame = &self.frames[i];
        match frame.after {
            After::Stays => {}
            After::Undone => std::mem::swap(&mut self.canvas, &mut self.before),
            After::Cleared => {
                let [x, y, w, h] = frame.place;
                let right = (x + w).min(self.width);
                for row in y..(y + h).min(self.height) {
                    if x < right {
                        let line = row * self.width;
                        self.canvas[(line + x) * 4..(line + right) * 4].fill(0);
                    }
                }
            }
        }
    }

    fn draw(&mut self, i: usize) {
        let frame = &self.frames[i];
        let [x, y, w, h] = frame.place;
        let colors = frame.colors.clone().map_or(&[][..], |c| &self.bytes[c]);
        // A picture can be far larger than the canvas. Nobody sees what is below it, and no picture has more
        // pixels than the largest canvas.
        let seen = if frame.interlaced { h } else { h.min(self.height.saturating_sub(y)) };
        let most = (w * seen).min(Self::MOST);
        let mut rows = rows(h, frame.interlaced);
        let (mut row, mut column) = (rows.next(), 0);
        let canvas = &mut self.canvas;
        let (width, height) = (self.width, self.height);
        unpack(&self.bytes[frame.data..], most, |pixels| {
            for pixel in pixels {
                let Some(now) = row else { return };
                let at = (x + column, y + now);
                if Some(*pixel) != frame.clear && at.0 < width && at.1 < height {
                    let from = usize::from(*pixel) * 3;
                    if let Some(color) = colors.get(from..from + 3) {
                        let to = (at.1 * width + at.0) * 4;
                        canvas[to..to + 3].copy_from_slice(color);
                        canvas[to + 3] = 255;
                    }
                }
                column += 1;
                if column == w {
                    (row, column) = (rows.next(), 0);
                }
            }
        });
    }
}

/// Reads until behind the next picture. `Some(false)` at the end of the file.
fn read_block(
    r: &mut Reader,
    all: Option<&Range<usize>>,
    frames: &mut Vec<Frame>,
    plays: &mut u32,
) -> Option<bool> {
    let (mut clear, mut after, mut wait) = (None, After::Stays, 0);
    loop {
        match r.byte()? {
            0x21 => match r.byte()? {
                0xF9 => {
                    let size = usize::from(r.byte()?);
                    let part = r.take(size)?;
                    if let [flags, a, b, none, ..] = *part {
                        clear = (flags & 1 == 1).then_some(none);
                        wait = u64::from(u16::from_le_bytes([a, b]));
                        after = match flags >> 2 & 7 {
                            2 => After::Cleared,
                            3 => After::Undone,
                            _ => After::Stays,
                        };
                    }
                    r.skip_blocks()?;
                }
                0xFF => {
                    let size = usize::from(r.byte()?);
                    let name = r.take(size)?;
                    if matches!(name, b"NETSCAPE2.0" | b"ANIMEXTS1.0")
                        && let [3, 1, a, b] = *r.bytes.get(r.at..r.at + 4)?
                    {
                        // It counts how often it plays again.
                        *plays = match u16::from_le_bytes([a, b]) {
                            0 => 0,
                            again => u32::from(again) + 1,
                        };
                    }
                    r.skip_blocks()?;
                }
                _ => r.skip_blocks()?,
            },
            0x2C => {
                let place = [r.number()?, r.number()?, r.number()?, r.number()?];
                let flags = r.byte()?;
                let colors = r.colors(flags)?.or(all.cloned());
                let data = r.at;
                r.byte()?;
                // One that is cut off still has its first lines.
                let whole = r.skip_blocks().is_some();
                // As in browsers: whoever wrote that there is no wait did not mean it.
                let wait = Duration::from_millis(if wait <= 1 { 100 } else { wait * 10 });
                let interlaced = flags & 0x40 != 0;
                frames.push(Frame { place, colors, data, interlaced, clear, after, wait });
                return Some(whole);
            }
            0x3B => return Some(false),
            // Some files have zeros between their blocks.
            0 => {}
            _ => return None,
        }
    }
}

/// The rows of a picture in the order in which they are in the file.
fn rows(height: usize, interlaced: bool) -> impl Iterator<Item = usize> {
    let passes: &[(usize, usize)] =
        if interlaced { &[(0, 8), (4, 8), (2, 4), (1, 2)] } else { &[(0, 1)] };
    passes.iter().flat_map(move |(from, step)| (*from..height).step_by(*step))
}

/// Unpacks blocks of codes. Each stands for a row of pixels: one that came before and one more pixel.
fn unpack(bytes: &[u8], most: usize, mut pixels: impl FnMut(&[u8])) {
    const CODES: usize = 4096;
    let Some((&least, mut rest)) = bytes.split_first() else { return };
    if !(1..=11).contains(&least) {
        return;
    }
    let (clear, end) = (1usize << least, (1usize << least) + 1);
    // For each code the one that it goes on from, its last pixel, and how long it is.
    let mut before = [0u16; CODES];
    let mut last = [0u8; CODES];
    let mut long = [0u16; CODES];
    for i in 0..clear {
        (last[i], long[i]) = (i as u8, 1);
    }
    let mut row = Vec::with_capacity(CODES);
    let (mut next, mut size) = (end + 1, u32::from(least) + 1);
    let mut old: Option<usize> = None;
    let (mut bits, mut there, mut count) = (0u32, 0u32, 0);
    while let Some((&n, behind)) = rest.split_first() {
        if n == 0 || count >= most {
            return;
        }
        let block = &behind[..usize::from(n).min(behind.len())];
        rest = &behind[block.len()..];
        for byte in block {
            bits |= u32::from(*byte) << there;
            there += 8;
            while there >= size {
                let code = (bits & ((1 << size) - 1)) as usize;
                bits >>= size;
                there -= size;
                if code == clear {
                    (next, size, old) = (end + 1, u32::from(least) + 1, None);
                    continue;
                }
                // Only the code that comes next may be used before it is known.
                if code == end || code > next || (code == next && old.is_none()) {
                    return;
                }
                // It is the one before, and the first pixel of that again.
                let known = if code == next { old.unwrap_or(0) } else { code };
                row.clear();
                let mut at = known;
                for _ in 0..long[known] {
                    row.push(last[at]);
                    at = usize::from(before[at]);
                }
                row.reverse();
                let Some(&first) = row.first() else { return };
                if code == next {
                    row.push(first);
                }
                if let Some(old) = old
                    && next < CODES
                {
                    (before[next], last[next], long[next]) = (old as u16, first, long[old] + 1);
                    next += 1;
                    if next == 1 << size && size < 12 {
                        size += 1;
                    }
                }
                old = Some(code);
                count += row.len();
                pixels(&row);
            }
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// Packs pixels without packing them: each has a code of its own.
    fn packed(pixels: &[u8]) -> Vec<u8> {
        let (mut bits, mut there, mut bytes) = (0u32, 0, Vec::new());
        // Nine bits for eight. It begins anew before a code needs ten.
        let mut put = |code: u32| {
            bits |= code << there;
            there += 9;
            while there >= 8 {
                bytes.push(bits as u8);
                bits >>= 8;
                there -= 8;
            }
        };
        for part in pixels.chunks(200) {
            put(256);
            part.iter().for_each(|p| put(u32::from(*p)));
        }
        put(257);
        put(0);
        let mut out = vec![8];
        for block in bytes.chunks(255) {
            out.push(block.len() as u8);
            out.extend(block);
        }
        out.push(0);
        out
    }

    pub const RED: [u8; 4] = [255, 0, 0, 255];
    pub const BLUE: [u8; 4] = [0, 0, 255, 255];
    pub const NONE: [u8; 4] = [0; 4];

    /// A film of 2 by 2 pixels. Each picture has a wait, what happens after it, a place and its pixels, of which 0
    /// is red, 1 blue and 2 nothing.
    pub fn film(pictures: &[(u8, u8, [u8; 4], &[u8])], again: Option<u8>) -> Vec<u8> {
        let mut f = b"GIF89a\x02\0\x02\0\x81\0\0".to_vec();
        f.extend([255, 0, 0, 0, 0, 255, 9, 9, 9, 0, 0, 0]);
        if let Some(again) = again {
            f.extend(b"\x21\xFF\x0BNETSCAPE2.0\x03\x01");
            f.extend([again, 0, 0]);
        }
        for (wait, after, [x, y, w, h], pixels) in pictures {
            f.extend([0x21, 0xF9, 4, after << 2 | 1, *wait, 0, 2, 0]);
            f.extend([0x2C, *x, 0, *y, 0, *w, 0, *h, 0, 0]);
            f.extend(packed(pixels));
        }
        f.push(0x3B);
        f
    }

    fn colors(pixels: &[u8]) -> Vec<[u8; 4]> {
        pixels.chunks(4).map(|c| [c[0], c[1], c[2], c[3]]).collect()
    }

    #[test]
    fn pictures_build_on_each_other() {
        let whole = [0, 0, 2, 2];
        let file = film(
            &[
                (5, 1, whole, &[0, 0, 0, 2]),
                (0, 3, [1, 0, 1, 2], &[1, 1]),
                (7, 2, [0, 1, 1, 1], &[1]),
                (7, 0, [1, 1, 1, 1], &[1]),
            ],
            Some(0),
        );
        let mut g = Gif::new(file).unwrap();
        assert_eq!((g.width, g.height, g.count(), g.plays), (2, 2, 4, 0));
        assert_eq!([0, 1].map(|i| g.wait(i).as_millis()), [50, 100]);
        assert_eq!(colors(g.picture(0)), [RED, RED, RED, NONE]);
        assert_eq!(colors(g.picture(1)), [RED, BLUE, RED, BLUE]);
        assert_eq!(colors(g.picture(2)), [RED, RED, BLUE, NONE], "the second is undone");
        assert_eq!(colors(g.picture(3)), [RED, RED, NONE, BLUE], "the third is cleared");
        assert_eq!(colors(g.picture(0)), [RED, RED, RED, NONE]);
    }

    #[test]
    fn codes_stand_for_rows() {
        // The example of the format: 10 by 10 pixels.
        let bytes = [
            2, 0x16, 0x8C, 0x2D, 0x99, 0x87, 0x2A, 0x1C, 0xDC, 0x33, 0xA0, 0x02, 0x75, 0xEC, 0x95,
            0xFA, 0xA8, 0xDE, 0x60, 0x8C, 0x04, 0x91, 0x4C, 0x01, 0,
        ];
        let mut got: Vec<u8> = Vec::new();
        unpack(&bytes, 100, |p| got.extend(p));
        assert_eq!(got.len(), 100);
        assert_eq!(got[..20], [1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2]);
        assert_eq!(got[30..40], [1, 1, 1, 0, 0, 0, 0, 2, 2, 2]);
    }

    #[test]
    fn rows_may_come_in_four_passes() {
        assert_eq!(rows(10, true).collect::<Vec<_>>(), [0, 8, 4, 2, 6, 1, 3, 5, 7, 9]);
        assert_eq!(rows(3, false).collect::<Vec<_>>(), [0, 1, 2]);
    }

    #[test]
    fn a_picture_far_beyond_the_canvas_does_not_take_long() {
        let (mut bits, mut there, mut bytes) = (0u64, 0, Vec::new());
        let mut put = |code: u32, size: u32| {
            bits |= u64::from(code) << there;
            there += size;
            while there >= 8 {
                bytes.push(bits as u8);
                bits >>= 8;
                there -= 8;
            }
        };
        // Each code stands for one pixel more than the last, so few bytes are billions of pixels.
        let mut size = 9;
        for _ in 0..600 {
            put(256, size);
            put(0, 9);
            for code in 258..4096u32 {
                size = (32 - code.leading_zeros()).max(9);
                put(code, size);
            }
        }
        for lines in [0, 0x40] {
            let mut f = b"GIF89a\x02\0\x02\0\x81\0\0".to_vec();
            f.extend([255, 0, 0, 0, 0, 255, 9, 9, 9, 0, 0, 0]);
            f.extend([0x2C, 0, 0, 0, 0, 255, 255, 255, 255, lines, 8]);
            for block in bytes.chunks(255) {
                f.push(block.len() as u8);
                f.extend(block);
            }
            f.extend([0, 0x3B]);
            let mut g = Gif::new(f).unwrap();
            let start = std::time::Instant::now();
            assert_eq!(colors(g.picture(0))[..2], [RED; 2]);
            assert!(start.elapsed().as_secs() < 8, "{:?}", start.elapsed());
        }
    }

    #[test]
    fn broken_files_never_panic() {
        let file = film(&[(5, 1, [0, 0, 2, 2], &[0, 0, 0, 2]), (5, 3, [1, 1, 9, 9], &[1])], None);
        for end in 0..file.len() {
            if let Some(mut g) = Gif::new(file[..end].to_vec()) {
                (0..g.count()).for_each(|i| _ = g.picture(i));
            }
        }
        let mut seed = 3u64;
        for _ in 0..3000 {
            let mut broken = file.clone();
            for _ in 0..3 {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let at = (seed >> 33) as usize % broken.len();
                // The size of all stays small, or it would only be slow.
                if at > 9 {
                    broken[at] = (seed >> 20) as u8;
                }
            }
            if let Some(mut g) = Gif::new(broken) {
                (0..g.count()).for_each(|i| _ = g.picture(i));
            }
        }
        assert!(Gif::new(b"GIF89a\xFF\xFF\xFF\xFF\0\0\0".to_vec()).is_none());
        assert!(Gif::new(b"no picture".to_vec()).is_none());
    }
}
