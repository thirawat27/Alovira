//! Questions, one after the other.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Response, Ui};

use crate::button::Button;
use crate::field::TextField;
use crate::show::Progress;
use crate::util::Text;
use crate::widgets::Widgets;

/// What was answered to a [`Question`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Answer {
    /// Nothing yet.
    #[default]
    None,
    /// The index of an option.
    One(usize),
    /// The indices of some options, the smallest first.
    Many(Vec<usize>),
    /// Own words.
    Text(String),
}

impl Answer {
    /// Whether there is something in it.
    pub fn is_given(&self) -> bool {
        match self {
            Self::None => false,
            Self::One(_) => true,
            Self::Many(chosen) => !chosen.is_empty(),
            Self::Text(text) => !text.trim().is_empty(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    One,
    Many,
    Text,
}

/// A question of a [`Questionnaire`].
#[derive(Clone, Debug)]
#[must_use = "a question belongs into a `Questionnaire`"]
pub struct Question<'a> {
    title: Text<'a>,
    text: Text<'a>,
    options: &'a [&'a str],
    kind: Kind,
    optional: bool,
}

impl<'a> Question<'a> {
    fn new(title: Text<'a>, options: &'a [&'a str], kind: Kind) -> Self {
        Self { title, text: "".into(), options, kind, optional: false }
    }

    /// One of some options.
    pub fn one(title: impl Into<Text<'a>>, options: &'a [&'a str]) -> Self {
        Self::new(title.into(), options, Kind::One)
    }

    /// Any number of some options.
    pub fn many(title: impl Into<Text<'a>>, options: &'a [&'a str]) -> Self {
        Self::new(title.into(), options, Kind::Many)
    }

    /// Own words.
    pub fn words(title: impl Into<Text<'a>>) -> Self {
        Self::new(title.into(), &[], Kind::Text)
    }

    /// A line below the question.
    pub fn text(mut self, text: impl Into<Text<'a>>) -> Self {
        self.text = text.into();
        self
    }

    /// The user may go on without an answer.
    pub fn optional(mut self) -> Self {
        self.optional = true;
        self
    }
}

/// Asks one question after the other, and shows how many are left.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Answer, Question, Questionnaire};
///
/// fn visit(ui: &mut Ui, answers: &mut Vec<Answer>) {
///     let questions = [
///         Question::one("How did you come?", &["Train", "Bus", "Car"]),
///         Question::many("What did you like?", &["Food", "Beach"]).optional(),
///         Question::words("What else?").optional(),
///     ];
///     if Questionnaire::new("Visit", &questions, answers).show(ui) {
///         // The last question is behind the user, so the answers can be kept.
///     }
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `show`"]
pub struct Questionnaire<'a> {
    name: Text<'a>,
    questions: &'a [Question<'a>],
    answers: &'a mut Vec<Answer>,
}

impl<'a> Questionnaire<'a> {
    /// Some questions, and a list for the answers, which gets one place for each.
    pub fn new(
        name: impl Into<Text<'a>>,
        questions: &'a [Question<'a>],
        answers: &'a mut Vec<Answer>,
    ) -> Self {
        Self { name: name.into(), questions, answers }
    }

    /// Shows the question that the user is at. Returns `true` once, when the last one is done.
    pub fn show(self, ui: &mut Ui) -> bool {
        let id = ui.name(("questionnaire", &*self.name));
        let count = self.questions.len();
        self.answers.resize(count, Answer::None);
        let mut at = ui.ctx.get::<usize>(id).min(count.saturating_sub(1));
        let Some(question) = self.questions.get(at) else { return false };
        let answer = &mut self.answers[at];
        let mut finished = false;
        let placed = ui.column(ui.available_width().min(520.0), |ui| {
            ui.add(Progress::new(&*self.name, (at + 1) as f32 / count as f32));
            ui.caption(format!("{} / {count}", at + 1));
            ui.heading(&*question.title);
            if !question.text.is_empty() {
                ui.secondary(&*question.text);
            }
            // The next question may have the same options, but is another one.
            ui.keyed(at, |ui| ask(ui, question, answer));
            let (back, next) = (ui.ctx.theme.words.back, ui.ctx.theme.words.next);
            let last = at + 1 == count;
            let label = if last { ui.ctx.theme.words.finish } else { next };
            let ready = question.optional || answer.is_given();
            ui.row(|ui| {
                if at > 0 && ui.button(back).clicked {
                    at -= 1;
                } else if ui.enabled(ready, |ui| ui.add(Button::new(label).prominent())).clicked {
                    if last {
                        finished = true;
                        at = 0;
                    } else {
                        at += 1;
                    }
                }
            });
        });
        if ui.ctx.get::<usize>(id) != at {
            ui.ctx.request_repaint();
        }
        ui.ctx.set(id, at);
        ui.describe(|| AccessNode::new(id, Role::Group, placed.rect, &*self.name));
        finished
    }
}

/// Shows what can be answered.
fn ask(ui: &mut Ui, question: &Question, answer: &mut Answer) {
    match question.kind {
        Kind::One => {
            let mut now = if let Answer::One(i) = answer { Some(*i) } else { None };
            for (i, option) in question.options.iter().enumerate() {
                if ui.radio(*option, &mut now, Some(i)).changed {
                    *answer = Answer::One(i);
                }
            }
        }
        Kind::Many => {
            let mut chosen = if let Answer::Many(c) = answer { c.clone() } else { Vec::new() };
            let mut changed = false;
            for (i, option) in question.options.iter().enumerate() {
                let mut on = chosen.contains(&i);
                let r: Response = ui.checkbox(*option, &mut on);
                if r.changed {
                    changed = true;
                    chosen.retain(|c| *c != i);
                    if on {
                        chosen.push(i);
                    }
                }
            }
            if changed {
                chosen.sort_unstable();
                *answer = Answer::Many(chosen);
            }
        }
        Kind::Text => {
            let mut text =
                if let Answer::Text(t) = answer { std::mem::take(t) } else { String::new() };
            let width = ui.available_width();
            ui.add(TextField::new(&*question.title, &mut text).rows(4).width(width));
            *answer = Answer::Text(text);
        }
    }
}
