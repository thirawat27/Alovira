//! Switches, check boxes, radio buttons, segments and tabs.

use alovira_core::access::{AccessNode, AccessRequest, Role};
use alovira_core::input::Key;
use alovira_core::{
    Color, Corners, Cursor, Glass, Icon, Id, Insets, Mask, Material, Motion, Order, Outline,
    Painter, Rect, Response, Sense, Spring, Surface, Ui, Vec2, Widget, rect, vec2,
};

use crate::press::press;
use crate::thumb::{Flex, Goal, Thumb, thumb_glass};
use crate::util::{Text, follow, glass, medium, mix, semibold};

/// Farthest movement of a press that still counts as a tap.
const TAP: f32 = 4.0;

/// How far the pointer moved sideways since the button went down.
fn pulled(ui: &Ui, r: &Response) -> f32 {
    r.pointer.map_or(0.0, |p| (p.x - ui.ctx.input.press_origin.x).abs())
}

/// Moves a selection with the arrow keys.
fn arrows(ui: &mut Ui, focused: bool, index: usize, count: usize) -> usize {
    let mut i = index;
    if focused {
        while ui.ctx.input.take_key(Key::Right) {
            i = (i + 1).min(count.saturating_sub(1));
        }
        while ui.ctx.input.take_key(Key::Left) {
            i = i.saturating_sub(1);
        }
    }
    i
}

/// Lets a screen reader choose one of several parts of a widget.
fn asked_for(ui: &mut Ui, id: Id, count: usize) -> Option<usize> {
    (0..count).find(|i| ui.ctx.take_access(id.with(*i), |q| *q == AccessRequest::Click).is_some())
}

/// A switch with a label.
#[must_use = "a switch only appears with `ui.add`"]
pub struct Toggle<'a> {
    label: Text<'a>,
    on: &'a mut bool,
    tint: Color,
    scale: f32,
    shows_label: bool,
}

impl<'a> Toggle<'a> {
    /// A switch with a label.
    pub fn new(label: impl Into<Text<'a>>, on: &'a mut bool) -> Self {
        Self { label: label.into(), on, tint: Color::GREEN, scale: 1.0, shows_label: true }
    }

    /// Color while it is on.
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = color;
        self
    }

    /// Enlarges the switch.
    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale.max(0.1);
        self
    }

    /// Does not draw the label. Screen readers still say it.
    pub fn hide_label(mut self) -> Self {
        self.shows_label = false;
        self
    }
}

impl Widget for Toggle<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        let k = self.scale;
        let id = ui.name(("switch", &*self.label));
        let label = (self.shows_label && !self.label.is_empty()).then(|| {
            let style = ui.ctx.theme.body();
            ui.layout_text(&self.label, &style, None)
        });
        let (width, height) = (60.0 * k, 27.0 * k);
        let needed = width + label.as_ref().map_or(0.0, |l| l.size.x + 12.0);
        let wide = if label.is_some() && !ui.is_horizontal() {
            ui.available_width().max(needed)
        } else {
            needed
        };
        let mut r = ui.allocate_response(id, vec2(wide, height + 4.0), Sense::Drag);
        ui.focusable(&r);
        if r.hovered {
            ui.ctx.set_cursor(Cursor::Hand);
        }
        let y = r.rect.center().y;
        let track = rect(r.rect.max.x - width, y - height * 0.5, width, height);
        let track = track.snap(ui.ctx.pixels_per_point());

        let (off, on) = (20.0 * k, width - 20.0 * k);
        let home = |v: bool| if v { on } else { off };
        let before = *self.on;
        let mut t = Thumb::load(ui.ctx, id, home(before));
        let left = track.min.x;
        let pull = pulled(ui, &r);
        let dragged = t.drag(&r, left, (off, on), 5.0 * k).filter(|_| pull > 3.0);
        if r.released {
            // A press that was dragged off the switch sideways still ends the drag.
            *self.on = if pull > TAP { t.position() > (off + on) * 0.5 } else { !before };
        }
        // Not from the pointer, which was handled above.
        let asked = r.clicked && !r.released;
        let key =
            r.focused && (ui.ctx.input.take_key(Key::Space) || ui.ctx.input.take_key(Key::Enter));
        *self.on ^= asked || key;
        r.changed = *self.on != before;
        if r.changed && t.lift() < 0.3 {
            t.hop();
        }
        let follow =
            if dragged.is_some() { Motion::new(0.14, 0.9) } else { Motion::new(0.32, 0.80) };
        let rest = vec2(36.0, 23.0) * k;
        let goal = Goal {
            target: dragged.unwrap_or(home(*self.on)),
            follow,
            raised: r.held,
            rest,
            lifted: vec2(52.0, 35.0) * k,
            flex: Flex::thumb(rest.y).liquid(ui.ctx.theme.lens.liquidity),
        };
        t.step(&goal, ui.ctx.theme.reduce_motion, ui.ctx.dt());

        let part = ((t.position() - off) / (on - off)).clamp(0.0, 1.0);
        let thumb = t.rect(left, y, ui.ctx.pixels_per_point());
        let s = ui.surface;
        let mut painter = ui.painter();
        if let Some(l) = &label {
            painter.text(vec2(r.rect.min.x, y - l.size.y * 0.5), l, s.text());
        }
        painter.fill(track, Corners::Capsule, s.strong_fill());
        painter.fill(track, Corners::Capsule, self.tint.fade(part));
        let g = thumb_glass(ui, &t, thumb, k, s.thumb());
        ui.painter().glass(g);
        ui.focus_ring(id, track, Corners::Capsule);
        t.save(ui.ctx, id);
        let on = *self.on;
        ui.describe(|| AccessNode::new(id, Role::Switch, r.rect, self.label).toggled(on));
        r
    }
}

/// Row of a check box or radio button. Draws the well and the label, and returns the place of
/// the well and how far its mark is visible.
fn marked(ui: &mut Ui, role: Role, label: &str, on: bool) -> (Response, Rect, f32) {
    const SIDE: f32 = 22.0;
    let radio = role == Role::Radio;
    let id = ui.name((if radio { "radio" } else { "check" }, label));
    let style = ui.ctx.theme.body();
    let layout = ui.layout_text(label, &style, None);
    let r = ui.allocate_response(id, vec2(SIDE + 9.0 + layout.size.x, 28.0), Sense::Click);
    ui.focusable(&r);
    if r.hovered {
        ui.ctx.set_cursor(Cursor::Hand);
    }
    let on = if radio { on || r.clicked } else { on ^ r.clicked };
    let p = press(ui, &r, 0.8);
    let motion = if radio { Motion::new(0.34, 0.55) } else { Motion::new(0.32, 0.62) };
    let t = ui.ctx.animate(id.with("mark"), if on { 1.0 } else { 0.0 }, motion);

    let y = r.rect.center().y;
    let center = vec2(r.rect.min.x + SIDE * 0.5, y);
    let well = Rect::from_center_size(center, Vec2::splat(SIDE * (1.0 + 0.12 * p.amount)));
    let corners = if radio { Corners::Capsule } else { Corners::Smooth(7.0) };
    let (accent, seen) = (ui.ctx.theme.accent, t.clamp(0.0, 1.0));
    if ui.surface.glass {
        let fill = ui.surface.strong_fill().lerp(accent, seen);
        ui.painter().fill(well, corners, fill);
    } else {
        let m = ui.ctx.theme.regular;
        let m = Material {
            refraction: 8.0,
            depth: 7.0,
            shadow: 0.8 * m.shadow,
            shadow_radius: 6.0,
            shadow_offset: 2.0,
            dark_edge: 0.24,
            tint: accent.alpha(0.92 * seen),
            ..m
        };
        let mut g = glass(well, corners, m);
        g.brightness = 0.02 * p.amount.max(0.0);
        g.glow = p.glow;
        ui.glass(id, g, true);
    }
    let ink = ui.surface.text();
    let origin = vec2(r.rect.min.x + SIDE + 9.0, y - layout.size.y * 0.5);
    ui.painter().text(origin, &layout, ink);
    ui.focus_ring(id, well, corners);
    ui.describe(|| AccessNode::new(id, role, r.rect, label).toggled(on));
    (r, well, t)
}

/// Shows a box that is checked or not.
pub(crate) fn checkbox(ui: &mut Ui, label: &str, on: &mut bool) -> Response {
    let (mut r, well, t) = marked(ui, Role::CheckBox, label, *on);
    *on ^= r.clicked;
    r.changed = r.clicked;
    let q = (1.1 * t).clamp(0.0, 1.0);
    if q > 0.02 {
        let c = well.center();
        let [a, b, d] = [vec2(-5.0, 0.4), vec2(-1.5, 4.0), vec2(5.2, -4.0)].map(|p| c + p);
        let mut painter = ui.painter();
        painter.line(a, a.lerp(b, (q / 0.4).min(1.0)), 2.3, Color::WHITE);
        let second = ((q - 0.4) / 0.6).clamp(0.0, 1.0);
        if second > 0.0 {
            painter.line(b, b.lerp(d, second), 2.3, Color::WHITE);
        }
    }
    r
}

/// Shows one choice of a group.
pub(crate) fn radio(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let (r, well, t) = marked(ui, Role::Radio, label, selected);
    let dot = Rect::from_center_size(well.center(), Vec2::splat((8.5 * t).max(0.0)));
    ui.painter().fill(dot, Corners::Capsule, Color::WHITE.alpha(t.clamp(0.0, 1.0)));
    r
}

/// Picks one of a few options.
#[must_use = "it only appears with `ui.add`"]
pub struct Segmented<'a, S> {
    selected: &'a mut usize,
    labels: &'a [S],
    width: Option<f32>,
    scale: f32,
    thumb: Option<Color>,
    track: Option<Color>,
    fit: bool,
}

impl<'a, S: AsRef<str>> Segmented<'a, S> {
    /// Options in a row, of which the one at `selected` is chosen.
    pub fn new(selected: &'a mut usize, labels: &'a [S]) -> Self {
        Self { selected, labels, width: None, scale: 1.0, thumb: None, track: None, fit: false }
    }

    /// Width in points. Otherwise it is as wide as it needs to be.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Enlarges it.
    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale.max(0.1);
        self
    }

    /// Color of the thumb.
    pub fn thumb(mut self, color: Color) -> Self {
        self.thumb = Some(color);
        self
    }

    /// Color of the track.
    pub fn track(mut self, color: Color) -> Self {
        self.track = Some(color);
        self
    }

    /// Gives each option the width its label needs instead of equal widths.
    pub fn fit(mut self) -> Self {
        self.fit = true;
        self
    }
}

impl<S: AsRef<str>> Widget for Segmented<'_, S> {
    fn show(self, ui: &mut Ui) -> Response {
        let k = self.scale;
        let names: Vec<&str> = self.labels.iter().map(AsRef::as_ref).collect();
        let n = names.len().max(1);
        let id = ui.name(("segments", names.first().copied().unwrap_or_default(), n));
        let font = 12.8 * k;
        let mut lay =
            |style| -> Vec<_> { names.iter().map(|l| ui.layout_text(l, &style, None)).collect() };
        let (plain, bold) = (lay(medium(font)), lay(semibold(font)));

        let mut widths: Vec<f32> = bold.iter().map(|l| l.size.x + 36.0 * k).collect();
        widths.resize(n, 36.0 * k);
        if !self.fit {
            let widest = widths.iter().copied().fold(0.0, f32::max);
            widths.fill(widest);
        }
        let natural: f32 = widths.iter().sum();
        let width = self.width.unwrap_or(natural).min(ui.available_width().max(60.0));
        widths.iter_mut().for_each(|w| *w *= width / natural);
        let height = 34.0 * k;

        let mut r = ui.allocate_response(id, vec2(width, height), Sense::Drag);
        ui.focusable(&r);
        if r.hovered {
            ui.ctx.set_cursor(Cursor::Hand);
        }
        let left = r.rect.min.x;
        let mut edge = 0.0;
        let center_of = |w: &f32| {
            edge += w;
            edge - w * 0.5
        };
        let centers: Vec<f32> = widths.iter().map(center_of).collect();
        let nearest = |x: f32| {
            let d = |i: &usize| (centers[*i] - x).abs();
            (0..n).min_by(|a, b| d(a).total_cmp(&d(b))).unwrap_or(0)
        };

        let before = (*self.selected).min(n - 1);
        let mut now = before;
        let mut t = Thumb::load(ui.ctx, id, centers[before]);
        let dragged = t.drag(&r, left, (centers[0], centers[n - 1]), 8.0 * k);
        if r.released {
            now = if pulled(ui, &r) > TAP {
                nearest(t.position())
            } else {
                let x = r.pointer.map_or(centers[before], |p| p.x - left);
                let inside = |i: &usize| (x - centers[*i]).abs() <= widths[*i] * 0.5;
                (0..n).find(inside).unwrap_or(nearest(x))
            };
        }
        now = arrows(ui, r.focused, now, n);
        now = asked_for(ui, id, n).unwrap_or(now);
        *self.selected = now;
        r.changed = now != before;
        if r.changed && t.lift() < 0.3 {
            t.hop();
        }

        let target = dragged.unwrap_or(centers[now]);
        let wide = ui.ctx.animate(id.with("width"), widths[nearest(target)], Motion::SMOOTH);
        let ppp = ui.ctx.pixels_per_point();
        let inset = (0.5 * k * ppp).round().max(1.0) / ppp;
        let rest = vec2(wide, height - 2.0 * inset);
        let follow = if dragged.is_some() && !r.pressed {
            Motion::new(0.13, 0.9)
        } else {
            Motion::new(0.36, 0.80)
        };
        let goal = Goal {
            target,
            follow,
            raised: r.held,
            rest,
            lifted: vec2(wide * 1.07 + 4.0 * k, height * 1.34),
            flex: Flex::thumb(rest.y).liquid(ui.ctx.theme.lens.liquidity),
        };
        t.step(&goal, ui.ctx.theme.reduce_motion, ui.ctx.dt());
        let lift = t.lift().clamp(0.0, 1.0);
        let thumb = t.rect(left, r.rect.center().y, ppp);
        let shape = Outline::new(thumb, Corners::Capsule);

        let s = ui.surface;
        let track = self.track.unwrap_or(s.fill());
        let face = if s.darkness > 0.5 { Color::gray(0.42) } else { Color::WHITE };
        let face = self.thumb.unwrap_or(face);
        let cell = |i: usize| {
            let x = left + centers[i] - widths[i] * 0.5;
            rect(x, r.rect.min.y, widths[i], height)
        };
        ui.painter().fill(r.rect, Corners::Capsule, track);
        // All labels are drawn in both styles, so a thumb between two options shows a part of
        // each in the style of the chosen one.
        let mut around = ui.painter().outside(shape);
        for (i, l) in plain.iter().enumerate() {
            around.text_centered(cell(i), l, s.secondary().fade(0.78), 1.0);
        }
        // What is left of the face under the lens keeps the label readable.
        let cover = mix(1.0, mix(0.68, 0.92, ui.ctx.theme.extra_tint()), lift);
        ui.painter().fill_outline(shape, face.fade(cover));
        let mut within = ui.painter().inside(shape);
        let ink = Color::BLACK.lerp(Color::WHITE, s.darkness);
        for (i, l) in bold.iter().enumerate() {
            within.text_centered(cell(i), l, ink, 1.0 + 0.15 * lift);
        }
        let mut g = thumb_glass(ui, &t, thumb, k, Color::TRANSPARENT);
        let m = &mut g.material;
        m.tint = Color::TRANSPARENT;
        m.blur = 0.0;
        m.refraction *= 0.72;
        m.depth *= 0.55;
        m.dispersion *= 0.06;
        m.dark_edge *= 0.10;
        m.inner_glow *= 1.9;
        m.shadow *= 0.48;
        m.shadow_radius *= 1.0 + 0.7 * lift;
        m.shadow_offset *= 1.0 + 0.9 * lift;
        m.shadow_tint *= 0.3;
        m.saturation = 1.0;
        (m.light_range.0, m.dark_range.0) = (0.0, 0.0);
        ui.painter().glass(g);
        ui.focus_ring(id, r.rect, Corners::Capsule);
        t.save(ui.ctx, id);
        for (i, name) in names.iter().enumerate() {
            let place = cell(i);
            let node = || AccessNode::new(id.with(i), Role::Tab, place, *name);
            ui.describe(|| node().selected(i == now));
        }
        r
    }
}

/// A floating bar of tabs. The selection lifts into a drop of clear glass while it is held or
/// on its way.
#[must_use = "it only appears with `show`"]
pub struct TabBar<'a, S> {
    selected: &'a mut usize,
    tabs: &'a [(Icon, S)],
    center: Option<Vec2>,
    id: Id,
}

impl<'a, S: AsRef<str>> TabBar<'a, S> {
    const PITCH: f32 = 77.0;
    const PILL: Vec2 = vec2(86.0, 54.0);
    const BLOB: Vec2 = vec2(112.0, 77.0);
    const PADDING: f32 = 4.0;

    /// A bar with these tabs, of which the one at `selected` is open.
    pub fn new(selected: &'a mut usize, tabs: &'a [(Icon, S)]) -> Self {
        Self { selected, tabs, center: None, id: Id::new("tab bar") }
    }

    /// Where the middle of the bar is. Otherwise it floats at the bottom of the region.
    pub fn center(mut self, center: Vec2) -> Self {
        self.center = Some(center);
        self
    }

    /// Tells several bars in one window apart.
    pub fn id(mut self, id: impl std::hash::Hash) -> Self {
        self.id = Id::new("tab bar").with(id);
        self
    }

    /// Shows the bar above the content. The response tells whether another tab was chosen.
    pub fn show(self, ui: &mut Ui) -> Response {
        let n = self.tabs.len().max(1);
        let size = vec2(
            Self::PITCH * (n - 1) as f32 + Self::PILL.x + 2.0 * Self::PADDING,
            Self::PILL.y + 2.0 * Self::PADDING,
        );
        let area = ui.area();
        let below = vec2(area.center().x, area.max.y - 30.0 - size.y * 0.5);
        let center = self.center.unwrap_or(below);
        let bar = Rect::from_center_size(center, size).snap(ui.ctx.pixels_per_point());
        let surface = Surface::glass(if ui.ctx.theme.dark { 1.0 } else { 0.0 });
        ui.layer(Order::Bar, self.id, bar, surface, |ui| self.draw(ui, bar, n)).inner
    }

    fn draw(self, ui: &mut Ui, bar: Rect, n: usize) -> Response {
        let id = self.id;
        let mut r = ui.interact(id, bar, Sense::Drag);
        ui.focusable(&r);
        if r.hovered {
            ui.ctx.set_cursor(Cursor::Hand);
        }
        let first = Self::PADDING + Self::PILL.x * 0.5;
        let home = |i: usize| first + Self::PITCH * i as f32;
        let nearest =
            |x: f32| ((x - first) / Self::PITCH).round().clamp(0.0, (n - 1) as f32) as usize;

        let before = (*self.selected).min(n - 1);
        let mut now = before;
        let mut t = Thumb::load(ui.ctx, id, home(before));
        let dragged = t.drag(&r, bar.min.x, (home(0), home(n - 1)), 10.0);
        if r.released {
            let tapped = r.pointer.filter(|_| pulled(ui, &r) <= TAP);
            now = nearest(tapped.map_or(t.position(), |p| p.x - bar.min.x));
        }
        now = arrows(ui, r.focused, now, n);
        now = asked_for(ui, id, n).unwrap_or(now);
        *self.selected = now;
        r.changed = now != before;
        if r.changed && t.lift() < 0.3 {
            t.hop();
        }
        let motion = if dragged.is_some() && !r.pressed {
            Motion::new(0.12, 0.94)
        } else {
            Motion::new(0.30, 0.90)
        };
        let goal = Goal {
            target: dragged.unwrap_or(home(now)),
            follow: motion,
            raised: r.held,
            rest: Self::PILL,
            lifted: Self::BLOB,
            flex: Flex::BLOB.liquid(ui.ctx.theme.blob.liquidity),
        };
        let calm = ui.ctx.theme.reduce_motion;
        t.step(&goal, calm, ui.ctx.dt());
        let lift = t.lift().clamp(0.0, 1.0);

        // The whole bar gives a little under the finger.
        let held = if r.held { 1.0 } else { 0.0 };
        let motion = ui.ctx.motion(Motion::new(0.30, 0.74));
        let give = follow(ui.ctx, id.with("give"), 0.0, held, motion, Spring::PRECISION).max(0.0);
        let grow = if calm { 0.0 } else { give };
        let grow = vec2(1.0 + 0.040 * grow, 1.0 + 0.030 * grow);
        let center = bar.center();
        let body =
            Rect::from_center_size(center, vec2(bar.width() * grow.x, bar.height() * grow.y));
        let x_of = |x: f32| center.x + (bar.min.x + x - center.x) * grow.x;

        let motion = Motion::new(if r.held { 0.16 } else { 0.5 }, 1.0);
        let light = follow(ui.ctx, id.with("glow"), 0.0, held, motion, Spring::PRECISION);
        let spot_id = id.with("spot");
        let mut spot = ui.ctx.try_get(spot_id).unwrap_or(center);
        if let Some(p) = r.pointer.filter(|_| r.held) {
            spot = body.clamp(p);
            ui.ctx.set(spot_id, spot);
        }
        let glow = |strength: f32| (light > 0.003).then_some((spot, light * strength));

        // The darkness of the last frame is close enough for the light.
        let dark_id = id.with("darkness");
        let last: f32 = ui.ctx.try_get(dark_id).unwrap_or(ui.surface.darkness);
        let mut g = glass(body, Corners::Capsule, ui.ctx.theme.regular);
        g.brightness = 0.03 * give;
        g.glow = glow(mix(0.5, 0.2, last));
        ui.surface = ui.glass(id, g, true);
        let (dark, ink) = (ui.surface.darkness, ui.surface.text());
        ui.ctx.set(dark_id, dark);

        let ppp = ui.ctx.pixels_per_point();
        let at = Rect::from_center_size(vec2(x_of(t.position()), center.y), t.size);
        let at = if t.resting { at.snap(ppp) } else { at };
        let blob = Outline::stretched_capsule(at, t.base, mix(2.18, 2.3, lift));
        let theme = &ui.ctx.theme;
        let veil =
            if theme.reduce_transparency { 1.0 } else { 0.75 * theme.glass_tint.clamp(0.0, 1.0) };
        let accent = theme.accent.lerp(Color::WHITE, if dark > 0.5 { 0.15 } else { 0.0 });
        let lens = Material {
            refraction: theme.blob.refraction * (1.0 - 0.55 * veil),
            pinch: theme.blob.pinch * (1.0 - 0.6 * veil),
            dispersion: theme.blob.dispersion * (1.0 - 0.7 * veil),
            inner_glow: theme.blob.inner_glow + 0.10 * veil,
            ..theme.blob
        };
        let warp = Material {
            refraction: theme.blob_labels.refraction * (1.0 - 0.55 * veil),
            dispersion: theme.blob_labels.dispersion * (1.0 - 0.7 * veil),
            ..theme.blob_labels
        };

        let shade = Color::BLACK.alpha(mix(0.09, 0.50, dark) * (1.0 - 1.5 * lift).max(0.0));
        let milk = Color::WHITE.lerp(Color::gray(0.30), dark).alpha(0.85 * veil * lift);
        let mut painter = ui.painter();
        painter.fill_outline(blob, shade);
        painter.fill_outline(blob, milk);

        let style = semibold(10.5);
        let labels: Vec<_> =
            self.tabs.iter().map(|(_, l)| ui.layout_text(l.as_ref(), &style, None)).collect();
        let items = |mut painter: Painter, color: Color, k: f32| {
            for (i, ((icon, _), label)) in self.tabs.iter().zip(&labels).enumerate() {
                let c = vec2(x_of(home(i)), center.y);
                painter.icon(c - vec2(0.0, 7.5 * k), 23.0 * k, *icon, color);
                let row = Rect::from_center_size(c + vec2(0.0, 14.5 * k), Vec2::ZERO);
                painter.text_centered(row, label, color, k);
            }
        };
        items(ui.painter().outside(blob), ink, 1.0);
        let piece = |material: Material| {
            let mut g = Glass::new(blob, material);
            (g.darkness, g.presence, g.highlight_angle) = (dark, lift, t.angle);
            g
        };
        let mut lens = piece(lens);
        lens.glow = glow(mix(0.45, 0.12, dark));
        ui.painter().glass(lens);
        items(ui.painter().inside(blob), accent, 1.0 + 0.18 * lift);
        // Labels bend over the bar only. Where the drop stands proud, the lens is alone.
        let over = Mask {
            outline: Outline::new(body.shrink(3.5), Corners::Capsule),
            feather: Insets::all(6.0),
            outside: false,
        };
        ui.painter().masked(over).glass(piece(warp));
        ui.focus_ring(id, body, Corners::Capsule);
        t.save(ui.ctx, id);
        for (i, (_, label)) in self.tabs.iter().enumerate() {
            let cell = Rect::from_center_size(vec2(bar.min.x + home(i), center.y), Self::PILL);
            let node = || AccessNode::new(id.with(i), Role::Tab, cell, label.as_ref());
            ui.describe(|| node().selected(i == now));
        }
        r
    }
}
