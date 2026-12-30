//! What goes from the program to others and back, and the keys to press.

use std::f32::consts::FRAC_PI_2;
use std::path::PathBuf;
use std::time::Duration;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, Icon, Painter, Rect, Response, Sense, Ui, Vec2, rect, vec2};

use crate::press::press;
use crate::tooltip::tooltip;
use crate::util::{Text, fade, medium, offer_hand, one_line, room, semibold};

/// A place to drop files on, which can also be clicked.
///
/// No system tells the program where on its window something is dropped. A page should therefore
/// have only one such place: it takes everything as long as it is shown, enabled and not behind a
/// dialog.
///
/// ```
/// use std::path::PathBuf;
/// use alovira_core::Ui;
/// use alovira_widgets::{FileDrop, Widgets};
///
/// fn pictures(ui: &mut Ui, pictures: &mut Vec<PathBuf>) {
///     let drop = FileDrop::new("Drop pictures here").text("PNG or JPEG");
///     if drop.show(ui, pictures).clicked() {
///         // The feature `dialogs` lets the user choose files in a window of the system.
///     }
///     ui.label(format!("{} pictures", pictures.len()));
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `show`"]
pub struct FileDrop<'a> {
    title: Text<'a>,
    text: Text<'a>,
    icon: Icon,
    height: f32,
}

/// Puts what was dropped on the window at the end of `files`, where the user can do something. Returns
/// whether there was something.
pub(crate) fn take_files(ui: &mut Ui, files: &mut Vec<PathBuf>) -> bool {
    // The pointer does not move while the system drags a file, so a dialog has to be asked for
    // as well.
    let behind = ui.ctx.is_covered() || !ui.ctx.has_keyboard();
    let takes = ui.is_enabled() && !ui.ctx.is_hidden() && !behind && !ui.ctx.input.files.is_empty();
    if takes {
        files.append(&mut ui.ctx.input.files);
        ui.ctx.request_repaint();
    }
    takes
}

impl<'a> FileDrop<'a> {
    /// A place that says what to do.
    pub fn new(title: impl Into<Text<'a>>) -> Self {
        Self { title: title.into(), text: "".into(), icon: Icon::Upload, height: 140.0 }
    }

    /// A smaller line below, such as which files are taken.
    pub fn text(mut self, text: impl Into<Text<'a>>) -> Self {
        self.text = text.into();
        self
    }

    /// Shows this icon instead of the arrow.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = icon;
        self
    }

    /// Height in points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(80.0);
        self
    }

    /// Shows the place and puts what is dropped at the end of `files`. The response is `changed`
    /// when something was, and `clicked` when the user would rather choose files.
    pub fn show(self, ui: &mut Ui, files: &mut Vec<PathBuf>) -> Response {
        let id = ui.name(("file drop", &*self.title));
        let size = vec2(ui.available_width(), self.height);
        let mut r = ui.allocate_response(id, size, Sense::Click);
        ui.focusable(&r);
        offer_hand(ui, &r);
        r.changed |= take_files(ui, files);
        self.draw(ui, &r);
        ui.describe(|| {
            let node = AccessNode::new(id, Role::Button, r.rect, self.title);
            if self.text.is_empty() { node } else { node.value(self.text) }
        });
        r
    }

    fn draw(&self, ui: &mut Ui, r: &Response) {
        const ICON: f32 = 28.0;
        const BELOW_ICON: f32 = 10.0;
        const BELOW_TITLE: f32 = 3.0;
        let hover = fade(ui.ctx, r.id.with("hover"), r.hovered);
        let (s, accent) = (ui.surface, ui.ctx.theme.accent);
        let corners = ui.ctx.theme.corners(18.0, r.rect.size());
        let room = r.rect.width() - 32.0;
        let title = one_line(ui, &self.title, &semibold(ui.ctx.theme.body_size), room);
        let text = one_line(ui, &self.text, &ui.ctx.theme.caption(), room);
        let below = if self.text.is_empty() { 0.0 } else { BELOW_TITLE + text.size.y };
        let c = r.rect.center();
        let mut y = c.y - 0.5 * (ICON + BELOW_ICON + title.size.y + below);

        let mut painter = ui.painter();
        painter.fill(r.rect, corners, s.fill().fade(0.5).lerp(accent.alpha(0.1), hover));
        let radius = corners.radius(r.rect.size());
        dashes(&mut painter, r.rect.shrink(1.0), radius, s.tertiary().lerp(accent, hover));
        let ink = s.secondary().lerp(accent, hover);
        painter.icon(vec2(c.x, y + 0.5 * ICON), ICON, self.icon, ink);
        y += ICON + BELOW_ICON;
        painter.text(vec2(c.x - 0.5 * title.size.x, y), &title, s.text());
        y += title.size.y + BELOW_TITLE;
        painter.text(vec2(c.x - 0.5 * text.size.x, y), &text, s.secondary());
        ui.focus_ring(r.id, r.rect, corners);
    }
}

/// Draws a dashed frame. Its sides begin and end with half a gap, and each corner is one dash.
fn dashes(painter: &mut Painter<'_>, r: Rect, radius: f32, color: Color) {
    const WIDTH: f32 = 1.5;
    /// A dash with its gap, at most about this long.
    const PITCH: f32 = 11.0;
    const DASH: f32 = 0.55;
    const CORNER: f32 = 0.6;
    let radius = radius.clamp(0.0, 0.5 * r.width().min(r.height()));
    let inner = r.shrink(radius);
    let mut side = |from: Vec2, to: Vec2| {
        let count = (from.distance(to) / PITCH).round();
        for i in 0..count as usize {
            let at = |part: f32| from.lerp(to, (i as f32 + part) / count);
            painter.line(at(0.5 - 0.5 * DASH), at(0.5 + 0.5 * DASH), WIDTH, color);
        }
    };
    for y in [r.min.y, r.max.y] {
        side(vec2(inner.min.x, y), vec2(inner.max.x, y));
    }
    for x in [r.min.x, r.max.x] {
        side(vec2(x, inner.min.y), vec2(x, inner.max.y));
    }
    if radius <= 1.0 {
        return;
    }
    let corners =
        [vec2(inner.max.x, inner.min.y), inner.max, vec2(inner.min.x, inner.max.y), inner.min];
    for (i, center) in corners.into_iter().enumerate() {
        let from = FRAC_PI_2 * (i as f32 + 0.5 - 0.5 * CORNER);
        painter.arc(center, radius, WIDTH, from, CORNER * FRAC_PI_2, [color; 2]);
    }
}

/// Copies a text when a widget is clicked. Returns whether that was a moment ago.
pub(crate) fn copies(ui: &mut Ui, r: &Response, text: &str) -> bool {
    /// Seconds for which it says that it did.
    const SAYS: f64 = 1.6;
    let until = r.id.with("until");
    let now = ui.ctx.time();
    if r.clicked {
        ui.ctx.copy_text(text);
        ui.ctx.set(until, now + SAYS);
    }
    let left = ui.ctx.get::<f64>(until) - now;
    if left > 0.0 {
        ui.ctx.request_repaint_after(Duration::from_secs_f64(left));
    }
    left > 0.0
}

/// Shows text that a click copies.
pub(crate) fn copyable(ui: &mut Ui, text: &str) -> Response {
    const PADDING: f32 = 12.0;
    /// Room for the icon.
    const ICON: f32 = 24.0;
    let id = ui.name(("copyable", text));
    let style = medium(ui.ctx.theme.body_size);
    let label = one_line(ui, text, &style, room(ui) - 2.0 * PADDING - ICON);
    let size = vec2(label.size.x + ICON + 2.0 * PADDING, 32.0);
    let r = ui.allocate_response(id, size, Sense::Click);
    ui.focusable(&r);
    offer_hand(ui, &r);
    let copied = copies(ui, &r, text);

    let p = press(ui, &r, 0.4);
    let done = fade(ui.ctx, id.with("done"), copied);
    let (s, good) = (ui.surface, ui.ctx.theme.success);
    let corners = ui.ctx.theme.corners(10.0, p.rect.size());
    let y = p.rect.center().y;
    let icon = vec2(p.rect.max.x - PADDING - 7.0, y);
    let mut painter = ui.painter();
    painter.fill(p.rect, corners, s.fill().fade(1.0 + 0.7 * p.hover));
    painter.text(vec2(p.rect.min.x + PADDING, y - 0.5 * label.size.y), &label, s.text());
    // One grows while the other one shrinks.
    for (sign, ink, seen) in [(Icon::Copy, s.secondary(), 1.0 - done), (Icon::Check, good, done)] {
        painter.icon(icon, 15.0 * (0.7 + 0.3 * seen), sign, ink.fade(seen));
    }
    ui.focus_ring(id, r.rect, corners);
    let words = ui.ctx.theme.words;
    ui.describe(|| {
        let node = AccessNode::new(id, Role::Button, r.rect, format!("{} {text}", words.copy));
        if copied { node.value(words.copied) } else { node }
    });
    tooltip(ui, &r, if copied { words.copied } else { words.copy });
    r
}

/// Shows keys that are pressed together.
pub(crate) fn keys<S: AsRef<str>>(ui: &mut Ui, keys: &[S]) -> Response {
    const HEIGHT: f32 = 24.0;
    const GAP: f32 = 4.0;
    let id = ui.name(("keys", keys.len()));
    let style = medium(12.0);
    let mut x = 0.0;
    let caps: Vec<_> = keys
        .iter()
        .map(|key| {
            let label = ui.layout_text(key.as_ref(), &style, None);
            // A single letter gets a square.
            let cap = rect(x, 0.0, (label.size.x + 14.0).max(HEIGHT), HEIGHT);
            x = cap.max.x + GAP;
            (label, cap)
        })
        .collect();
    let r = ui.allocate_response(id, vec2(x - GAP, HEIGHT), Sense::Hover);
    let s = ui.surface;
    let corners: Corners = ui.ctx.theme.corners(6.0, Vec2::splat(HEIGHT));
    let mut painter = ui.painter();
    for (label, cap) in &caps {
        let cap = cap.translate(r.rect.min);
        painter.fill(cap, corners, s.fill());
        painter.stroke(cap, corners, 1.0, s.separator());
        painter.text_centered(cap, label, s.text(), 1.0);
    }
    ui.describe(|| {
        let names: Vec<&str> = keys.iter().map(AsRef::as_ref).collect();
        AccessNode::new(id, Role::Label, r.rect, names.join(" + "))
    });
    r
}
