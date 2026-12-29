//! A piece of glass that stays where it is.

use std::hash::Hash;

use alovira_core::{Corners, Id, Insets, Material, Order, Placed, Rect, Sense, Ui};

use crate::util::glass;

/// A piece of glass at a fixed place, such as a side bar or a tool bar.
#[derive(Clone, Debug)]
#[must_use = "a panel only appears with `show`"]
pub struct Panel {
    id: Id,
    rect: Rect,
    corners: Corners,
    material: Option<Material>,
    padding: Insets,
    adaptive: bool,
    order: Order,
}

impl Panel {
    /// A panel with a name that no other panel has.
    pub fn new(name: impl Hash, rect: Rect) -> Self {
        Self {
            id: Id::new("panel").with(name),
            rect,
            corners: Corners::Smooth(28.0),
            material: None,
            padding: Insets::all(14.0),
            adaptive: false,
            order: Order::Bar,
        }
    }

    /// Changes the corners.
    pub fn corners(mut self, corners: impl Into<Corners>) -> Self {
        self.corners = corners.into();
        self
    }

    /// Changes the material. The thick one of the theme is used otherwise.
    pub fn material(mut self, material: Material) -> Self {
        self.material = Some(material);
        self
    }

    /// Space between the edge and the content.
    pub fn padding(mut self, padding: impl Into<Insets>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Lets it turn light or dark with what lies behind it. Good for small panels.
    pub fn adaptive(mut self) -> Self {
        self.adaptive = true;
        self
    }

    /// Which layers it covers.
    pub fn order(mut self, order: Order) -> Self {
        self.order = order;
        self
    }

    /// Shows the panel.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> Placed<R> {
        let r = self.rect.snap(ui.ctx.pixels_per_point());
        let material = self.material.unwrap_or(ui.ctx.theme.thick);
        let surface = ui.ctx.theme.surface_of(&material.finish);
        ui.layer(self.order, self.id, r.inset(self.padding), surface, |ui| {
            ui.interact(self.id, r, Sense::Hover);
            ui.surface = ui.glass(self.id, glass(r, self.corners, material), self.adaptive);
            content(ui)
        })
    }
}
