//! Surfaces that group content.

use alovira_core::{Color, Corners, Insets, Material, Part, Placed, Rect, Ui, Vec2, vec2};

use crate::util::{glass, semibold};

const PADDING: Insets = Insets::symmetric(18.0, 16.0);

/// Places content on a surface that is drawn first and therefore uses the size it had in the
/// last frame.
fn backed<R>(
    ui: &mut Ui,
    kind: &str,
    back: impl FnOnce(&mut Ui, alovira_core::Id, Rect),
    content: impl FnOnce(&mut Ui) -> R,
) -> Placed<R> {
    let id = ui.name(kind);
    let kept: Vec2 = ui.ctx.get(id);
    // Beside other widgets it is as wide as its content.
    let in_row = ui.is_horizontal();
    let size = vec2(if in_row { kept.x } else { ui.available_width() }, kept.y);
    // A row puts it in the middle of its height. Elsewhere there is no height of a row.
    let down = (0.5 * (ui.row_height() - size.y)).max(0.0);
    let place = Rect::from_min_size(ui.cursor() + vec2(0.0, down), size);
    let place = place.snap(ui.ctx.pixels_per_point());
    let surface = ui.surface;
    if size.y > 0.0 {
        back(ui, id, place);
    }
    let theme = &ui.ctx.theme;
    let (side, top) = (theme.dense(PADDING.left), theme.dense(PADDING.top));
    let placed = ui.padded(Insets::symmetric(side, top), content);
    ui.surface = surface;
    let new = placed.rect.size();
    if (new.y - kept.y).abs() > 0.5 || (in_row && (new.x - kept.x).abs() > 0.5) {
        ui.ctx.set(id, new);
        ui.ctx.request_relayout();
    }
    placed
}

/// How round a card is that is a piece of glass, or of another material.
const GLASS_CORNERS: f32 = 24.0;

/// The corners of a [`card`] of this size.
pub(crate) fn card_corners(ui: &Ui, size: Vec2) -> Corners {
    let theme = &ui.ctx.theme;
    let plain = theme.material_of(Part::Card).finish.is_glass();
    theme.corners_of(Part::Card, if plain { 20.0 } else { GLASS_CORNERS }, size)
}

/// Groups content on a nearly opaque surface, or on what the theme is made of.
pub(crate) fn card<R>(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> Placed<R> {
    let material = ui.ctx.theme.material_of(Part::Card);
    if !material.finish.is_glass() {
        return glass_card(ui, material, content);
    }
    let color = if ui.surface.darkness > 0.5 {
        Color::gray(0.13).alpha(0.88)
    } else {
        Color::WHITE.alpha(0.86)
    };
    let back = |ui: &mut Ui, _, r: Rect| {
        let corners = card_corners(ui, r.size());
        ui.painter().fill(r, corners, color);
    };
    backed(ui, "card", back, content)
}

/// A card that starts with a title.
pub(crate) fn section<R>(
    ui: &mut Ui,
    title: &str,
    content: impl FnOnce(&mut Ui) -> R,
) -> Placed<R> {
    let style = semibold(ui.ctx.theme.body_size + 1.0);
    card(ui, |ui| {
        let ink = ui.surface.text();
        ui.text_as(title, &style, ink, alovira_core::access::Role::Heading);
        content(ui)
    })
}

/// Groups content on glass.
pub(crate) fn glass_card<R>(
    ui: &mut Ui,
    material: Material,
    content: impl FnOnce(&mut Ui) -> R,
) -> Placed<R> {
    let before = ui.surface;
    ui.surface = ui.ctx.theme.surface_of(&material.finish);
    let back = |ui: &mut Ui, id, r: Rect| {
        let corners = ui.ctx.theme.corners_of(Part::Card, GLASS_CORNERS, r.size());
        ui.surface = ui.glass(id, glass(r, corners, material), false);
    };
    let placed = backed(ui, "glass card", back, |ui| {
        let surface = ui.surface;
        ui.on_surface(surface, content)
    });
    ui.surface = before;
    placed
}

/// Draws an image that fills an area and keeps its proportions. It goes a little past the
/// area, so glass at the edge of the window has something to bend.
pub(crate) fn cover(ui: &mut Ui, area: Rect, image: alovira_core::ImageId, size: Vec2) {
    let (area, size) = (area.expand(64.0), size.max(Vec2::splat(1.0)));
    let k = (area.width() / size.x).max(area.height() / size.y);
    let part = vec2(area.width() / (size.x * k), area.height() / (size.y * k));
    let part = Rect::from_center_size(vec2(0.5, 0.5), part);
    ui.painter().image_part(area, alovira_core::Corners::Sharp, image, part, Color::WHITE);
}
