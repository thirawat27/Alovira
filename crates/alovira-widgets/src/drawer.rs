//! A panel that comes out of the side of the window.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    Color, Corners, Icon, Id, Insets, Motion, Order, Rect, Sense, Spring, Ui, Vec2, vec2,
};

use crate::dialog::MARGIN;
use crate::scroll::fitted;
use crate::util::{Text, follow, glass, on_glass, one_line, semibold};
use crate::window::corner_button;

/// A panel that comes out of the side of the window, with room for more than a dialog has. The user
/// closes it with its cross, with Escape or with a click beside it.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Drawer, Widgets};
///
/// fn settings(ui: &mut Ui, open: &mut bool, sound: &mut bool) {
///     *open |= ui.button("Settings").clicked();
///     Drawer::new("Settings", open).show(ui, |ui| ui.toggle("Sound", sound));
/// }
/// ```
#[derive(Debug)]
#[must_use = "a drawer only appears with `show`"]
pub struct Drawer<'a> {
    title: Text<'a>,
    open: &'a mut bool,
    width: f32,
    left: bool,
}

impl<'a> Drawer<'a> {
    /// Height of the part with the title, which does not scroll.
    const HEAD: f32 = 56.0;
    const PADDING: f32 = 22.0;

    /// A drawer at the right that is there while `open` is true.
    pub fn new(title: impl Into<Text<'a>>, open: &'a mut bool) -> Self {
        Self { title: title.into(), open, width: 360.0, left: false }
    }

    /// Width in points, as far as the window has that.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(120.0);
        self
    }

    /// Puts it at the left.
    pub fn left(mut self) -> Self {
        self.left = true;
        self
    }

    /// Where it is when `t` of it came out.
    fn place(&self, screen: Rect, t: f32) -> Rect {
        /// How far its shadow goes.
        const SHADOW: f32 = 40.0;
        let room = screen.shrink(MARGIN).size().max(Vec2::splat(Self::HEAD));
        let size = vec2(self.width.min(room.x), room.y);
        let away = (1.0 - t) * (size.x + MARGIN + SHADOW);
        let x = if self.left {
            screen.min.x + MARGIN - away
        } else {
            screen.max.x - MARGIN - size.x + away
        };
        Rect::from_min_size(vec2(x, screen.min.y + MARGIN), size)
    }

    /// Shows it. Returns what `content` returned, or nothing while the drawer is closed.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        if ui.ctx.is_hidden() {
            return None;
        }
        let id = Id::new(("drawer", &*self.title));
        let usable = *self.open;
        let motion = ui.ctx.motion(Motion::new(0.38, 0.9));
        let goal = if usable { 1.0 } else { 0.0 };
        let t = follow(ui.ctx, id, 0.0, goal, motion, Spring::PRECISION);
        if !usable && t < 0.004 {
            return None;
        }
        let (screen, surface) = (ui.ctx.screen(), on_glass(&ui.ctx.theme));
        let body = self.place(screen, t);
        let placed = ui.layer(Order::Dialog, id, screen, surface, |ui| {
            let beside = ui.interact(id.with("beside"), screen, Sense::Click);
            if usable {
                ui.ctx.hold_focus();
            }
            let dim = Color::BLACK.alpha(0.22 * t.clamp(0.0, 1.0));
            ui.painter().fill(screen.expand(64.0), Corners::Sharp, dim);
            // Otherwise a click on the panel would be one beside it.
            ui.interact(id.with("body"), body, Sense::Hover);
            let corners = ui.ctx.theme.corners(30.0, body.size());
            ui.surface = ui.glass(id, glass(body, corners, ui.ctx.theme.thick), false);
            let (inner, crossed) =
                ui.clipped(body, |ui| ui.reachable(usable, |ui| self.fill(ui, id, body, content)));
            if usable && (crossed || beside.clicked || ui.ctx.take_escape()) {
                *self.open = false;
                ui.ctx.request_repaint();
            }
            inner
        });
        Some(placed.inner)
    }

    /// Shows what is on the panel. Returns also whether the cross was clicked.
    fn fill<R>(
        &self,
        ui: &mut Ui,
        id: Id,
        body: Rect,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> (R, bool) {
        let middle = body.min.y + 0.5 * Self::HEAD + 4.0;
        let title = one_line(ui, &self.title, &semibold(17.0), body.width() - 80.0);
        let at = vec2(body.min.x + Self::PADDING, middle - 0.5 * title.size.y);
        let ink = ui.surface.text();
        ui.painter().text(at, &title, ink);
        let place = Rect::from_min_size(at, title.size);
        ui.describe(|| AccessNode::new(id, Role::Heading, place, &*self.title));

        let panel = body.inset(Insets { top: Self::HEAD, ..Insets::default() });
        let sides = Insets { left: Self::PADDING, right: Self::PADDING, ..Insets::default() };
        let area = panel.inset(Insets { top: 8.0, bottom: Self::PADDING, ..sides });
        let (inner, _) = fitted(ui, id.with("content"), panel, (area, Self::PADDING), content);
        let (at, name) = (vec2(body.max.x - 28.0, middle), ui.ctx.theme.words.close);
        (inner, corner_button(ui, id.with("close"), at, Icon::Close, name).clicked)
    }
}
