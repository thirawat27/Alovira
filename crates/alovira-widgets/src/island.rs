//! A small piece at the upper edge that shows what is going on, and grows to show more.

use std::time::Duration;

use alovira_core::access::{AccessNode, Role};
use alovira_core::spring::{Spring, SpringVec2};
use alovira_core::{
    Color, Corners, Cursor, Id, Insets, Mask, Material, Motion, Order, Outline, Rect, Response,
    Sense, Surface, Ui, Vec2, vec2,
};

use crate::press::{Press, press};
use crate::util::{Text, glass, mix, smoothstep, with};

/// What an [`Island`] shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Stage {
    /// The small piece.
    Compact,
    /// Everything.
    Expanded,
}

/// A black piece at the upper edge of the window that grows when it is clicked. Its content
/// melts from one stage into the other.
///
/// For one on the desktop, put it into a window with `App::floating`, `App::top_center` and
/// `App::click_through_gaps`.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Island, Stage, Widgets};
///
/// fn player(ui: &mut Ui, open: &mut bool, playing: &mut bool) {
///     Island::new("Player", open).expanded(320.0, 120.0).show(ui, |ui, stage| match stage {
///         Stage::Expanded => _ = ui.toggle("Playing", playing),
///         _ => _ = ui.label("Aloe, 2:10"),
///     });
/// }
/// ```
#[derive(Debug)]
#[must_use = "an island only appears with `show`"]
pub struct Island<'a> {
    name: Text<'a>,
    open: &'a mut bool,
    top: f32,
    compact: Vec2,
    expanded: Vec2,
    color: Color,
    material: Option<Material>,
    leave: Option<f64>,
}

#[derive(Clone, Copy)]
struct State {
    size: SpringVec2,
    t: Spring,
    /// Height of the small content, to put it into the middle.
    height: f32,
    /// When the pointer was last on it.
    seen: f64,
    was_open: bool,
}

impl<'a> Island<'a> {
    /// An island with a name that no other one has. `open` turns true with a click, and false
    /// with Escape or a click elsewhere.
    pub fn new(name: impl Into<Text<'a>>, open: &'a mut bool) -> Self {
        Self {
            name: name.into(),
            open,
            top: 10.0,
            compact: vec2(210.0, 38.0),
            expanded: vec2(360.0, 160.0),
            color: Color::BLACK,
            material: None,
            leave: None,
        }
    }

    /// Distance from the upper edge.
    pub fn top(mut self, top: f32) -> Self {
        self.top = top;
        self
    }

    /// Size of the small piece.
    pub fn compact(mut self, width: f32, height: f32) -> Self {
        self.compact = vec2(width, height).max(Vec2::splat(8.0));
        self
    }

    /// Size once it has grown.
    pub fn expanded(mut self, width: f32, height: f32) -> Self {
        self.expanded = vec2(width, height).max(Vec2::splat(8.0));
        self
    }

    /// Color of the piece. Its text turns light or dark to fit.
    pub fn tint(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// The old name of `tint`.
    #[deprecated(since = "0.10.0", note = "it has the name `tint` now")]
    pub fn color(self, color: Color) -> Self {
        self.tint(color)
    }

    /// Makes it of glass, or of something else.
    pub fn material(mut self, material: Material) -> Self {
        self.material = Some(material);
        self
    }

    /// Closes it when the pointer was away for this many seconds. On the desktop, clicks on other
    /// windows cannot be seen, so this is the way to close it there.
    pub fn close_after(mut self, seconds: f32) -> Self {
        self.leave = Some(f64::from(seconds.max(0.0)));
        self
    }

    /// Shows it. `content` runs for the stage that can be seen, and for both while one melts into
    /// the other. The response has the place of the piece.
    pub fn show(self, ui: &mut Ui, mut content: impl FnMut(&mut Ui, Stage)) -> Response {
        // The rest of it is still needed below.
        let mut is_open = *self.open;
        let open = &mut is_open;
        let id = Id::new(("island", &*self.name));
        let screen = ui.ctx.safe_area();
        let now = ui.ctx.time();
        let (compact, expanded) = self.sizes(screen);
        if ui.ctx.is_hidden() {
            return Response::idle(id, Rect::ZERO);
        }
        let size = if *open { expanded } else { compact };
        let mut s = ui.ctx.try_get(id).unwrap_or_else(|| State::new(*open, size, now));
        if *open && !s.was_open {
            // The program opened it, and the pointer had no time to get there.
            s.seen = now;
        }
        let before = *open;
        let place = |size: Vec2| {
            let min = vec2(screen.center().x - size.x * 0.5, screen.min.y + self.top);
            Rect::from_min_size(min, size)
        };
        let result = ui.layer(Order::Window, id, screen, ui.surface, |ui| {
            let mut r = ui.interact(id, place(s.size.value()), Sense::Click);
            ui.focusable(&r);
            self.open_or_close(ui, &r, &mut s, open);
            if r.hovered && !*open {
                ui.ctx.set_cursor(Cursor::Hand);
            }

            let grows = s.grow(ui, *open, (compact, expanded));
            let t = s.t.value.clamp(0.0, 1.0);
            let body = place(s.size.value().max(Vec2::splat(8.0)));
            let body = if grows { body } else { body.snap(ui.ctx.pixels_per_point()) };
            // The large one is a surface to work on, and stays where it is under the pointer.
            let p = press(ui, &with(r, |r| r.rect = body), 1.0 - t);
            let round = (body.height() * 0.5).min(mix(compact.y * 0.5, 34.0, t));
            let corners = Corners::Smooth(round);
            let surface = self.draw_body(ui, id, &p, corners, t);

            let sizes = [(Stage::Compact, compact), (Stage::Expanded, expanded)];
            let (opens, content) = (*open, |ui: &mut Ui, stage| {
                ui.surface = surface;
                content(ui, stage);
            });
            show_stages(ui, id, &mut s, (opens, t), sizes, (body, p.rect), content);
            self.draw_melting(ui, p.rect, round, t);
            ui.focus_ring(id, p.rect, corners);
            let expanded = *open;
            ui.describe(|| AccessNode::new(id, Role::Button, body, &*self.name).expanded(expanded));
            (r.rect, r.changed) = (body, *open != before);
            r
        });
        if *open != before {
            ui.ctx.request_repaint();
        }
        s.was_open = *open;
        *self.open = *open;
        ui.ctx.set(id, s);
        result.inner
    }

    /// Its small and its large size, which have room in the window.
    fn sizes(&self, screen: Rect) -> (Vec2, Vec2) {
        let room = vec2((screen.width() - 16.0).max(8.0), (screen.height() - self.top).max(8.0));
        (self.compact.min(room), self.expanded.min(room))
    }

    /// Opens with a click, and closes with Escape, a click elsewhere, or when the pointer was away
    /// for long enough.
    fn open_or_close(&self, ui: &mut Ui, r: &Response, s: &mut State, open: &mut bool) {
        let now = ui.ctx.time();
        let over = r.pointer.is_some_and(|p| r.rect.contains(p));
        if over || ui.ctx.input.down {
            s.seen = now;
        }
        if r.clicked && !*open {
            (*open, s.seen) = (true, now);
        } else if *open {
            // A menu that was opened from here may reach out of it.
            let away = ui.ctx.input.pressed && !over && !ui.ctx.is_covered();
            let left = self.leave.map(|wait| wait - (now - s.seen));
            if away || left.is_some_and(|l| l <= 0.0) || ui.ctx.take_escape() {
                *open = false;
            } else if let Some(left) = left.filter(|_| !over) {
                ui.ctx.request_repaint_after(Duration::from_secs_f64(left.min(3600.0)));
            }
        }
    }

    /// Draws the piece itself, and returns what the content lies on.
    fn draw_body(&self, ui: &mut Ui, id: Id, p: &Press, corners: Corners, t: f32) -> Surface {
        if let Some(m) = self.material {
            let mut g = glass(p.rect, corners, m);
            p.apply(&mut g);
            return ui.glass(id.with("glass"), g, true);
        }
        let shadow = Color::BLACK.alpha(0.16 + 0.16 * t);
        let below = p.rect.translate(vec2(0.0, 2.0 + 6.0 * t));
        let mut painter = ui.painter();
        painter.shadow(below, corners, 6.0 + 14.0 * t, shadow);
        painter.fill(p.rect, corners, self.color);
        Surface::glass(if self.color.luma() < 0.5 { 1.0 } else { 0.0 })
    }

    /// Blurs the content half way between the stages, where one melts into the other.
    fn draw_melting(&self, ui: &mut Ui, r: Rect, round: f32, t: f32) {
        let corners = Corners::Smooth(round);
        let soft = 9.0 * (1.0 - (2.0 * t - 1.0).abs());
        ui.painter().blur(r.shrink(1.0), corners, soft, 1.0);
        if self.material.is_none() && soft > 0.0 {
            // At the edge, the blur brings in what lies around.
            let mask = Mask::outside(Outline::new(r.shrink(soft), Corners::Smooth(round - soft)))
                .feather(Insets::all(soft));
            ui.painter().masked(mask).fill(r, corners, self.color);
        }
    }
}

impl State {
    fn new(open: bool, size: Vec2, now: f64) -> Self {
        Self {
            size: SpringVec2::new(size),
            t: Spring::new(if open { 1.0 } else { 0.0 }),
            height: 0.0,
            seen: now,
            was_open: open,
        }
    }

    /// Goes on toward one of the sizes, compact or expanded. Returns whether that is still another
    /// one.
    fn grow(&mut self, ui: &mut Ui, open: bool, (compact, expanded): (Vec2, Vec2)) -> bool {
        let dt = ui.ctx.dt();
        let (goal, size, motion) = if open {
            (1.0, expanded, Motion::new(0.44, 0.72))
        } else {
            (0.0, compact, Motion::new(0.38, 0.82))
        };
        let (motion, melt) = (ui.ctx.motion(motion), ui.ctx.motion(Motion::new(0.34, 1.0)));
        let grows = self.size.step_within(size, motion, dt, 0.05);
        if self.t.step(goal, melt, dt) | grows {
            ui.ctx.request_repaint();
        }
        grows
    }
}

/// Shows the stages, of which two can be seen while it opens or closes. It is `t` on its way to the
/// expanded one. They lie on `glass`, which is a little larger than its place while it is pressed.
fn show_stages(
    ui: &mut Ui,
    id: Id,
    s: &mut State,
    (open, t): (bool, f32),
    sizes: [(Stage, Vec2); 2],
    (place, glass): (Rect, Rect),
    mut content: impl FnMut(&mut Ui, Stage),
) {
    for (stage, size) in sizes {
        let small = stage == Stage::Compact;
        let shown = |ui: &mut Ui| content(ui, stage);
        let Some(height) = show_stage(ui, id, (stage, size), glass, (t, s.height), shown) else {
            continue;
        };
        if small == open {
            // What melts away does not react any more.
            ui.interact(id.with((stage, "cover")), place, Sense::Hover);
        }
        if small && (height - s.height).abs() > 0.25 {
            s.height = height;
            ui.ctx.request_relayout();
        }
    }
}

/// Shows what is in a stage of a size, cut off at the edge of the `piece`. `t` goes from the
/// compact to the expanded stage, and `height` is that of what is in the compact one. Returns the
/// new height, or nothing while the stage cannot be seen.
fn show_stage(
    ui: &mut Ui,
    id: Id,
    (stage, size): (Stage, Vec2),
    piece: Rect,
    (t, height): (f32, f32),
    content: impl FnOnce(&mut Ui),
) -> Option<f32> {
    let (seen, inset) = match stage {
        Stage::Compact => (1.0 - smoothstep(0.0, 0.45, t), vec2(16.0, 0.0)),
        Stage::Expanded => (smoothstep(0.40, 0.95, t), Vec2::splat(20.0)),
    };
    if seen <= 0.01 {
        return None;
    }
    let full = Rect::from_center_size(piece.center(), size);
    let mut area = full.inset(Insets::symmetric(inset.x, inset.y));
    if stage == Stage::Compact {
        area.min.y += ((size.y - height) * 0.5).max(0.0);
    }
    let content = |ui: &mut Ui| ui.at(id.with(stage), area, content);
    Some(ui.clipped(piece, |ui| ui.faded(seen, content)).rect.height())
}
