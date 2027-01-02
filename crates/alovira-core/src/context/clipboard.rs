//! Pictures on the clipboard.

use std::fmt;
use std::sync::Arc;

use super::images::fits;
use super::{Command, Context};

/// A picture on the clipboard: 8 bit RGBA, row by row, not premultiplied. A copy of it shares the pixels.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct ClipboardImage {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Its pixels, four bytes for each.
    pub rgba: Arc<Vec<u8>>,
}

impl ClipboardImage {
    /// A picture of this size, or `None` if it has no pixels, or there are not as many bytes as it needs.
    pub fn new(width: u32, height: u32, rgba: Vec<u8>) -> Option<Self> {
        fits(width, height, &rgba).then(|| Self { width, height, rgba: Arc::new(rgba) })
    }
}

impl fmt::Debug for ClipboardImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ClipboardImage({} x {})", self.width, self.height)
    }
}

impl Context {
    /// Puts a picture on the clipboard: 8 bit RGBA, row by row, not premultiplied. Returns `false` if there are not
    /// as many bytes as it needs.
    pub fn copy_image(&mut self, width: u32, height: u32, rgba: Vec<u8>) -> bool {
        let image = ClipboardImage::new(width, height, rgba);
        let fits = image.is_some();
        self.commands.extend(image.map(Command::CopyImage));
        fits
    }

    /// The picture that the user pasted in this frame, once. It comes with the keys that paste, and after
    /// [`Command::Paste`]. When there is text on the clipboard as well, only that is pasted.
    ///
    /// ```
    /// use alovira_core::{ImageId, Ui};
    ///
    /// fn page(ui: &mut Ui, pictures: &mut Vec<ImageId>) {
    ///     if let Some(new) = ui.ctx.pasted_image() {
    ///         let pixels = new.rgba.to_vec();
    ///         pictures.extend(ui.ctx.add_image(new.width, new.height, pixels));
    ///     }
    /// }
    /// ```
    pub fn pasted_image(&mut self) -> Option<ClipboardImage> {
        self.input.image.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::Viewport;
    use crate::input::Event;
    use crate::vec2;

    const VIEW: Viewport = Viewport::new(vec2(200.0, 100.0), 1.0);

    #[test]
    fn a_picture_is_copied_if_it_has_all_its_pixels() {
        let mut ctx = Context::default();
        let mut done = Vec::new();
        let out = ctx.run(VIEW, 0.0, [], |ctx| {
            let sizes = [(2, 1, 8), (2, 1, 7), (0, 0, 0), (u32::MAX, u32::MAX, 4)];
            done = sizes.map(|(w, h, bytes)| ctx.copy_image(w, h, vec![9; bytes])).to_vec();
        });
        assert_eq!(done, [true, false, false, false]);
        let copied = ClipboardImage::new(2, 1, vec![9; 8]).expect("it fits");
        assert_eq!(out.commands, [Command::CopyImage(copied)]);
    }

    #[test]
    fn a_pasted_picture_arrives_once() {
        let mut ctx = Context::default();
        let image = ClipboardImage::new(1, 1, vec![1, 2, 3, 4]).expect("it fits");
        let paste = [Event::Paste("text".into()), Event::PasteImage(image.clone())];
        let mut got = Vec::new();
        ctx.run(VIEW, 0.0, paste, |ctx| {
            got.extend([ctx.pasted_image(), ctx.pasted_image()]);
            assert_eq!(ctx.input.paste.as_deref(), Some("text"));
        });
        ctx.run(VIEW, 0.1, [], |ctx| got.push(ctx.pasted_image()));
        assert_eq!(got, [Some(image), None, None]);
    }
}
