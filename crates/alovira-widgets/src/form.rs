//! Fields that are checked together.

use std::collections::BTreeSet;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Id, Rect, Response, Ui, vec2};
use unicode_segmentation::UnicodeSegmentation;

use crate::button::Button;
use crate::field::TextField;
use crate::util::{Text, readable, semibold};
use crate::widgets::ResponseExt;

/// What a text of a [`Form`] has to be like. An empty text only breaks [`Rule::Needed`] and
/// [`Rule::Must`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Rule<'a> {
    /// It must not be empty. The field gets a star.
    Needed,
    /// At least this many letters.
    Least(usize),
    /// At most this many letters.
    Most(usize),
    /// An address such as `somchai@example.org`. Whether it exists only a message to it tells.
    Email,
    /// A number, from the first one to the second.
    Between(f64, f64),
    /// Anything else. The text tells what is wrong when this is false, such as after a server said that
    /// a name is taken.
    Must(bool, &'a str),
}

/// Letters as people count them.
fn letters(text: &str) -> usize {
    text.graphemes(true).count()
}

fn is_email(text: &str) -> bool {
    let Some((name, place)) = text.rsplit_once('@') else { return false };
    let fine = |part: &str| {
        !part.is_empty()
            && !part.starts_with('.')
            && !part.ends_with('.')
            && !part.contains("..")
            && !part.contains(|c: char| c.is_whitespace() || c.is_control() || c == '@')
    };
    fine(name) && fine(place) && place.contains('.')
}

impl Rule<'_> {
    /// What is wrong with a text, if anything is.
    fn problem(&self, text: &str, words: &alovira_core::Words) -> Option<String> {
        let empty = text.trim().is_empty();
        let count = |words: &str, n: usize| words.replace("{}", &n.to_string());
        match *self {
            Self::Must(right, what) => (!right).then(|| what.into()),
            Self::Needed => empty.then(|| words.needed.into()),
            _ if empty => None,
            Self::Least(n) => (letters(text) < n).then(|| count(words.too_short, n)),
            Self::Most(n) => (letters(text) > n).then(|| count(words.too_long, n)),
            Self::Email => (!is_email(text.trim())).then(|| words.no_email.into()),
            Self::Between(from, to) => {
                let number = crate::entry::read(text);
                let limits = || words.out_of_range.replacen("{}", &from.to_string(), 1);
                let limits = || limits().replacen("{}", &to.to_string(), 1);
                (!number.is_some_and(|n| (from..=to).contains(&n))).then(limits)
            }
        }
    }
}

/// Fields with labels that are checked together. What is wrong shows once a field was left, or when
/// the user tries to send the form, which only works when all of it is right. The first field with a
/// mistake gets the focus then.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Form, Rule, TextField, Widgets};
///
/// #[derive(Default)]
/// struct Person {
///     name: String,
///     email: String,
///     agrees: bool,
/// }
///
/// fn sign_up(ui: &mut Ui, p: &mut Person) -> bool {
///     Form::new("Sign up").show(ui, |form| {
///         form.text("Name", TextField::new("", &mut p.name), &[Rule::Needed, Rule::Most(60)]);
///         let email = TextField::new("you@example.org", &mut p.email);
///         form.text("Email", email, &[Rule::Needed, Rule::Email]);
///         let missing = if p.agrees { "" } else { "Please agree to the rules" };
///         form.other("", missing, |ui| ui.checkbox("I agree to the rules", &mut p.agrees));
///         form.submit("Create account")
///     })
/// }
/// ```
///
/// A program that gets the data still has to check it again on its own side.
#[derive(Clone, Debug)]
#[must_use = "it only appears with `show`"]
pub struct Form<'a> {
    name: Text<'a>,
}

#[derive(Clone, Debug, Default)]
struct State {
    /// Fields that were left once.
    left: BTreeSet<Id>,
    /// Those that were left while the pointer is down. What is wrong shows when that is let go, or a
    /// button below would move away from the pointer.
    leaving: BTreeSet<Id>,
    /// The field with the focus in the last frame.
    focus: Option<Id>,
    /// The user tried to send it.
    tried: bool,
}

/// What is in a [`Form`]. Other widgets are shown between the fields with [`Fields::ui`].
#[non_exhaustive]
pub struct Fields<'f, 'c> {
    /// For widgets that are not checked.
    pub ui: &'f mut Ui<'c>,
    id: Id,
    state: State,
    focus: Option<Id>,
    /// The first field with a mistake.
    wrong: Option<Id>,
    /// Enter was pressed in a field.
    entered: bool,
}

impl<'a> Form<'a> {
    /// A form. Screen readers read its name.
    pub fn new(name: impl Into<Text<'a>>) -> Self {
        Self { name: name.into() }
    }

    /// Shows the fields.
    pub fn show<R>(self, ui: &mut Ui, fields: impl FnOnce(&mut Fields<'_, '_>) -> R) -> R {
        let id = ui.name(("form", &*self.name));
        let mut state: State = ui.ctx.take(id).unwrap_or_default();
        if !ui.ctx.input.down && !ui.ctx.input.released {
            state.left.append(&mut state.leaving);
        }
        let start = ui.cursor();
        let width = ui.available_width();
        let mut f = Fields { ui, id, state, focus: None, wrong: None, entered: false };
        let inner = fields(&mut f);
        let Fields { ui, mut state, focus, .. } = f;
        state.focus = focus;
        ui.ctx.set(id, state);
        let place = Rect::from_min_max(start, vec2(start.x + width, ui.cursor().y));
        ui.describe(|| AccessNode::new(id, Role::Group, place, &*self.name));
        inner
    }
}

impl Fields<'_, '_> {
    /// Whether to show what is wrong with a field yet.
    fn is_known(&self, id: Id) -> bool {
        self.state.tried || self.state.left.contains(&id)
    }

    /// Follows a field that has the focus or lost it, and notes a mistake.
    fn note(&mut self, r: &Response, wrong: bool) {
        if wrong {
            self.wrong = self.wrong.or(Some(r.id));
        }
        if r.focused {
            self.focus = Some(r.id);
        } else if self.state.focus == Some(r.id) {
            self.state.leaving.insert(r.id);
            self.ui.ctx.request_repaint();
        }
    }

    fn label(&mut self, name: &str, needed: bool) {
        if name.is_empty() {
            return;
        }
        let ui = &mut *self.ui;
        let style = semibold(ui.ctx.theme.body_size - 1.0);
        let text = ui.layout_text(name, &style, Some(ui.available_width()));
        let spacing = std::mem::replace(&mut ui.spacing, 6.0);
        let place = ui.allocate(text.size);
        ui.spacing = spacing;
        let ink = ui.surface.text();
        ui.painter().text(place.min, &text, ink);
        if needed {
            let star = ui.layout_text("*", &style, None);
            let ink = readable(ui, ui.ctx.theme.danger);
            let end = text.caret(text.text().len());
            ui.painter().text(place.min + vec2(end.min.x + 4.0, end.min.y), &star, ink);
        }
    }

    /// A text field below its name. What is wrong stands below it.
    pub fn text(&mut self, name: &str, field: TextField<'_>, rules: &[Rule<'_>]) -> Response {
        self.label(name, rules.contains(&Rule::Needed));
        let words = self.ui.ctx.theme.words;
        // The field has its identity from the name, also before it is shown.
        let key = self.id.with(("field", name));
        let known = self.ui.ctx.try_get::<Id>(key).is_some_and(|id| self.is_known(id));
        let problem = rules.iter().find_map(|r| r.problem(field.content(), words));
        let mut field = if name.is_empty() { field } else { field.name(name.to_owned()) };
        if known && let Some(problem) = &problem {
            field = field.error(problem.clone());
        }
        let r = self.ui.add(field);
        self.ui.ctx.set(key, r.id);
        self.entered |= r.submitted(self.ui);
        self.note(&r, problem.is_some());
        if r.changed {
            // The rules saw the text of before.
            self.ui.ctx.request_relayout();
        }
        r
    }

    /// Any other widget below its name, which may be empty. `problem` tells what is wrong with its value,
    /// and is empty when all is right.
    pub fn other(
        &mut self,
        name: &str,
        problem: &str,
        show: impl FnOnce(&mut Ui) -> Response,
    ) -> Response {
        self.label(name, false);
        let described = self.ui.ctx.described();
        let r = show(self.ui);
        if !name.is_empty() {
            self.ui.ctx.name_described(described, name);
        }
        self.note(&r, !problem.is_empty());
        if !problem.is_empty() && self.is_known(r.id) {
            let ink = readable(self.ui, self.ui.ctx.theme.danger);
            let style = self.ui.ctx.theme.caption();
            self.ui.text(problem, &style, ink);
        }
        r
    }

    /// Whether all fields so far are right.
    pub fn is_right(&self) -> bool {
        self.wrong.is_none()
    }

    /// Forgets which fields were left, for a form that gets new values.
    pub fn reset(&mut self) {
        self.state = State::default();
        self.ui.ctx.request_repaint();
    }

    /// A button that sends the form, which Enter in a field does too. It comes after all fields. Returns
    /// whether to send it now, which is never so with a mistake.
    pub fn submit(&mut self, label: &str) -> bool {
        let r = self.ui.add(Button::new(label).prominent());
        if !r.clicked && !self.entered {
            return false;
        }
        self.state.tried = self.wrong.is_some();
        self.state.left.clear();
        self.state.leaving.clear();
        self.ui.ctx.request_repaint();
        if let Some(id) = self.wrong {
            self.ui.ctx.move_focus_to(id);
            self.focus = Some(id);
        }
        self.wrong.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_tell_what_is_wrong() {
        let words = alovira_core::Words::ENGLISH;
        let wrong = |r: Rule<'_>, text: &str| r.problem(text, &words).is_some();
        assert!(wrong(Rule::Needed, " ") && !wrong(Rule::Needed, "a"));
        // A letter with its vowel and its tone counts as one.
        assert!(!wrong(Rule::Most(2), "กี่ก้") && wrong(Rule::Least(3), "กี่ก้"));
        assert!(!wrong(Rule::Least(3), ""), "it may be left empty");
        assert_eq!(Rule::Least(8).problem("a", &words).as_deref(), Some("At least 8 characters"));
        for good in ["a@b.co", "first.last+tag@mail.example.org", "สมชาย@ตัวอย่าง.ไทย"]
        {
            assert!(!wrong(Rule::Email, good), "{good}");
        }
        for bad in ["a", "a@b", "@b.co", "a@", "a b@c.de", "a@b..co", "a@@b.co", "a@.co", "a@b.co."]
        {
            assert!(wrong(Rule::Email, bad), "{bad}");
        }
        assert!(!wrong(Rule::Between(1.0, 9.0), "9") && !wrong(Rule::Between(1.0, 9.0), "๕"));
        assert!(wrong(Rule::Between(1.0, 9.0), "9.1") && wrong(Rule::Between(1.0, 9.0), "x"));
        assert!(wrong(Rule::Must(false, "Taken"), "") && !wrong(Rule::Must(true, "Taken"), ""));
    }
}
