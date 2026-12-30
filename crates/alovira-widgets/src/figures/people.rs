//! Who works for whom.

use std::collections::{HashMap, HashSet};

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Corners, Icon, Id, Rect, Response, Sense, Ui, Vec2, Widget, rect, vec2};

use crate::scroll::Scroll;
use crate::util::{Text, changed, fade, medium, offer_hand, one_line, semibold};

/// The people of a company, or anything else where each has one above it, from the top down. A click chooses
/// one, and the small button below hides and shows all under it.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::OrgChart;
///
/// fn team(ui: &mut Ui, chosen: &mut Option<usize>) {
///     // Name, what they do, and the place in the list of the one above them.
///     let people = [
///         ("Malee", "Owner", None),
///         ("Somchai", "Kitchen", Some(0)),
///         ("Nok", "Shop", Some(0)),
///         ("Lek", "Baker", Some(1)),
///     ];
///     ui.add(OrgChart::new("Team", &people, chosen));
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct OrgChart<'a, S> {
    name: Text<'a>,
    people: &'a [(S, S, Option<usize>)],
    chosen: &'a mut Option<usize>,
    card: Vec2,
}

const GAP: f32 = 16.0;
/// Room between a card and those below it.
const DOWN: f32 = 40.0;

/// Where everybody is.
#[derive(Debug, Default, PartialEq)]
struct Plan {
    /// Middle and level of those that are shown, in the order from the top.
    places: Vec<(usize, f32, usize)>,
    below: Vec<Vec<usize>>,
    width: f32,
    levels: usize,
}

impl Plan {
    fn new(above: &[Option<usize>], folded: &HashSet<usize>, wide: f32) -> Self {
        let n = above.len();
        let mut below = vec![Vec::new(); n];
        let mut tops = Vec::new();
        for (i, up) in above.iter().enumerate() {
            match up.filter(|up| *up < n && *up != i) {
                Some(up) => below[up].push(i),
                None => tops.push(i),
            }
        }
        // From the top, level by level. Those that go round in a circle have no top, so the first of them
        // becomes one.
        let mut seen = vec![false; n];
        let mut order: Vec<(usize, usize)> = Vec::with_capacity(n);
        let mut next = 0;
        let mut waiting = 0;
        for i in &tops {
            seen[*i] = true;
        }
        order.extend(tops.iter().map(|i| (*i, 0)));
        loop {
            while next < order.len() {
                let (i, level) = order[next];
                below[i].retain(|b| !std::mem::replace(&mut seen[*b], true));
                order.extend(below[i].iter().map(|b| (*b, level + 1)));
                next += 1;
            }
            while waiting < n && seen[waiting] {
                waiting += 1;
            }
            if waiting == n {
                break;
            }
            seen[waiting] = true;
            tops.push(waiting);
            order.push((waiting, 0));
        }
        let shown = |i: usize| if folded.contains(&i) { &[][..] } else { &below[i][..] };
        let mut widths = vec![0f32; n];
        for (i, _) in order.iter().rev() {
            let all: f32 = shown(*i).iter().map(|b| widths[*b] + GAP).sum();
            widths[*i] = wide.max(all - GAP);
        }
        // Each lies over the middle of those below it.
        let mut out = Self::default();
        let mut line: Vec<(usize, f32, usize)> = Vec::new();
        let mut left = 0.0;
        for i in tops {
            line.push((i, left, 0));
            left += widths[i] + GAP;
        }
        out.width = (left - GAP).max(0.0);
        let mut next = 0;
        while next < line.len() {
            let (i, left, level) = line[next];
            let below = shown(i);
            let taken: f32 = below.iter().map(|b| widths[*b] + GAP).sum::<f32>() - GAP;
            let mut x = left + 0.5 * (widths[i] - taken);
            for b in below {
                line.push((*b, x, level + 1));
                x += widths[*b] + GAP;
            }
            out.places.push((i, left + 0.5 * widths[i], level));
            out.levels = out.levels.max(level + 1);
            next += 1;
        }
        out.below = below;
        out
    }
}

impl<'a, S: AsRef<str>> OrgChart<'a, S> {
    /// Each has a name, a line below it that may be empty, and the place in the list of the one above.
    pub fn new(
        name: impl Into<Text<'a>>,
        people: &'a [(S, S, Option<usize>)],
        chosen: &'a mut Option<usize>,
    ) -> Self {
        Self { name: name.into(), people, chosen, card: vec2(148.0, 56.0) }
    }

    /// Width of a card in points.
    pub fn card_width(mut self, width: f32) -> Self {
        self.card.x = width.max(60.0);
        self
    }
}

/// Size of the button that hides those below.
const FOLD: f32 = 20.0;

/// The button at the lower edge of a card.
struct Fold {
    id: Id,
    place: Rect,
    /// Whether those below are hidden.
    closed: bool,
}

impl Fold {
    fn is_clicked(&self, ui: &mut Ui, name: &str) -> bool {
        let r = ui.interact(self.id, self.place, Sense::Click);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let words = ui.ctx.theme.words;
        let word = if self.closed { words.unfold } else { words.fold };
        ui.describe(|| {
            let node = AccessNode::new(self.id, Role::Button, self.place, format!("{word} {name}"));
            node.expanded(!self.closed)
        });
        r.clicked
    }

    fn draw(&self, ui: &mut Ui, below: usize) {
        // It lies on the edge of the card, so nothing may shine through.
        let ground = ui.ctx.theme.accent;
        let ink = ground.contrasting();
        ui.painter().fill(self.place, Corners::Capsule, ground);
        if self.closed {
            let count = ui.layout_text(&below.to_string(), &semibold(11.0), None);
            ui.painter().text_centered(self.place, &count, ink, 1.0);
        } else {
            ui.painter().icon(self.place.center(), 12.0, Icon::Minus, ink);
        }
        ui.focus_ring(self.id, self.place, Corners::Capsule);
    }
}

/// Draws the lines from each card to those below it.
fn draw_lines(
    ui: &mut Ui,
    plan: &Plan,
    folded: &HashSet<usize>,
    middles: &[f32],
    top: impl Fn(usize) -> f32,
    tall: f32,
) {
    let (ppp, line) = (ui.ctx.pixels_per_point(), ui.surface.strong_fill());
    for (i, _, level) in plan.places.iter().filter(|p| !folded.contains(&p.0)) {
        let below = &plan.below[*i];
        let Some((first, last)) = below.first().zip(below.last()) else { continue };
        let (x, y) = (middles[*i], top(*level) + tall);
        let bend = y + 0.5 * DOWN + 4.0;
        let mut painter = ui.painter();
        painter.fill(rect(x - 0.75, y, 1.5, bend - y).snap(ppp), 0.0, line);
        let (from, to) = (middles[*first].min(x), middles[*last].max(x));
        painter.fill(rect(from - 0.75, bend, to - from + 1.5, 1.5).snap(ppp), 0.0, line);
        for b in below {
            let down = rect(middles[*b] - 0.75, bend, 1.5, y + DOWN - bend);
            painter.fill(down.snap(ppp), 0.0, line);
        }
    }
}

fn draw_card(
    ui: &mut Ui,
    id: Id,
    place: Rect,
    (name, more): (&str, &str),
    (on, hovered): (bool, bool),
) {
    let hover = fade(ui.ctx, id.with("hover"), hovered);
    let corners = ui.ctx.theme.corners(14.0, place.size());
    let (s, accent) = (ui.surface, ui.ctx.theme.accent);
    let mut painter = ui.painter();
    painter.fill(place, corners, s.fill().fade(1.0 + 0.6 * hover));
    if on {
        painter.fill(place, corners, accent.fade(0.14));
        painter.stroke(place, corners, 2.0, accent);
    }
    let room = place.width() - 20.0;
    let name = one_line(ui, name, &semibold(13.5), room);
    let more = (!more.is_empty()).then(|| one_line(ui, more, &medium(11.5), room));
    let both = name.size.y + more.as_ref().map_or(0.0, |m| m.size.y);
    let y = place.center().y - 0.5 * both;
    let x = |wide: f32| place.center().x - 0.5 * wide;
    ui.painter().text(vec2(x(name.size.x), y), &name, s.text());
    if let Some(more) = more {
        let at = vec2(x(more.size.x), y + name.size.y);
        ui.painter().text(at, &more, s.secondary());
    }
    ui.focus_ring(id, place, corners);
}

/// Something for each person that stays the same when others come and go: the name, and which of those with
/// that name it is.
fn keys<'n>(names: impl Iterator<Item = &'n str>) -> Vec<Id> {
    let mut many: HashMap<&str, usize> = HashMap::new();
    let key = |name| {
        let nth = many.entry(name).or_default();
        *nth += 1;
        Id::new((name, *nth))
    };
    names.map(key).collect()
}

/// Scrolls when the room changes from a width, so that the middle stays where it is. Where there is no room for
/// all, it begins with the one at the top.
fn keep_middle(ui: &mut Ui, scroll: &Scroll, plan: &Plan, before: Option<f32>, size: Vec2) {
    let middle = match before {
        None => plan.places.first().map(|p| p.1),
        Some(wide) if wide >= plan.width => Some(0.5 * plan.width),
        Some(wide) => Some(scroll.offset(ui).x + 0.5 * wide),
    };
    if let Some(x) = middle {
        let most = (plan.width - size.x).max(0.0);
        let to = vec2((x - 0.5 * size.x).clamp(0.0, most), 0.0);
        scroll.scroll_in(ui, vec2(plan.width.max(size.x), size.y), to);
    }
}

impl<S: AsRef<str>> OrgChart<'_, S> {
    /// The card of a person, with the button for the `below` ones under it. Returns whether that was
    /// clicked.
    fn show_person(
        &mut self,
        ui: &mut Ui,
        id: Id,
        i: usize,
        place: Rect,
        (below, closed): (usize, bool),
    ) -> bool {
        let r = ui.interact(id, place, Sense::Click);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let on = *self.chosen == Some(i);
        if r.clicked {
            *self.chosen = if on { None } else { Some(i) };
        }
        let (name, more, _) = &self.people[i];
        let (name, more) = (name.as_ref(), more.as_ref());
        ui.describe(|| AccessNode::new(id, Role::Button, place, name).value(more).selected(on));
        let edge = vec2(place.center().x, place.max.y);
        let button = Rect::from_center_size(edge, Vec2::splat(FOLD));
        let fold = Fold { id: id.with("fold"), place: button, closed };
        let turns = below > 0 && fold.is_clicked(ui, name);
        // Many that are far away take no time.
        if ui.clip().intersects(place.expand(FOLD)) {
            draw_card(ui, id, place, (name, more), (on, r.hovered));
            if below > 0 {
                fold.draw(ui, below);
            }
        }
        turns
    }
}

impl<S: AsRef<str>> Widget for OrgChart<'_, S> {
    /// The response tells whether another one was chosen.
    fn show(mut self, ui: &mut Ui) -> Response {
        let id = ui.name(("org chart", &*self.name));
        let keys = keys(self.people.iter().map(|p| p.0.as_ref()));
        let mut kept: HashSet<Id> = ui.ctx.take(id).unwrap_or_default();
        let folded = keys.iter().enumerate().filter(|(_, key)| kept.contains(*key));
        let folded: HashSet<usize> = folded.map(|(i, _)| i).collect();
        let above: Vec<_> = self.people.iter().map(|p| p.2).collect();
        let plan = Plan::new(&above, &folded, self.card.x);
        let card = self.card;
        let tall = plan.levels as f32 * (card.y + DOWN) - DOWN + 0.5 * FOLD + 4.0;
        let size = vec2(ui.available_width().max(1.0), tall.max(1.0));
        let width_id = id.with("width");
        let before_width: Option<f32> = ui.ctx.try_get(width_id);
        ui.ctx.set(width_id, size.x);
        let r = ui.allocate_response(id, size, Sense::Hover);
        ui.describe(|| AccessNode::new(id, Role::Group, r.rect, &*self.name));
        let before = *self.chosen;
        let mut turned = None;
        ui.at(id.with("chart"), r.rect, |ui| {
            let scroll = Scroll::horizontal().id(id).height(size.y);
            if before_width != Some(size.x) {
                keep_middle(ui, &scroll, &plan, before_width, size);
            }
            scroll.show(ui, |ui| {
                let wide = plan.width.max(size.x);
                let all = ui.allocate(vec2(wide, size.y));
                let start = all.min + vec2(0.5 * (wide - plan.width), 0.0);
                let top = |level: usize| start.y + level as f32 * (card.y + DOWN);
                let mut middles = vec![0.0; self.people.len()];
                plan.places.iter().for_each(|(i, x, _)| middles[*i] = start.x + x);
                draw_lines(ui, &plan, &folded, &middles, top, card.y);
                for (i, _, level) in &plan.places {
                    let i = *i;
                    let place = rect(middles[i] - 0.5 * card.x, top(*level), card.x, card.y);
                    let below = plan.below[i].len();
                    let closed = folded.contains(&i);
                    if self.show_person(ui, id.with(keys[i]), i, place, (below, closed)) {
                        turned = Some(i);
                    }
                }
            });
        });
        if let Some(i) = turned {
            if !kept.remove(&keys[i]) {
                kept.insert(keys[i]);
            }
            ui.ctx.request_repaint();
        }
        ui.ctx.set(id, kept);
        let new = *self.chosen != before;
        changed(r, new)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everybody_lies_over_the_middle_of_those_below() {
        let above = [None, Some(0), Some(0), Some(1), Some(1)];
        let plan = Plan::new(&above, &HashSet::new(), 100.0);
        let x = |i| plan.places.iter().find(|p| p.0 == i).map(|p| (p.1, p.2));
        assert_eq!((plan.levels, plan.width), (3, 2.0 * 100.0 + GAP + GAP + 100.0));
        assert_eq!((x(3), x(4)), (Some((50.0, 2)), Some((166.0, 2))));
        assert_eq!((x(1), x(2)), (Some((108.0, 1)), Some((282.0, 1))));
        let plan = Plan::new(&above, &HashSet::from([0]), 100.0);
        assert_eq!((plan.places.len(), plan.width), (1, 100.0));
    }

    #[test]
    fn circles_and_wrong_places_are_shown_once() {
        for above in [vec![Some(1), Some(0)], vec![Some(0)], vec![Some(9), Some(0)], vec![]] {
            let plan = Plan::new(&above, &HashSet::new(), 100.0);
            assert_eq!(plan.places.len(), above.len(), "{above:?}");
        }
        // Deeper than any stack.
        let deep: Vec<_> = (0..200_000usize).map(|i| i.checked_sub(1)).collect();
        assert_eq!(Plan::new(&deep, &HashSet::new(), 10.0).levels, 200_000);
    }
}
