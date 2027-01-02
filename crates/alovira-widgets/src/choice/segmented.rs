//! A choice of a few options beside each other.

use std::sync::Arc;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    Color, Corners, Glass, Material, Motion, Outline, Rect, Response, Sense, TextLayout, Ui,
    Widget, rect, vec2,
};

use super::choose;
use crate::thumb::{Flex, Goal, Thumb, thumb_glass};
use crate::util::{is_unseen, medium, mix, offer_hand, one_line, semibold, with};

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
        let flat = ui.ctx.theme.is_flat();
        let face = if s.darkness > 0.5 { Color::gray(0.42) } else { Color::WHITE };
        let face = self.thumb.unwrap_or(face);
        ui.painter().fill(bar, corners, track);
        let mut around = ui.painter().outside(shape);
        for (i, l) in plain.iter().enumerate() {
            around.text_centered(cells.rect(bar, i), l, s.secondary(), 1.0);
        }
        // What is left of the face under the lens keeps the label readable.
        let cover = mix(1.0, mix(0.68, 0.92, ui.ctx.theme.extra_tint()), lift);
        if flat {
            let own = self.thumb.unwrap_or(Color::TRANSPARENT);
            let mut g = Glass::new(shape, with(ui.ctx.theme.regular, |m| m.tint = own));
            g.darkness = s.darkness;
            ui.painter().glass(g);
        } else {
            ui.painter().fill_outline(shape, face.fade(cover));
        }
        let mut within = ui.painter().inside(shape);
        let ink = if flat { s.text() } else { Color::BLACK.lerp(Color::WHITE, s.darkness) };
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

/// Height of the whole control.
const HEIGHT: f32 = 34.0;

impl<S: AsRef<str>> Segmented<'_, S> {
    /// Moves the thumb to the option that is chosen `now`, or along with the pointer.
    fn step_thumb(
        &self,
        ui: &mut Ui,
        t: &mut Thumb,
        r: &Response,
        dragged: Option<f32>,
        (cells, now): (&Cells, usize),
    ) {
        let (k, height) = (self.scale, ui.ctx.theme.dense(HEIGHT) * self.scale);
        let target = dragged.unwrap_or(cells.centers[now]);
        let wide = cells.widths[cells.nearest(target)];
        let wide = ui.ctx.animate(r.id.with("width"), wide, Motion::SMOOTH);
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
        t.step(&goal, &ui.ctx.theme, ui.ctx.dt());
    }
}

impl<S: AsRef<str>> Segmented<'_, S> {
    fn draw_thumb(&self, ui: &mut Ui, t: &Thumb, thumb: Rect, lift: f32) {
        if ui.ctx.theme.is_flat() {
            return; // It lies below the labels.
        }
        let mut g = thumb_glass(ui, t, thumb, self.scale, Color::TRANSPARENT);
        if ui.ctx.theme.roundness < 1.0 {
            g.shapes[0].0 =
                Outline::new(thumb, ui.ctx.theme.corners(Corners::Capsule, thumb.size()));
        }
        g.material = calmed(g.material, lift);
        ui.painter().glass(g);
    }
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
        let size = vec2(width, ui.ctx.theme.dense(HEIGHT) * k);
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
        for (i, name) in names.iter().enumerate() {
            let place = cells.rect(r.rect, i);
            let node = || AccessNode::new(id.with(i), Role::Tab, place, *name);
            ui.describe(|| node().selected(i == now).place(i + 1, names.len()));
        }
        if is_unseen(ui, &r) {
            Thumb::forget(ui.ctx, id);
            return r;
        }

        // Where there is little room, the names of the options end in dots.
        let mut fit = |style| -> Vec<_> {
            let room = |w: &f32| w - 8.0 * k;
            let widths = &cells.widths;
            names.iter().zip(widths).map(|(l, w)| one_line(ui, l, &style, room(w))).collect()
        };
        let (plain, bold) = (fit(medium(font)), fit(semibold(font)));
        self.step_thumb(ui, &mut t, &r, dragged, (&cells, now));
        let lift = t.lift().clamp(0.0, 1.0);
        let thumb = t.rect(left, r.rect.center().y, ui.ctx.pixels_per_point());

        self.draw_labels(ui, r.rect, &cells, [&plain, &bold], (thumb, lift));
        self.draw_thumb(ui, &t, thumb, lift);
        let corners = ui.ctx.theme.corners(Corners::Capsule, r.rect.size());
        ui.focus_ring(id, r.rect, corners);
        t.save(ui.ctx, id);
        r
    }
}
