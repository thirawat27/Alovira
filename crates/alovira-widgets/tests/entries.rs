//! Fields for numbers and codes, and lists of which several options are chosen.

mod common;
mod person;

use alovira_core::access::{AccessRequest, Role};
use alovira_core::input::{Event, Key, Modifiers};
use alovira_core::{Id, rect, vec2};
#[cfg(target_os = "macos")]
use alovira_widgets::TextField;
use alovira_widgets::{CodeField, MultiSelect, NumberField, ResponseExt, Widgets};
use common::Sim;

impl<S> Sim<S> {
    fn write(&mut self, text: &str) {
        self.frame([Event::Text(text.into())]);
        self.idle(3);
    }

    fn shortcut(&mut self, letter: char) {
        self.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
        self.key(Key::Char(letter));
        self.frame([Event::Modifiers(Modifiers::default())]);
    }

    fn click_on(&mut self, name: &str) {
        let at = self.rect(name).center();
        self.click(at);
    }

    fn value(&self, name: &str) -> String {
        self.find(name).and_then(|n| n.value.clone()).unwrap_or_default()
    }
}

// ---- Numbers ----

#[test]
fn a_number_is_typed() {
    let mut s = Sim::new(5_u32, |ui, n| {
        ui.add(NumberField::new("Seats", n).range(1..=300).suffix("seats"));
    });
    assert_eq!(s.value("Seats"), "5");
    s.click_on("Seats");
    s.shortcut('a');
    s.write("2x5");
    assert_eq!(s.state, 25, "it counts while it is typed");
    s.write("00");
    assert_eq!(s.state, 300, "never past the end");
    s.key(Key::Enter);
    assert_eq!(s.value("Seats"), "300");
    s.click_on("Seats");
    s.shortcut('a');
    s.key(Key::Backspace);
    s.key(Key::Enter);
    assert_eq!((s.state, s.value("Seats").as_str()), (300, "300"), "nothing is no number");
    s.click_on("Seats");
    s.shortcut('a');
    s.write("๑๒");
    assert_eq!(s.state, 12, "Thai digits are digits");
    s.rests_when_left();
}

impl<S> Sim<S> {
    /// A caret blinks, so the field has to be left first.
    fn rests_when_left(&mut self) {
        self.key(Key::Escape);
        self.rests();
    }
}

#[test]
fn a_number_goes_up_and_down() {
    let mut s = Sim::new(1.0_f64, |ui, n| {
        ui.add(NumberField::new("Dose", n).range(0.0..=2.0).step(0.25));
    });
    s.click_on("Dose");
    s.key(Key::Up);
    s.key(Key::Up);
    assert_eq!((s.state, s.value("Dose").as_str()), (1.5, "1.5"));
    s.key(Key::Down);
    assert_eq!(s.state, 1.25);
    s.key(Key::PageDown);
    assert_eq!(s.state, 0.0);
    s.click_on("Increase");
    assert_eq!(s.state, 0.25);
    s.click_on("Decrease");
    s.click_on("Decrease");
    assert_eq!(s.state, 0.0);
    let node = s.find("Dose").expect("it is there").clone();
    assert_eq!(node.role, Role::SpinButton);
    assert_eq!(node.number.map(|n| (n.now, n.min, n.max, n.step)), Some((0.0, 0.0, 2.0, 0.25)));
    s.ctx.access_request(node.id, AccessRequest::SetNumber(9.0));
    s.idle(3);
    assert_eq!(s.state, 2.0);
    s.ctx.access_request(node.id, AccessRequest::Decrement);
    s.idle(3);
    assert_eq!(s.state, 1.75);
}

/// On macOS, Command with Up or Down goes to the ends of the number, as in other fields there.
#[cfg(target_os = "macos")]
#[test]
fn command_moves_to_the_ends_of_a_number_on_macos() {
    let mut s = Sim::new(123_u32, |ui, n| {
        ui.add(NumberField::new("Seats", n).range(1..=999_999));
    });
    let command = Modifiers { command: true, ..Modifiers::default() };
    s.click_on("Seats");
    s.frame([Event::Modifiers(command), Event::Key(Key::Right)]);
    s.frame([Event::Modifiers(command), Event::Key(Key::Up)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state, 123, "Command+Up left the number");
    s.write("9");
    assert_eq!(s.state, 9123, "the caret was at the start");
    s.frame([Event::Modifiers(command), Event::Key(Key::Down)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("8");
    assert_eq!(s.state, 91238, "the caret was at the end");
    s.key(Key::Up);
    assert_eq!(s.state, 91239, "Up without Command still changes the number");
    s.frame([Event::Modifiers(command), Event::Key(Key::Left)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("7");
    assert_eq!(s.state, 791239, "Command+Left goes to the start of the number");
    s.frame([Event::Modifiers(command), Event::Key(Key::Right)]);
    s.frame([Event::Modifiers(command), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.value("Seats"), "", "Command+Backspace clears the number");
    s.write("4");
    assert_eq!(s.state, 4, "the next digit starts the number anew");
    s.rests_when_left();
}

/// Control+H is the Cocoa backspace, and still deletes a digit of a number.
#[cfg(target_os = "macos")]
#[test]
fn control_h_deletes_a_digit_of_a_number_on_macos() {
    let mut s = Sim::new(123_u32, |ui, n| {
        ui.add(NumberField::new("Seats", n).range(1..=999_999));
    });
    s.click_on("Seats");
    s.key(Key::End);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('h'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state, 12, "Control+H deletes the last digit");
}

/// Control+D is the Cocoa forward delete, and still deletes a digit of a number.
#[cfg(target_os = "macos")]
#[test]
fn control_d_deletes_a_digit_of_a_number_on_macos() {
    let mut s = Sim::new(123_u32, |ui, n| {
        ui.add(NumberField::new("Seats", n).range(1..=999_999));
    });
    s.click_on("Seats");
    s.key(Key::Home);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('d'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state, 23, "Control+D deletes the first digit");
}

/// Control+K and Control+Y still edit a number.
#[cfg(target_os = "macos")]
#[test]
fn control_k_and_y_edit_a_number_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(123_u32, |ui, n| {
        ui.add(NumberField::new("Seats", n).range(1..=999_999));
    });
    s.click_on("Seats");
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('k'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.value("Seats"), "", "Control+K deletes the number");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state, 123, "Control+Y puts the number back");
}

/// Control+Y does not put letters into a number.
#[cfg(target_os = "macos")]
#[test]
fn control_y_does_not_put_letters_into_a_number_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("one"), 12_u32), |ui, s| {
        ui.add(TextField::new("Name", &mut s.0));
        ui.add(NumberField::new("Seats", &mut s.1).range(1..=999));
    });
    s.click_on("Name");
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('k'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.0, "", "Control+K clears the name");
    s.click_on("Seats");
    s.key(Key::End);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.value("Seats"), "12", "Control+Y leaves the number as it was");
}

/// Control+Y can put digits that another field lost into a number.
#[cfg(target_os = "macos")]
#[test]
fn control_y_puts_digits_into_a_number_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("34"), 12_u32), |ui, s| {
        ui.add(TextField::new("Name", &mut s.0));
        ui.add(NumberField::new("Seats", &mut s.1).range(1..=999));
    });
    s.click_on("Name");
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('k'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.0, "", "Control+K clears the name");
    s.click_on("Seats");
    s.shortcut('a');
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.1, 34, "Control+Y puts the digits into the number");
}

/// Control+Y can put Thai digits into a number, as typing them does.
#[cfg(target_os = "macos")]
#[test]
fn control_y_puts_thai_digits_into_a_number_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("๓๔"), 12_u32), |ui, s| {
        ui.add(TextField::new("Name", &mut s.0));
        ui.add(NumberField::new("Seats", &mut s.1).range(1..=999));
    });
    s.click_on("Name");
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('k'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.click_on("Seats");
    s.shortcut('a');
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.1, 34, "Control+Y puts the Thai digits into the number");
}

#[test]
fn a_number_field_shows_what_the_program_changes() {
    let mut s = Sim::new((f32::NAN, 0), |ui, s| {
        ui.add(NumberField::new("Size", &mut s.0).decimals(1).range(f32::NAN..=f32::NAN));
        if ui.button("Seven").clicked {
            s.0 = 7.0;
        }
    });
    assert!(!s.state.0.is_nan());
    s.click_on("Seven");
    assert_eq!(s.value("Size"), "7.0");
}

// ---- Codes ----

#[test]
fn a_code_is_typed_and_pasted() {
    let mut s = Sim::new((String::new(), 0), |ui, s| {
        let r = ui.add(CodeField::new("Code", &mut s.0, 6));
        s.1 += u32::from(r.submitted(ui));
    });
    s.click_on("Code");
    s.write("1a2");
    s.key(Key::Backspace);
    assert_eq!(s.state.0, "1");
    s.frame([Event::Paste(" 23-45 6789".into())]);
    s.idle(3);
    assert_eq!(s.state, ("123456".into(), 1), "a whole code is handed in by itself");
    s.write("7");
    assert_eq!(s.state, ("123456".into(), 1));
    assert_eq!(s.value("Code"), "123456");
    s.rests_when_left();
}

/// Command with Backspace removes the whole code, as it removes a line in other fields.
#[cfg(target_os = "macos")]
#[test]
fn command_backspace_clears_a_code_on_macos() {
    let mut s = Sim::new((String::from("1234"), 0), |ui, s| {
        ui.add(CodeField::new("Code", &mut s.0, 6));
    });
    s.click_on("Code");
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::Backspace);
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.0, "", "Command+Backspace clears the code");
}

/// Control+H is the Cocoa backspace, and still removes the last digit of a code.
#[cfg(target_os = "macos")]
#[test]
fn control_h_deletes_the_last_digit_of_a_code_on_macos() {
    let mut s = Sim::new((String::from("1234"), 0), |ui, s| {
        ui.add(CodeField::new("Code", &mut s.0, 6));
    });
    s.click_on("Code");
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('h'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.0, "123", "Control+H removes the last digit");
}

/// Control+D is the Cocoa forward delete. A code keeps the caret at the end, so nothing is removed.
#[cfg(target_os = "macos")]
#[test]
fn control_d_leaves_a_code_on_macos() {
    let mut s = Sim::new((String::from("1234"), 0), |ui, s| {
        ui.add(CodeField::new("Code", &mut s.0, 6));
    });
    s.click_on("Code");
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('d'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.0, "1234", "Control+D leaves the code, because the caret is at the end");
}

/// Command with Delete leaves a code, because the caret is at the end.
#[cfg(target_os = "macos")]
#[test]
fn command_delete_leaves_a_code_on_macos() {
    let mut s = Sim::new((String::from("1234"), 0), |ui, s| {
        ui.add(CodeField::new("Code", &mut s.0, 6));
    });
    s.click_on("Code");
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::Delete);
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(
        s.state.0, "1234",
        "Command+Delete leaves the code, because the caret is at the end"
    );
}

/// Control+K leaves a code, because the caret is at the end. Control+Y puts back what Command+Backspace removed.
#[cfg(target_os = "macos")]
#[test]
fn control_k_and_y_edit_a_code_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let command = Modifiers { command: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("1234"), 0), |ui, s| {
        ui.add(CodeField::new("Code", &mut s.0, 6));
    });
    s.click_on("Code");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('k'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.0, "1234", "Control+K leaves the code, because the caret is at the end");
    s.frame([Event::Modifiers(command), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.0, "", "Command+Backspace clears the code");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.0, "1234", "Control+Y puts the code back");
}

/// Control+Y can put digits that another field lost into a code, and keeps the length of the code.
#[cfg(target_os = "macos")]
#[test]
fn control_y_puts_digits_into_a_code_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("12ab3456"), String::from("9")), |ui, s| {
        ui.add(TextField::new("Name", &mut s.0));
        ui.add(CodeField::new("Code", &mut s.1, 6));
    });
    s.click_on("Name");
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('k'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.0, "", "Control+K clears the name");
    s.click_on("Code");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.1, "912345", "Control+Y puts the digits into the code and keeps its length");
}

/// What Command+Backspace removes from a password code stays in that field.
#[cfg(target_os = "macos")]
#[test]
fn a_password_code_kill_does_not_yank_into_another_field_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("1234"), String::new()), |ui, s| {
        ui.add(CodeField::new("Secret", &mut s.0, 6).password());
        ui.add(TextField::new("Name", &mut s.1));
    });
    s.click_on("Secret");
    s.frame([Event::Modifiers(command), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.0, "", "Command+Backspace clears the password code");
    s.click_on("Name");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.1, "", "Control+Y does not put a password code into another field");
    s.click_on("Secret");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.0, "1234", "Control+Y puts the password code back");
}

/// Control+Y can put a code that Command+Backspace removed into a text field.
#[cfg(target_os = "macos")]
#[test]
fn control_y_puts_a_code_into_a_text_field_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("1234"), String::new()), |ui, s| {
        ui.add(CodeField::new("Code", &mut s.0, 6));
        ui.add(TextField::new("Name", &mut s.1));
    });
    s.click_on("Code");
    s.frame([Event::Modifiers(command), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.0, "", "Command+Backspace clears the code");
    s.click_on("Name");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.1, "1234", "Control+Y puts the code into the text field");
}

/// A password code does not take what Control+K removed from another field.
#[cfg(target_os = "macos")]
#[test]
fn a_password_code_does_not_yank_from_another_field_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("1234"), String::from("secret")), |ui, s| {
        ui.add(TextField::new("Name", &mut s.0));
        ui.add(CodeField::new("Secret", &mut s.1, 6).password());
    });
    s.click_on("Name");
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('k'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.0, "", "Control+K clears the name");
    s.click_on("Secret");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.1, "secret", "Control+Y does not put the name into the password code");
}

/// Control+Y does not put letters into a code of digits.
#[cfg(target_os = "macos")]
#[test]
fn control_y_does_not_put_letters_into_a_digit_code_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("one"), String::from("12")), |ui, s| {
        ui.add(TextField::new("Name", &mut s.0));
        ui.add(CodeField::new("Code", &mut s.1, 6));
    });
    s.click_on("Name");
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('k'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.click_on("Code");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.1, "12", "Control+Y leaves the digit code as it was");
}

/// Command with Delete clears a number, as Command+Backspace does.
#[cfg(target_os = "macos")]
#[test]
fn command_delete_clears_a_number_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let mut s = Sim::new(123_u32, |ui, n| {
        ui.add(NumberField::new("Seats", n).range(1..=999_999));
    });
    s.click_on("Seats");
    s.key(Key::Home);
    s.frame([Event::Modifiers(command), Event::Key(Key::Delete)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.value("Seats"), "", "Command+Delete clears the number");
}

/// Control+Y puts back a number that Command+Delete removed.
#[cfg(target_os = "macos")]
#[test]
fn control_y_puts_back_a_number_that_command_delete_removed_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(123_u32, |ui, n| {
        ui.add(NumberField::new("Seats", n).range(1..=999_999));
    });
    s.click_on("Seats");
    s.key(Key::Home);
    s.frame([Event::Modifiers(command), Event::Key(Key::Delete)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.value("Seats"), "", "Command+Delete clears the number");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state, 123, "Control+Y puts the number back");
}

/// Control+Y puts back a number that Command+Backspace removed.
#[cfg(target_os = "macos")]
#[test]
fn control_y_puts_back_a_number_that_command_backspace_removed_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(123_u32, |ui, n| {
        ui.add(NumberField::new("Seats", n).range(1..=999_999));
    });
    s.click_on("Seats");
    s.key(Key::End);
    s.frame([Event::Modifiers(command), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.value("Seats"), "", "Command+Backspace clears the number");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state, 123, "Control+Y puts the number back");
}

/// Control+A and Control+E still go to the ends of a number.
#[cfg(target_os = "macos")]
#[test]
fn control_a_and_e_move_to_the_ends_of_a_number_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(123_u32, |ui, n| {
        ui.add(NumberField::new("Seats", n).range(1..=999_999));
    });
    s.click_on("Seats");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('a'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("9");
    assert_eq!(s.state, 9123, "Control+A goes to the start of the number");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('e'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("8");
    assert_eq!(s.state, 91238, "Control+E goes to the end of the number");
}

/// Control+T still swaps digits of a number.
#[cfg(target_os = "macos")]
#[test]
fn control_t_swaps_digits_of_a_number_on_macos() {
    let mut s = Sim::new(123_u32, |ui, n| {
        ui.add(NumberField::new("Seats", n).range(1..=999_999));
    });
    s.click_on("Seats");
    s.key(Key::End);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('t'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state, 132, "Control+T swaps the last two digits of the number");
}

/// Control+P and Control+N go to the ends of a number, and leave the number where it is.
#[cfg(target_os = "macos")]
#[test]
fn control_p_and_n_move_to_the_ends_of_a_number_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(123_u32, |ui, n| {
        ui.add(NumberField::new("Seats", n).range(1..=999_999));
    });
    s.click_on("Seats");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('p'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state, 123, "Control+P left the number");
    s.write("9");
    assert_eq!(s.state, 9123, "Control+P goes to the start of the number");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('n'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("8");
    assert_eq!(s.state, 91238, "Control+N goes to the end of the number");
}

/// Control+B and Control+F still move one digit of a number.
#[cfg(target_os = "macos")]
#[test]
fn control_b_and_f_move_a_number_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(123_u32, |ui, n| {
        ui.add(NumberField::new("Seats", n).range(1..=999_999));
    });
    s.click_on("Seats");
    s.key(Key::End);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('b'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("9");
    assert_eq!(s.state, 1293, "Control+B goes back one digit of the number");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('f'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("8");
    assert_eq!(s.state, 12938, "Control+F goes forward one digit of the number");
}

/// Control+Y can put Thai digits into a code, as typing them does.
#[cfg(target_os = "macos")]
#[test]
fn control_y_puts_thai_digits_into_a_code_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("๑๒"), String::new()), |ui, s| {
        ui.add(TextField::new("Name", &mut s.0));
        ui.add(CodeField::new("Code", &mut s.1, 6));
    });
    s.click_on("Name");
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('k'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.click_on("Code");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.1, "12", "Control+Y puts the Thai digits into the code as 1 and 2");
}

/// Control+Y can put letters into a code that takes letters.
#[cfg(target_os = "macos")]
#[test]
fn control_y_puts_letters_into_a_letter_code_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("ab12"), String::new()), |ui, s| {
        ui.add(TextField::new("Name", &mut s.0));
        ui.add(CodeField::new("Key", &mut s.1, 4).letters());
    });
    s.click_on("Name");
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('k'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.click_on("Key");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.1, "ab12", "Control+Y puts the letters and digits into the code");
}

/// Control+Y fills only what is left of a code.
#[cfg(target_os = "macos")]
#[test]
fn control_y_fills_what_is_left_of_a_code_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("123456"), String::from("9")), |ui, s| {
        ui.add(TextField::new("Name", &mut s.0));
        ui.add(CodeField::new("Code", &mut s.1, 4));
    });
    s.click_on("Name");
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('k'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.click_on("Code");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.1, "9123", "Control+Y fills only what is left of the code");
}

/// Two codes share what Command+Backspace removed, and Control+Y puts it into the other.
#[cfg(target_os = "macos")]
#[test]
fn control_y_puts_a_code_into_another_code_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("1234"), String::new()), |ui, s| {
        ui.add(CodeField::new("First", &mut s.0, 6));
        ui.add(CodeField::new("Second", &mut s.1, 6));
    });
    s.click_on("First");
    s.frame([Event::Modifiers(command), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.click_on("Second");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.1, "1234", "Control+Y puts the first code into the second");
}

/// Two Command+Backspace kills of codes in a row stay together, and Control+Y puts both back.
#[cfg(target_os = "macos")]
#[test]
fn consecutive_code_kills_stay_together_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("12"), String::from("34"), String::new()), |ui, s| {
        ui.add(CodeField::new("First", &mut s.0, 6));
        ui.add(CodeField::new("Second", &mut s.1, 6));
        ui.add(CodeField::new("Third", &mut s.2, 6));
    });
    s.click_on("First");
    s.frame([Event::Modifiers(command), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.click_on("Second");
    s.frame([Event::Modifiers(command), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.click_on("Third");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.2, "1234", "Control+Y puts back both codes that followed each other");
}

/// A kill in a text field and a kill of a code in a row stay together.
#[cfg(target_os = "macos")]
#[test]
fn a_field_kill_and_a_code_kill_stay_together_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("12"), String::from("34"), String::new()), |ui, s| {
        ui.add(TextField::new("Name", &mut s.0));
        ui.add(CodeField::new("Code", &mut s.1, 6));
        ui.add(CodeField::new("Yank", &mut s.2, 6));
    });
    s.click_on("Name");
    s.key(Key::End);
    s.frame([Event::Modifiers(command), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.click_on("Code");
    s.frame([Event::Modifiers(command), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.click_on("Yank");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.2, "1234", "Control+Y puts back the field kill and the code kill");
}

/// Two password codes keep what they lost to themselves.
#[cfg(target_os = "macos")]
#[test]
fn two_password_codes_keep_their_own_kills_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("1234"), String::from("5678")), |ui, s| {
        ui.add(CodeField::new("First", &mut s.0, 6).password());
        ui.add(CodeField::new("Second", &mut s.1, 6).password());
    });
    s.click_on("First");
    s.frame([Event::Modifiers(command), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.click_on("Second");
    s.frame([Event::Modifiers(command), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.click_on("First");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.0, "1234", "Control+Y puts the first password code back");
    s.click_on("Second");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.1, "5678", "Control+Y puts the second password code back");
}

#[test]
fn a_code_with_letters_stays_secret() {
    let mut s = Sim::new("x9".to_owned(), |ui, t| {
        ui.add(CodeField::new("Key", t, 4).letters().password());
    });
    assert_eq!(s.find("Key").map(|n| n.role), Some(Role::PasswordInput));
    let shown = format!("{:?}{:?}", s.out.draws.draws, s.out.access);
    assert!(!shown.contains("x9"), "{shown}");
    let id = s.find("Key").expect("it is there").id;
    s.ctx.access_request(id, AccessRequest::SetText("ab-cdef".into()));
    s.idle(3);
    assert_eq!(s.state, "abcd");
}

// ---- Several options ----

const DAYS: [&str; 5] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"];

#[test]
fn several_options_are_chosen() {
    let mut s = Sim::new((vec![3, 0], 0), |ui, s| {
        let select = MultiSelect::new("Days", &mut s.0, &DAYS).hint("No day yet");
        s.1 += u32::from(select.show(ui).changed);
    });
    assert_eq!(s.value("Days"), "Monday, Thursday", "in the order of the options");
    s.click_on("Days");
    s.click_on("Tuesday");
    s.click_on("Monday");
    assert_eq!(s.state, (vec![1, 3], 2), "it stays open");
    s.write("fri");
    s.key(Key::Enter);
    assert_eq!(s.state, (vec![1, 3, 4], 3));
    s.key(Key::Escape);
    assert!(s.find("Friday").is_none(), "it is closed");
    assert_eq!(s.value("Days"), "Tuesday, Thursday, Friday");
    s.state.0.clear();
    s.idle(3);
    assert_eq!(s.value("Days"), "No day yet");
    s.state.0 = vec![9, 2, 2];
    s.idle(3);
    assert_eq!(s.value("Days"), "Wednesday", "what is not there is left out");
}

/// Control+K and Control+Y still edit a multi-select query.
#[cfg(target_os = "macos")]
#[test]
fn control_k_and_y_edit_a_multi_select_query_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((vec![3, 0], 0), |ui, s| {
        let select = MultiSelect::new("Days", &mut s.0, &DAYS).hint("No day yet");
        s.1 += u32::from(select.show(ui).changed);
    });
    s.click_on("Days");
    s.write("fri");
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('k'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(query.as_deref(), Some(""), "Control+K deletes the multi-select query");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(query.as_deref(), Some("fri"), "Control+Y puts the multi-select query back");
    s.key(Key::Enter);
    assert_eq!(s.state.0, vec![0, 3, 4], "Friday was chosen from the restored query");
}

/// Control+H is the Cocoa backspace, and still deletes a letter of a multi-select query.
#[cfg(target_os = "macos")]
#[test]
fn control_h_deletes_a_letter_of_a_multi_select_query_on_macos() {
    let mut s = Sim::new((vec![3, 0], 0), |ui, s| {
        let select = MultiSelect::new("Days", &mut s.0, &DAYS).hint("No day yet");
        s.1 += u32::from(select.show(ui).changed);
    });
    s.click_on("Days");
    s.write("fri");
    s.key(Key::End);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('h'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(
        query.as_deref(),
        Some("fr"),
        "Control+H deletes the last letter of the multi-select query"
    );
}

/// Control+D is the Cocoa forward delete, and still deletes a letter of a multi-select query.
#[cfg(target_os = "macos")]
#[test]
fn control_d_deletes_a_letter_of_a_multi_select_query_on_macos() {
    let mut s = Sim::new((vec![3, 0], 0), |ui, s| {
        let select = MultiSelect::new("Days", &mut s.0, &DAYS).hint("No day yet");
        s.1 += u32::from(select.show(ui).changed);
    });
    s.click_on("Days");
    s.write("fri");
    s.key(Key::Home);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('d'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(
        query.as_deref(),
        Some("ri"),
        "Control+D deletes the first letter of the multi-select query"
    );
}

/// Command with Delete still clears a multi-select query from the start.
#[cfg(target_os = "macos")]
#[test]
fn command_delete_clears_a_multi_select_query_on_macos() {
    let mut s = Sim::new((vec![3, 0], 0), |ui, s| {
        let select = MultiSelect::new("Days", &mut s.0, &DAYS).hint("No day yet");
        s.1 += u32::from(select.show(ui).changed);
    });
    s.click_on("Days");
    s.write("fri");
    s.key(Key::Home);
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::Delete);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(query.as_deref(), Some(""), "Command+Delete clears the multi-select query");
}

/// Control+Y puts back a multi-select query that Command+Delete removed.
#[cfg(target_os = "macos")]
#[test]
fn control_y_puts_back_a_multi_select_query_that_command_delete_removed_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((vec![3, 0], 0), |ui, s| {
        let select = MultiSelect::new("Days", &mut s.0, &DAYS).hint("No day yet");
        s.1 += u32::from(select.show(ui).changed);
    });
    s.click_on("Days");
    s.write("fri");
    s.key(Key::Home);
    s.frame([Event::Modifiers(command), Event::Key(Key::Delete)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(query.as_deref(), Some("fri"), "Control+Y puts the multi-select query back");
}

/// Control+A and Control+E still go to the ends of a multi-select query.
#[cfg(target_os = "macos")]
#[test]
fn control_a_and_e_move_to_the_ends_of_a_multi_select_query_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((vec![3, 0], 0), |ui, s| {
        let select = MultiSelect::new("Days", &mut s.0, &DAYS).hint("No day yet");
        s.1 += u32::from(select.show(ui).changed);
    });
    s.click_on("Days");
    s.write("fri");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('a'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("x");
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(
        query.as_deref(),
        Some("xfri"),
        "Control+A goes to the start of the multi-select query"
    );
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('e'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("y");
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(
        query.as_deref(),
        Some("xfriy"),
        "Control+E goes to the end of the multi-select query"
    );
}

/// Control+P and Control+N go to the ends of a multi-select query, and leave the list where it is.
#[cfg(target_os = "macos")]
#[test]
fn control_p_and_n_move_to_the_ends_of_a_multi_select_query_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new((vec![3, 0], 0), |ui, s| {
        let select = MultiSelect::new("Days", &mut s.0, &DAYS).hint("No day yet");
        s.1 += u32::from(select.show(ui).changed);
    });
    s.click_on("Days");
    s.write("fri");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('p'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("x");
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(
        query.as_deref(),
        Some("xfri"),
        "Control+P goes to the start of the multi-select query"
    );
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('n'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("y");
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(
        query.as_deref(),
        Some("xfriy"),
        "Control+N goes to the end of the multi-select query"
    );
}

/// Control+T still swaps letters of a multi-select query.
#[cfg(target_os = "macos")]
#[test]
fn control_t_swaps_letters_of_a_multi_select_query_on_macos() {
    let mut s = Sim::new((vec![3, 0], 0), |ui, s| {
        let select = MultiSelect::new("Days", &mut s.0, &DAYS).hint("No day yet");
        s.1 += u32::from(select.show(ui).changed);
    });
    s.click_on("Days");
    s.write("fri");
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('t'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(
        query.as_deref(),
        Some("fir"),
        "Control+T swaps the last two letters of the multi-select query"
    );
}

/// Control+O and Control+V leave a number and a multi-select query of one line.
#[cfg(target_os = "macos")]
#[test]
fn control_o_and_v_leave_a_number_and_a_multi_select_query_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(123_u32, |ui, n| {
        ui.add(NumberField::new("Seats", n).range(1..=999_999));
    });
    s.click_on("Seats");
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('o'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("9");
    assert_eq!(s.state, 9123, "Control+O left the number as it was");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('v'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state, 9123, "Control+V left the number as it was");

    let mut s = Sim::new((vec![3, 0], 0), |ui, s| {
        let select = MultiSelect::new("Days", &mut s.0, &DAYS).hint("No day yet");
        s.1 += u32::from(select.show(ui).changed);
    });
    s.click_on("Days");
    s.write("fri");
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('o'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("x");
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(query.as_deref(), Some("xfri"), "Control+O left the multi-select query as it was");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('v'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(query.as_deref(), Some("xfri"), "Control+V left the multi-select query as it was");
}

/// Option moves by words of a number and of a multi-select query.
#[cfg(target_os = "macos")]
#[test]
fn option_moves_by_words_of_a_number_and_a_multi_select_query_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(123_u32, |ui, n| {
        ui.add(NumberField::new("Seats", n).range(1..=999_999));
    });
    s.click_on("Seats");
    s.key(Key::End);
    s.frame([Event::Modifiers(option), Event::Key(Key::Left)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("9");
    assert_eq!(s.state, 9123, "Option+Left goes to the start of the number");

    let mut s = Sim::new((vec![3, 0], 0), |ui, s| {
        let select = MultiSelect::new("Days", &mut s.0, &DAYS).hint("No day yet");
        s.1 += u32::from(select.show(ui).changed);
    });
    s.click_on("Days");
    s.write("fri day");
    s.key(Key::End);
    s.frame([Event::Modifiers(option), Event::Key(Key::Left)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("X");
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(
        query.as_deref(),
        Some("fri Xday"),
        "Option+Left moves one word of the multi-select query"
    );
}

/// On macOS, Option with Up or Down goes to the ends of the number, and leaves the number where it is.
#[cfg(target_os = "macos")]
#[test]
fn option_moves_to_the_ends_of_a_number_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(123_u32, |ui, n| {
        ui.add(NumberField::new("Seats", n).range(1..=999_999));
    });
    s.click_on("Seats");
    s.key(Key::End);
    s.frame([Event::Modifiers(option), Event::Key(Key::Up)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state, 123, "Option+Up left the number");
    s.write("9");
    assert_eq!(s.state, 9123, "Option+Up put the caret at the start of the number");
    s.key(Key::Home);
    s.frame([Event::Modifiers(option), Event::Key(Key::Down)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("8");
    assert_eq!(s.state, 91238, "Option+Down put the caret at the end of the number");
    s.rests_when_left();
}

/// On macOS, Option with Up goes to the start of a multi-select query, and leaves the list where it is.
#[cfg(target_os = "macos")]
#[test]
fn option_moves_to_the_ends_of_a_multi_select_query_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new((vec![3, 0], 0), |ui, s| {
        let select = MultiSelect::new("Days", &mut s.0, &DAYS).hint("No day yet");
        s.1 += u32::from(select.show(ui).changed);
    });
    s.click_on("Days");
    s.write("fri day");
    s.key(Key::End);
    s.frame([Event::Modifiers(option), Event::Key(Key::Up)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("X");
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(
        query.as_deref(),
        Some("Xfri day"),
        "Option+Up goes to the start of the multi-select query"
    );
    s.key(Key::Home);
    s.frame([Event::Modifiers(option), Event::Key(Key::Down)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("Y");
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(
        query.as_deref(),
        Some("Xfri dayY"),
        "Option+Down goes to the end of the multi-select query"
    );
}

/// On macOS, Option with Left still moves when the whole number is selected.
#[cfg(target_os = "macos")]
#[test]
fn option_left_of_a_number_selection_goes_to_the_start_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(12345_u32, |ui, n| {
        ui.add(NumberField::new("Seats", n).range(1..=999_999));
    });
    s.click_on("Seats");
    s.shortcut('a');
    s.frame([Event::Modifiers(option), Event::Key(Key::Left)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("9");
    assert_eq!(s.state, 912345, "Option+Left of a selected number goes to the start");
}

/// Option+Backspace clears a number, because the digits are one word.
#[cfg(target_os = "macos")]
#[test]
fn option_backspace_clears_a_number_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(12345_u32, |ui, n| {
        ui.add(NumberField::new("Seats", n).range(1..=999_999));
    });
    s.click_on("Seats");
    s.key(Key::End);
    s.frame([Event::Modifiers(option), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.value("Seats"), "", "Option+Backspace clears the number");
    s.write("9");
    assert_eq!(s.state, 9, "the next digit starts the number anew");
}

/// Option+Backspace still removes one digit of a code. Command with Option still clears it.
#[cfg(target_os = "macos")]
#[test]
fn option_backspace_removes_one_digit_of_a_code_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let command_option = Modifiers { command: true, alt: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("1234"), 0), |ui, s| {
        ui.add(CodeField::new("Code", &mut s.0, 6));
    });
    s.click_on("Code");
    s.frame([Event::Modifiers(option), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.0, "123", "Option+Backspace removes one digit of a code");
    s.frame([Event::Modifiers(command_option), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.0, "", "Command+Option+Backspace clears the code");
}

/// Option+Delete clears a number, and removes the next word of a multi-select query.
#[cfg(target_os = "macos")]
#[test]
fn option_delete_clears_a_number_and_a_multi_select_query_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(12345_u32, |ui, n| {
        ui.add(NumberField::new("Seats", n).range(1..=999_999));
    });
    s.click_on("Seats");
    s.key(Key::Home);
    s.frame([Event::Modifiers(option), Event::Key(Key::Delete)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.value("Seats"), "", "Option+Delete clears the number");

    let mut s = Sim::new((vec![3, 0], 0), |ui, s| {
        let select = MultiSelect::new("Days", &mut s.0, &DAYS).hint("No day yet");
        s.1 += u32::from(select.show(ui).changed);
    });
    s.click_on("Days");
    s.write("fri day");
    s.key(Key::Home);
    s.frame([Event::Modifiers(option), Event::Key(Key::Delete)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(
        query.as_deref(),
        Some(" day"),
        "Option+Delete removes the first word of the multi-select query"
    );
}

/// Option+Left goes to the start of a number, and Option+Shift+Down selects it.
#[cfg(target_os = "macos")]
#[test]
fn option_left_and_shift_down_select_a_number_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let option_shift = Modifiers { shift: true, alt: true, ..Modifiers::default() };
    let mut s = Sim::new(12345_u32, |ui, n| {
        ui.add(NumberField::new("Seats", n).range(1..=999_999));
    });
    s.click_on("Seats");
    s.key(Key::End);
    s.frame([Event::Modifiers(option), Event::Key(Key::Left)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("9");
    assert_eq!(s.state, 912345, "Option+Left goes to the start of the number");

    let mut s = Sim::new(12345_u32, |ui, n| {
        ui.add(NumberField::new("Seats", n).range(1..=999_999));
    });
    s.click_on("Seats");
    s.key(Key::Home);
    s.frame([Event::Modifiers(option_shift), Event::Key(Key::Down)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("8");
    assert_eq!(s.state, 8, "Option+Shift+Down selects the number, and typing replaces it");
}

/// Option+Delete and Option+Left leave a code, because the caret stays at the end.
#[cfg(target_os = "macos")]
#[test]
fn option_delete_and_left_leave_a_code_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new((String::from("1234"), 0), |ui, s| {
        ui.add(CodeField::new("Code", &mut s.0, 6));
    });
    s.click_on("Code");
    s.frame([Event::Modifiers(option), Event::Key(Key::Delete)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.0, "1234", "Option+Delete leaves a code, because the caret is at the end");
    s.frame([Event::Modifiers(option), Event::Key(Key::Left)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("9");
    assert_eq!(s.state.0, "12349", "Option+Left leaves the caret of a code at the end");
}

/// Option+Backspace removes the last word of a multi-select query.
#[cfg(target_os = "macos")]
#[test]
fn option_backspace_removes_the_last_word_of_a_multi_select_query_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new((vec![3, 0], 0), |ui, s| {
        let select = MultiSelect::new("Days", &mut s.0, &DAYS).hint("No day yet");
        s.1 += u32::from(select.show(ui).changed);
    });
    s.click_on("Days");
    s.write("fri day");
    s.key(Key::End);
    s.frame([Event::Modifiers(option), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(
        query.as_deref(),
        Some("fri "),
        "Option+Backspace removes the last word of the multi-select query"
    );
}

/// Command with Option still goes to the ends of a number, and leaves the number where it is.
#[cfg(target_os = "macos")]
#[test]
fn command_option_still_goes_to_the_ends_of_a_number_on_macos() {
    let command_option = Modifiers { command: true, alt: true, ..Modifiers::default() };
    let mut s = Sim::new(12345_u32, |ui, n| {
        ui.add(NumberField::new("Seats", n).range(1..=999_999));
    });
    s.click_on("Seats");
    s.key(Key::End);
    s.frame([Event::Modifiers(command_option), Event::Key(Key::Left)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("9");
    assert_eq!(s.state, 912345, "Command+Option+Left goes to the start of the number");

    let mut s = Sim::new(12345_u32, |ui, n| {
        ui.add(NumberField::new("Seats", n).range(1..=999_999));
    });
    s.click_on("Seats");
    s.key(Key::End);
    s.frame([Event::Modifiers(command_option), Event::Key(Key::Up)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state, 12345, "Command+Option+Up left the number");
    s.write("8");
    assert_eq!(s.state, 812345, "Command+Option+Up put the caret at the start of the number");
}

#[test]
fn odd_values_do_no_harm() {
    let state = (f64::NAN, "\u{e01}\u{1f600}\u{301}toolong".to_owned(), vec![usize::MAX], 0_u8);
    let mut s = Sim::new(state, |ui, (n, text, chosen, small)| {
        let none: [&str; 0] = [];
        ui.at(Id::new("tiny"), rect(0.0, 0.0, 3.0, 3.0), |ui| {
            ui.add(NumberField::new("", n).step(f64::NAN).range(f64::INFINITY..=0.0));
            ui.add(NumberField::new("small", small).step(200).decimals(99).width(f32::NAN));
            ui.add(CodeField::new("", text, 0).size(f32::NAN));
            ui.add(CodeField::new("long", text, usize::MAX));
            MultiSelect::new("", chosen, &none).width(-5.0).show(ui);
        });
    });
    for at in [vec2(1.0, 1.0), vec2(2.0, 2.0)] {
        s.click(at);
        s.write("99999999999999999999");
        s.key(Key::PageUp);
        s.key(Key::Enter);
    }
    s.idle(10);
    assert!(!s.state.0.is_nan());
}
