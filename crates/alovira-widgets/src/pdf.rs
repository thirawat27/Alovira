//! Reads PDF files.

use std::sync::Arc;

use alovira_core::{Context, ImageId, Vec2, vec2};
use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::{LoadPdfError, Pdf};
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::vello_cpu::peniko::ImageAlphaType;
use hayro::{PixmapSettings, RenderCache, RenderSettings, render};

use crate::loader::{Desk, Loader, Pixels};
use crate::paper::Pages;

/// Why a PDF file cannot be shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PdfProblem {
    /// It needs a password, or another one.
    Locked,
    /// It is no PDF file, or it is damaged.
    Broken,
}

impl std::fmt::Display for PdfProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Locked => "the file needs a password",
            Self::Broken => "the file is damaged, or no PDF file",
        })
    }
}

impl std::error::Error for PdfProblem {}

/// A PDF file for a [`PageView`](crate::PageView). Its pages are drawn on another thread. Text in it
/// cannot be selected.
///
/// ```no_run
/// use alovira_core::Ui;
/// use alovira_widgets::{PageView, PdfFile};
///
/// // Once, not in every frame.
/// let bytes = std::fs::read("manual.pdf").unwrap_or_default();
/// let mut manual = PdfFile::new(bytes);
///
/// let page = move |ui: &mut Ui| {
///     if let Ok(manual) = &mut manual {
///         ui.add(PageView::new("Manual", manual));
///     }
/// };
/// ```
pub struct PdfFile {
    pdf: Arc<Pdf>,
    pictures: Loader<(usize, u32)>,
    /// The last picture of each page, for as long as one of another size takes.
    last: Vec<Option<u32>>,
}

/// More pixels than this are not drawn for a page.
const MOST: f32 = 40e6;

/// Bytes that are kept for pages that were in sight, also in other sizes. A large page alone has 160 MB.
const ROOM: usize = 256 << 20;

fn draw(desk: Desk<(usize, u32)>, pdf: &Pdf) {
    let (cache, settings) = (RenderCache::new(), InterpreterSettings::default());
    desk.work(|(page, width)| -> Option<Pixels> {
        let page = pdf.pages().get(page)?;
        let (w, h) = page.render_dimensions();
        if !(w > 0.0 && h > 0.0 && w.is_finite() && h.is_finite()) {
            return None;
        }
        let scale = (width as f32 / w).min((MOST / (w * h)).sqrt()).min(16_000.0 / w.max(h));
        let size = PixmapSettings { x_scale: scale, y_scale: scale, bg_color: WHITE };
        let made = render(page, &cache, &settings, &RenderSettings::default(), &size);
        let size = (made.width().into(), made.height().into());
        Some((size.0, size.1, made.take_rgba8(ImageAlphaType::Alpha)))
    });
}

impl PdfFile {
    /// Reads a file.
    pub fn new(bytes: Vec<u8>) -> Result<Self, PdfProblem> {
        Self::with_password(bytes, "")
    }

    /// Reads a file that needs a password.
    pub fn with_password(bytes: Vec<u8>, password: &str) -> Result<Self, PdfProblem> {
        let pdf = Pdf::new_with_password(bytes, password).map_err(|e| match e {
            LoadPdfError::Decryption(_) => PdfProblem::Locked,
            LoadPdfError::Invalid => PdfProblem::Broken,
        })?;
        let count = pdf.pages().len();
        if count == 0 {
            return Err(PdfProblem::Broken);
        }
        let pdf = Arc::new(pdf);
        let file = pdf.clone();
        let pictures = Loader::start(1, (12, ROOM), move |desk| draw(desk, &file));
        Ok(Self { pdf, pictures, last: vec![None; count] })
    }

    /// Draws all pages again. Call it from `images_lost`.
    pub fn images_lost(&mut self, ctx: &mut Context) {
        self.pictures.clear(ctx);
    }

    /// Whether pages are being drawn right now.
    pub fn is_busy(&self) -> bool {
        self.pictures.is_busy()
    }
}

impl std::fmt::Debug for PdfFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PdfFile").field("pages", &self.last.len()).finish_non_exhaustive()
    }
}

impl Pages for PdfFile {
    fn count(&self) -> usize {
        self.last.len()
    }

    fn size(&self, page: usize) -> Vec2 {
        let size = self.pdf.pages().get(page).map(|p| p.render_dimensions());
        size.map_or(Vec2::ZERO, |(w, h)| vec2(w, h))
    }

    fn picture(&mut self, ctx: &mut Context, page: usize, width: u32) -> Option<ImageId> {
        if let Some(image) = self.pictures.get(ctx, (page, width)) {
            self.last[page] = Some(width);
            return Some(image);
        }
        self.last[page].and_then(|before| self.pictures.peek((page, before)))
    }

    fn begin(&mut self, ctx: &mut Context) {
        self.pictures.begin(ctx);
    }

    fn end(&mut self, ctx: &mut Context) {
        self.pictures.end(ctx);
    }
}
