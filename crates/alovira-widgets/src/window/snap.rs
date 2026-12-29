//! What a window that is dragged snaps to.

use alovira_core::{Id, Rect, Ui, Vec2, vec2};

/// Places of the windows in the last frame, for others to snap to.
#[derive(Clone, Default)]
struct Neighbors(Vec<(Id, Rect, u64)>);

/// Tells other windows where this one is, or that it is gone.
pub(super) fn note_place(ui: &mut Ui, id: Id, place: Option<Rect>) {
    let (key, frame) = (neighbors(), ui.ctx.frame());
    let mut all = ui.ctx.try_get::<Neighbors>(key).unwrap_or_default();
    all.0.retain(|(i, _, seen)| *i != id && seen + 1 >= frame);
    all.0.extend(place.map(|r| (id, r, frame)));
    ui.ctx.set(key, all);
}

fn neighbors() -> Id {
    Id::new("windows to snap to")
}

/// Lines that the edges of a dragged window stick to: for its left, right, top and bottom edge.
pub(super) struct Targets([Vec<f32>; 4]);

pub(super) const GAP: f32 = 12.0;

pub(super) fn targets(ui: &mut Ui, id: Id, screen: Rect) -> Vec<(Rect, Targets)> {
    let inside = screen.shrink(GAP);
    let sides =
        Targets([vec![inside.min.x], vec![inside.max.x], vec![inside.min.y], vec![inside.max.y]]);
    let mut all = vec![(Rect::EVERYTHING, sides)];
    let others = ui.ctx.try_get::<Neighbors>(neighbors()).unwrap_or_default();
    all.extend(others.0.iter().filter(|o| o.0 != id).map(|(_, r, _)| {
        let lines = Targets([
            vec![r.min.x, r.max.x + GAP],
            vec![r.max.x, r.min.x - GAP],
            vec![r.min.y, r.max.y + GAP],
            vec![r.max.y, r.min.y - GAP],
        ]);
        // Windows that are far away do not matter.
        (r.expand(2.0 * GAP), lines)
    }));
    all
}

/// How far a window has to move to the closest lines within reach.
pub(super) fn snap(r: Rect, targets: &[(Rect, Targets)]) -> Vec2 {
    const REACH: f32 = 10.0;
    let closest = |edges: [f32; 2], first: usize| {
        targets
            .iter()
            .filter(|(near, _)| near.intersects(r))
            .flat_map(|(_, t)| {
                let of = move |i: usize| t.0[first + i].iter().map(move |line| line - edges[i]);
                of(0).chain(of(1))
            })
            .filter(|d| d.abs() <= REACH)
            .min_by(|a, b| a.abs().total_cmp(&b.abs()))
            .unwrap_or(0.0)
    };
    vec2(closest([r.min.x, r.max.x], 0), closest([r.min.y, r.max.y], 2))
}

#[cfg(test)]
mod tests {
    use super::*;
    use alovira_core::rect;

    #[test]
    fn only_close_lines_attract() {
        let line = |x: f32| (Rect::EVERYTHING, Targets([vec![x], vec![], vec![], vec![]]));
        let r = rect(100.0, 0.0, 50.0, 50.0);
        assert_eq!(snap(r, &[line(93.0), line(104.0)]), vec2(4.0, 0.0));
        assert_eq!(snap(r, &[line(80.0)]), Vec2::ZERO);
    }
}
