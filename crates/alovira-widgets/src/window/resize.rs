//! The edges of a window that can be pulled.

use alovira_core::{Cursor, Id, Rect, Sense, Ui, Vec2, vec2};

use super::State;

/// Lets the user pull the sides and corners. Returns whether one of them is held.
pub(super) fn resize(ui: &mut Ui, id: Id, s: &mut State, least: Vec2, screen: Rect) -> bool {
    const REACH: f32 = 5.0;
    const CORNER: f32 = 16.0;
    let r = Rect::from_min_size(s.min, vec2(s.width, s.open_height(screen)));
    let (a, b) = (r.min, r.max);
    let side = |x0, y0, x1, y1| Rect::from_min_max(vec2(x0, y0), vec2(x1, y1));
    // Which edges move: -1 is the left or upper one, 1 the right or lower one.
    let grips = [
        (vec2(-1.0, 0.0), side(a.x - REACH, a.y, a.x + REACH, b.y), Cursor::ResizeHorizontal),
        (vec2(1.0, 0.0), side(b.x - REACH, a.y, b.x + REACH, b.y), Cursor::ResizeHorizontal),
        (vec2(0.0, 1.0), side(a.x, b.y - REACH, b.x, b.y + REACH), Cursor::ResizeVertical),
        (
            vec2(-1.0, 1.0),
            Rect::from_center_size(vec2(a.x + 5.0, b.y - 5.0), Vec2::splat(CORNER)),
            Cursor::ResizeAntiDiagonal,
        ),
        (
            vec2(1.0, 1.0),
            Rect::from_center_size(vec2(b.x - 5.0, b.y - 5.0), Vec2::splat(CORNER)),
            Cursor::ResizeDiagonal,
        ),
    ];
    let mut pulled = false;
    for (i, (way, place, cursor)) in grips.into_iter().enumerate() {
        let grip = ui.interact(id.with(("grip", i)), place, Sense::Drag);
        if grip.hovered || grip.held {
            ui.ctx.set_cursor(cursor);
        }
        let Some(p) = grip.pointer.filter(|_| grip.held) else { continue };
        pulled = true;
        let edge = vec2(if way.x < 0.0 { a.x } else { b.x }, b.y);
        if grip.pressed {
            s.grab = p - edge;
        }
        let to = (p - s.grab).max(screen.min).min(screen.max);
        if way.x > 0.0 {
            s.width = (to.x - a.x).max(least.x);
        } else if way.x < 0.0 {
            s.width = (b.x - to.x).max(least.x);
            s.min.x = b.x - s.width;
        }
        if way.y > 0.0 {
            s.height = (to.y - a.y).max(least.y);
            s.fixed = true;
        }
    }
    pulled
}
