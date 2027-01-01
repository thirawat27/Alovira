//! A floating bar of tabs.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    Color, Corners, Glass, Icon, Id, Insets, Mask, Material, Motion, Order, Outline, Painter, Rect,
    Response, Sense, Spring, Theme, Ui, Vec2, Widget, vec2,
};

use crate::choice::choose;
use crate::thumb::{Flex, Goal, Thumb};
use crate::tooltip::tooltip;
use crate::util::{follow, glass, mix, offer_hand, on_glass, readable_on, semibold, with};

/// A floating bar of tabs. The selection lifts into a drop of clear glass while it is held or
/// on its way. Where the names have no room, there are only the icons, and a tip tells the name.
#[must_use = "it only appears with `show`"]
pub struct TabBar<'a, S> {
    selected: &'a mut usize,
    tabs: &'a [(Icon, S)],
    center: Option<Vec2>,
    room: Option<f32>,
    id: Id,
}

/// Measures of a bar.
#[derive(Clone, Copy)]
struct Tabs {
    count: usize,
    /// Distance from the middle of a tab to the next one.
    pitch: f32,
    pill: Vec2,
}

impl Tabs {
    const PITCH: f32 = 77.0;
    /// How much wider a pill is than the distance between two tabs.
    const OVERLAP: f32 = 9.0;
    const HEIGHT: f32 = 54.0;
    const PADDING: f32 = 4.0;
    /// How much larger the drop is than a pill.
    const LIFT: Vec2 = vec2(26.0, 23.0);

    /// Tabs that stand closer where there is less room.
    fn new(count: usize, room: f32) -> Self {
        let count = count.max(1);
        let most = (room - Self::OVERLAP - 2.0 * Self::PADDING) / count as f32;
        let pitch = Self::PITCH.min(most.max(30.0));
        Self { count, pitch, pill: vec2(pitch + Self::OVERLAP, Self::HEIGHT) }
    }

    fn size(&self) -> Vec2 {
        let width = self.pitch * (self.count - 1) as f32 + self.pill.x;
        vec2(width, self.pill.y) + Vec2::splat(2.0 * Self::PADDING)
    }

    /// Center of a tab, from the left end of the bar.
    fn home(&self, i: usize) -> f32 {
        Self::PADDING + self.pill.x * 0.5 + self.pitch * i as f32
    }

    /// Whether this tab is the closest one.
    fn is_at(&self, x: f32, i: usize) -> bool {
        self.nearest(x) == i
    }

    /// The tab that is closest.
    fn nearest(&self, x: f32) -> usize {
        ((x - self.home(0)) / self.pitch).round().clamp(0.0, (self.count - 1) as f32) as usize
    }
}

impl<S: AsRef<str>> Widget for TabBar<'_, S> {
    fn show(self, ui: &mut Ui) -> Response {
        Self::show(self, ui)
    }
}

impl<'a, S: AsRef<str>> TabBar<'a, S> {
    /// A bar with these tabs, of which the one at `selected` is open.
    pub fn new(selected: &'a mut usize, tabs: &'a [(Icon, S)]) -> Self {
        Self { selected, tabs, center: None, room: None, id: Id::new("tab bar") }
    }

    /// Where the middle of the bar is. Otherwise it floats at the bottom of the region.
    pub fn center(mut self, center: Vec2) -> Self {
        self.center = Some(center);
        self
    }

    /// The width that it has to fit into, when that is less than the window.
    pub(crate) fn within(mut self, room: f32) -> Self {
        self.room = Some(room);
        self
    }

    /// Tells several bars in one window apart.
    pub fn id(mut self, id: impl std::hash::Hash) -> Self {
        self.id = Id::new("tab bar").with(id);
        self
    }

    /// Shows the bar above the content. The response tells whether another tab was chosen.
    pub fn show(self, ui: &mut Ui) -> Response {
        const MARGIN: f32 = 8.0;
        let area = ui.area();
        let usual = if self.center.is_some() { ui.ctx.safe_area().width() } else { area.width() };
        let room = self.room.unwrap_or(usual);
        let tabs = Tabs::new(self.tabs.len(), room - 2.0 * MARGIN);
        let size = tabs.size();
        let below = vec2(area.center().x, area.max.y - 30.0 - size.y * 0.5);
        let center = self.center.unwrap_or(below);
        let bar = Rect::from_center_size(center, size).snap(ui.ctx.pixels_per_point());
        let surface = on_glass(&ui.ctx.theme);
        ui.layer(Order::Bar, self.id, bar, surface, |ui| self.draw(ui, bar, tabs)).inner
    }

    fn draw(self, ui: &mut Ui, bar: Rect, tabs: Tabs) -> Response {
        let id = self.id;
        let mut r = ui.interact(id, bar, Sense::Drag);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let before = (*self.selected).min(tabs.count - 1);
        let mut t = Thumb::load(ui.ctx, id, tabs.home(before));
        let dragged = t.drag(&r, bar.min.x, (tabs.home(0), tabs.home(tabs.count - 1)), 10.0);
        let nearest = |x| tabs.nearest(x);
        let now = choose(ui, &mut r, (before, tabs.count), &mut t, nearest, nearest);
        if !self.tabs.is_empty() {
            *self.selected = now;
        }
        let follow = if dragged.is_some() && !r.pressed {
            Motion::new(0.12, 0.94)
        } else {
            Motion::new(0.30, 0.90)
        };
        let goal = Goal {
            target: dragged.unwrap_or(tabs.home(now)),
            follow,
            raised: r.held,
            rest: tabs.pill,
            lifted: tabs.pill + Tabs::LIFT,
            flex: Flex::BLOB.liquid(ui.ctx.theme.blob.liquidity),
        };
        t.step(&goal, &ui.ctx.theme, ui.ctx.dt());

        let body = draw_bar(ui, &r, bar);
        let named = self.draw_tabs(ui, &t, (bar, tabs), &body);
        ui.focus_ring(id, body.rect, ui.ctx.theme.pill(body.rect.size()));
        t.save(ui.ctx, id);
        for (i, (_, label)) in self.tabs.iter().enumerate() {
            let center = vec2(bar.min.x + tabs.home(i), bar.center().y);
            let cell = Rect::from_center_size(center, tabs.pill);
            let node = || AccessNode::new(id.with(i), Role::Tab, cell, label.as_ref());
            ui.describe(|| node().selected(i == now).place(i + 1, self.tabs.len()));
            if !named
                && r.pointer.is_some_and(|p| cell.contains(p) && tabs.is_at(p.x - bar.min.x, i))
            {
                let mut own = r;
                (own.id, own.rect) = (node().id, cell);
                tooltip(ui, &own, label.as_ref());
            }
        }
        r
    }

    /// Draws the tabs with the drop of glass over the chosen one. Returns whether there was room for
    /// their names.
    fn draw_tabs(&self, ui: &mut Ui, t: &Thumb, (bar, tabs): (Rect, Tabs), body: &Body) -> bool {
        let (dark, ink) = (ui.surface.darkness, ui.surface.text());
        let lift = t.lift().clamp(0.0, 1.0);
        let center = bar.center();
        let x_of = |x: f32| center.x + (bar.min.x + x - center.x) * body.stretch;
        let at = Rect::from_center_size(vec2(x_of(t.position()), center.y), t.size);
        let at = if t.resting { at.snap(ui.ctx.pixels_per_point()) } else { at };
        let theme = &ui.ctx.theme;
        let flat = theme.is_flat();
        let blob = match theme.pill(at.size()) {
            Corners::Capsule => Outline::stretched_capsule(at, t.base, mix(2.18, 2.3, lift)),
            corners => Outline::new(at, corners),
        };
        let veil =
            if theme.reduce_transparency { 1.0 } else { 0.75 * theme.glass_tint.clamp(0.0, 1.0) };
        // About what the chosen one lies on, whatever is behind the glass.
        let paper = Color::gray(if dark > 0.5 { 0.14 } else { 0.82 });
        let accent = readable_on(theme.accent, ink.alpha(1.0), paper);
        let (lens, warp) = drop_glass(theme, veil);

        let shade = Color::BLACK
            .alpha(mix(0.09, 0.50, dark) * if flat { 1.0 } else { (1.0 - 1.5 * lift).max(0.0) });
        let milk = Color::WHITE.lerp(Color::gray(0.30), dark).alpha(if flat {
            0.0
        } else {
            0.85 * veil * lift
        });
        let mut painter = ui.painter();
        painter.fill_outline(blob, shade);
        painter.fill_outline(blob, milk);

        let style = semibold(10.5);
        let labels: Vec<_> =
            self.tabs.iter().map(|(_, l)| ui.layout_text(l.as_ref(), &style, None)).collect();
        // Shortened names tell less than none.
        let named = labels.iter().all(|l| l.size.x <= tabs.pitch - 4.0);
        let up = if named { 7.5 } else { 0.0 };
        let items = |mut painter: Painter, color: Color, k: f32| {
            for (i, ((icon, _), label)) in self.tabs.iter().zip(&labels).enumerate() {
                let c = vec2(x_of(tabs.home(i)), center.y);
                painter.icon(c - vec2(0.0, up * k), 23.0 * k, *icon, color);
                if named {
                    let row = Rect::from_center_size(c + vec2(0.0, 14.5 * k), Vec2::ZERO);
                    painter.text_centered(row, label, color, k);
                }
            }
        };
        items(ui.painter().outside(blob), ink, 1.0);
        let piece = |material: Material| {
            let mut g = Glass::new(blob, material);
            (g.darkness, g.presence, g.highlight_angle) = (dark, lift, t.angle);
            g
        };
        let mut lens = piece(lens);
        lens.glow = body.glow(mix(0.45, 0.12, dark));
        if !flat {
            ui.painter().glass(lens);
        }
        items(ui.painter().inside(blob), accent, 1.0 + if flat { 0.0 } else { 0.18 * lift });
        if flat {
            return named;
        }
        // Labels bend over the bar only. Where the drop stands proud, the lens is alone.
        let over = Mask::inside(Outline::new(body.rect.shrink(3.5), Corners::Capsule))
            .feather(Insets::all(6.0));
        ui.painter().masked(over).glass(piece(warp));
        named
    }
}

/// What the drop is made of, and what bends the labels in it. Both bend less the more the theme
/// veils what is below glass.
fn drop_glass(theme: &Theme, veil: f32) -> (Material, Material) {
    let lens = with(theme.blob, |m| {
        m.refraction *= 1.0 - 0.55 * veil;
        m.pinch *= 1.0 - 0.6 * veil;
        m.dispersion *= 1.0 - 0.7 * veil;
        m.inner_glow += 0.10 * veil;
    });
    let warp = with(theme.blob_labels, |m| {
        m.refraction *= 1.0 - 0.55 * veil;
        m.dispersion *= 1.0 - 0.7 * veil;
    });
    (lens, warp)
}

/// The bar as it is drawn, which gives a little under the finger.
struct Body {
    rect: Rect,
    /// How much wider it is than at rest.
    stretch: f32,
    /// Where the light of the finger is, and how strong.
    spot: Vec2,
    light: f32,
}

impl Body {
    fn glow(&self, strength: f32) -> Option<(Vec2, f32)> {
        (self.light > 0.003).then_some((self.spot, self.light * strength))
    }
}

/// Draws the glass of the bar, and makes it the surface of the region.
fn draw_bar(ui: &mut Ui, r: &Response, bar: Rect) -> Body {
    let id = r.id;
    let held = if r.held { 1.0 } else { 0.0 };
    let motion = ui.ctx.motion(Motion::new(0.30, 0.74));
    let give = follow(ui.ctx, id.with("give"), 0.0, held, motion, Spring::PRECISION).max(0.0);
    let grow = if ui.ctx.theme.reduce_motion { 0.0 } else { give };
    let grow = vec2(1.0 + 0.040 * grow, 1.0 + 0.030 * grow);
    let center = bar.center();
    let body = Rect::from_center_size(center, vec2(bar.width() * grow.x, bar.height() * grow.y));

    let motion = Motion::new(if r.held { 0.16 } else { 0.5 }, 1.0);
    let light = follow(ui.ctx, id.with("glow"), 0.0, held, motion, Spring::PRECISION);
    let spot_id = id.with("spot");
    let mut spot = ui.ctx.try_get(spot_id).unwrap_or(center);
    if let Some(p) = r.pointer.filter(|_| r.held) {
        spot = body.clamp(p);
        ui.ctx.set(spot_id, spot);
    }
    let body = Body { rect: body, stretch: grow.x, spot, light };

    // The darkness of the last frame is close enough for the light.
    let dark_id = id.with("darkness");
    let last: f32 = ui.ctx.try_get(dark_id).unwrap_or(ui.surface.darkness);
    let mut g = glass(body.rect, ui.ctx.theme.pill(body.rect.size()), ui.ctx.theme.regular);
    g.brightness = 0.03 * give;
    g.glow = body.glow(mix(0.5, 0.2, last));
    ui.surface = ui.glass(id, g, true);
    ui.ctx.set(dark_id, ui.surface.darkness);
    body
}
