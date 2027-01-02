//! Small helpers shared by the widgets.

use std::borrow::Cow;
use std::cmp::Reverse;
use std::sync::Arc;

use alovira_core::access::{AccessNode, AccessRequest, Role};
use alovira_core::input::Key;
use alovira_core::spring::Spring;
use alovira_core::{
    Color, Context, Corners, Cursor, Glass, Id, Material, Motion, Outline, Painter, Rect, Response,
    Surface, TextLayout, TextStyle, Theme, Ui, Vec2, Weight, vec2,
};

use crate::numbers::steps;

/// Keeps a trait to the types that have it here, so that it may get more methods.
pub(crate) mod sealed {
    pub trait Sealed {}
}

/// Text of a widget: `"text"`, a `String` or a `&String`.
pub type Text<'a> = Cow<'a, str>;

/// A value with some of its fields changed, for types that may get more of them.
pub(crate) fn with<T>(mut value: T, change: impl FnOnce(&mut T)) -> T {
    change(&mut value);
    value
}

/// Remembers the size of something that comes later than what depends on it. The frame runs again
/// when it had another one the last time.
pub(crate) fn note_size(ui: &mut Ui, id: Id, before: Vec2, now: Vec2) {
    if now.distance(before) > 0.25 {
        ui.ctx.set(id, now);
        ui.ctx.request_relayout();
    }
}

/// A response that tells whether the value changed.
pub(crate) fn changed(mut r: Response, changed: bool) -> Response {
    r.changed = changed;
    r
}

/// A number that follows a target from a given start, with the exact motion it is given.
pub(crate) fn follow(
    ctx: &mut Context,
    id: Id,
    start: f32,
    target: f32,
    motion: Motion,
    precision: f32,
) -> f32 {
    let mut s = ctx.try_get::<Spring>(id).unwrap_or(Spring::new(start));
    if s.step_within(target, motion, ctx.dt(), precision) {
        ctx.request_repaint();
    }
    ctx.set(id, s);
    s.value
}

/// How far something has come in that is `open` or on its way out, or nothing once it is gone. It
/// has one motion to come and one to go.
pub(crate) fn appears(ui: &mut Ui, id: Id, open: bool, [come, go]: [Motion; 2]) -> Option<f32> {
    /// It cannot be seen any more when so little is left.
    const GONE: f32 = 0.004;
    let (goal, motion) = if open { (1.0, come) } else { (0.0, go) };
    let motion = ui.ctx.motion(motion);
    let t = follow(ui.ctx, id, 0.0, goal, motion, Spring::PRECISION);
    (open || t >= GONE).then_some(t)
}

/// Follows 1 while `on` and 0 otherwise, fast and without overshoot.
pub(crate) fn fade(ctx: &mut Context, id: Id, on: bool) -> f32 {
    let target = if on { 1.0 } else { 0.0 };
    let motion = ctx.motion(Motion::SNAP);
    follow(ctx, id, target, target, motion, Spring::PRECISION).clamp(0.0, 1.0)
}

/// Whether something opens in this frame, which was not `seen` in the last one. What closes is on its way
/// out and cannot be used, and starts anew when it opens again.
pub(crate) fn opens(ctx: &Context, seen: &mut u64, usable: bool) -> bool {
    let frame = ctx.frame();
    usable && std::mem::replace(seen, frame) + 1 < frame
}

/// How much of its way something goes in `dt` seconds that is `slack` seconds behind what it
/// follows, however many frames there are in a second.
pub(crate) fn catch_up(dt: f32, slack: f32) -> f32 {
    1.0 - (-dt / slack).exp()
}

/// The speed of something that the hand moved `way` points further in `dt` seconds, after it had
/// another speed. It stays a little behind, so that one uneven step throws nothing.
pub(crate) fn speed_by_hand(speed: f32, way: f32, dt: f32) -> f32 {
    const SLACK: f32 = 0.039;
    if dt > 0.0 { speed + (way / dt - speed) * catch_up(dt, SLACK) } else { speed }
}

/// The part of its text that a screen reader selects in a widget, in bytes, with the caret at the second.
pub(crate) fn asked_selection(ui: &mut Ui, id: Id) -> Option<(usize, usize)> {
    match asked(ui, id, |q| matches!(q, AccessRequest::Select(..)))? {
        AccessRequest::Select(from, to) => Some((from, to)),
        _ => None,
    }
}

/// The last place up to `at` where a letter begins, or the end of the text.
pub(crate) fn boundary(text: &str, at: usize) -> usize {
    (0..=at.min(text.len())).rev().find(|i| text.is_char_boundary(*i)).unwrap_or(0)
}

/// Takes what a screen reader asks of a widget, which does nothing while that is turned off.
pub(crate) fn asked(
    ui: &mut Ui,
    id: Id,
    wanted: impl Fn(&AccessRequest) -> bool,
) -> Option<AccessRequest> {
    ui.ctx.take_access(id, wanted).filter(|_| ui.is_enabled())
}

/// Whether Enter or Space was pressed on a widget that is dragged, which does not get them as a
/// click.
pub(crate) fn entered(ui: &mut Ui, r: &Response) -> bool {
    let keys = &[Key::Enter, Key::Space];
    ui.ctx.shows_focus(r.id) && r.focused && keys.iter().any(|k| ui.ctx.input.take_key(*k))
}

/// The motion of what the user holds. The speed of the theme would let it fall behind the pointer.
pub(crate) fn by_hand(theme: &Theme, m: Motion) -> Motion {
    if theme.reduce_motion { m.calm() } else { m }
}

pub(crate) fn smoothstep(from: f32, to: f32, v: f32) -> f32 {
    let t = ((v - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub(crate) fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub(crate) fn glass(r: Rect, corners: impl Into<Corners>, material: Material) -> Glass {
    Glass::new(Outline::new(r, corners), material)
}

pub(crate) fn medium(size: f32) -> TextStyle {
    TextStyle::new(size).weight(Weight::Medium)
}

/// A tint that can be read as text on the surface.
pub(crate) fn readable(ui: &Ui, tint: Color) -> Color {
    tint.lerp(ui.surface.text(), if ui.surface.darkness > 0.5 { 0.35 } else { 0.5 })
}

/// The least width and height of what is clicked, in points.
pub(crate) const LEAST_TARGET: f32 = 24.0;

/// A color that is as close to `tint` as it can be and still be read as small text on `paper`.
pub(crate) fn readable_on(tint: Color, ink: Color, paper: Color) -> Color {
    /// What WCAG asks of small text.
    const CONTRAST: f32 = 4.5;
    const STEPS: u8 = 20;
    let mix = |i: u8| tint.lerp(ink, f32::from(i) / f32::from(STEPS));
    (0..STEPS).map(mix).find(|c| c.contrast(paper) >= CONTRAST).unwrap_or(ink)
}

/// What widgets on glass look like that lies above everything.
pub(crate) fn on_glass(theme: &Theme) -> Surface {
    Surface::glass(theme.content().darkness)
}

/// Whether nobody can see or use a widget now, because it is scrolled far out of sight. It only takes its
/// space then, which is most of the work in a page with thousands of them.
pub(crate) fn is_unseen(ui: &Ui, r: &Response) -> bool {
    /// How far a widget may reach beyond its place, with its shadow and its ring.
    const BEYOND: f32 = 64.0;
    let used = r.focused || r.held || r.pressed || r.released || r.clicked || r.hovered;
    !used && !ui.clip().intersects(r.rect.expand(BEYOND))
}

/// The same for what does more than draw: it asks for what screen readers want, and tells them about its
/// parts. Without them all of that can wait.
pub(crate) fn is_idle_unseen(ui: &Ui, r: &Response) -> bool {
    !ui.ctx.accessibility() && !ui.ctx.inspecting() && is_unseen(ui, r)
}

/// A way that has to go to the same side in a window that is mirrored, such as an edge of a check mark.
pub(crate) fn unmirrored(ctx: &Context, way: Vec2) -> Vec2 {
    if ctx.is_mirrored() { vec2(-way.x, way.y) } else { way }
}

/// Shows that something can be clicked while the pointer is over it.
pub(crate) fn offer_hand(ui: &mut Ui, r: &Response) {
    if r.hovered {
        ui.ctx.set_cursor(Cursor::Hand);
    }
}

/// Width of a field or slider without one of its own. It fills the space up to where it would only
/// be harder to use.
pub(crate) fn usual_width(ui: &Ui, least: f32) -> f32 {
    ui.available_width().clamp(least, 420.0)
}

/// Text of which every line is in the middle.
pub(crate) fn centered_text(ui: &mut Ui, text: &str, style: &TextStyle, color: Color) {
    let width = ui.available_width();
    let layout = ui.layout_text(text, style, Some(width.max(10.0)));
    let r = ui.allocate(vec2(width, layout.size.y));
    for line in &layout.lines {
        let words = ui.layout_text(text[line.start..line.end].trim_end(), style, None);
        let at = vec2(r.center().x - words.size.x * 0.5, r.min.y + line.rect.min.y);
        ui.painter().text(at, &words, color);
    }
    let id = ui.name(text);
    ui.describe(|| AccessNode::new(id, Role::Label, r, text));
}

/// How many steps the arrow keys move a line between two panes that has the focus.
pub(crate) fn line_steps(ui: &mut Ui, stacked: bool) -> f32 {
    let (back, on) = if stacked { (Key::Up, Key::Down) } else { (Key::Left, Key::Right) };
    steps(ui, [on, back]) as f32
}

/// The arrow of something that opens. It points down when `turned` is one.
pub(crate) fn turning_arrow(
    painter: &mut Painter<'_>,
    center: Vec2,
    turned: f32,
    (scale, width): (f32, f32),
    color: Color,
) {
    let (sin, cos) = (turned * std::f32::consts::TAU * 0.25).sin_cos();
    let turn = |v: Vec2| center + vec2(v.x * cos - v.y * sin, v.x * sin + v.y * cos) * scale;
    for end in [vec2(-0.5, -1.0), vec2(-0.5, 1.0)] {
        painter.line(turn(end), turn(vec2(0.5, 0.0)), width, color);
    }
}

pub(crate) fn semibold(size: f32) -> TextStyle {
    TextStyle::new(size).weight(Weight::Semibold)
}

/// Width that a control may take here, which always leaves it a letter and dots.
pub(crate) fn room(ui: &Ui) -> f32 {
    const LEAST: f32 = 48.0;
    // A region without a width is only a place to start from.
    if ui.area().width() < 1.0 { f32::INFINITY } else { ui.available_width().max(LEAST) }
}

/// Those of some texts that are not empty, for a screen reader.
pub(crate) fn joined<const N: usize>(texts: [&str; N]) -> String {
    let there: Vec<&str> = texts.into_iter().filter(|t| !t.is_empty()).collect();
    there.join(", ")
}

/// Text in one line, which ends in dots where it finds less room than it needs.
pub(crate) fn one_line(ui: &mut Ui, text: &str, style: &TextStyle, room: f32) -> Arc<TextLayout> {
    // Nothing is seen of what lies far behind the end of the room, and laying it out takes long.
    let most = (room.max(1000.0) as usize).saturating_mul(2);
    if let Some((end, _)) = text.char_indices().nth(most) {
        let begin = format!("{}…", &text[..end]);
        return ui.layout_text(&begin, &style.max_lines(1), Some(room.max(8.0)));
    }
    let whole = ui.layout_text(text, style, None);
    // Room that went through some sums is not exact, and half a point is nothing to see.
    if whole.size.x <= room + 0.5 && whole.lines.len() == 1 {
        return whole;
    }
    ui.layout_text(text, &style.max_lines(1), Some(room.max(8.0)))
}

/// Width of the widest of some texts that stand below each other. Of very many, it only measures the ones
/// with the most letters: laying out all of them in every frame would take long.
pub(crate) fn widest<'t>(
    ui: &mut Ui,
    texts: impl IntoIterator<Item = &'t str>,
    style: &TextStyle,
) -> f32 {
    const MOST: usize = 256;
    let mut texts: Vec<&str> = texts.into_iter().collect();
    if texts.len() > MOST {
        texts.select_nth_unstable_by_key(MOST, |t| Reverse(t.chars().count()));
        texts.truncate(MOST);
    }
    texts.iter().map(|t| ui.layout_text(t, style, None).size.x).fold(0.0, f32::max)
}

/// Where text wraps that has `beside` points of something else in its line. In a row it goes on.
pub(crate) fn wrap_width(ui: &Ui, beside: f32) -> Option<f32> {
    let goes_on = ui.is_horizontal() || ui.area().width() < 1.0;
    (!goes_on).then(|| (ui.available_width() - beside).max(10.0))
}

/// How far something has to be scrolled that is at `at`, and shows `view` points, until all from
/// `from` on for `size` points can be seen. It moves as little as it can.
pub(crate) fn in_view(at: f32, from: f32, size: f32, view: f32) -> f32 {
    at.min(from).max(from + size - view)
}

/// Grows or shrinks a rectangle around a point.
pub(crate) fn scale_about(r: Rect, center: Vec2, k: f32) -> Rect {
    Rect::from_center_size(center + (r.center() - center) * k, r.size() * k)
}

/// Moves a rectangle into another one. The left and top edges win when it is too large.
pub(crate) fn keep_inside(r: Rect, area: Rect) -> Rect {
    let min = r.min.min(area.max - r.size()).max(area.min);
    Rect::from_min_size(min, r.size())
}

#[cfg(test)]
mod tests {
    use super::*;
    use alovira_core::context::Viewport;

    fn in_window<R>(f: impl FnOnce(&mut Ui) -> R) -> R {
        let (mut ctx, mut out) = (Context::default(), None);
        let mut f = Some(f);
        ctx.run(Viewport::new(vec2(400.0, 300.0), 1.0), 0.0, [], |ctx| {
            crate::run(ctx, |ui| out = f.take().map(|f| f(ui)).or(out.take()));
        });
        out.expect("a frame")
    }

    #[test]
    fn the_widest_line_of_all_names_counts() {
        in_window(|ui| {
            let style = medium(13.0);
            let mut names = vec!["short"; 1000];
            names[700] = "one\na much longer line\ntwo";
            let wide = ui.layout_text("a much longer line", &style, None).size.x;
            assert_eq!(widest(ui, names, &style), wide);
            assert_eq!(widest(ui, [], &style), 0.0);
        });
    }

    #[test]
    fn a_very_long_name_ends_in_dots_like_a_long_one() {
        in_window(|ui| {
            let style = medium(13.0);
            let [long, longer] =
                [300, 90_000].map(|n| one_line(ui, &"é ".repeat(n), &style, 200.0));
            assert!(long.is_shortened() && longer.is_shortened());
            assert_eq!((long.size, long.glyphs.len()), (longer.size, longer.glyphs.len()));
            assert!(longer.size.x <= 200.0);
        });
    }
}
