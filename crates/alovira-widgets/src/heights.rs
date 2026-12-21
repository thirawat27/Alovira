//! Places of the items of a long list, of which most were never seen.

use std::collections::HashMap;
use std::ops::Range;

use alovira_core::Id;

/// Heights of all items. The ones that were not laid out yet count with a guess.
#[derive(Default)]
pub(crate) struct Heights {
    keys: Vec<Id>,
    /// `None` until the item was laid out.
    known: Vec<Option<f32>>,
    /// Sums of heights: the one at `i` is about the `lowest bit of i + 1` items up to `i`. It
    /// tells and changes places in a few steps. Numbers this large need more than an `f32`.
    sums: Vec<f64>,
    guess: f32,
    spacing: f32,
    /// The first item that was visible, which stays where it is when others change.
    pub anchor: usize,
    /// How many were visible.
    pub visible: usize,
}

impl Heights {
    pub fn len(&self) -> usize {
        self.keys.len()
    }

    /// Follows the items of the program. Returns by how much the first visible one moved.
    pub fn update(
        &mut self,
        count: usize,
        (guess, spacing): (f32, f32),
        key: impl Fn(usize) -> Id,
    ) -> f64 {
        let guess = if guess.is_finite() { guess.max(1.0) } else { 1.0 };
        let before = self.top(self.anchor);
        if (guess, spacing) != (self.guess, self.spacing) {
            (self.guess, self.spacing) = (guess, spacing);
            self.add_up();
        }
        let n = self.keys.len();
        let same = |i: usize| self.keys.get(i).is_none_or(|k| *k == key(i));
        let seen = self.anchor..(self.anchor + self.visible).min(n);
        // Most of the time items are only added at the end, and nothing has to be sorted out.
        if count >= n && (n == 0 || same(0) && same(n - 1)) && seen.clone().all(same) {
            for i in n..count {
                self.push(key(i), None);
            }
            return self.top(self.anchor) - before;
        }
        let old = std::mem::take(&mut self.keys);
        let known = std::mem::take(&mut self.known);
        self.keys = (0..count).map(key).collect();
        let places: HashMap<Id, usize> =
            self.keys.iter().enumerate().map(|(i, k)| (*k, i)).rev().collect();
        self.known = vec![None; count];
        for (k, height) in old.iter().zip(&known) {
            if let Some(i) = places.get(k) {
                self.known[*i] = *height;
            }
        }
        // Where the first of the visible ones that are left was, and where it is now.
        let kept = seen.clone().find_map(|i| Some((i, *places.get(&old[i])?)));
        let was = kept.map_or(0.0, |(i, _)| {
            let height = |i: usize| f64::from(known[i].unwrap_or(guess) + spacing);
            before + (seen.start..i).map(height).sum::<f64>()
        });
        self.add_up();
        let Some((_, now)) = kept else {
            self.anchor = self.anchor.min(count.saturating_sub(1));
            return 0.0;
        };
        self.anchor = now;
        self.top(now) - was
    }

    /// Distance of an item from the first one.
    pub fn top(&self, i: usize) -> f64 {
        let i = i.min(self.sums.len());
        let (mut sum, mut at) = (0.0, i);
        while at > 0 {
            sum += self.sums[at - 1];
            at &= at - 1;
        }
        sum + i as f64 * f64::from(self.spacing)
    }

    /// Height of all items.
    pub fn total(&self) -> f64 {
        if self.keys.is_empty() { 0.0 } else { self.top(self.len()) - f64::from(self.spacing) }
    }

    pub fn height(&self, i: usize) -> f32 {
        self.known[i].unwrap_or(self.guess)
    }

    /// The item at a distance from the first one, or the last one that starts before it.
    pub fn at(&self, distance: f64) -> usize {
        let n = self.sums.len();
        let (mut i, mut sum) = (0, 0.0);
        let mut step = if n == 0 { 0 } else { 1 << n.ilog2() };
        while step > 0 {
            if let Some(more) = self.sums.get(i + step - 1) {
                let next = sum + more + step as f64 * f64::from(self.spacing);
                if next <= distance {
                    (i, sum) = (i + step, next);
                }
            }
            step /= 2;
        }
        i.min(n.saturating_sub(1))
    }

    /// Notes the height of an item that was laid out. Returns by how much it changed.
    pub fn measured(&mut self, i: usize, key: Id, height: f32) -> f64 {
        let change = f64::from(height) - f64::from(self.height(i));
        (self.keys[i], self.known[i]) = (key, Some(height));
        if change != 0.0 {
            let mut at = i + 1;
            while at <= self.sums.len() {
                self.sums[at - 1] += change;
                at += at & at.wrapping_neg();
            }
        }
        change
    }

    /// Whether an item is among those.
    pub fn is_anchor_in(&self, items: &Range<usize>) -> bool {
        self.visible > 0 && items.contains(&self.anchor)
    }

    fn push(&mut self, key: Id, known: Option<f32>) {
        self.keys.push(key);
        self.known.push(known);
        self.add_sum();
    }

    /// Adds the sum of the next item, which has the sums of those before it.
    fn add_sum(&mut self) {
        let at = self.sums.len() + 1;
        let mut sum = f64::from(self.height(at - 1));
        let mut k = 1;
        while k < at & at.wrapping_neg() {
            sum += self.sums[at - k - 1];
            k *= 2;
        }
        self.sums.push(sum);
    }

    fn add_up(&mut self) {
        self.sums.clear();
        (0..self.keys.len()).for_each(|_| self.add_sum());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(i: usize) -> Id {
        Id::new("item").with(i)
    }

    fn heights(count: usize) -> Heights {
        let mut h = Heights::default();
        h.update(count, (10.0, 2.0), id);
        h
    }

    #[test]
    fn places_are_the_sums_of_the_heights() {
        let mut h = heights(0);
        assert_eq!((h.total(), h.at(5.0), h.top(3)), (0.0, 0, 0.0));
        // Some are added at once and some later, and each has another height.
        for count in [1, 2, 7, 64, 65, 200] {
            h.update(count, (10.0, 2.0), id);
        }
        let of = |i: usize| (i * 37 % 23) as f32;
        for i in (0..200).rev().step_by(3) {
            assert_eq!(h.measured(i, id(i), of(i)), f64::from(of(i)) - 10.0);
        }
        let mut top = 0.0;
        for i in 0..200 {
            assert_eq!(h.top(i), top, "{i}");
            assert_eq!(h.at(top), i);
            assert_eq!(h.at(top + f64::from(h.height(i)) + 1.9), i);
            top += f64::from(h.height(i)) + 2.0;
        }
        assert_eq!(h.total(), top - 2.0);
        assert_eq!((h.at(-5.0), h.at(1e12)), (0, 199));
    }

    #[test]
    fn heights_stay_with_their_items() {
        let mut h = heights(100);
        for i in 0..100 {
            h.measured(i, id(i), i as f32);
        }
        (h.anchor, h.visible) = (50, 5);
        // Three new ones at the start.
        let moved = h.update(103, (10.0, 2.0), |i| if i < 3 { id(1000 + i) } else { id(i - 3) });
        assert_eq!((moved, h.anchor), (36.0, 53));
        assert_eq!((h.height(0), h.height(53)), (10.0, 50.0));
        // They go, with ten more and the first two that are visible.
        let left: Vec<usize> = (10..100).filter(|i| *i != 50 && *i != 51).collect();
        let place = h.top(55);
        let moved = h.update(left.len(), (10.0, 2.0), |i| id(left[i]));
        assert_eq!((left[h.anchor], h.height(h.anchor)), (52, 52.0));
        assert_eq!(moved, h.top(h.anchor) - place);
        // Nothing that was visible is left.
        assert_eq!(h.update(4, (10.0, 2.0), |i| id(2000 + i)), 0.0);
        assert_eq!((h.len(), h.total(), h.anchor), (4, 46.0, 3));
        assert_eq!(h.update(0, (10.0, 2.0), id), 0.0);
        assert_eq!((h.len(), h.anchor), (0, 0));
    }

    #[test]
    fn guesses_may_change_and_be_nonsense() {
        let mut h = heights(10);
        h.measured(0, id(0), 30.0);
        h.update(10, (20.0, 0.0), id);
        assert_eq!(h.total(), 30.0 + 9.0 * 20.0);
        for guess in [f32::NAN, f32::INFINITY, -4.0, 0.0] {
            h.update(10, (guess, 0.0), id);
            assert_eq!(h.total(), 39.0, "{guess}");
        }
    }
}
