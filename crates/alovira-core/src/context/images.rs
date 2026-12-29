//! Images that the program gives to the renderer.

use std::sync::atomic::{AtomicU64, Ordering};

use super::Context;
use super::frame::Command;
use crate::paint::ImageId;

/// Whether there are as many bytes as an image of this size needs.
pub(super) fn fits(width: u32, height: u32, rgba: &[u8]) -> bool {
    let bytes = (width as usize).checked_mul(height as usize).and_then(|n| n.checked_mul(4));
    bytes.is_some_and(|n| n > 0 && n == rgba.len())
}

impl Context {
    /// Uploads an image: 8 bit RGBA, row by row, not premultiplied. Upload it once and keep
    /// the id. `None` when the number of bytes does not fit the size.
    pub fn add_image(&mut self, width: u32, height: u32, rgba: Vec<u8>) -> Option<ImageId> {
        if !fits(width, height, &rgba) {
            return None;
        }
        let id = self.new_image();
        self.commands.push(Command::UploadImage { id, width, height, rgba });
        Some(id)
    }

    /// Gives an image new pixels, such as the next picture of a film. The size may change. It is
    /// cheapest when it stays, and when all pixels are opaque. Returns `false`, and changes
    /// nothing, when the number of bytes does not fit the size.
    pub fn update_image(&mut self, id: ImageId, width: u32, height: u32, rgba: Vec<u8>) -> bool {
        if !fits(width, height, &rgba) {
            return false;
        }
        // Only the last pixels of a frame are ever seen.
        self.commands.retain(|c| !matches!(c, Command::UploadImage { id: i, .. } if *i == id));
        self.commands.push(Command::UploadImage { id, width, height, rgba });
        self.request_repaint();
        true
    }

    /// Makes a name for a picture that is already on the graphics card, and that the renderer
    /// gets from the program around it. Nothing is drawn for it until then.
    pub fn new_image(&mut self) -> ImageId {
        // Windows share their images, so no two of them may use the same name.
        static NEXT: AtomicU64 = AtomicU64::new(1);
        ImageId(NEXT.fetch_add(1, Ordering::Relaxed))
    }

    /// Frees an image.
    pub fn remove_image(&mut self, id: ImageId) {
        self.commands.push(Command::RemoveImage(id));
    }
}
