//! Text with links, and Markdown.

mod common;
mod person;

use alovira_core::access::Role;
use alovira_core::context::Command;
use alovira_core::input::{Event, Key, Modifiers};
use alovira_core::{Id, Mark, Material, Order, Span, Surface, Ui, vec2};
use alovira_widgets::{Markdown, RichText, StyledText, TextField, Widgets};
use common::Sim;

const NOTES: &str = "# Title\n\nSee **the** [guide](page:1) or [the shop](page:2).\n\n- one\n\
                     - [ ] two\n\n> quoted [inside](page:3)\n\n| a | b |\n|---|---|\n\
                     | [cell](page:4) | x |\n\n```\nlet code = 1;\n```\n\n---\n\nend";

#[derive(Default)]
struct State {
    text: String,
    clicked: Vec<String>,
}

fn page(ui: &mut Ui, s: &mut State) {
    s.clicked.extend(Markdown::new(s.text.as_str()).show(ui));
}

fn notes(text: &str) -> Sim<State> {
    Sim::new(State { text: text.into(), ..State::default() }, page)
}

#[test]
fn links_are_clicked_where_they_are() {
    let mut sim = notes(NOTES);
    for (i, name) in ["guide", "the shop", "inside", "cell"].into_iter().enumerate() {
        assert_eq!(sim.find(name).expect("a link").role, Role::Link);
        let at = sim.rect(name).center();
        sim.click(at);
        sim.idle(5);
        assert_eq!(sim.state.clicked.pop(), Some(format!("page:{}", i + 1)));
        assert!(sim.state.clicked.is_empty());
    }
    // Text beside a link is no link.
    let title = sim.rect("Title").center();
    sim.click(title);
    assert!(sim.state.clicked.is_empty());
    sim.rests();
}

#[test]
fn links_are_reached_with_the_keyboard() {
    let mut sim = notes(NOTES);
    sim.key(Key::Tab);
    sim.key(Key::Tab);
    sim.key(Key::Enter);
    assert_eq!(sim.state.clicked, ["page:2"]);
}

#[test]
fn blocks_follow_each_other_and_fit() {
    let sim = notes(NOTES);
    let names = ["Title", "one", "two", "quoted inside", "cell", "let code = 1;", "end"];
    let mut last = 0.0;
    for name in names {
        let r = sim.rect(name);
        assert!(r.min.y >= last, "{name} begins at {}", r.min.y);
        assert!(r.max.x <= 800.0 && r.height() > 10.0, "{name}: {r:?}");
        last = r.max.y;
    }
    assert_eq!(sim.find("Title").unwrap().role, Role::Heading);
    assert!(sim.find("not done").is_some());
}

#[test]
fn other_text_replaces_the_old_one() {
    let mut sim = notes("before");
    sim.state.text = "after".into();
    sim.idle(2);
    assert!(sim.find("before").is_none() && sim.find("after").is_some());
}

#[test]
fn a_link_that_wraps_is_one_link() {
    let mut sim = Sim::new(Vec::new(), |ui: &mut Ui, clicked: &mut Vec<String>| {
        ui.column(120.0, |ui| {
            let text = RichText::new("Go to ").link("a page with a very long name", "x").push(".");
            clicked.extend(text.show(ui));
        });
    });
    let link = sim.rect("a page with a very long name");
    let below = vec2(link.min.x.min(30.0), link.max.y + 8.0);
    sim.click(below);
    assert_eq!(sim.state, ["x"], "the second line is a part of it");
}

#[test]
fn the_inspector_changes_nothing_but_the_picture() {
    let mut sim = notes(NOTES);
    sim.ctx.set_accessibility(false);
    sim.idle(2);
    assert!(sim.out.access.is_none());
    let shapes = |sim: &Sim<State>| format!("{:?}", sim.out.draws).len();
    let before = shapes(&sim);
    sim.ctx.set_inspecting(true);
    sim.idle(3);
    assert!(shapes(&sim) > before, "it is shown");
    assert!(sim.out.access.is_none(), "nobody else listens");
    // Clicks still reach the program below it.
    sim.key(Key::Tab);
    sim.key(Key::Enter);
    assert_eq!(sim.state.clicked, ["page:1"]);
    sim.rests();
    sim.ctx.set_inspecting(false);
    sim.idle(3);
    sim.rests();
}

#[test]
fn more_contrast_reaches_every_layer() {
    let mut sim = Sim::new(Vec::new(), |ui: &mut Ui, seen: &mut Vec<bool>| {
        *seen = vec![ui.surface.contrast];
        let area = ui.area();
        ui.at(Id::new("part"), area, |ui| seen.push(ui.surface.contrast));
        ui.layer(Order::Popup, Id::new("top"), area, Surface::glass(0.0), |ui| {
            seen.push(ui.surface.contrast);
        });
        ui.glass_card(Material::REGULAR, |ui| seen.push(ui.surface.contrast));
    });
    assert_eq!(sim.state, [false; 4]);
    sim.ctx.theme.increase_contrast = true;
    sim.idle(1);
    assert_eq!(sim.state, [true; 4]);
}

// ---- A field with styles ----

#[derive(Default)]
struct Note {
    text: StyledText,
    changes: usize,
}

fn write_note(ui: &mut Ui, n: &mut Note) {
    n.changes += usize::from(ui.add(TextField::styled("Note", &mut n.text).rows(4)).changed);
}

fn note(text: StyledText) -> Sim<Note> {
    let mut sim = Sim::new(Note { text, changes: 0 }, write_note);
    sim.key(Key::Tab);
    sim
}

impl Sim<Note> {
    fn shortcut(&mut self, key: char) {
        let command = Modifiers { command: true, ctrl: true, ..Modifiers::default() };
        self.frame([Event::Modifiers(command), Event::Key(Key::Char(key))]);
        self.frame([Event::Modifiers(Modifiers::default())]);
    }

    fn write(&mut self, text: &str) {
        self.frame([Event::Text(text.into())]);
        self.idle(2);
    }

    fn press(&mut self, name: &str) {
        let at = self.rect(name).center();
        self.click(at);
    }

    fn is_on(&self, name: &str) -> bool {
        self.find(name).expect("a button").selected == Some(true)
    }

    fn marks(&self) -> Vec<(usize, usize, Mark)> {
        let parts = self.state.text.spans().iter();
        parts.map(|s| (s.range.start, s.range.end, s.mark)).collect()
    }
}

#[test]
fn styles_are_chosen_with_buttons_while_writing() {
    let mut sim = note(StyledText::default());
    sim.write("a ");
    sim.press("Bold");
    assert!(sim.is_on("Bold"));
    // The field kept the focus.
    sim.write("ที่นี่");
    sim.press("Bold");
    sim.write(" b");
    assert_eq!(sim.state.text.text(), "a ที่นี่ b");
    assert_eq!(sim.marks(), [(2, 2 + "ที่นี่".len(), Mark::BOLD)]);
    assert!(!sim.is_on("Bold"));
}

#[test]
fn a_selection_is_marked_and_undone() {
    let mut sim = note(StyledText::new("one two"));
    sim.shortcut('a');
    let before = sim.state.changes;
    sim.shortcut('b');
    sim.press("Italic");
    assert_eq!(sim.marks(), [(0, 7, Mark::BOLD.and(Mark::ITALIC))]);
    assert_eq!(sim.state.changes, before + 2, "a mark is a change");
    sim.shortcut('b');
    assert_eq!(sim.marks(), [(0, 7, Mark::ITALIC)]);
    sim.shortcut('z');
    sim.shortcut('z');
    assert_eq!(sim.marks(), [(0, 7, Mark::BOLD)]);
    sim.shortcut('z');
    assert!(sim.marks().is_empty());
    assert_eq!(sim.state.text.text(), "one two");
}

/// Command with Left or Right still goes to the ends of a line of marked text.
#[cfg(target_os = "macos")]
#[test]
fn command_moves_to_the_ends_of_marked_text_on_macos() {
    let mut sim = note(StyledText::new("one two"));
    let command = Modifiers { command: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(command), Event::Key(Key::Left)]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.write("X");
    assert_eq!(sim.state.text.text(), "Xone two");
    sim.frame([Event::Modifiers(command), Event::Key(Key::Right)]);
    sim.frame([Event::Modifiers(command), Event::Key(Key::Backspace)]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(sim.state.text.text(), "", "Command+Backspace clears the marked text");
}

/// Command with Delete still clears marked text from the start.
#[cfg(target_os = "macos")]
#[test]
fn command_delete_clears_marked_text_on_macos() {
    let mut sim = note(StyledText::new("one two"));
    sim.key(Key::Home);
    let command = Modifiers { command: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(command), Event::Key(Key::Delete)]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(sim.state.text.text(), "", "Command+Delete clears the marked text");
}

/// Control+Y puts back marked text that Command+Delete removed.
#[cfg(target_os = "macos")]
#[test]
fn control_y_puts_back_marked_text_that_command_delete_removed_on_macos() {
    let mut sim = note(StyledText::new("one two"));
    sim.key(Key::Home);
    let command = Modifiers { command: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(command), Event::Key(Key::Delete)]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(sim.state.text.text(), "", "Command+Delete clears the marked text");
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(sim.state.text.text(), "one two", "Control+Y puts the marked text back");
}

/// Control+A and Control+E still go to the ends of marked text.
#[cfg(target_os = "macos")]
#[test]
fn control_a_and_e_move_to_the_ends_of_marked_text_on_macos() {
    let mut sim = note(StyledText::new("one two"));
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('a'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.write("X");
    assert_eq!(sim.state.text.text(), "Xone two", "Control+A goes to the start of marked text");
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('e'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.write("Y");
    assert_eq!(sim.state.text.text(), "Xone twoY", "Control+E goes to the end of marked text");
}

/// Control+K and Control+Y still edit marked text.
#[cfg(target_os = "macos")]
#[test]
fn control_k_and_y_edit_marked_text_on_macos() {
    let mut sim = note(StyledText::new("one two"));
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('a'))]);
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('k'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(sim.state.text.text(), "", "Control+K deletes the marked text");
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(sim.state.text.text(), "one two", "Control+Y puts the marked text back");
}

/// Control+T still swaps letters of marked text.
#[cfg(target_os = "macos")]
#[test]
fn control_t_swaps_letters_of_marked_text_on_macos() {
    let mut sim = note(StyledText::new("one"));
    sim.key(Key::End);
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('t'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(sim.state.text.text(), "oen", "Control+T swaps the last two letters of marked text");
}

/// Control+B and Control+F still move one letter of marked text.
#[cfg(target_os = "macos")]
#[test]
fn control_b_and_f_move_marked_text_on_macos() {
    let mut sim = note(StyledText::new("one"));
    sim.key(Key::End);
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('b'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.write("X");
    assert_eq!(sim.state.text.text(), "onXe", "Control+B goes back one letter of marked text");
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('f'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.write("Y");
    assert_eq!(sim.state.text.text(), "onXeY", "Control+F goes forward one letter of marked text");
}

/// Control+P and Control+N still go to the ends of marked text of one line.
#[cfg(target_os = "macos")]
#[test]
fn control_p_and_n_move_to_the_ends_of_marked_text_on_macos() {
    let mut sim = note(StyledText::new("one two"));
    sim.key(Key::End);
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('p'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.write("X");
    assert_eq!(sim.state.text.text(), "Xone two", "Control+P goes to the start of marked text");
    sim.key(Key::Home);
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('n'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.write("Y");
    assert_eq!(sim.state.text.text(), "Xone twoY", "Control+N goes to the end of marked text");
}

/// Control+H and Control+D still delete letters of marked text.
#[cfg(target_os = "macos")]
#[test]
fn control_h_and_d_edit_marked_text_on_macos() {
    let mut sim = note(StyledText::new("one"));
    sim.key(Key::End);
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('h'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(sim.state.text.text(), "on", "Control+H deletes the last letter of marked text");
    sim.key(Key::Home);
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('d'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(sim.state.text.text(), "n", "Control+D deletes the first letter of marked text");
}

/// Control+O still opens a line of marked text.
#[cfg(target_os = "macos")]
#[test]
fn control_o_opens_a_line_of_marked_text_on_macos() {
    let mut sim = note(StyledText::new("one"));
    sim.key(Key::Home);
    sim.key(Key::Right);
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('o'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(
        sim.state.text.text(),
        "o\nne",
        "Control+O opens a line after the caret of marked text"
    );
    sim.write("X");
    assert_eq!(sim.state.text.text(), "oX\nne", "the caret stayed before the new line");
}

/// Control+V still goes a page down in marked text.
#[cfg(target_os = "macos")]
#[test]
fn control_v_moves_a_page_of_marked_text_on_macos() {
    let text = (0..12).map(|i| format!("line {i}")).collect::<Vec<_>>().join("\n");
    let mut sim = note(StyledText::new(&text));
    sim.key(Key::Home);
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('v'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.write("X");
    let got = sim.state.text.text();
    assert!(
        got.contains("Xline 4") || got.contains("line 4X"),
        "Control+V should land four rows down in marked text, got {got:?}"
    );
}

/// Option moves by words of marked text.
#[cfg(target_os = "macos")]
#[test]
fn option_moves_by_words_of_marked_text_on_macos() {
    let mut sim = note(StyledText::new("one two"));
    sim.key(Key::End);
    let option = Modifiers { alt: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(option), Event::Key(Key::Left)]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.write("X");
    assert_eq!(sim.state.text.text(), "one Xtwo", "Option+Left moves one word of marked text");
    sim.key(Key::Home);
    sim.frame([Event::Modifiers(option), Event::Key(Key::Right)]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.write("Y");
    assert_eq!(sim.state.text.text(), "oneY Xtwo", "Option+Right moves one word of marked text");
}

/// On macOS, Option with Up goes to the start of marked text.
#[cfg(target_os = "macos")]
#[test]
fn option_moves_to_the_start_of_marked_text_on_macos() {
    let mut sim = note(StyledText::new("one two"));
    sim.key(Key::End);
    let option = Modifiers { alt: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(option), Event::Key(Key::Up)]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.write("X");
    assert_eq!(sim.state.text.text(), "Xone two", "Option+Up goes to the start of marked text");
}

#[test]
fn marks_are_copied_within_the_field() {
    let mut sim = note(StyledText::with_spans("ab", &[Span::new(1..2, Mark::BOLD)]));
    sim.shortcut('a');
    let command = Modifiers { command: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(command), Event::Key(Key::Char('c'))]);
    assert!(sim.out.commands.contains(&Command::Copy("ab".into())));
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.key(Key::End);
    sim.frame([Event::Paste("ab".into())]);
    assert_eq!(sim.marks(), [(1, 2, Mark::BOLD), (3, 4, Mark::BOLD)]);
    // What comes from elsewhere looks like the letter before it.
    sim.frame([Event::Paste("xyz".into())]);
    assert_eq!(sim.marks(), [(1, 2, Mark::BOLD), (3, 7, Mark::BOLD)]);
    assert_eq!(sim.state.text.text(), "ababxyz");
}

#[test]
fn the_program_and_the_input_method_change_marked_text() {
    let mut sim = note(StyledText::with_spans("bold", &[Span::new(0..4, Mark::BOLD)]));
    sim.key(Key::End);
    sim.frame([Event::Compose("日本".into(), None)]);
    assert_eq!(sim.state.text.text(), "bold", "not before it is done");
    sim.frame([Event::Compose(String::new(), None), Event::Text("日本".into())]);
    assert_eq!(sim.marks(), [(0, 10, Mark::BOLD)]);
    // Shorter than the marks were.
    sim.state.text = StyledText::new("x");
    sim.idle(3);
    sim.write("y");
    assert!(sim.marks().is_empty());
    assert_eq!(sim.state.text.text(), "xy");
}

#[test]
fn a_plain_field_has_no_styles() {
    let mut sim = Sim::new(String::from("plain"), |ui: &mut Ui, s: &mut String| {
        ui.add(TextField::new("Plain", s).rows(3));
    });
    sim.key(Key::Tab);
    let command = Modifiers { command: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(command), Event::Key(Key::Char('b'))]);
    assert!(sim.find("Bold").is_none());
    assert_eq!(sim.state, "plain");
}

#[test]
fn buttons_stay_inside_a_narrow_field() {
    let mut sim = Sim::new(StyledText::default(), |ui: &mut Ui, s: &mut StyledText| {
        ui.add(TextField::styled("Note", s).rows(3).width(120.0));
    });
    sim.idle(2);
    let field = sim.rect("Note");
    assert!(sim.rect("Bold").max.x < field.max.x && sim.rect("Italic").max.x < field.max.x);
    assert!(sim.find("Code").is_none());
}

#[test]
fn typing_what_was_copied_is_no_paste() {
    let mut sim = note(StyledText::with_spans("a b", &[Span::new(0..1, Mark::BOLD)]));
    let shift = Modifiers { shift: true, ..Modifiers::default() };
    sim.key(Key::Home);
    sim.frame([Event::Modifiers(shift), Event::Key(Key::Right)]);
    sim.shortcut('c');
    sim.key(Key::End);
    sim.write("a");
    assert_eq!(sim.state.text.text(), "a ba");
    assert_eq!(sim.marks(), [(0, 1, Mark::BOLD)]);
}

/// Option+Delete removes the next word of marked text.
#[cfg(target_os = "macos")]
#[test]
fn option_delete_removes_the_next_word_of_marked_text_on_macos() {
    let mut sim = note(StyledText::new("one two"));
    sim.key(Key::Home);
    let option = Modifiers { alt: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(option), Event::Key(Key::Delete)]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(
        sim.state.text.text(),
        " two",
        "Option+Delete removes the first word of marked text"
    );
}

/// Option+Backspace removes the last word of marked text.
#[cfg(target_os = "macos")]
#[test]
fn option_backspace_removes_the_last_word_of_marked_text_on_macos() {
    let mut sim = note(StyledText::new("one two"));
    sim.key(Key::End);
    let option = Modifiers { alt: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(option), Event::Key(Key::Backspace)]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(
        sim.state.text.text(),
        "one ",
        "Option+Backspace removes the last word of marked text"
    );
}
