//! Buttons and links.

mod split;

use std::hash::Hash;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    Color, Corners, Icon, Id, Material, Part, Rect, Response, Sense, Surface, Ui, Vec2, Widget,
    rect, vec2,
};

pub(crate) use self::split::split_button;
use crate::press::{Press, brighter, press};
use crate::tooltip::tooltip;
use crate::util::{
    LEAST_TARGET, Text, fade, glass, is_unseen, medium, offer_hand, one_line, room, semibold, with,
    wrap_width,
};

/// Glass colored like a traffic light behind it.
pub fn tinted_glass(material: Material, color: Color) -> Material {
    with(material, |m| {
        // White letters have to be read on it, also where the backdrop is bright.
        m.tint = color.alpha(0.94 * color.a);
        m.tint_follow = 0.3;
        m.inner_glow = 0.15;
        m.rim = 0.8;
        m.shadow_tint = 0.7;
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Glass,
    Prominent,
    Clear,
    Tinted(Color),
    Plain,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Size {
    Small,
    Regular,
    Large,
}

/// A button with a label, an icon or both.
///
/// Its identity comes from the label. Use [`Button::id`] when the label changes, as for a
/// button that switches between "Play" and "Pause".
#[derive(Clone, Debug)]
#[must_use = "a button only appears with `ui.add`"]
pub struct Button<'a> {
    label: Text<'a>,
    icon: Option<Icon>,
    kind: Kind,
    size: Size,
    corners: Option<Corners>,
    min_width: f32,
    width: Option<f32>,
    selected: bool,
    name: Option<Text<'a>>,
    id: Option<Id>,
}

impl<'a> Button<'a> {
    /// A button with a label.
    pub fn new(label: impl Into<Text<'a>>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            kind: Kind::Glass,
            size: Size::Regular,
            corners: None,
            min_width: 0.0,
            width: None,
            selected: false,
            name: None,
            id: None,
        }
    }

    /// What a screen reader says instead of the label, such as for a button with only an icon.
    pub fn name(mut self, name: impl Into<Text<'a>>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// A round button with only an icon.
    pub fn icon_only(icon: Icon) -> Self {
        Self::new("").icon(icon)
    }

    /// Puts an icon before the label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The most important button, in the accent color.
    pub fn prominent(mut self) -> Self {
        self.kind = Kind::Prominent;
        self
    }

    /// Clearer glass, for buttons over photos.
    pub fn clear(mut self) -> Self {
        self.kind = Kind::Clear;
        self
    }

    /// Glass in a color.
    pub fn tint(mut self, color: Color) -> Self {
        self.kind = Kind::Tinted(color);
        self
    }

    /// The old name of `tint`.
    #[deprecated(since = "0.10.0", note = "it has the name `tint` now")]
    pub fn tinted(self, color: Color) -> Self {
        self.tint(color)
    }

    /// Only a label, without a surface.
    pub fn plain(mut self) -> Self {
        self.kind = Kind::Plain;
        self
    }

    /// A smaller button.
    pub fn small(mut self) -> Self {
        self.size = Size::Small;
        self
    }

    /// A larger button.
    pub fn large(mut self) -> Self {
        self.size = Size::Large;
        self
    }

    /// Changes the corners.
    pub fn corners(mut self, corners: impl Into<Corners>) -> Self {
        self.corners = Some(corners.into());
        self
    }

    /// Makes it at least this wide.
    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = width;
        self
    }

    /// Makes it exactly this wide.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Shows it as switched on.
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = on;
        self
    }

    /// Identity within its region, for a button whose label changes.
    pub fn id(mut self, id: impl Hash) -> Self {
        self.id = Some(Id::new(id));
        self
    }
}

impl Button<'_> {
    /// Draws what lies below the label. Returns the color for that.
    fn draw_body(&self, ui: &mut Ui, id: Id, p: &Press, corners: Corners) -> Color {
        let accent = ui.ctx.theme.accent;
        let color = match self.kind {
            Kind::Prominent => Some(accent),
            Kind::Tinted(c) => Some(c),
            _ if self.selected => Some(accent),
            _ => None,
        };
        if self.kind == Kind::Plain && !self.selected {
            let fill = ui.surface.fill().fade(0.8 * p.hover + 0.8 * p.amount);
            ui.painter().fill(p.rect, corners, fill);
            return accent;
        }
        if ui.surface.glass {
            let fill = color.unwrap_or(ui.surface.fill());
            let light = 0.05 * p.hover + 0.08 * p.amount.max(0.0);
            let mut painter = ui.painter();
            painter.fill(p.rect, corners, fill);
            painter.fill(p.rect, corners, Color::WHITE.alpha(light));
            return color.map_or(ui.surface.text(), Color::contrasting);
        }
        let theme = &ui.ctx.theme;
        let m = if self.kind == Kind::Clear { theme.clear } else { theme.regular };
        let m = theme.made_like(Part::Button, m);
        let m = color.map_or(m, |c| tinted_glass(m, c));
        let mut g = glass(p.rect, corners, m);
        p.apply(&mut g);
        let surface = ui.glass(id, g, true);
        color.map_or(surface.text(), Color::contrasting)
    }
}

impl Button<'_> {
    /// Tells screen readers about it, which also find what is out of sight.
    fn describe(self, ui: &mut Ui, r: &Response) {
        ui.describe(|| {
            let name = match (self.name, self.icon) {
                (Some(name), _) => name,
                (None, Some(i)) if self.label.is_empty() => i.label().into(),
                _ => self.label,
            };
            let node = AccessNode::new(r.id, Role::Button, r.rect, name);
            if self.selected { node.selected(true) } else { node }
        });
    }
}

impl Size {
    /// Height, size of the letters and of the icon, and the space at the sides. `base` is the
    /// height of a usual one.
    fn measures(self, base: f32) -> (f32, f32, f32, f32) {
        match self {
            Self::Small => (0.8 * base, 12.0, 14.0, 11.0),
            Self::Regular => (base, 14.0, 17.0, 15.0),
            Self::Large => (1.36 * base, 16.0, 21.0, 22.0),
        }
    }
}

impl Widget for Button<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        let (height, font, icon_size, padding) = self.size.measures(ui.ctx.theme.control_height);
        let id = match self.id {
            Some(id) => ui.name(id),
            None => ui.name(("button", &*self.label, self.icon)),
        };
        let icon_width = self.icon.map_or(0.0, |_| icon_size);
        let gap = if !self.label.is_empty() && self.icon.is_some() { 7.0 } else { 0.0 };
        // A button of a fixed width uses the space at its sides before its label ends in dots.
        let room = match self.width {
            Some(w) => w - 12.0,
            None => room(ui).max(self.min_width) - 2.0 * padding,
        };
        let label = (!self.label.is_empty())
            .then(|| one_line(ui, &self.label, &semibold(font), room - icon_width - gap));
        let text_width = label.as_ref().map_or(0.0, |l| l.size.x);
        let content = text_width + gap + icon_width;
        let natural = if label.is_some() { content + 2.0 * padding } else { height };
        let width = self.width.unwrap_or(natural.max(self.min_width));

        let r = ui.allocate_response(id, vec2(width, height), Sense::Click);
        ui.focusable(&r);
        if is_unseen(ui, &r) {
            self.describe(ui, &r);
            return r;
        }
        offer_hand(ui, &r);
        let p = press(ui, &r, if ui.is_enabled() { 1.0 } else { 0.0 });

        let corners = self.corners.unwrap_or(ui.ctx.theme.corners_of(
            Part::Button,
            Corners::Capsule,
            p.rect.size(),
        ));
        let ink = self.draw_body(ui, id, &p, corners);

        let center = p.rect.center();
        let mut x = center.x - content * p.scale * 0.5;
        let mut painter = ui.painter();
        if let Some(icon) = self.icon {
            let half = icon_width * p.scale * 0.5;
            painter.icon(vec2(x + half, center.y), icon_size * p.scale, icon, ink);
            x += 2.0 * half + gap * p.scale;
        }
        if let Some(l) = &label {
            let y = center.y - l.size.y * p.scale * 0.5;
            painter.text_scaled(vec2(x, y), l, ink, p.scale);
        }
        ui.focus_ring(id, p.rect, corners);
        self.describe(ui, &r);
        r
    }
}

/// Shows icon buttons that share one piece of glass. Each has a tooltip, which is also its
/// name. Returns the one that was clicked.
pub(crate) fn button_group(ui: &mut Ui, items: &[(Icon, &str)]) -> Option<usize> {
    let height = ui.ctx.theme.control_height + 4.0;
    let cell = height + 4.0;
    let id = ui.name(("group", items.len()));
    let bar = ui.allocate(vec2(cell * items.len() as f32, height));
    let mut clicked = None;
    let mut body = bar;
    let (mut most, mut glow) = (0.0f32, None);
    let mut cells = Vec::with_capacity(items.len());
    for (i, (_, name)) in items.iter().enumerate() {
        let place = rect(bar.min.x + cell * i as f32, bar.min.y, cell, height);
        let r = ui.interact(id.with(i), place, Sense::Click);
        ui.focusable(&r);
        offer_hand(ui, &r);
        if r.clicked {
            clicked = Some(i);
        }
        let p = press(ui, &r, 1.0);
        if p.amount.abs() > 0.001 {
            body = body.union(p.rect.expand2(vec2(0.0, -1.0)));
        }
        most = most.max(p.amount);
        glow = brighter(glow, p.glow);
        tooltip(ui, &r, name);
        ui.describe(|| AccessNode::new(r.id, Role::Button, place, *name));
        cells.push((r.id, p));
    }
    let mut g = glass(
        body,
        ui.ctx.theme.corners_of(Part::Button, Corners::Capsule, body.size()),
        ui.ctx.theme.material_of(Part::Button),
    );
    g.brightness = 0.02 * most;
    g.glow = glow;
    let surface = ui.glass(id, g, true);
    for ((icon, _), (cell_id, p)) in items.iter().zip(&cells) {
        let light = p.rect.shrink(4.0);
        let corners = ui.ctx.theme.corners_of(Part::Button, Corners::Capsule, light.size());
        let mut painter = ui.painter();
        painter.fill(light, corners, surface.fill().fade(0.8 * p.hover));
        painter.icon(p.rect.center(), 18.0 * p.scale, *icon, surface.text());
        ui.focus_ring(*cell_id, light, corners);
    }
    clicked
}

/// Shows text that reacts like a link.
pub(crate) fn link(ui: &mut Ui, label: &str) -> Response {
    let id = ui.name(("link", label));
    let wrap = wrap_width(ui, 0.0);
    let layout = ui.layout_text(label, &medium(ui.ctx.theme.body_size), wrap);
    let place = ui.allocate(layout.size);
    // A line of text is lower than what a finger hits.
    let reach = place.expand2(vec2(0.0, (0.5 * (LEAST_TARGET - place.height())).max(0.0)));
    let mut r = ui.interact(id, reach, Sense::Click);
    r.rect = place;
    ui.focusable(&r);
    offer_hand(ui, &r);
    let accent = ui.ctx.theme.accent;
    let u = fade(ui.ctx, id.with("hover"), r.hovered);
    let mut painter = ui.painter();
    painter.text(r.rect.min, &layout, accent);
    for line in &layout.lines {
        let at = r.rect.min + vec2(line.rect.min.x, line.rect.max.y - 1.6);
        painter.fill(rect(at.x, at.y, line.rect.width() * u, 1.2), Corners::Sharp, accent.fade(u));
    }
    ui.focus_ring(id, r.rect, 4.0);
    ui.describe(|| AccessNode::new(id, Role::Link, reach, label));
    r
}

/// A surface for small controls: a fill on glass, and glass on anything else.
pub(crate) fn control_surface(
    ui: &mut Ui,
    id: Id,
    r: Rect,
    corners: Corners,
    material: Material,
    light: (f32, Option<(Vec2, f32)>),
) -> Surface {
    let corners = ui.ctx.theme.corners_of(Part::Button, corners, r.size());
    if ui.surface.glass {
        let fill = ui.surface.fill();
        ui.painter().fill(r, corners, fill);
        return ui.surface;
    }
    let mut g = glass(r, corners, material);
    (g.brightness, g.glow) = light;
    ui.glass(id, g, true)
}
