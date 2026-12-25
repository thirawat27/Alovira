//! Input that comes at once does the same as input that comes bit by bit.

mod common;
mod person;

use alovira_core::Icon;
use alovira_core::input::{Event, Key};
use alovira_widgets::*;
use common::Sim;

const fn key(k: Key) -> Event {
    Event::Key(k)
}

#[test]
fn a_fast_hand_presses_the_right_button() {
    let mut s = Sim::new([0; 3], |ui, n| {
        for (i, n) in n.iter_mut().enumerate() {
            *n += u32::from(ui.button(format!("B{i}")).clicked());
        }
    });
    s.frame([key(Key::Tab), key(Key::Enter), key(Key::Tab), key(Key::Space), key(Key::Space)]);
    s.rests();
    assert_eq!(s.state, [1, 2, 0]);
}

#[test]
fn what_is_written_belongs_to_the_field_that_had_the_focus() {
    let mut s = Sim::new([String::new(), String::new()], |ui, [a, b]| {
        ui.text_field("A", a);
        ui.text_field("B", b);
    });
    s.click(s.rect("A").center());
    let b = s.rect("B").center();
    s.frame([Event::PointerMoved(b)]);
    let text = |t: &str| Event::Text(t.into());
    s.frame([text("one"), Event::PointerDown, Event::PointerUp, text("two")]);
    s.idle(10);
    assert_eq!(s.state, ["one", "two"]);
}

#[test]
fn leaving_a_new_cell_at_once_presses_nothing_else() {
    type State = (String, Option<GridCell>, Option<u32>);
    let mut s = Sim::new((String::from("Rice"), None, None), |ui, (food, at, leaf): &mut State| {
        let columns = [Column::new("Food").editable()];
        let grid = DataGrid::new("Foods", &columns).selected(at).by_cell().height(100.0);
        if let Some(GridEvent::Edited(_, text)) = grid.show(ui, 1, |_| food.as_str().into()) {
            *food = text;
        }
        Tree::new("Files").height(100.0).show(ui, leaf, |t| {
            t.leaf(0, Icon::Code, "a");
            t.leaf(1, Icon::Code, "b");
        });
    });
    s.click(s.rect("Rice").center());
    s.frame([Event::Text("Tea".into())]);
    s.frame([key(Key::Tab)]);
    s.idle(10);
    assert_eq!((s.state.0.as_str(), s.state.2), ("Tea", None));
    // The caret starts behind the text, and a key that comes early moves it from there.
    let mut s = Sim::new((String::from("ab"), None), |ui, (food, at)| {
        let columns = [Column::new("Food").editable()];
        let grid = DataGrid::new("Foods", &columns).selected(at).by_cell().height(100.0);
        if let Some(GridEvent::Edited(_, text)) = grid.show(ui, 1, |_| food.as_str().into()) {
            *food = text;
        }
    });
    s.click(s.rect("ab").center());
    s.frame([key(Key::Enter)]);
    s.frame([key(Key::Left)]);
    s.frame([Event::Text("-".into())]);
    s.key(Key::Enter);
    assert_eq!(s.state.0, "a-b");
}
