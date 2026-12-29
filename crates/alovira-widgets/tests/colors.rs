//! Picking colors with the pointer, the keyboard and a screen reader.

mod common;
mod person;

use alovira_core::access::AccessRequest;
use alovira_core::input::{Event, Key, Modifiers};
use alovira_core::{Color, vec2};
use alovira_widgets::{ColorPicker, Widgets};
use common::Sim;

/// A picker that was opened from the keyboard.
fn opened(color: Color) -> Sim<Color> {
    let mut s = Sim::new(color, |ui, c| _ = ui.color_picker("Accent", c));
    s.key(Key::Tab);
    s.key(Key::Enter);
    s
}

#[test]
fn a_color_is_picked_with_the_keys() {
    let mut s = opened(Color::hex(0x804040));
    let [_, saturation, value] = s.state.to_hsv();
    s.key(Key::Tab);
    s.key(Key::Right);
    s.key(Key::Up);
    let [_, more, brighter] = s.state.to_hsv();
    assert!(more > saturation && brighter > value, "{:?}", s.state);
    // The bar of hues comes after the pad.
    s.key(Key::Tab);
    s.key(Key::Tab);
    s.key(Key::Right);
    assert!(s.state.to_hsv()[0] > 0.0, "{:?}", s.state);
}

#[test]
fn a_screen_reader_sets_every_part_of_a_color() {
    let mut s = opened(Color::hex(0x804040));
    for (name, number) in [("Saturation", 100.0), ("Brightness", 100.0), ("Hue", 120.0)] {
        let id = s.find(name).unwrap_or_else(|| panic!("nothing tells of {name}")).id;
        s.ctx.access_request(id, AccessRequest::SetNumber(number));
        s.idle(3);
        let now = s.find(name).and_then(|n| n.number).map(|n| n.now.round());
        assert_eq!(now, Some(number), "{name}");
    }
    let [r, g, b, _] = s.state.to_array();
    assert!(r < 0.01 && g > 0.99 && b < 0.01, "{:?}", s.state);
}

#[test]
fn black_keeps_its_hue_while_it_is_picked() {
    let mut s = opened(Color::hex(0x2060A0));
    let [hue, saturation, _] = s.state.to_hsv();
    let pad = s.rect("Saturation");
    let x = pad.min.x + pad.width() * saturation;
    s.drag(vec2(x, pad.center().y), vec2(x, pad.max.y + 40.0));
    assert_eq!(s.state.to_hsv()[2], 0.0);
    s.drag(vec2(x, pad.max.y - 1.0), vec2(x, pad.min.y));
    let now = s.state.to_hsv();
    assert!((now[0] - hue).abs() < 0.01 && (now[1] - saturation).abs() < 0.02, "{now:?}");
}

#[test]
fn the_opacity_and_a_palette_are_there_when_asked_for() {
    const PALETTE: [Color; 2] = [Color::hex(0x112233), Color::hex(0x445566)];
    let mut s = Sim::new(Color::hex(0x804040), |ui, c| {
        ui.add(ColorPicker::new("Ink", c).inline().alpha().palette(&PALETTE));
    });
    let id = s.find("Opacity").expect("there is a bar").id;
    s.ctx.access_request(id, AccessRequest::SetNumber(50.0));
    s.idle(3);
    assert_eq!(s.state.a, 0.5);
    let bar = s.rect("Opacity");
    s.drag(bar.center(), vec2(bar.max.x + 50.0, bar.center().y));
    assert_eq!(s.state.a, 1.0);
    let at = s.rect("#445566FF").center();
    s.click(at);
    assert_eq!(s.state, PALETTE[1]);
    assert_eq!(s.find("#445566FF").and_then(|n| n.selected), Some(true));
    s.rests();
}

#[test]
fn a_color_is_typed() {
    let mut s = Sim::new(Color::RED, |ui, c| {
        ui.add(ColorPicker::new("Ink", c).inline().hex_field());
    });
    let at = s.rect("#RRGGBB").center();
    s.click(at);
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::Char('a'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.frame([Event::Text("#1e9".into())]);
    s.idle(3);
    assert_eq!(s.state, Color::hex(0x11EE99), "three digits are a color too");
    s.frame([Event::Text("0f".into())]);
    s.idle(3);
    assert_eq!(s.state, Color::hex(0x11EE99), "five digits are none");
    s.frame([Event::Text("f".into())]);
    s.key(Key::Enter);
    assert_eq!(s.state, Color::hex(0x1E90FF));
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(value.as_deref(), Some("#1E90FF"), "written like all colors");
}

/// Command with Left goes to the start of a hex color, as in other fields.
#[cfg(target_os = "macos")]
#[test]
fn command_moves_to_the_start_of_a_hex_color_on_macos() {
    let mut s = Sim::new(Color::hex(0x1E90FF), |ui, c| {
        ui.add(ColorPicker::new("Ink", c).inline().hex_field());
    });
    s.click(s.rect("#RRGGBB").center());
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::Left);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.key(Key::Delete);
    s.idle(3);
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(value.as_deref(), Some("1E90FF"), "Command+Left put the caret before the hash");
    s.click(s.rect("#RRGGBB").center());
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::Right);
    s.key(Key::Backspace);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(3);
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(value.as_deref(), Some(""), "Command+Backspace clears the hex color");
}

/// Command with Delete clears a hex color from the start, as it deletes to the end of a line.
#[cfg(target_os = "macos")]
#[test]
fn command_delete_clears_a_hex_color_on_macos() {
    let mut s = Sim::new(Color::hex(0x1E90FF), |ui, c| {
        ui.add(ColorPicker::new("Ink", c).inline().hex_field());
    });
    s.click(s.rect("#RRGGBB").center());
    s.key(Key::Home);
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::Delete);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(3);
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(value.as_deref(), Some(""), "Command+Delete clears the hex color");
}

/// Control+Y puts back a hex color that Command+Delete removed.
#[cfg(target_os = "macos")]
#[test]
fn control_y_puts_back_a_hex_color_that_command_delete_removed_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Color::hex(0x1E90FF), |ui, c| {
        ui.add(ColorPicker::new("Ink", c).inline().hex_field());
    });
    s.click(s.rect("#RRGGBB").center());
    s.key(Key::Home);
    s.frame([Event::Modifiers(command), Event::Key(Key::Delete)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(3);
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(value.as_deref(), Some(""), "Command+Delete clears the hex color");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(3);
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(value.as_deref(), Some("#1E90FF"), "Control+Y puts the hex color back");
}

/// Control+Y puts back a hex color that Command+Backspace removed.
#[cfg(target_os = "macos")]
#[test]
fn control_y_puts_back_a_hex_color_that_command_backspace_removed_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Color::hex(0x1E90FF), |ui, c| {
        ui.add(ColorPicker::new("Ink", c).inline().hex_field());
    });
    s.click(s.rect("#RRGGBB").center());
    s.key(Key::End);
    s.frame([Event::Modifiers(command), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(3);
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(value.as_deref(), Some(""), "Command+Backspace clears the hex color");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(3);
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(value.as_deref(), Some("#1E90FF"), "Control+Y puts the hex color back");
}

/// Control+A and Control+K still edit a hex color.
#[cfg(target_os = "macos")]
#[test]
fn control_letters_edit_a_hex_color_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Color::hex(0x1E90FF), |ui, c| {
        ui.add(ColorPicker::new("Ink", c).inline().hex_field());
    });
    s.click(s.rect("#RRGGBB").center());
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('a'))]);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('k'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(3);
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(value.as_deref(), Some(""), "Control+K deletes the hex color");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(3);
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(value.as_deref(), Some("#1E90FF"), "Control+Y puts the hex color back");
}

/// Control+H is the Cocoa backspace, and still deletes a letter of a hex color.
#[cfg(target_os = "macos")]
#[test]
fn control_h_deletes_a_letter_of_a_hex_color_on_macos() {
    let mut s = Sim::new(Color::hex(0x1E90FF), |ui, c| {
        ui.add(ColorPicker::new("Ink", c).inline().hex_field());
    });
    s.click(s.rect("#RRGGBB").center());
    s.key(Key::End);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('h'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(3);
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(
        value.as_deref(),
        Some("#1E90F"),
        "Control+H deletes the last letter of the hex color"
    );
}

/// Control+D is the Cocoa forward delete, and still deletes a letter of a hex color.
#[cfg(target_os = "macos")]
#[test]
fn control_d_deletes_a_letter_of_a_hex_color_on_macos() {
    let mut s = Sim::new(Color::hex(0x1E90FF), |ui, c| {
        ui.add(ColorPicker::new("Ink", c).inline().hex_field());
    });
    s.click(s.rect("#RRGGBB").center());
    s.key(Key::Home);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('d'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(3);
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(value.as_deref(), Some("1E90FF"), "Control+D deletes the hash of the hex color");
}

/// Control+E still goes to the end of a hex color.
#[cfg(target_os = "macos")]
#[test]
fn control_e_moves_to_the_end_of_a_hex_color_on_macos() {
    let mut s = Sim::new(Color::hex(0x1E90FF), |ui, c| {
        ui.add(ColorPicker::new("Ink", c).inline().hex_field());
    });
    s.click(s.rect("#RRGGBB").center());
    s.key(Key::Home);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('e'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.key(Key::Backspace);
    s.idle(3);
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(
        value.as_deref(),
        Some("#1E90F"),
        "Control+E put the caret at the end of the hex color"
    );
}

/// Control+A still goes to the start of a hex color.
#[cfg(target_os = "macos")]
#[test]
fn control_a_moves_to_the_start_of_a_hex_color_on_macos() {
    let mut s = Sim::new(Color::hex(0x1E90FF), |ui, c| {
        ui.add(ColorPicker::new("Ink", c).inline().hex_field());
    });
    s.click(s.rect("#RRGGBB").center());
    s.key(Key::End);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('a'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.key(Key::Delete);
    s.idle(3);
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(value.as_deref(), Some("1E90FF"), "Control+A put the caret before the hash");
}

/// Control+T still swaps letters of a hex color.
#[cfg(target_os = "macos")]
#[test]
fn control_t_swaps_letters_of_a_hex_color_on_macos() {
    let mut s = Sim::new(Color::hex(0x1E90FA), |ui, c| {
        ui.add(ColorPicker::new("Ink", c).inline().hex_field());
    });
    s.click(s.rect("#RRGGBB").center());
    s.key(Key::End);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('t'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(3);
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(
        value.as_deref(),
        Some("#1E90AF"),
        "Control+T swaps the last two letters of the hex color"
    );
}

/// Control+B and Control+F still move one letter of a hex color.
#[cfg(target_os = "macos")]
#[test]
fn control_b_and_f_move_a_hex_color_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Color::hex(0x1E90FF), |ui, c| {
        ui.add(ColorPicker::new("Ink", c).inline().hex_field());
    });
    s.click(s.rect("#RRGGBB").center());
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('f'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.key(Key::Backspace);
    s.idle(3);
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(value.as_deref(), Some("1E90FF"), "Control+F went past the hash of the hex color");
    s.key(Key::End);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('b'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.frame([Event::Text("A".into())]);
    s.idle(3);
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(
        value.as_deref(),
        Some("1E90FAF"),
        "Control+B went back one letter of the hex color"
    );
}

/// Control+P and Control+N still go to the ends of a hex color.
#[cfg(target_os = "macos")]
#[test]
fn control_p_and_n_move_to_the_ends_of_a_hex_color_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Color::hex(0x1E90FF), |ui, c| {
        ui.add(ColorPicker::new("Ink", c).inline().hex_field());
    });
    s.click(s.rect("#RRGGBB").center());
    s.key(Key::End);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('p'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.key(Key::Delete);
    s.idle(3);
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(value.as_deref(), Some("1E90FF"), "Control+P put the caret before the hash");
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('n'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.key(Key::Backspace);
    s.idle(3);
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(
        value.as_deref(),
        Some("1E90F"),
        "Control+N put the caret at the end of the hex color"
    );
}

/// Control+O and Control+V leave a hex color of one line.
#[cfg(target_os = "macos")]
#[test]
fn control_o_and_v_leave_a_hex_color_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = Sim::new(Color::hex(0x1E90FF), |ui, c| {
        ui.add(ColorPicker::new("Ink", c).inline().hex_field());
    });
    s.click(s.rect("#RRGGBB").center());
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('o'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.frame([Event::Text("A".into())]);
    s.idle(3);
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(value.as_deref(), Some("A#1E90FF"), "Control+O left the hex color as it was");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('v'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(3);
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(value.as_deref(), Some("A#1E90FF"), "Control+V left the hex color as it was");
}

/// Option moves by words of a hex color.
#[cfg(target_os = "macos")]
#[test]
fn option_moves_by_words_of_a_hex_color_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Color::hex(0x1E90FF), |ui, c| {
        ui.add(ColorPicker::new("Ink", c).inline().hex_field());
    });
    s.click(s.rect("#RRGGBB").center());
    s.key(Key::End);
    s.frame([Event::Modifiers(option), Event::Key(Key::Left)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.frame([Event::Text("A".into())]);
    s.idle(3);
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(value.as_deref(), Some("#A1E90FF"), "Option+Left moves one word of the hex color");
}

/// On macOS, Option with Up goes to the start of a hex color.
#[cfg(target_os = "macos")]
#[test]
fn option_moves_to_the_start_of_a_hex_color_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Color::hex(0x1E90FF), |ui, c| {
        ui.add(ColorPicker::new("Ink", c).inline().hex_field());
    });
    s.click(s.rect("#RRGGBB").center());
    s.key(Key::End);
    s.frame([Event::Modifiers(option), Event::Key(Key::Up)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.frame([Event::Text("A".into())]);
    s.idle(3);
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(value.as_deref(), Some("A#1E90FF"), "Option+Up goes to the start of the hex color");
}

/// Option+Right from the start of a hex color goes to the end, and Option+Delete after the hash
/// leaves the hash.
#[cfg(target_os = "macos")]
#[test]
fn option_moves_and_deletes_a_hex_color_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Color::hex(0x1E90FF), |ui, c| {
        ui.add(ColorPicker::new("Ink", c).inline().hex_field());
    });
    s.click(s.rect("#RRGGBB").center());
    s.key(Key::Home);
    s.frame([Event::Modifiers(option), Event::Key(Key::Right)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.frame([Event::Text("A".into())]);
    s.idle(3);
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(
        value.as_deref(),
        Some("#1E90FFA"),
        "Option+Right from the start of a hex color goes to the end"
    );

    let mut s = Sim::new(Color::hex(0x1E90FF), |ui, c| {
        ui.add(ColorPicker::new("Ink", c).inline().hex_field());
    });
    s.click(s.rect("#RRGGBB").center());
    s.key(Key::Home);
    s.key(Key::Right);
    s.frame([Event::Modifiers(option), Event::Key(Key::Delete)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(3);
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(value.as_deref(), Some("#"), "Option+Delete after the hash leaves the hash");
}

/// Option+Backspace removes the digits of a hex color and leaves the hash.
#[cfg(target_os = "macos")]
#[test]
fn option_backspace_leaves_the_hash_of_a_hex_color_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = Sim::new(Color::hex(0x1E90FF), |ui, c| {
        ui.add(ColorPicker::new("Ink", c).inline().hex_field());
    });
    s.click(s.rect("#RRGGBB").center());
    s.key(Key::End);
    s.frame([Event::Modifiers(option), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(3);
    let value = s.find("#RRGGBB").and_then(|n| n.value.clone());
    assert_eq!(value.as_deref(), Some("#"), "Option+Backspace leaves the hash of the hex color");
}

#[test]
fn what_is_no_color_can_still_be_picked() {
    let odd = Color::rgba(f32::NAN, f32::INFINITY, -3.0, f32::NAN);
    let mut s = Sim::new(odd, |ui, c| {
        ui.add(ColorPicker::new("Ink", c).inline().alpha().width(f32::MAX));
    });
    let pad = s.rect("Saturation");
    s.click(vec2(pad.min.x + 1.0, pad.min.y + 1.0));
    assert!(s.state.to_array().iter().all(|v| (0.0..=1.0).contains(v)), "{:?}", s.state);
}
