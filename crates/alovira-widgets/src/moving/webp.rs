//! Reads WebP files. The pictures stay packed until they are shown, as a film would need far too much memory.
//!
//! `image-webp` unpacks each picture. How they follow each other is read here, so that the waits are known before
//! anything is unpacked, and a broken picture in the middle does not end the film.

use std::io::Cursor;
use std::ops::Range;
use std::time::Duration;

use image_webp::WebPDecoder;

#[derive(Clone, Debug)]
struct Frame {
    /// Left, top, width and height.
    place: [usize; 4],
    /// Where its colors are in the file, and how clear it is, if that is on its own.
    colors: Range<usize>,
    alpha: Option<Range<usize>>,
    /// The kind of the colors.
    kind: [u8; 4],
    /// What lies below shows through it.
    blends: bool,
    /// Its place is cleared before the next one comes.
    cleared: bool,
    wait: Duration,
}

/// A WebP file and the picture of it that is shown.
#[derive(Clone, Debug)]
pub(super) struct Webp {
    bytes: Vec<u8>,
    pub width: usize,
    pub height: usize,
    frames: Vec<Frame>,
    /// How often it plays. Zero is for ever.
    pub plays: u32,
    canvas: Vec<u8>,
    /// The picture that the canvas has.
    shown: Option<usize>,
}

/// The parts of a file, or of a picture in it, with their kinds. The last one may be cut off.
fn parts(bytes: &[u8], within: Range<usize>) -> impl Iterator<Item = ([u8; 4], Range<usize>)> + '_ {
    let end = within.end.min(bytes.len());
    let mut at = within.start;
    std::iter::from_fn(move || {
        let head = bytes.get(at..at.checked_add(8)?).filter(|_| at + 8 <= end)?;
        let kind = [head[0], head[1], head[2], head[3]];
        let size = u32::from_le_bytes([head[4], head[5], head[6], head[7]]) as usize;
        let from = at + 8;
        let to = from.checked_add(size)?;
        // Each begins at an even byte.
        at = to.checked_add(size % 2)?;
        Some((kind, from..to.min(end)))
    })
}

/// A number of three bytes.
fn number(bytes: &[u8], at: usize) -> Option<usize> {
    let b = bytes.get(at..at + 3)?;
    Some(usize::from(b[0]) | usize::from(b[1]) << 8 | usize::from(b[2]) << 16)
}

impl Webp {
    /// More pixels than this are no picture for a screen, but a way to take all memory.
    const MOST: usize = 1 << 26;

    /// `None` if it is no WebP file with a picture. One that ends too early has the pictures until there.
    pub fn new(bytes: Vec<u8>) -> Option<Self> {
        if bytes.get(..4)? != b"RIFF" || bytes.get(8..12)? != b"WEBP" {
            return None;
        }
        let (mut size, mut moves, mut plays) = (None, false, 1);
        let mut frames = Vec::new();
        for (kind, at) in parts(&bytes, 12..bytes.len()) {
            match &kind {
                b"VP8X" => {
                    moves = bytes.get(at.start)? & 2 != 0;
                    size = Some((
                        number(&bytes, at.start + 4)? + 1,
                        number(&bytes, at.start + 7)? + 1,
                    ));
                }
                b"ANIM" => {
                    let times = bytes.get(at.start + 4..at.start + 6)?;
                    plays = u32::from(u16::from_le_bytes([times[0], times[1]]));
                }
                b"ANMF" if moves => frames.extend(frame(&bytes, at)),
                _ => {}
            }
        }
        if !moves {
            let mut one = picture(&bytes, 12..bytes.len())?;
            let (w, h) = unpacker(&bytes, &one)?.dimensions();
            let (w, h) = (w as usize, h as usize);
            size = size.or(Some((w, h)));
            one.place = [0, 0, w, h];
            frames.push(one);
        }
        let (width, height) = size?;
        let fits = |f: &Frame| {
            let [x, y, w, h] = f.place;
            x + w <= width && y + h <= height
        };
        frames.retain(fits);
        if frames.is_empty() || width.checked_mul(height)? > Self::MOST {
            return None;
        }
        let canvas = vec![0; width * height * 4];
        Some(Self { bytes, width, height, frames, plays, canvas, shown: None })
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
        if self.shown.is_some_and(|s| s > i) {
            self.shown = None;
        }
        while self.shown != Some(i) {
            let next = match self.shown {
                Some(now) => {
                    if self.frames[now].cleared {
                        self.clear(now);
                    }
                    now + 1
                }
                None => {
                    self.canvas.fill(0);
                    0
                }
            };
            self.draw(next);
            self.shown = Some(next);
        }
        &self.canvas
    }

    fn clear(&mut self, i: usize) {
        let [x, y, w, h] = self.frames[i].place;
        for row in y..y + h {
            let line = (row * self.width + x) * 4;
            self.canvas[line..line + w * 4].fill(0);
        }
    }

    /// Draws a picture over the last one. One that is broken changes nothing.
    fn draw(&mut self, i: usize) {
        let frame = &self.frames[i];
        let [x, y, w, h] = frame.place;
        let Some((pixels, clear)) = unpack(&self.bytes, frame) else { return };
        let bytes = if clear { 4 } else { 3 };
        for (row, line) in pixels.chunks_exact(w * bytes).take(h).enumerate() {
            let at = ((y + row) * self.width + x) * 4;
            let below = self.canvas[at..at + w * 4].as_chunks_mut::<4>().0;
            if !clear {
                let colors = line.as_chunks::<3>().0;
                below.iter_mut().zip(colors).for_each(|(b, c)| *b = [c[0], c[1], c[2], 255]);
            } else if frame.blends {
                let colors = line.as_chunks::<4>().0;
                below.iter_mut().zip(colors).for_each(|(b, c)| *b = over(*c, *b));
            } else {
                below.as_flattened_mut().copy_from_slice(line);
            }
        }
    }
}

/// A color on top of another one. Neither is multiplied with its opacity.
fn over(top: [u8; 4], below: [u8; 4]) -> [u8; 4] {
    match (top[3], below[3]) {
        (255, _) | (_, 0) => return top,
        (0, _) => return below,
        _ => {}
    }
    let [a, b] = [top[3], below[3]].map(u32::from);
    // How much of the one below is left, in 255 parts of 255.
    let left = b * (255 - a);
    let all = a * 255 + left;
    let mix = |i: usize| {
        let sum = u32::from(top[i]) * a * 255 + u32::from(below[i]) * left;
        ((sum + all / 2) / all) as u8
    };
    [mix(0), mix(1), mix(2), ((all + 127) / 255) as u8]
}

/// A picture of a film with its place and its wait.
fn frame(bytes: &[u8], at: Range<usize>) -> Option<Frame> {
    let n = |i: usize| number(bytes, at.start + i);
    let place = [n(0)? * 2, n(3)? * 2, n(6)? + 1, n(9)? + 1];
    let (wait, flags) = (n(12)? as u64, bytes.get(at.start + 15)?);
    // As in browsers: whoever wrote that there is no wait did not mean it.
    let wait = Duration::from_millis(if wait <= 10 { 100 } else { wait });
    let one = picture(bytes, at.start + 16..at.end)?;
    Some(Frame { place, wait, blends: flags & 2 == 0, cleared: flags & 1 != 0, ..one })
}

/// Finds what a picture is packed in.
fn picture(bytes: &[u8], within: Range<usize>) -> Option<Frame> {
    let mut alpha = None;
    for (kind, at) in parts(bytes, within) {
        match &kind {
            b"ALPH" => alpha = Some(at),
            b"VP8 " | b"VP8L" => {
                return Some(Frame {
                    place: [0; 4],
                    colors: at,
                    alpha: alpha.filter(|_| kind == *b"VP8 "),
                    kind,
                    blends: false,
                    cleared: false,
                    wait: Duration::ZERO,
                });
            }
            _ => {}
        }
    }
    None
}

/// Hands one picture to the library, as a file of its own.
fn unpacker(bytes: &[u8], f: &Frame) -> Option<WebPDecoder<Cursor<Vec<u8>>>> {
    let mut file = b"RIFF\0\0\0\0WEBP".to_vec();
    let mut put = |kind: &[u8], data: &[u8]| {
        file.extend(kind);
        file.extend((data.len() as u32).to_le_bytes());
        file.extend(data);
        file.extend(&[0][..data.len() % 2]);
    };
    let colors = &bytes[f.colors.clone()];
    if let Some(alpha) = &f.alpha {
        // The size of a lossy picture lies behind three bytes of flags and three that are the same in all.
        let size =
            |at: usize| Some(u16::from_le_bytes([*colors.get(at)?, *colors.get(at + 1)?]) & 0x3FFF);
        let [w, h] = [size(6)?, size(8)?].map(|s| u32::from(s).saturating_sub(1).to_le_bytes());
        put(b"VP8X", &[0x10, 0, 0, 0, w[0], w[1], w[2], h[0], h[1], h[2]]);
        put(b"ALPH", &bytes[alpha.clone()]);
    }
    put(&f.kind, colors);
    let size = (file.len() - 8) as u32;
    file[4..8].copy_from_slice(&size.to_le_bytes());
    WebPDecoder::new(Cursor::new(file)).ok()
}

/// The pixels of a picture, and whether each has an opacity.
fn unpack(bytes: &[u8], f: &Frame) -> Option<(Vec<u8>, bool)> {
    let mut decoder = unpacker(bytes, f)?;
    // What it says in the file about the picture and in the picture itself has to be the same.
    let (w, h) = decoder.dimensions();
    if [w as usize, h as usize] != f.place[2..] {
        return None;
    }
    let mut pixels = vec![0; decoder.output_buffer_size()?];
    decoder.read_image(&mut pixels).ok()?;
    Some((pixels, decoder.has_alpha()))
}

#[cfg(test)]
mod tests {
    use image_webp::{ColorType, WebPEncoder};

    use super::*;

    const RED: [u8; 4] = [255, 0, 0, 255];
    const BLUE: [u8; 4] = [0, 0, 255, 255];
    const NONE: [u8; 4] = [0; 4];
    /// What is below shows through.
    const BLENDS: u8 = 0;
    const REPLACES: u8 = 2;
    const CLEARED: u8 = 1;

    /// 4 by 4 pixels in red with losses. The right half is mostly clear.
    const LOSSY: &[u8] = &[
        0x52, 0x49, 0x46, 0x46, 0x5E, 0x00, 0x00, 0x00, 0x57, 0x45, 0x42, 0x50, 0x56, 0x50, 0x38,
        0x58, 0x0A, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0x03, 0x00, 0x00,
        0x41, 0x4C, 0x50, 0x48, 0x0C, 0x00, 0x00, 0x00, 0x01, 0x0F, 0xF0, 0xB2, 0xFF, 0x88, 0x88,
        0x50, 0x86, 0x88, 0xFE, 0x07, 0x56, 0x50, 0x38, 0x20, 0x2C, 0x00, 0x00, 0x00, 0x90, 0x01,
        0x00, 0x9D, 0x01, 0x2A, 0x04, 0x00, 0x04, 0x00, 0x02, 0x80, 0x42, 0x25, 0xA0, 0x02, 0x74,
        0xBA, 0x00, 0x03, 0x98, 0x00, 0xFE, 0xEE, 0xD3, 0xDF, 0xAF, 0x80, 0x29, 0xEA, 0x8F, 0xFE,
        0xA0, 0xCF, 0xFC, 0x83, 0x3F, 0xF2, 0x0C, 0xFD, 0x3C, 0x00, 0x00, 0x00,
    ];

    /// A file with one picture.
    fn still(width: usize, pixels: &[[u8; 4]]) -> Vec<u8> {
        let mut file = Vec::new();
        let (w, h) = (width as u32, (pixels.len() / width) as u32);
        let encoder = WebPEncoder::new(&mut file);
        encoder.encode(pixels.as_flattened(), w, h, ColorType::Rgba8).unwrap();
        file
    }

    fn part(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
        let size = (data.len() as u32).to_le_bytes();
        let end = &[0][..data.len() % 2];
        [&kind[..], &size[..], data, end].concat()
    }

    /// A film of 4 by 2 pixels. Each picture has a wait, flags, a place and its file.
    fn film(pictures: &[(u8, u8, [u8; 4], Vec<u8>)], plays: u8) -> Vec<u8> {
        let mut all =
            [&b"RIFF\0\0\0\0WEBP"[..], &part(b"VP8X", &[0x12, 0, 0, 0, 3, 0, 0, 1, 0, 0])].concat();
        all.extend(part(b"ANIM", &[9, 9, 9, 255, plays, 0]));
        for (wait, flags, [x, y, w, h], file) in pictures {
            let mut data =
                vec![x / 2, 0, 0, y / 2, 0, 0, w - 1, 0, 0, h - 1, 0, 0, *wait, 0, 0, *flags];
            data.extend(&file[12..]);
            all.extend(part(b"ANMF", &data));
        }
        all
    }

    fn colors(pixels: &[u8]) -> Vec<[u8; 4]> {
        pixels.as_chunks::<4>().0.to_vec()
    }

    #[test]
    fn pictures_build_on_each_other() {
        let whole = [0, 0, 4, 2];
        let file = film(
            &[
                (50, REPLACES, whole, still(4, &[RED; 8])),
                (0, BLENDS | CLEARED, [2, 0, 2, 1], still(2, &[BLUE, NONE])),
                (70, REPLACES, [0, 0, 1, 1], still(1, &[NONE])),
                (80, BLENDS, whole, still(4, &[NONE; 8])),
            ],
            3,
        );
        let mut w = Webp::new(file).unwrap();
        assert_eq!((w.width, w.height, w.count(), w.plays), (4, 2, 4, 3));
        assert_eq!([0, 1, 2].map(|i| w.wait(i).as_millis()), [50, 100, 70]);
        assert_eq!(colors(w.picture(0)), [RED; 8]);
        assert_eq!(colors(w.picture(1)), [RED, RED, BLUE, RED, RED, RED, RED, RED]);
        let third = [NONE, RED, NONE, NONE, RED, RED, RED, RED];
        assert_eq!(colors(w.picture(2)), third, "the place of the second is cleared");
        assert_eq!(colors(w.picture(3)), third, "what is clear covers nothing");
        assert_eq!(colors(w.picture(0)), [RED; 8]);
    }

    #[test]
    fn a_picture_alone_is_a_film_of_one() {
        let mut w = Webp::new(still(2, &[RED, BLUE, [1, 2, 3, 4], NONE])).unwrap();
        assert_eq!((w.width, w.height, w.count()), (2, 2, 1));
        assert_eq!(colors(w.picture(0)), [RED, BLUE, [1, 2, 3, 4], NONE]);

        let mut w = Webp::new(LOSSY.to_vec()).unwrap();
        assert_eq!((w.width, w.height, w.count()), (4, 4, 1));
        let first = colors(w.picture(0))[..4].to_vec();
        assert_eq!([0, 1, 2, 3].map(|i| first[i][3]), [255, 255, 100, 100]);
        assert!(first.iter().all(|c| c[0] > 170 && c[1] < 60 && c[2] < 70), "{first:?}");
        // The same picture in a film.
        let mut file = film(&[(9, BLENDS, [0, 0, 4, 4], [&LOSSY[..12], &LOSSY[30..]].concat())], 0);
        file[27] = 3;
        let mut w = Webp::new(file).unwrap();
        assert_eq!((w.count(), &colors(w.picture(0))[..4]), (1, &first[..]));
    }

    #[test]
    fn colors_mix_by_their_opacity() {
        assert_eq!(over(RED, BLUE), RED);
        assert_eq!(over([9, 9, 9, 0], BLUE), BLUE);
        assert_eq!(over([255, 0, 0, 128], NONE), [255, 0, 0, 128]);
        assert_eq!(over([255, 0, 0, 51], BLUE), [51, 0, 204, 255]);
        let half = over([255, 0, 0, 128], [0, 0, 255, 128]);
        assert!(half[0].abs_diff(170) < 2 && half[2].abs_diff(85) < 2 && half[3].abs_diff(192) < 2);
    }

    #[test]
    fn broken_files_never_panic() {
        let whole = [0, 0, 4, 2];
        let film = film(
            &[
                (50, REPLACES | CLEARED, whole, still(4, &[RED; 8])),
                (50, BLENDS, [2, 0, 2, 1], still(2, &[BLUE, NONE])),
                (50, BLENDS, [0, 0, 4, 4], [&LOSSY[..12], &LOSSY[30..]].concat()),
            ],
            0,
        );
        let try_it = |file: Vec<u8>| {
            if let Some(mut w) = Webp::new(file) {
                (0..w.count()).for_each(|i| _ = w.picture(i));
            }
        };
        let mut seed = 3u64;
        for file in [&film[..], LOSSY] {
            (0..file.len()).for_each(|end| try_it(file[..end].to_vec()));
            for _ in 0..3000 {
                let mut broken = file.to_vec();
                for _ in 0..3 {
                    seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                    let at = (seed >> 33) as usize % broken.len();
                    // The size of all stays small, or it would only be slow.
                    if !(20..30).contains(&at) {
                        broken[at] = (seed >> 20) as u8;
                    }
                }
                try_it(broken);
            }
        }
        // One that ends early has what came before.
        let cut = Webp::new(film[..film.len() - 150].to_vec()).unwrap();
        assert!((1..3).contains(&cut.count()), "{}", cut.count());
        let mut huge = film.clone();
        huge[24..30].fill(255);
        assert!(Webp::new(huge).is_none());
        for none in [&b""[..], b"RIFF", b"RIFF\0\0\0\0WEBP", b"GIF89a"] {
            assert!(Webp::new(none.to_vec()).is_none());
        }
    }
}
