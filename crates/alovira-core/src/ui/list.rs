//! Lists whose items come, go and change places with motion.

use std::hash::Hash;

use super::{Direction, Ui};
use crate::geometry::{Rect, Vec2};
use crate::id::{Id, IdMap};
use crate::paint::{Draw, Limits, Mask, Op};
use crate::spring::{Motion, Spring, SpringVec2};

/// Space opens and closes without overshoot, or the items below would shake.
const GROW: Motion = Motion::new(0.32, 1.0);
const MOVE: Motion = Motion::new(0.38, 0.86);

#[derive(Default)]
struct State {
    /// From the first to the last, with those that are on their way out.
    rows: Vec<Row>,
    frame: u64,
}

struct Row {
    key: Id,
    /// How much of its space it takes, 0 to 1.
    grown: Spring,
    /// Distance from its place while it changes places.
    offset: SpringVec2,
    /// Place relative to the list, without the offset.
    place: f32,
    size: Vec2,
    /// It is not in the list any more.
    leaves: bool,
    /// What it looked like in the last frame, and where that was drawn.
    picture: Vec<Drawn>,
    drawn_at: Vec2,
}

impl Row {
    /// Draws what is left of one that is gone.
    fn draw_leaving(&self, ui: &mut Ui, min: Vec2) {
        ui.faded(self.opacity(), |ui| {
            for d in &self.picture {
                d.draw(ui, min - self.drawn_at);
            }
        });
    }

    /// Shows its item, and remembers what that looks like.
    fn show(&mut self, ui: &mut Ui, min: Vec2, show: impl FnOnce(&mut Ui)) {
        let from = ui.ctx.draw_list().draws.len();
        let area = Rect::from_min_max(min, ui.area.max.max(min));
        let (direction, height) = (ui.direction, ui.row_height);
        let limits = ui.faded(self.opacity(), |ui| {
            self.size = ui.nested_alike(self.key, area, direction, height, show).1;
            ui.limits.clone()
        });
        let list = ui.ctx.draw_list();
        self.picture.clear();
        let drawn = list.draws.get(from..).unwrap_or_default();
        self.picture.extend(drawn.iter().map(|d| Drawn::new(d, &list.masks, &limits)));
        self.drawn_at = min;
    }

    /// Gives it another place, to which it glides if the rows are in another order.
    fn put(&mut self, place: f32, reordered: bool, direction: Direction) {
        if reordered && self.place.is_finite() {
            let jump = direction.vec2(self.place - place, 0.0);
            self.offset.x.value += jump.x;
            self.offset.y.value += jump.y;
        }
        self.place = place;
    }

    fn opacity(&self) -> f32 {
        let t = ((self.grown.value - 0.3) / 0.7).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }
}

/// A drawing, without what limited the whole list.
struct Drawn {
    op: Op,
    /// Only what was clipped more than the list.
    clip: Option<Rect>,
    masks: Vec<Mask>,
    opacity: f32,
}

impl Drawn {
    fn new(d: &Draw, all: &[Mask], limits: &Limits) -> Self {
        let (from, to) = (d.masks.0 as usize + limits.masks.len(), d.masks.1 as usize);
        Self {
            op: d.op.clone(),
            clip: (d.clip != limits.clip).then_some(d.clip),
            masks: all.get(from..to).unwrap_or_default().to_vec(),
            opacity: d.opacity / limits.opacity.max(1e-6),
        }
    }

    fn draw(&self, ui: &mut Ui, by: Vec2) {
        let mut painter = ui.painter().faded(self.opacity);
        if let Some(clip) = self.clip {
            painter = painter.clipped(clip.translate(by));
        }
        for m in &self.masks {
            painter = painter.masked(Mask { outline: m.outline.translate(by), ..*m });
        }
        painter.add(self.op.clone().translate(by));
    }
}

/// Puts rows that are gone behind the row that was before them.
fn merge(old: Vec<Row>, live: &[Id]) -> Vec<Row> {
    let mut there: IdMap<Id, Option<Row>> = live.iter().map(|k| (*k, None)).collect();
    // The rows that follow one that is still there, and those before all of them.
    let mut gone: IdMap<Id, Vec<Row>> = IdMap::default();
    let mut first = Vec::new();
    let mut last = None;
    for mut row in old {
        if let Some(slot) = there.get_mut(&row.key) {
            last = Some(row.key);
            row.leaves = false;
            *slot = Some(row);
        } else {
            row.leaves = true;
            match last {
                Some(key) => gone.entry(key).or_default().push(row),
                None => first.push(row),
            }
        }
    }
    for key in live {
        first.push(there.get_mut(key).and_then(Option::take).unwrap_or(Row {
            key: *key,
            grown: Spring::new(0.0),
            offset: SpringVec2::default(),
            place: f32::NAN,
            size: Vec2::ZERO,
            leaves: false,
            picture: Vec::new(),
            drawn_at: Vec2::ZERO,
        }));
        first.extend(gone.remove(key).unwrap_or_default());
    }
    first
}

impl Ui<'_> {
    /// Goes on behind a list that began at `origin` and takes the length `at`. Its rows reach to
    /// `end`. Returns to where the list itself does.
    fn close_list(&mut self, origin: Vec2, at: f32, mut end: Vec2) -> Vec2 {
        let along = |v: f32| self.direction.vec2(v, 0.0);
        // Without the gap after the last one, and closed as far as those that go have closed.
        let last = origin + along((at - self.spacing).max(0.0));
        match self.direction {
            Direction::Down => end.y = last.y,
            Direction::Right => end.x = last.x,
        }
        self.cursor = origin + along(at);
        self.used = self.used.max(end);
        self.first = false;
        end
    }

    /// Shows a list whose items make room and appear when they are new, fade and close the gap
    /// when they are gone, and glide when they change places. Change the list however you like:
    /// what an item looked like last is all that is needed to let it go.
    ///
    /// Each item needs a key of its own that stays the same, not its index. Items go below each
    /// other, or side by side in a [`Ui::row`]. Nothing moves the first time the list is shown.
    ///
    /// ```
    /// use alovira_core::{Color, TextStyle, Ui};
    ///
    /// struct Song { id: u32, name: String }
    ///
    /// fn songs(ui: &mut Ui, songs: &mut Vec<Song>) {
    ///     ui.list("songs", songs.iter_mut(), |song| song.id, |ui, song| {
    ///         ui.text(&song.name, &TextStyle::new(14.0), Color::BLACK);
    ///     });
    /// }
    /// ```
    ///
    /// Every item is laid out in every frame, so use `Scroll::show_items`, a table or a tree for
    /// thousands of them.
    pub fn list<T, K: Hash>(
        &mut self,
        name: impl Hash,
        items: impl IntoIterator<Item = T>,
        key: impl Fn(&T) -> K,
        mut show: impl FnMut(&mut Ui, T),
    ) -> Rect {
        let id = self.name(("list", Id::new(name)));
        let items: Vec<T> = items.into_iter().collect();
        let keys = unique(items.iter().map(|item| id.with(key(item))));
        let (frame, dt) = (self.ctx.frame(), self.ctx.dt());
        // A list that was not there has nothing that could move.
        let old = self.ctx.take::<State>(id).filter(|s| s.frame + 1 >= frame);
        let new = old.is_none();
        let old = old.map_or(Vec::new(), |s| s.rows);
        let before: Vec<Id> = old.iter().filter(|r| !r.leaves).map(|r| r.key).collect();
        let mut rows = merge(old, &keys);
        // Rows that move because others grow or shrink do so smoothly already. Only a change of
        // the order lets them jump.
        let reordered = kept(&before, &keys) != kept(&keys, &before);

        let (grow, glide) = (self.ctx.motion(GROW), self.ctx.motion(MOVE));
        let (origin, direction) = (self.cursor, self.direction);
        let along = |v: f32| direction.vec2(v, 0.0);
        let mut items = items.into_iter();
        let (mut at, mut end, mut moving) = (0.0, origin, false);
        rows.retain_mut(|row| {
            let goal = if row.leaves { 0.0 } else { 1.0 };
            if new {
                row.grown = Spring::new(goal);
            }
            let changing = row.grown.step(goal, grow, dt);
            if row.leaves && !changing && row.grown.value <= 0.0 {
                return false;
            }
            moving |= changing;
            row.put(at, reordered, direction);
            moving |= row.offset.step(Vec2::ZERO, glide, dt);
            let min = origin + along(at) + row.offset.value();
            if row.leaves {
                row.draw_leaving(self, min);
            } else if let Some(item) = items.next() {
                row.show(self, min, |ui| show(ui, item));
                end = end.max(origin + along(at) + row.size);
            }
            at += (direction.along(row.size) + self.spacing) * row.grown.value.clamp(0.0, 1.0);
            true
        });
        if moving {
            self.ctx.request_repaint();
        }
        if !rows.is_empty() {
            end = self.close_list(origin, at, end);
        }
        self.ctx.set(id, State { rows, frame });
        Rect::from_min_max(origin, end)
    }

    /// Shows widgets while a condition is true. They make room and appear when it turns true, and
    /// fade and close the gap when it turns false.
    pub fn reveal<R>(
        &mut self,
        name: impl Hash,
        open: bool,
        f: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R> {
        let (mut f, mut result) = (Some(f), None);
        let show = |ui: &mut Ui, ()| result = f.take().map(|f| f(ui));
        self.list(("reveal", Id::new(name)), open.then_some(()), |()| 0, show);
        result
    }
}

/// Tells keys that are there more than once apart by their order.
fn unique(keys: impl Iterator<Item = Id>) -> Vec<Id> {
    let mut used = IdMap::<Id, u32>::default();
    let tell_apart = |key: Id| {
        let n = used.entry(key).or_insert(0);
        *n += 1;
        if *n == 1 { key } else { key.with(*n) }
    };
    keys.map(tell_apart).collect()
}

/// The keys in one list that are in another one as well.
fn kept(keys: &[Id], other: &[Id]) -> Vec<Id> {
    let other: IdMap<Id, ()> = other.iter().map(|k| (*k, ())).collect();
    keys.iter().filter(|k| other.contains_key(k)).copied().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::Color;
    use crate::context::{Context, FrameOutput, Repaint, Sense, Viewport};
    use crate::geometry::vec2;
    use crate::input::Event;
    use crate::text::TextEngine;

    struct Bench {
        ctx: Context,
        frame: u32,
        places: Vec<(u32, Rect)>,
        below: Rect,
        clicked: Vec<u32>,
    }

    const SIZE: Vec2 = vec2(50.0, 20.0);

    impl Bench {
        fn new() -> Self {
            Self {
                ctx: Context::new(TextEngine::from_fonts([])),
                frame: 0,
                places: Vec::new(),
                below: Rect::ZERO,
                clicked: Vec::new(),
            }
        }

        fn frame(&mut self, events: &[Event], mut f: impl FnMut(&mut Ui)) -> FrameOutput {
            self.frame += 1;
            let view = Viewport::new(vec2(400.0, 300.0), 1.0);
            let time = f64::from(self.frame) / 60.0;
            self.ctx.run(view, time, events.iter().cloned(), |ctx| Ui::root(ctx, &mut f))
        }

        fn show(&mut self, items: &[u32], events: &[Event]) -> FrameOutput {
            let (mut places, mut below) = (Vec::new(), Rect::ZERO);
            let mut clicked = Vec::new();
            let out = self.frame(events, |ui| {
                places.clear();
                ui.list(
                    "items",
                    items,
                    |i| **i,
                    |ui, i| {
                        let id = ui.name("box");
                        let r = ui.allocate_response(id, SIZE, Sense::Click);
                        ui.painter().fill(r.rect, 0.0, Color::RED);
                        places.push((*i, r.rect));
                        if r.clicked() {
                            clicked.push(*i);
                        }
                    },
                );
                below = ui.allocate(SIZE);
            });
            self.clicked.extend(clicked);
            (self.places, self.below) = (places, below);
            out
        }

        /// Shows them until nothing moves.
        fn settle(&mut self, items: &[u32]) -> usize {
            (1..300).find(|_| self.show(items, &[]).repaint == Repaint::Wait).expect("it rests")
        }

        fn tops(&self) -> Vec<f32> {
            self.places.iter().map(|(_, r)| r.min.y).collect()
        }
    }

    #[test]
    fn nothing_moves_the_first_time() {
        let mut b = Bench::new();
        let out = b.show(&[1, 2, 3], &[]);
        assert_eq!((b.tops(), b.below.min.y), (vec![0.0, 30.0, 60.0], 90.0));
        assert_eq!(out.repaint, Repaint::Wait);
        assert!(out.draws.draws.iter().all(|d| d.opacity == 1.0));
    }

    #[test]
    fn a_new_item_makes_room() {
        let mut b = Bench::new();
        b.settle(&[1, 3]);
        b.show(&[1, 2, 3], &[]);
        assert!(b.tops()[2] < 40.0, "{:?}", b.tops());
        let mut last = b.below.min.y;
        for _ in 0..12 {
            b.show(&[1, 2, 3], &[]);
            assert!(b.below.min.y >= last, "it never goes back");
            last = b.below.min.y;
        }
        b.settle(&[1, 2, 3]);
        assert_eq!((b.tops(), b.below.min.y), (vec![0.0, 30.0, 60.0], 90.0));
    }

    #[test]
    fn an_item_that_is_gone_fades_and_closes_its_gap() {
        let mut b = Bench::new();
        b.settle(&[1, 2, 3]);
        let mut last = (b.below.min.y, 1.0);
        let mut faded = 0;
        for i in 0..60 {
            let out = b.show(&[1, 3], &[]);
            assert_eq!(b.places.len(), 2, "it is not asked for any more");
            let middle: Vec<_> = out.draws.draws.iter().filter(|d| d.opacity < 1.0).collect();
            if let [d] = middle[..] {
                faded += 1;
                assert_eq!(d.op.reach().center().y, 40.0, "it stays where it was");
                assert!(d.opacity <= last.1);
                last.1 = d.opacity;
            }
            assert!(b.below.min.y <= last.0 && (i > 0 || b.below.min.y > 75.0));
            last.0 = b.below.min.y;
        }
        assert!(faded > 5, "{faded}");
        assert_eq!(b.tops(), [0.0, 30.0]);
        assert_eq!(b.below.min.y, 60.0);
        assert_eq!(b.show(&[1, 3], &[]).draws.draws.len(), 2);
    }

    #[test]
    fn the_last_item_leaves_no_gap_behind() {
        let mut b = Bench::new();
        b.settle(&[1]);
        b.show(&[], &[]);
        assert!(b.below.min.y > 20.0);
        b.settle(&[]);
        assert_eq!(b.below.min.y, 0.0);
        b.settle(&[4]);
        assert_eq!(b.below.min.y, 30.0);
    }

    #[test]
    fn items_glide_when_they_change_places() {
        let mut b = Bench::new();
        b.settle(&[1, 2, 3]);
        b.show(&[3, 1, 2], &[]);
        let tops = b.tops();
        assert!(tops[0] > 40.0 && tops[1] < 20.0 && tops[2] < 50.0, "{tops:?}");
        assert_eq!(b.below.min.y, 90.0, "what lies below stays");
        b.settle(&[3, 1, 2]);
        assert_eq!(b.tops(), [0.0, 30.0, 60.0]);
    }

    #[test]
    fn everything_at_once_ends_in_the_right_place() {
        let mut b = Bench::new();
        b.settle(&[1, 2, 3, 4, 5]);
        for items in [&[5, 6, 1, 7][..], &[1, 2, 3], &[], &[3, 9, 1], &[9, 3, 3, 3], &[2, 3]] {
            for _ in 0..5 {
                b.show(items, &[]);
                assert_eq!(b.places.iter().map(|p| p.0).collect::<Vec<_>>(), items);
            }
        }
        b.settle(&[2, 3]);
        assert_eq!((b.tops(), b.below.min.y), (vec![0.0, 30.0], 60.0));
    }

    #[test]
    fn an_item_that_comes_back_turns_around() {
        let mut b = Bench::new();
        b.settle(&[1, 2]);
        for _ in 0..8 {
            b.show(&[1], &[]);
        }
        let half = b.below.min.y;
        assert!(half > 35.0 && half < 55.0, "{half}");
        b.show(&[1, 2], &[]);
        assert!((b.below.min.y - half).abs() < 6.0, "no jump from {half} to {}", b.below.min.y);
        b.settle(&[1, 2]);
        assert_eq!(b.below.min.y, 60.0);
    }

    #[test]
    fn only_items_that_are_there_can_be_clicked() {
        let mut b = Bench::new();
        b.settle(&[1, 2]);
        b.show(&[2], &[Event::PointerMoved(vec2(5.0, 5.0))]);
        b.show(&[2], &[Event::PointerDown]);
        b.show(&[2], &[Event::PointerUp]);
        assert_eq!(b.clicked, [0; 0], "the first is on its way out");
        b.settle(&[2]);
        b.show(&[2], &[Event::PointerDown]);
        b.show(&[2], &[Event::PointerUp]);
        assert_eq!(b.clicked, [2]);
    }

    #[test]
    fn a_list_that_was_away_starts_anew() {
        let mut b = Bench::new();
        b.settle(&[1, 2]);
        for _ in 0..3 {
            b.frame(&[], |_| {});
        }
        assert_eq!(b.show(&[2, 3], &[]).repaint, Repaint::Wait);
        assert_eq!(b.below.min.y, 60.0);
    }

    #[test]
    fn a_picture_keeps_its_own_limits_and_follows_those_of_the_list() {
        use crate::geometry::{Insets, rect};
        use crate::paint::Outline;
        let mut b = Bench::new();
        let mask =
            |r| Mask { outline: Outline::new(r, 0.0), feather: Insets::from(1.0), outside: false };
        let mut show = |items: &[u32], window: Rect| {
            b.frame(&[], |ui| {
                ui.clipped(window, |ui| {
                    ui.masked(mask(window), |ui| {
                        ui.list(
                            "items",
                            items,
                            |i| **i,
                            |ui, _| {
                                let r = ui.allocate(SIZE);
                                ui.clipped(r.expand(-4.0), |ui| {
                                    ui.masked(mask(r), |ui| ui.painter().fill(r, 0.0, Color::RED));
                                });
                            },
                        );
                    });
                });
            })
        };
        let (large, small) = (rect(0.0, 0.0, 300.0, 200.0), rect(0.0, 0.0, 300.0, 40.0));
        show(&[1, 2], large);
        // The first goes, so the second moves up, and then goes as well.
        for _ in 0..6 {
            show(&[2], large);
        }
        let out = show(&[], small);
        let last = out.draws.draws.last().expect("it is still there");
        let place = last.op.reach().expand(-1.0);
        assert!(place.min.y > 0.0 && place.min.y < 30.0, "{place:?}");
        assert_eq!(last.clip, place.expand(-4.0).intersect(small));
        let masks = &out.draws.masks[last.masks.0 as usize..last.masks.1 as usize];
        assert_eq!(masks, [mask(small), mask(place)]);
    }

    #[test]
    fn goes_sideways_in_a_row() {
        let mut b = Bench::new();
        let (mut places, mut after) = (Vec::new(), Rect::ZERO);
        let mut show = |items: &[u32]| {
            b.frame(&[], |ui| {
                ui.row(|ui| {
                    places.clear();
                    ui.list("items", items, |i| **i, |ui, _| places.push(ui.allocate(SIZE)));
                    after = ui.allocate(SIZE);
                });
            });
            (places.iter().map(|r| r.min.x).collect::<Vec<_>>(), after.min.x)
        };
        assert_eq!(show(&[1, 2]), (vec![0.0, 60.0], 120.0));
        let (_, x) = show(&[2]);
        assert!(x > 90.0 && x < 120.0, "{x}");
        for _ in 0..100 {
            show(&[2]);
        }
        assert_eq!(show(&[2]), (vec![0.0], 60.0));
    }

    #[test]
    fn a_revealed_part_runs_only_while_it_is_open() {
        let mut b = Bench::new();
        let mut show = |open: bool| {
            let (mut result, mut below) = (None, Rect::ZERO);
            b.frame(&[], |ui| {
                result = ui.reveal("more", open, |ui| ui.allocate(SIZE).max.y);
                below = ui.allocate(SIZE);
            });
            (result.is_some(), below.min.y)
        };
        assert_eq!(show(false), (false, 0.0));
        let (runs, y) = show(true);
        assert!(runs && y < 10.0, "{y}");
        for _ in 0..100 {
            show(true);
        }
        assert_eq!(show(true), (true, 30.0));
        let (runs, y) = show(false);
        assert!(!runs && y > 20.0, "{y}");
    }
}
