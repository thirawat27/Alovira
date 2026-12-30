//! Codes for the camera of a phone and for the scanner of a shop.

mod bars;
mod qr;

use alovira_core::{Color, Rect, Ui};

pub use self::bars::Barcode;
pub use self::qr::{QrCode, QrLevel};

/// Cameras want dark on light, whatever the theme has.
const DARK: Color = Color::BLACK;

/// The light plate below a code.
fn draw_plate(ui: &mut Ui, place: Rect) {
    let corners = ui.ctx.theme.corners(12.0, place.size());
    ui.painter().fill(place, corners, Color::WHITE);
}
