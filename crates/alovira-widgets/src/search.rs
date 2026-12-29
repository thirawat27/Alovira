//! Finding what fits to what the user types.

use alovira_core::Id;

/// How well something fits whose letters are only there in their order, with others between them.
pub(crate) const LOOSE: usize = 4;

/// How well a text fits to a word, where less is better. `more` are further words that find it.
fn rank(word: &str, label: &str, more: &str) -> Option<usize> {
    if label.starts_with(word) {
        return Some(0);
    }
    if label.split(|c: char| !c.is_alphanumeric()).any(|w| w.starts_with(word)) {
        return Some(1);
    }
    if label.contains(word) {
        return Some(2);
    }
    if more.contains(word) {
        return Some(3);
    }
    let mut letters = label.chars();
    word.chars().all(|c| letters.any(|l| l == c)).then_some(LOOSE)
}

/// What was found in a list.
#[derive(Clone, Default)]
pub(crate) struct Found {
    /// Places in the list, the best ones first.
    pub(crate) places: Vec<usize>,
    /// What was searched for, and in what.
    of: Option<Id>,
}

impl Found {
    /// Searches a list. `texts` are the label of an item and further words that find it, and
    /// `loosest` is the last rank that still counts. Everything fits to nothing.
    ///
    /// Call it in every frame. A long list takes a while, so it is only searched again when
    /// something in it or the query is different.
    pub(crate) fn search<'t, T>(
        &mut self,
        items: &'t [T],
        query: &str,
        texts: impl Fn(&'t T) -> (&'t str, &'t str),
        loosest: usize,
    ) {
        let query = query.to_lowercase();
        let words: Vec<&str> = query.split_whitespace().collect();
        if words.is_empty() {
            // It is still there from the last frame, unless something was searched for since then.
            if self.of.take().is_some() || self.places.len() != items.len() {
                self.places = (0..items.len()).collect();
            }
            return;
        }
        let of = items.iter().fold(Id::new(&query), |id, item| id.with(texts(item)));
        if self.of.replace(of) == Some(of) {
            return;
        }
        let fits = |(i, item): (usize, &'t T)| {
            let (label, more) = texts(item);
            let (label, more) = (label.to_lowercase(), more.to_lowercase());
            let ranks = words.iter().map(|w| rank(w, &label, &more).filter(|r| *r <= loosest));
            Some((ranks.sum::<Option<usize>>()?, i))
        };
        let mut found: Vec<_> = items.iter().enumerate().filter_map(fits).collect();
        found.sort_unstable();
        self.places = found.into_iter().map(|(_, i)| i).collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find(items: &[(&str, &str)], query: &str, loosest: usize) -> Vec<usize> {
        let mut found = Found::default();
        found.search(items, query, |i| *i, loosest);
        found.places
    }

    #[test]
    fn options_are_found_by_the_start_of_their_words_first() {
        let options = ["New York", "York", "Newark", "กรุงเทพ", "Oslo"].map(|o| (o, ""));
        let find = |query| find(&options, query, LOOSE - 1);
        assert_eq!(find(""), [0, 1, 2, 3, 4]);
        assert_eq!(find("york"), [1, 0]);
        assert_eq!(find("ark"), [2]);
        assert_eq!(find("เทพ"), [3]);
        assert!(find("nyk").is_empty(), "letters far apart do not count");
    }

    #[test]
    fn the_best_fit_comes_first() {
        let items = [
            ("Open folder", ""),
            ("Reopen", ""),
            ("Save and open", ""),
            ("Dark mode", "night โหมดมืด"),
            ("บันทึกไฟล์", ""),
        ];
        let find = |query| find(&items, query, LOOSE);
        assert_eq!(find("open"), [0, 2, 1]);
        assert_eq!(find("  "), [0, 1, 2, 3, 4], "everything keeps its order");
        assert_eq!(find("opfd"), [0], "letters with others between them");
        assert_eq!(find("OPEN save"), [2]);
        assert_eq!(find("มืด"), [3]);
        assert_eq!(find("ไฟล์"), [4]);
        assert!(find("xyz").is_empty());
    }

    #[test]
    fn a_list_is_searched_again_only_when_something_changes() {
        let mut items = vec!["Oslo", "Berlin", "Bern"];
        let mut found = Found::default();
        let mut search = |items: &[&'static str], query: &str| {
            found.search(items, query, |i| (*i, ""), LOOSE - 1);
            // What is empty the next time was not searched for.
            std::mem::take(&mut found.places)
        };
        assert_eq!(search(&items, "ber"), [1, 2]);
        assert_eq!(search(&items, "ber"), [0; 0]);
        assert_eq!(search(&items, "bern"), [2], "another word");
        items[0] = "Bernau";
        assert_eq!(search(&items, "bern"), [0, 2], "another option");
        items.push("Bernburg");
        assert_eq!(search(&items, "bern"), [0, 2, 3], "one more");
        assert_eq!(search(&items, ""), [0, 1, 2, 3]);
        assert_eq!(search(&items, "bern"), [0, 2, 3]);
    }

    #[test]
    fn everything_is_found_again_after_a_search() {
        let mut found = Found::default();
        let mut search = |items: &[&'static str], query: &str| {
            found.search(items, query, |i| (*i, ""), LOOSE);
            found.places.clone()
        };
        // As many as there are, but in another order.
        assert_eq!(search(&["Reopen", "Open"], "open"), [1, 0]);
        assert_eq!(search(&["Reopen", "Open"], ""), [0, 1]);
        assert_eq!(search(&["Reopen", "Open"], " "), [0, 1], "still there");
        assert_eq!(search(&["Reopen", "Open", "Close"], ""), [0, 1, 2], "one more");
        assert_eq!(search(&["Reopen"], ""), [0], "fewer");
        assert!(search(&[], "").is_empty());
    }
}
