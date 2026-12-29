//! Uses grids, trees, searchable choices, ranges and docks like a person would.

mod common;
mod person;

use alovira_core::access::AccessRequest;
use alovira_core::context::Command;
use alovira_core::input::{Event, Key, Modifiers};
use alovira_core::{Icon, Id, Ui, Vec2, rect, vec2};
use alovira_widgets::{
    Autocomplete, Column, ComboBox, DataGrid, Date, DateRangePicker, Dock, DockArea, GridCell,
    GridEvent, Nesting, RangeSlider, Sort, TextField, Tree, Widgets,
};
use common::Sim;

impl<S> Sim<S> {
    fn double_click(&mut self, at: Vec2) {
        self.frame([Event::PointerMoved(at)]);
        for e in [Event::PointerDown, Event::PointerUp, Event::PointerDown, Event::PointerUp] {
            self.frame([e]);
        }
        self.idle(5);
    }

    fn click_on(&mut self, name: &str) {
        let at = self.rect(name).center();
        self.click(at);
    }

    fn write(&mut self, text: &str) {
        self.frame([Event::Text(text.into())]);
        self.idle(5);
    }
}

// ---- Grid ----

struct Sheet {
    rows: Vec<[String; 2]>,
    at: Option<GridCell>,
    sort: Option<Sort>,
    events: Vec<GridEvent>,
    by_cell: bool,
    widths: Vec<Option<f32>>,
    /// Rows that were asked for in the last frame.
    asked: usize,
}

fn sheet(count: usize, by_cell: bool) -> Sim<Sheet> {
    let rows = (0..count).map(|i| [format!("Row {i}"), format!("{}", i * i)]).collect();
    let (at, sort, events) = (None, None, Vec::new());
    Sim::new(Sheet { rows, at, sort, events, by_cell, widths: Vec::new(), asked: 0 }, show_sheet)
}

/// Rows begin at 32 and are 34 high. The first column ends at 200.
fn show_sheet(ui: &mut Ui, s: &mut Sheet) {
    let columns = [
        Column::new("Name").width(200.0).sortable().editable(),
        Column::new("Number").at_end().sortable(),
    ];
    let mut grid = DataGrid::new("Sheet", &columns).sort(s.sort).selected(&mut s.at).height(400.0);
    grid = grid.widths(&mut s.widths);
    if s.by_cell {
        grid = grid.by_cell();
    }
    let asked = std::cell::Cell::new(0);
    let event = grid.show(ui, s.rows.len(), |c| {
        asked.set(asked.get() + 1);
        s.rows[c.row][c.column].as_str().into()
    });
    s.asked = asked.get();
    if let Some(GridEvent::Edited(c, text)) = &event {
        s.rows[c.row][c.column].clone_from(text);
    }
    if let Some(GridEvent::Sorted(sort)) = event {
        s.sort = Some(sort);
    }
    s.events.extend(event);
    ui.text_field("Other", &mut String::new());
}

fn cell(row: usize, column: usize) -> Option<GridCell> {
    Some(GridCell { row, column })
}

/// Middle of a cell in the first column.
fn first(row: usize) -> Vec2 {
    vec2(100.0, 32.0 + 34.0 * (row as f32 + 0.5))
}

#[test]
fn a_grid_only_asks_for_visible_rows() {
    let mut s = sheet(1_000_000, true);
    assert!(s.state.asked < 200, "{}", s.state.asked);
    s.click(first(0));
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::End);
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.at, cell(999_999, 0));
    assert!(s.find("Row 999999, 999998000001").is_some(), "it scrolled there");
    assert!(s.state.asked < 200, "{}", s.state.asked);
    s.rests();
}

#[test]
fn a_grid_is_used_with_the_keys() {
    let mut s = sheet(50, true);
    s.click(first(2));
    assert_eq!(s.state.at, cell(2, 0));
    for (key, at) in [
        (Key::Down, cell(3, 0)),
        (Key::Right, cell(3, 1)),
        (Key::Right, cell(3, 1)),
        (Key::Up, cell(2, 1)),
        (Key::Home, cell(2, 0)),
        (Key::Up, cell(1, 0)),
        (Key::PageDown, cell(11, 0)),
        (Key::PageUp, cell(1, 0)),
    ] {
        s.key(key);
        assert_eq!(s.state.at, at, "{key:?}");
    }
    // The second column cannot be written into, so Enter opens the row.
    s.key(Key::Right);
    s.key(Key::Enter);
    assert_eq!(s.state.events, [GridEvent::Opened(1)]);
    s.write("x");
    assert_eq!(s.state.rows[1][1], "1");
}

/// Command with an arrow goes to the first or last row or column, as Command+Home and Command+End do.
#[test]
fn command_arrows_go_to_the_ends_of_a_grid() {
    struct Wide {
        at: Option<GridCell>,
    }
    fn show(ui: &mut Ui, s: &mut Wide) {
        let columns = [
            Column::new("Alpha").width(120.0),
            Column::new("Bravo").width(120.0),
            Column::new("Charlie").width(120.0),
            Column::new("Delta").width(120.0),
        ];
        let grid = DataGrid::new("Wide", &columns).selected(&mut s.at).by_cell().height(200.0);
        grid.show(ui, 8, |c| format!("{}{}", ["A", "B", "C", "D"][c.column], c.row).into());
    }
    let mut s = Sim::new(Wide { at: None }, show);
    s.click(first(3));
    assert_eq!(s.state.at, cell(3, 0));
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::Right);
    assert_eq!(s.state.at, cell(3, 3), "Command+Right");
    s.key(Key::Left);
    assert_eq!(s.state.at, cell(3, 0), "Command+Left");
    s.key(Key::Up);
    assert_eq!(s.state.at, cell(0, 0), "Command+Up");
    s.key(Key::Down);
    assert_eq!(s.state.at, cell(7, 0), "Command+Down");
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.key(Key::Up);
    assert_eq!(s.state.at, cell(6, 0), "Up without Command");
}

/// Command with Left or Right still goes to the first or last column of a nested table.
#[test]
fn command_arrows_go_to_the_ends_of_a_nested_grid() {
    let mut s = Sim::new(Shelves { by_cell: true, ..Shelves::default() }, shelves);
    s.click(first(0));
    s.key(Key::Right);
    assert_eq!((s.state.at, s.state.open.len()), (cell(0, 0), 1), "Right opens the shelf");
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::Right);
    assert_eq!(s.state.at, cell(0, 1), "Command+Right goes to the last column");
    s.key(Key::Left);
    assert_eq!(s.state.at, cell(0, 0), "Command+Left goes to the first column");
    s.key(Key::Left);
    assert_eq!(
        (s.state.at, s.state.open.len()),
        (cell(0, 0), 1),
        "Command+Left on the first column leaves the shelf open"
    );
    s.frame([Event::Modifiers(Modifiers::default())]);
}

#[test]
fn a_wide_grid_scrolls_sideways_to_the_last_column() {
    struct Wide {
        at: Option<GridCell>,
    }
    fn show(ui: &mut Ui, s: &mut Wide) {
        let columns = [
            Column::new("Alpha").width(280.0),
            Column::new("Bravo").width(280.0),
            Column::new("Charlie").width(280.0),
            Column::new("Delta").width(280.0),
        ];
        let grid = DataGrid::new("Wide", &columns).selected(&mut s.at).by_cell().height(200.0);
        grid.show(ui, 3, |c| format!("{}{}", ["A", "B", "C", "D"][c.column], c.row).into());
    }
    let mut s = Sim::new(Wide { at: None }, show);
    let alpha = s.rect("Alpha");
    let delta = s.rect("Delta");
    assert!(alpha.min.x >= 0.0 && alpha.max.x <= 800.0, "{alpha:?}");
    assert!(delta.min.x >= 800.0, "the last title starts past the right edge: {delta:?}");
    s.click(first(0));
    s.key(Key::End);
    assert_eq!(s.state.at, cell(0, 3));
    s.rests();
    let title = s.rect("Delta");
    assert!(title.min.x >= 0.0 && title.max.x <= 800.0, "{title:?}");
    s.key(Key::Home);
    s.rests();
    let title = s.rect("Alpha");
    assert!(title.min.x >= 0.0 && title.max.x <= 800.0, "{title:?}");
}

#[test]
fn cells_are_written_into() {
    let mut s = sheet(5, true);
    // Typing replaces the text, and Enter keeps it.
    s.click(first(1));
    s.write("A");
    s.write("da");
    s.key(Key::Enter);
    assert_eq!(s.state.rows[1][0], "Ada");
    // The keys work on the grid again.
    s.key(Key::Down);
    assert_eq!(s.state.at, cell(2, 0));

    // Enter goes on with the text, and Escape forgets what was written.
    s.key(Key::Enter);
    s.write("!");
    s.key(Key::Enter);
    assert_eq!(s.state.rows[2][0], "Row 2!");
    s.key(Key::Enter);
    s.write("?");
    s.key(Key::Escape);
    assert_eq!(s.state.rows[2][0], "Row 2!");

    // A double click starts too, and a click elsewhere keeps the text.
    s.double_click(first(3));
    s.write("+");
    s.click(first(0));
    assert_eq!(s.state.rows[3][0], "Row 3+");
    assert_eq!(s.state.at, cell(0, 0));

    s.key(Key::Delete);
    assert_eq!(s.state.rows[0][0], "");
    s.rests();
}

/// Control+H and Control+D are the Cocoa delete keys, and still clear a cell.
#[cfg(target_os = "macos")]
#[test]
fn control_h_and_d_clear_a_cell_on_macos() {
    let mut s = sheet(5, true);
    s.click(first(1));
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('h'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.rows[1][0], "", "Control+H clears the cell");
    s.key(Key::Down);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('d'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.rows[2][0], "", "Control+D clears the cell");
}

/// Command with Backspace still clears a cell, as Backspace does.
#[test]
fn command_backspace_clears_a_cell() {
    let mut s = sheet(5, true);
    s.click(first(1));
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::Backspace);
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.rows[1][0], "", "Command+Backspace clears the cell");
}

/// Command with Left or Right still goes to the ends of the text while a cell is written into.
#[cfg(target_os = "macos")]
#[test]
fn command_moves_to_the_ends_of_a_cell_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let mut s = sheet(5, true);
    s.click(first(1));
    s.key(Key::Enter);
    s.idle(3);
    s.frame([Event::Modifiers(command), Event::Key(Key::Left)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("X");
    s.key(Key::Enter);
    assert_eq!(s.state.rows[1][0], "XRow 1", "Command+Left in the cell");
}

/// Control+K and Control+Y still edit a cell that is being written into.
#[cfg(target_os = "macos")]
#[test]
fn control_k_and_y_edit_a_cell_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = sheet(5, true);
    s.click(first(1));
    s.key(Key::Enter);
    s.idle(3);
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('k'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.key(Key::Enter);
    assert_eq!(s.state.rows[1][0], "Row 1", "Control+Y puts the cell text back");
}

/// Control+H is the Cocoa backspace, and still deletes a letter of a cell being written into.
#[cfg(target_os = "macos")]
#[test]
fn control_h_deletes_a_letter_of_a_cell_on_macos() {
    let mut s = sheet(5, true);
    s.click(first(1));
    s.key(Key::Enter);
    s.idle(3);
    s.key(Key::End);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('h'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.key(Key::Enter);
    assert_eq!(s.state.rows[1][0], "Row ", "Control+H deletes the last letter of the cell");
}

/// Control+D is the Cocoa forward delete, and still deletes a letter of a cell being written into.
#[cfg(target_os = "macos")]
#[test]
fn control_d_deletes_a_letter_of_a_cell_on_macos() {
    let mut s = sheet(5, true);
    s.click(first(1));
    s.key(Key::Enter);
    s.idle(3);
    s.key(Key::Home);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('d'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.key(Key::Enter);
    assert_eq!(s.state.rows[1][0], "ow 1", "Control+D deletes the first letter of the cell");
}

/// Command with Delete still clears a cell that is being written into, from the start.
#[cfg(target_os = "macos")]
#[test]
fn command_delete_clears_a_cell_being_written_on_macos() {
    let mut s = sheet(5, true);
    s.click(first(1));
    s.key(Key::Enter);
    s.idle(3);
    s.key(Key::Home);
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::Delete);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.key(Key::Enter);
    assert_eq!(s.state.rows[1][0], "", "Command+Delete clears the cell being written into");
}

/// Control+Y puts back a cell that Command+Delete removed.
#[cfg(target_os = "macos")]
#[test]
fn control_y_puts_back_a_cell_that_command_delete_removed_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = sheet(5, true);
    s.click(first(1));
    s.key(Key::Enter);
    s.idle(3);
    s.key(Key::Home);
    s.frame([Event::Modifiers(command), Event::Key(Key::Delete)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.key(Key::Enter);
    assert_eq!(s.state.rows[1][0], "Row 1", "Control+Y puts the cell text back");
}

/// Control+A and Control+E still go to the ends of a cell being written into.
#[cfg(target_os = "macos")]
#[test]
fn control_a_and_e_move_to_the_ends_of_a_cell_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = sheet(5, true);
    s.click(first(1));
    s.key(Key::Enter);
    s.idle(3);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('a'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("X");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('e'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("Y");
    s.key(Key::Enter);
    assert_eq!(s.state.rows[1][0], "XRow 1Y", "Control+A and Control+E go to the ends of the cell");
}

/// Control+P and Control+N still go to the ends of a cell being written into.
#[cfg(target_os = "macos")]
#[test]
fn control_p_and_n_move_to_the_ends_of_a_cell_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = sheet(5, true);
    s.click(first(1));
    s.key(Key::Enter);
    s.idle(3);
    s.key(Key::End);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('p'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("X");
    s.key(Key::End);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('n'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("Y");
    s.key(Key::Enter);
    assert_eq!(s.state.rows[1][0], "XRow 1Y", "Control+P and Control+N go to the ends of the cell");
}

/// Control+T still swaps letters of a cell being written into.
#[cfg(target_os = "macos")]
#[test]
fn control_t_swaps_letters_of_a_cell_on_macos() {
    let mut s = sheet(5, true);
    s.click(first(1));
    s.key(Key::Enter);
    s.idle(3);
    s.key(Key::End);
    s.frame([Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() })]);
    s.key(Key::Char('t'));
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.key(Key::Enter);
    assert_eq!(s.state.rows[1][0], "Row1 ", "Control+T swaps the last two letters of the cell");
}

/// Option moves by words of a cell that is being written into.
#[cfg(target_os = "macos")]
#[test]
fn option_moves_by_words_of_a_cell_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = sheet(5, true);
    s.click(first(1));
    s.key(Key::Enter);
    s.idle(3);
    s.key(Key::End);
    s.frame([Event::Modifiers(option), Event::Key(Key::Left)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("X");
    s.key(Key::Enter);
    assert_eq!(s.state.rows[1][0], "Row X1", "Option+Left moves one word of the cell");
}

/// On macOS, Option with Up goes to the start of a cell that is being written into.
#[cfg(target_os = "macos")]
#[test]
fn option_moves_to_the_ends_of_a_cell_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = sheet(5, true);
    s.click(first(1));
    s.key(Key::Enter);
    s.idle(3);
    s.key(Key::End);
    s.frame([Event::Modifiers(option), Event::Key(Key::Up)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("X");
    s.key(Key::Enter);
    assert_eq!(s.state.rows[1][0], "XRow 1", "Option+Up goes to the start of the cell");
}

#[test]
fn a_title_sorts_also_while_a_cell_is_written_into() {
    let mut s = sheet(5, true);
    let title = s.rect("Number").center();
    s.click(title);
    s.click(title);
    let down = |descending| GridEvent::Sorted(Sort::new(1, descending));
    assert_eq!(s.state.events, [down(false), down(true)]);
    assert_eq!(s.find("Number").and_then(|n| n.value.as_deref()), Some("descending"));

    s.state.events.clear();
    s.click(first(1));
    s.write("Ada");
    s.click(title);
    let edited = GridEvent::Edited(GridCell { row: 1, column: 0 }, "Ada".into());
    assert_eq!(s.state.events, [edited, down(false)]);
}

#[test]
fn columns_change_their_width_and_get_it_back() {
    let mut s = sheet(5, false);
    let edge = vec2(200.0, 16.0);
    s.drag(edge, edge + vec2(80.0, 0.0));
    assert_eq!(s.rect("Name").max.x, 280.0);
    assert_eq!(s.state.widths, [Some(280.0), None]);
    s.drag(vec2(280.0, 16.0), vec2(-300.0, 16.0));
    assert_eq!(s.rect("Name").max.x, 44.0, "it never vanishes");
    s.double_click(vec2(44.0, 16.0));
    assert_eq!(s.rect("Name").max.x, 200.0);
    assert!(s.state.events.is_empty(), "the edge does not sort");
    assert_eq!(s.state.widths, [None, None]);
}

#[test]
fn kept_widths_are_used_again() {
    let mut s = sheet(5, false);
    s.state.widths = vec![Some(150.0)];
    s.idle(2);
    assert_eq!(s.rect("Name").max.x, 150.0);
    // A damaged file, or one of a version with more columns.
    s.state.widths = vec![Some(f32::NAN), Some(-4.0), Some(90.0)];
    s.idle(2);
    assert_eq!(s.rect("Name").max.x, 200.0);
    assert_eq!(s.state.widths, [None, Some(44.0)]);
    s.rests();
}

#[test]
fn rows_are_copied_opened_and_chosen_by_screen_readers() {
    let mut s = sheet(5, false);
    s.double_click(first(2));
    assert_eq!(s.state.events, [GridEvent::Opened(2)]);
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.frame([Event::Key(Key::Char('c'))]);
    assert!(s.out.commands.contains(&Command::Copy("Row 2\t4".into())));
    s.frame([Event::Modifiers(Modifiers::default())]);
    let id = s.find("Row 4, 16").expect("a row").id;
    s.ctx.access_request(id, AccessRequest::Click);
    s.idle(3);
    assert_eq!(s.state.at.map(|c| c.row), Some(4));
    assert_eq!(s.find("Row 4, 16").and_then(|n| n.selected), Some(true));
}

#[test]
fn a_grid_survives_rows_that_vanish() {
    let mut s = sheet(50, true);
    s.click(first(8));
    s.key(Key::Enter);
    s.state.rows.truncate(3);
    s.idle(5);
    assert_eq!(s.state.at, None);
    s.state.rows.clear();
    s.key(Key::Down);
    s.key(Key::Enter);
    s.click(first(0));
    assert_eq!(s.state.at, None);
    s.rests();
}

/// Three shelves with two boxes each, and one with nothing.
#[derive(Default)]
struct Shelves {
    open: Vec<usize>,
    at: Option<GridCell>,
    sort: Option<Sort>,
    events: Vec<GridEvent>,
    by_cell: bool,
    fixed: bool,
}

fn shelves(ui: &mut Ui, s: &mut Shelves) {
    let mut rows = Vec::new();
    for shelf in 0..3 {
        rows.push((shelf, None));
        let boxes = if shelf < 2 { 2 } else { 0 };
        rows.extend((0..boxes).filter(|_| s.open.contains(&shelf)).map(|b| (shelf, Some(b))));
    }
    let columns = [Column::new("Name").width(200.0), Column::new("Size").largest_first()];
    let open = s.open.clone();
    let mut grid = DataGrid::new("Shelves", &columns).sort(s.sort).nested(|row| match rows[row] {
        (shelf, None) => Nesting::branch(0, open.contains(&shelf)),
        _ => Nesting::leaf(1),
    });
    if !s.fixed {
        grid = grid.selected(&mut s.at);
    }
    let grid = if s.by_cell { grid.by_cell() } else { grid };
    let event = grid.show(ui, rows.len(), |c| match (c.column, rows[c.row]) {
        (0, (shelf, None)) => format!("Shelf {shelf}").into(),
        (0, (shelf, Some(b))) => format!("Box {shelf}{b}").into(),
        _ => "1".into(),
    });
    match &event {
        Some(GridEvent::Turned(row)) => {
            let shelf = rows[*row].0;
            if s.open.contains(&shelf) {
                s.open.retain(|i| *i != shelf);
            } else {
                s.open.push(shelf);
            }
        }
        Some(GridEvent::Sorted(sort)) => s.sort = Some(*sort),
        _ => {}
    }
    s.events.extend(event);
}

#[test]
fn rows_open_with_the_pointer() {
    let mut s = Sim::new(Shelves::default(), shelves);
    assert!(s.find("Box 00, 1").is_none());
    // One click only selects, except on the arrow.
    s.click(first(0));
    assert_eq!((s.state.at, s.state.open.len()), (cell(0, 0), 0));
    let arrow = |row| vec2(16.0, first(row).y);
    s.click(arrow(1));
    assert_eq!((s.state.at, &*s.state.open), (cell(1, 0), &[1][..]));
    assert_eq!(s.find("Shelf 1, 1").and_then(|n| n.expanded), Some(true));
    assert_eq!(s.find("Shelf 0, 1").and_then(|n| n.expanded), Some(false));
    assert_eq!(s.find("Box 10, 1").and_then(|n| n.expanded), None);
    // A box has no arrow, and the second column of a shelf has none either.
    s.click(arrow(2));
    s.click(vec2(216.0, first(0).y));
    assert_eq!((s.state.at, &*s.state.open), (cell(0, 1), &[1][..]));
    // Two fast clicks turn it twice, and do not open the row as well.
    s.state.events.clear();
    s.double_click(arrow(1));
    assert_eq!(s.state.events, [GridEvent::Turned(1), GridEvent::Turned(1)]);
    s.double_click(first(1));
    assert_eq!(s.state.events[2..], [GridEvent::Opened(1)]);
    s.rests();
}

#[test]
fn rows_open_without_a_selection_and_for_screen_readers() {
    let mut s = Sim::new(Shelves { fixed: true, ..Shelves::default() }, shelves);
    s.click(first(0));
    assert!(s.state.events.is_empty());
    s.click(vec2(16.0, first(0).y));
    assert_eq!((s.state.at, &*s.state.open), (None, &[0][..]));
    let id = s.find("Shelf 0, 1").expect("a row").id;
    s.ctx.access_request(id, AccessRequest::Click);
    s.idle(3);
    assert!(s.state.open.is_empty());
    s.rests();
}

#[test]
fn rows_open_with_the_keys() {
    for by_cell in [false, true] {
        let mut s = Sim::new(Shelves { by_cell, ..Shelves::default() }, shelves);
        s.click(first(0));
        for (key, row, open) in [
            (Key::Left, 0, 0),
            (Key::Right, 0, 1),
            (Key::Down, 1, 1),
            (Key::Down, 2, 1),
            (Key::Left, 0, 1),
            (Key::Left, 0, 0),
            (Key::End, 2, 0),
            (Key::Right, 2, 1),
            (Key::Left, 2, 0),
        ] {
            // By cell, this key goes to the last column.
            let key = if by_cell && key == Key::End { Key::PageDown } else { key };
            s.key(key);
            assert_eq!((s.state.at, s.state.open.len()), (cell(row, 0), open), "{key:?} {by_cell}");
        }
        s.key(Key::Home);
        s.click(first(0));
        s.key(Key::Right);
        s.key(Key::Right);
        // To what lies in it, or to the next cell.
        assert_eq!(s.state.at, if by_cell { cell(0, 1) } else { cell(1, 0) });
        s.key(Key::Left);
        assert_eq!((s.state.at, s.state.open.len()), (cell(0, 0), 1));
        s.rests();
    }
}

#[test]
fn a_column_can_begin_with_the_largest() {
    let mut s = Sim::new(Shelves::default(), shelves);
    for descending in [true, false, true] {
        s.click_on("Size");
        assert_eq!(s.state.sort, Some(Sort::new(1, descending)));
    }
}

// ---- Tree ----

#[derive(Default)]
struct Files {
    selected: Option<&'static str>,
    opened: Vec<&'static str>,
}

fn files(ui: &mut Ui, s: &mut Files) {
    let opened = Tree::new("Files").show(ui, &mut s.selected, |t| {
        t.branch("src", Icon::Folder, "src", |t| {
            t.branch("apps", Icon::Folder, "apps", |t| t.leaf("music", Icon::Code, "music.rs"));
            t.leaf("main", Icon::Code, "main.rs");
        });
        t.leaf("readme", Icon::Document, "README.md");
    });
    s.opened.extend(opened);
}

#[test]
fn a_tree_opens_with_the_pointer() {
    let mut s = Sim::new(Files::default(), files);
    assert!(s.find("main.rs").is_none());
    // One click only selects, except on the arrow.
    s.click_on("src");
    assert_eq!(s.state.selected, Some("src"));
    assert!(s.find("main.rs").is_none());
    let row = s.rect("src");
    s.click(vec2(row.min.x + 16.0, row.center().y));
    s.double_click(s.rect("apps").center());
    assert!(s.find("music.rs").is_some());
    s.double_click(s.rect("music.rs").center());
    assert_eq!(s.state.opened, ["music"]);
    // What is in it is still open when it opens again.
    s.click(vec2(row.min.x + 16.0, row.center().y));
    assert!(s.find("apps").is_none());
    s.click(vec2(row.min.x + 16.0, row.center().y));
    assert!(s.find("music.rs").is_some());
    s.rests();
}

#[test]
fn a_tree_opens_with_the_keys() {
    let mut s = Sim::new(Files::default(), files);
    s.click_on("src");
    for (key, at) in [
        (Key::Right, "src"),
        (Key::Right, "apps"),
        (Key::Right, "apps"),
        (Key::Down, "music"),
        (Key::Left, "apps"),
        (Key::Left, "apps"),
        (Key::Left, "src"),
        (Key::End, "readme"),
        (Key::Up, "main"),
    ] {
        s.key(key);
        assert_eq!(s.state.selected, Some(at), "{key:?}");
    }
    assert!(s.find("music.rs").is_none(), "it was closed");
    s.key(Key::Enter);
    assert_eq!(s.state.opened, ["main"]);
}

/// Command with Up or Down goes to the first or last row of a tree.
#[test]
fn command_arrows_go_to_the_ends_of_a_tree() {
    let mut s = Sim::new(Files::default(), files);
    s.click_on("src");
    s.key(Key::Right);
    s.key(Key::Down);
    assert_eq!(s.state.selected, Some("apps"));
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::Down);
    assert_eq!(s.state.selected, Some("readme"), "Command+Down");
    s.key(Key::Up);
    assert_eq!(s.state.selected, Some("src"), "Command+Up");
    s.frame([Event::Modifiers(Modifiers::default())]);
}

// ---- Choices ----

struct Form {
    city: usize,
    text: String,
    cities: Vec<String>,
}

fn form(ui: &mut Ui, s: &mut Form) {
    ComboBox::new("City", &mut s.city, &s.cities).show(ui);
    ui.add(Autocomplete::new("Town", &mut s.text, &s.cities));
}

fn cities() -> Sim<Form> {
    let mut cities: Vec<String> = (0..500).map(|i| format!("Town {i}")).collect();
    cities.extend(["Bangkok".into(), "เชียงใหม่".into()]);
    Sim::new(Form { city: 0, text: String::new(), cities }, form)
}

#[test]
fn an_option_is_found_by_typing() {
    let mut s = cities();
    s.click_on("City");
    s.write("เชียง");
    s.key(Key::Enter);
    assert_eq!(s.state.city, 501);
    assert!(s.find("Bangkok").is_none(), "it closed");

    // It opens at what is chosen, and Escape changes nothing.
    s.click_on("City");
    assert!(s.find("Bangkok").is_some());
    s.key(Key::Up);
    s.key(Key::Escape);
    assert_eq!(s.state.city, 501);
    s.click_on("City");
    s.click_on("Bangkok");
    assert_eq!(s.state.city, 500);

    s.click_on("City");
    s.write("nowhere");
    s.key(Key::Enter);
    assert_eq!(s.state.city, 500);
    s.key(Key::Escape);
}

#[test]
fn a_field_suggests_how_to_go_on() {
    let mut s = cities();
    s.click_on("Town");
    assert!(s.find("Bangkok").is_none(), "nothing to go on from");
    s.write("bang");
    s.click_on("Bangkok");
    assert_eq!(s.state.text, "Bangkok");
    assert!(s.find("Bangkok").is_none_or(|n| n.layer.0 != alovira_core::Order::Popup));

    // The field still has the focus, and takes any other text.
    s.write(" old");
    assert_eq!(s.state.text, "Bangkok old");
    for _ in 0..20 {
        s.frame([Event::Key(Key::Backspace)]);
    }
    s.write("town 49");
    s.key(Key::Down);
    s.key(Key::Enter);
    assert_eq!(s.state.text, "Town 490");
}

/// On macOS, Command with Up or Down still goes to the ends of the text while a list is open.
#[cfg(target_os = "macos")]
#[test]
fn command_moves_to_the_ends_of_a_search_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let mut s = cities();
    s.click_on("Town");
    s.write("bang");
    s.frame([Event::Modifiers(command), Event::Key(Key::Up)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("x");
    assert_eq!(s.state.text, "xbang", "Command+Up in the field that suggests");
    s.frame([Event::Modifiers(command), Event::Key(Key::Right)]);
    s.frame([Event::Modifiers(command), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.text, "", "Command+Backspace clears the suggestion");

    s.click_on("City");
    s.write("Bangkok");
    s.frame([Event::Modifiers(command), Event::Key(Key::Up)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("x");
    s.key(Key::Enter);
    assert_eq!(s.state.city, 0, "Command+Up kept the query, and x made it match nothing");
}

/// Command with Left or Right still goes to the ends of a combo box query.
#[cfg(target_os = "macos")]
#[test]
fn command_moves_to_the_ends_of_a_combo_query_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let mut s = cities();
    s.click_on("City");
    s.write("Bangkok");
    s.key(Key::Enter);
    assert_eq!(s.state.city, 500);
    s.click_on("City");
    s.write("Bangkok");
    s.frame([Event::Modifiers(command), Event::Key(Key::Left)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("x");
    s.key(Key::Enter);
    assert_eq!(s.state.city, 500, "Command+Left put x at the start, so nothing matched");
    s.click_on("City");
    s.write("Bangkok");
    s.frame([Event::Modifiers(command), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.write("Town 1");
    s.key(Key::Enter);
    assert_eq!(s.state.city, 1, "Command+Backspace cleared the query, and Town 1 was chosen");
}

/// Control+K and Control+Y still edit a combo box query and a suggestion.
#[cfg(target_os = "macos")]
#[test]
fn control_k_and_y_edit_a_combo_and_a_suggestion_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = cities();
    s.click_on("City");
    s.write("Bangkok");
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('k'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.key(Key::Enter);
    assert_eq!(s.state.city, 500, "Control+Y puts the combo query back");

    s.click_on("Town");
    s.write("bang");
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('k'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.text, "", "Control+K deletes the suggestion");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.text, "bang", "Control+Y puts the suggestion back");
}

/// Control+H is the Cocoa backspace, and still deletes a letter of a combo box query and a suggestion.
#[cfg(target_os = "macos")]
#[test]
fn control_h_edits_a_combo_and_a_suggestion_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = cities();
    s.click_on("City");
    s.write("Bangkok");
    s.key(Key::End);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('h'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(
        query.as_deref(),
        Some("Bangko"),
        "Control+H deletes the last letter of the combo query"
    );
    s.key(Key::Escape);

    s.click_on("Town");
    s.write("bang");
    s.key(Key::End);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('h'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.text, "ban", "Control+H deletes the last letter of the suggestion");
}

/// Control+D is the Cocoa forward delete, and still deletes a letter of a combo box query and a suggestion.
#[cfg(target_os = "macos")]
#[test]
fn control_d_edits_a_combo_and_a_suggestion_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = cities();
    s.click_on("City");
    s.write("Bangkok");
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('d'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(
        query.as_deref(),
        Some("angkok"),
        "Control+D deletes the first letter of the combo query"
    );
    s.key(Key::Escape);

    s.click_on("Town");
    s.write("bang");
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('d'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.text, "ang", "Control+D deletes the first letter of the suggestion");
}

/// Command with Delete still clears a combo box query and a suggestion from the start.
#[cfg(target_os = "macos")]
#[test]
fn command_delete_clears_a_combo_and_a_suggestion_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let mut s = cities();
    s.click_on("City");
    s.write("Bangkok");
    s.key(Key::Home);
    s.frame([Event::Modifiers(command), Event::Key(Key::Delete)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.write("Town 1");
    s.key(Key::Enter);
    assert_eq!(s.state.city, 1, "Command+Delete cleared the query, and Town 1 was chosen");

    s.click_on("Town");
    s.write("bang");
    s.key(Key::Home);
    s.frame([Event::Modifiers(command), Event::Key(Key::Delete)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.text, "", "Command+Delete clears the suggestion");
}

/// Control+Y puts back a combo box query and a suggestion that Command+Delete removed.
#[cfg(target_os = "macos")]
#[test]
fn control_y_puts_back_a_combo_and_a_suggestion_that_command_delete_removed_on_macos() {
    let command = Modifiers { command: true, ..Modifiers::default() };
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = cities();
    s.click_on("City");
    s.write("Bangkok");
    s.key(Key::Home);
    s.frame([Event::Modifiers(command), Event::Key(Key::Delete)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.key(Key::Enter);
    assert_eq!(s.state.city, 500, "Control+Y puts the combo query back");

    s.click_on("Town");
    s.write("bang");
    s.key(Key::Home);
    s.frame([Event::Modifiers(command), Event::Key(Key::Delete)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('y'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.text, "bang", "Control+Y puts the suggestion back");
}

/// Control+P and Control+N go to the ends of a combo box query, and leave the list where it is.
#[cfg(target_os = "macos")]
#[test]
fn control_p_and_n_move_to_the_ends_of_a_combo_query_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = cities();
    s.click_on("City");
    s.write("angkok");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('p'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("B");
    s.key(Key::Enter);
    assert_eq!(s.state.city, 500, "Control+P went to the start, and B made Bangkok");
    s.click_on("City");
    s.write("Bangk");
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('n'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("ok");
    s.key(Key::Enter);
    assert_eq!(s.state.city, 500, "Control+N went to the end, and ok made Bangkok");
}

/// Control+A and Control+E still go to the ends of a suggestion.
#[cfg(target_os = "macos")]
#[test]
fn control_a_and_e_move_to_the_ends_of_a_suggestion_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = cities();
    s.click_on("Town");
    s.write("bang");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('a'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("x");
    assert_eq!(s.state.text, "xbang", "Control+A goes to the start of the suggestion");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('e'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("y");
    assert_eq!(s.state.text, "xbangy", "Control+E goes to the end of the suggestion");
}

/// Control+A and Control+E still go to the ends of a combo box query.
#[cfg(target_os = "macos")]
#[test]
fn control_a_and_e_move_to_the_ends_of_a_combo_query_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = cities();
    s.click_on("City");
    s.write("Bangkok");
    s.key(Key::Enter);
    assert_eq!(s.state.city, 500);
    s.click_on("City");
    s.write("Bangkok");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('a'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("x");
    s.key(Key::Enter);
    assert_eq!(s.state.city, 500, "Control+A put x at the start, so nothing matched");
    s.click_on("City");
    s.write("Bangk");
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('e'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("ok");
    s.key(Key::Enter);
    assert_eq!(s.state.city, 500, "Control+E went to the end, and ok made Bangkok");
}

/// Control+P and Control+N go to the ends of a suggestion, and leave the list where it is.
#[cfg(target_os = "macos")]
#[test]
fn control_p_and_n_move_to_the_ends_of_a_suggestion_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = cities();
    s.click_on("Town");
    s.write("bang");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('p'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("x");
    assert_eq!(s.state.text, "xbang", "Control+P goes to the start of the suggestion");
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('n'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("y");
    assert_eq!(s.state.text, "xbangy", "Control+N goes to the end of the suggestion");
}

/// Control+T still swaps letters of a combo box query and a suggestion.
#[cfg(target_os = "macos")]
#[test]
fn control_t_swaps_letters_of_a_combo_and_a_suggestion_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = cities();
    s.click_on("City");
    s.write("Bangkok");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('t'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(
        query.as_deref(),
        Some("Bangkko"),
        "Control+T swaps the last two letters of the combo query"
    );
    s.key(Key::Escape);

    s.click_on("Town");
    s.write("bang");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('t'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.text, "bagn", "Control+T swaps the last two letters of the suggestion");
}

/// Control+O and Control+V leave a combo box query and a suggestion of one line.
#[cfg(target_os = "macos")]
#[test]
fn control_o_and_v_leave_a_combo_and_a_suggestion_on_macos() {
    let control = Modifiers { ctrl: true, ..Modifiers::default() };
    let mut s = cities();
    s.click_on("City");
    s.write("Bangkok");
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('o'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("x");
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(query.as_deref(), Some("xBangkok"), "Control+O left the combo query as it was");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('v'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(query.as_deref(), Some("xBangkok"), "Control+V left the combo query as it was");
    s.key(Key::Escape);

    s.click_on("Town");
    s.write("bang");
    s.key(Key::Home);
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('o'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("x");
    assert_eq!(s.state.text, "xbang", "Control+O left the suggestion as it was");
    s.frame([Event::Modifiers(control), Event::Key(Key::Char('v'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(2);
    assert_eq!(s.state.text, "xbang", "Control+V left the suggestion as it was");
}

/// Option moves by words of a combo box query and of a suggestion.
#[cfg(target_os = "macos")]
#[test]
fn option_moves_by_words_of_a_combo_and_a_suggestion_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = cities();
    s.click_on("City");
    s.write("New York");
    s.key(Key::End);
    s.frame([Event::Modifiers(option), Event::Key(Key::Left)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("X");
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(
        query.as_deref(),
        Some("New XYork"),
        "Option+Left moves one word of the combo query"
    );
    s.key(Key::Escape);

    s.click_on("Town");
    s.write("New York");
    s.key(Key::End);
    s.frame([Event::Modifiers(option), Event::Key(Key::Left)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("X");
    assert_eq!(s.state.text, "New XYork", "Option+Left moves one word of the suggestion");
}

/// On macOS, Option with Up goes to the start of a combo box query and of a suggestion.
#[cfg(target_os = "macos")]
#[test]
fn option_moves_to_the_ends_of_a_combo_and_a_suggestion_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = cities();
    s.click_on("City");
    s.write("Bangkok");
    s.key(Key::End);
    s.frame([Event::Modifiers(option), Event::Key(Key::Up)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("x");
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(
        query.as_deref(),
        Some("xBangkok"),
        "Option+Up goes to the start of the combo query"
    );
    s.key(Key::Escape);

    s.click_on("Town");
    s.write("bang");
    s.key(Key::End);
    s.frame([Event::Modifiers(option), Event::Key(Key::Up)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("x");
    assert_eq!(s.state.text, "xbang", "Option+Up goes to the start of the suggestion");
    s.key(Key::Home);
    s.frame([Event::Modifiers(option), Event::Key(Key::Down)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("y");
    assert_eq!(s.state.text, "xbangy", "Option+Down goes to the end of the suggestion");
}

/// On macOS, Option with Left or Right still moves by words when a query is selected.
#[cfg(target_os = "macos")]
#[test]
fn option_moves_by_words_of_a_selected_query_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let command = Modifiers { command: true, ..Modifiers::default() };
    let mut s = cities();
    s.click_on("City");
    s.write("New York");
    s.frame([Event::Modifiers(command), Event::Key(Key::Char('a'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.frame([Event::Modifiers(option), Event::Key(Key::Left)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("X");
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(
        query.as_deref(),
        Some("New XYork"),
        "Option+Left leaves a selected combo query for the last word"
    );
    s.key(Key::Escape);

    s.click_on("Town");
    s.write("New York");
    s.frame([Event::Modifiers(command), Event::Key(Key::Char('a'))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.frame([Event::Modifiers(option), Event::Key(Key::Right)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.write("X");
    assert_eq!(s.state.text, "New YorkX", "Option+Right leaves a selected suggestion at the end");
}

/// Option+Delete removes the next word of a cell, a combo box query and a suggestion.
#[cfg(target_os = "macos")]
#[test]
fn option_delete_removes_the_next_word_of_queries_and_cells_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = sheet(5, true);
    s.click(first(1));
    s.key(Key::Enter);
    s.idle(3);
    s.key(Key::Home);
    s.frame([Event::Modifiers(option), Event::Key(Key::Delete)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.key(Key::Enter);
    assert_eq!(s.state.rows[1][0], " 1", "Option+Delete removes the first word of the cell");

    let mut s = cities();
    s.click_on("City");
    s.write("New York");
    s.key(Key::Home);
    s.frame([Event::Modifiers(option), Event::Key(Key::Delete)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(
        query.as_deref(),
        Some(" York"),
        "Option+Delete removes the first word of the combo query"
    );
    s.key(Key::Escape);

    s.click_on("Town");
    s.write("New York");
    s.key(Key::Home);
    s.frame([Event::Modifiers(option), Event::Key(Key::Delete)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.text, " York", "Option+Delete removes the first word of the suggestion");
}

/// Option+Backspace removes the last word of a cell, a combo box query and a suggestion.
#[cfg(target_os = "macos")]
#[test]
fn option_backspace_removes_the_last_word_of_queries_and_cells_on_macos() {
    let option = Modifiers { alt: true, ..Modifiers::default() };
    let mut s = sheet(5, true);
    s.click(first(1));
    s.key(Key::Enter);
    s.idle(3);
    s.key(Key::End);
    s.frame([Event::Modifiers(option), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.key(Key::Enter);
    assert_eq!(s.state.rows[1][0], "Row ", "Option+Backspace removes the last word of the cell");

    let mut s = cities();
    s.click_on("City");
    s.write("New York");
    s.key(Key::End);
    s.frame([Event::Modifiers(option), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    let query = s.find("Search").and_then(|n| n.value.clone());
    assert_eq!(
        query.as_deref(),
        Some("New "),
        "Option+Backspace removes the last word of the combo query"
    );
    s.key(Key::Escape);

    s.click_on("Town");
    s.write("New York");
    s.key(Key::End);
    s.frame([Event::Modifiers(option), Event::Key(Key::Backspace)]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    assert_eq!(s.state.text, "New ", "Option+Backspace removes the last word of the suggestion");
}

// ---- Ranges ----

struct Ranges {
    days: (Date, Date),
    price: (u32, u32),
}

fn ranges(ui: &mut Ui, s: &mut Ranges) {
    DateRangePicker::new("Stay", &mut s.days).show(ui);
    ui.add(RangeSlider::new("Price", &mut s.price, 0..=100).step(5).width(330.0));
}

fn march(d: u8) -> Date {
    Date::new(2027, 3, d).expect("a day")
}

fn both() -> Sim<Ranges> {
    Sim::new(Ranges { days: (march(8), march(12)), price: (20, 60) }, ranges)
}

#[test]
fn two_clicks_pick_a_range_in_any_order() {
    let mut s = both();
    s.click_on("Stay");
    let day = |s: &Sim<Ranges>, d: u8| {
        let nodes = s.out.access.as_ref().expect("it is on");
        let name = format!("{d} March 2027");
        nodes.iter().find(|n| n.name.contains(&name)).expect("a day").rect.center()
    };
    let (late, early) = (day(&s, 24), day(&s, 17));
    s.click(late);
    assert_eq!(s.state.days, (march(8), march(12)), "one day is no range");
    s.click(early);
    assert_eq!(s.state.days, (march(17), march(24)));

    s.click_on("Stay");
    for key in [Key::Right, Key::Enter, Key::Down, Key::Enter] {
        s.key(key);
    }
    assert_eq!(s.state.days, (march(18), march(25)));
    // Half a range is forgotten.
    s.click_on("Stay");
    s.key(Key::Enter);
    s.key(Key::Escape);
    assert_eq!(s.state.days, (march(18), march(25)));
    s.rests();
}

#[test]
fn the_ends_of_a_range_never_pass_each_other() {
    let mut s = both();
    let y = s.rect("Price from").center();
    s.drag(y, vec2(700.0, y.y));
    assert_eq!(s.state.price, (60, 60));
    // Both lie on each other now. Each side pulls its own.
    s.drag(s.rect("Price to").center() + vec2(4.0, 0.0), vec2(700.0, y.y));
    assert_eq!(s.state.price, (60, 100));
    s.drag(s.rect("Price from").center(), vec2(-50.0, y.y));
    assert_eq!(s.state.price, (0, 100));

    let id = s.find("Price to").expect("a thumb").id;
    s.ctx.access_request(id, AccessRequest::Decrement);
    s.idle(3);
    assert_eq!(s.state.price, (0, 95));
    s.rests();
}

// ---- Dock ----

struct Desk {
    dock: Dock<char>,
    text: String,
    closed: Vec<char>,
}

fn desk(ui: &mut Ui, s: &mut Desk) {
    ui.at(Id::new("desk"), rect(0.0, 0.0, 800.0, 600.0), |ui| {
        let title = |t: &char| format!("Tab {t}").into();
        let closed = DockArea::new("desk").closable().show(ui, &mut s.dock, title, |ui, t| {
            if *t == 'b' {
                ui.add(TextField::new("Text", &mut s.text));
            } else {
                ui.label(format!("Inside {t}"));
            }
        });
        s.closed.extend(closed);
    });
}

fn docked() -> Sim<Desk> {
    let dock = Dock::beside(0.5, Dock::tabs(['a', 'b']), Dock::tabs(['c']));
    Sim::new(Desk { dock, text: String::new(), closed: Vec::new() }, desk)
}

#[test]
fn tabs_are_shown_and_closed() {
    let mut s = docked();
    assert!(s.find("Inside a").is_some() && s.find("Inside c").is_some());
    s.click_on("Tab b");
    assert!(s.find("Inside a").is_none());
    s.click_on("Text");
    s.write("kept");
    s.click_on("Close Tab c");
    assert_eq!(s.state.closed, ['c']);
    assert_eq!(s.state.dock, Dock::Tabs { tabs: vec!['a', 'b'], active: 1 });
    assert_eq!(s.state.text, "kept");
    s.click_on("Close Tab b");
    s.click_on("Close Tab a");
    assert_eq!(s.state.dock, Dock::default());
    s.rests();
}

#[test]
fn a_tab_is_dragged_to_another_place() {
    let mut s = docked();
    let from = s.rect("Tab a").center();
    // Near the lower edge of the right pane.
    s.drag(from, vec2(600.0, 580.0));
    let right = Dock::stacked(0.5, Dock::tabs(['c']), Dock::tabs(['a']));
    assert_eq!(s.state.dock, Dock::beside(0.5, Dock::tabs(['b']), right.clone()));
    // Into the middle of the left one.
    s.drag(s.rect("Tab a").center(), vec2(200.0, 300.0));
    let left = Dock::Tabs { tabs: vec!['b', 'a'], active: 1 };
    assert_eq!(s.state.dock, Dock::beside(0.5, left, Dock::tabs(['c'])));
    s.rests();
}

#[test]
fn an_arrangement_is_written_down_and_read() {
    let last = Dock::Tabs { tabs: vec!["b".to_owned(), "two\nlines \\n".to_owned()], active: 1 };
    let dock = Dock::beside(
        0.25,
        Dock::tabs(["a".to_owned()]),
        Dock::stacked(0.5, last, Dock::tabs(["c".into()])),
    );
    let text = dock.to_text(String::clone);
    let all = |name: &str| Some(name.to_owned());
    assert_eq!(Dock::from_text(&text, all), Some(dock.clone()));
    assert_eq!(
        Dock::from_text(&text.replace('\n', "\r\n"), all),
        Some(dock),
        "from another editor"
    );

    // Tabs that are gone leave no empty panes, and the same tab stays in front.
    let some = |name: &str| (name != "a" && name != "b").then(|| name.to_owned());
    let left =
        Dock::stacked(0.5, Dock::tabs(["two\nlines \\n".to_owned()]), Dock::tabs(["c".into()]));
    assert_eq!(Dock::from_text(&text, some), Some(left));

    let deep = "beside 0.5\n".repeat(100_000);
    let damaged = [
        "",
        "tabs",
        "tabs 0 0",
        "tabs 2 0\na",
        "tabs 99999999999 0\na",
        "beside x\n",
        "beside NaN\ntabs 1 0\na\ntabs 1 0\nb",
        "beside 0.5\ntabs 1 0\na",
        &deep,
    ];
    for text in damaged {
        assert_eq!(Dock::from_text(text, all), None, "{:?}", &text[..text.len().min(30)]);
    }
    assert_eq!(Dock::from_text("tabs 1 7\na", all), Some(Dock::tabs(["a".to_owned()])));
}

#[test]
fn a_drag_that_ends_nowhere_changes_nothing() {
    let mut s = docked();
    let before = s.state.dock.clone();
    let (a, c) = (s.rect("Tab a").center(), s.rect("Tab c").center());
    s.pull(a, vec2(600.0, 580.0));
    s.frame([Event::Key(Key::Escape)]);
    s.frame([Event::PointerUp]);
    s.idle(60);
    assert_eq!(s.state.dock, before);
    // The only tab of a pane cannot leave it for itself.
    s.drag(c, vec2(790.0, 300.0));
    assert_eq!(s.state.dock, before);
    s.rests();
}

#[test]
fn the_line_between_panes_is_pulled() {
    let mut s = docked();
    let part = |s: &Sim<Desk>| match s.state.dock {
        Dock::Split { part, .. } => part * 792.0,
        _ => panic!("it was divided"),
    };
    let line = s.rect("Divider").center();
    s.drag(line, line + vec2(100.0, 0.0));
    assert!((part(&s) - 496.0).abs() < 1.0, "{}", part(&s));
    let line = s.rect("Divider").center();
    s.drag(line, vec2(-200.0, 300.0));
    assert!((part(&s) - 120.0).abs() < 1.0, "a pane keeps some space: {}", part(&s));
    let id = s.find("Divider").expect("a line").id;
    s.ctx.access_request(id, AccessRequest::Focus);
    s.idle(3);
    s.key(Key::Right);
    assert!((part(&s) - 136.0).abs() < 1.0, "{}", part(&s));
    s.rests();
}

#[test]
fn rows_far_down_lie_one_below_the_other() {
    let mut s = sheet(2_000_000, true);
    s.click(first(0));
    s.frame([Event::Modifiers(Modifiers { command: true, ..Modifiers::default() })]);
    s.key(Key::End);
    s.frame([Event::Modifiers(Modifiers::default())]);
    for _ in 0..3 {
        // The rows are an uneven number of points from the start.
        s.idle(60);
        let nodes = s.out.access.as_deref().unwrap_or_default();
        let rows = nodes.iter().filter(|n| n.name.starts_with("Row "));
        let rows: Vec<_> = rows.map(|n| (n.name.clone(), n.rect)).collect();
        assert!(rows.len() > 8);
        for pair in rows.windows(2) {
            assert_eq!(pair[1].1.min.y - pair[0].1.min.y, 34.0, "{pair:?}");
        }
        // Each click selects what is under the pointer, also close to an edge.
        for (name, r) in rows.iter().filter(|(_, r)| r.min.y > 32.0 && r.max.y < 390.0).take(4) {
            for y in [r.min.y + 0.5, r.max.y - 0.5] {
                s.click(vec2(100.0, y));
                let row = s.state.at.expect("a cell").row;
                assert!(name.starts_with(&format!("Row {row},")), "{row} instead of {name}");
            }
        }
        s.frame([Event::PointerMoved(vec2(100.0, 200.0)), Event::Scroll(vec2(0.0, 51.0))]);
    }
}
