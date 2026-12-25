//! Picking a color.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    Align, Color, Corners, Id, Insets, Motion, Outline, Paint, Rect, Response, Sense, Ui, Vec2,
    Widget, rect, vec2,
};

use crate::field::TextField;
use crate::numbers::Asked;
use crate::popup::popup;
use crate::press::{press, pressed_light};
use crate::util::{Text, glass, line_steps, offer_hand, with};

/// Height of the pad, and of the bars below it.
const PAD: f32 = 140.0;
const BAR: f32 = 22.0;
/// Space at the ends of a bar, so that the knob stays on it.
const END: f32 = 8.0;
/// A color of the palette, and the space after it.
const DISC: (f32, f32) = (24.0, 8.0);

/// Picks a color. It shows the color, and opens the rest when it is clicked.
///
/// ```
/// use alovira_core::{Color, Ui};
/// use alovira_widgets::ColorPicker;
///
/// fn ink(ui: &mut Ui, color: &mut Color) {
///     let palette = [Color::BLACK, Color::BLUE, Color::GREEN, Color::ORANGE];
///     ui.add(ColorPicker::new("Ink", color).alpha().hex_field().palette(&palette));
/// }
/// ```
#[derive(Debug)]
#[must_use = "a color picker only appears with `ui.add`"]
pub struct ColorPicker<'a> {
    name: Text<'a>,
    color: &'a mut Color,
    palette: &'a [Color],
    alpha: bool,
    hex_field: bool,
    inline: bool,
    width: f32,
}

impl<'a> ColorPicker<'a> {
    /// A picker for a color. The name is not drawn, but screen readers say it.
    pub fn new(name: impl Into<Text<'a>>, color: &'a mut Color) -> Self {
        Self {
            name: name.into(),
            color,
            palette: &[],
            alpha: false,
            hex_field: false,
            inline: false,
            width: 212.0,
        }
    }

    /// Lets the user change the opacity too.
    pub fn alpha(mut self) -> Self {
        self.alpha = true;
        self
    }

    /// Colors to choose from with one click.
    pub fn palette(mut self, colors: &'a [Color]) -> Self {
        self.palette = colors;
        self
    }

    /// Lets the user type a color such as `#1E90FF`.
    pub fn hex_field(mut self) -> Self {
        self.hex_field = true;
        self
    }

    /// Shows everything right on the page, instead of a bubble that opens.
    pub fn inline(mut self) -> Self {
        self.inline = true;
        self
    }

    /// Width of the pad in points.
    pub fn width(mut self, width: f32) -> Self {
        // What is no number stays none in `clamp`.
        self.width = if width.is_nan() { 120.0 } else { width.clamp(120.0, 600.0) };
        self
    }
}

impl Widget for ColorPicker<'_> {
    fn show(mut self, ui: &mut Ui) -> Response {
        let id = ui.name(("color", &*self.name));
        let before = *self.color;
        if self.inline {
            let placed = ui.column(self.width, |ui| self.parts(ui, id));
            ui.describe(|| AccessNode::new(id, Role::Group, placed.rect, &*self.name));
            return with(Response::idle(id, placed.rect), |r| r.changed = placed.inner != before);
        }
        let mut r = ui.allocate_response(id, vec2(46.0, 30.0), Sense::Click);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let popup_id = id.with("popup");
        if r.clicked {
            let open = ui.ctx.is_open(popup_id);
            ui.ctx.set_open(popup_id, !open);
        }
        let p = press(ui, &r, 1.0);
        let mut m = ui.ctx.theme.regular;
        let seen = if self.alpha { before.a } else { 1.0 };
        (m.tint, m.tint_follow) = (before.alpha(0.95 * seen), 0.4);
        let corners = ui.ctx.theme.corners(Corners::Capsule, p.rect.size());
        let mut g = glass(p.rect, corners, m);
        (g.brightness, g.glow) = (pressed_light(p.amount), p.glow);
        ui.glass(id, g, true);
        ui.focus_ring(id, p.rect, corners);

        let shown = hex(before, self.alpha);
        ui.describe(|| AccessNode::new(id, Role::ColorWell, r.rect, &*self.name).value(shown));
        let new = popup(ui, popup_id, p.rect, self.width + 32.0, |ui| {
            ui.space(6.0);
            self.parts(ui, id)
        });
        r.changed = new.is_some_and(|c| c != before);
        r
    }
}

/// Hue, saturation and brightness that were picked, and the color they made. A gray has no hue and
/// black has no saturation either, so the color alone would forget them.
#[derive(Clone, Copy)]
struct Kept {
    hsv: [f32; 3],
    color: Color,
}

impl Kept {
    fn of(color: Color, kept: Option<Self>) -> [f32; 3] {
        let solid = color.alpha(1.0);
        let Some(kept) = kept else { return solid.to_hsv() };
        if kept.color == solid {
            return kept.hsv;
        }
        let [h, s, v] = solid.to_hsv();
        if v < 0.001 {
            [kept.hsv[0], kept.hsv[1], v]
        } else if s < 0.01 {
            [kept.hsv[0], s, v]
        } else {
            [h, s, v]
        }
    }
}

/// A bar with a knob for a part of a color.
struct Bar {
    r: Response,
    /// How far the knob is, from 0 to 1.
    at: f32,
}

impl Bar {
    /// Lets the user move `at` with the pointer, the keys and a screen reader. `most` is the number
    /// at its end, and `step` that of a key.
    fn take(
        ui: &mut Ui,
        id: Id,
        width: f32,
        at: f32,
        name: &str,
        (most, step): (f64, f64),
    ) -> Self {
        let r = ui.allocate_response(id, vec2(width, BAR), Sense::Drag);
        ui.focusable(&r);
        let mut at = at;
        if let Some(p) = r.pointer.filter(|_| r.held) {
            at = (p.x - r.rect.min.x - END) / (r.rect.width() - 2.0 * END);
        }
        let by = if r.focused { line_steps(ui, false) - line_steps(ui, true) } else { 0.0 };
        let at = turned(ui, id, at, by, (most, step));
        ui.describe(|| {
            let node = AccessNode::new(id, Role::Slider, r.rect, name);
            node.number(f64::from(at) * most, 0.0, most, step)
        });
        Self { r, at }
    }

    /// Where its colors are.
    fn track(&self) -> Rect {
        self.r.rect.inset(Insets::symmetric(0.0, 6.0))
    }

    fn draw_knob(&self, ui: &mut Ui) {
        let lift = lift(ui, &self.r);
        let x = self.r.rect.min.x + END + (self.r.rect.width() - 2.0 * END) * self.at;
        let size = vec2(26.0, 20.0) + Vec2::splat(8.0 * lift);
        let knob = Rect::from_center_size(vec2(x, self.r.rect.center().y), size);
        let lens = ui.ctx.theme.lens;
        ui.painter().glass(glass(knob, Corners::Capsule, lens));
        ui.focus_ring(self.r.id, knob, Corners::Capsule);
    }
}

/// A part of a color from 0 to 1, after `steps` of the keys and what a screen reader asks for.
fn turned(ui: &mut Ui, id: Id, now: f32, steps: f32, (most, step): (f64, f64)) -> f32 {
    let now = f64::from(now) * most + f64::from(steps) * step;
    (Asked::take(ui, id).apply(now, step) / most).clamp(0.0, 1.0) as f32
}

/// How far something is lifted while it is held.
fn lift(ui: &mut Ui, r: &Response) -> f32 {
    ui.ctx.animate(r.id.with("lift"), if r.held { 1.0 } else { 0.0 }, Motion::PRESS).max(0.0)
}

impl ColorPicker<'_> {
    /// Shows everything to pick with. Returns the color.
    fn parts(&mut self, ui: &mut Ui, id: Id) -> Color {
        let kept_id = id.with("kept");
        // What is no color at all would leave nothing to drag.
        let part = |v: f32| if v.is_nan() { 0.0 } else { v.clamp(0.0, 1.0) };
        let [r, g, b, a] = self.color.to_array().map(part);
        let color = Color::rgba(r, g, b, a);
        if self.color.to_array().iter().any(|v| v.is_nan()) {
            *self.color = color;
        }
        let mut hsv = Kept::of(color, ui.ctx.try_get(kept_id));
        let start = (hsv, color.a);
        ui.align = Align::Center;
        ui.spacing = 6.0;

        self.pad(ui, id, &mut hsv);
        let words = ui.ctx.theme.words;
        let hue = Bar::take(ui, id.with("bar"), self.width, hsv[0], words.hue, (360.0, 5.0));
        // A whole turn would be the same as none, and the knob would jump.
        if hue.at != hsv[0] {
            hsv[0] = hue.at.min(0.999);
        }
        draw_hues(ui, hue.track());
        hue.draw_knob(ui);
        let mut alpha = color.a;
        if self.alpha {
            let name = words.opacity;
            let bar = Bar::take(ui, id.with("alpha"), self.width, alpha, name, (100.0, 5.0));
            alpha = bar.at;
            draw_opacity(ui, bar.track(), Color::from_hsv(hsv[0], hsv[1], hsv[2]));
            bar.draw_knob(ui);
        }
        let solid = Color::from_hsv(hsv[0], hsv[1], hsv[2]);
        if (hsv, alpha) != start {
            *self.color = solid.alpha(alpha);
        }
        ui.ctx.set(kept_id, Kept { hsv, color: solid });

        if let Some(c) = self.choices(ui, id) {
            *self.color = c;
        }
        if self.hex_field {
            self.typed(ui, id);
        } else {
            let (style, ink) = (ui.ctx.theme.caption(), ui.surface.secondary());
            ui.text(&hex(*self.color, self.alpha), &style, ink);
        }
        *self.color
    }

    /// The field in which saturation goes from left to right, and brightness from the bottom up.
    fn pad(&self, ui: &mut Ui, id: Id, hsv: &mut [f32; 3]) {
        const STEP: (f64, f64) = (100.0, 2.0);
        let pad = ui.allocate_response(id.with("pad"), vec2(self.width, PAD), Sense::Drag);
        let area = pad.rect;
        // Two numbers in one place. A screen reader knows them as a slider each.
        let up = id.with("brightness");
        let up = with(pad, |r| {
            r.id = up;
            r.focused = ui.ctx.focus() == Some(up);
        });
        ui.focusable(&pad);
        ui.focusable(&up);
        let [hue, s, v] = hsv;
        if let Some(p) = pad.pointer.filter(|_| pad.held) {
            *s = (p.x - area.min.x) / area.width();
            *v = 1.0 - (p.y - area.min.y) / area.height();
        }
        let mut steps = Vec2::ZERO;
        if (pad.focused || up.focused) && ui.is_enabled() {
            steps = vec2(line_steps(ui, false), -line_steps(ui, true));
        }
        *s = turned(ui, pad.id, *s, steps.x, STEP);
        *v = turned(ui, up.id, *v, steps.y, STEP);

        let corners = ui.ctx.theme.corners(14.0, area.size());
        let mut painter = ui.painter();
        painter.fill(area, corners, Color::from_hsv(*hue, 1.0, 1.0));
        painter.fill(area, corners, Paint::horizontal(Color::WHITE, Color::WHITE.alpha(0.0)));
        painter.fill(area, corners, Paint::vertical(Color::BLACK.alpha(0.0), Color::BLACK));
        let at = area.min + vec2(area.width() * *s, area.height() * (1.0 - *v));
        let ring = Rect::from_center_size(at, Vec2::splat(20.0 + 14.0 * lift(ui, &pad)));
        let lens = ui.ctx.theme.lens;
        let mut painter = ui.painter();
        painter.glass(glass(ring, Corners::Capsule, lens));
        painter.stroke(ring, Corners::Capsule, 2.0, Color::WHITE.alpha(0.95));
        let words = ui.ctx.theme.words;
        for (r, name, now) in [(&pad, words.saturation, *s), (&up, words.brightness, *v)] {
            ui.focus_ring(r.id, ring, Corners::Capsule);
            ui.describe(|| {
                let node = AccessNode::new(r.id, Role::Slider, area, name);
                node.number(f64::from(now) * STEP.0, 0.0, STEP.0, STEP.1)
            });
        }
    }

    /// The colors of the palette. Returns the one that was clicked.
    fn choices(&self, ui: &mut Ui, id: Id) -> Option<Color> {
        if self.palette.is_empty() {
            return None;
        }
        let (size, gap) = DISC;
        let pace = size + gap;
        let in_line = ((self.width + gap) / pace) as usize;
        let lines = self.palette.len().div_ceil(in_line);
        ui.space(4.0);
        let area = ui.allocate(vec2(self.width, pace * lines as f32 - gap));
        let now = hex(*self.color, self.alpha);
        let mut chosen = None;
        for (i, color) in self.palette.iter().enumerate() {
            let at = vec2((i % in_line) as f32, (i / in_line) as f32) * pace;
            let place = Rect::from_min_size(area.min + at, Vec2::splat(size));
            let r = ui.interact(id.with(("choice", i)), place, Sense::Click);
            ui.focusable(&r);
            offer_hand(ui, &r);
            if r.clicked {
                chosen = Some(*color);
            }
            let name = hex(*color, self.alpha);
            let on = name == now;
            let p = press(ui, &r, 1.0);
            let (ink, edge) = (ui.surface.text(), ui.surface.separator());
            let mut painter = ui.painter();
            painter.fill(p.rect, Corners::Capsule, *color);
            painter.stroke(p.rect, Corners::Capsule, 1.0, edge);
            if on {
                painter.stroke(p.rect.expand(2.5), Corners::Capsule, 2.0, ink);
            }
            ui.focus_ring(r.id, p.rect, Corners::Capsule);
            ui.describe(|| AccessNode::new(r.id, Role::Button, place, name).selected(on));
        }
        chosen
    }

    /// The field to type a color into, which takes it as soon as it is one.
    fn typed(&mut self, ui: &mut Ui, id: Id) {
        #[derive(Clone, Default)]
        struct Draft {
            text: String,
            writes: bool,
        }
        let key = id.with("typed");
        let mut draft: Draft = ui.ctx.take(key).unwrap_or_default();
        if !draft.writes {
            draft.text = hex(*self.color, self.alpha);
        }
        ui.space(4.0);
        let hint = if self.alpha { "#RRGGBBAA" } else { "#RRGGBB" };
        let field = ui.add(TextField::new(hint, &mut draft.text).width(self.width));
        if field.changed
            && let Some(c) = from_hex(&draft.text)
        {
            *self.color = if self.alpha { c } else { c.alpha(self.color.a) };
        }
        draft.writes = field.focused && ui.ctx.focus() == Some(field.id);
        ui.ctx.set(key, draft);
    }
}

/// Draws all hues from left to right.
fn draw_hues(ui: &mut Ui, track: Rect) {
    const PARTS: usize = 6;
    let painter = ui.painter();
    let mut colors = painter.inside(Outline::new(track, Corners::Capsule));
    let tone = |n: usize| Color::from_hsv(n as f32 / PARTS as f32, 0.95, 1.0);
    let x = |n: usize| track.min.x + track.width() * n as f32 / PARTS as f32;
    for i in 0..PARTS {
        let part = Rect::from_min_max(vec2(x(i), track.min.y), vec2(x(i + 1), track.max.y));
        colors.fill(part, Corners::Sharp, Paint::horizontal(tone(i), tone(i + 1)));
    }
}

/// Draws a color from clear to solid, over squares that shine through.
fn draw_opacity(ui: &mut Ui, track: Rect, color: Color) {
    const LINES: usize = 2;
    let side = track.height() / LINES as f32;
    let (paper, square) = (Color::WHITE, Color::gray(0.75));
    let painter = ui.painter();
    let mut inside = painter.inside(Outline::new(track, Corners::Capsule));
    inside.fill(track, Corners::Sharp, paper);
    for i in 0..(track.width() / side).ceil() as usize {
        let at = track.min + vec2(i as f32, (i % LINES) as f32) * side;
        inside.fill(rect(at.x, at.y, side, side), Corners::Sharp, square);
    }
    inside.fill(track, Corners::Sharp, Paint::horizontal(color.alpha(0.0), color));
}

/// Writes a color as `#1E90FF`, with its opacity at the end when that is asked for.
fn hex(c: Color, alpha: bool) -> String {
    let bytes = c.to_array().map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
    let parts = &bytes[..if alpha { 4 } else { 3 }];
    std::iter::once("#".into()).chain(parts.iter().map(|b| format!("{b:02X}"))).collect()
}

/// Reads a color such as `#1E90FF`, `1e90ff80` or `#FFF`.
fn from_hex(text: &str) -> Option<Color> {
    let digits = text.trim();
    let digits = digits.strip_prefix('#').unwrap_or(digits);
    let digits: Vec<f32> =
        digits.chars().map(|c| c.to_digit(16).map(|d| d as f32)).collect::<Option<_>>()?;
    let two = |i: usize| (digits[2 * i] * 16.0 + digits[2 * i + 1]) / 255.0;
    let one = |i: usize| digits[i] / 15.0;
    match digits.len() {
        3 => Some(Color::rgb(one(0), one(1), one(2))),
        6 => Some(Color::rgb(two(0), two(1), two(2))),
        8 => Some(Color::rgba(two(0), two(1), two(2), two(3))),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_are_read_as_they_are_written() {
        for text in ["#1E90FF", "#000000", "#FFFFFF"] {
            assert_eq!(from_hex(text).map(|c| hex(c, false)).as_deref(), Some(text));
        }
        assert_eq!(from_hex(" 1e90ff80 ").map(|c| hex(c, true)).as_deref(), Some("#1E90FF80"));
        assert_eq!(from_hex("#f0a"), from_hex("#FF00AA"));
        for text in ["", "#", "#12", "#12345", "#1234567", "red", "#ก็ได้ก็ได้", "#+12345"]
        {
            assert_eq!(from_hex(text), None, "{text}");
        }
    }
}
