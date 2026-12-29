//! Switches, check boxes, radio buttons and segments.

use std::sync::Arc;

use alovira_core::access::{AccessNode, AccessRequest, Role};
use alovira_core::input::Key;
use alovira_core::{
    Color, Corners, Material, Motion, Outline, Rect, Response, Sense, TextLayout, Ui, Vec2, Widget,
    rect, vec2,
};

use crate::press::{press, pressed_light};
use crate::thumb::{Flex, Goal, Thumb, thumb_glass};
use crate::util::{
    Text, asked, glass, medium, mix, offer_hand, one_line, semibold, with, wrap_width,
};

/// How much larger a widget is drawn. Without a limit nothing in it would have a place any more.
fn usable_scale(scale: f32) -> f32 {
    // What is no number stays none in `clamp`.
    if scale.is_nan() { 0.1 } else { scale.clamp(0.1, 100.0) }
}

/// Farthest movement of a press that still counts as a tap.
const TAP: f32 = 4.0;

/// How far the pointer moved sideways since the button went down.
fn pulled(ui: &Ui, r: &Response) -> f32 {
    r.pointer.map_or(0.0, |p| (p.x - ui.ctx.input.press_origin.x).abs())
}

/// Decides which of `count` options in a row is selected, where `before` was until now. A thumb that
/// is dragged and let go settles at the option that is `nearest` to it, and a tap chooses the one
/// that it is `on`. Both are told how far from the left that is. The arrow keys move the selection,
/// Command with Left or Right goes to the first or last option, and a screen reader can ask for one.
pub(crate) fn choose(
    ui: &mut Ui,
    r: &mut Response,
    (before, count): (usize, usize),
    thumb: &mut Thumb,
    nearest: impl Fn(f32) -> usize,
    on: impl Fn(f32) -> usize,
) -> usize {
    let mut now = before;
    if r.released && !ui.ctx.input.canceled {
        if pulled(ui, r) > TAP {
            now = nearest(thumb.position());
        } else if let Some(p) = r.pointer.filter(|_| r.clicked) {
            now = on(p.x - r.rect.min.x);
        }
    }
    if r.focused {
        // Command with Left or Right goes to the first or last option.
        let command = ui.ctx.input.modifiers.command;
        while ui.ctx.input.take_key(Key::Right) {
            now = if command {
                count.saturating_sub(1)
            } else {
                (now + 1).min(count.saturating_sub(1))
            };
        }
        while ui.ctx.input.take_key(Key::Left) {
            now = if command { 0 } else { now.saturating_sub(1) };
        }
    }
    let wanted = |i: &usize| asked(ui, r.id.with(*i), |q| *q == AccessRequest::Click).is_some();
    now = (0..count).find(wanted).unwrap_or(now);
    r.changed = now != before;
    if r.changed {
        thumb.hop();
    }
    now
}

/// A switch with a label.
#[must_use = "a switch only appears with `ui.add`"]
pub struct Toggle<'a> {
    label: Text<'a>,
    on: &'a mut bool,
    tint: Option<Color>,
    scale: f32,
    shows_label: bool,
}

impl<'a> Toggle<'a> {
    /// A switch with a label.
    pub fn new(label: impl Into<Text<'a>>, on: &'a mut bool) -> Self {
        Self { label: label.into(), on, tint: None, scale: 1.0, shows_label: true }
    }

    /// Color while it is on, instead of [`Theme::success`](alovira_core::Theme::success).
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }

    /// Enlarges the switch.
    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = usable_scale(scale);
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
        const GAP: f32 = 12.0;
        let k = self.scale;
        let id = ui.name(("switch", &*self.label));
        let (width, height) = (60.0 * k, 27.0 * k);
        let label = (self.shows_label && !self.label.is_empty()).then(|| {
            let (style, wrap) = (ui.ctx.theme.body(), wrap_width(ui, width + GAP));
            ui.layout_text(&self.label, &style, wrap)
        });
        let needed = width + label.as_ref().map_or(0.0, |l| l.size.x + GAP);
        let tall = label.as_ref().map_or(0.0, |l| l.size.y).max(height + 4.0);
        let wide = if label.is_some() && !ui.is_horizontal() {
            ui.available_width().max(needed)
        } else {
            needed
        };
        let mut r = ui.allocate_response(id, vec2(wide, tall), Sense::Drag);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let y = r.rect.center().y;
        let track = rect(r.rect.max.x - width, y - height * 0.5, width, height);
        let track = track.snap(ui.ctx.pixels_per_point());

        let ends = (20.0 * k, width - 20.0 * k);
        let home = |v: bool| if v { ends.1 } else { ends.0 };
        let before = *self.on;
        let mut t = Thumb::load(ui.ctx, id, home(before));
        let left = track.min.x;
        let pull = pulled(ui, &r);
        let dragged = t.drag(&r, left, ends, 5.0 * k).filter(|_| pull > 3.0);
        // A press that was dragged off the switch sideways still ends the drag.
        let now = if r.released && pull > TAP && !ui.ctx.input.canceled {
            t.position() > (ends.0 + ends.1) * 0.5
        } else {
            before ^ r.clicked
        };
        let key =
            r.focused && (ui.ctx.input.take_key(Key::Space) || ui.ctx.input.take_key(Key::Enter));
        *self.on = now ^ key;
        r.changed = *self.on != before;
        if r.changed {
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
        t.step(&goal, &ui.ctx.theme, ui.ctx.dt());

        let part = ((t.position() - ends.0) / (ends.1 - ends.0)).clamp(0.0, 1.0);
        let thumb = t.rect(left, y, ui.ctx.pixels_per_point());
        let (s, tint) = (ui.surface, self.tint.unwrap_or(ui.ctx.theme.success));
        let mut painter = ui.painter();
        if let Some(l) = &label {
            painter.text(vec2(r.rect.min.x, y - l.size.y * 0.5), l, s.text());
        }
        painter.fill(track, Corners::Capsule, s.strong_fill());
        painter.fill(track, Corners::Capsule, tint.fade(part));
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
    const GAP: f32 = 9.0;
    const LINE: f32 = 28.0;
    let radio = role == Role::Radio;
    let id = ui.name((if radio { "radio" } else { "check" }, label));
    let (style, wrap) = (ui.ctx.theme.body(), wrap_width(ui, SIDE + GAP));
    let layout = ui.layout_text(label, &style, wrap);
    let line = layout.lines.first().map_or(0.0, |l| l.rect.height());
    let size = vec2(SIDE + GAP + layout.size.x, LINE + layout.size.y - line);
    let r = ui.allocate_response(id, size, Sense::Click);
    ui.focusable(&r);
    offer_hand(ui, &r);
    let on = if radio { on || r.clicked } else { on ^ r.clicked };
    let p = press(ui, &r, 0.8);
    let motion = if radio { Motion::new(0.34, 0.55) } else { Motion::new(0.32, 0.62) };
    let t = ui.ctx.animate(id.with("mark"), if on { 1.0 } else { 0.0 }, motion);

    // The mark stands beside the first line.
    let y = r.rect.min.y + LINE * 0.5;
    let center = vec2(r.rect.min.x + SIDE * 0.5, y);
    let well = Rect::from_center_size(center, Vec2::splat(SIDE * (1.0 + 0.12 * p.amount)));
    let corners = if radio {
        Corners::Capsule
    } else {
        ui.ctx.theme.corners(Corners::Smooth(7.0), well.size())
    };
    let (accent, seen) = (ui.ctx.theme.accent, t.clamp(0.0, 1.0));
    if ui.surface.glass {
        let fill = ui.surface.strong_fill().lerp(accent, seen);
        ui.painter().fill(well, corners, fill);
    } else {
        let m = ui.ctx.theme.regular;
        let m = with(m, |new| {
            new.refraction = 8.0;
            new.depth = 7.0;
            new.shadow = 0.8 * m.shadow;
            new.shadow_radius = 6.0;
            new.shadow_offset = 2.0;
            new.dark_edge = 0.24;
            new.tint = accent.alpha(0.92 * seen);
        });
        let mut g = glass(well, corners, m);
        g.brightness = pressed_light(p.amount);
        g.glow = p.glow;
        ui.glass(id, g, true);
    }
    let ink = ui.surface.text();
    let origin = vec2(r.rect.min.x + SIDE + GAP, y - line * 0.5);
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
        let ink = ui.ctx.theme.accent.contrasting();
        let mut painter = ui.painter();
        painter.line(a, a.lerp(b, (q / 0.4).min(1.0)), 2.3, ink);
        let second = ((q - 0.4) / 0.6).clamp(0.0, 1.0);
        if second > 0.0 {
            painter.line(b, b.lerp(d, second), 2.3, ink);
        }
    }
    r
}

/// Shows one choice of a group.
pub(crate) fn radio(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let (r, well, t) = marked(ui, Role::Radio, label, selected);
    let dot = Rect::from_center_size(well.center(), Vec2::splat((8.5 * t).max(0.0)));
    let ink = ui.ctx.theme.accent.contrasting();
    ui.painter().fill(dot, Corners::Capsule, ink.alpha(t.clamp(0.0, 1.0)));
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
        self.scale = usable_scale(scale);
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

/// Places of options side by side, measured from the left end.
struct Cells {
    centers: Vec<f32>,
    widths: Vec<f32>,
}

impl Cells {
    fn new(widths: Vec<f32>) -> Self {
        let mut edge = 0.0;
        let center_of = |w: &f32| {
            edge += w;
            edge - w * 0.5
        };
        Self { centers: widths.iter().map(center_of).collect(), widths }
    }

    /// First and last center.
    fn ends(&self) -> (f32, f32) {
        (self.centers[0], self.centers[self.centers.len() - 1])
    }

    /// The option whose center is closest.
    fn nearest(&self, x: f32) -> usize {
        let d = |i: &usize| (self.centers[*i] - x).abs();
        (0..self.centers.len()).min_by(|a, b| d(a).total_cmp(&d(b))).unwrap_or(0)
    }

    /// The option that lies there.
    fn at(&self, x: f32) -> usize {
        let inside = |i: &usize| (x - self.centers[*i]).abs() <= self.widths[*i] * 0.5;
        (0..self.centers.len()).find(inside).unwrap_or(self.nearest(x))
    }

    fn rect(&self, bar: Rect, i: usize) -> Rect {
        let x = bar.min.x + self.centers[i] - self.widths[i] * 0.5;
        rect(x, bar.min.y, self.widths[i], bar.height())
    }
}

impl<S: AsRef<str>> Segmented<'_, S> {
    /// Width of everything, made to fit into `room`, and of each option. `labels` are the widths of
    /// their names.
    fn widths(&self, labels: &[f32], n: usize, room: f32) -> (f32, Vec<f32>) {
        const PADDING: f32 = 36.0;
        let padding = PADDING * self.scale;
        let mut widths: Vec<f32> = labels.iter().map(|w| w + padding).collect();
        widths.resize(n, padding);
        if !self.fit {
            let widest = widths.iter().copied().fold(0.0, f32::max);
            widths.fill(widest);
        }
        let natural: f32 = widths.iter().sum();
        let width = self.width.unwrap_or(natural).min(room.max(60.0));
        widths.iter_mut().for_each(|w| *w *= width / natural);
        (width, widths)
    }

    /// Draws the track, the face of the thumb and the labels. All labels are drawn in both styles,
    /// so a thumb between two options shows a part of each in the style of the chosen one.
    fn draw_labels(
        &self,
        ui: &mut Ui,
        bar: Rect,
        cells: &Cells,
        [plain, bold]: [&[Arc<TextLayout>]; 2],
        (thumb, lift): (Rect, f32),
    ) {
        let shape = Outline::new(thumb, ui.ctx.theme.corners(Corners::Capsule, thumb.size()));
        let corners = ui.ctx.theme.corners(Corners::Capsule, bar.size());
        let s = ui.surface;
        let track = self.track.unwrap_or(s.fill());
        let face = if s.darkness > 0.5 { Color::gray(0.42) } else { Color::WHITE };
        let face = self.thumb.unwrap_or(face);
        ui.painter().fill(bar, corners, track);
        let mut around = ui.painter().outside(shape);
        for (i, l) in plain.iter().enumerate() {
            around.text_centered(cells.rect(bar, i), l, s.secondary().fade(0.78), 1.0);
        }
        // What is left of the face under the lens keeps the label readable.
        let cover = mix(1.0, mix(0.68, 0.92, ui.ctx.theme.extra_tint()), lift);
        ui.painter().fill_outline(shape, face.fade(cover));
        let mut within = ui.painter().inside(shape);
        let ink = Color::BLACK.lerp(Color::WHITE, s.darkness);
        for (i, l) in bold.iter().enumerate() {
            within.text_centered(cells.rect(bar, i), l, ink, 1.0 + 0.15 * lift);
        }
    }
}

/// Makes the lens of a thumb calm enough to read what lies below it.
fn calmed(mut m: Material, lift: f32) -> Material {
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
    m
}

impl<S: AsRef<str>> Widget for Segmented<'_, S> {
    fn show(self, ui: &mut Ui) -> Response {
        let k = self.scale;
        let names: Vec<&str> = self.labels.iter().map(AsRef::as_ref).collect();
        let n = names.len().max(1);
        let id = ui.name(("segments", names.first().copied().unwrap_or_default(), n));
        let font = 12.8 * k;
        let natural: Vec<_> =
            names.iter().map(|l| ui.layout_text(l, &semibold(font), None).size.x).collect();
        let (width, widths) = self.widths(&natural, n, ui.available_width());
        // Where there is little room, the names of the options end in dots.
        let mut fit = |style| -> Vec<_> {
            let room = |w: &f32| w - 8.0 * k;
            names.iter().zip(&widths).map(|(l, w)| one_line(ui, l, &style, room(w))).collect()
        };
        let (plain, bold) = (fit(medium(font)), fit(semibold(font)));
        let size = vec2(width, 34.0 * k);
        let cells = Cells::new(widths);

        let mut r = ui.allocate_response(id, size, Sense::Drag);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let left = r.rect.min.x;
        let before = (*self.selected).min(n - 1);
        let mut t = Thumb::load(ui.ctx, id, cells.centers[before]);
        let dragged = t.drag(&r, left, cells.ends(), 8.0 * k);
        let (nearest, on) = (|x| cells.nearest(x), |x| cells.at(x));
        let now = choose(ui, &mut r, (before, n), &mut t, nearest, on);
        // Names that are still loading must not cost the choice.
        if !names.is_empty() {
            *self.selected = now;
        }

        let target = dragged.unwrap_or(cells.centers[now]);
        let wide = cells.widths[cells.nearest(target)];
        let wide = ui.ctx.animate(id.with("width"), wide, Motion::SMOOTH);
        let ppp = ui.ctx.pixels_per_point();
        let inset = (0.5 * k * ppp).round().max(1.0) / ppp;
        let rest = vec2(wide, size.y - 2.0 * inset);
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
            lifted: vec2(wide * 1.07 + 4.0 * k, size.y * 1.34),
            flex: Flex::thumb(rest.y).liquid(ui.ctx.theme.lens.liquidity),
        };
        t.step(&goal, &ui.ctx.theme, ui.ctx.dt());
        let lift = t.lift().clamp(0.0, 1.0);
        let thumb = t.rect(left, r.rect.center().y, ppp);

        self.draw_labels(ui, r.rect, &cells, [&plain, &bold], (thumb, lift));
        let mut g = thumb_glass(ui, &t, thumb, k, Color::TRANSPARENT);
        if ui.ctx.theme.roundness < 1.0 {
            g.shapes[0].0 =
                Outline::new(thumb, ui.ctx.theme.corners(Corners::Capsule, thumb.size()));
        }
        g.material = calmed(g.material, lift);
        ui.painter().glass(g);
        let corners = ui.ctx.theme.corners(Corners::Capsule, r.rect.size());
        ui.focus_ring(id, r.rect, corners);
        t.save(ui.ctx, id);
        for (i, name) in names.iter().enumerate() {
            let place = cells.rect(r.rect, i);
            let node = || AccessNode::new(id.with(i), Role::Tab, place, *name);
            ui.describe(|| node().selected(i == now));
        }
        r
    }
}
