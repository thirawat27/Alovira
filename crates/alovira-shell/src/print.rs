//! Pages for paper, described like a window.

mod file;

use std::collections::HashMap;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use alovira_core::{Color, Context, Id, ImageId, Rect, Theme, Ui, Vec2, vec2};
use alovira_widgets::Pages;
use miniz_oxide::deflate::compress_to_vec_zlib;
use miniz_oxide::inflate::decompress_to_vec_zlib_with_limit;

use crate::{Error, Headless};

/// Points of the interface in one inch, as on a usual screen.
const INCH: f32 = 96.0;
/// Pictures for a [`PageView`](alovira_widgets::PageView) that are kept.
const SHOWN: usize = 12;

/// Size of a sheet of paper in millimeters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paper {
    /// From side to side.
    pub width: f32,
    /// From top to bottom.
    pub height: f32,
}

impl Paper {
    /// The usual size nearly everywhere.
    pub const A4: Self = Self::new(210.0, 297.0);
    /// Twice as large as A4.
    pub const A3: Self = Self::new(297.0, 420.0);
    /// Half as large as A4.
    pub const A5: Self = Self::new(148.0, 210.0);
    /// The usual size in the United States.
    pub const LETTER: Self = Self::new(215.9, 279.4);

    /// Paper of another size, such as a label or a receipt.
    pub const fn new(width: f32, height: f32) -> Self {
        Self { width, height }
    }

    /// Turned on its side.
    pub const fn landscape(self) -> Self {
        Self { width: self.height, height: self.width }
    }

    /// In points of the interface.
    fn points(self) -> Vec2 {
        let fine = |mm: f32| if mm.is_finite() { mm.clamp(5.0, 2000.0) } else { 210.0 };
        vec2(fine(self.width), fine(self.height)) * (INCH / 25.4)
    }
}

/// How pages are made for a [`Printout`].
///
/// ```no_run
/// use alovira_shell::{Error, Paper, Print};
/// use alovira_widgets::Widgets;
///
/// fn report(lines: &[String]) -> Result<(), Box<dyn std::error::Error>> {
///     let pages = lines.chunks(30).collect::<Vec<_>>();
///     let report = Print::new("Report").paper(Paper::A4).pages(pages.len(), |ui, page| {
///         ui.heading("Report");
///         for line in pages[page] {
///             ui.label(line.as_str());
///         }
///     })?;
///     // The program of the system for PDF files shows it, and prints it.
///     report.open()?;
///     Ok(())
/// }
/// ```
///
/// A page is drawn like a window, with the same widgets, so it needs a graphics card. That takes a
/// moment, so a large document is better made on another thread.
#[derive(Clone, Debug)]
#[must_use = "nothing is drawn before `pages`"]
pub struct Print {
    title: String,
    paper: Paper,
    margin: f32,
    dots: f32,
    theme: Theme,
}

impl Print {
    /// A document with this title, on A4.
    pub fn new(title: impl Into<String>) -> Self {
        let theme = Theme::default();
        Self { title: title.into(), paper: Paper::A4, margin: 18.0, dots: 200.0, theme }
    }

    /// Size of the paper.
    pub fn paper(mut self, paper: Paper) -> Self {
        self.paper = paper;
        self
    }

    /// Space around everything in millimeters. Usually 18. Most printers leave out the last few.
    pub fn margin(mut self, millimeters: f32) -> Self {
        self.margin = if millimeters.is_finite() { millimeters.max(0.0) } else { 0.0 };
        self
    }

    /// How sharp it is, in dots for each inch from 72 to 600. Usually 200. Twice as many take four times
    /// as much memory and time. Paper that is too large for the graphics card gets as many as it can draw.
    pub fn dots(mut self, per_inch: f32) -> Self {
        self.dots = if per_inch.is_finite() { per_inch.clamp(72.0, 600.0) } else { 200.0 };
        self
    }

    /// Another theme than the light one, such as that of your program.
    pub fn theme(mut self, theme: Theme) -> Self {
        self.theme = theme;
        self
    }

    /// Draws all pages. The function runs several times for each of them, counted from 0, and has the
    /// space inside of the margin.
    pub fn pages(
        self,
        count: usize,
        mut page: impl FnMut(&mut Ui, usize),
    ) -> Result<Printout, Error> {
        let size = self.paper.points();
        let scale = self.dots / INCH;
        let mut sheets = Vec::with_capacity(count);
        if count > 0 {
            let sides = |scale: f32| [size.x, size.y].map(|v| (v * scale).round().max(1.0) as u32);
            let [width, height] = sides(scale);
            let mut window = Headless::new(width, height, scale)?;
            // The card may not have pictures this large. Then all of the page is drawn smaller.
            let (w, h) = window.size().0;
            if (w, h) != (width, height) {
                let scale = (w as f32 / size.x).min(h as f32 / size.y);
                let [width, height] = sides(scale);
                window.resize(width, height, scale);
            }
            window.ctx.theme = self.theme.clone();
            window.ctx.theme.reduce_motion = true;
            window.ctx.clear = Color::WHITE;
            if self.theme.dark {
                window.ctx.clear = self.theme.page_color();
            }
            let margin = (self.margin * INCH / 25.4).min(0.4 * size.x.min(size.y));
            let area = Rect::from_min_size(Vec2::ZERO, size).shrink(margin);
            for i in 0..count {
                let mut show = |ui: &mut Ui| {
                    // Every page has its own state, or it would scroll and fold like the last one.
                    ui.at(Id::new(("alovira printed page", i)), area, |ui| page(ui, i));
                };
                // Something that never rests, such as a spinner, is drawn as it is after that time.
                window.settle(&mut show, 2.0);
                let picture = window.picture();
                sheets.push(Sheet::new(picture.width, picture.height, &picture.rgba));
            }
        }
        let (title, points) = (self.title, size * (72.0 / INCH));
        Ok(Printout { title, points, sheets, shown: HashMap::new(), frame: 0 })
    }
}

/// The picture of a page, packed as it is in the file.
#[derive(Clone, Debug)]
struct Sheet {
    width: u32,
    height: u32,
    /// Red, green and blue of each pixel, with zlib.
    packed: Vec<u8>,
}

impl Sheet {
    fn new(width: u32, height: u32, rgba: &[u8]) -> Self {
        let rgb: Vec<u8> =
            rgba.as_chunks().0.iter().flat_map(|[r, g, b, _]| [*r, *g, *b]).collect();
        Self { width, height, packed: compress_to_vec_zlib(&rgb, 6) }
    }

    /// The pixels in a smaller size, each the mean of those that it stands for.
    fn smaller(&self, width: u32) -> Option<(u32, u32, Vec<u8>)> {
        let (w, h) = (self.width as usize, self.height as usize);
        let rgb = decompress_to_vec_zlib_with_limit(&self.packed, 3 * w * h).ok()?;
        if rgb.len() != 3 * w * h {
            return None;
        }
        let to_w = (width as usize).clamp(1, w);
        let to_h = (h * to_w).div_ceil(w).max(1);
        let part = |i: usize, from: usize, to: usize| {
            let start = i * from / to;
            start..((i + 1) * from).div_ceil(to).clamp(start + 1, from)
        };
        let mut out = Vec::with_capacity(4 * to_w * to_h);
        for y in 0..to_h {
            for x in 0..to_w {
                let (rows, columns) = (part(y, h, to_h), part(x, w, to_w));
                let count = (rows.len() * columns.len()) as u64;
                let mut sum = [0u64; 3];
                for row in rows {
                    for pixel in rgb[3 * (row * w + columns.start)..][..3 * columns.len()].chunks(3)
                    {
                        for (s, v) in sum.iter_mut().zip(pixel) {
                            *s += u64::from(*v);
                        }
                    }
                }
                out.extend(sum.map(|s| ((s + count / 2) / count) as u8));
                out.push(255);
            }
        }
        Some((to_w as u32, to_h as u32, out))
    }
}

/// Pages that are ready to be shown, saved and printed. Make one with [`Print::pages`].
///
/// A [`PageView`](alovira_widgets::PageView) shows them in your program, for a look before they go to the
/// printer. In the file each page is a picture, so its text can be neither selected nor found.
#[derive(Debug)]
pub struct Printout {
    title: String,
    /// Size of the paper in points of a printer, of which 72 are an inch.
    points: Vec2,
    sheets: Vec<Sheet>,
    /// Pictures on the graphics card by page and width, with the last frame that used them.
    shown: HashMap<(usize, u32), (ImageId, u64)>,
    frame: u64,
}

impl Clone for Printout {
    /// A copy makes its own pictures on the graphics card, because each of the two may let go of them.
    fn clone(&self) -> Self {
        Self {
            title: self.title.clone(),
            points: self.points,
            sheets: self.sheets.clone(),
            shown: HashMap::new(),
            frame: self.frame,
        }
    }
}

impl Printout {
    /// The bytes of a PDF file.
    pub fn to_pdf(&self) -> Vec<u8> {
        file::write(&self.title, self.points, &self.sheets)
    }

    /// Writes a PDF file. One of the same name is replaced.
    pub fn save(&self, path: impl AsRef<Path>) -> io::Result<()> {
        std::fs::write(path, self.to_pdf())
    }

    /// Opens it in the program that the system has for PDF files, from where the user prints it. The
    /// file is a new one in the folder for temporary files, which only this user can read. It stays there,
    /// because nothing tells when that program is done. Returns where it is.
    pub fn open(&self) -> io::Result<PathBuf> {
        let path = self.save_temporary()?;
        crate::events::open_file(&path)?;
        Ok(path)
    }

    fn save_temporary(&self) -> io::Result<PathBuf> {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let mut options = std::fs::OpenOptions::new();
        // Never a file or a link that somebody else has put there.
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let clock = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        let clock = clock.map_or(0, |t| t.as_nanos());
        for _ in 0..100 {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let name = format!("alovira-{}-{clock:x}-{n}.pdf", std::process::id());
            let path = std::env::temp_dir().join(name);
            match options.open(&path) {
                Ok(mut file) => {
                    file.write_all(&self.to_pdf())?;
                    return Ok(path);
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e),
            }
        }
        Err(io::ErrorKind::AlreadyExists.into())
    }

    /// Lets the pictures of a [`PageView`](alovira_widgets::PageView) be made again. Call it from
    /// [`Program::images_lost`](crate::Program::images_lost), and before you drop the pages while the window
    /// goes on, which frees the memory of the graphics card.
    pub fn images_lost(&mut self, ctx: &mut Context) {
        self.shown.drain().for_each(|(_, (id, _))| ctx.remove_image(id));
    }
}

impl Pages for Printout {
    fn count(&self) -> usize {
        self.sheets.len()
    }

    fn size(&self, _: usize) -> Vec2 {
        self.points
    }

    fn picture(&mut self, ctx: &mut Context, page: usize, width: u32) -> Option<ImageId> {
        let sheet = self.sheets.get(page)?;
        let key = (page, width.min(sheet.width));
        if let Some((id, used)) = self.shown.get_mut(&key) {
            *used = self.frame;
            return Some(*id);
        }
        let (w, h, rgba) = sheet.smaller(width)?;
        let id = ctx.add_image(w, h, rgba)?;
        self.shown.insert(key, (id, self.frame));
        Some(id)
    }

    fn begin(&mut self, ctx: &mut Context) {
        self.frame = ctx.frame();
    }

    fn end(&mut self, ctx: &mut Context) {
        while self.shown.len() > SHOWN {
            // Those of this frame stay.
            let old = self.shown.iter().filter(|(_, (_, used))| *used != self.frame);
            let oldest = old.min_by_key(|(_, (_, used))| *used);
            let Some((key, id)) = oldest.map(|(key, (id, _))| (*key, *id)) else { break };
            self.shown.remove(&key);
            ctx.remove_image(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_smaller_picture_has_the_mean_of_the_pixels() {
        let rgba = [[0, 0, 0, 255], [200, 100, 50, 255]].concat();
        let sheet = Sheet::new(2, 1, &rgba);
        assert_eq!(sheet.smaller(9), Some((2, 1, rgba)));
        assert_eq!(sheet.smaller(1), Some((1, 1, vec![100, 50, 25, 255])));
        let long = Sheet::new(3, 100, &[7; 1200]);
        let (w, h, rgba) = long.smaller(2).expect("a picture");
        assert!((w, h) == (2, 67) && rgba.chunks(4).all(|p| p == [7, 7, 7, 255]));
        // So many that their sum needs more than 32 bits.
        let white = Sheet::new(17_000_000, 1, &vec![255; 4 * 17_000_000]);
        assert_eq!(white.smaller(1), Some((1, 1, vec![255; 4])));
    }

    #[test]
    fn paper_has_a_size() {
        let a4 = Paper::A4.points();
        assert!((a4.x - 793.7).abs() < 0.1 && (a4.y - 1122.5).abs() < 0.1);
        assert_eq!(Paper::A4.landscape(), Paper::new(297.0, 210.0));
        assert!(Paper::new(f32::NAN, -5.0).points().x > 0.0);
    }

    #[test]
    fn a_copy_shows_its_pages_when_the_first_one_lets_go_of_its_pictures() {
        let (points, sheets) = (vec2(595.0, 842.0), vec![Sheet::new(1, 1, &[255; 4])]);
        let mut first =
            Printout { title: "a".into(), points, sheets, shown: HashMap::new(), frame: 0 };
        let mut ctx = Context::new(alovira_core::TextEngine::from_fonts([]));
        let old = first.picture(&mut ctx, 0, 1).expect("a picture");
        let mut copy = first.clone();
        first.images_lost(&mut ctx);
        assert_ne!(copy.picture(&mut ctx, 0, 1), Some(old), "that one is gone");
    }

    #[test]
    fn a_temporary_file_is_always_a_new_one() {
        let points = vec2(595.0, 842.0);
        let sheets = vec![Sheet::new(1, 1, &[255; 4])];
        let p = Printout { title: "a".into(), points, sheets, shown: HashMap::new(), frame: 0 };
        let paths = [p.save_temporary().expect("a file"), p.save_temporary().expect("a file")];
        assert_ne!(paths[0], paths[1]);
        for path in paths {
            assert_eq!(std::fs::read(&path).expect("a file"), p.to_pdf());
            std::fs::remove_file(path).expect("it is ours");
        }
    }
}
