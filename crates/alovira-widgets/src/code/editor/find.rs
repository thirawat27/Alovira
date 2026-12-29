//! Finds and replaces words in code.

use std::ops::Range;

use alovira_core::{Icon, Id, Rect, Ui, vec2};

use super::{CodeEditor, State};
use crate::button::Button;
use crate::field::TextField;
use crate::tooltip::tooltip;
use crate::util::medium;
use crate::widgets::ResponseExt;

/// More places than this are not looked for.
const MOST: usize = 20_000;

/// The bar with what is looked for.
#[derive(Clone, Debug, Default)]
pub(super) struct Find {
    pub(super) words: String,
    pub(super) with: String,
    pub(super) case: bool,
    /// Whether it also replaces.
    pub(super) replaces: bool,
    /// The field gets the focus in the next frame.
    pub(super) wants_focus: bool,
    /// Whether one of its fields has the focus.
    pub(super) focused: bool,
    /// Where the words are, and what that was found for.
    found: Vec<Range<usize>>,
    known: Option<(String, String, bool)>,
}

/// What the user asked for in the bar.
enum Ask {
    Go(bool),
    Replace,
    ReplaceAll,
    Close,
}

/// How long the words are at the start of a text, if they are there. Letters may become more or fewer
/// when they get small.
fn starts_with(text: &str, words: &[char], case: bool) -> Option<usize> {
    let mut left = words.iter();
    for (i, c) in text.char_indices() {
        if left.as_slice().is_empty() {
            return Some(i);
        }
        if case {
            if left.next() != Some(&c) {
                return None;
            }
        } else if !c.to_lowercase().all(|c| left.next() == Some(&c)) {
            return None;
        }
    }
    left.as_slice().is_empty().then_some(text.len())
}

fn all(text: &str, words: &str, case: bool) -> Vec<Range<usize>> {
    let words: Vec<char> =
        if case { words.chars().collect() } else { words.to_lowercase().chars().collect() };
    let (mut found, mut at) = (Vec::new(), 0);
    while !words.is_empty() && at < text.len() && found.len() < MOST {
        let Some(c) = text[at..].chars().next() else { break };
        match starts_with(&text[at..], &words, case) {
            Some(len) => {
                found.push(at..at + len);
                at += len;
            }
            None => at += c.len_utf8(),
        }
    }
    found
}

impl Find {
    /// Looks again if something changed, and returns all places.
    pub(super) fn places(&mut self, text: &str) -> &[Range<usize>] {
        let same =
            |k: &(String, String, bool)| k.0 == text && k.1 == self.words && k.2 == self.case;
        if !self.known.as_ref().is_some_and(same) {
            self.found = all(text, &self.words, self.case);
            self.known = Some((text.into(), self.words.clone(), self.case));
        }
        &self.found
    }
}

impl CodeEditor<'_> {
    /// Height of the bar.
    pub(super) fn find_height(&self, ui: &Ui, s: &State) -> f32 {
        let row = ui.ctx.theme.control_height + 8.0;
        s.find.as_ref().map_or(0.0, |f| if f.replaces { 2.0 * row } else { row })
    }

    /// Selects the next place, or the one before.
    fn go_to_found(&self, s: &mut State, on: bool) {
        let Some(find) = &mut s.find else { return };
        let chosen = s.editor.selection();
        let places = find.places(self.text);
        let next = if on {
            places.iter().find(|p| {
                p.start >= chosen.end.max(chosen.start + 1)
                    || p.start >= chosen.end && chosen.is_empty()
            })
        } else {
            places.iter().rev().find(|p| p.end <= chosen.start)
        };
        // Around the ends of the text.
        let next = next.or(if on { places.first() } else { places.last() });
        if let Some(place) = next.cloned() {
            (s.editor.anchor, s.editor.caret) = (place.start, place.end);
            s.follow = true;
        }
    }

    fn replace_found(&mut self, s: &mut State, all: bool, time: f64) {
        let Some(find) = &mut s.find else { return };
        let with = find.with.clone();
        let places = find.places(self.text).to_vec();
        if all {
            let (Some(first), Some(last)) = (places.first(), places.last()) else { return };
            // One step, so that one undo takes it back.
            let (mut new, mut at) = (String::new(), first.start);
            for p in &places {
                new.push_str(&self.text[at..p.start]);
                new.push_str(&with);
                at = p.end;
            }
            s.editor.replace(self.text, first.start..last.end, &new, time);
        } else {
            let chosen = s.editor.selection();
            if places.contains(&chosen) {
                s.editor.replace(self.text, chosen, &with, time);
            }
            self.go_to_found(s, true);
        }
        s.follow = true;
    }

    /// Shows the bar, and does what the user asks for there.
    pub(super) fn show_find(&mut self, ui: &mut Ui, id: Id, s: &mut State, bar: Rect) {
        let Some(mut find) = s.find.take() else { return };
        let (words, writes) = (ui.ctx.theme.words, !self.read_only);
        let time = ui.ctx.time();
        let mut ask = None;
        if find.focused && ui.ctx.take_escape() {
            ask = Some(Ask::Close);
        }
        let row = ui.ctx.theme.control_height;
        let small = 0.8 * row;
        let gap = 6.0;
        // What stands behind the field gets as much as it needs, and the field the rest.
        let width = bar.width() - 16.0;
        let narrow = width < 420.0;
        let buttons = 3.0 * (small + gap) + 44.0;
        let count = if narrow { 0.0 } else { 84.0 };
        let field = (width - buttons - count).max(60.0);
        let line = |i: f32| {
            let min = bar.min + vec2(8.0, 6.0 + i * (row + 8.0));
            Rect::from_min_size(min, vec2(width, row))
        };
        let before = (find.words.clone(), find.case);
        let mut focused = false;
        ui.at(id.with("find"), line(0.0), |ui| {
            ui.row(|ui| {
                ui.spacing = gap;
                let r = ui.add(TextField::new(words.search, &mut find.words).search().width(field));
                if std::mem::take(&mut find.wants_focus) {
                    ui.ctx.set_focus(Some(r.id));
                }
                if r.submitted(ui) {
                    ask = Some(Ask::Go(!ui.ctx.input.modifiers.shift));
                    ui.ctx.set_focus(Some(r.id));
                }
                focused |= ui.ctx.focus() == Some(r.id);
                if count > 0.0 {
                    let chosen = s.editor.selection();
                    let places = find.places(self.text);
                    let at = places.iter().position(|p| *p == chosen);
                    let text = match (places.len(), at) {
                        _ if find.words.is_empty() => String::new(),
                        (0, _) => words.nothing_found.into(),
                        (many, Some(at)) => format!("{} / {many}", at + 1),
                        (many, None) => many.to_string(),
                    };
                    let ink = ui.surface.secondary();
                    let layout = ui.layout_text(&text, &medium(12.0).max_lines(1), Some(count));
                    let place = ui.allocate(vec2(count - gap, row));
                    let y = place.center().y - 0.5 * layout.size.y;
                    ui.painter().text(vec2(place.min.x, y), &layout, ink);
                }
                for (icon, name, asks) in [
                    (Icon::ArrowUp, words.find_previous, Ask::Go(false)),
                    (Icon::ArrowDown, words.find_next, Ask::Go(true)),
                ] {
                    let r = ui.add(Button::icon_only(icon).plain().small().name(name));
                    tooltip(ui, &r, name);
                    if r.clicked {
                        ask = Some(asks);
                    }
                }
                let case = Button::new("Aa").plain().small().selected(find.case);
                let r = ui.add(case.name(words.match_case).width(44.0));
                tooltip(ui, &r, words.match_case);
                find.case ^= r.clicked;
                let r = ui.add(Button::icon_only(Icon::Close).plain().small().name(words.close));
                if r.clicked {
                    ask = Some(Ask::Close);
                }
            });
        });
        if find.replaces && writes {
            ui.at(id.with("replace"), line(1.0), |ui| {
                ui.row(|ui| {
                    ui.spacing = gap;
                    let r = ui.add(TextField::new(words.replace_with, &mut find.with).width(field));
                    if r.submitted(ui) {
                        ask = Some(Ask::Replace);
                        ui.ctx.set_focus(Some(r.id));
                    }
                    focused |= ui.ctx.focus() == Some(r.id);
                    let room = width - field - 2.0 * gap;
                    let one = Button::new(words.replace).small().width(0.4 * room);
                    if ui.add(one).clicked {
                        ask = Some(Ask::Replace);
                    }
                    let every = Button::new(words.replace_all).small().width(0.6 * room);
                    if ui.add(every).clicked {
                        ask = Some(Ask::ReplaceAll);
                    }
                });
            });
        }
        find.focused = focused;
        let changed = before != (find.words.clone(), find.case);
        s.find = Some(find);
        if changed {
            // From where the user is, and not on to the next one with every letter.
            s.editor.caret = s.editor.selection().start;
            s.editor.anchor = s.editor.caret;
            self.go_to_found(s, true);
        }
        match ask {
            Some(Ask::Go(on)) => self.go_to_found(s, on),
            Some(Ask::Replace) => self.replace_found(s, false, time),
            Some(Ask::ReplaceAll) => self.replace_found(s, true, time),
            Some(Ask::Close) => {
                s.find = None;
                ui.ctx.set_focus(Some(id));
            }
            None if !changed => return,
            None => {}
        }
        ui.ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn places(text: &str, words: &str, case: bool) -> Vec<(usize, usize)> {
        all(text, words, case).into_iter().map(|p| (p.start, p.end)).collect()
    }

    #[test]
    fn words_are_found_in_any_script() {
        assert_eq!(places("ab AB ab", "ab", false), [(0, 2), (3, 5), (6, 8)]);
        assert_eq!(places("ab AB ab", "ab", true), [(0, 2), (6, 8)]);
        assert_eq!(places("aaa", "aa", false), [(0, 2)], "they do not overlap");
        assert_eq!(places("ข้าวขาว", "ขาว", false), [("ข้าว".len(), "ข้าวขาว".len())]);
        // This letter gets longer when it is small.
        assert_eq!(places("İx", "i̇x", false), [(0, 3)]);
        assert!(all("abc", "", false).is_empty() && all("", "a", false).is_empty());
        assert!(all("ab", "abc", false).is_empty());
    }
}
