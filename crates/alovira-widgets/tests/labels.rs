//! Uses chips, tags, pages, ratings, banners and lines that wrap like a person would.

mod common;
mod person;

use alovira_core::access::AccessRequest;
use alovira_core::context::Repaint;
use alovira_core::input::{Event, Key, Modifiers};
use alovira_core::{Color, Corners, Id, Ui, rect, vec2};
use alovira_widgets::{Avatar, Badge, Banner, Chip, Rating, TagField, Widgets};
use common::Sim;

struct Page {
    width: f32,
    on: bool,
    removed: u32,
    tags: Vec<String>,
    page: usize,
    pages: usize,
    stars: u32,
    shown: bool,
    tried: u32,
    clicked: Vec<usize>,
    still: bool,
}

fn sim(page: fn(&mut Ui, &mut Page)) -> Sim<Page> {
    let page_state = Page {
        width: 700.0,
        on: false,
        removed: 0,
        tags: Vec::new(),
        page: 0,
        pages: 40,
        stars: 3,
        shown: true,
        tried: 0,
        clicked: Vec::new(),
        still: false,
    };
    Sim::new(page_state, page)
}

fn within(ui: &mut Ui, s: &mut Page, f: impl FnOnce(&mut Ui, &mut Page)) {
    ui.at(Id::new("page"), rect(10.0, 10.0, s.width, 580.0), |ui| f(ui, s));
}

fn click_on(s: &mut Sim<Page>, name: &str) {
    let at = s.rect(name).center();
    s.click(at);
}

#[test]
fn chips_are_switched_and_removed() {
    let mut s = sim(|ui, s| {
        within(ui, s, |ui, s| {
            ui.chip("On sale", &mut s.on);
            s.removed += u32::from(ui.add(Chip::new("Tag").removable()).changed);
            ui.badge("New");
            ui.add(Badge::new("Late").tint(Color::RED).solid());
            ui.add(Avatar::new("Ada Lovelace").status(Color::GREEN));
        });
    });
    click_on(&mut s, "On sale");
    assert!(s.state.on);
    assert_eq!(s.find("On sale").and_then(|n| n.toggled), Some(true));
    click_on(&mut s, "Tag");
    assert_eq!(s.state.removed, 0);
    click_on(&mut s, "Remove Tag");
    assert_eq!(s.state.removed, 1);
    assert!(s.find("New").is_some() && s.find("Ada Lovelace").is_some());
    s.rests();
}

/// Control+H and Control+D are the Cocoa delete keys, and still remove a focused chip.
#[cfg(target_os = "macos")]
#[test]
fn control_h_and_d_remove_a_chip_on_macos() {
    let mut s = sim(|ui, s| {
        within(ui, s, |ui, s| {
            s.removed += u32::from(ui.add(Chip::new("Tag").removable()).changed);
        });
    });
    let id = s.find("Tag").expect("the chip").id;
    s.ctx.access_request(id, AccessRequest::Focus);
    s.idle(2);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('h'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.removed, 1, "Control+H removes the chip");
    s.ctx.access_request(id, AccessRequest::Focus);
    s.idle(2);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('d'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.removed, 2, "Control+D removes the chip");
}

/// Command with Backspace still removes a focused chip, as Backspace does.
#[test]
fn command_backspace_removes_a_chip() {
    let mut s = sim(|ui, s| {
        within(ui, s, |ui, s| {
            s.removed += u32::from(ui.add(Chip::new("Tag").removable()).changed);
        });
    });
    let id = s.find("Tag").expect("the chip").id;
    s.ctx.access_request(id, AccessRequest::Focus);
    s.idle(2);
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::Backspace);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.removed, 1, "Command+Backspace removes the chip");
}

/// Command with Delete still removes a focused chip, as Delete does.
#[cfg(target_os = "macos")]
#[test]
fn command_delete_removes_a_chip_on_macos() {
    let mut s = sim(|ui, s| {
        within(ui, s, |ui, s| {
            s.removed += u32::from(ui.add(Chip::new("Tag").removable()).changed);
        });
    });
    let id = s.find("Tag").expect("the chip").id;
    s.ctx.access_request(id, AccessRequest::Focus);
    s.idle(2);
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::Delete);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.removed, 1, "Command+Delete removes the chip");
}

fn tags(ui: &mut Ui, s: &mut Page) {
    within(ui, s, |ui, s| _ = ui.add(TagField::new("Add", &mut s.tags)));
}

#[test]
fn tags_are_written_and_taken_back() {
    let mut s = sim(tags);
    click_on(&mut s, "Add");
    s.frame([Event::Text("  red ".into())]);
    s.key(Key::Enter);
    s.frame([Event::Text("green, ,red,ฟ้า,bl".into())]);
    s.idle(2);
    assert_eq!(s.state.tags, ["red", "green", "ฟ้า"], "nothing empty or twice");
    s.frame([Event::Text("ue".into())]);
    s.key(Key::Enter);
    assert_eq!(s.state.tags.last().map(String::as_str), Some("blue"));
    s.key(Key::Enter);
    assert_eq!(s.state.tags.len(), 4);

    s.frame([Event::Text("x".into())]);
    s.key(Key::Backspace);
    assert_eq!(s.state.tags.len(), 4, "it belongs to the letter");
    s.key(Key::Backspace);
    assert_eq!(s.state.tags, ["red", "green", "ฟ้า"]);
    click_on(&mut s, "Remove green");
    assert_eq!(s.state.tags, ["red", "ฟ้า"]);
}

/// Command with Left or Backspace still edits the text that is being typed as a tag.
#[cfg(target_os = "macos")]
#[test]
fn command_edits_the_text_of_a_tag_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let mut s = sim(tags);
    s.state.tags = vec!["red".into()];
    click_on(&mut s, "Add");
    s.frame([Event::Text("blue".into())]);
    s.idle(2);
    s.frame([Event::Modifiers(command), Event::Key(Key::Left)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.frame([Event::Text("x".into())]);
    s.key(Key::Enter);
    assert_eq!(s.state.tags, ["red", "xblue"], "Command+Left goes to the start of the tag");

    s.frame([Event::Text("green".into())]);
    s.idle(2);
    s.frame([Event::Modifiers(command), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.key(Key::Enter);
    assert_eq!(s.state.tags, ["red", "xblue"], "Command+Backspace clears the tag being typed");
    s.frame([Event::Modifiers(command), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(
        s.state.tags,
        ["red"],
        "Command+Backspace takes back the last tag when nothing is typed"
    );
}

/// Control+H is the Cocoa backspace, and still takes back the last tag when nothing is being typed.
#[cfg(target_os = "macos")]
#[test]
fn control_h_takes_back_the_last_tag_on_macos() {
    let mut s = sim(tags);
    s.state.tags = vec!["red".into(), "blue".into()];
    click_on(&mut s, "Add");
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('h'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.tags, ["red"], "Control+H takes back the last tag");
    s.frame([Event::Text("blue".into())]);
    s.idle(2);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('h'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.tags, ["red"], "Control+H while typing takes back the letter");
    s.key(Key::Enter);
    assert_eq!(s.state.tags, ["red", "blu"]);
}

/// Control+D is the Cocoa forward delete, and still takes a letter of the tag being typed.
#[cfg(target_os = "macos")]
#[test]
fn control_d_deletes_a_letter_of_a_tag_on_macos() {
    let mut s = sim(tags);
    s.state.tags = vec!["red".into()];
    click_on(&mut s, "Add");
    s.frame([Event::Text("blue".into())]);
    s.idle(2);
    s.key(Key::Home);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('d'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.key(Key::Enter);
    assert_eq!(s.state.tags, ["red", "lue"], "Control+D deletes the first letter of the tag");
}

/// Control+K still clears the tag being typed, as Command+Backspace does.
#[cfg(target_os = "macos")]
#[test]
fn control_k_clears_the_tag_being_typed_on_macos() {
    let mut s = sim(tags);
    s.state.tags = vec!["red".into()];
    click_on(&mut s, "Add");
    s.frame([Event::Text("blue".into())]);
    s.idle(2);
    s.key(Key::Home);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('k'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.key(Key::Enter);
    assert_eq!(
        s.state.tags,
        ["red"],
        "Control+K clears the tag being typed, so Enter adds nothing"
    );
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('y'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.key(Key::Enter);
    assert_eq!(s.state.tags, ["red", "blue"], "Control+Y puts the tag being typed back");
}

/// Command with Delete still clears the tag being typed.
#[cfg(target_os = "macos")]
#[test]
fn command_delete_clears_the_tag_being_typed_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let mut s = sim(tags);
    s.state.tags = vec!["red".into()];
    click_on(&mut s, "Add");
    s.frame([Event::Text("blue".into())]);
    s.idle(2);
    s.key(Key::Home);
    s.frame([Event::Modifiers(command), Event::Key(Key::Delete)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.key(Key::Enter);
    assert_eq!(s.state.tags, ["red"], "Command+Delete clears the tag being typed");
}

/// Control+Y puts back a tag that Command+Delete removed.
#[cfg(target_os = "macos")]
#[test]
fn control_y_puts_back_a_tag_that_command_delete_removed_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = sim(tags);
    s.state.tags = vec!["red".into()];
    click_on(&mut s, "Add");
    s.frame([Event::Text("blue".into())]);
    s.idle(2);
    s.key(Key::Home);
    s.frame([Event::Modifiers(command), Event::Key(Key::Delete)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.key(Key::Enter);
    assert_eq!(s.state.tags, ["red", "blue"], "Control+Y puts the tag being typed back");
}

/// Control+Y puts back a tag that Command+Backspace removed.
#[cfg(target_os = "macos")]
#[test]
fn control_y_puts_back_a_tag_that_command_backspace_removed_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = sim(tags);
    s.state.tags = vec!["red".into()];
    click_on(&mut s, "Add");
    s.frame([Event::Text("blue".into())]);
    s.idle(2);
    s.key(Key::End);
    s.frame([Event::Modifiers(command), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.key(Key::Enter);
    assert_eq!(s.state.tags, ["red", "blue"], "Control+Y puts the tag being typed back");
}

/// Control+A and Control+E still go to the ends of the tag being typed.
#[cfg(target_os = "macos")]
#[test]
fn control_a_and_e_move_to_the_ends_of_a_tag_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = sim(tags);
    s.state.tags = vec!["red".into()];
    click_on(&mut s, "Add");
    s.frame([Event::Text("blue".into())]);
    s.idle(2);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('a'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.frame([Event::Text("x".into())]);
    s.key(Key::Enter);
    assert_eq!(s.state.tags, ["red", "xblue"], "Control+A goes to the start of the tag");
    click_on(&mut s, "Add");
    s.frame([Event::Text("green".into())]);
    s.idle(2);
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('e'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.frame([Event::Text("y".into())]);
    s.key(Key::Enter);
    assert_eq!(s.state.tags, ["red", "xblue", "greeny"], "Control+E goes to the end of the tag");
}

/// Control+T still swaps letters of the tag being typed.
#[cfg(target_os = "macos")]
#[test]
fn control_t_swaps_letters_of_a_tag_on_macos() {
    let mut s = sim(tags);
    s.state.tags = vec!["red".into()];
    click_on(&mut s, "Add");
    s.frame([Event::Text("blue".into())]);
    s.idle(2);
    s.key(Key::End);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('t'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.key(Key::Enter);
    assert_eq!(s.state.tags, ["red", "bleu"], "Control+T swaps the last two letters of the tag");
}

/// Control+B and Control+F still move one letter of the tag being typed.
#[cfg(target_os = "macos")]
#[test]
fn control_b_and_f_move_a_tag_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = sim(tags);
    s.state.tags = vec!["red".into()];
    click_on(&mut s, "Add");
    s.frame([Event::Text("blue".into())]);
    s.idle(2);
    s.key(Key::End);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('b'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.frame([Event::Text("X".into())]);
    s.idle(2);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('f'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.frame([Event::Text("Y".into())]);
    s.idle(2);
    s.key(Key::Enter);
    assert_eq!(
        s.state.tags,
        ["red", "bluXeY"],
        "Control+B and Control+F move one letter of the tag"
    );
}

/// Control+P and Control+N still go to the ends of the tag being typed.
#[cfg(target_os = "macos")]
#[test]
fn control_p_and_n_move_to_the_ends_of_a_tag_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = sim(tags);
    s.state.tags = vec!["red".into()];
    click_on(&mut s, "Add");
    s.frame([Event::Text("blue".into())]);
    s.idle(2);
    s.key(Key::End);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('p'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.frame([Event::Text("x".into())]);
    s.idle(2);
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('n'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.frame([Event::Text("y".into())]);
    s.idle(2);
    s.key(Key::Enter);
    assert_eq!(
        s.state.tags,
        ["red", "xbluey"],
        "Control+P and Control+N go to the ends of the tag"
    );
}

/// Control+O and Control+V leave the tag being typed.
#[cfg(target_os = "macos")]
#[test]
fn control_o_and_v_leave_a_tag_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = sim(tags);
    s.state.tags = vec!["red".into()];
    click_on(&mut s, "Add");
    s.frame([Event::Text("blue".into())]);
    s.idle(2);
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('o'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.frame([Event::Text("x".into())]);
    s.idle(2);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('v'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.key(Key::Enter);
    assert_eq!(s.state.tags, ["red", "xblue"], "Control+O and Control+V left the tag as it was");
}

/// Option moves and deletes by words of the tag being typed.
#[cfg(target_os = "macos")]
#[test]
fn option_moves_and_deletes_by_words_of_a_tag_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = sim(tags);
    s.state.tags = vec!["red".into()];
    click_on(&mut s, "Add");
    s.frame([Event::Text("hello world".into())]);
    s.idle(2);
    s.key(Key::End);
    s.frame([Event::Modifiers(option), Event::Key(Key::Left)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.frame([Event::Text("X".into())]);
    s.idle(2);
    s.key(Key::Enter);
    assert_eq!(s.state.tags, ["red", "hello Xworld"], "Option+Left moves one word of the tag");

    click_on(&mut s, "Add");
    s.frame([Event::Text("hello world".into())]);
    s.idle(2);
    s.key(Key::End);
    s.frame([Event::Modifiers(option), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.key(Key::Enter);
    assert_eq!(
        s.state.tags,
        ["red", "hello Xworld", "hello"],
        "Option+Backspace removes the last word of the tag"
    );
}

/// On macOS, Option with Up goes to the start of the tag being typed.
#[cfg(target_os = "macos")]
#[test]
fn option_moves_to_the_start_of_a_tag_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = sim(tags);
    s.state.tags = vec!["red".into()];
    click_on(&mut s, "Add");
    s.frame([Event::Text("hello world".into())]);
    s.idle(2);
    s.key(Key::End);
    s.frame([Event::Modifiers(option), Event::Key(Key::Up)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.frame([Event::Text("X".into())]);
    s.idle(2);
    s.key(Key::Enter);
    assert_eq!(s.state.tags, ["red", "Xhello world"], "Option+Up goes to the start of the tag");
}

/// Option+Delete removes the next word of the tag being typed.
#[cfg(target_os = "macos")]
#[test]
fn option_delete_removes_the_next_word_of_a_tag_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = sim(tags);
    s.state.tags = vec!["red".into()];
    click_on(&mut s, "Add");
    s.frame([Event::Text("hello world".into())]);
    s.idle(2);
    s.key(Key::Home);
    s.frame([Event::Modifiers(option), Event::Key(Key::Delete)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.key(Key::Enter);
    assert_eq!(s.state.tags, ["red", "world"], "Option+Delete removes the next word of the tag");
}

/// Option+Shift+Right selects a word of the tag being typed.
#[cfg(target_os = "macos")]
#[test]
fn option_shift_right_selects_a_word_of_a_tag_on_macos() {
    let option_shift = Modifiers { shift: true, alt: true, ..Modifiers::default() };
    let mut s = sim(tags);
    s.state.tags = vec!["red".into()];
    click_on(&mut s, "Add");
    s.frame([Event::Text("hello world".into())]);
    s.idle(2);
    s.key(Key::Home);
    s.frame([Event::Modifiers(option_shift), Event::Key(Key::Right)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.frame([Event::Text("X".into())]);
    s.idle(2);
    s.key(Key::Enter);
    assert_eq!(s.state.tags, ["red", "X world"], "Option+Shift+Right selects a word of the tag");
}

/// Option+Backspace still removes a focused chip, as Backspace does.
#[cfg(target_os = "macos")]
#[test]
fn option_backspace_removes_a_chip_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = sim(|ui, s| {
        within(ui, s, |ui, s| {
            s.removed += u32::from(ui.add(Chip::new("Tag").removable()).changed);
        });
    });
    let id = s.find("Tag").expect("the chip").id;
    s.ctx.access_request(id, AccessRequest::Focus);
    s.idle(3);
    s.frame([Event::Modifiers(option), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.removed, 1, "Option+Backspace removes the chip");
}

#[test]
fn tags_wrap_and_stay_inside() {
    let mut s = sim(tags);
    s.state.width = 220.0;
    s.state.tags = (0..12).map(|i| format!("tag {i}")).collect();
    s.state.tags.push("a tag that is much longer than there is room for it".into());
    s.idle(3);
    let nodes = s.out.access.as_ref().expect("it is on");
    assert!(nodes.iter().all(|n| n.rect.max.x <= 230.5), "{nodes:?}");
    assert!(s.rect("Add").min.y > s.rect("tag 11").max.y);
}

fn pages(ui: &mut Ui, s: &mut Page) {
    within(ui, s, |ui, s| _ = ui.pagination(&mut s.page, s.pages));
}

#[test]
fn pages_are_turned() {
    let mut s = sim(pages);
    let next = s.rect("Next page");
    click_on(&mut s, "Previous page");
    assert_eq!(s.state.page, 0, "there is none before the first");
    click_on(&mut s, "40");
    assert_eq!(s.state.page, 39);
    click_on(&mut s, "Next page");
    assert_eq!(s.state.page, 39);
    click_on(&mut s, "Previous page");
    click_on(&mut s, "Previous page");
    assert_eq!(s.state.page, 37);
    assert_eq!(s.rect("Next page"), next, "the buttons stay in place");

    s.state.width = 130.0;
    s.idle(3);
    assert!(s.rect("Next page").max.x <= 140.5);
    click_on(&mut s, "Next page");
    assert_eq!(s.state.page, 38);
    // Fewer pages than before, as after a search.
    s.state.pages = 0;
    s.idle(3);
    assert_eq!(s.state.page, 0);
    s.rests();
}

#[test]
fn a_rating_is_set_and_taken_back() {
    let mut s = sim(|ui, s| {
        within(ui, s, |ui, s| _ = ui.add(Rating::new("Taste", &mut s.stars)));
    });
    let r = s.rect("Taste");
    let star = |i: f32| vec2(r.min.x + r.width() * (i - 0.5) / 5.0, r.center().y);
    s.click(star(5.0));
    assert_eq!(s.state.stars, 5);
    s.click(star(2.0));
    assert_eq!(s.state.stars, 2);
    s.click(star(2.0));
    assert_eq!(s.state.stars, 0);
    let id = s.find("Taste").expect("stars").id;
    s.ctx.access_request(id, AccessRequest::Focus);
    s.idle(2);
    s.key(Key::Right);
    s.key(Key::Enter);
    assert_eq!(s.state.stars, 1, "Enter does not click what is below the pointer");
    s.ctx.access_request(id, AccessRequest::SetNumber(99.0));
    s.idle(2);
    assert_eq!(s.state.stars, 5);
    s.rests();
}

/// Command with Left or Right still moves one star.
#[cfg(target_os = "macos")]
#[test]
fn command_arrows_still_move_one_star_on_macos() {
    let mut s = sim(|ui, s| {
        within(ui, s, |ui, s| _ = ui.add(Rating::new("Taste", &mut s.stars)));
    });
    s.state.stars = 3;
    s.idle(2);
    let id = s.find("Taste").expect("stars").id;
    s.ctx.access_request(id, AccessRequest::Focus);
    s.idle(2);
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::Right);
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.stars, 4, "Command+Right still moves one star");
}

#[test]
fn a_banner_acts_and_leaves() {
    let mut s = sim(|ui, s| {
        within(ui, s, |ui, s| {
            let banner = Banner::error("Not saved").text("The disk is full, so nothing was kept.");
            let banner = banner.action("Try again").dismissible(&mut s.shown);
            s.tried += u32::from(banner.show(ui).clicked);
            ui.label("Below");
        });
    });
    for width in [700.0, 240.0] {
        s.state.width = width;
        s.idle(3);
        let banner = s.rect("Not saved");
        for name in ["Try again", "Close"] {
            let r = s.rect(name);
            assert!(banner.contains(r.min) && banner.contains(r.max), "{name} at {width}");
        }
    }
    click_on(&mut s, "Try again");
    assert_eq!(s.state.tried, 1);
    click_on(&mut s, "Close");
    assert!(!s.state.shown && s.find("Not saved").is_none());
    assert!(s.rect("Below").min.y < 20.0, "it leaves no gap");
    s.rests();
}

const WAY: [&str; 6] = ["Home", "Documents", "Reports", "2027", "March", "Costs"];

#[test]
fn the_way_to_a_page_is_clicked() {
    let mut s = sim(|ui, s| {
        within(ui, s, |ui, s| s.clicked.extend(ui.breadcrumbs(&WAY)));
    });
    click_on(&mut s, "Reports");
    click_on(&mut s, "Home");
    click_on(&mut s, "Costs");
    assert_eq!(s.state.clicked, [2, 0], "the last one is the page itself");

    s.state.clicked.clear();
    s.state.width = 260.0;
    s.idle(3);
    assert!(s.find("Documents").is_none() && s.find("Home").is_some());
    let end = s.rect("Costs").max.x;
    assert!(end <= 270.5, "{end}");
    let more = s.rect("Home").max.x + 34.0;
    let y = s.rect("Home").center().y;
    s.click(vec2(more, y));
    click_on(&mut s, "Documents");
    assert_eq!(s.state.clicked, [1]);
    s.rests();
}

#[test]
fn a_flow_wraps_and_follows_the_width() {
    let mut s = sim(|ui, s| {
        within(ui, s, |ui, s| {
            ui.flow(12, |ui, i| {
                if ui.button(format!("Button {i}")).clicked {
                    s.clicked.push(i);
                }
            });
            ui.label("Below");
        });
    });
    for width in [700.0, 300.0, 120.0] {
        s.state.width = width;
        // One frame is enough, so nothing jumps.
        s.idle(1);
        let all: Vec<_> = (0..12).map(|i| s.rect(&format!("Button {i}"))).collect();
        for (i, a) in all.iter().enumerate() {
            assert!(a.max.x <= 10.5 + width, "{i} at {width}: {a:?}");
            assert!(all[..i].iter().all(|b| a.intersect(*b).is_empty()), "{i} at {width}");
        }
        assert!(s.rect("Below").min.y >= all[11].max.y);
        s.click(all[11].center());
    }
    assert_eq!(s.state.clicked, [11, 11, 11]);
    s.rests();
}

#[test]
fn steps_tell_how_far_one_got() {
    let mut s = sim(|ui, s| {
        within(ui, s, |ui, s| _ = ui.steps(&["Cart", "Address", "Payment"], s.stars as usize - 2));
    });
    assert_eq!(s.find("Cart").and_then(|n| n.value.as_deref()), Some("done"));
    assert_eq!(s.find("Address").and_then(|n| n.selected), Some(true));
    s.rests();
}

#[test]
fn a_skeleton_moves_unless_motion_is_unwelcome() {
    let mut s = sim(|ui, s| {
        ui.ctx.theme.reduce_motion = s.still;
        ui.skeleton((200.0, 20.0), Corners::Capsule);
    });
    s.idle(200);
    assert_eq!(s.out.repaint, Repaint::Now);
    s.state.still = true;
    s.rests();
}

#[test]
fn a_setting_gives_its_control_the_room_beside_the_title() {
    let page = |ui: &mut Ui, w: &mut f32| {
        ui.setting("Language", |ui| *w = ui.segmented(&mut 0, &["English", "ไทย"]).rect.width());
        let free = ui.segmented(&mut 0, &["English", "ไทย "]).rect.width();
        *w /= free;
    };
    let s = Sim::start(alovira_core::Context::default(), 1, 0.0, page);
    assert!(s.state > 0.95, "{}", s.state);
}
