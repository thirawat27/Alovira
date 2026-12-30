//! A field in which names are suggested after a sign.

use alovira_core::{Response, Ui, Widget};

use super::{List, find};
use crate::field::{TextField, caret_of, put_caret};
use crate::palette::Keys;
use crate::popup::popup_beside;
use crate::search::Found;
use crate::util::Text;

/// A field for a text in which others are named. After an `@`, it suggests names, and writes the one that is
/// chosen.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::MentionField;
///
/// fn comment(ui: &mut Ui, text: &mut String) {
///     let people = ["Ada", "Grace", "Linus"];
///     ui.add(MentionField::new("Comment", text, &people).rows(3));
///     for name in MentionField::named(text, '@', &people) {
///         println!("tell {}", people[name]);
///     }
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct MentionField<'a, S> {
    hint: Text<'a>,
    text: &'a mut String,
    names: &'a [S],
    sign: char,
    rows: usize,
    width: Option<f32>,
}

/// Where the name begins that is written at `caret`, behind the sign.
fn begun(text: &str, sign: char, caret: usize) -> Option<usize> {
    const LONGEST: usize = 40;
    let before = text.get(..caret)?;
    let at = before.rfind(sign)?;
    let from = at + sign.len_utf8();
    let word = &before[from..];
    // In an address of email it stands behind a letter.
    let alone = before[..at].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
    let short = word.chars().count() <= LONGEST && !word.contains('\n');
    // A name may have a space in it, but none at its start.
    (alone && short && !word.starts_with(' ')).then_some(from)
}

impl<'a, S: AsRef<str>> MentionField<'a, S> {
    /// A field with a hint that shows while it is empty.
    pub fn new(hint: impl Into<Text<'a>>, text: &'a mut String, names: &'a [S]) -> Self {
        Self { hint: hint.into(), text, names, sign: '@', rows: 1, width: None }
    }

    /// Another sign than `@`, such as `#` for tags.
    pub fn sign(mut self, sign: char) -> Self {
        self.sign = sign;
        self
    }

    /// Several lines of text, of which this many are seen.
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows;
        self
    }

    /// Width in points. Otherwise it fills the space, up to 420.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// The indices of the names that a text has behind the sign, in the order of `names`.
    pub fn named(text: &str, sign: char, names: &[S]) -> Vec<usize> {
        let mut found = Vec::new();
        for (at, _) in text.match_indices(sign) {
            if begun(text, sign, at + sign.len_utf8()).is_none() {
                continue;
            }
            let rest = &text[at + sign.len_utf8()..];
            // The longest one that fits, as one name may be the start of another.
            let fits = |n: &str| {
                let after = rest.strip_prefix(n);
                !n.is_empty() && after.is_some_and(|r| !r.starts_with(char::is_alphanumeric))
            };
            let all = names.iter().enumerate().map(|(i, n)| (i, n.as_ref()));
            if let Some((i, _)) = all.filter(|(_, n)| fits(n)).max_by_key(|(_, n)| n.len()) {
                found.push(i);
            }
        }
        found.sort_unstable();
        found.dedup();
        found
    }
}

impl<S: AsRef<str>> Widget for MentionField<'_, S> {
    /// `changed` tells that something was typed or a name was taken.
    fn show(self, ui: &mut Ui) -> Response {
        const WIDTH: f32 = 260.0;
        let id = ui.name(("mention", &*self.hint));
        let popup = id.with("popup");
        let (mut list, mut search): (List, Found) = ui.ctx.take(id).unwrap_or_default();
        let keys = if ui.ctx.is_open(popup) { Keys::take(ui) } else { Keys::default() };
        let mut field = TextField::new(&*self.hint, self.text).rows(self.rows);
        if let Some(width) = self.width {
            field = field.width(width);
        }
        let mut r = ui.add(field);
        let caret = caret_of(ui, r.id);
        let from = begun(self.text, self.sign, caret);
        let mut found: &[usize] = &[];
        if let Some(from) = from.filter(|_| r.changed || ui.ctx.is_open(popup)) {
            find(&mut search, self.names, &self.text[from..caret]);
            found = &search.places;
        }
        if r.changed {
            list.active = 0;
            ui.ctx.set_open(popup, !found.is_empty());
        }
        let gone = ui.ctx.focus().is_some_and(|f| f != r.id);
        if keys.escape || gone || found.is_empty() {
            ui.ctx.set_open(popup, false);
        }
        let count = found.len();
        list.active = list.active.min(count.saturating_sub(1));
        let entered = found.get(list.active).copied().filter(|_| keys.enter);
        let width = r.rect.width().min(WIDTH);
        let shown = popup_beside(ui, popup, r.rect, width, |ui| {
            list.step(ui, keys.steps, count);
            if count == 0 { None } else { list.show(ui, self.names, found, |_| false, false) }
        });
        if let Some((i, from)) = shown.flatten().or(entered).zip(from) {
            let name = self.names[i].as_ref();
            let (before, after) = (&self.text[..from], &self.text[caret..]);
            // The next word begins behind a space.
            let space = if after.starts_with(' ') { "" } else { " " };
            let text = format!("{before}{name}{space}{after}");
            let end = from + name.len() + 1;
            TextField::new("", self.text).rewrite(ui, r.id, &text);
            put_caret(ui, r.id, end);
            r.changed = true;
            ui.ctx.set_open(popup, false);
            ui.ctx.set_focus(Some(r.id));
            ui.ctx.request_repaint();
        }
        ui.ctx.set(id, (list, search));
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_begins_behind_the_sign() {
        assert_eq!(begun("hi @ma", '@', 6), Some(4));
        assert_eq!(begun("@", '@', 1), Some(1));
        assert_eq!(begun("me@home", '@', 7), None, "an address");
        assert_eq!(begun("@ ma", '@', 4), None);
        assert_eq!(begun("@a\nb", '@', 4), None);
        assert_eq!(begun("no", '@', 2), None);
    }

    #[test]
    fn the_longest_name_counts() {
        let names = ["Ann", "Ann Lee", "Zoë"];
        assert_eq!(MentionField::named("@Ann Lee and @Zoë", '@', &names), [1, 2]);
        assert_eq!(MentionField::named("@Ann, @Ann", '@', &names), [0]);
        assert!(MentionField::named("@Anna x@Ann", '@', &names).is_empty());
    }
}
