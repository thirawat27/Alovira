//! Buttons and links.

use std::hash::Hash;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    Color, Corners, Cursor, Glass, Icon, Id, Material, Motion, Outline, Rect, Response, Sense,
    Spring, Surface, Ui, Vec2, Widget, rect, vec2,
};

use crate::press::{brighter, press};
use crate::tooltip::tooltip;
use crate::util::{
    Text, fade, follow, glass, medium, one_line, room, semibold, smoothstep, wrap_width,
};

/// Glass colored like a traffic light behind it.
pub fn tinted_glass(material: Material, color: Color) -> Material {
    Material {
        tint: color.alpha(0.86 * color.a),
        inner_glow: 0.15,
        rim: 0.8,
        shadow_tint: 0.7,
        ..material
    }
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
            id: None,
        }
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
    pub fn tinted(mut self, color: Color) -> Self {
        self.kind = Kind::Tinted(color);
        self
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

impl Widget for Button<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        let base = ui.ctx.theme.control_height;
        let (height, font, icon_size, padding) = match self.size {
            Size::Small => (0.8 * base, 12.0, 14.0, 11.0),
            Size::Regular => (base, 14.0, 17.0, 15.0),
            Size::Large => (1.36 * base, 16.0, 21.0, 22.0),
        };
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
        if r.hovered {
            ui.ctx.set_cursor(Cursor::Hand);
        }
        let p = press(ui, &r, if ui.is_enabled() { 1.0 } else { 0.0 });

        let corners = self.corners.unwrap_or(ui.ctx.theme.corners(Corners::Capsule, p.rect.size()));
        let accent = ui.ctx.theme.accent;
        let color = match self.kind {
            Kind::Prominent => Some(accent),
            Kind::Tinted(c) => Some(c),
            _ if self.selected => Some(accent),
            _ => None,
        };
        let ink = if self.kind == Kind::Plain && !self.selected {
            let fill = ui.surface.fill().fade(0.8 * p.hover + 0.8 * p.amount);
            ui.painter().fill(p.rect, corners, fill);
            accent
        } else if ui.surface.glass {
            let fill = color.unwrap_or(ui.surface.fill());
            let light = 0.05 * p.hover + 0.08 * p.amount.max(0.0);
            let mut painter = ui.painter();
            painter.fill(p.rect, corners, fill);
            painter.fill(p.rect, corners, Color::WHITE.alpha(light));
            color.map_or(ui.surface.text(), Color::contrasting)
        } else {
            let theme = &ui.ctx.theme;
            let m = if self.kind == Kind::Clear { theme.clear } else { theme.regular };
            let m = color.map_or(m, |c| tinted_glass(m, c));
            let mut g = glass(p.rect, corners, m);
            p.apply(&mut g);
            let surface = ui.glass(id, g, true);
            color.map_or(surface.text(), Color::contrasting)
        };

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
        ui.describe(|| {
            let name = match self.icon {
                Some(i) if self.label.is_empty() => i.label().into(),
                _ => self.label.into_owned(),
            };
            let node = AccessNode::new(id, Role::Button, r.rect, name);
            if self.selected { node.selected(true) } else { node }
        });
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
        if r.hovered {
            ui.ctx.set_cursor(Cursor::Hand);
        }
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
    let mut g =
        glass(body, ui.ctx.theme.corners(Corners::Capsule, body.size()), ui.ctx.theme.regular);
    g.brightness = 0.02 * most;
    g.glow = glow;
    let surface = ui.glass(id, g, true);
    for ((icon, _), (cell_id, p)) in items.iter().zip(&cells) {
        let light = p.rect.shrink(4.0);
        let corners = ui.ctx.theme.corners(Corners::Capsule, light.size());
        let mut painter = ui.painter();
        painter.fill(light, corners, surface.fill().fade(0.8 * p.hover));
        painter.icon(p.rect.center(), 18.0 * p.scale, *icon, surface.text());
        ui.focus_ring(*cell_id, light, corners);
    }
    clicked
}

/// How far the pieces of a split button reach out to each other.
fn fuse(lead: f32, tail: f32) -> f32 {
    22.0 * smoothstep(0.0, 0.25, lead) * (1.0 - smoothstep(0.55, 0.96, tail))
}

/// One of the drops that a split button lets go.
struct Drop {
    /// How far it is on its way, which may go a little too far, and the same between 0 and 1.
    t: f32,
    c: f32,
    hovered: bool,
    press: crate::Press,
}

impl Drop {
    /// Moves a drop to where it belongs. `place` tells where that is on the way. Returns whether
    /// it was clicked too.
    fn show(
        ui: &mut Ui,
        (id, index): (Id, usize),
        icon: Icon,
        open: bool,
        place: impl Fn(f32, f32) -> Rect,
    ) -> (Self, bool) {
        let target = if open { 1.0 } else { 0.0 };
        let motion = ui.ctx.motion(Motion::new(0.40 + 0.055 * index as f32, 0.72));
        let id = id.with(index);
        let t = follow(ui.ctx, id, 0.0, target, motion, Spring::PRECISION);
        let c = t.clamp(0.0, 1.0);
        let r = if open {
            let r = ui.interact(id, place(t, c), Sense::Click);
            ui.focusable(&r);
            ui.describe(|| AccessNode::new(id, Role::Button, r.rect, icon.label()));
            r
        } else {
            Response::idle(id, place(t, c))
        };
        if r.hovered {
            ui.ctx.set_cursor(Cursor::Hand);
        }
        (Self { t, c, hovered: r.hovered, press: press(ui, &r, target) }, r.clicked)
    }
}

/// The icon of a split button. A plus turns into a cross.
fn draw_split_icon(ui: &mut Ui, icon: Icon, p: &crate::Press, turn: f32, ink: Color) {
    let center = p.rect.center();
    let mut painter = ui.painter();
    if icon == Icon::Plus {
        let (s, c) = (turn * std::f32::consts::FRAC_PI_4).sin_cos();
        for arm in [vec2(c, s), vec2(-s, c)] {
            let arm = arm * (8.5 * p.scale);
            painter.line(center - arm, center + arm, 2.4, ink);
        }
    } else {
        painter.icon(center, 22.0 * p.scale, icon, ink);
    }
}

/// Shows a round button that splits into colored drops. Returns the drop that was clicked.
pub(crate) fn split_button(ui: &mut Ui, icon: Icon, items: &[(Icon, Color)]) -> Option<usize> {
    const SIZE: f32 = 52.0;
    const PITCH: f32 = 64.0;
    let id = ui.name(("split", icon));
    let place = ui.allocate(vec2(SIZE + PITCH * items.len() as f32, SIZE));
    let place = Rect::from_min_size(place.min, Vec2::splat(SIZE));
    let mut open: bool = ui.ctx.get(id);
    let was_open = open;
    let mut clicked = None;

    let mut drops = Vec::with_capacity(items.len());
    for (i, (icon, _)) in items.iter().enumerate() {
        let center = |t: f32| place.center() + vec2(PITCH * (i + 1) as f32 * t, 0.0);
        let (drop, hit) = Drop::show(ui, (id, i), *icon, was_open, |t, c| {
            Rect::from_center_size(center(t), Vec2::splat(SIZE * (0.45 + 0.55 * c)))
        });
        if hit {
            clicked = Some(i);
            open = false;
        }
        drops.push(drop);
    }
    let main = ui.interact(id, place, Sense::Click);
    ui.focusable(&main);
    ui.describe(|| AccessNode::new(id, Role::Button, place, icon.label()).expanded(was_open));
    if main.hovered {
        ui.ctx.set_cursor(Cursor::Hand);
    }
    open ^= main.clicked;
    if was_open {
        let over = main.hovered || drops.iter().any(|d| d.hovered);
        open &= !(ui.ctx.input.pressed && !over || ui.ctx.take_escape());
    }
    ui.ctx.set(id, open);
    let p = press(ui, &main, 1.0);

    let lead = drops.iter().fold(0.0f32, |a, d| a.max(d.c));
    let tail = drops.iter().fold(1.0f32, |a, d| a.min(d.c));
    let mut shapes = vec![(Outline::new(p.rect, Corners::Capsule), Color::TRANSPARENT)];
    let mut glow = p.glow;
    for (d, (_, color)) in drops.iter().zip(items) {
        shapes.push((Outline::new(d.press.rect, Corners::Capsule), color.alpha(0.62 * d.c)));
        glow = brighter(glow, d.press.glow);
    }
    let mut g = Glass::group(shapes, ui.ctx.theme.regular);
    g.fuse = fuse(lead, tail);
    g.brightness = 0.02 * p.amount.max(0.0);
    g.glow = glow;
    let ink = ui.glass(id, g, true).text();

    let turn = ui.ctx.animate(id.with("turn"), if open { 1.0 } else { 0.0 }, Motion::BOUNCY);
    draw_split_icon(ui, icon, &p, turn, ink);
    let mut painter = ui.painter();
    for (d, (icon, color)) in drops.iter().zip(items) {
        let q = ((d.t - 0.35) / 0.5).clamp(0.0, 1.0);
        let size = 22.0 * d.press.scale * (0.6 + 0.4 * q);
        painter.icon(d.press.rect.center(), size, *icon, color.contrasting().alpha(q));
    }
    ui.focus_ring(id, p.rect, Corners::Capsule);
    if was_open {
        for (i, d) in drops.iter().enumerate() {
            ui.focus_ring(id.with(i), d.press.rect, Corners::Capsule);
        }
    }
    clicked
}

/// Shows text that reacts like a link.
pub(crate) fn link(ui: &mut Ui, label: &str) -> Response {
    let id = ui.name(("link", label));
    let wrap = wrap_width(ui, 0.0);
    let layout = ui.layout_text(label, &medium(ui.ctx.theme.body_size), wrap);
    let r = ui.allocate_response(id, layout.size, Sense::Click);
    ui.focusable(&r);
    if r.hovered {
        ui.ctx.set_cursor(Cursor::Hand);
    }
    let accent = ui.ctx.theme.accent;
    let u = fade(ui.ctx, id.with("hover"), r.hovered);
    let mut painter = ui.painter();
    painter.text(r.rect.min, &layout, accent);
    for line in &layout.lines {
        let at = r.rect.min + vec2(line.rect.min.x, line.rect.max.y - 1.6);
        painter.fill(rect(at.x, at.y, line.rect.width() * u, 1.2), Corners::Sharp, accent.fade(u));
    }
    ui.focus_ring(id, r.rect, 4.0);
    ui.describe(|| AccessNode::new(id, Role::Link, r.rect, label));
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
    let corners = ui.ctx.theme.corners(corners, r.size());
    if ui.surface.glass {
        let fill = ui.surface.fill();
        ui.painter().fill(r, corners, fill);
        return ui.surface;
    }
    let mut g = glass(r, corners, material);
    (g.brightness, g.glow) = light;
    ui.glass(id, g, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_only_pull_while_they_part() {
        assert_eq!(fuse(0.0, 0.0), 0.0);
        assert!(fuse(0.6, 0.3) > 10.0);
        assert_eq!(fuse(1.0, 1.0), 0.0);
    }
}
