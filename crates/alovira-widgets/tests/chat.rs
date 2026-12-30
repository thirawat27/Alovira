//! A conversation with an assistant, used like a person would.

mod common;
mod person;

use std::path::PathBuf;

use alovira_core::Ui;
use alovira_core::input::{Event, Key, Modifiers};
use alovira_widgets::*;
use common::Sim;

#[derive(Default)]
struct Writing {
    text: String,
    files: Vec<PathBuf>,
    busy: bool,
    events: Vec<ChatEvent>,
}

fn writing() -> Sim<Writing> {
    Sim::new(Writing::default(), |ui: &mut Ui, s: &mut Writing| {
        let input = ChatInput::new("Ask", &mut s.text).files(&mut s.files).busy(s.busy);
        s.events.extend(input.show(ui));
    })
}

#[test]
fn enter_sends_and_shift_begins_a_line() {
    let mut s = writing();
    s.click(s.rect("Ask").center());
    s.key(Key::Enter);
    assert!(s.state.events.is_empty() && s.state.text.is_empty(), "nothing to send");
    s.frame([Event::Text("one".into())]);
    let shift = Modifiers { shift: true, ..Modifiers::default() };
    s.frame([Event::Modifiers(shift), Event::Key(Key::Enter)]);
    s.frame([Event::Modifiers(Modifiers::default()), Event::Text("two".into())]);
    assert_eq!(s.state.text, "one\ntwo");
    s.frame([Event::Key(Key::Enter)]);
    assert_eq!(s.state.events, [ChatEvent::Sent]);
    assert_eq!(s.state.text, "one\ntwo", "the program takes the text");
}

#[test]
fn enter_belongs_to_the_input_method_while_it_composes() {
    let mut s = writing();
    s.click(s.rect("Ask").center());
    s.frame([Event::Text("a".into())]);
    s.frame([Event::Compose("ni".into(), None)]);
    s.frame([Event::Key(Key::Enter)]);
    assert!(s.state.events.is_empty());
}

#[test]
fn a_busy_field_stops_and_sends_nothing() {
    let mut s = writing();
    s.state.text = "next".into();
    s.state.busy = true;
    s.idle(2);
    s.click(s.rect("Ask").center());
    s.frame([Event::Key(Key::Enter)]);
    assert!(s.state.events.is_empty());
    s.click(s.rect("Stop").center());
    assert_eq!(s.state.events, [ChatEvent::Stopped]);
}

#[test]
fn files_come_and_go() {
    let mut s = writing();
    s.frame([Event::FileDropped("C:/plans/house.pdf".into())]);
    s.idle(2);
    assert_eq!(s.state.files.len(), 1);
    s.click(s.rect("Send").center());
    assert_eq!(s.state.events, [ChatEvent::Sent], "a file alone is enough");
    s.click(s.rect("Remove house.pdf").center());
    assert!(s.state.files.is_empty());
    s.click(s.rect("Attach files").center());
    assert_eq!(s.state.events.last(), Some(&ChatEvent::Attach));
}

#[test]
fn a_long_message_grows_up_to_a_limit() {
    let mut s = writing();
    let small = s.rect("Ask").height();
    s.state.text = "a\nb\nc\nd\n".into();
    s.idle(4);
    let grown = s.rect("Ask").height();
    assert!(grown > small + 20.0, "{small} {grown}");
    s.state.text = "a\n".repeat(50);
    s.idle(4);
    assert!(s.rect("Ask").height() < 300.0);
}

#[test]
fn the_list_stays_at_the_newest_until_the_user_reads() {
    let mut s = Sim::new(30usize, |ui: &mut Ui, n: &mut usize| {
        ChatList::new("Talk").height(200.0).show(ui, |ui| {
            for i in 0..*n {
                ui.add(ChatBubble::new(format!("message {i}")));
            }
        });
    });
    s.idle(60);
    assert!(s.find("Newest message").is_none());
    let last = s.rect("message 29");
    assert!(last.max.y <= 201.0, "{last:?}");
    s.state = 32;
    s.idle(60);
    assert!(s.rect("message 31").max.y <= 201.0, "it goes along");
    s.frame([Event::PointerMoved(alovira_core::vec2(300.0, 100.0))]);
    s.frame([Event::Scroll(alovira_core::vec2(0.0, 600.0))]);
    s.idle(60);
    s.click(s.rect("Newest message").center());
    s.idle(120);
    assert!(s.rect("message 31").max.y <= 201.0, "back at the end");
    assert!(s.find("Newest message").is_none());
}

#[test]
fn steps_show_more_when_they_have_it() {
    let mut s = Sim::new((), |ui: &mut Ui, ()| {
        let steps = [
            TraceStep::new("Read"),
            TraceStep::new("Look").detail("Paris to Rome"),
            TraceStep::new("Broken").state(TraceState::Failed),
        ];
        ui.add(Trace::new("Work", &steps));
    });
    let state = |s: &Sim<()>, n: &str| s.find(n).unwrap().value.clone().unwrap_or_default();
    assert_eq!(state(&s, "Read"), "done");
    assert_eq!(state(&s, "Broken"), "failed");
    let before = s.rect("Broken").min.y;
    s.click(s.rect("Look").center());
    assert_eq!(s.find("Look").unwrap().expanded, Some(true));
    assert!(s.rect("Broken").min.y > before + 10.0);
    s.click(s.rect("Look").center());
    assert!((s.rect("Broken").min.y - before).abs() < 0.5);
}

#[test]
fn a_question_is_answered_once() {
    let mut s = Sim::new(Vec::new(), |ui: &mut Ui, answers: &mut Vec<bool>| {
        let ask = Approval::new("Delete?").text("Three files").detail("rm a b c").dangerous();
        answers.extend(ask.show(ui));
        ui.label("below");
    });
    assert!(s.rect("below").min.y >= s.rect("Delete?").max.y, "nothing lies on it");
    s.click(s.rect("Deny").center());
    s.click(s.rect("Allow").center());
    assert_eq!(s.state, [false, true]);
    s.rests();
}

#[test]
fn sources_tell_which_was_clicked() {
    let mut s = Sim::new(None, |ui: &mut Ui, at: &mut Option<usize>| {
        *at = Sources::new(&["Trains", "Weather"]).show(ui).or(*at);
    });
    s.click(s.rect("2  Weather").center());
    assert_eq!(s.state, Some(1));
}

#[test]
fn a_trace_stands_at_any_height() {
    // A list that scrolls puts it between two points.
    let mut s = Sim::new(0.0, |ui: &mut Ui, above: &mut f32| {
        ui.space(*above);
        ui.add(Trace::new("Work", &[TraceStep::new("One").detail("more"), TraceStep::new("Two")]));
    });
    for i in 0..400 {
        s.state = i as f32 * 0.137;
        s.idle(1);
        let (one, two) = (s.rect("One"), s.rect("Two"));
        assert!((two.min.y - one.max.y).abs() < 0.01, "{one:?} {two:?}");
    }
}
