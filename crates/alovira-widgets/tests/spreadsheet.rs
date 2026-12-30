//! A table with formulas, used like a person would.

mod common;
mod person;

use alovira_core::context::Command;
use alovira_core::input::{Event, Key, Modifiers};
use alovira_core::{Id, Rect, Ui, Vec2, rect, vec2};
use alovira_widgets::{Cells, GridCell, Spreadsheet};
use common::Sim;

const PLACE: Rect = rect(20.0, 20.0, 546.0, 400.0);

struct Book {
    cells: Cells,
    at: Option<GridCell>,
    changes: usize,
}

fn at(name: &str) -> GridCell {
    Cells::cell(name).unwrap()
}

/// Five columns, each 100 wide.
fn book(texts: &[(&str, &str)]) -> Sim<Book> {
    let cells = Cells::with(40, 5, texts.iter().map(|(name, text)| (at(name), *text)));
    Sim::new(Book { cells, at: None, changes: 0 }, |ui: &mut Ui, s| {
        ui.at(Id::new("page"), PLACE, |ui| {
            let sheet = Spreadsheet::new("Costs", &mut s.cells).selected(&mut s.at);
            s.changes += usize::from(sheet.column_width(80.0).show(ui));
        });
    })
}

impl Sim<Book> {
    fn place(&self, name: &str) -> Vec2 {
        let c = at(name);
        let corner = PLACE.min + vec2(46.0, 34.0 + 8.0 + 32.0);
        corner + vec2(100.0 * c.column as f32 + 50.0, 28.0 * c.row as f32 + 14.0)
    }

    fn hold(&mut self, command: bool, shift: bool) {
        let held = Modifiers { command, ctrl: command, shift, ..Modifiers::default() };
        self.frame([Event::Modifiers(held)]);
    }

    /// Presses a shortcut, and returns what it copied.
    fn shortcut(&mut self, key: char) -> Option<String> {
        self.shortcut_with(key, false)
    }

    fn shortcut_with(&mut self, key: char, shift: bool) -> Option<String> {
        self.hold(true, shift);
        self.frame([Event::Key(Key::Char(key))]);
        let copied = self.out.commands.iter().find_map(|c| match c {
            Command::Copy(text) => Some(text.clone()),
            _ => None,
        });
        self.hold(false, false);
        self.idle(5);
        copied
    }

    fn write(&mut self, text: &str) {
        self.frame([Event::Text(text.into())]);
        self.idle(5);
        self.key(Key::Enter);
    }

    fn paste(&mut self, text: &str) {
        self.frame([Event::Paste(text.into())]);
        self.idle(5);
    }

    fn select(&mut self, from: &str, to: &str) {
        self.click(self.place(from));
        self.hold(false, true);
        self.click(self.place(to));
        self.hold(false, false);
    }

    fn shown(&self, name: &str) -> String {
        self.state.cells.shown(at(name)).into_owned()
    }

    fn text(&self, name: &str) -> &str {
        self.state.cells.text(at(name))
    }
}

#[test]
fn formulas_are_written_into_cells() {
    let mut s = book(&[("A1", "2")]);
    s.click(s.place("B1"));
    assert_eq!(s.state.at, Some(at("B1")));
    s.write("=A1*21");
    assert_eq!((s.text("B1"), s.shown("B1").as_str()), ("=A1*21", "42"));
    assert_eq!(s.state.at, Some(at("B2")), "Enter goes on");
    s.write("7");
    assert_eq!((s.text("B2"), s.state.changes), ("7", 2));
    s.click(s.place("B1"));
    s.key(Key::Enter);
    s.write("+1");
    assert_eq!(s.text("B1"), "=A1*21+1", "the formula is edited and not the result");
    s.rests();
}

#[test]
fn an_emptied_cell_stays_selected() {
    let mut s = book(&[("A1", "2")]);
    s.click(s.place("A1"));
    s.key(Key::Delete);
    assert_eq!((s.text("A1"), s.state.at), ("", Some(at("A1"))));
}

#[test]
fn copied_formulas_move_along() {
    let mut s = book(&[("A1", "1"), ("A2", "2"), ("A3", "3"), ("B1", "=A1*$A$3")]);
    s.click(s.place("B1"));
    assert_eq!(s.shortcut('c').as_deref(), Some("3"), "other programs get the result");
    s.select("B2", "B3");
    s.paste("3");
    assert_eq!((s.text("B2"), s.text("B3")), ("=A2*$A$3", "=A3*$A$3"));
    s.click(s.place("C1"));
    s.paste("x\t=1+1");
    assert_eq!((s.text("C1"), s.shown("D1").as_str()), ("x", "2"), "from elsewhere");
}

#[test]
fn a_block_is_copied_from_any_corner() {
    let mut s = book(&[("A1", "1"), ("B1", "=A1"), ("A2", "2"), ("B2", "=A2")]);
    s.select("B2", "A1");
    let text = s.shortcut('c').unwrap();
    assert_eq!(text, "1\t1\n2\t2");
    s.click(s.place("C3"));
    s.paste(&text.replace('\n', "\r\n"));
    assert_eq!([s.text("C3"), s.text("D3"), s.text("C4"), s.text("D4")], ["1", "=C3", "2", "=C4"]);
}

#[test]
fn what_is_cut_names_the_same_cells() {
    let mut s = book(&[("A1", "5"), ("B1", "=A1")]);
    s.click(s.place("B1"));
    let text = s.shortcut('x').unwrap();
    assert_eq!(s.text("B1"), "");
    s.click(s.place("C3"));
    s.paste(&text);
    assert_eq!((s.text("C3"), s.shown("C3").as_str()), ("=A1", "5"));
}

#[test]
fn changes_are_taken_back() {
    let mut s = book(&[("A1", "1")]);
    s.click(s.place("A1"));
    s.write("2");
    s.click(s.place("C5"));
    s.shortcut('z');
    assert_eq!((s.text("A1"), s.state.at), ("1", Some(at("A1"))));
    s.shortcut_with('z', true);
    assert_eq!((s.text("A1"), s.state.changes), ("2", 3));
    s.shortcut_with('z', true);
    assert_eq!(s.state.changes, 3, "there is nothing more");
    // Macs have no other keys for it.
    let mac = cfg!(target_os = "macos");
    s.shortcut('z');
    s.shortcut('y');
    assert_eq!((s.text("A1"), s.state.changes), if mac { ("1", 4) } else { ("2", 5) });
}

#[test]
fn the_bar_shows_and_changes_what_is_written() {
    let mut s = book(&[("A1", "4"), ("B1", "=A1+1")]);
    s.click(s.place("B1"));
    assert_eq!(s.find("B1").unwrap().value.as_deref(), Some("=A1+1"));
    let bar = s.rect("B1").center();
    s.click(bar);
    s.key(Key::End);
    s.write("0");
    assert_eq!(s.text("B1"), "=A1+10");
    // Leaving it for another cell keeps what was written, where it was written.
    s.click(bar);
    s.key(Key::End);
    s.frame([Event::Text("0".into())]);
    s.click(s.place("A1"));
    assert_eq!((s.text("B1"), s.text("A1")), ("=A1+100", "4"));
    s.click(s.place("B1"));
    s.click(bar);
    s.frame([Event::Text("nonsense".into())]);
    s.key(Key::Escape);
    assert_eq!(s.text("B1"), "=A1+100");
    s.rests();
}

#[test]
fn a_row_is_selected_by_its_number() {
    let mut s = book(&[("A2", "1"), ("E2", "9"), ("A3", "5")]);
    s.click(s.place("A2") - vec2(75.0, 0.0));
    assert_eq!(s.state.at, Some(at("A2")));
    assert_eq!(s.shortcut('c').as_deref(), Some("1\t\t\t\t9"));
    s.click(s.place("A2"));
    s.key(Key::Left);
    s.key(Key::Home);
    assert_eq!(s.shortcut('c').as_deref(), Some("1"), "the keys stay in the cells");
    s.key(Key::Delete);
    assert_eq!((s.text("A2"), s.text("E2")), ("", "9"));
}

#[test]
fn the_end_of_the_cells_is_the_end() {
    let mut s = book(&[]);
    s.state.at = Some(at("E40"));
    s.idle(30);
    s.click(s.place("A1"));
    s.hold(true, false);
    s.key(Key::End);
    s.hold(false, false);
    s.write("x");
    assert_eq!(s.state.at.map(|c| c.row), Some(39));
    s.state.at = Some(GridCell { row: 99, column: 99 });
    s.idle(2);
    assert_eq!(s.state.at, None);
    s.state.cells = Cells::new(0, 0);
    s.idle(2);
}
