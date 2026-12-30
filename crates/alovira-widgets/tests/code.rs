//! Writes code like a person would.

mod common;
mod person;

use alovira_core::access::AccessRequest;
use alovira_core::context::Command;
use alovira_core::input::{Event, Key, Modifiers};
use alovira_core::paint::Op;
use alovira_core::{Id, Ui, Vec2, rect, vec2};
use alovira_widgets::{CodeEditor, Syntax, Widgets};
use common::Sim;

const CODE: &str = "fn main() {\n    let a = 1;\n    let b = 2;\n}\n\n// End\n";

struct Page {
    code: String,
    read_only: bool,
    changes: u32,
}

fn page(code: &str) -> Sim<Page> {
    let mut s = Sim::new(Page { code: code.into(), read_only: false, changes: 0 }, show);
    let id = s.find("main.rs").expect("the editor").id;
    s.ctx.access_request(id, AccessRequest::Focus);
    s.frame([]);
    s.idle(2);
    s
}

fn show(ui: &mut Ui, p: &mut Page) {
    ui.at(Id::new("page"), rect(20.0, 20.0, 600.0, 400.0), |ui| {
        let editor = CodeEditor::new("main.rs", &mut p.code).syntax(&Syntax::RUST).height(300.0);
        let editor = if p.read_only { editor.read_only() } else { editor };
        p.changes += u32::from(ui.add(editor).changed());
        _ = ui.button("Next");
    });
}

impl Sim<Page> {
    fn hold(&mut self, shift: bool, command: bool) {
        let ctrl = command;
        self.frame([Event::Modifiers(Modifiers { shift, command, ctrl, alt: false })]);
    }

    /// Presses a key together with others.
    fn with(&mut self, shift: bool, command: bool, key: Key) {
        self.hold(shift, command);
        self.key(key);
        self.hold(false, false);
    }

    fn write(&mut self, text: &str) {
        self.frame([Event::Text(text.into())]);
        self.idle(3);
    }

    fn keys(&mut self, keys: &[Key]) {
        keys.iter().for_each(|k| self.key(*k));
    }

    /// Where a text is drawn that begins with this.
    fn seen(&self, text: &str) -> Option<Vec2> {
        self.out.draws.draws.iter().find_map(|d| match &d.op {
            Op::Text { layout, origin, .. } if layout.text().starts_with(text) => Some(*origin),
            _ => None,
        })
    }
}

#[test]
fn lines_begin_where_they_belong() {
    let mut s = page("");
    s.write("fn a() {");
    s.key(Key::Enter);
    s.write("b();");
    s.key(Key::Enter);
    s.write("c");
    assert_eq!(s.state.code, "fn a() {\n    b();\n    c");
    // One key takes a whole step back.
    s.key(Key::Backspace);
    s.key(Key::Backspace);
    s.write("}");
    assert_eq!(s.state.code, "fn a() {\n    b();\n}");
    // Between two signs the second one goes below.
    let mut s = page("if x {}");
    s.keys(&[Key::End, Key::Left, Key::Enter]);
    s.write("y");
    assert_eq!(s.state.code, "if x {\n    y\n}");
    s.rests_when_left();
}

impl Sim<Page> {
    /// The caret blinks while the editor has the focus.
    fn rests_when_left(&mut self) {
        self.ctx.set_focus(None);
        self.rests();
    }
}

#[test]
fn the_same_text_again_is_no_change() {
    let mut s = page("one");
    s.with(false, true, Key::Char('a'));
    s.frame([Event::Paste("one".into())]);
    s.idle(2);
    assert_eq!((s.state.code.as_str(), s.state.changes), ("one", 0));
    s.write("!");
    assert_eq!((s.state.code.as_str(), s.state.changes), ("one!", 1));
}

#[test]
fn lines_move_in_and_out() {
    let mut s = page("a\nb\n\nc");
    s.with(false, true, Key::Char('a'));
    s.key(Key::Tab);
    assert_eq!(s.state.code, "    a\n    b\n\n    c");
    s.key(Key::Tab);
    s.with(true, false, Key::Tab);
    s.with(true, false, Key::Tab);
    assert_eq!(s.state.code, "a\nb\n\nc");
    // Without a selection it goes to the next step.
    s.with(false, true, Key::Home);
    s.key(Key::Right);
    s.key(Key::Tab);
    assert_eq!(s.state.code, "a   \nb\n\nc");
    s.with(true, false, Key::Tab);
    assert_eq!(s.state.code, "a   \nb\n\nc", "nothing to take away");
}

#[test]
fn lines_become_comments() {
    let mut s = page("  a\n    b\n\nc");
    s.with(true, false, Key::Down);
    s.with(true, false, Key::Down);
    s.with(false, true, Key::Char('/'));
    assert_eq!(s.state.code, "  // a\n  //   b\n\nc");
    s.with(false, true, Key::Char('/'));
    assert_eq!(s.state.code, "  a\n    b\n\nc");
    s.with(false, true, Key::Char('z'));
    assert_eq!(s.state.code, "  // a\n  //   b\n\nc");
}

#[test]
fn the_tab_key_leaves_after_escape() {
    let mut s = page("a");
    s.key(Key::Tab);
    assert_eq!(s.state.code, "    a");
    s.key(Key::Escape);
    s.key(Key::Tab);
    assert_eq!(s.state.code, "    a");
    let next = s.find("Next").expect("a button").id;
    assert_eq!(s.ctx.focus(), Some(next));
    s.rests();
}

#[test]
fn the_caret_keeps_its_column() {
    let mut s = page("abcdef\nx\nabcdef");
    s.keys(&[Key::End, Key::Left, Key::Down, Key::Down]);
    s.write("|");
    assert_eq!(s.state.code, "abcdef\nx\nabcde|f");
    // Home goes to the first letter, and then to the start.
    let mut s = page("    a");
    s.keys(&[Key::End, Key::Home]);
    s.write("1");
    s.keys(&[Key::Home, Key::Home]);
    s.write("2");
    assert_eq!(s.state.code, "2    1a");
    // Beyond the ends of the text.
    let mut s = page("ab\ncd");
    s.keys(&[Key::Down, Key::Down]);
    s.write("!");
    s.keys(&[Key::Up, Key::Up]);
    s.write("?");
    assert_eq!(s.state.code, "?ab\ncd!");
}

#[test]
fn blocks_are_hidden() {
    let mut s = page(CODE);
    let line = s.seen("    let a").expect("it is seen");
    s.click(s.rect("Fold, 1").center());
    assert!(s.seen("    let a").is_none());
    assert!(s.seen("}").expect("the end").y - line.y < 1.0, "it moved up");
    // The caret passes the hidden lines, and its keys show them again.
    s.click(s.seen("fn main").expect("there") + vec2(1.0, 6.0));
    s.key(Key::Down);
    s.write("x");
    assert!(s.state.code.contains("2;\nx}"), "{}", s.state.code);
    s.key(Key::Up);
    s.with(true, true, Key::Char('}'));
    assert!(s.seen("    let a").is_some());
    s.key(Key::Down);
    s.with(true, true, Key::Char('{'));
    assert!(s.seen("    let a").is_none());
    s.rests_when_left();
}

#[test]
fn words_are_found_and_replaced() {
    let mut s = page(CODE);
    s.with(false, true, Key::Char('f'));
    s.write("LET");
    assert!(s.seen("1 / 2").is_some());
    s.key(Key::Enter);
    assert!(s.seen("2 / 2").is_some());
    s.with(true, false, Key::Enter);
    assert!(s.seen("1 / 2").is_some());
    s.click(s.rect("Match case").center());
    assert!(s.seen(alovira_core::Words::ENGLISH.nothing_found).is_some());
    s.click(s.rect("Match case").center());
    s.key(Key::Escape);
    // Everything in one step, which can be taken back.
    let id = s.find("main.rs").expect("the editor").id;
    s.ctx.set_focus(Some(id));
    s.with(false, true, Key::Char('h'));
    s.click(s.rect("Replace with").center());
    s.write("var");
    s.key(Key::Enter);
    assert_eq!(s.state.code.matches("var").count(), 1);
    s.click(s.rect("Replace all").center());
    assert_eq!(s.state.code.matches("var").count(), 2);
    assert!(!s.state.code.contains("let"));
    s.key(Key::Escape);
    s.ctx.set_focus(Some(id));
    s.with(false, true, Key::Char('z'));
    assert_eq!(s.state.code.matches("var").count(), 1);
}

#[test]
fn what_is_found_in_a_hidden_block_is_shown() {
    let mut s = page(CODE);
    s.click(s.rect("Fold, 1").center());
    let id = s.find("main.rs").expect("the editor").id;
    s.ctx.set_focus(Some(id));
    s.with(false, true, Key::Char('f'));
    s.write("b = 2");
    assert!(s.seen("    let b").is_some());
}

#[test]
fn lines_are_copied_and_cut() {
    let mut s = page("one\ntwo\n");
    s.hold(false, true);
    s.frame([Event::Key(Key::Char('c'))]);
    assert!(s.out.commands.contains(&Command::Copy("one\n".into())));
    s.frame([Event::Key(Key::Char('x'))]);
    s.hold(false, false);
    assert_eq!(s.state.code, "two\n");
    s.frame([Event::Paste("three\r\nfour\r\n".into())]);
    s.idle(2);
    assert_eq!(s.state.code, "three\nfour\ntwo\n");
}

#[test]
fn the_pointer_selects() {
    let mut s = page(CODE);
    let main = s.seen("fn main").expect("there");
    s.frame([Event::PointerMoved(main + vec2(30.0, 6.0))]);
    for e in [Event::PointerDown, Event::PointerUp, Event::PointerDown, Event::PointerUp] {
        s.frame([e]);
    }
    s.write("start");
    assert!(s.state.code.starts_with("fn start() {"), "{}", s.state.code);
    // Pulling far below selects to the end.
    s.drag(main + vec2(1.0, 6.0), main + vec2(500.0, 380.0));
    s.key(Key::Delete);
    assert_eq!(s.state.code, "");
}

#[test]
fn nothing_changes_what_is_only_read() {
    let mut s = page(CODE);
    s.state.read_only = true;
    s.idle(2);
    s.write("x");
    s.keys(&[Key::Enter, Key::Backspace, Key::Delete, Key::Tab]);
    s.frame([Event::Paste("y".into())]);
    s.with(false, true, Key::Char('x'));
    s.with(false, true, Key::Char('/'));
    s.with(false, true, Key::Char('h'));
    assert!(s.find("Replace all").is_none());
    s.idle(3);
    assert_eq!((s.state.code.as_str(), s.state.changes), (CODE, 0));
}

#[test]
fn a_long_file_only_draws_what_is_seen() {
    let code = "    let value = compute(\"text\", 42); // note\n".repeat(50_000);
    let mut s = page(&code);
    assert!(s.out.draws.draws.len() < 400, "{}", s.out.draws.draws.len());
    s.with(false, true, Key::End);
    s.write("end");
    assert!(s.state.code.ends_with("\nend"));
    assert!(s.seen("end").is_some(), "it scrolled there");
    s.rests_when_left();
}

#[test]
fn an_input_method_composes() {
    let mut s = page("ab");
    s.key(Key::Right);
    s.frame([Event::Compose("กี่".into(), None)]);
    s.idle(1);
    assert!(s.seen("aกี่b").is_some());
    assert_eq!(s.state.code, "ab");
    s.frame([Event::Compose(String::new(), None), Event::Text("กี่".into())]);
    s.idle(1);
    assert_eq!(s.state.code, "aกี่b");
}

#[test]
fn the_program_may_change_the_text() {
    let mut s = page(CODE);
    s.with(false, true, Key::End);
    s.state.code = "ก".into();
    s.idle(3);
    s.write("ข");
    assert_eq!(s.state.code, "กข");
    let id = s.find("main.rs").expect("the editor").id;
    s.ctx.access_request(id, AccessRequest::SetText("new\ntext".into()));
    s.idle(3);
    assert_eq!(s.state.code, "new\ntext");
}

#[test]
fn breaks_of_windows_stay_whole() {
    let mut s = page("abc\r\n\r\ndef");
    s.key(Key::End);
    s.write("x");
    assert_eq!(s.state.code, "abcx\r\n\r\ndef");
    s.with(false, true, Key::Char('a'));
    s.key(Key::Tab);
    assert_eq!(s.state.code, "    abcx\r\n\r\n    def", "an empty line stays empty");
    // Cutting takes the whole line with its break.
    s.with(false, true, Key::Home);
    s.with(false, true, Key::Char('x'));
    assert_eq!(s.state.code, "\r\n    def");
}

#[test]
fn the_caret_stays_at_its_letter_beside_a_comment() {
    let mut s = page("    foo");
    s.key(Key::Right);
    s.with(false, true, Key::Char('/'));
    s.write("|");
    assert_eq!(s.state.code, " |   // foo");
    s.key(Key::Backspace);
    s.with(false, true, Key::Char('/'));
    s.write("|");
    assert_eq!(s.state.code, " |   foo");
    // A space of two bytes, and all keys in one frame.
    let mut s = page("\u{A0}foo");
    s.hold(false, true);
    s.frame([Key::Char('/'); 3].map(Event::Key));
    s.hold(false, false);
    s.idle(3);
    assert_eq!(s.state.code, "\u{A0}// foo");
}

#[test]
fn all_places_are_replaced_however_many_there_are() {
    let mut s = page(&"a\n".repeat(20_500));
    s.with(false, true, Key::Char('h'));
    s.write("a");
    let to = s.rect("Replace with").center();
    s.click(to);
    s.write("b");
    s.click(s.rect("Replace all").center());
    assert_eq!(s.state.code.matches('a').count(), 0);
}
