//! Uses the widgets like a person would, without a window or a graphics card.

mod common;

use std::time::Duration;

use alovira_core::access::{AccessNode, AccessRequest, Role};
use alovira_core::context::{Command, Repaint};
use alovira_core::input::{Event, Key, Modifiers};
use alovira_core::paint::Op;
use alovira_core::{
    Color, Context, Corners, Icon, Id, Mask, Outline, Rect, Sense, Ui, Vec2, rect, vec2,
};
use alovira_widgets::{
    Button, CalendarNames, CommandPalette, Date, DatePicker, MenuButton, PaletteItem, ResponseExt,
    Scroll, Segmented, Slider, TextField, Toggle, Widgets, Window,
};
use common::Sim;

impl<S> Sim<S> {
    fn new(state: S, page: fn(&mut Ui, &mut S)) -> Self {
        Self::start(Context::default(), 1, state, page)
    }

    fn key(&mut self, key: Key) {
        self.frame([Event::Key(key)]);
    }

    fn type_text(&mut self, text: &str) {
        self.frame([Event::Text(text.into())]);
    }

    fn node(&self, name: &str) -> &AccessNode {
        let nodes = self.out.access.as_ref().expect("accessibility is on");
        nodes.iter().find(|n| n.name == name).unwrap_or_else(|| panic!("no {name:?} in {nodes:#?}"))
    }
}

/// A region at (50, 50) with a size of 600 x 500.
fn region(ui: &mut Ui, f: impl FnOnce(&mut Ui)) {
    ui.at(Id::new("region"), rect(50.0, 50.0, 600.0, 500.0), f);
}

#[derive(Default)]
struct Form {
    clicks: u32,
    rect: Rect,
    rects: Vec<Rect>,
    on: bool,
    value: f64,
    index: usize,
    text: String,
    changes: u32,
}

// ---- Buttons ----

#[test]
fn a_button_counts_clicks_but_not_presses_that_leave() {
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| {
            let r = ui.button("Press me");
            s.rect = r.rect;
            s.clicks += u32::from(r.clicked);
        });
    });
    let at = s.state.rect.center();
    s.click(at);
    s.drag(at, vec2(700.0, 500.0));
    assert_eq!(s.state.clicks, 1);
    assert!(s.state.rect.width() > 40.0);
}

#[test]
fn a_click_asks_for_another_frame() {
    let mut s = Sim::new(false, |ui, on| {
        let r = ui.interact(Id::new("area"), rect(0.0, 0.0, 50.0, 50.0), Sense::Click);
        *on ^= r.clicked;
    });
    s.frame([Event::PointerMoved(vec2(20.0, 20.0))]);
    s.frame([Event::PointerDown]);
    s.frame([Event::PointerUp]);
    assert!(s.state);
    assert_eq!(s.out.repaint, Repaint::Now);
}

#[test]
fn a_disabled_button_does_nothing() {
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| {
            let r = ui.enabled(false, |ui| ui.button("Press me"));
            s.clicks += u32::from(r.clicked);
        });
    });
    s.click(vec2(70.0, 65.0));
    assert_eq!(s.state.clicks, 0);
}

#[test]
fn space_and_enter_press_the_focused_button() {
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| s.clicks += u32::from(ui.button("Press me").clicked));
    });
    s.key(Key::Tab);
    s.key(Key::Space);
    s.key(Key::Enter);
    s.idle(1);
    assert_eq!(s.state.clicks, 2);
}

// ---- Values ----

#[test]
fn a_slider_stops_at_both_ends() {
    let mut s = Sim::new(Form { value: 0.5, ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.add(Slider::new("Value", &mut s.value, 0.0..=1.0).width(300.0));
        });
    });
    s.drag(vec2(200.0, 65.0), vec2(700.0, 65.0));
    assert_eq!(s.state.value, 1.0);
    s.drag(vec2(330.0, 65.0), vec2(0.0, 65.0));
    assert_eq!(s.state.value, 0.0);
}

#[test]
fn a_slider_that_shows_progress_lets_the_window_sleep() {
    let mut s = Sim::new(Form { value: 0.5, ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.add(Slider::new("Value", &mut s.value, 0.0..=1.0).width(300.0));
        });
    });
    s.idle(120);
    // Less than two points, as the position of a song moves every second.
    s.state.value += 0.006;
    s.idle(1);
    assert_eq!(s.out.repaint, Repaint::Wait);
    // A longer way is still animated.
    s.state.value = 0.9;
    s.idle(1);
    assert_eq!(s.out.repaint, Repaint::Now);
    // It comes to rest although it is moved on before that.
    for _ in 0..4 {
        s.idle(59);
        s.state.value += 0.006;
        s.idle(1);
    }
    assert_eq!(s.out.repaint, Repaint::Wait);
}

#[test]
fn a_slider_snaps_to_its_steps() {
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| {
            ui.add(Slider::new("Value", &mut s.value, 0.0..=10.0).width(300.0).step(2.5));
        });
    });
    s.drag(vec2(68.0, 65.0), vec2(210.0, 65.0));
    assert_eq!(s.state.value, 5.0);
}

#[test]
fn a_toggle_can_be_clicked_and_dragged() {
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| {
            ui.row(|ui| ui.add(Toggle::new("", &mut s.on)));
        });
    });
    s.click(vec2(75.0, 65.0));
    assert!(s.state.on);
    s.idle(60);
    s.drag(vec2(97.0, 65.0), vec2(45.0, 65.0));
    assert!(!s.state.on);
}

#[test]
fn segments_react_to_clicks_drags_and_keys() {
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| {
            ui.add(Segmented::new(&mut s.index, &["One", "Two", "Three"]).width(300.0));
        });
    });
    s.click(vec2(300.0, 65.0));
    assert_eq!(s.state.index, 2);
    s.idle(60);
    s.drag(vec2(300.0, 65.0), vec2(200.0, 65.0));
    assert_eq!(s.state.index, 1);
    s.key(Key::Tab);
    s.key(Key::Left);
    s.idle(1);
    assert_eq!(s.state.index, 0);
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::Right);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(1);
    assert_eq!(s.state.index, 2, "Command+Right goes to the last segment");
}

#[test]
fn the_tab_bar_can_be_dragged() {
    let mut s = Sim::new(0, |ui, index| {
        let tabs = [
            (Icon::Home, "Home"),
            (Icon::Search, "Find"),
            (Icon::Heart, "Like"),
            (Icon::User, "Me"),
        ];
        alovira_widgets::TabBar::new(index, &tabs).center(vec2(400.0, 500.0)).show(ui);
    });
    s.drag(vec2(285.0, 500.0), vec2(439.0, 500.0));
    assert_eq!(s.state, 2);
    s.key(Key::Tab);
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::Right);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(1);
    assert_eq!(s.state, 3, "Command+Right goes to the last tab of the bar");
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::Left);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(1);
    assert_eq!(s.state, 0, "Command+Left goes to the first tab of the bar");
}

// ---- Text ----

fn field(ui: &mut Ui, s: &mut Form) {
    region(ui, |ui| {
        let r = ui.add(TextField::new("Name", &mut s.text).width(300.0));
        s.changes += u32::from(r.changed);
        s.rect = r.rect;
    });
}

const COMMAND: Modifiers = Modifiers { shift: false, ctrl: true, alt: false, command: true };

#[cfg(target_os = "macos")]
fn many_lines(ui: &mut Ui, s: &mut Form) {
    many_lines_anywhere(ui, s);
}

fn many_lines_anywhere(ui: &mut Ui, s: &mut Form) {
    region(ui, |ui| {
        let r = ui.add(TextField::new("Name", &mut s.text).width(300.0).rows(4));
        s.changes += u32::from(r.changed);
        s.rect = r.rect;
    });
}

#[test]
fn text_is_typed_copied_and_replaced() {
    let mut s = Sim::new(Form::default(), field);
    s.click(vec2(100.0, 65.0));
    s.type_text("Hello glass");
    s.frame([Event::Modifiers(COMMAND)]);
    s.key(Key::Char('a'));
    s.key(Key::Char('c'));
    let copied = |c: &Command| matches!(c, Command::Copy(t) if t == "Hello glass");
    assert!(s.out.commands.iter().any(copied), "{:?}", s.out.commands);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.type_text("X");
    s.type_text("YZ");
    s.key(Key::Left);
    s.key(Key::Backspace);
    assert_eq!(s.state.text, "XZ");
}

#[test]
fn undo_goes_back_word_by_word() {
    let mut s = Sim::new(Form::default(), field);
    s.click(vec2(100.0, 65.0));
    for c in "one twoo".chars() {
        s.type_text(&c.to_string());
    }
    s.key(Key::Backspace);
    let shortcut = |s: &mut Sim<Form>, shift: bool| {
        s.frame([Event::Modifiers(Modifiers { shift, ..COMMAND }), Event::Key(Key::Char('z'))]);
        s.state.text.clone()
    };
    let undone: Vec<_> = (0..4).map(|_| shortcut(&mut s, false)).collect();
    assert_eq!(undone, ["one twoo", "one ", "", ""]);
    let redone: Vec<_> = (0..2).map(|_| shortcut(&mut s, true)).collect();
    assert_eq!(redone, ["one ", "one twoo"]);
}

/// Holds a modifier, presses a key, and lets the modifier go.
fn hold<S>(s: &mut Sim<S>, modifiers: Modifiers, key: Key) {
    s.frame([Event::Modifiers(modifiers), Event::Key(key)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
}

#[cfg(target_os = "macos")]
#[test]
fn command_moves_and_deletes_to_the_ends_of_the_line() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let select = Modifiers { shift: true, command: true, ..Modifiers::default() };
    let mut s =
        Sim::new(Form { text: "one two\nthree four".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    hold(&mut s, command, Key::Down);
    hold(&mut s, command, Key::Left);
    s.type_text("X");
    assert_eq!(s.state.text, "one two\nXthree four", "Command+Left goes to the start of the line");
    hold(&mut s, command, Key::Right);
    s.type_text("Y");
    assert_eq!(s.state.text, "one two\nXthree fourY", "Command+Right goes to the end of the line");
    hold(&mut s, command, Key::Up);
    s.type_text("A");
    assert_eq!(s.state.text, "Aone two\nXthree fourY", "Command+Up goes to the start of the text");
    hold(&mut s, command, Key::Down);
    s.type_text("Z");
    assert_eq!(s.state.text, "Aone two\nXthree fourYZ", "Command+Down goes to the end of the text");

    s.key(Key::Home);
    hold(&mut s, select, Key::Right);
    s.type_text("B");
    assert_eq!(s.state.text, "Aone two\nB", "Command+Shift+Right selects to the end of the line");

    hold(&mut s, command, Key::Left);
    hold(&mut s, command, Key::Backspace);
    assert_eq!(s.state.text, "Aone two\nB", "nothing is deleted at the start of the line");
    s.key(Key::End);
    hold(&mut s, command, Key::Backspace);
    assert_eq!(s.state.text, "Aone two\n", "Command+Backspace deletes to the start of the line");
    s.key(Key::Up);
    s.key(Key::Home);
    hold(&mut s, command, Key::Delete);
    assert_eq!(s.state.text, "\n", "Command+Delete deletes to the end of the line");
    hold(&mut s, command, Key::Delete);
    assert_eq!(s.state.text, "", "Command+Delete at the end of the line removes the line break");

    let mut s =
        Sim::new(Form { text: "one two\nthree four".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    hold(&mut s, command, Key::Down);
    hold(&mut s, select, Key::Up);
    s.type_text("X");
    assert_eq!(s.state.text, "X", "Command+Shift+Up selects to the start of the text");
    hold(&mut s, command, Key::Up);
    hold(&mut s, select, Key::Down);
    s.type_text("Y");
    assert_eq!(s.state.text, "Y", "Command+Shift+Down selects to the end of the text");

    let mut s =
        Sim::new(Form { text: "one two\nthree four".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Down);
    s.key(Key::End);
    hold(&mut s, select, Key::Left);
    s.type_text("C");
    assert_eq!(s.state.text, "one two\nC", "Command+Shift+Left selects to the start of the line");
}

#[cfg(target_os = "macos")]
#[test]
fn command_moves_to_the_ends_of_a_single_line() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, command, Key::Left);
    s.type_text("X");
    assert_eq!(s.state.text, "Xone two");
    hold(&mut s, command, Key::Right);
    s.type_text("Y");
    assert_eq!(s.state.text, "Xone twoY");
}

#[cfg(target_os = "macos")]
#[test]
fn a_password_keeps_command_arrows_to_one_letter() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| s.rect = ui.add(TextField::new("Password", &mut s.text).password()).rect);
    });
    s.click(s.state.rect.center());
    s.type_text("secret");
    s.key(Key::End);
    hold(&mut s, command, Key::Left);
    s.type_text("X");
    assert_eq!(s.state.text, "secreXt", "Command+Left still moves one letter");
    hold(&mut s, command, Key::Right);
    s.type_text("Y");
    assert_eq!(s.state.text, "secreXtY");
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    s.key(Key::End);
    hold(&mut s, control, Key::Char('a'));
    s.type_text("Z");
    assert_eq!(s.state.text, "ZsecreXtY", "Control+A still goes to the start");
    s.key(Key::End);
    s.key(Key::Left);
    hold(&mut s, control, Key::Char('k'));
    assert_eq!(s.state.text, "ZsecreXt", "Control+K still removes one letter");
}

#[cfg(target_os = "macos")]
#[test]
fn control_letters_edit_like_other_fields_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let select = Modifiers { shift: true, ctrl: true, ..Modifiers::default() };
    let mut s =
        Sim::new(Form { text: "one two\nthree four".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Down);
    hold(&mut s, control, Key::Char('a'));
    s.type_text("X");
    assert_eq!(s.state.text, "one two\nXthree four", "Control+A goes to the start of the line");
    hold(&mut s, control, Key::Char('e'));
    s.type_text("Y");
    assert_eq!(s.state.text, "one two\nXthree fourY", "Control+E goes to the end of the line");
    hold(&mut s, control, Key::Char('b'));
    s.type_text("Z");
    assert_eq!(s.state.text, "one two\nXthree fourZY", "Control+B goes back one letter");
    hold(&mut s, control, Key::Char('f'));
    s.type_text("W");
    assert_eq!(s.state.text, "one two\nXthree fourZYW", "Control+F goes forward one letter");
    hold(&mut s, control, Key::Char('p'));
    s.type_text("A");
    assert_eq!(s.state.text, "one twoA\nXthree fourZYW", "Control+P goes to the line above");
    hold(&mut s, control, Key::Char('n'));
    s.type_text("B");
    let (first, second) = s.state.text.split_once('\n').expect("two lines");
    assert_eq!(first, "one twoA", "Control+N leaves the line above");
    assert!(second.contains('B'), "Control+N goes to the line below");

    s.key(Key::End);
    hold(&mut s, select, Key::Char('a'));
    s.type_text("C");
    assert_eq!(s.state.text, "one twoA\nC", "Control+Shift+A selects to the start of the line");

    hold(&mut s, control, Key::Char('a'));
    hold(&mut s, control, Key::Char('k'));
    assert_eq!(s.state.text, "one twoA\n", "Control+K deletes to the end of the line");
    hold(&mut s, control, Key::Char('h'));
    assert_eq!(s.state.text, "one twoA", "Control+H deletes the letter before the caret");
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('d'));
    assert_eq!(s.state.text, "ne twoA", "Control+D deletes the letter after the caret");
    s.key(Key::End);
    s.key(Key::Left);
    hold(&mut s, control, Key::Char('t'));
    assert_eq!(s.state.text, "ne twAo", "Control+T swaps the letters around the caret");
    s.key(Key::End);
    hold(&mut s, control, Key::Char('t'));
    assert_eq!(s.state.text, "ne twoA", "Control+T at the end swaps the last two letters");

    s.key(Key::Home);
    hold(&mut s, select, Key::Char('e'));
    s.type_text("D");
    assert_eq!(s.state.text, "D", "Control+Shift+E selects to the end of the line");

    let mut s =
        Sim::new(Form { text: "one two\nthree four".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Home);
    s.key(Key::Right);
    hold(&mut s, control, Key::Char('o'));
    assert_eq!(s.state.text, "o\nne two\nthree four", "Control+O opens a line after the caret");
    s.type_text("X");
    assert_eq!(s.state.text, "oX\nne two\nthree four", "the caret stayed before the new line");
}

/// Control+K keeps what it removes, and Control+Y puts it back.
#[cfg(target_os = "macos")]
#[test]
fn control_y_yanks_what_control_k_removed_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s =
        Sim::new(Form { text: "one two\nthree four".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('k'));
    assert_eq!(s.state.text, "\nthree four", "Control+K deletes to the end of the line");
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.text, "one two\nthree four", "Control+Y puts the killed text back");
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(
        s.state.text, "one twoone two\nthree four",
        "Control+Y puts the same killed text back again"
    );

    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, Modifiers { shift: true, ..Modifiers::default() }, Key::Right);
    hold(&mut s, control, Key::Char('k'));
    assert_eq!(s.state.text, "ne two", "Control+K deletes the selection");
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.text, "one two", "Control+Y puts the selection back");

    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| s.rect = ui.add(TextField::new("Password", &mut s.text).password()).rect);
    });
    s.click(s.state.rect.center());
    s.type_text("secret");
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('k'));
    assert_eq!(s.state.text, "ecret", "Control+K still removes one letter of a password");
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.text, "secret", "Control+Y puts that letter back");
}

/// Control+K and Control+Y leave a field that cannot be written into.
#[cfg(target_os = "macos")]
#[test]
fn control_k_and_y_leave_a_read_only_field_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Name", &mut s.text).width(300.0).read_only());
        });
    });
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('k'));
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.text, "one two", "Control+K and Control+Y leave a read-only field");
}

/// Control+H and Control+D leave a field that cannot be written into.
#[cfg(target_os = "macos")]
#[test]
fn control_h_and_d_leave_a_read_only_field_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Name", &mut s.text).width(300.0).read_only());
        });
    });
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, control, Key::Char('h'));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('d'));
    assert_eq!(s.state.text, "one two", "Control+H and Control+D leave a read-only field");
}

/// A read-only field still moves with Control+A.
#[cfg(target_os = "macos")]
#[test]
fn a_read_only_field_still_moves_with_control_a_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Name", &mut s.text).width(300.0).read_only());
        });
    });
    s.click(vec2(300.0, 65.0));
    hold(&mut s, control, Key::Char('a'));
    hold(&mut s, Modifiers { shift: true, command: true, ..Modifiers::default() }, Key::End);
    s.frame([
        Event::Modifiers(Modifiers { command: true, ..Modifiers::default() }),
        Event::Key(Key::Char('c')),
    ]);
    let copied = format!("{:?}", s.out.commands);
    assert!(
        copied.contains("one two"),
        "Control+A went to the start, then Command+Shift+End selected all: {copied}"
    );
}

/// Control+T still swaps letters of a password, and keeps its length.
#[cfg(target_os = "macos")]
#[test]
fn control_t_swaps_letters_of_a_password_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| s.rect = ui.add(TextField::new("Password", &mut s.text).password()).rect);
    });
    s.click(s.state.rect.center());
    s.type_text("secret");
    s.key(Key::End);
    hold(&mut s, control, Key::Char('t'));
    assert_eq!(s.state.text, "secrte", "Control+T swaps the last two letters");
}

/// Control+O in a field of one line does not open a line.
#[cfg(target_os = "macos")]
#[test]
fn control_o_does_not_open_a_line_in_a_single_line_field() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('o'));
    s.type_text("X");
    assert_eq!(s.state.text, "Xone two", "Control+O left the one line as it was");
}

/// Control+T swaps whole Thai characters.
#[cfg(target_os = "macos")]
#[test]
fn control_t_swaps_thai_characters_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "กขค".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    s.key(Key::End);
    hold(&mut s, control, Key::Char('t'));
    assert_eq!(s.state.text, "กคข", "Control+T swaps the last two Thai characters");
}

/// Control+K at the end of a line removes the line break, as in other fields on macOS.
#[cfg(target_os = "macos")]
#[test]
fn control_k_joins_the_next_line_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s =
        Sim::new(Form { text: "one two\nthree four".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('e'));
    hold(&mut s, control, Key::Char('k'));
    assert_eq!(s.state.text, "one twothree four", "Control+K at the end of a line joins the next");
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.text, "one two\nthree four", "Control+Y puts the line break back");
}

/// Command with Backspace keeps what it removes, and Control+Y puts it back.
#[cfg(target_os = "macos")]
#[test]
fn control_y_yanks_what_command_backspace_removed_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    s.key(Key::End);
    hold(&mut s, command, Key::Backspace);
    assert_eq!(s.state.text, "", "Command+Backspace deletes to the start of the line");
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.text, "one two", "Control+Y puts back what Command+Backspace removed");

    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, command, Key::Delete);
    assert_eq!(s.state.text, "", "Command+Delete deletes to the end of the line");
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.text, "one two", "Control+Y puts back what Command+Delete removed");
}

/// Two Control+K kills in a row stay together, and Control+Y puts both back. The second kill
/// removes the line break after the first line is empty.
#[cfg(target_os = "macos")]
#[test]
fn consecutive_control_k_kills_stay_together_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s =
        Sim::new(Form { text: "one two\nthree four".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('k'));
    hold(&mut s, control, Key::Char('k'));
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(
        s.state.text, "one two\nthree four",
        "Control+Y puts back both kills that followed each other"
    );

    let mut s =
        Sim::new(Form { text: "one two\nthree four".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('k'));
    s.key(Key::Left);
    hold(&mut s, control, Key::Char('k'));
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.text, "\nthree four", "a key between two kills starts the kill anew");
}

/// Control+Y replaces the selection with the killed text.
#[cfg(target_os = "macos")]
#[test]
fn control_y_replaces_the_selection_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('k'));
    s.type_text("ab");
    s.key(Key::Home);
    hold(&mut s, Modifiers { shift: true, ..Modifiers::default() }, Key::End);
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.text, "one two", "Control+Y replaces the selection");
}

/// Control+K and Control+Y still work on Thai text.
#[cfg(target_os = "macos")]
#[test]
fn control_k_and_y_edit_thai_text_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "กขค".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('k'));
    assert_eq!(s.state.text, "", "Control+K deletes the Thai line");
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.text, "กขค", "Control+Y puts the Thai text back");
}

/// Control+Shift+F selects the next letter, as Control+F moves it.
#[cfg(target_os = "macos")]
#[test]
fn control_shift_f_selects_the_next_letter_on_macos() {
    let select = Modifiers { shift: true, ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, select, Key::Char('f'));
    s.type_text("X");
    assert_eq!(s.state.text, "Xne two", "Control+Shift+F selects the next letter");
}

/// Control+Shift+B selects the letter before the caret, as Control+B moves it.
#[cfg(target_os = "macos")]
#[test]
fn control_shift_b_selects_the_letter_before_on_macos() {
    let select = Modifiers { shift: true, ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    s.key(Key::End);
    hold(&mut s, select, Key::Char('b'));
    s.type_text("X");
    assert_eq!(s.state.text, "one twX", "Control+Shift+B selects the letter before the caret");
}

/// Control+Shift+P selects to the start of the line, as Control+P goes there.
#[cfg(target_os = "macos")]
#[test]
fn control_shift_p_selects_to_the_start_on_macos() {
    let select = Modifiers { shift: true, ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    s.key(Key::End);
    hold(&mut s, select, Key::Char('p'));
    s.type_text("X");
    assert_eq!(s.state.text, "X", "Control+Shift+P selects to the start of the line");
}

/// Control+Shift+N selects to the end of the line, as Control+N goes there.
#[cfg(target_os = "macos")]
#[test]
fn control_shift_n_selects_to_the_end_on_macos() {
    let select = Modifiers { shift: true, ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, select, Key::Char('n'));
    s.type_text("X");
    assert_eq!(s.state.text, "X", "Control+Shift+N selects to the end of the line");
}

/// Control+Y leaves a field when nothing has been killed.
#[cfg(target_os = "macos")]
#[test]
fn control_y_leaves_a_field_when_nothing_has_been_killed_on_macos() {
    let mut s = Sim::new(Form { text: "one".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('y'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.text, "one", "Control+Y left the field when the kill ring was empty");
}

/// Control+K leaves an empty field.
#[cfg(target_os = "macos")]
#[test]
fn control_k_leaves_an_empty_field_on_macos() {
    let mut s = Sim::new(Form::default(), field);
    s.click(vec2(100.0, 65.0));
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('k'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.text, "", "Control+K left the empty field");
}

/// Control+V goes a page down in a field with several rows, as Page Down does.
#[cfg(target_os = "macos")]
#[test]
fn control_v_moves_a_page_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let text = (0..12).map(|i| format!("line {i}")).collect::<Vec<_>>().join("\n");
    let mut s = Sim::new(Form { text, ..Form::default() }, many_lines);
    s.click(vec2(80.0, 70.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('v'));
    s.type_text("X");
    assert!(
        s.state.text.contains("Xline 4") || s.state.text.contains("line 4X"),
        "Control+V should land four rows down, got {:?}",
        s.state.text
    );
}

/// What Control+K removes in one field can be put back in another.
#[cfg(target_os = "macos")]
#[test]
fn control_y_yanks_into_another_field_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("one two"), String::new()), |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("First", &mut s.0).width(300.0));
            ui.add(TextField::new("Second", &mut s.1).width(300.0));
        });
    });
    s.click(vec2(120.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('k'));
    assert_eq!(s.state.0, "", "Control+K clears the first field");
    s.click(vec2(120.0, 105.0));
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.1, "one two", "Control+Y puts the killed text into the other field");
}

/// A line break that Control+K removed does not go into a field of one line.
#[cfg(target_os = "macos")]
#[test]
fn control_y_does_not_put_a_line_break_into_a_single_line_field_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("one\ntwo"), String::from("name")), |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Notes", &mut s.0).width(300.0).rows(4));
            ui.add(TextField::new("Name", &mut s.1).width(300.0));
        });
    });
    s.click(vec2(120.0, 70.0));
    s.key(Key::Home);
    s.key(Key::End);
    hold(&mut s, control, Key::Char('k'));
    assert_eq!(s.state.0, "onetwo", "Control+K joins the next line");
    s.click(vec2(120.0, 160.0));
    s.key(Key::End);
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.1, "name", "Control+Y left the one line without a line break");
}

/// What Command+Backspace removes from a password does not go into another field.
#[cfg(target_os = "macos")]
#[test]
fn a_password_command_backspace_does_not_yank_into_another_field_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("secret"), String::new()), |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Password", &mut s.0).password().width(300.0));
            ui.add(TextField::new("Name", &mut s.1).width(300.0));
        });
    });
    s.click(vec2(120.0, 65.0));
    s.key(Key::End);
    hold(&mut s, command, Key::Backspace);
    assert_eq!(s.state.0, "secre", "Command+Backspace still removes one letter of a password");
    s.click(vec2(120.0, 105.0));
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.1, "", "Control+Y does not put a password letter into another field");
}

/// Control+Y keeps a line break when the other field has several lines.
#[cfg(target_os = "macos")]
#[test]
fn control_y_keeps_a_line_break_in_a_field_of_several_lines_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("one\ntwo"), String::new()), |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Notes", &mut s.0).width(300.0).rows(4));
            ui.add(TextField::new("Copy", &mut s.1).width(300.0).rows(4));
        });
    });
    s.click(vec2(120.0, 70.0));
    hold(&mut s, COMMAND, Key::Char('a'));
    hold(&mut s, control, Key::Char('k'));
    assert_eq!(s.state.0, "", "Control+K clears the notes");
    s.click(vec2(120.0, 180.0));
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.1, "one\ntwo", "Control+Y keeps the line break in a field of several lines");
}

/// Two lines that Control+K removed become one line with a space, as a paste does.
#[cfg(target_os = "macos")]
#[test]
fn control_y_joins_two_lines_with_a_space_in_a_single_line_field_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("one\ntwo"), String::from("name")), |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Notes", &mut s.0).width(300.0).rows(4));
            ui.add(TextField::new("Name", &mut s.1).width(300.0));
        });
    });
    s.click(vec2(120.0, 70.0));
    hold(&mut s, COMMAND, Key::Char('a'));
    hold(&mut s, control, Key::Char('k'));
    assert_eq!(s.state.0, "", "Control+K clears the notes");
    s.click(vec2(120.0, 160.0));
    s.key(Key::End);
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.1, "nameone two", "Control+Y joins the two lines with a space");
}

/// Control+Y can put the same killed text back more than once.
#[cfg(target_os = "macos")]
#[test]
fn control_y_can_be_repeated_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('k'));
    hold(&mut s, control, Key::Char('y'));
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.text, "oneone", "Control+Y puts the killed text back twice");
}

/// Command+Z takes back what Control+Y put in.
#[cfg(target_os = "macos")]
#[test]
fn undo_takes_back_a_control_y_yank_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('k'));
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.text, "one two", "Control+Y puts the line back");
    hold(&mut s, COMMAND, Key::Char('z'));
    assert_eq!(s.state.text, "", "Command+Z takes the yanked text back");
}

/// Typing ends a kill chain, and Control+Y still puts the last kill back.
#[cfg(target_os = "macos")]
#[test]
fn control_y_still_works_after_typing_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('k'));
    s.type_text("X");
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.text, "Xone two", "Control+Y still puts the killed text after typing");
}

/// Control+K of a selection keeps that selection, and Control+Y puts it back.
#[cfg(target_os = "macos")]
#[test]
fn control_k_of_a_selection_can_be_yanked_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    hold(&mut s, COMMAND, Key::Char('a'));
    hold(&mut s, control, Key::Char('k'));
    assert_eq!(s.state.text, "", "Control+K deletes the selection");
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.text, "one two", "Control+Y puts the selection back");
}

/// Control+T at the start of a field leaves the text as it is.
#[cfg(target_os = "macos")]
#[test]
fn control_t_at_the_start_leaves_the_field_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('t'));
    assert_eq!(s.state.text, "one", "Control+T at the start leaves the letters");
}

/// Control+P in a field of one line goes to the start, as Up does.
#[cfg(target_os = "macos")]
#[test]
fn control_p_goes_to_the_start_of_a_single_line_field_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    s.key(Key::End);
    hold(&mut s, control, Key::Char('p'));
    s.type_text("X");
    assert_eq!(s.state.text, "Xone two", "Control+P goes to the start of the one line");
}

/// Control+H deletes a whole Thai character, as Backspace does.
#[cfg(target_os = "macos")]
#[test]
fn control_h_deletes_a_whole_thai_character_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "ที่นี่".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    s.key(Key::End);
    hold(&mut s, control, Key::Char('h'));
    assert_eq!(s.state.text, "ที่", "Control+H deletes the last Thai character");
}

/// Command+X uses the clipboard, and Control+Y does not put that cut back.
#[cfg(target_os = "macos")]
#[test]
fn command_x_does_not_fill_the_kill_ring_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    hold(&mut s, COMMAND, Key::Char('a'));
    hold(&mut s, COMMAND, Key::Char('x'));
    assert_eq!(s.state.text, "", "Command+X cuts the line");
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.text, "", "Control+Y does not put the cut back");
}

/// What Command+Delete removes from a password does not go into another field.
#[cfg(target_os = "macos")]
#[test]
fn a_password_command_delete_does_not_yank_into_another_field_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("secret"), String::new()), |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Password", &mut s.0).password().width(300.0));
            ui.add(TextField::new("Name", &mut s.1).width(300.0));
        });
    });
    s.click(vec2(120.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, command, Key::Delete);
    assert_eq!(s.state.0, "ecret", "Command+Delete still removes one letter of a password");
    s.click(vec2(120.0, 105.0));
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.1, "", "Control+Y does not put a password letter into another field");
}

/// Command+Z takes back what Control+K removed.
#[cfg(target_os = "macos")]
#[test]
fn undo_takes_back_a_control_k_kill_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('k'));
    assert_eq!(s.state.text, "", "Control+K deletes the line");
    hold(&mut s, COMMAND, Key::Char('z'));
    assert_eq!(s.state.text, "one two", "Command+Z puts the killed line back");
}

/// A read-only field still moves with Control+E.
#[cfg(target_os = "macos")]
#[test]
fn a_read_only_field_still_moves_with_control_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Name", &mut s.text).width(300.0).read_only());
        });
    });
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('e'));
    hold(&mut s, Modifiers { shift: true, command: true, ..Modifiers::default() }, Key::Home);
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    let copied = format!("{:?}", s.out.commands);
    assert!(
        copied.contains("one two"),
        "Control+E went to the end, then Command+Shift+Home selected all: {copied}"
    );
}

/// Control+A, Control+K and Control+Y still edit a search field.
#[cfg(target_os = "macos")]
#[test]
fn control_letters_edit_a_search_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Find", &mut s.text).width(300.0).search());
        });
    });
    s.click(vec2(120.0, 65.0));
    hold(&mut s, control, Key::Char('a'));
    hold(&mut s, control, Key::Char('k'));
    assert_eq!(s.state.text, "", "Control+K deletes the search");
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.text, "one two", "Control+Y puts the search back");
}

/// Control+Y puts back a search that Command+Delete removed.
#[cfg(target_os = "macos")]
#[test]
fn control_y_puts_back_a_search_that_command_delete_removed_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Find", &mut s.text).width(300.0).search());
        });
    });
    s.click(vec2(120.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, command, Key::Delete);
    assert_eq!(s.state.text, "", "Command+Delete clears the search");
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.text, "one two", "Control+Y puts the search back");
}

/// Control+B and Control+F still move one letter of a search.
#[cfg(target_os = "macos")]
#[test]
fn control_b_and_f_move_a_search_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Find", &mut s.text).width(300.0).search());
        });
    });
    s.click(vec2(120.0, 65.0));
    s.key(Key::End);
    hold(&mut s, control, Key::Char('b'));
    s.type_text("X");
    assert_eq!(s.state.text, "one twXo", "Control+B goes back one letter of the search");
    hold(&mut s, control, Key::Char('f'));
    s.type_text("Y");
    assert_eq!(s.state.text, "one twXoY", "Control+F goes forward one letter of the search");
}

/// Control+P and Control+N still go to the ends of a search.
#[cfg(target_os = "macos")]
#[test]
fn control_p_and_n_move_to_the_ends_of_a_search_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Find", &mut s.text).width(300.0).search());
        });
    });
    s.click(vec2(120.0, 65.0));
    s.key(Key::End);
    hold(&mut s, control, Key::Char('p'));
    s.type_text("X");
    assert_eq!(s.state.text, "Xone two", "Control+P goes to the start of the search");
    hold(&mut s, control, Key::Char('n'));
    s.type_text("Y");
    assert_eq!(s.state.text, "Xone twoY", "Control+N goes to the end of the search");
}

/// Control+T still swaps letters of a search.
#[cfg(target_os = "macos")]
#[test]
fn control_t_swaps_letters_of_a_search_on_macos() {
    let mut s = Sim::new(Form { text: "one".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Find", &mut s.text).width(300.0).search());
        });
    });
    s.click(vec2(120.0, 65.0));
    s.key(Key::End);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('t'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.text, "oen", "Control+T swaps the last two letters of the search");
}

/// Control+H is the Cocoa backspace, and still deletes a letter of a search.
#[cfg(target_os = "macos")]
#[test]
fn control_h_deletes_a_letter_of_a_search_on_macos() {
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Find", &mut s.text).width(300.0).search());
        });
    });
    s.click(vec2(120.0, 65.0));
    s.key(Key::End);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('h'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.text, "one tw", "Control+H deletes the last letter of the search");
}

/// Control+V in a field of one line does not type a letter.
#[cfg(target_os = "macos")]
#[test]
fn control_v_does_not_type_in_a_single_line_field() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    s.key(Key::End);
    hold(&mut s, control, Key::Char('v'));
    assert_eq!(s.state.text, "one two", "Control+V left the one line as it was");
}

/// Control+O and Control+V leave a search of one line.
#[cfg(target_os = "macos")]
#[test]
fn control_o_and_v_leave_a_search_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Find", &mut s.text).width(300.0).search());
        });
    });
    s.click(vec2(120.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('o'));
    s.type_text("X");
    assert_eq!(s.state.text, "Xone two", "Control+O left the search as it was");
    hold(&mut s, control, Key::Char('v'));
    assert_eq!(s.state.text, "Xone two", "Control+V left the search as it was");
}

/// Control+Shift+V selects a page, as Shift+Page Down does.
#[cfg(target_os = "macos")]
#[test]
fn control_shift_v_selects_a_page_on_macos() {
    let select = Modifiers { shift: true, ctrl: true, ..Modifiers::default() };
    let text = (0..12).map(|i| format!("line {i}")).collect::<Vec<_>>().join("\n");
    let mut s = Sim::new(Form { text, ..Form::default() }, many_lines);
    s.click(vec2(80.0, 70.0));
    s.key(Key::Home);
    hold(&mut s, select, Key::Char('v'));
    s.type_text("Z");
    assert!(
        s.state.text.starts_with("Z") && !s.state.text.starts_with("Zline 0"),
        "Control+Shift+V replaces the selected page, got {:?}",
        s.state.text
    );
    assert!(!s.state.text.contains("line 0"), "the first page was selected");
    assert!(s.state.text.contains("line 4"), "the later lines stayed");
}

/// What Control+K removes from a password does not go into another field.
#[cfg(target_os = "macos")]
#[test]
fn a_password_kill_does_not_yank_into_another_field_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("secret"), String::new()), |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Password", &mut s.0).password().width(300.0));
            ui.add(TextField::new("Name", &mut s.1).width(300.0));
        });
    });
    s.click(vec2(120.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('k'));
    assert_eq!(s.state.0, "ecret", "Control+K still removes one letter of a password");
    s.click(vec2(120.0, 105.0));
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.1, "", "Control+Y does not put a password letter into another field");
    s.click(vec2(120.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.0, "secret", "Control+Y still puts the letter back in the password");
}

/// A password does not take what Control+K removed from another field.
#[cfg(target_os = "macos")]
#[test]
fn a_password_does_not_yank_from_another_field_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("one two"), String::from("secret")), |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Name", &mut s.0).width(300.0));
            ui.add(TextField::new("Password", &mut s.1).password().width(300.0));
        });
    });
    s.click(vec2(120.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('k'));
    assert_eq!(s.state.0, "", "Control+K clears the name");
    s.click(vec2(120.0, 105.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.1, "secret", "Control+Y does not put the name into the password");
}

/// Two passwords keep what Control+K removes apart.
#[cfg(target_os = "macos")]
#[test]
fn two_passwords_keep_their_own_kills_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("secret"), String::from("hidden")), |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("First", &mut s.0).password().width(300.0));
            ui.add(TextField::new("Second", &mut s.1).password().width(300.0));
        });
    });
    s.click(vec2(120.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('k'));
    assert_eq!(s.state.0, "ecret", "Control+K removes one letter of the first password");
    s.click(vec2(120.0, 105.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('k'));
    assert_eq!(s.state.1, "idden", "Control+K removes one letter of the second password");
    s.click(vec2(120.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.0, "secret", "Control+Y puts back the first password letter");
    s.click(vec2(120.0, 105.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.1, "hidden", "Control+Y puts back the second password letter");
}

/// A password kill leaves what another field can still yank.
#[cfg(target_os = "macos")]
#[test]
fn a_password_kill_leaves_the_shared_yank_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("one two"), String::from("secret")), |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Name", &mut s.0).width(300.0));
            ui.add(TextField::new("Password", &mut s.1).password().width(300.0));
        });
    });
    s.click(vec2(120.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('k'));
    s.click(vec2(120.0, 105.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('k'));
    assert_eq!(s.state.1, "ecret", "Control+K still removes one letter of a password");
    s.click(vec2(120.0, 65.0));
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.0, "one two", "Control+Y still puts back what the name lost");
}

/// Command+Backspace on a password still removes one letter, and Control+Y puts it back.
#[cfg(target_os = "macos")]
#[test]
fn command_backspace_on_a_password_can_be_yanked_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| s.rect = ui.add(TextField::new("Password", &mut s.text).password()).rect);
    });
    s.click(s.state.rect.center());
    s.type_text("secret");
    s.key(Key::End);
    hold(&mut s, command, Key::Backspace);
    assert_eq!(s.state.text, "secre", "Command+Backspace still removes one letter");
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.text, "secret", "Control+Y puts that letter back");
    s.key(Key::Home);
    hold(&mut s, command, Key::Delete);
    assert_eq!(s.state.text, "ecret", "Command+Delete still removes one letter");
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.text, "secret", "Control+Y puts that letter back as well");
}

/// Control+Y still keeps a field to its length and to the letters it takes.
#[cfg(target_os = "macos")]
#[test]
fn control_y_keeps_the_length_and_the_letters_of_a_field_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("abcdef"), String::from("12")), |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Name", &mut s.0).width(300.0));
            ui.add(
                TextField::new("Code", &mut s.1)
                    .max_length(4)
                    .accept(|c| c.is_ascii_digit())
                    .width(300.0),
            );
        });
    });
    s.click(vec2(120.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('k'));
    assert_eq!(s.state.0, "", "Control+K clears the name");
    s.click(vec2(120.0, 105.0));
    s.key(Key::End);
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.1, "12", "Control+Y leaves letters that the code does not take");

    let mut s = Sim::new(String::from("abcd"), |ui, t| {
        region(ui, |ui| {
            ui.add(TextField::new("Short", t).max_length(4).width(300.0));
        });
    });
    s.click(vec2(120.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('k'));
    assert_eq!(s.state, "", "Control+K clears the short field");
    s.type_text("xy");
    s.key(Key::End);
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state, "xyab", "Control+Y fills only what is left of the length");
}

/// Control+A and Control+E still move through Thai text.
#[cfg(target_os = "macos")]
#[test]
fn control_a_and_e_move_through_thai_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "กขค".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    hold(&mut s, control, Key::Char('a'));
    s.type_text("ง");
    assert_eq!(s.state.text, "งกขค", "Control+A goes to the start of the Thai line");
    hold(&mut s, control, Key::Char('e'));
    s.type_text("จ");
    assert_eq!(s.state.text, "งกขคจ", "Control+E goes to the end of the Thai line");
}

#[cfg(target_os = "macos")]
#[test]
fn command_y_does_not_redo_on_macos() {
    let mut s = Sim::new(Form::default(), field);
    s.click(vec2(100.0, 65.0));
    s.type_text("one");
    hold(&mut s, COMMAND, Key::Char('z'));
    assert_eq!(s.state.text, "");
    hold(&mut s, COMMAND, Key::Char('y'));
    assert_eq!(s.state.text, "", "macOS redos with Command+Shift+Z, not Command+Y");
    hold(&mut s, Modifiers { shift: true, ..COMMAND }, Key::Char('z'));
    assert_eq!(s.state.text, "one");
}

#[test]
fn option_or_alt_moves_by_words() {
    let word = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, word, Key::Left);
    s.type_text("X");
    assert_eq!(s.state.text, "one two Xthree");
    hold(&mut s, word, Key::Backspace);
    assert_eq!(s.state.text, "one two three");
    s.key(Key::Home);
    hold(&mut s, word, Key::Delete);
    assert_eq!(s.state.text, " two three", "Option+Delete removes the next word");
}

#[cfg(target_os = "macos")]
#[test]
fn control_arrows_go_to_the_ends_of_the_line_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let select = Modifiers { shift: true, ctrl: true, ..Modifiers::default() };
    let control_option = Modifiers { ctrl: true, alt: true, ..Modifiers::default() };

    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, control, Key::Left);
    s.type_text("X");
    assert_eq!(s.state.text, "Xone two three", "Control+Left goes to the start of the line");

    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Right);
    s.type_text("Y");
    assert_eq!(s.state.text, "one two threeY", "Control+Right goes to the end of the line");

    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, select, Key::Left);
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(
        copied(&s, "one two three"),
        "Control+Shift+Left selects to the start of the line: {:?}",
        s.out.commands
    );

    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, select, Key::Right);
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(
        copied(&s, "one two three"),
        "Control+Shift+Right selects to the end of the line: {:?}",
        s.out.commands
    );

    let mut s =
        Sim::new(Form { text: "one two\nthree four".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Down);
    s.key(Key::End);
    hold(&mut s, control, Key::Left);
    s.type_text("X");
    assert_eq!(s.state.text, "one two\nXthree four", "Control+Left stays on the line of the caret");

    let text = "word ".repeat(40);
    let mut s = Sim::new(Form { text: text.clone(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    hold(&mut s, COMMAND, Key::End);
    hold(&mut s, control, Key::Left);
    s.type_text("X");
    let (before, after) = s.state.text.split_once('X').expect("X was typed");
    assert!(
        !before.is_empty() && !after.is_empty(),
        "Control+Left on a wrapped line stays inside the paragraph: {:?}",
        s.state.text
    );

    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, control_option, Key::Char('b'));
    s.type_text("X");
    assert_eq!(s.state.text, "one two Xthree", "Control+Option+B moves one word back");

    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, control_option, Key::Char('f'));
    s.type_text("Y");
    assert_eq!(s.state.text, "oneY two three", "Control+Option+F moves one word forward");
}

#[test]
fn an_input_method_composes_text() {
    let mut s = Sim::new(Form { text: "ab".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.frame([Event::Compose("にほ".into(), Some(6))]);
    s.key(Key::Backspace);
    assert!(s.out.text_caret.is_some());
    assert_eq!(s.state.text, "ab");
    s.frame([Event::Compose(String::new(), None), Event::Text("日本".into())]);
    s.idle(3);
    assert_eq!((s.state.text.as_str(), s.state.changes), ("ab日本", 1));
}

#[test]
fn thai_text_is_edited_by_whole_characters() {
    let mut s = Sim::new(Form { text: "ที่นี่".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Left);
    s.type_text("ก");
    assert_eq!(s.state.text, "ที่กนี่");
    s.key(Key::End);
    s.type_text("ครับ");
    assert_eq!(s.state.text, "ที่กนี่ครับ");
}

#[cfg(target_os = "macos")]
#[test]
fn option_moves_to_the_ends_of_a_paragraph_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s =
        Sim::new(Form { text: "one two\nthree four\nfive".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Down);
    s.key(Key::End);
    hold(&mut s, option, Key::Up);
    s.type_text("X");
    assert_eq!(
        s.state.text, "one two\nXthree four\nfive",
        "Option+Up goes to the start of the paragraph"
    );
    hold(&mut s, option, Key::Up);
    s.type_text("Y");
    assert_eq!(
        s.state.text, "one two\nYXthree four\nfive",
        "Option+Up from inside the paragraph still goes to its start"
    );
    s.key(Key::Home);
    hold(&mut s, option, Key::Up);
    s.type_text("A");
    assert_eq!(
        s.state.text, "Aone two\nYXthree four\nfive",
        "Option+Up at the start goes to the paragraph before"
    );
    s.key(Key::Down);
    s.key(Key::Home);
    hold(&mut s, option, Key::Down);
    s.type_text("Z");
    assert_eq!(
        s.state.text, "Aone two\nYXthree fourZ\nfive",
        "Option+Down goes to the end of the paragraph"
    );
    hold(&mut s, option, Key::Down);
    s.type_text("B");
    assert_eq!(
        s.state.text, "Aone two\nYXthree fourZ\nfiveB",
        "Option+Down at the end goes to the paragraph after"
    );
}

#[test]
fn command_home_and_end_go_to_the_ends_of_the_text() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let mut s =
        Sim::new(Form { text: "one two\nthree four".into(), ..Form::default() }, |ui, s| {
            region(ui, |ui| {
                let r = ui.add(TextField::new("Name", &mut s.text).width(300.0).rows(4));
                s.changes += u32::from(r.changed);
                s.rect = r.rect;
            });
        });
    s.click(vec2(120.0, 70.0));
    s.key(Key::Down);
    hold(&mut s, command, Key::Home);
    s.type_text("A");
    assert_eq!(s.state.text, "Aone two\nthree four", "Command+Home goes to the start of the text");
    hold(&mut s, command, Key::End);
    s.type_text("Z");
    assert_eq!(s.state.text, "Aone two\nthree fourZ", "Command+End goes to the end of the text");
    s.key(Key::Home);
    s.type_text("L");
    assert_eq!(s.state.text, "Aone two\nLthree fourZ", "Home without Command stays on the line");
}

#[cfg(target_os = "macos")]
#[test]
fn option_shift_selects_by_words_and_paragraphs_on_macos() {
    let select = Modifiers { shift: true, alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, select, Key::Left);
    s.type_text("X");
    assert_eq!(s.state.text, "one two X", "Option+Shift+Left selects the last word");

    let mut s =
        Sim::new(Form { text: "one two\nthree four\nfive".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Down);
    s.key(Key::End);
    hold(&mut s, select, Key::Up);
    s.type_text("Y");
    assert_eq!(
        s.state.text, "one two\nY\nfive",
        "Option+Shift+Up selects to the start of the paragraph"
    );
}

#[test]
fn a_read_only_field_still_moves_with_command() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Name", &mut s.text).width(300.0).read_only());
        });
    });
    s.click(vec2(300.0, 65.0));
    hold(&mut s, command, Key::Home);
    hold(&mut s, Modifiers { shift: true, command: true, ..Modifiers::default() }, Key::End);
    s.frame([Event::Modifiers(command), Event::Key(Key::Char('c'))]);
    let copied = format!("{:?}", s.out.commands);
    assert!(copied.contains("one two"), "{copied}");
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.key(Key::Backspace);
    s.type_text("new");
    assert_eq!(s.state.text, "one two");
    hold(&mut s, command, Key::End);
    hold(&mut s, command, Key::Backspace);
    hold(&mut s, command, Key::Delete);
    assert_eq!(
        s.state.text, "one two",
        "Command+Backspace and Command+Delete leave a read-only field"
    );
}

#[test]
fn page_keys_move_through_a_long_field() {
    let text = (0..12).map(|i| format!("line {i}")).collect::<Vec<_>>().join("\n");
    let mut s = Sim::new(Form { text, ..Form::default() }, many_lines_anywhere);
    s.click(vec2(80.0, 70.0));
    s.key(Key::Home);
    s.key(Key::PageDown);
    s.type_text("X");
    if cfg!(target_os = "macos") {
        assert!(
            s.state.text.starts_with("Xline 0"),
            "PageDown leaves the caret on macOS, got {:?}",
            s.state.text
        );
    } else {
        assert!(
            s.state.text.contains("Xline 4") || s.state.text.contains("line 4X"),
            "PageDown should land four rows down, got {:?}",
            s.state.text
        );
    }
    s.key(Key::PageUp);
    s.key(Key::Home);
    s.type_text("Y");
    assert!(
        s.state.text.starts_with("Yline 0") || s.state.text.starts_with("YXline 0"),
        "PageUp returns to the first page, got {:?}",
        s.state.text
    );

    let text = (0..12).map(|i| format!("line {i}")).collect::<Vec<_>>().join("\n");
    let mut s = Sim::new(Form { text, ..Form::default() }, many_lines_anywhere);
    s.click(vec2(80.0, 70.0));
    s.key(Key::Home);
    s.frame([Event::Modifiers(Modifiers { shift: true, ..Modifiers::default() })]);
    s.key(Key::PageDown);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.type_text("Z");
    assert!(
        s.state.text.starts_with("Zline 4") || s.state.text.starts_with("Z"),
        "Shift+PageDown replaces the selected page, got {:?}",
        s.state.text
    );
    assert!(!s.state.text.contains("line 0"), "the first page was selected");

    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    s.key(Key::End);
    s.key(Key::PageDown);
    s.type_text("Z");
    assert_eq!(s.state.text, "one twoZ", "a single line keeps the caret");
}

#[cfg(target_os = "macos")]
#[test]
fn command_moves_through_thai_by_whole_characters() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "ที่นี่\nครับ".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    hold(&mut s, command, Key::Down);
    hold(&mut s, command, Key::Left);
    s.type_text("ก");
    assert_eq!(s.state.text, "ที่นี่\nกครับ");
    hold(&mut s, command, Key::Right);
    s.type_text("ข");
    assert_eq!(s.state.text, "ที่นี่\nกครับข");
}

#[test]
fn a_resting_caret_only_blinks() {
    let mut s = Sim::new(Form { text: "text".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    s.idle(60);
    let Repaint::After(wait) = s.out.repaint else { panic!("{:?}", s.out.repaint) };
    assert!(wait > Duration::ZERO && wait <= Duration::from_millis(560), "{wait:?}");
}

#[test]
fn enter_submits_and_the_field_keeps_the_focus() {
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| {
            let r = ui.text_field("Message", &mut s.text);
            if r.submitted(ui) {
                s.clicks += 1;
                s.text.clear();
            }
        });
    });
    s.click(vec2(100.0, 65.0));
    for word in ["one", "two"] {
        s.type_text(word);
        s.key(Key::Enter);
        assert_eq!(s.state.text, "");
    }
    s.idle(3);
    assert_eq!(s.state.clicks, 2);
}

// ---- Menus ----

#[test]
fn a_combo_box_picks_and_closes() {
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| {
            ui.combo_sized("Fruit", &mut s.index, &["Apple", "Pear", "Plum"], 160.0);
        });
    });
    s.click(vec2(100.0, 65.0));
    s.idle(60);
    s.click(vec2(100.0, 50.0 + 8.0 + 38.0 + 18.0));
    s.idle(60);
    assert_eq!(s.state.index, 1);
    s.click(vec2(100.0, 50.0 + 8.0 + 76.0 + 18.0));
    s.idle(10);
    assert_eq!(s.state.index, 1);
}

#[test]
fn a_menu_opens_by_holding_and_letting_go_on_an_item() {
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| {
            MenuButton::new("File").show(ui, |ui| {
                s.clicks += u32::from(ui.item("New").clicked);
                s.index += usize::from(ui.item("Open").clicked);
            });
        });
    });
    s.drag(vec2(65.0, 65.0), vec2(100.0, 114.0));
    assert_eq!((s.state.clicks, s.state.index), (0, 1));
}

#[test]
fn a_menu_closes_on_clicks_elsewhere_and_escape() {
    let mut s = Sim::new(false, |ui, shown| {
        region(ui, |ui| *shown = ui.menu("File", |ui| ui.item("New")).is_some());
    });
    s.click(vec2(65.0, 65.0));
    s.idle(60);
    assert!(s.state);
    s.click(vec2(700.0, 500.0));
    s.idle(60);
    assert!(!s.state);
    s.click(vec2(65.0, 65.0));
    s.idle(60);
    assert!(s.state);
    s.key(Key::Escape);
    s.idle(60);
    assert!(!s.state);
}

// ---- Scrolling ----

#[test]
fn scrolling_past_the_end_springs_back() {
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| {
            Scroll::vertical().height(200.0).show(ui, |ui| {
                for i in 0..30 {
                    let r = ui.label(format!("Row {i}")).rect;
                    if i == 0 {
                        s.rect = r;
                    }
                }
            });
        });
    });
    let start = s.state.rect.min.y;
    s.frame([Event::PointerMoved(vec2(100.0, 100.0))]);
    s.frame([Event::Scroll(vec2(0.0, -100.0))]);
    s.idle(60);
    assert!((s.state.rect.min.y - start + 100.0).abs() <= 1.0, "{}", s.state.rect.min.y);
    for _ in 0..10 {
        s.frame([Event::Scroll(vec2(0.0, 500.0))]);
    }
    s.idle(120);
    assert!((s.state.rect.min.y - start).abs() <= 0.6, "{}", s.state.rect.min.y);
}

#[test]
fn areas_in_each_other_share_the_wheel() {
    let mut s = Sim::new(Form { rects: vec![Rect::ZERO; 2], ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            Scroll::vertical().height(300.0).show(ui, |ui| {
                Scroll::horizontal().height(60.0).show(ui, |ui| {
                    for i in 0..40 {
                        let r = ui.button(format!("B{i}")).rect;
                        if i == 0 {
                            s.rects[0] = r;
                        }
                    }
                });
                s.rects[1] = ui.label("Row 0").rect;
                for i in 1..40 {
                    ui.label(format!("Row {i}"));
                }
            });
        });
    });
    let places = |s: &Sim<Form>| (s.state.rects[0].min, s.state.rects[1].min);
    let start = places(&s);
    s.frame([Event::PointerMoved(vec2(200.0, 80.0))]);
    s.frame([Event::Scroll(vec2(-150.0, 0.0))]);
    s.idle(60);
    let side = places(&s);
    assert!((side.0.x - start.0.x + 150.0).abs() <= 1.0, "{side:?}");
    assert!((side.1.y - start.1.y).abs() <= 0.5);

    s.frame([Event::Modifiers(Modifiers { shift: true, ..Modifiers::default() })]);
    s.frame([Event::Scroll(vec2(0.0, -100.0))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(60);
    let shift = places(&s);
    assert!((shift.0.x - side.0.x + 100.0).abs() <= 1.0, "{shift:?}");

    s.frame([Event::Scroll(vec2(0.0, -80.0))]);
    s.idle(60);
    let down = places(&s);
    assert!((down.1.y - shift.1.y + 80.0).abs() <= 1.0, "{down:?}");
    assert!((down.0.x - shift.0.x).abs() <= 0.5);
}

#[test]
fn a_long_list_only_shows_visible_rows() {
    let mut s = Sim::new((0..0, 0.0), |ui, s| {
        region(ui, |ui| {
            s.1 = 24.0 + ui.spacing;
            s.0 = Scroll::vertical().height(300.0).show_rows(ui, 24.0, 100_000, |ui, rows| {
                for _ in rows.clone() {
                    ui.allocate(vec2(100.0, 24.0));
                }
                rows
            });
        });
    });
    assert_eq!(s.state.0.start, 0);
    assert!(s.state.0.len() < 20, "{:?}", s.state.0);
    s.frame([Event::PointerMoved(vec2(100.0, 100.0))]);
    for _ in 0..50 {
        s.frame([Event::Scroll(vec2(0.0, -2000.0))]);
    }
    let (rows, stride) = s.state.clone();
    assert!(rows.start as f32 >= 90_000.0 / stride && rows.len() < 20, "{rows:?}");
}

fn twenty_buttons(ui: &mut Ui, s: &mut Form) {
    region(ui, |ui| {
        Scroll::vertical().height(200.0).show(ui, |ui| {
            s.rects = (0..20).map(|i| ui.button(format!("Button {i}")).rect).collect();
        });
    });
}

#[test]
fn the_focus_scrolls_into_view() {
    let view = rect(50.0, 50.0, 600.0, 200.0);
    let mut s = Sim::new(Form::default(), twenty_buttons);
    assert!(s.state.rects[14].min.y > view.max.y);
    for _ in 0..15 {
        s.key(Key::Tab);
        s.idle(60);
    }
    assert!(view.contains_rect(s.state.rects[14]), "{:?}", s.state.rects[14]);

    let mut s = Sim::new(Form::default(), twenty_buttons);
    s.ctx.set_accessibility(true);
    s.idle(2);
    let id = s.node("Button 17").id;
    s.ctx.access_request(id, AccessRequest::Focus);
    s.idle(60);
    assert!(view.contains_rect(s.state.rects[17]), "{:?}", s.state.rects[17]);
}

#[test]
fn a_small_area_survives_and_a_wide_one_centers_its_content() {
    let mut s = Sim::new(Rect::ZERO, |ui, r| {
        ui.at(Id::new("wide"), rect(0.0, 0.0, 1000.0, 600.0), |ui| {
            Scroll::vertical().id("wide").height(300.0).content_width(400.0).show(ui, |ui| {
                *r = ui.label("Text").rect;
            });
            Scroll::vertical().id("small").height(20.0).show(ui, |ui| {
                for i in 0..20 {
                    ui.label(format!("Row {i}"));
                }
            });
        });
    });
    s.idle(3);
    assert_eq!(s.state.min.x, 300.0);
}

#[test]
fn masks_in_a_scroll_area_keep_its_fade() {
    let s = Sim::new(0, |ui, index| {
        region(ui, |ui| {
            Scroll::vertical().height(200.0).fade(20.0, 20.0).show(ui, |ui| {
                for i in 0..10 {
                    ui.keyed(i, |ui| ui.segmented(index, &["One", "Two"]));
                }
            });
        });
    });
    let masks = &s.out.draws.masks;
    assert!(!masks.is_empty());
    let fade: &Mask = &masks[0];
    let area = Outline::new(rect(20.0, 50.0, 660.0, 200.0), Corners::Sharp);
    assert_eq!(fade.outline, area);
    // Every drawing that is masked more than once starts with the fade of the area.
    for d in s.out.draws.draws.iter().filter(|d| d.masks.1 - d.masks.0 > 0) {
        assert_eq!(&masks[d.masks.0 as usize], fade);
    }
}

#[test]
fn a_list_follows_new_content_to_its_end() {
    let mut s = Sim::new((30, 30, Rect::ZERO), |ui, (rows, known, last)| {
        region(ui, |ui| {
            let area = Scroll::vertical().height(200.0);
            if rows != known {
                *known = *rows;
                area.scroll_to_end(ui);
            }
            area.show(ui, |ui| {
                for i in 0..*rows {
                    *last = ui.label(format!("Row {i}")).rect;
                }
            });
        });
    });
    assert!(s.state.2.min.y > 250.0);
    s.state.0 = 40;
    s.idle(90);
    assert!((s.state.2.max.y - 250.0).abs() <= 1.0, "{:?}", s.state.2);
}

// ---- Over the window ----

#[test]
fn an_alert_blocks_the_page() {
    struct Page {
        open: bool,
        rect: Rect,
        clicks: u32,
        answer: Option<usize>,
    }
    let page = Page { open: true, rect: Rect::ZERO, clicks: 0, answer: None };
    let mut s = Sim::new(page, |ui, s| {
        region(ui, |ui| {
            let r = ui.button("Below");
            s.rect = r.rect;
            s.clicks += u32::from(r.clicked);
        });
        let answer = ui.alert(&mut s.open, "Delete?", "It is gone then.", &["Keep", "Delete"]);
        s.answer = s.answer.or(answer);
    });
    s.idle(60);
    s.click(s.state.rect.center());
    assert_eq!((s.state.clicks, s.state.open), (0, true));
    s.ctx.set_accessibility(true);
    s.idle(2);
    s.click(s.node("Delete").rect.center());
    assert_eq!((s.state.answer, s.state.open), (Some(1), false));
    s.idle(60);
    s.click(s.state.rect.center());
    assert_eq!(s.state.clicks, 1, "the page works again");
}

#[test]
fn a_sheet_closes_when_it_is_pulled_down() {
    let mut s = Sim::new(true, |ui, open| {
        ui.sheet("sheet", open, vec2(400.0, 300.0), |ui| ui.label("Content"));
    });
    s.idle(90);
    let grip = vec2(400.0, 600.0 - 300.0 - 14.0 + 12.0);
    s.drag(grip, grip + vec2(0.0, 40.0));
    assert!(s.state, "a short pull springs back");
    s.idle(90);
    s.drag(grip, grip + vec2(0.0, 150.0));
    assert!(!s.state);
    s.idle(120);
    assert_eq!(s.out.repaint, Repaint::Wait);
    s.state = true;
    s.idle(60);
    s.key(Key::Escape);
    assert!(!s.state);
}

#[test]
fn toasts_come_and_go() {
    let mut s = Sim::new(true, |ui, say| {
        if std::mem::take(say) {
            ui.toast("Saved");
            ui.toast_with(Icon::Check, "Sent");
        }
    });
    s.ctx.set_accessibility(true);
    s.idle(40);
    assert!(s.node("Saved").rect.max.y < s.node("Sent").rect.min.y + 1.0);
    s.idle(240);
    assert_eq!(s.out.repaint, Repaint::Wait);
    assert!(!s.out.access.as_ref().unwrap().iter().any(|n| n.name == "Saved"));
}

#[test]
fn a_window_keeps_its_close_button_when_it_moves() {
    let mut s = Sim::new(true, |ui, open| {
        Window::new("Tools").position(vec2(100.0, 100.0)).width(240.0).open(open).show(ui, |ui| {
            ui.label("Content");
        });
    });
    s.idle(60);
    s.drag(vec2(220.0, 123.0), vec2(320.0, 223.0));
    assert!(s.state);
    s.click(vec2(224.0, 223.0));
    assert!(!s.state);
}

#[test]
fn controls_stay_put_inside_a_moving_window() {
    struct Tools {
        form: Form,
        corner: Vec2,
    }
    let mut s = Sim::new(Tools { form: Form::default(), corner: Vec2::ZERO }, |ui, s| {
        let w = Window::new("Tools").position(vec2(100.0, 100.0)).width(300.0);
        w.show(ui, |ui| {
            s.corner = ui.area().min;
            let f = &mut s.form;
            let slider = ui.slider("Volume", &mut f.value, 0.0..=1.0).rect;
            let toggle = ui.toggle("Muted", &mut f.on).rect;
            let segments = ui.segmented(&mut f.index, &["One", "Two"]).rect;
            f.rects = vec![slider, toggle, segments];
        });
    });
    s.idle(60);
    let places = |s: &Sim<Tools>| -> Vec<Vec2> {
        s.state.form.rects.iter().map(|r| r.min - s.state.corner).collect()
    };
    let glass = |s: &Sim<Tools>| -> Vec<Vec2> {
        let glass = s.out.draws.draws.iter().filter_map(|d| match &d.op {
            Op::Glass(g) => Some(g.shapes[0].0.rect.center() - s.state.corner),
            _ => None,
        });
        glass.collect()
    };
    let (before, glass_before) = (places(&s), glass(&s));
    assert_eq!(glass_before.len(), 4, "window, two thumbs and a lens");
    s.frame([Event::PointerMoved(vec2(250.0, 123.0))]);
    s.frame([Event::PointerDown]);
    for i in 1..20 {
        s.frame([Event::PointerMoved(vec2(250.0 + 13.3 * i as f32, 123.0 + 7.7 * i as f32))]);
        assert_eq!(places(&s), before);
        for (a, b) in glass(&s).iter().zip(&glass_before).skip(1) {
            assert!(a.distance(*b) < 0.51, "{a:?} {b:?}");
        }
    }
}

// ---- Rest ----

#[test]
fn an_unused_window_stops_drawing() {
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| {
            ui.button("Button");
            ui.add(Slider::new("Value", &mut s.value, 0.0..=1.0).width(300.0));
            ui.toggle("Toggle", &mut s.on);
            ui.segmented(&mut s.index, &["One", "Two"]);
            ui.progress(s.value as f32);
        });
        ui.tab_bar(&mut s.index, &[(Icon::Home, "Home"), (Icon::User, "Me")]);
    });
    s.drag(vec2(70.0, 110.0), vec2(250.0, 110.0));
    assert!(s.state.value > 0.0);
    s.frame([Event::PointerMoved(vec2(799.0, 1.0))]);
    s.idle(240);
    assert_eq!(s.out.repaint, Repaint::Wait);
}

#[test]
fn hidden_content_is_prepared_but_out_of_reach() {
    let mut s = Sim::new(0, |ui, clicks| {
        ui.hidden(|ui| {
            region(ui, |ui| {
                *clicks += u32::from(ui.button("Button").clicked);
                Scroll::vertical().show(ui, |ui| {
                    for i in 0..20 {
                        ui.label(format!("Row {i}"));
                    }
                });
            });
        });
    });
    s.click(vec2(70.0, 65.0));
    s.key(Key::Tab);
    s.key(Key::Enter);
    s.idle(60);
    assert_eq!(s.state, 0);
    assert_eq!(s.out.repaint, Repaint::Wait);
    assert!(s.ctx.text.cached_layouts() > 10);
}

#[test]
fn state_outlives_a_visit_to_another_page() {
    let mut s = Sim::new((), |_, ()| {});
    s.ctx.set(Id::new("kept"), 7_i32);
    s.idle(2000);
    assert_eq!(s.ctx.try_get::<i32>(Id::new("kept")), Some(7));
}

// ---- Screen readers ----

#[test]
fn screen_readers_can_use_everything() {
    let page = |ui: &mut Ui, s: &mut Form| {
        region(ui, |ui| {
            s.clicks += u32::from(ui.button("Save").clicked);
            ui.add(Slider::new("Volume", &mut s.value, 0.0..=1.0).step(0.1));
            ui.toggle("Wi-Fi", &mut s.on);
            ui.text_field("Name", &mut s.text);
        });
    };
    let mut s = Sim::new(Form { value: 0.5, ..Form::default() }, page);
    assert!(s.out.access.is_none(), "nothing is recorded without a reader");
    s.ctx.set_accessibility(true);
    s.idle(2);
    assert_eq!(s.node("Save").role, Role::Button);
    assert_eq!(s.node("Volume").role, Role::Slider);
    assert_eq!((s.node("Wi-Fi").role, s.node("Wi-Fi").toggled), (Role::Switch, Some(false)));
    assert_eq!((s.node("Name").role, s.node("Name").focusable), (Role::TextInput, true));

    let requests = [
        ("Save", AccessRequest::Click),
        ("Volume", AccessRequest::Increment),
        ("Wi-Fi", AccessRequest::Click),
        ("Name", AccessRequest::SetText("Ada".into())),
    ];
    for (name, request) in requests {
        let id = s.node(name).id;
        s.ctx.access_request(id, request);
        s.idle(2);
    }
    assert_eq!((s.state.clicks, s.state.on, s.state.text.as_str()), (1, true, "Ada"));
    assert!((s.state.value - 0.6).abs() < 1e-9, "{}", s.state.value);
}

#[test]
fn a_setting_names_the_control_in_it() {
    let mut s = Sim::new(false, |ui, on| {
        region(ui, |ui| ui.setting("Wi-Fi", |ui| _ = ui.toggle("", on)));
    });
    s.ctx.set_accessibility(true);
    s.idle(2);
    let nodes = s.out.access.as_ref().unwrap();
    let switch = nodes.iter().find(|n| n.role == Role::Switch).unwrap();
    assert_eq!(switch.name, "Wi-Fi");
    assert_eq!(switch.rect.max.x, 650.0, "controls are at the end of the row");
}

// ---- Drag and drop ----

#[test]
fn an_item_moves_to_another_list() {
    #[derive(Default)]
    struct Lists {
        from: Vec<&'static str>,
        to: Vec<&'static str>,
        rects: Vec<Rect>,
        drops: u32,
    }
    let lists = Lists { from: vec!["a", "b"], ..Lists::default() };
    let mut s = Sim::new(lists, |ui, s| {
        region(ui, |ui| {
            ui.row(|ui| {
                ui.column(200.0, |ui| {
                    s.rects.clear();
                    for (i, name) in s.from.iter().enumerate() {
                        let r = ui.drag_source(name, i, |ui| _ = ui.button(*name));
                        s.rects.push(r.rect);
                    }
                });
                let (_, dropped) = ui.drop_zone::<usize, _>("zone", vec2(200.0, 200.0), |ui| {
                    for name in &s.to {
                        ui.label(*name);
                    }
                });
                if let Some(i) = dropped {
                    s.drops += 1;
                    let item = s.from.remove(i);
                    s.to.push(item);
                }
            });
        });
    });
    let at = s.state.rects[1].center();
    s.drag(at, vec2(350.0, 150.0));
    s.idle(60);
    assert_eq!((s.state.from.as_slice(), s.state.to.as_slice()), (&["a"][..], &["b"][..]));
    assert_eq!(s.state.drops, 1);
    assert_eq!(s.out.repaint, Repaint::Wait, "it comes to rest");
}

#[derive(Default)]
struct List {
    items: Vec<u32>,
    places: [Rect; 5],
}

fn list() -> Sim<List> {
    Sim::new(List { items: vec![1, 2, 3, 4], ..List::default() }, |ui, s| {
        region(ui, |ui| {
            let places = &mut s.places;
            ui.reorder("list", &mut s.items, |ui, item| {
                let r = ui.add(Button::new(format!("Item {item}"))).rect;
                places[*item as usize] = r;
            });
        });
    })
}

#[test]
fn a_list_can_be_put_in_another_order() {
    let mut s = list();
    let p = s.state.places;
    s.drag(p[1].center(), vec2(p[1].center().x, p[3].max.y - 4.0));
    assert_eq!(s.state.items, [2, 3, 1, 4]);
    s.idle(120);
    assert_eq!(s.out.repaint, Repaint::Wait);
    assert!((s.state.places[2].min.y - p[1].min.y).abs() < 0.1, "no gap is left");
}

#[test]
fn items_make_room_for_the_dragged_one() {
    let mut s = list();
    let p = s.state.places;
    s.pull(p[1].center(), vec2(p[1].center().x, p[3].min.y + 30.0));
    s.idle(40);
    let y = |i: usize| s.state.places[i].min.y;
    assert!((y(2) - p[1].min.y).abs() <= 1.0, "{} {}", y(2), p[1].min.y);
    assert!((y(3) - p[2].min.y).abs() <= 1.0, "{} {}", y(3), p[2].min.y);
    assert!((y(4) - p[4].min.y).abs() <= 1.0, "{} {}", y(4), p[4].min.y);
}

#[test]
fn a_dragged_item_is_drawn_once() {
    let mut s = list();
    let p = s.state.places;
    s.pull(p[1].center(), vec2(p[1].center().x, p[3].min.y + 30.0));
    s.idle(40);
    let draws = &s.out.draws.draws;
    let seen = |d: &&alovira_core::paint::Draw| {
        d.opacity > 0.0 && matches!(&d.op, Op::Text { layout, .. } if layout.text() == "Item 1")
    };
    assert_eq!(draws.iter().filter(seen).count(), 1);
}

#[test]
fn escape_puts_a_dragged_item_back() {
    let mut s = list();
    let p = s.state.places;
    s.pull(p[1].center(), vec2(p[1].center().x, p[3].max.y));
    s.key(Key::Escape);
    s.idle(30);
    s.frame([Event::PointerUp]);
    s.idle(90);
    assert_eq!(s.state.items, [1, 2, 3, 4]);
    assert_eq!(s.out.repaint, Repaint::Wait);
}

// ---- Navigation and the rest ----

#[test]
fn a_page_drawn_before_the_side_bar_is_not_late() {
    let mut s = Sim::new((0, 0), |ui, (selected, page)| {
        *page = *selected;
        region(ui, |ui| {
            ui.nav_list(selected, &[(Icon::Home, "Home"), (Icon::User, "Me")]);
        });
    });
    s.frame([Event::PointerMoved(vec2(100.0, 110.0))]);
    s.frame([Event::PointerDown]);
    assert_eq!(s.state, (1, 1));
}

#[test]
fn colors_are_picked() {
    let mut s = Sim::new(Color::RED, |ui, c| {
        region(ui, |ui| _ = ui.color_picker("Accent", c));
    });
    s.ctx.set_accessibility(true);
    s.idle(1);
    assert_eq!(s.node("Accent").value.as_deref().map(str::len), Some(7));
    s.click(vec2(70.0, 65.0));
    s.idle(60);
    // The left edge of the pad has no color at all.
    s.drag(vec2(150.0, 120.0), vec2(0.0, 0.0));
    let [r, g, b, _] = s.state.to_array();
    assert!(r > 0.99 && g > 0.99 && b > 0.99, "{:?}", s.state);
}

#[test]
fn collapsed_content_opens_and_closes() {
    let mut s = Sim::new((false, 0.0), |ui, s| {
        region(ui, |ui| {
            s.0 = ui.collapsing("More", |ui| ui.label("Inside")).is_some();
            s.1 = ui.label("After").rect.min.y;
        });
    });
    let closed = s.state.1;
    assert!(!s.state.0);
    s.click(vec2(100.0, 65.0));
    s.idle(90);
    assert!(s.state.0 && s.state.1 > closed + 10.0, "{:?} {closed}", s.state);
    s.click(vec2(100.0, 65.0));
    s.idle(90);
    assert_eq!(s.state, (false, closed));
}

#[test]
fn every_widget_survives_odd_values() {
    let mut s = Sim::new(Form::default(), |ui, s| {
        ui.at(Id::new("tiny"), rect(0.0, 0.0, 3.0, 3.0), |ui| {
            let none: [&str; 0] = [];
            ui.add(Slider::new("", &mut s.value, 1.0..=1.0));
            ui.progress(f32::NAN);
            ui.gauge("", f32::INFINITY);
            ui.segmented(&mut s.index, &none);
            ui.combo("", &mut s.index, &none);
            ui.text_field("", &mut s.text);
            ui.table(&none, &[none]);
            ui.reorder("none", &mut Vec::<u32>::new(), |_, _| {});
            ui.section("", |_| {});
            ui.setting("", |_| {});
            ui.spinner();
        });
        let none: [(Icon, &str); 0] = [];
        ui.nav_list(&mut s.index, &none);
        ui.tab_bar(&mut s.index, &none);
    });
    s.state.index = 9;
    s.click(vec2(1.0, 1.0));
    s.idle(10);
}

#[derive(Default)]
struct Finder {
    open: bool,
    chosen: Option<usize>,
    text: String,
}

fn finder() -> Sim<Finder> {
    Sim::new(Finder::default(), |ui, s| {
        region(ui, |ui| _ = ui.text_field("Note", &mut s.text));
        if ui.ctx.input.take_shortcut('k') {
            s.open = !s.open;
        }
        let names: Vec<String> = (0..50).map(|i| format!("Command {i}")).collect();
        let items: Vec<_> = names.iter().map(|n| PaletteItem::new(n.as_str())).collect();
        let chosen = CommandPalette::new("Find", &mut s.open).show(ui, &items);
        s.chosen = chosen.or(s.chosen);
    })
}

#[test]
fn a_command_is_found_and_run_from_the_keyboard() {
    let mut sim = finder();
    sim.click(vec2(100.0, 70.0));
    sim.type_text("before");
    let field = sim.ctx.focus();
    let command = Modifiers { command: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(command), Event::Key(Key::Char('k'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.idle(30);
    assert!(sim.state.open);
    assert_ne!(sim.ctx.focus(), field, "the palette takes the keyboard");
    sim.type_text("4");
    sim.idle(2);
    // Command 4 is followed by 14, which has the digit later: first come those that start
    // with it, in their order.
    sim.key(Key::Down);
    sim.key(Key::Enter);
    sim.idle(40);
    assert_eq!(sim.state.chosen, Some(40));
    assert!(!sim.state.open);
    assert_eq!(sim.state.text, "before", "nothing was typed below it");
    assert_eq!(sim.ctx.focus(), field, "the keyboard goes back");
}

/// On macOS, Command with Up or Down goes to the ends of the query, and leaves the list where it is.
#[cfg(target_os = "macos")]
#[test]
fn command_moves_to_the_ends_of_a_palette_query_on_macos() {
    let mut sim = finder();
    sim.state.open = true;
    sim.idle(30);
    sim.type_text("4");
    sim.idle(2);
    let command = Modifiers { command: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(command), Event::Key(Key::Up)]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.type_text("1");
    sim.idle(2);
    sim.key(Key::Enter);
    sim.idle(40);
    assert_eq!(sim.state.chosen, Some(14), "the query became 14, and the first match ran");

    sim.state.open = true;
    sim.idle(30);
    sim.type_text("4");
    sim.idle(2);
    sim.frame([Event::Modifiers(command), Event::Key(Key::Backspace)]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.idle(2);
    sim.type_text("1");
    sim.idle(2);
    sim.key(Key::Enter);
    sim.idle(40);
    assert_eq!(sim.state.chosen, Some(1), "Command+Backspace cleared the query");
}

/// Control+K and Control+Y still edit a command palette query.
#[cfg(target_os = "macos")]
#[test]
fn control_k_and_y_edit_a_palette_query_on_macos() {
    let mut sim = finder();
    sim.state.open = true;
    sim.idle(30);
    sim.type_text("14");
    sim.idle(2);
    sim.key(Key::Home);
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('k'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.idle(2);
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.idle(2);
    sim.key(Key::Enter);
    sim.idle(40);
    assert_eq!(sim.state.chosen, Some(14), "Control+Y puts the palette query back");
}

/// Control+H is the Cocoa backspace, and still deletes a letter of a palette query.
#[cfg(target_os = "macos")]
#[test]
fn control_h_deletes_a_letter_of_a_palette_query_on_macos() {
    let mut sim = finder();
    sim.state.open = true;
    sim.idle(30);
    sim.type_text("14");
    sim.idle(2);
    sim.key(Key::End);
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('h'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.idle(2);
    sim.key(Key::Enter);
    sim.idle(40);
    assert_eq!(sim.state.chosen, Some(1), "Control+H deletes the last letter of the palette query");
}

/// Control+D is the Cocoa forward delete, and still deletes a letter of a palette query.
#[cfg(target_os = "macos")]
#[test]
fn control_d_deletes_a_letter_of_a_palette_query_on_macos() {
    let mut sim = finder();
    sim.state.open = true;
    sim.idle(30);
    sim.type_text("14");
    sim.idle(2);
    sim.key(Key::Home);
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('d'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.idle(2);
    sim.key(Key::Enter);
    sim.idle(40);
    assert_eq!(
        sim.state.chosen,
        Some(4),
        "Control+D deletes the first letter of the palette query"
    );
}

/// Command with Delete still clears a palette query from the start.
#[cfg(target_os = "macos")]
#[test]
fn command_delete_clears_a_palette_query_on_macos() {
    let mut sim = finder();
    sim.state.open = true;
    sim.idle(30);
    sim.type_text("14");
    sim.idle(2);
    sim.key(Key::Home);
    let command = Modifiers { command: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(command), Event::Key(Key::Delete)]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.idle(2);
    sim.type_text("1");
    sim.idle(2);
    sim.key(Key::Enter);
    sim.idle(40);
    assert_eq!(sim.state.chosen, Some(1), "Command+Delete cleared the palette query");
}

/// Control+Y puts back a palette query that Command+Delete removed.
#[cfg(target_os = "macos")]
#[test]
fn control_y_puts_back_a_palette_query_that_command_delete_removed_on_macos() {
    let mut sim = finder();
    sim.state.open = true;
    sim.idle(30);
    sim.type_text("14");
    sim.idle(2);
    sim.key(Key::Home);
    let command = Modifiers { command: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(command), Event::Key(Key::Delete)]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.idle(2);
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.idle(2);
    sim.key(Key::Enter);
    sim.idle(40);
    assert_eq!(sim.state.chosen, Some(14), "Control+Y puts the palette query back");
}

/// Control+P and Control+N go to the ends of a palette query, and leave the list where it is.
#[cfg(target_os = "macos")]
#[test]
fn control_p_and_n_move_to_the_ends_of_a_palette_query_on_macos() {
    let mut sim = finder();
    sim.state.open = true;
    sim.idle(30);
    sim.type_text("4");
    sim.idle(2);
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('p'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.type_text("1");
    sim.idle(2);
    sim.key(Key::Enter);
    sim.idle(40);
    assert_eq!(sim.state.chosen, Some(14), "Control+P went to the start, and the query became 14");

    sim.state.open = true;
    sim.idle(30);
    sim.type_text("1");
    sim.idle(2);
    sim.key(Key::Home);
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('n'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.type_text("4");
    sim.idle(2);
    sim.key(Key::Enter);
    sim.idle(40);
    assert_eq!(sim.state.chosen, Some(14), "Control+N went to the end, and the query became 14");
}

/// Control+A and Control+E still go to the ends of a palette query.
#[cfg(target_os = "macos")]
#[test]
fn control_a_and_e_move_to_the_ends_of_a_palette_query_on_macos() {
    let mut sim = finder();
    sim.state.open = true;
    sim.idle(30);
    sim.type_text("4");
    sim.idle(2);
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('a'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.type_text("1");
    sim.idle(2);
    sim.key(Key::Enter);
    sim.idle(40);
    assert_eq!(sim.state.chosen, Some(14), "Control+A went to the start, and the query became 14");

    sim.state.open = true;
    sim.idle(30);
    sim.type_text("1");
    sim.idle(2);
    sim.key(Key::Home);
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('e'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.type_text("4");
    sim.idle(2);
    sim.key(Key::Enter);
    sim.idle(40);
    assert_eq!(sim.state.chosen, Some(14), "Control+E went to the end, and the query became 14");
}

/// Control+T still swaps letters of a palette query.
#[cfg(target_os = "macos")]
#[test]
fn control_t_swaps_letters_of_a_palette_query_on_macos() {
    let mut sim = finder();
    sim.state.open = true;
    sim.idle(30);
    sim.type_text("14");
    sim.idle(2);
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('t'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.idle(2);
    sim.key(Key::Enter);
    sim.idle(40);
    assert_eq!(sim.state.chosen, Some(41), "Control+T swapped the palette query to 41");
}

/// Control+O and Control+V leave a palette query of one line.
#[cfg(target_os = "macos")]
#[test]
fn control_o_and_v_leave_a_palette_query_on_macos() {
    let mut sim = finder();
    sim.state.open = true;
    sim.idle(30);
    sim.type_text("4");
    sim.idle(2);
    sim.key(Key::Home);
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('o'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.type_text("1");
    sim.idle(2);
    sim.frame([Event::Modifiers(control), Event::Key(Key::Char('v'))]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.idle(2);
    sim.key(Key::Enter);
    sim.idle(40);
    assert_eq!(
        sim.state.chosen,
        Some(14),
        "Control+O put 1 at the start, and Control+V left the query"
    );
}

/// Control+N in a field of one line goes to the end, as Down does.
#[cfg(target_os = "macos")]
#[test]
fn control_n_goes_to_the_end_of_a_single_line_field_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('n'));
    s.type_text("X");
    assert_eq!(s.state.text, "one twoX", "Control+N goes to the end of the one line");
}

/// Option+Backspace still removes one letter of a password.
#[cfg(target_os = "macos")]
#[test]
fn option_backspace_still_removes_one_letter_of_a_password_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| s.rect = ui.add(TextField::new("Password", &mut s.text).password()).rect);
    });
    s.click(s.state.rect.center());
    s.type_text("secret");
    s.key(Key::End);
    hold(&mut s, option, Key::Backspace);
    assert_eq!(s.state.text, "secre", "Option+Backspace still removes one letter of a password");
}

/// Control+D is the Cocoa forward delete, and still deletes a letter of a search.
#[cfg(target_os = "macos")]
#[test]
fn control_d_deletes_a_letter_of_a_search_on_macos() {
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Find", &mut s.text).width(300.0).search());
        });
    });
    s.click(vec2(120.0, 65.0));
    s.key(Key::Home);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('d'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.text, "ne two", "Control+D deletes the first letter of the search");
}

/// Command with Delete still clears a search from the start.
#[cfg(target_os = "macos")]
#[test]
fn command_delete_clears_a_search_on_macos() {
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Find", &mut s.text).width(300.0).search());
        });
    });
    s.click(vec2(120.0, 65.0));
    s.key(Key::Home);
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::Delete);
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.text, "", "Command+Delete clears the search");
}

/// Control+D still removes one letter of a password.
#[cfg(target_os = "macos")]
#[test]
fn control_d_still_removes_one_letter_of_a_password_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| s.rect = ui.add(TextField::new("Password", &mut s.text).password()).rect);
    });
    s.click(s.state.rect.center());
    s.type_text("secret");
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('d'));
    assert_eq!(s.state.text, "ecret", "Control+D still removes one letter of a password");
}

/// Option+Delete still removes one letter of a password.
#[cfg(target_os = "macos")]
#[test]
fn option_delete_still_removes_one_letter_of_a_password_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| s.rect = ui.add(TextField::new("Password", &mut s.text).password()).rect);
    });
    s.click(s.state.rect.center());
    s.type_text("secret");
    s.key(Key::Home);
    hold(&mut s, option, Key::Delete);
    assert_eq!(s.state.text, "ecret", "Option+Delete still removes one letter of a password");
}

/// Control+H leaves a field while an input method is composing.
#[cfg(target_os = "macos")]
#[test]
fn control_h_leaves_a_field_while_an_input_method_composes_on_macos() {
    let mut s = Sim::new(Form { text: "ab".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.frame([Event::Compose("にほ".into(), Some(6))]);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('h'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.text, "ab", "Control+H leaves the field while the input method composes");
}

/// Control+D leaves a field while an input method is composing.
#[cfg(target_os = "macos")]
#[test]
fn control_d_leaves_a_field_while_an_input_method_composes_on_macos() {
    let mut s = Sim::new(Form { text: "ab".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.frame([Event::Compose("にほ".into(), Some(6))]);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('d'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.text, "ab", "Control+D leaves the field while the input method composes");
}

/// Control+H still removes one letter of a password.
#[cfg(target_os = "macos")]
#[test]
fn control_h_still_removes_one_letter_of_a_password_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| s.rect = ui.add(TextField::new("Password", &mut s.text).password()).rect);
    });
    s.click(s.state.rect.center());
    s.type_text("secret");
    s.key(Key::End);
    hold(&mut s, control, Key::Char('h'));
    assert_eq!(s.state.text, "secre", "Control+H still removes one letter of a password");
}

/// Control+K leaves a field while an input method is composing.
#[cfg(target_os = "macos")]
#[test]
fn control_k_leaves_a_field_while_an_input_method_composes_on_macos() {
    let mut s = Sim::new(Form { text: "ab".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.frame([Event::Compose("にほ".into(), Some(6))]);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('k'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.text, "ab", "Control+K leaves the field while the input method composes");
}

/// Control+B still moves one letter of a password.
#[cfg(target_os = "macos")]
#[test]
fn control_b_still_moves_one_letter_of_a_password_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| s.rect = ui.add(TextField::new("Password", &mut s.text).password()).rect);
    });
    s.click(s.state.rect.center());
    s.type_text("secret");
    s.key(Key::End);
    hold(&mut s, control, Key::Char('b'));
    s.type_text("X");
    assert_eq!(s.state.text, "secreXt", "Control+B still moves one letter of a password");
}

/// A read-only field still moves with Control+B.
#[cfg(target_os = "macos")]
#[test]
fn a_read_only_field_still_moves_with_control_b_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Name", &mut s.text).width(300.0).read_only());
        });
    });
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, control, Key::Char('b'));
    hold(&mut s, Modifiers { shift: true, command: true, ..Modifiers::default() }, Key::End);
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    let copied = format!("{:?}", s.out.commands);
    assert!(
        copied.contains("\"o\"") && !copied.contains("one two"),
        "Control+B went back one letter, then Command+Shift+End selected it: {copied}"
    );
}

/// Control+P still goes to the start of a password.
#[cfg(target_os = "macos")]
#[test]
fn control_p_still_goes_to_the_start_of_a_password_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| s.rect = ui.add(TextField::new("Password", &mut s.text).password()).rect);
    });
    s.click(s.state.rect.center());
    s.type_text("secret");
    s.key(Key::End);
    hold(&mut s, control, Key::Char('p'));
    s.type_text("X");
    assert_eq!(s.state.text, "Xsecret", "Control+P still goes to the start of a password");
}

/// A read-only field still moves with Control+P.
#[cfg(target_os = "macos")]
#[test]
fn a_read_only_field_still_moves_with_control_p_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Name", &mut s.text).width(300.0).read_only());
        });
    });
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, control, Key::Char('p'));
    hold(&mut s, Modifiers { shift: true, command: true, ..Modifiers::default() }, Key::End);
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    let copied = format!("{:?}", s.out.commands);
    assert!(
        copied.contains("one two"),
        "Control+P went to the start, then Command+Shift+End selected all: {copied}"
    );
}

/// Control+P leaves a field while an input method is composing.
#[cfg(target_os = "macos")]
#[test]
fn control_p_leaves_a_field_while_an_input_method_composes_on_macos() {
    let mut s = Sim::new(Form { text: "ab".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.frame([Event::Compose("にほ".into(), Some(6))]);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('p'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.text, "ab", "Control+P leaves the field while the input method composes");
}

/// Control+T leaves a field while an input method is composing.
#[cfg(target_os = "macos")]
#[test]
fn control_t_leaves_a_field_while_an_input_method_composes_on_macos() {
    let mut s = Sim::new(Form { text: "ab".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.frame([Event::Compose("にほ".into(), Some(6))]);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('t'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.text, "ab", "Control+T leaves the field while the input method composes");
}

/// Control+N leaves a field while an input method is composing.
#[cfg(target_os = "macos")]
#[test]
fn control_n_leaves_a_field_while_an_input_method_composes_on_macos() {
    let mut s = Sim::new(Form { text: "ab".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.frame([Event::Compose("にほ".into(), Some(6))]);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('n'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.text, "ab", "Control+N leaves the field while the input method composes");
}

/// Control+B leaves a field while an input method is composing.
#[cfg(target_os = "macos")]
#[test]
fn control_b_leaves_a_field_while_an_input_method_composes_on_macos() {
    let mut s = Sim::new(Form { text: "ab".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.frame([Event::Compose("にほ".into(), Some(6))]);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('b'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.text, "ab", "Control+B leaves the field while the input method composes");
}

/// A read-only field leaves Control+T.
#[cfg(target_os = "macos")]
#[test]
fn control_t_leaves_a_read_only_field_on_macos() {
    let mut s = Sim::new(Form { text: "one".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Name", &mut s.text).width(300.0).read_only());
        });
    });
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('t'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.text, "one", "Control+T left the read-only field");
}

/// Control+N still goes to the end of a password.
#[cfg(target_os = "macos")]
#[test]
fn control_n_still_goes_to_the_end_of_a_password_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| s.rect = ui.add(TextField::new("Password", &mut s.text).password()).rect);
    });
    s.click(s.state.rect.center());
    s.type_text("secret");
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('n'));
    s.type_text("X");
    assert_eq!(s.state.text, "secretX", "Control+N still goes to the end of a password");
}

/// A read-only field still moves with Control+N.
#[cfg(target_os = "macos")]
#[test]
fn a_read_only_field_still_moves_with_control_n_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Name", &mut s.text).width(300.0).read_only());
        });
    });
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('n'));
    hold(&mut s, Modifiers { shift: true, command: true, ..Modifiers::default() }, Key::Home);
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    let copied = format!("{:?}", s.out.commands);
    assert!(
        copied.contains("one two"),
        "Control+N went to the end, then Command+Shift+Home selected all: {copied}"
    );
}

#[test]
fn a_command_palette_closes_with_one_escape_and_starts_anew() {
    let mut sim = finder();
    sim.state.open = true;
    sim.idle(30);
    sim.type_text("zzz");
    sim.key(Key::Enter);
    assert!(sim.state.open, "there is nothing to run");
    sim.key(Key::Escape);
    assert!(!sim.state.open);
    sim.idle(60);
    sim.state.open = true;
    sim.idle(30);
    // Up from the first one goes to the last one, which scrolls into view.
    sim.key(Key::Up);
    sim.idle(30);
    sim.key(Key::Enter);
    assert_eq!(sim.state.chosen, Some(49));
}

#[test]
fn a_command_can_be_clicked() {
    let mut sim = finder();
    sim.ctx.set_accessibility(true);
    sim.state.open = true;
    sim.idle(60);
    let place = sim.node("Command 2").rect.center();
    sim.click(place);
    assert_eq!(sim.state.chosen, Some(2));
    sim.idle(60);
    assert!(!sim.state.open);
}

fn day(y: i32, m: u8, d: u8) -> Date {
    Date::new(y, m, d).expect("a day that exists")
}

fn calendar() -> Sim<Date> {
    let mut sim = Sim::new(day(2026, 12, 20), |ui, date| {
        region(ui, |ui| {
            let range = day(2026, 12, 5)..=day(2027, 2, 10);
            DatePicker::new("Due", date).range(range).names(CalendarNames::THAI).show(ui);
        });
    });
    sim.ctx.set_accessibility(true);
    sim.idle(2);
    sim
}

#[test]
fn a_day_is_picked_with_the_pointer() {
    let mut sim = calendar();
    assert!(sim.out.access.as_ref().is_some_and(|n| n.iter().any(|n| n.name.contains("Due"))));
    sim.click(vec2(80.0, 70.0));
    sim.idle(60);
    // The first of December 2026 is a Tuesday, so it lies right of where the 7th is.
    let (first, monday) = (sim.node("1 ธันวาคม 2569").rect, sim.node("7 ธันวาคม 2569").rect);
    assert!((first.min.x - monday.max.x).abs() < 0.5, "the week starts on Monday");
    sim.click(first.center());
    sim.idle(10);
    assert_eq!(sim.state, day(2026, 12, 20), "too early to be picked");
    let next = sim.node("เดือนถัดไป").rect.center();
    sim.click(next);
    sim.idle(10);
    let place = sim.node("15 มกราคม 2570").rect.center();
    sim.click(place);
    sim.idle(60);
    assert_eq!(sim.state, day(2027, 1, 15));
    let open = sim.out.access.as_ref().is_some_and(|n| n.iter().any(|n| n.name == "เดือนถัดไป"));
    assert!(!open, "it closes");
}

#[test]
fn a_day_is_picked_with_the_keyboard() {
    let mut sim = calendar();
    sim.click(vec2(80.0, 70.0));
    sim.idle(60);
    sim.key(Key::Down);
    sim.key(Key::Right);
    assert_eq!(sim.state, day(2026, 12, 28));
    sim.key(Key::PageDown);
    assert_eq!(sim.state, day(2027, 1, 28));
    sim.key(Key::PageDown);
    assert_eq!(sim.state, day(2027, 2, 10), "not past the last day");
    sim.key(Key::Enter);
    sim.idle(60);
    sim.key(Key::Left);
    assert_eq!(sim.state, day(2027, 2, 10), "a closed calendar takes no keys");
}

/// Command with Page Down still goes a month on, as Page Down does.
#[test]
fn command_page_keys_still_move_a_calendar_by_a_month() {
    let mut sim = calendar();
    sim.click(vec2(80.0, 70.0));
    sim.idle(60);
    sim.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    sim.key(Key::PageDown);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(sim.state, day(2027, 1, 20), "Command+PageDown still goes a month");
}

/// Command with Right still goes one day on, as Right does.
#[test]
fn command_arrows_still_move_a_calendar_by_a_day() {
    let mut sim = calendar();
    sim.click(vec2(80.0, 70.0));
    sim.idle(60);
    sim.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    sim.key(Key::Right);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(sim.state, day(2026, 12, 21), "Command+Right still goes a day");
}

// ---- Input that comes all at once, or ends without a click ----

#[test]
fn keys_and_letters_of_one_frame_keep_their_order() {
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| {
            let r = ui.text_field("Code", &mut s.text);
            s.rect = r.rect;
            s.clicks += u32::from(r.submitted(ui));
        });
    });
    s.click(s.state.rect.center());
    // A bar code scanner types faster than the window draws.
    let typed = |t: &str| Event::Text(t.into());
    s.frame([typed("a"), typed("b"), Event::Key(Key::Backspace), typed("c")]);
    s.idle(3);
    assert_eq!(s.state.text, "ac");
    s.frame([typed("d"), Event::Key(Key::Enter)]);
    s.idle(3);
    assert_eq!((s.state.text.as_str(), s.state.clicks), ("acd", 1));
}

#[test]
fn a_shortcut_that_is_over_in_one_frame_counts() {
    let mut s = Sim::new(0, |ui, n| *n += u32::from(ui.ctx.input.take_shortcut('s')));
    let held = Modifiers { ctrl: true, command: true, ..Modifiers::default() };
    let events = [
        Event::Modifiers(held),
        Event::Key(Key::Char('s')),
        Event::Modifiers(Modifiers::default()),
    ];
    s.frame(events);
    s.idle(2);
    assert_eq!(s.state, 1);
    assert_eq!(s.ctx.input.modifiers, Modifiers::default());
}

#[test]
fn a_secondary_click_stays_where_it_was() {
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| {
            let r = ui.button("Press me");
            s.rect = r.rect;
            s.clicks += u32::from(r.secondary_clicked);
        });
    });
    s.frame([Event::PointerMoved(s.state.rect.center())]);
    s.frame([Event::SecondaryClick, Event::PointerMoved(vec2(700.0, 500.0))]);
    s.idle(2);
    assert_eq!(s.state.clicks, 1);
}

#[test]
fn losing_the_window_is_not_a_click() {
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| {
            let r = ui.button("Delete");
            s.rects = vec![r.rect];
            s.clicks += u32::from(r.clicked);
            s.rects.push(ui.add(Toggle::new("", &mut s.on)).rect);
            s.rects.push(ui.segmented(&mut s.index, &["One", "Two"]).rect);
        });
    });
    let second = s.state.rects[2];
    let places = [
        s.state.rects[0].center(),
        s.state.rects[1].center(),
        vec2(second.max.x - 20.0, second.center().y),
    ];
    for at in places {
        s.frame([Event::PointerMoved(at)]);
        s.frame([Event::PointerDown]);
        s.frame([Event::Focus(false)]);
        s.frame([Event::Focus(true)]);
        s.idle(2);
    }
    assert_eq!((s.state.clicks, s.state.on, s.state.index), (0, false, 0));
}

#[test]
fn a_press_that_leaves_changes_neither_switch_nor_choice() {
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| {
            s.rects = vec![ui.add(Toggle::new("", &mut s.on)).rect];
            s.rects.push(ui.segmented(&mut s.index, &["One", "Two"]).rect);
        });
        let tabs = [(Icon::Star, "A"), (Icon::Star, "B")];
        s.changes += u32::from(ui.tab_bar(&mut 0, &tabs).changed);
    });
    let second = s.state.rects[1];
    let choice = vec2(second.max.x - 20.0, second.center().y);
    for at in [s.state.rects[0].center(), choice, vec2(440.0, 540.0)] {
        s.drag(at, vec2(at.x, 300.0));
    }
    assert_eq!((s.state.on, s.state.index, s.state.changes), (false, 0, 0));
}

#[test]
fn a_password_hides_where_its_words_are_from_every_key() {
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| s.rect = ui.add(TextField::new("Password", &mut s.text).password()).rect);
    });
    s.click(s.state.rect.center());
    s.type_text("two words");
    let held = Modifiers { ctrl: true, command: true, ..Modifiers::default() };
    s.frame([Event::Modifiers(held)]);
    s.key(Key::Backspace);
    assert_eq!(s.state.text, "two word");
    s.key(Key::Left);
    s.key(Key::Delete);
    assert_eq!(s.state.text, "two wor", "Command+Delete still removes one letter");
    hold(&mut s, Modifiers { command: true, ..Modifiers::default() }, Key::Backspace);
    assert_eq!(s.state.text, "two wo", "Command+Backspace still removes one letter");
}

// ---- Things that are on their way out ----

#[test]
fn a_sheet_that_closes_gets_no_clicks() {
    let mut s = Sim::new(Form { on: true, ..Form::default() }, |ui, s| {
        ui.sheet("pay", &mut s.on, (400.0, 300.0), |ui| {
            let r = ui.interact(Id::new("pay"), ui.available(), Sense::Click);
            s.rect = r.rect;
            s.clicks += u32::from(r.clicked);
        });
    });
    s.idle(90);
    s.frame([Event::PointerMoved(s.state.rect.center())]);
    s.frame([Event::Key(Key::Escape)]);
    s.frame([Event::PointerDown]);
    s.frame([Event::PointerUp]);
    s.idle(60);
    assert_eq!((s.state.on, s.state.clicks), (false, 0));
}

#[test]
fn a_double_click_on_a_menu_item_chooses_it_once() {
    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| {
            MenuButton::new("Edit").show(ui, |ui| {
                let r = ui.add(alovira_widgets::MenuItem::new("Duplicate"));
                s.rect = r.rect;
                s.clicks += u32::from(r.clicked);
            });
        });
    });
    s.click(vec2(70.0, 65.0));
    s.idle(60);
    s.click(s.state.rect.center());
    s.frame([Event::PointerDown]);
    s.frame([Event::PointerUp]);
    s.idle(60);
    assert_eq!(s.state.clicks, 1);
}

// ---- Layers ----

#[test]
fn a_click_on_the_page_does_not_bring_it_above_what_floats() {
    let mut s = Sim::new(false, |ui, clicked| {
        ui.interact(Id::new("page"), rect(0.0, 0.0, 800.0, 600.0), Sense::Click);
        let place = rect(100.0, 100.0, 100.0, 100.0);
        let surface = ui.surface;
        ui.layer(alovira_core::Order::Content, Id::new("cover"), place, surface, |ui| {
            *clicked |= ui.interact(Id::new("on top"), place, Sense::Click).clicked;
        });
    });
    s.click(vec2(500.0, 500.0));
    s.click(vec2(150.0, 150.0));
    assert!(s.state, "the page covered what lies above it");
}

fn twice<S>(s: &mut Sim<S>, at: Vec2) {
    s.click(at);
    s.frame([Event::PointerMoved(at)]);
    s.frame([Event::PointerDown]);
    s.frame([Event::PointerUp]);
}

fn thrice<S>(s: &mut Sim<S>, at: Vec2) {
    twice(s, at);
    s.frame([Event::PointerDown]);
    s.frame([Event::PointerUp]);
}

fn copied(s: &Sim<Form>, text: &str) -> bool {
    s.out.commands.iter().any(|c| matches!(c, Command::Copy(t) if t == text))
}

#[test]
fn a_double_click_selects_the_word() {
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    twice(&mut s, vec2(78.0, 65.0));
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(copied(&s, "one"), "a double click selects the word: {:?}", s.out.commands);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.type_text("X");
    assert_eq!(s.state.text, "X two three", "typing replaces the word that was double clicked");
}

#[test]
fn a_drag_after_a_double_click_selects_by_words() {
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(78.0, 65.0));
    s.frame([Event::PointerMoved(vec2(78.0, 65.0))]);
    s.frame([Event::PointerDown]);
    s.frame([Event::PointerMoved(vec2(100.0, 65.0))]);
    s.frame([Event::PointerUp]);
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(
        copied(&s, "one two"),
        "a drag after a double click selects whole words: {:?}",
        s.out.commands
    );
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.type_text("Y");
    assert_eq!(s.state.text, "Y three");
}

#[test]
fn a_triple_click_selects_the_line() {
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    thrice(&mut s, vec2(78.0, 65.0));
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(copied(&s, "one two three"), "a triple click selects the line: {:?}", s.out.commands);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.type_text("Z");
    assert_eq!(s.state.text, "Z", "typing replaces the line that was triple clicked");

    let mut s = Sim::new(
        Form { text: "one two\nthree four".into(), ..Form::default() },
        many_lines_anywhere,
    );
    thrice(&mut s, vec2(90.0, 70.0));
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(
        copied(&s, "one two"),
        "a triple click selects the paragraph of a field with several rows: {:?}",
        s.out.commands
    );
}

#[test]
fn a_password_double_click_does_not_select_the_word() {
    let mut s = Sim::new(Form { text: "secret word".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| s.rect = ui.add(TextField::new("Password", &mut s.text).password()).rect);
    });
    let at = vec2(s.state.rect.min.x + 20.0, s.state.rect.center().y);
    twice(&mut s, at);
    s.type_text("X");
    assert_eq!(s.state.text, "sXecret word", "a password keeps a double click to the caret");
}

#[test]
fn a_read_only_field_still_selects_with_a_double_click() {
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Name", &mut s.text).width(300.0).read_only());
        });
    });
    twice(&mut s, vec2(78.0, 65.0));
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(copied(&s, "one"), "a read-only field still selects the word: {:?}", s.out.commands);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.type_text("Z");
    assert_eq!(s.state.text, "one two");
}

#[cfg(target_os = "macos")]
#[test]
fn option_right_and_shift_move_by_words_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Right);
    s.type_text("X");
    assert_eq!(s.state.text, "oneX two three", "Option+Right moves one word");
    hold(&mut s, Modifiers { shift: true, alt: true, ..Modifiers::default() }, Key::Right);
    s.type_text("Y");
    assert_eq!(s.state.text, "oneXY three", "Option+Shift+Right selects the next word");
}

#[cfg(target_os = "macos")]
#[test]
fn option_left_still_moves_one_letter_of_a_password_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "secret word".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| s.rect = ui.add(TextField::new("Password", &mut s.text).password()).rect);
    });
    s.click(s.state.rect.center());
    s.key(Key::End);
    hold(&mut s, option, Key::Left);
    s.type_text("X");
    assert_eq!(s.state.text, "secret worXd", "Option+Left still moves one letter of a password");
}

#[cfg(target_os = "macos")]
#[test]
fn a_read_only_field_still_moves_by_words_with_option_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Name", &mut s.text).width(300.0).read_only());
        });
    });
    s.click(vec2(300.0, 65.0));
    hold(&mut s, option, Key::Left);
    s.type_text("Z");
    assert_eq!(s.state.text, "one two");
    hold(&mut s, Modifiers { shift: true, alt: true, ..Modifiers::default() }, Key::Left);
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(
        copied(&s, "one "),
        "Option+Shift still selects a word of a read-only field: {:?}",
        s.out.commands
    );
}

#[test]
fn a_drag_after_a_triple_click_selects_by_lines() {
    let mut s = Sim::new(
        Form { text: "one two\nthree four".into(), ..Form::default() },
        many_lines_anywhere,
    );
    twice(&mut s, vec2(90.0, 70.0));
    s.frame([Event::PointerDown]);
    s.frame([Event::PointerMoved(vec2(90.0, 95.0))]);
    s.frame([Event::PointerUp]);
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(
        copied(&s, "one two\nthree four"),
        "a drag after a triple click selects whole lines: {:?}",
        s.out.commands
    );
}

#[test]
fn a_drag_back_after_a_double_click_selects_by_words() {
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(160.0, 65.0));
    s.frame([Event::PointerMoved(vec2(160.0, 65.0))]);
    s.frame([Event::PointerDown]);
    s.frame([Event::PointerMoved(vec2(78.0, 65.0))]);
    s.frame([Event::PointerUp]);
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(
        copied(&s, "one two three"),
        "a drag back after a double click selects whole words: {:?}",
        s.out.commands
    );
}

#[test]
fn a_fourth_click_places_the_caret() {
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    thrice(&mut s, vec2(78.0, 65.0));
    s.frame([Event::PointerDown]);
    s.frame([Event::PointerUp]);
    s.type_text("Q");
    assert_eq!(s.state.text, "onQe two three", "a fourth click places the caret");
}

#[test]
fn a_password_triple_click_does_not_select_the_line() {
    let mut s = Sim::new(Form { text: "secret word".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| s.rect = ui.add(TextField::new("Password", &mut s.text).password()).rect);
    });
    let at = vec2(s.state.rect.min.x + 20.0, s.state.rect.center().y);
    thrice(&mut s, at);
    s.type_text("X");
    assert_eq!(s.state.text, "sXecret word", "a password keeps a triple click to the caret");
}

#[test]
fn a_read_only_field_still_selects_with_a_triple_click() {
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Name", &mut s.text).width(300.0).read_only());
        });
    });
    thrice(&mut s, vec2(78.0, 65.0));
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(
        copied(&s, "one two"),
        "a read-only field still selects the line: {:?}",
        s.out.commands
    );
}

#[cfg(target_os = "macos")]
#[test]
fn option_moves_by_words_of_a_search_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Find", &mut s.text).width(300.0).search());
        });
    });
    s.click(vec2(120.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Delete);
    assert_eq!(s.state.text, " two", "Option+Delete removes the first word of the search");
    s.key(Key::End);
    hold(&mut s, option, Key::Backspace);
    assert_eq!(s.state.text, " ", "Option+Backspace removes the last word of the search");
    s.type_text("two");
    s.key(Key::End);
    hold(&mut s, option, Key::Left);
    s.type_text("X");
    assert_eq!(s.state.text, " Xtwo", "Option+Left moves one word of the search");
    s.key(Key::End);
    hold(&mut s, option, Key::Up);
    s.type_text("Y");
    assert_eq!(s.state.text, "Y Xtwo", "Option+Up goes to the start of the search");
}

#[cfg(target_os = "macos")]
#[test]
fn option_leaves_a_field_while_an_input_method_composes_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "ab".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.frame([Event::Compose("にほ".into(), Some(6))]);
    hold(&mut s, option, Key::Left);
    hold(&mut s, option, Key::Right);
    hold(&mut s, option, Key::Delete);
    s.frame([Event::Compose(String::new(), None)]);
    s.idle(2);
    assert_eq!(s.state.text, "ab", "Option leaves the field while the input method composes");
}

/// Option+Backspace and Command+Backspace leave a field while an input method is composing.
#[cfg(target_os = "macos")]
#[test]
fn option_backspace_and_command_backspace_leave_a_composing_field_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "ab".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.frame([Event::Compose("にほ".into(), Some(6))]);
    hold(&mut s, option, Key::Backspace);
    s.frame([Event::Compose(String::new(), None)]);
    s.idle(2);
    assert_eq!(
        s.state.text, "ab",
        "Option+Backspace leaves the field while the input method composes"
    );

    let mut s = Sim::new(Form { text: "ab".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.frame([Event::Compose("にほ".into(), Some(6))]);
    hold(&mut s, COMMAND, Key::Backspace);
    s.frame([Event::Compose(String::new(), None)]);
    s.idle(2);
    assert_eq!(
        s.state.text, "ab",
        "Command+Backspace leaves the field while the input method composes"
    );
}

#[cfg(target_os = "macos")]
#[test]
fn a_double_click_selects_a_thai_word() {
    let mut s = Sim::new(Form { text: "ที่นี่ ครับ".into(), ..Form::default() }, field);
    twice(&mut s, vec2(70.0, 65.0));
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(
        copied(&s, "นี่"),
        "a double click selects the Thai word under the pointer: {:?}",
        s.out.commands
    );
}

/// On macOS, Option with Up goes to the start of a palette query, and leaves the list where it is.
#[cfg(target_os = "macos")]
#[test]
fn option_moves_to_the_ends_of_a_palette_query_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut sim = finder();
    sim.state.open = true;
    sim.idle(30);
    sim.type_text("4");
    sim.idle(2);
    sim.frame([Event::Modifiers(option), Event::Key(Key::Up)]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.type_text("1");
    sim.idle(2);
    sim.key(Key::Enter);
    sim.idle(40);
    assert_eq!(sim.state.chosen, Some(14), "Option+Up went to the start, and the query became 14");

    sim.state.open = true;
    sim.idle(30);
    sim.type_text("1");
    sim.idle(2);
    sim.key(Key::Home);
    sim.frame([Event::Modifiers(option), Event::Key(Key::Down)]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.type_text("4");
    sim.idle(2);
    sim.key(Key::Enter);
    sim.idle(40);
    assert_eq!(sim.state.chosen, Some(14), "Option+Down went to the end, and the query became 14");
}

/// Option+Delete removes the next word of a palette query.
#[cfg(target_os = "macos")]
#[test]
fn option_delete_removes_the_next_word_of_a_palette_query_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut sim = finder();
    sim.state.open = true;
    sim.idle(30);
    sim.type_text("one two");
    sim.idle(2);
    sim.key(Key::Home);
    sim.frame([Event::Modifiers(option), Event::Key(Key::Delete)]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.idle(2);
    sim.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('a'))]);
    sim.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(
        sim.out.commands.iter().any(|c| matches!(c, Command::Copy(t) if t == " two")),
        "Option+Delete removes the first word of the palette query: {:?}",
        sim.out.commands
    );
}

#[test]
fn a_shift_click_selects_up_to_the_click() {
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(78.0, 65.0));
    s.frame([Event::Modifiers(Modifiers { shift: true, ..Modifiers::default() })]);
    s.click(vec2(160.0, 65.0));
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(copied(&s, "e two three"), "Shift+click selects up to the click: {:?}", s.out.commands);
}

#[test]
fn typing_replaces_the_word_of_a_double_click() {
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    twice(&mut s, vec2(78.0, 65.0));
    s.type_text("X");
    assert_eq!(s.state.text, "X two three", "typing replaces the word of a double click");
}

#[test]
fn a_drag_past_the_edge_keeps_selecting() {
    let long = (0..40).map(|i| format!("word{i}")).collect::<Vec<_>>().join(" ");
    let mut s = Sim::new(Form { text: long.clone(), ..Form::default() }, field);
    s.click(vec2(80.0, 65.0));
    s.frame([Event::PointerDown]);
    s.frame([Event::PointerMoved(vec2(700.0, 65.0))]);
    s.idle(20);
    s.frame([Event::PointerUp]);
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(
        copied(&s, &long),
        "a drag past the edge selects the rest of the line: {:?}",
        s.out.commands
    );

    let lines = (0..20).map(|i| format!("line {i}")).collect::<Vec<_>>().join("\n");
    let mut s = Sim::new(Form { text: lines, ..Form::default() }, many_lines_anywhere);
    s.click(vec2(90.0, 70.0));
    s.frame([Event::PointerDown]);
    s.frame([Event::PointerMoved(vec2(90.0, 400.0))]);
    s.idle(40);
    s.frame([Event::PointerUp]);
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    let down = s.out.commands.iter().find_map(|c| match c {
        Command::Copy(t) => Some(t.as_str()),
        _ => None,
    });
    // The field shows four rows, so a later line means the drag kept going past the bottom.
    assert!(
        down.is_some_and(|t| t.contains("line 10") && t.contains('\n')),
        "a drag past the bottom selects lines below the field: {:?}",
        s.out.commands
    );
}

#[cfg(target_os = "macos")]
#[test]
fn option_shift_down_selects_to_the_end_of_the_paragraph_on_macos() {
    let select = Modifiers { shift: true, alt: true, ..Modifiers::default() };
    let mut s =
        Sim::new(Form { text: "one two\nthree four\nfive".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Home);
    hold(&mut s, select, Key::Down);
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(
        copied(&s, "one two"),
        "Option+Shift+Down selects to the end of the paragraph: {:?}",
        s.out.commands
    );
}

/// On macOS, Option with Left or Right still moves by words when some of the text is selected.
#[cfg(target_os = "macos")]
#[test]
fn option_moves_by_words_of_a_selection_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    twice(&mut s, vec2(78.0, 65.0));
    hold(&mut s, option, Key::Right);
    s.type_text("X");
    assert_eq!(
        s.state.text, "one twoX three",
        "Option+Right leaves the selected word for the next"
    );

    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('a'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    hold(&mut s, option, Key::Left);
    s.type_text("X");
    assert_eq!(
        s.state.text, "one two Xthree",
        "Option+Left leaves a whole selection for the last word"
    );

    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    s.key(Key::Left);
    s.frame([Event::Modifiers(Modifiers { shift: true, ..Modifiers::default() })]);
    s.key(Key::Left);
    s.frame([Event::Modifiers(Modifiers::default())]);
    hold(&mut s, option, Key::Left);
    s.type_text("X");
    assert_eq!(
        s.state.text, "one two Xthree",
        "Option+Left leaves a selection for the start of the word"
    );
}

#[test]
fn a_plain_arrow_still_collapses_a_selection() {
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    twice(&mut s, vec2(78.0, 65.0));
    s.key(Key::Right);
    s.type_text("X");
    assert_eq!(s.state.text, "oneX two three", "Right still collapses a selection to its end");
}

#[cfg(target_os = "macos")]
#[test]
fn option_deletes_a_selected_word_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    twice(&mut s, vec2(78.0, 65.0));
    hold(&mut s, option, Key::Backspace);
    assert_eq!(s.state.text, " two three", "Option+Backspace removes the selected word");

    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    twice(&mut s, vec2(78.0, 65.0));
    hold(&mut s, option, Key::Delete);
    assert_eq!(s.state.text, " two three", "Option+Delete removes the selected word");
}

#[cfg(target_os = "macos")]
#[test]
fn command_left_after_a_double_click_goes_to_the_start_on_macos() {
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    twice(&mut s, vec2(78.0, 65.0));
    hold(&mut s, COMMAND, Key::Left);
    s.type_text("X");
    assert_eq!(s.state.text, "Xone two three", "Command+Left leaves a selected word for the start");
}

#[cfg(target_os = "macos")]
#[test]
fn option_moves_around_punctuation_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "hello, world".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Right);
    s.type_text("X");
    assert_eq!(s.state.text, "helloX, world", "Option+Right stops at the end of the first word");
    s.key(Key::Home);
    hold(&mut s, option, Key::Right);
    hold(&mut s, option, Key::Right);
    s.type_text("Y");
    assert_eq!(s.state.text, "helloX, worldY", "the next Option+Right goes to the next word");
    s.key(Key::End);
    hold(&mut s, option, Key::Left);
    s.type_text("Z");
    assert_eq!(s.state.text, "helloX, ZworldY", "Option+Left goes to the start of the last word");

    let mut s = Sim::new(Form { text: "hello, world".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Delete);
    assert_eq!(
        s.state.text, ", world",
        "Option+Delete removes the first word and leaves the comma"
    );
}

#[cfg(target_os = "macos")]
#[test]
fn a_password_option_left_of_a_selection_goes_to_the_start_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "secret word".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| s.rect = ui.add(TextField::new("Password", &mut s.text).password()).rect);
    });
    s.click(s.state.rect.center());
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('a'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    hold(&mut s, option, Key::Left);
    s.type_text("X");
    assert_eq!(
        s.state.text, "Xsecret word",
        "Option+Left of a password selection goes to the start, and keeps the words hidden"
    );
}

#[cfg(target_os = "macos")]
#[test]
fn option_right_at_the_end_of_a_line_goes_to_the_next_word_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s =
        Sim::new(Form { text: "one two\nthree four".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Home);
    s.key(Key::End);
    hold(&mut s, option, Key::Right);
    s.type_text("X");
    assert_eq!(
        s.state.text, "one two\nthreeX four",
        "Option+Right at the end of a line goes to the next word"
    );
}

/// Control+Shift+H, Control+Shift+D and Control+Shift+K still delete, as the keys without Shift do.
#[cfg(target_os = "macos")]
#[test]
fn control_shift_h_d_and_k_still_delete_on_macos() {
    let select = Modifiers { shift: true, ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, select, Key::Char('h'));
    assert_eq!(s.state.text, "one tw", "Control+Shift+H still deletes the letter before the caret");
    s.key(Key::Home);
    hold(&mut s, select, Key::Char('d'));
    assert_eq!(s.state.text, "ne tw", "Control+Shift+D still deletes the letter after the caret");
    s.key(Key::Home);
    hold(&mut s, select, Key::Char('k'));
    assert_eq!(s.state.text, "", "Control+Shift+K still deletes to the end of the line");
}

/// Command+Z takes back a word that Option+Backspace removed.
#[cfg(target_os = "macos")]
#[test]
fn undo_takes_back_an_option_backspace_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, option, Key::Backspace);
    assert_eq!(s.state.text, "one two ", "Option+Backspace removes the last word");
    hold(&mut s, COMMAND, Key::Char('z'));
    assert_eq!(s.state.text, "one two three", "Command+Z puts the word back");
}

/// Option+Shift+Backspace and Option+Shift+Delete still remove a word.
#[cfg(target_os = "macos")]
#[test]
fn option_shift_backspace_and_delete_remove_a_word_on_macos() {
    let option_shift = Modifiers { shift: true, alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, option_shift, Key::Backspace);
    assert_eq!(s.state.text, "one two ", "Option+Shift+Backspace removes the last word");

    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option_shift, Key::Delete);
    s.type_text("X");
    assert_eq!(s.state.text, "X two three", "Option+Shift+Delete removes the first word");
}

/// Command with Option still goes to the ends, as Command does without Option.
#[cfg(target_os = "macos")]
#[test]
fn command_option_still_goes_to_the_ends_on_macos() {
    let command_option = Modifiers { command: true, alt: true, ..Modifiers::default() };
    let mut s =
        Sim::new(Form { text: "one two\nthree four".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Down);
    s.key(Key::End);
    hold(&mut s, command_option, Key::Left);
    s.type_text("X");
    assert_eq!(
        s.state.text, "one two\nXthree four",
        "Command+Option+Left goes to the start of the line"
    );
    s.key(Key::End);
    hold(&mut s, command_option, Key::Up);
    s.type_text("Y");
    assert_eq!(
        s.state.text, "Yone two\nXthree four",
        "Command+Option+Up goes to the start of the text"
    );

    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, command_option, Key::Backspace);
    assert_eq!(s.state.text, "", "Command+Option+Backspace clears the line");
}

/// A hover after a double click keeps the word that was selected.
#[test]
fn hover_keeps_the_word_of_a_double_click() {
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    twice(&mut s, vec2(78.0, 65.0));
    s.frame([Event::PointerMoved(vec2(400.0, 65.0))]);
    s.idle(2);
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(copied(&s, "one"), "a hover keeps the word of a double click: {:?}", s.out.commands);
}

/// Command+Z takes back typing that replaced a double-clicked word.
#[test]
fn undo_takes_back_typing_over_a_double_clicked_word() {
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    twice(&mut s, vec2(78.0, 65.0));
    s.type_text("X");
    hold(&mut s, COMMAND, Key::Char('z'));
    assert_eq!(s.state.text, "one two three", "Command+Z puts the double-clicked word back");
}

/// Option+Shift+Right extends a word that a double click selected.
#[cfg(target_os = "macos")]
#[test]
fn option_shift_right_extends_a_double_clicked_word_on_macos() {
    let option_shift = Modifiers { shift: true, alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    twice(&mut s, vec2(78.0, 65.0));
    hold(&mut s, option_shift, Key::Right);
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(
        copied(&s, "one two"),
        "Option+Shift+Right extends a double-clicked word: {:?}",
        s.out.commands
    );
}

/// Option+Backspace and Option+Delete leave a read-only field, and leave the ends of the text.
#[cfg(target_os = "macos")]
#[test]
fn option_delete_leaves_a_read_only_field_and_the_ends_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.add(TextField::new("Name", &mut s.text).width(300.0).read_only());
        });
    });
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, option, Key::Backspace);
    assert_eq!(s.state.text, "one two", "Option+Backspace leaves a read-only field");
    s.key(Key::Home);
    hold(&mut s, option, Key::Delete);
    assert_eq!(s.state.text, "one two", "Option+Delete leaves a read-only field");

    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, option, Key::Delete);
    assert_eq!(s.state.text, "one two three", "Option+Delete at the end leaves the text");
    s.key(Key::Home);
    hold(&mut s, option, Key::Backspace);
    assert_eq!(s.state.text, "one two three", "Option+Backspace at the start leaves the text");
}

/// Command+Option+Left still moves one letter of a password.
#[cfg(target_os = "macos")]
#[test]
fn command_option_left_still_moves_one_letter_of_a_password_on_macos() {
    let command_option = Modifiers { command: true, alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "secret word".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| s.rect = ui.add(TextField::new("Password", &mut s.text).password()).rect);
    });
    s.click(s.state.rect.center());
    s.key(Key::End);
    hold(&mut s, command_option, Key::Left);
    s.type_text("X");
    assert_eq!(
        s.state.text, "secret worXd",
        "Command+Option+Left still moves one letter of a password"
    );
}

/// Option from leading punctuation goes to the next word.
#[cfg(target_os = "macos")]
#[test]
fn option_from_leading_punctuation_goes_to_the_next_word_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: ", hello".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Right);
    s.type_text("X");
    assert_eq!(s.state.text, ", helloX", "Option+Right from a leading comma goes to the next word");

    let mut s = Sim::new(Form { text: ", hello".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, option, Key::Left);
    s.type_text("Y");
    assert_eq!(
        s.state.text, ", Yhello",
        "Option+Left goes to the start of the word after the comma"
    );
}

/// Command with Option still deletes to the end of the line.
#[cfg(target_os = "macos")]
#[test]
fn command_option_delete_still_goes_to_the_end_of_the_line_on_macos() {
    let command_option = Modifiers { command: true, alt: true, ..Modifiers::default() };
    let mut s =
        Sim::new(Form { text: "one two\nthree four".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Home);
    hold(&mut s, command_option, Key::Delete);
    assert_eq!(s.state.text, "\nthree four", "Command+Option+Delete goes to the end of the line");
}

/// Control with Option still moves by words, as Option does.
#[cfg(target_os = "macos")]
#[test]
fn control_option_left_moves_by_words_on_macos() {
    let control_option = Modifiers { ctrl: true, alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, control_option, Key::Left);
    s.type_text("X");
    assert_eq!(s.state.text, "one two Xthree", "Control+Option+Left moves one word");
}

/// Control+Y leaves what Option+Backspace removed, because that is no kill.
#[cfg(target_os = "macos")]
#[test]
fn control_y_leaves_what_option_backspace_removed_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, option, Key::Backspace);
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(s.state.text, "one two ", "Control+Y leaves what Option+Backspace removed");
}

/// Option+Shift+Left of a selected word takes the selection back to its start, as on macOS.
#[cfg(target_os = "macos")]
#[test]
fn option_shift_left_of_a_selected_word_goes_to_its_start_on_macos() {
    let option_shift = Modifiers { shift: true, alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    twice(&mut s, vec2(78.0, 65.0));
    hold(&mut s, option_shift, Key::Left);
    s.type_text("X");
    assert_eq!(
        s.state.text, "Xone two three",
        "Option+Shift+Left of a selected word goes to the start of that word"
    );
}

/// Option+Shift+Left still selects one letter of a password.
#[cfg(target_os = "macos")]
#[test]
fn option_shift_left_still_selects_one_letter_of_a_password_on_macos() {
    let option_shift = Modifiers { shift: true, alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "secret word".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| s.rect = ui.add(TextField::new("Password", &mut s.text).password()).rect);
    });
    s.click(s.state.rect.center());
    s.key(Key::End);
    hold(&mut s, option_shift, Key::Left);
    s.type_text("X");
    assert_eq!(
        s.state.text, "secret worX",
        "Option+Shift+Left still selects one letter of a password"
    );
}

/// Option+Delete at the end of a line removes the next word across the line break, as on macOS.
#[cfg(target_os = "macos")]
#[test]
fn option_delete_at_the_end_of_a_line_takes_the_next_word_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s =
        Sim::new(Form { text: "one two\nthree four".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::End);
    hold(&mut s, option, Key::Delete);
    assert_eq!(
        s.state.text, "one two four",
        "Option+Delete at the end of a line takes the next word"
    );
}

/// Option+Backspace at the start of a line removes the previous word across the line break, as on macOS.
#[cfg(target_os = "macos")]
#[test]
fn option_backspace_at_the_start_of_a_line_takes_the_previous_word_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s =
        Sim::new(Form { text: "one two\nthree four".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Down);
    s.key(Key::Home);
    hold(&mut s, option, Key::Backspace);
    assert_eq!(
        s.state.text, "one three four",
        "Option+Backspace at the start of a line takes the previous word"
    );
}

/// Command+Z takes back a word that Option+Delete removed.
#[cfg(target_os = "macos")]
#[test]
fn undo_takes_back_an_option_delete_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Delete);
    assert_eq!(s.state.text, " two three", "Option+Delete removes the first word");
    hold(&mut s, COMMAND, Key::Char('z'));
    assert_eq!(s.state.text, "one two three", "Command+Z puts the word back");
}

/// Control with Option still removes a word, as Option does.
#[cfg(target_os = "macos")]
#[test]
fn control_option_backspace_removes_a_word_on_macos() {
    let control_option = Modifiers { ctrl: true, alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, control_option, Key::Backspace);
    assert_eq!(s.state.text, "one two ", "Control+Option+Backspace removes the last word");
}

/// Command with Option and Shift still selects to the start of the line.
#[cfg(target_os = "macos")]
#[test]
fn command_option_shift_left_selects_to_the_start_of_the_line_on_macos() {
    let command_option_shift =
        Modifiers { command: true, alt: true, shift: true, ..Modifiers::default() };
    let mut s =
        Sim::new(Form { text: "one two\nthree four".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Down);
    s.key(Key::End);
    hold(&mut s, command_option_shift, Key::Left);
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(
        copied(&s, "three four"),
        "Command+Option+Shift+Left selects to the start of the line: {:?}",
        s.out.commands
    );
}

/// Command with Option still goes to the end of the line.
#[cfg(target_os = "macos")]
#[test]
fn command_option_right_still_goes_to_the_end_of_the_line_on_macos() {
    let command_option = Modifiers { command: true, alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, command_option, Key::Right);
    s.type_text("X");
    assert_eq!(s.state.text, "one two threeX", "Command+Option+Right goes to the end of the line");
}

/// Option+Shift+Right still selects one letter of a password.
#[cfg(target_os = "macos")]
#[test]
fn option_shift_right_still_selects_one_letter_of_a_password_on_macos() {
    let option_shift = Modifiers { shift: true, alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "secret word".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| s.rect = ui.add(TextField::new("Password", &mut s.text).password()).rect);
    });
    s.click(s.state.rect.center());
    s.key(Key::Home);
    hold(&mut s, option_shift, Key::Right);
    s.type_text("X");
    assert_eq!(
        s.state.text, "Xecret word",
        "Option+Shift+Right still selects one letter of a password"
    );
}

/// Option+Left after a triple click goes to the start of the last word.
#[cfg(target_os = "macos")]
#[test]
fn option_left_after_a_triple_click_goes_to_the_last_word_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    thrice(&mut s, vec2(78.0, 65.0));
    hold(&mut s, option, Key::Left);
    s.type_text("X");
    assert_eq!(
        s.state.text, "one two Xthree",
        "Option+Left after a triple click goes to the start of the last word"
    );
}

/// Command+Shift+Z puts back a word that Option+Backspace removed and Command+Z took back.
#[cfg(target_os = "macos")]
#[test]
fn redo_puts_back_an_option_backspace_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, option, Key::Backspace);
    hold(&mut s, COMMAND, Key::Char('z'));
    hold(&mut s, Modifiers { shift: true, ..COMMAND }, Key::Char('z'));
    assert_eq!(s.state.text, "one two ", "Command+Shift+Z puts the Option+Backspace back");
}

/// Option+Backspace removes a whole selection.
#[cfg(target_os = "macos")]
#[test]
fn option_backspace_removes_a_whole_selection_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('a'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    hold(&mut s, option, Key::Backspace);
    assert_eq!(s.state.text, "", "Option+Backspace removes the whole selection");
}

/// Option+Delete at the end of the text removes a trailing line break.
#[cfg(target_os = "macos")]
#[test]
fn option_delete_removes_a_trailing_line_break_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two\n".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Home);
    s.key(Key::End);
    hold(&mut s, option, Key::Delete);
    assert_eq!(s.state.text, "one two", "Option+Delete removes the trailing line break");
}

/// Option moves and deletes by words around an emoji.
#[cfg(target_os = "macos")]
#[test]
fn option_moves_and_deletes_by_words_around_an_emoji_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "hello 😀 world".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Right);
    s.type_text("X");
    assert_eq!(s.state.text, "helloX 😀 world", "Option+Right stops at the end of the first word");
    s.key(Key::End);
    hold(&mut s, option, Key::Left);
    s.type_text("Y");
    assert_eq!(s.state.text, "helloX 😀 Yworld", "Option+Left goes to the start of the last word");

    let mut s = Sim::new(Form { text: "hello 😀 world".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Delete);
    assert_eq!(s.state.text, " 😀 world", "Option+Delete removes the first word before the emoji");
}

/// Option+Right still moves by words of mixed Thai and Latin text.
#[cfg(target_os = "macos")]
#[test]
fn option_right_moves_by_words_of_mixed_thai_and_latin_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one ที่นี่ two".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Right);
    s.type_text("X");
    assert_eq!(s.state.text, "oneX ที่นี่ two", "Option+Right stops at the end of the Latin word");
}

/// Option+Shift+Up selects to the start of the paragraph.
#[cfg(target_os = "macos")]
#[test]
fn option_shift_up_selects_to_the_start_of_the_paragraph_on_macos() {
    let option_shift = Modifiers { shift: true, alt: true, ..Modifiers::default() };
    let mut s =
        Sim::new(Form { text: "one two\nthree four".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Down);
    s.key(Key::End);
    hold(&mut s, option_shift, Key::Up);
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(
        copied(&s, "three four"),
        "Option+Shift+Up selects to the start of the paragraph: {:?}",
        s.out.commands
    );
}

/// Option+Backspace removes the last word of a palette query, and Command with Option goes to the start.
#[cfg(target_os = "macos")]
#[test]
fn option_backspace_and_command_option_edit_a_palette_query_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let command_option = Modifiers { command: true, alt: true, ..Modifiers::default() };
    let mut sim = finder();
    sim.state.open = true;
    sim.idle(30);
    sim.type_text("one two");
    sim.idle(2);
    sim.key(Key::End);
    sim.frame([Event::Modifiers(option), Event::Key(Key::Backspace)]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.idle(2);
    sim.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('a'))]);
    sim.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(
        sim.out.commands.iter().any(|c| matches!(c, Command::Copy(t) if t == "one ")),
        "Option+Backspace removes the last word of the palette query: {:?}",
        sim.out.commands
    );

    let mut sim = finder();
    sim.state.open = true;
    sim.idle(30);
    sim.type_text("one two");
    sim.idle(2);
    sim.key(Key::End);
    sim.frame([Event::Modifiers(command_option), Event::Key(Key::Left)]);
    sim.frame([Event::Modifiers(Modifiers::default())]);
    sim.idle(2);
    sim.type_text("X");
    sim.idle(2);
    sim.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('a'))]);
    sim.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(
        sim.out.commands.iter().any(|c| matches!(c, Command::Copy(t) if t == "Xone two")),
        "Command+Option+Left goes to the start of the palette query: {:?}",
        sim.out.commands
    );
}

/// Option+Backspace leaves a disabled field.
#[cfg(target_os = "macos")]
#[test]
fn option_backspace_leaves_a_disabled_field_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            ui.enabled(false, |ui| {
                ui.add(TextField::new("Name", &mut s.text).width(300.0));
            });
        });
    });
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, option, Key::Backspace);
    assert_eq!(s.state.text, "one two", "Option+Backspace leaves a disabled field");
}

/// Option+Up leaves a field while an input method is composing.
#[cfg(target_os = "macos")]
#[test]
fn option_up_leaves_a_composing_field_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "ab".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.frame([Event::Compose("にほ".into(), Some(6))]);
    hold(&mut s, option, Key::Up);
    s.frame([Event::Compose(String::new(), None)]);
    s.idle(2);
    assert_eq!(s.state.text, "ab", "Option+Up leaves the field while the input method composes");
}

/// Option+Shift+Right from the start selects the first word.
#[cfg(target_os = "macos")]
#[test]
fn option_shift_right_from_the_start_selects_the_first_word_on_macos() {
    let option_shift = Modifiers { shift: true, alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option_shift, Key::Right);
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(
        copied(&s, "one"),
        "Option+Shift+Right from the start selects the first word: {:?}",
        s.out.commands
    );
}

/// Option+Backspace after a trailing space removes the last word and that space, as on macOS.
#[cfg(target_os = "macos")]
#[test]
fn option_backspace_after_a_trailing_space_takes_the_last_word_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two ".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, option, Key::Backspace);
    assert_eq!(
        s.state.text, "one ",
        "Option+Backspace after a trailing space takes the last word and that space"
    );

    let mut s = Sim::new(Form { text: "one two ".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    s.key(Key::Left);
    hold(&mut s, option, Key::Backspace);
    assert_eq!(
        s.state.text, "one  ",
        "Option+Backspace before a trailing space takes the last word and leaves the space"
    );
}

/// Option+Backspace and Option+Delete from the middle of a word take the letters on that side.
#[cfg(target_os = "macos")]
#[test]
fn option_from_the_middle_of_a_word_takes_that_side_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "hello".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    s.key(Key::Right);
    s.key(Key::Right);
    hold(&mut s, option, Key::Backspace);
    assert_eq!(s.state.text, "llo", "Option+Backspace from the middle of a word takes the start");

    let mut s = Sim::new(Form { text: "hello".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    s.key(Key::Right);
    s.key(Key::Right);
    hold(&mut s, option, Key::Delete);
    assert_eq!(s.state.text, "he", "Option+Delete from the middle of a word takes the end");

    let mut s = Sim::new(Form { text: "hello".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    s.key(Key::Right);
    s.key(Key::Right);
    hold(&mut s, option, Key::Left);
    s.type_text("X");
    assert_eq!(s.state.text, "Xhello", "Option+Left from the middle of a word goes to its start");

    let mut s = Sim::new(Form { text: "hello".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    s.key(Key::Right);
    s.key(Key::Right);
    hold(&mut s, option, Key::Right);
    s.type_text("X");
    assert_eq!(s.state.text, "helloX", "Option+Right from the middle of a word goes to its end");
}

/// Option+Right from a comma with no space goes to the end of the next word.
#[cfg(target_os = "macos")]
#[test]
fn option_right_from_a_comma_without_a_space_goes_to_the_next_word_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "hello,world".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    for _ in 0..5 {
        s.key(Key::Right);
    }
    hold(&mut s, option, Key::Right);
    s.type_text("X");
    assert_eq!(
        s.state.text, "hello,worldX",
        "Option+Right from a comma with no space goes to the end of the next word"
    );
}

/// Option+Delete and Option+Backspace cross a blank line, as on macOS.
#[cfg(target_os = "macos")]
#[test]
fn option_delete_and_backspace_cross_a_blank_line_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one\n\ntwo".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Home);
    for _ in 0..4 {
        s.key(Key::Right);
    }
    hold(&mut s, option, Key::Delete);
    assert_eq!(s.state.text, "one\n", "Option+Delete from a blank line takes the next word");

    let mut s = Sim::new(Form { text: "one\n\ntwo".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Home);
    for _ in 0..5 {
        s.key(Key::Right);
    }
    hold(&mut s, option, Key::Backspace);
    assert_eq!(
        s.state.text, "two",
        "Option+Backspace from the start of the last line takes the words before it"
    );
}

/// Option+Delete from the start takes leading spaces and the first word.
#[cfg(target_os = "macos")]
#[test]
fn option_delete_from_leading_spaces_takes_the_first_word_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "  one".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Delete);
    assert_eq!(
        s.state.text, "",
        "Option+Delete from the start takes the leading spaces and the first word"
    );

    let mut s = Sim::new(Form { text: "  one".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    s.key(Key::Right);
    s.key(Key::Right);
    hold(&mut s, option, Key::Backspace);
    assert_eq!(s.state.text, "one", "Option+Backspace after leading spaces takes those spaces");
}

/// Option+Right from a period goes to the end of the next word.
#[cfg(target_os = "macos")]
#[test]
fn option_right_from_a_period_goes_to_the_next_word_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one. two".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    s.key(Key::Right);
    s.key(Key::Right);
    s.key(Key::Right);
    hold(&mut s, option, Key::Right);
    s.type_text("X");
    assert_eq!(
        s.state.text, "one. twoX",
        "Option+Right from a period goes to the end of the next word"
    );
}

/// Option+Shift+Right twice selects two words.
#[cfg(target_os = "macos")]
#[test]
fn option_shift_right_twice_selects_two_words_on_macos() {
    let option_shift = Modifiers { shift: true, alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option_shift, Key::Right);
    hold(&mut s, option_shift, Key::Right);
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(
        copied(&s, "one two"),
        "Option+Shift+Right twice selects two words: {:?}",
        s.out.commands
    );
}

/// Option treats an apostrophe, an underscore, and camel case as part of the word, as on macOS.
#[cfg(target_os = "macos")]
#[test]
fn option_keeps_apostrophes_underscores_and_camel_case_in_one_word_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };

    let mut s = Sim::new(Form { text: "don't stop".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Right);
    s.type_text("X");
    assert_eq!(s.state.text, "don'tX stop", "Option+Right keeps don't as one word");

    let mut s = Sim::new(Form { text: "don't stop".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    for _ in 0..5 {
        s.key(Key::Right);
    }
    hold(&mut s, option, Key::Backspace);
    assert_eq!(s.state.text, " stop", "Option+Backspace removes don't as one word");

    let mut s = Sim::new(Form { text: "foo_bar baz".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Right);
    s.type_text("X");
    assert_eq!(s.state.text, "foo_barX baz", "Option+Right keeps an underscore inside the word");

    let mut s = Sim::new(Form { text: "camelCase word".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Right);
    s.type_text("X");
    assert_eq!(s.state.text, "camelCaseX word", "Option+Right keeps camel case as one word");
}

/// Option+Right crosses two spaces to the end of the next word.
#[cfg(target_os = "macos")]
#[test]
fn option_right_crosses_two_spaces_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one  two".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    s.key(Key::Right);
    s.key(Key::Right);
    s.key(Key::Right);
    hold(&mut s, option, Key::Right);
    s.type_text("X");
    assert_eq!(
        s.state.text, "one  twoX",
        "Option+Right crosses two spaces to the end of the next word"
    );
}

/// Option stops at the pieces of a URL, as on macOS.
#[cfg(target_os = "macos")]
#[test]
fn option_stops_at_the_pieces_of_a_url_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "http://a.b".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Right);
    s.type_text("X");
    assert_eq!(
        s.state.text, "httpX://a.b",
        "Option+Right from the start of a URL stops after http"
    );

    let mut s = Sim::new(Form { text: "http://a.b".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, option, Key::Left);
    s.type_text("X");
    assert_eq!(s.state.text, "http://Xa.b", "Option+Left from the end of a URL stops before a");
}

/// Option+Shift+Left from the end of a word selects that word.
#[cfg(target_os = "macos")]
#[test]
fn option_shift_left_from_the_end_of_a_word_selects_it_on_macos() {
    let option_shift = Modifiers { shift: true, alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    for _ in 0..7 {
        s.key(Key::Right);
    }
    hold(&mut s, option_shift, Key::Left);
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(
        copied(&s, "two"),
        "Option+Shift+Left from the end of two selects that word: {:?}",
        s.out.commands
    );
}

/// Option+Delete and Option+Backspace remove the pieces of a URL, as on macOS.
#[cfg(target_os = "macos")]
#[test]
fn option_delete_and_backspace_take_the_pieces_of_a_url_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "http://a.b".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    for _ in 0..4 {
        s.key(Key::Right);
    }
    hold(&mut s, option, Key::Delete);
    assert_eq!(s.state.text, "http", "Option+Delete after http removes the rest of the URL");

    let mut s = Sim::new(Form { text: "http://a.b".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    for _ in 0..7 {
        s.key(Key::Right);
    }
    hold(&mut s, option, Key::Backspace);
    assert_eq!(s.state.text, "a.b", "Option+Backspace before a removes http and the slashes");
}

/// Option+Shift+Left twice selects two words.
#[cfg(target_os = "macos")]
#[test]
fn option_shift_left_twice_selects_two_words_on_macos() {
    let option_shift = Modifiers { shift: true, alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Form { text: "one two three".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    for _ in 0..7 {
        s.key(Key::Right);
    }
    hold(&mut s, option_shift, Key::Left);
    hold(&mut s, option_shift, Key::Left);
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(
        copied(&s, "one two"),
        "Option+Shift+Left twice selects two words: {:?}",
        s.out.commands
    );
}

/// Command+Backspace and Command+Delete from the middle of a line delete to that end, with or without Shift.
#[cfg(target_os = "macos")]
#[test]
fn command_deletes_from_the_middle_of_a_line_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let command_shift = Modifiers { shift: true, command: true, ..Modifiers::default() };

    let mut s = Sim::new(Form { text: "one two\nthree".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Home);
    for _ in 0..4 {
        s.key(Key::Right);
    }
    hold(&mut s, command, Key::Backspace);
    assert_eq!(
        s.state.text, "two\nthree",
        "Command+Backspace from the middle deletes to the start of the line"
    );

    let mut s = Sim::new(Form { text: "one two\nthree".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Home);
    for _ in 0..4 {
        s.key(Key::Right);
    }
    hold(&mut s, command, Key::Delete);
    assert_eq!(
        s.state.text, "one \nthree",
        "Command+Delete from the middle deletes to the end of the line"
    );

    let mut s = Sim::new(Form { text: "one two\nthree".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Home);
    for _ in 0..4 {
        s.key(Key::Right);
    }
    hold(&mut s, command_shift, Key::Backspace);
    assert_eq!(
        s.state.text, "two\nthree",
        "Command+Shift+Backspace from the middle still deletes to the start of the line"
    );

    let mut s = Sim::new(Form { text: "one two\nthree".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Home);
    for _ in 0..4 {
        s.key(Key::Right);
    }
    hold(&mut s, command_shift, Key::Delete);
    assert_eq!(
        s.state.text, "one \nthree",
        "Command+Shift+Delete from the middle still deletes to the end of the line"
    );
}

/// Command+Delete at the end of a line removes the line break, as on macOS.
#[cfg(target_os = "macos")]
#[test]
fn command_delete_at_the_end_of_a_line_joins_the_next_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let command_shift = Modifiers { shift: true, command: true, ..Modifiers::default() };
    let command_option = Modifiers { command: true, alt: true, ..Modifiers::default() };
    let control = Modifiers { ctrl: true, ..Modifiers::default() };

    let mut s =
        Sim::new(Form { text: "one two\nthree four".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Home);
    s.key(Key::End);
    hold(&mut s, command, Key::Delete);
    assert_eq!(
        s.state.text, "one twothree four",
        "Command+Delete at the end of a line joins the next"
    );

    let mut s =
        Sim::new(Form { text: "one two\nthree four".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Home);
    s.key(Key::End);
    hold(&mut s, command_shift, Key::Delete);
    assert_eq!(
        s.state.text, "one twothree four",
        "Command+Shift+Delete at the end of a line still joins the next"
    );

    let mut s =
        Sim::new(Form { text: "one two\nthree four".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Home);
    s.key(Key::End);
    hold(&mut s, command_option, Key::Delete);
    assert_eq!(
        s.state.text, "one twothree four",
        "Command+Option+Delete at the end of a line still joins the next"
    );

    let mut s = Sim::new(Form { text: "\nthree".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Home);
    hold(&mut s, command, Key::Delete);
    assert_eq!(s.state.text, "three", "Command+Delete removes an empty line");

    let mut s = Sim::new(Form { text: "one two\n".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Home);
    s.key(Key::End);
    hold(&mut s, command, Key::Delete);
    assert_eq!(s.state.text, "one two", "Command+Delete removes a trailing line break");

    let mut s =
        Sim::new(Form { text: "one two\nthree four".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Down);
    s.key(Key::Home);
    hold(&mut s, command, Key::Backspace);
    assert_eq!(
        s.state.text, "one two\nthree four",
        "Command+Backspace at the start of a line leaves the line break"
    );

    let mut s =
        Sim::new(Form { text: "one two\nthree four".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Home);
    s.key(Key::End);
    hold(&mut s, command, Key::Delete);
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(
        s.state.text, "one two\nthree four",
        "Control+Y puts back the line break that Command+Delete removed"
    );

    let mut s =
        Sim::new(Form { text: "one two\nthree four".into(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    s.key(Key::Home);
    hold(&mut s, command, Key::Delete);
    hold(&mut s, command, Key::Delete);
    hold(&mut s, control, Key::Char('y'));
    assert_eq!(
        s.state.text, "one two\nthree four",
        "two Command+Delete kills in a row stay together"
    );

    let mut s =
        Sim::new(Form { text: "one two\nthree four".into(), ..Form::default() }, |ui, s| {
            region(ui, |ui| {
                let r =
                    ui.add(TextField::new("Name", &mut s.text).width(300.0).rows(4).read_only());
                s.rect = r.rect;
            });
        });
    s.click(vec2(120.0, 70.0));
    s.key(Key::Home);
    s.key(Key::End);
    hold(&mut s, command, Key::Delete);
    assert_eq!(
        s.state.text, "one two\nthree four",
        "Command+Delete leaves a read-only field at the end of a line"
    );
}

/// Option stops at a hyphen, keeps a decimal together, and stops at the pieces of an email.
#[cfg(target_os = "macos")]
#[test]
fn option_stops_at_hyphens_decimals_and_email_pieces_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };

    let mut s = Sim::new(Form { text: "well-known word".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Right);
    s.type_text("X");
    assert_eq!(s.state.text, "wellX-known word", "Option+Right stops before the hyphen");

    let mut s = Sim::new(Form { text: "well-known word".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    for _ in 0..4 {
        s.key(Key::Right);
    }
    hold(&mut s, option, Key::Right);
    s.type_text("Y");
    assert_eq!(s.state.text, "well-knownY word", "Option+Right from the hyphen goes to known");

    let mut s = Sim::new(Form { text: "well-known word".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Delete);
    assert_eq!(s.state.text, "-known word", "Option+Delete removes well and leaves the hyphen");

    let mut s = Sim::new(Form { text: "3.14 plus".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Right);
    s.type_text("X");
    assert_eq!(s.state.text, "3.14X plus", "Option+Right keeps a decimal as one word");

    let mut s = Sim::new(Form { text: "3.14 plus".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Delete);
    assert_eq!(s.state.text, " plus", "Option+Delete removes a decimal as one word");

    let mut s = Sim::new(Form { text: "user@host.com".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Right);
    s.type_text("X");
    assert_eq!(s.state.text, "userX@host.com", "Option+Right stops after the name of an email");
    s.key(Key::End);
    hold(&mut s, option, Key::Left);
    s.type_text("Y");
    assert_eq!(
        s.state.text, "userX@Yhost.com",
        "Option+Left from the end of an email stops before the host"
    );

    let mut s = Sim::new(Form { text: "\"hello\" there".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Right);
    s.type_text("X");
    assert_eq!(s.state.text, "\"helloX\" there", "Option+Right stops after the quoted word");
}

/// Option and a double click keep Thai, Japanese and Lao words whole.
#[cfg(target_os = "macos")]
#[test]
fn option_keeps_thai_japanese_and_lao_words_whole_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };

    let mut s = Sim::new(Form { text: "สวัสดี ครับ".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Right);
    s.type_text("X");
    assert_eq!(s.state.text, "สวัสดีX ครับ", "Option+Right keeps สวัสดี as one word");
    s.key(Key::End);
    hold(&mut s, option, Key::Left);
    s.type_text("Y");
    assert_eq!(s.state.text, "สวัสดีX Yครับ", "Option+Left goes to the start of ครับ");

    let mut s = Sim::new(Form { text: "สวัสดี ครับ".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Delete);
    assert_eq!(s.state.text, " ครับ", "Option+Delete removes สวัสดี as one word");

    let mut s = Sim::new(Form { text: "สวัสดีครับ".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Right);
    s.type_text("X");
    assert_eq!(s.state.text, "สวัสดีXครับ", "Option+Right stops between สวัสดี and ครับ");

    let mut s = Sim::new(Form { text: "สวัสดี ครับ".into(), ..Form::default() }, field);
    twice(&mut s, vec2(70.0, 65.0));
    s.frame([Event::Modifiers(COMMAND), Event::Key(Key::Char('c'))]);
    assert!(
        copied(&s, "สวัสดี"),
        "a double click selects the Thai word under the pointer: {:?}",
        s.out.commands
    );

    let mut s = Sim::new(Form { text: "こんにちは世界".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Right);
    s.type_text("X");
    assert_eq!(s.state.text, "こんにちはX世界", "Option+Right keeps こんにちは as one word");

    let mut s = Sim::new(Form { text: "こんにちは世界".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Delete);
    assert_eq!(s.state.text, "世界", "Option+Delete removes こんにちは as one word");

    let mut s = Sim::new(Form { text: "漢字かな交じり文".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Right);
    s.type_text("X");
    assert_eq!(s.state.text, "漢字Xかな交じり文", "Option+Right stops after 漢字");

    let mut s = Sim::new(Form { text: "ສະບາຍດີ".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::Right);
    s.type_text("X");
    assert_eq!(s.state.text, "ສະບາຍດີX", "Option+Right keeps a Lao word whole");
}

/// On a wrapped line, Command and Home stop at the line that is shown, not at the paragraph.
#[cfg(target_os = "macos")]
#[test]
fn command_and_home_stop_at_the_wrapped_line_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let select = Modifiers { shift: true, command: true, ..Modifiers::default() };
    let text = "word ".repeat(40);

    let mut s = Sim::new(Form { text: text.clone(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    hold(&mut s, command, Key::End);
    hold(&mut s, command, Key::Left);
    s.type_text("X");
    let (before, after) = s.state.text.split_once('X').expect("X was typed");
    assert!(
        !before.is_empty() && !after.is_empty(),
        "Command+Left on a wrapped line stays inside the paragraph: {:?}",
        s.state.text
    );

    let mut s = Sim::new(Form { text: text.clone(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    hold(&mut s, command, Key::End);
    s.key(Key::Home);
    s.type_text("X");
    let (before, after) = s.state.text.split_once('X').expect("X was typed");
    assert!(
        !before.is_empty() && !after.is_empty(),
        "Home on a wrapped line stays inside the paragraph: {:?}",
        s.state.text
    );

    let mut s = Sim::new(Form { text: text.clone(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    hold(&mut s, command, Key::Home);
    hold(&mut s, command, Key::Right);
    s.type_text("X");
    let (before, after) = s.state.text.split_once('X').expect("X was typed");
    assert!(
        !before.is_empty() && !after.is_empty(),
        "Command+Right on a wrapped line stays inside the paragraph: {:?}",
        s.state.text
    );

    let mut s = Sim::new(Form { text: text.clone(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    hold(&mut s, command, Key::End);
    hold(&mut s, command, Key::Backspace);
    assert!(
        !s.state.text.is_empty() && s.state.text.len() < text.len(),
        "Command+Backspace deletes the wrapped line and leaves the rest: {:?}",
        s.state.text
    );
    assert!(text.starts_with(&s.state.text), "the start of the paragraph stays");

    let mut s = Sim::new(Form { text: text.clone(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    hold(&mut s, command, Key::Home);
    hold(&mut s, command, Key::Delete);
    assert!(
        !s.state.text.is_empty() && s.state.text.len() < text.len(),
        "Command+Delete deletes the wrapped line and leaves the rest: {:?}",
        s.state.text
    );
    assert!(text.ends_with(&s.state.text), "the end of the paragraph stays");

    let mut s = Sim::new(Form { text: text.clone(), ..Form::default() }, many_lines);
    s.click(vec2(120.0, 70.0));
    hold(&mut s, command, Key::End);
    hold(&mut s, select, Key::Left);
    s.type_text("X");
    assert!(
        s.state.text.starts_with("word ") && s.state.text.ends_with('X'),
        "Command+Shift+Left selects the wrapped line, not the whole paragraph: {:?}",
        s.state.text
    );
    assert!(s.state.text.len() < text.len(), "the selection was shorter than the paragraph");
}

/// Control+Backspace takes the letter before the caret apart, as on macOS.
#[cfg(target_os = "macos")]
#[test]
fn control_backspace_takes_a_letter_apart_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };

    let mut s = Sim::new(Form { text: "café".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, control, Key::Backspace);
    assert_eq!(s.state.text, "cafe", "Control+Backspace takes the accent off é");

    let mut s = Sim::new(Form { text: "cafe\u{0301}".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, control, Key::Backspace);
    assert_eq!(s.state.text, "cafe", "Control+Backspace removes a combining accent");

    let mut s = Sim::new(Form { text: "한".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, control, Key::Backspace);
    assert_eq!(
        s.state.text, "\u{1112}\u{1161}",
        "Control+Backspace takes the final consonant off a Hangul syllable"
    );

    let mut s = Sim::new(Form { text: "ที่นี่".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, control, Key::Backspace);
    assert_eq!(s.state.text, "ที่นี", "Control+Backspace removes the last mark of a Thai letter");

    let mut s = Sim::new(Form { text: "café".into(), ..Form::default() }, field);
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    s.key(Key::Backspace);
    assert_eq!(s.state.text, "caf", "Backspace still removes the whole letter");

    let mut s = Sim::new(Form::default(), |ui, s| {
        region(ui, |ui| s.rect = ui.add(TextField::new("Password", &mut s.text).password()).rect);
    });
    s.click(s.state.rect.center());
    s.type_text("café");
    s.key(Key::End);
    hold(&mut s, control, Key::Backspace);
    assert_eq!(s.state.text, "caf", "Control+Backspace still removes one letter of a password");

    let mut s = Sim::new(Form { text: "café".into(), ..Form::default() }, |ui, s| {
        region(ui, |ui| {
            let r = ui.add(TextField::new("Name", &mut s.text).width(300.0).read_only());
            s.rect = r.rect;
        });
    });
    s.click(vec2(300.0, 65.0));
    s.key(Key::End);
    hold(&mut s, control, Key::Backspace);
    assert_eq!(s.state.text, "café", "Control+Backspace leaves a read-only field");
}

/// Page keys and Control with Up or Down scroll a field and leave the caret, as on macOS.
#[cfg(target_os = "macos")]
#[test]
fn page_keys_scroll_and_leave_the_caret_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let text = (0..12).map(|i| format!("line {i}")).collect::<Vec<_>>().join("\n");

    let mut s = Sim::new(Form { text: text.clone(), ..Form::default() }, many_lines);
    s.click(vec2(80.0, 70.0));
    s.key(Key::Home);
    s.key(Key::PageDown);
    s.type_text("X");
    assert!(
        s.state.text.starts_with("Xline 0"),
        "PageDown leaves the caret where it is: {:?}",
        s.state.text
    );

    let mut s = Sim::new(Form { text: text.clone(), ..Form::default() }, many_lines);
    s.click(vec2(80.0, 70.0));
    s.key(Key::Home);
    hold(&mut s, option, Key::PageDown);
    s.type_text("Y");
    assert!(
        s.state.text.contains("Yline 4") || s.state.text.contains("line 4Y"),
        "Option+PageDown moves the caret a page: {:?}",
        s.state.text
    );

    let mut s = Sim::new(Form { text: text.clone(), ..Form::default() }, many_lines);
    s.click(vec2(80.0, 70.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Down);
    s.type_text("Z");
    assert!(
        s.state.text.starts_with("Zline 0"),
        "Control+Down leaves the caret where it is: {:?}",
        s.state.text
    );

    let mut s = Sim::new(Form { text: text.clone(), ..Form::default() }, many_lines);
    s.click(vec2(80.0, 70.0));
    s.key(Key::Home);
    hold(&mut s, control, Key::Char('n'));
    s.type_text("W");
    assert!(
        s.state.text.contains("Wline 1") || s.state.text.starts_with("line 0\nW"),
        "Control+N still moves the caret down: {:?}",
        s.state.text
    );

    let mut s = Sim::new(Form { text: "one two".into(), ..Form::default() }, field);
    s.click(vec2(100.0, 65.0));
    s.key(Key::Home);
    for _ in 0..3 {
        s.key(Key::Right);
    }
    hold(&mut s, control, Key::Up);
    s.type_text("Q");
    assert_eq!(s.state.text, "oneQ two", "Control+Up leaves the caret in a field of one line");
}
