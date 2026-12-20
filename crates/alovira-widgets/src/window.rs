//! Floating windows and fixed panels of glass.

use std::hash::Hash;

use alovira_core::spring::Spring;
use alovira_core::{
    Corners, Cursor, Icon, Id, Insets, Material, Motion, Order, Placed, Rect, Response, Sense,
    Surface, Ui, Vec2, rect, vec2,
};

use crate::press::press;
use crate::util::{Text, follow, glass, keep_inside, mix, scale_about, semibold, smoothstep};

/// A window inside of the window. It can be dragged by its title and folded.
#[must_use = "a window only appears with `show`"]
pub struct Window<'a> {
    title: Text<'a>,
    position: Vec2,
    width: f32,
    open: Option<&'a mut bool>,
}

#[derive(Clone, Copy)]
struct State {
    min: Vec2,
    grab: Vec2,
    height: f32,
    folded: bool,
}

impl<'a> Window<'a> {
    const TITLE: f32 = 46.0;
    const CORNERS: f32 = 26.0;
    const PADDING: f32 = 18.0;

    /// A window. Its title is also its identity.
    pub fn new(title: impl Into<Text<'a>>) -> Self {
        Self { title: title.into(), position: vec2(80.0, 80.0), width: 280.0, open: None }
    }

    /// Where it appears the first time.
    pub fn position(mut self, position: impl Into<Vec2>) -> Self {
        self.position = position.into();
        self
    }

    /// Width in points. The height follows the content.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Adds a close button, and shows the window only while this is true.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Shows the window. Returns what the content returned while it is visible.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        if ui.ctx.is_hidden() {
            return None;
        }
        let id = Id::new(("window", &*self.title));
        let mut closes = self.open;
        let open = closes.as_ref().is_none_or(|o| **o);
        let (goal, motion) =
            if open { (1.0, Motion::new(0.44, 0.70)) } else { (0.0, Motion::new(0.26, 1.0)) };
        let motion = ui.ctx.motion(motion);
        let k = follow(ui.ctx, id, 0.0, goal, motion, Spring::PRECISION);
        if !open && k < 0.005 {
            return None;
        }
        let mut s = ui.ctx.try_get(id).unwrap_or(State {
            min: self.position,
            grab: Vec2::ZERO,
            height: Self::TITLE + 60.0,
            folded: false,
        });
        let fold = ui.ctx.animate(
            id.with("fold"),
            if s.folded { 1.0 } else { 0.0 },
            Motion::new(0.40, 0.80),
        );
        let (screen, ppp) = (ui.ctx.screen(), ui.ctx.pixels_per_point());
        let dark = if ui.ctx.theme.dark { 1.0 } else { 0.0 };
        let bar_size = vec2(self.width, Self::TITLE);
        let result = ui.layer(Order::Window, id, screen, Surface::glass(dark), |ui| {
            let height = mix(s.height, Self::TITLE, fold).max(1.0);
            let before = Rect::from_min_size(s.min, vec2(self.width, height));
            ui.interact(id.with("body"), before, Sense::Hover);
            let bar =
                ui.interact(id.with("bar"), Rect::from_min_size(s.min, bar_size), Sense::Drag);
            if let Some(p) = bar.pointer.filter(|_| bar.held) {
                if bar.pressed {
                    s.grab = p - s.min;
                }
                s.min = p - s.grab;
            }
            s.folded ^= bar.double_clicked;
            s.min = keep_inside(Rect::from_min_size(s.min, bar_size), screen).snap(ppp).min;

            // Everything is placed after the move, so nothing lags behind the window.
            let full = Rect::from_min_size(s.min, vec2(self.width, height));
            let scale = mix(0.82, 1.0, k);
            let scale = if (k - 1.0).abs() < 0.001 { 1.0 } else { scale };
            let body = scale_about(full, full.center(), scale);
            let held = if bar.held { 1.0 } else { 0.0 };
            let held = ui.ctx.animate(id.with("held"), held, Motion::SMOOTH).max(0.0);
            let mut m = ui.ctx.theme.thick;
            m.shadow *= 1.0 + 0.35 * held;
            m.shadow_offset *= 1.0 + 0.3 * held;
            let mut g = glass(body, Self::CORNERS, m);
            g.presence = k.clamp(0.0, 1.0);
            ui.surface = ui.glass(id, g, false);
            let seen = smoothstep(0.3, 0.9, k);

            let inner = ui.faded(seen, |ui| {
                let ink = ui.surface.text();
                let title = ui.layout_text(&self.title, &semibold(14.0), None);
                let strip = Rect::from_min_size(s.min, bar_size);
                ui.painter().text_centered(strip, &title, ink, 1.0);
                let y = strip.center().y;
                let icon = if s.folded { Icon::ChevronDown } else { Icon::ChevronUp };
                let name = if s.folded { "Unfold" } else { "Fold" };
                let fold_button =
                    corner_button(ui, id.with("folder"), vec2(strip.max.x - 24.0, y), icon, name);
                s.folded ^= fold_button.clicked;
                if let Some(open) = &mut closes {
                    let at = vec2(strip.min.x + 24.0, y);
                    if corner_button(ui, id.with("closer"), at, Icon::Close, "Close").clicked {
                        **open = false;
                        ui.ctx.request_repaint();
                    }
                }
                if fold > 0.995 {
                    return None;
                }
                let place = rect(
                    s.min.x + Self::PADDING,
                    s.min.y + Self::TITLE,
                    self.width - 2.0 * Self::PADDING,
                    (screen.max.y - s.min.y - Self::TITLE).max(0.0),
                );
                let placed = ui.faded(1.0 - fold, |ui| {
                    ui.clipped(body, |ui| {
                        ui.enabled(open, |ui| ui.at(id.with("content"), place, content))
                    })
                });
                let new = Self::TITLE + placed.rect.height() + Self::PADDING;
                if (new - s.height).abs() > 0.5 {
                    s.height = new;
                    ui.ctx.request_relayout();
                }
                Some(placed.inner)
            });
            if s.folded != (fold > 0.5) || bar.held {
                ui.ctx.request_repaint();
            }
            inner
        });
        ui.ctx.set(id, s);
        result.inner
    }
}

fn corner_button(ui: &mut Ui, id: Id, center: Vec2, icon: Icon, name: &str) -> Response {
    let place = Rect::from_center_size(center, Vec2::splat(24.0));
    let r = ui.interact(id, place, Sense::Click);
    if r.hovered {
        ui.ctx.set_cursor(Cursor::Hand);
    }
    let p = press(ui, &r, 1.0);
    let s = ui.surface;
    let mut painter = ui.painter();
    painter.fill(p.rect, Corners::Capsule, s.fill().fade(1.0 + p.hover));
    painter.icon(p.rect.center(), 13.0 * p.scale, icon, s.text());
    ui.describe(|| {
        alovira_core::AccessNode::new(id, alovira_core::access::Role::Button, place, name)
    });
    r
}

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
        let dark = if ui.ctx.theme.dark { 1.0 } else { 0.0 };
        let material = self.material.unwrap_or(ui.ctx.theme.thick);
        ui.layer(self.order, self.id, r.inset(self.padding), Surface::glass(dark), |ui| {
            ui.interact(self.id, r, Sense::Hover);
            ui.surface = ui.glass(self.id, glass(r, self.corners, material), self.adaptive);
            content(ui)
        })
    }
}
