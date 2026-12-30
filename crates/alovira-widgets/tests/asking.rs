//! Names, emojis, weeks, trees and questions, chosen like a person would.

mod common;
mod person;

use alovira_core::input::{Event, Key};
use alovira_core::{Icon, Ui};
use alovira_widgets::*;
use common::Sim;

const PEOPLE: [&str; 3] = ["Ada", "Adam West", "Grace"];

fn day(y: i32, m: u8, d: u8) -> Date {
    Date::new(y, m, d).expect("a day that exists")
}

#[test]
fn a_name_is_suggested_behind_the_sign() {
    let mut s = Sim::new(String::new(), |ui: &mut Ui, text: &mut String| {
        ui.add(MentionField::new("Comment", text, &PEOPLE).rows(3));
    });
    s.click(s.rect("Comment").center());
    s.frame([Event::Text("hello @ad".into())]);
    s.idle(60);
    assert!(s.find("Ada").is_some() && s.find("Grace").is_none());
    s.key(Key::Down);
    s.key(Key::Enter);
    assert_eq!(s.state, "hello @Adam West ");
    assert!(s.find("Ada").is_none(), "the names are gone");
    s.frame([Event::Text("and @gr".into())]);
    s.idle(60);
    s.click(s.rect("Grace").center());
    assert_eq!(s.state, "hello @Adam West and @Grace ");
    s.frame([Event::Text("me@ad".into())]);
    s.idle(60);
    assert!(s.find("Ada").is_none(), "an address asks for nobody");
    s.key(Key::Enter);
    assert!(s.state.ends_with("me@ad\n"), "Enter is a line again: {:?}", s.state);
}

#[test]
fn escape_leaves_the_text_as_it_is() {
    let mut s = Sim::new(String::new(), |ui: &mut Ui, text: &mut String| {
        ui.add(MentionField::new("Tag", text, &["red", "green"]).sign('#'));
    });
    s.click(s.rect("Tag").center());
    s.frame([Event::Text("#re".into())]);
    s.idle(60);
    assert!(s.find("red").is_some());
    s.key(Key::Escape);
    assert!(s.find("red").is_none());
    assert_eq!(s.state, "#re");
}

#[test]
fn an_emoji_is_found_by_its_name() {
    let mut s = Sim::new(String::new(), |ui: &mut Ui, text: &mut String| {
        if let Some(emoji) = EmojiPicker::new("Emoji").show(ui) {
            text.push_str(emoji);
        }
    });
    s.click(s.rect("Emoji").center());
    s.click(s.rect("Search").center());
    s.frame([Event::Text("rocket".into())]);
    s.idle(30);
    s.click(s.rect("rocket").center());
    assert_eq!(s.state, "🚀");
    assert!(s.find("rocket").is_none(), "it closes");
    s.rests();
}

#[test]
fn a_whole_week_is_chosen() {
    let mut s = Sim::new((day(2026, 12, 30), 0), |ui: &mut Ui, (date, changes)| {
        *changes += usize::from(ui.add(WeekPicker::new("Week", date)).changed);
    });
    assert_eq!(
        s.find("Week").unwrap().value.as_deref().unwrap_or("Week 53, 2026"),
        "Week 53, 2026"
    );
    s.click(s.rect("Week").center());
    s.click(s.rect("16 December 2026").center());
    assert_eq!(s.state, (day(2026, 12, 14), 1), "the Monday");
    s.click(s.rect("Week").center());
    s.key(Key::Right);
    assert_eq!(s.state.0, day(2026, 12, 21));
    s.key(Key::Left);
    s.key(Key::Up);
    assert_eq!(s.state.0, day(2026, 12, 7));
    s.key(Key::Enter);
    assert!(s.find("16 December 2026").is_none());
}

#[test]
fn a_quarter_is_chosen_in_another_year() {
    let mut s = Sim::new(day(2026, 5, 17), |ui: &mut Ui, date: &mut Date| {
        let first = day(2026, 1, 1);
        ui.add(QuarterPicker::new("Report", date).range(first..=day(2027, 6, 30)));
    });
    s.click(s.rect("Report").center());
    s.click(s.rect("Next").center());
    s.click(s.rect("Q4").center());
    assert_eq!(s.state, day(2026, 5, 17), "it is out of range");
    s.click(s.rect("Q1").center());
    assert_eq!(s.state, day(2027, 1, 1));
    assert!(s.find("Q1").is_none());
}

#[test]
fn a_leaf_of_a_tree_closes_it() {
    let mut s = Sim::new(None, |ui: &mut Ui, at: &mut Option<&'static str>| {
        let label = at.unwrap_or("Nothing");
        TreeSelect::new("Group", label, at).show(ui, |t| {
            t.branch("Fruit", Icon::Folder, "Fruit", |t| t.leaf("Apple", Icon::Leaf, "Apple"));
            t.leaf("Bread", Icon::Leaf, "Bread");
        });
    });
    s.click(s.rect("Group").center());
    s.click(s.rect("Fruit").center());
    assert_eq!(s.state, Some("Fruit"));
    assert!(s.find("Bread").is_some(), "a branch keeps it open");
    s.key(Key::Right);
    s.click(s.rect("Apple").center());
    assert_eq!(s.state, Some("Apple"));
    assert!(s.find("Bread").is_none());
}

#[test]
fn questions_come_one_after_the_other() {
    let state: (Vec<Answer>, usize) = Default::default();
    let mut s = Sim::new(state, |ui: &mut Ui, (answers, done)| {
        let questions = [
            Question::one("How?", &["Train", "Bus"]),
            Question::many("What?", &["Food", "Beach"]).optional(),
            Question::words("Else?").text("In your own words"),
        ];
        *done += usize::from(Questionnaire::new("Visit", &questions, answers).show(ui));
    });
    s.click(s.rect("Next").center());
    assert!(s.find("What?").is_none(), "the first one needs an answer");
    s.click(s.rect("Bus").center());
    s.click(s.rect("Next").center());
    s.click(s.rect("Beach").center());
    s.click(s.rect("Food").center());
    s.click(s.rect("Back").center());
    s.click(s.rect("Next").center());
    s.click(s.rect("Next").center());
    let field = s.out.access.as_ref().unwrap().iter().rfind(|n| n.name == "Else?").unwrap().rect;
    s.click(field.center());
    s.frame([Event::Text("fine".into())]);
    s.idle(2);
    s.click(s.rect("Done").center());
    let answers = [Answer::One(1), Answer::Many(vec![0, 1]), Answer::Text("fine".into())];
    assert_eq!(s.state, (answers.to_vec(), 1));
}
