//! A floating button with more buttons.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Icon, Id, Motion, Order, Part, Rect, Sense, Ui, Vec2, rect, vec2};

use crate::press::press;
use crate::util::{Text, appears, glass, medium, offer_hand, on_glass, smoothstep};

/// A round button in the lower corner of the window that opens a few more above it, for what one does most
/// often on a page.
///
/// ```
/// use alovira_core::{Icon, Ui};
/// use alovira_widgets::SpeedDial;
///
/// fn page(ui: &mut Ui) {
///     let dial = SpeedDial::new("New", Icon::Plus);
///     let dial = dial.action(Icon::Mail, "Message").action(Icon::Folder, "Folder");
///     if let Some(action) = dial.show(ui) {
///         println!("{action} was clicked");
///     }
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `show`"]
pub struct SpeedDial<'a> {
    name: Text<'a>,
    icon: Icon,
    actions: Vec<(Icon, Text<'a>)>,
    inset: Vec2,
    tint: Option<Color>,
}

const SIZE: f32 = 56.0;
const SMALL: f32 = 44.0;
const GAP: f32 = 10.0;

impl<'a> SpeedDial<'a> {
    /// A button without actions yet. The name is what a screen reader says.
    pub fn new(name: impl Into<Text<'a>>, icon: Icon) -> Self {
        Self { name: name.into(), icon, actions: Vec::new(), inset: Vec2::splat(20.0), tint: None }
    }

    /// Adds an action. The first one is the closest to the button.
    pub fn action(mut self, icon: Icon, name: impl Into<Text<'a>>) -> Self {
        self.actions.push((icon, name.into()));
        self
    }

    /// How far it is from the right and the lower edge of the window, 20 points as a rule.
    pub fn inset(mut self, right: f32, bottom: f32) -> Self {
        self.inset = vec2(right, bottom);
        self
    }

    /// Color of the button, instead of [`Theme::accent`](alovira_core::Theme::accent).
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }

    /// Shows it. Returns the index of the action that was clicked, which also closes it.
    pub fn show(self, ui: &mut Ui) -> Option<usize> {
        if ui.ctx.is_hidden() {
            return None;
        }
        let id = Id::new(("speed dial", &*self.name));
        let screen = ui.ctx.safe_area();
        let end = screen.max - self.inset;
        let place = Rect::from_min_max(end - Vec2::splat(SIZE), end);
        let mut open = ui.ctx.is_open(id);
        let was_open = open;
        let motion = [Motion::new(0.32, 0.86), Motion::new(0.18, 1.0)];
        let t = appears(ui, id.with("open"), open, motion).unwrap_or(0.0);
        let surface = on_glass(&ui.ctx.theme);
        let inner = ui.layer(Order::Bar, id, screen, surface, |ui| {
            let mut clicked = None;
            if open {
                // A click elsewhere closes it.
                let beside = ui.interact(id.with("beside"), screen, Sense::Click);
                open = !beside.clicked && !ui.ctx.take_escape();
            }
            if t > 0.0 {
                for i in 0..self.actions.len() {
                    if self.show_action(ui, id.with(i), (i, t, was_open), place) {
                        clicked = Some(i);
                        open = false;
                    }
                }
            }
            let r = ui.interact(id, place, Sense::Click);
            ui.focusable(&r);
            offer_hand(ui, &r);
            if r.clicked {
                open = !was_open;
            }
            let p = press(ui, &r, 1.0);
            let tint = self.tint.unwrap_or(ui.ctx.theme.accent);
            let mut g = glass(
                p.rect,
                ui.ctx.theme.pill(p.rect.size()),
                crate::tinted_glass(ui.ctx.theme.material_of(Part::Button), tint),
            );
            p.apply(&mut g);
            ui.glass(id, g, false);
            let ink = tint.contrasting();
            let mut painter = ui.painter();
            let (center, size) = (p.rect.center(), 24.0 * p.scale);
            painter.icon(center, size, self.icon, ink.fade(1.0 - t.clamp(0.0, 1.0)));
            painter.icon(center, size, Icon::Close, ink.fade(t.clamp(0.0, 1.0)));
            ui.focus_ring(id, place, ui.ctx.theme.pill(place.size()));
            ui.describe(|| AccessNode::new(id, Role::Button, place, &*self.name).expanded(open));
            clicked
        });
        if open != was_open {
            ui.ctx.set_open(id, open);
            ui.ctx.request_repaint();
        }
        inner.inner
    }

    /// Returns whether it was clicked.
    fn show_action(
        &self,
        ui: &mut Ui,
        id: Id,
        (i, t, usable): (usize, f32, bool),
        main: Rect,
    ) -> bool {
        let (icon, name) = &self.actions[i];
        // One after the other, from the button on.
        let from = 0.5 * i as f32 / self.actions.len() as f32;
        let seen = smoothstep(from, from + 0.5, t);
        let up = GAP + (SMALL + GAP) * i as f32 + SMALL;
        let left = main.center().x - 0.5 * SMALL;
        let top = main.min.y - up + 16.0 * (1.0 - seen);
        let button = rect(left, top, SMALL, SMALL);
        let text = ui.layout_text(name, &medium(13.5), None);
        let plate = text.size + vec2(22.0, 12.0);
        let y = button.center().y - 0.5 * plate.y;
        let label = rect(left - GAP - plate.x, y, plate.x, plate.y);
        let r =
            ui.interact(id, button.union(label), if usable { Sense::Click } else { Sense::Hover });
        if usable {
            ui.focusable(&r);
        }
        offer_hand(ui, &r);
        let p = press(ui, &r, 0.6);
        for (n, place) in [label, button].into_iter().enumerate() {
            let mut g = glass(
                place,
                ui.ctx.theme.pill(place.size()),
                ui.ctx.theme.material_of(Part::Button),
            );
            p.apply(&mut g);
            g.presence = seen;
            let s = ui.glass(id.with(n), g, true);
            let mut painter = ui.painter().faded(seen);
            if n == 0 {
                painter.text_centered(place, &text, s.text(), 1.0);
            } else {
                painter.icon(place.center(), 19.0 * p.scale, *icon, s.text());
            }
        }
        ui.focus_ring(id, button, ui.ctx.theme.pill(button.size()));
        if usable {
            ui.describe(|| AccessNode::new(id, Role::Button, r.rect, &**name));
        }
        r.clicked && usable
    }
}
