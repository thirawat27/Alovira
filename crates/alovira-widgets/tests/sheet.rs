//! Large tables with several selected cells, columns that stay, filters and sums.

mod common;
mod person;

use alovira_core::access::AccessRequest;
use alovira_core::context::Command;
use alovira_core::input::{Event, Key, Modifiers};
use alovira_core::{Id, Rect, Ui, Vec2, rect, vec2};
use alovira_widgets::{Column, DataGrid, GridCell, GridEvent, GridRange};
use common::Sim;

struct Sheet {
    rows: Vec<Vec<String>>,
    at: Option<GridCell>,
    range: Option<GridRange>,
    filters: Vec<String>,
    by_cell: bool,
    frozen: usize,
    filtered: u32,
}

const PLACE: Rect = rect(20.0, 20.0, 500.0, 300.0);

const fn cell(row: usize, column: usize) -> GridCell {
    GridCell { row, column }
}

/// A table whose cells say where they are. The column C cannot be edited.
fn sheet(rows: usize, columns: usize) -> Sim<Sheet> {
    let row = |r| (0..columns).map(|c| format!("{r}:{c}")).collect();
    let state = Sheet {
        rows: (0..rows).map(row).collect(),
        at: None,
        range: None,
        filters: vec![],
        by_cell: true,
        frozen: 0,
        filtered: 0,
    };
    Sim::new(state, |ui, s| {
        ui.at(Id::new("page"), PLACE, |ui| show(ui, s));
    })
}

fn show(ui: &mut Ui, s: &mut Sheet) {
    let names = ["A", "B", "C", "D", "E", "F", "G", "H"];
    let count = s.rows.first().map_or(3, Vec::len);
    let columns: Vec<_> = names[..count]
        .iter()
        .map(|n| {
            let c = Column::new(*n).width(100.0).filterable();
            if *n == "C" { c } else { c.editable() }
        })
        .collect();
    let fits = |r: &&Vec<String>| DataGrid::fits(&s.filters, |c| r[c].as_str().into());
    let shown: Vec<_> = s.rows.iter().filter(fits).cloned().collect();
    let grid = DataGrid::new("Sheet", &columns).selected(&mut s.at).range(&mut s.range);
    let grid = grid.frozen(s.frozen).filters(&mut s.filters);
    let sums = shown.len();
    let grid = grid.summary(move |c| format!("sum {c} of {sums}").into());
    let grid = if s.by_cell { grid.by_cell() } else { grid };
    let changes = match grid.show(ui, shown.len(), |c| shown[c.row][c.column].as_str().into()) {
        Some(GridEvent::Edited(c, text)) => vec![(c, text)],
        Some(GridEvent::Changed(changes)) => changes,
        Some(GridEvent::Filtered) => {
            s.filtered += 1;
            vec![]
        }
        _ => vec![],
    };
    for (c, text) in changes {
        s.rows[c.row][c.column] = text;
    }
}

impl Sim<Sheet> {
    /// The middle of a cell of a table that is not scrolled.
    fn place(&self, c: GridCell) -> Vec2 {
        PLACE.min + vec2(100.0 * c.column as f32 + 50.0, 32.0 + 36.0 + 34.0 * c.row as f32 + 17.0)
    }

    fn holds(&mut self, shift: bool, command: bool) {
        self.frame([Event::Modifiers(Modifiers {
            shift,
            command,
            ctrl: command,
            ..Modifiers::default()
        })]);
    }

    fn select(&mut self, from: GridCell, to: GridCell) {
        self.drag(self.place(from), self.place(to));
        assert_eq!((self.state.at, self.state.range), (Some(from), Some(GridRange::new(from, to))));
    }

    fn copies(&mut self) -> Option<String> {
        self.holds(false, true);
        self.frame([Event::Key(Key::Char('c'))]);
        let copied = self.out.commands.iter().find_map(|c| match c {
            Command::Copy(text) => Some(text.clone()),
            _ => None,
        });
        self.holds(false, false);
        copied
    }
}

#[test]
fn cells_are_selected_by_pulling() {
    let mut s = sheet(20, 5);
    s.select(cell(1, 1), cell(3, 2));
    assert_eq!(s.copies().as_deref(), Some("1:1\t1:2\n2:1\t2:2\n3:1\t3:2"));
    // Backwards, and with Shift.
    s.select(cell(3, 2), cell(1, 0));
    s.holds(true, false);
    s.click(s.place(cell(4, 3)));
    s.holds(false, false);
    assert_eq!(s.state.range, Some(GridRange::new(cell(3, 2), cell(4, 3))));
    // A click selects one again.
    s.click(s.place(cell(2, 1)));
    assert_eq!((s.state.at, s.state.range), (Some(cell(2, 1)), None));
    assert_eq!(s.copies().as_deref(), Some("2:1"));
    s.rests();
}

#[test]
fn cells_are_selected_with_keys() {
    let mut s = sheet(20, 5);
    s.click(s.place(cell(1, 1)));
    s.holds(true, false);
    s.key(Key::Down);
    s.key(Key::Right);
    s.key(Key::Right);
    s.key(Key::Left);
    s.holds(false, false);
    assert_eq!(s.state.range, Some(GridRange::new(cell(1, 1), cell(2, 2))));
    s.key(Key::Down);
    assert_eq!((s.state.at, s.state.range), (Some(cell(2, 1)), None));
    s.holds(false, true);
    s.key(Key::Char('a'));
    s.holds(false, false);
    assert_eq!(s.state.range, Some(GridRange::new(cell(0, 0), cell(19, 4))));
    s.rests();
}

#[test]
fn pulling_beyond_the_edge_scrolls() {
    let mut s = sheet(200, 5);
    s.pull(s.place(cell(1, 1)), s.place(cell(1, 1)) + vec2(0.0, 400.0));
    s.idle(120);
    s.frame([Event::PointerUp]);
    let to = s.state.range.expect("cells").to;
    assert!(to.row > 20 && to.column == 1, "{to:?}");
    s.rests();
}

#[test]
fn a_table_is_pasted_over_cells() {
    let mut s = sheet(6, 4);
    s.click(s.place(cell(1, 0)));
    s.frame([Event::Paste("a\tb\tc\td\te\r\nf\tg\th\ti\tj\r\n".into())]);
    s.idle(3);
    // C is not edited, and what is beyond the edge is left out.
    assert_eq!(s.state.rows[1], ["a", "b", "1:2", "d"]);
    assert_eq!(s.state.rows[2], ["f", "g", "2:2", "i"]);
    assert_eq!(s.state.range, Some(GridRange::new(cell(1, 0), cell(2, 3))));
    // One text fills everything that is selected.
    s.select(cell(3, 1), cell(4, 0));
    s.frame([Event::Paste("x".into())]);
    s.idle(3);
    assert_eq!(
        (&s.state.rows[3][..2], &s.state.rows[4][..2]),
        (&["x", "x"].map(String::from)[..], &["x", "x"].map(String::from)[..])
    );
    // At the end, only the rows that there are.
    s.click(s.place(cell(5, 0)));
    s.frame([Event::Paste("1\n2\n3".into())]);
    s.idle(3);
    assert_eq!((s.state.rows.len(), s.state.rows[5][0].as_str()), (6, "1"));
    assert_eq!(s.state.range, None);
    s.rests();
}

#[test]
fn several_cells_are_emptied() {
    let mut s = sheet(6, 4);
    s.select(cell(0, 1), cell(1, 3));
    s.key(Key::Delete);
    assert_eq!(s.state.rows[0], ["0:0", "", "0:2", ""]);
    assert_eq!(s.state.rows[1], ["1:0", "", "1:2", ""]);
    // Typing goes into the first one.
    s.frame([Event::Text("7".into())]);
    s.idle(2);
    s.key(Key::Enter);
    assert_eq!(s.state.rows[0][1], "7");
    s.rests();
}

#[test]
fn whole_rows_are_selected_without_cells() {
    let mut s = sheet(6, 3);
    s.state.by_cell = false;
    s.select(cell(1, 1), cell(2, 1));
    assert_eq!(s.copies().as_deref(), Some("1:0\t1:1\t1:2\n2:0\t2:1\t2:2"));
    s.key(Key::Delete);
    assert_eq!(s.state.rows[1][0], "1:0", "rows are not emptied");
    s.rests();
}

#[test]
fn a_finger_scrolls_instead_of_selecting() {
    use alovira_core::input::Touch;
    let mut s = sheet(60, 4);
    let from = s.place(cell(5, 1));
    s.frame([Event::Touch(Touch::Down, from)]);
    for i in 1..=10 {
        s.frame([Event::Touch(Touch::Moved, from - vec2(0.0, 12.0 * i as f32))]);
    }
    s.frame([Event::Touch(Touch::Up, from - vec2(0.0, 120.0))]);
    s.idle(120);
    assert_eq!(s.state.range, None);
    assert!(s.find("0:0, 0:1, 0:2, 0:3").is_none(), "it scrolled");
}

#[test]
fn the_first_columns_stay() {
    let mut s = sheet(20, 8);
    s.state.frozen = 1;
    s.idle(2);
    s.click(s.place(cell(0, 0)));
    for _ in 0..7 {
        s.key(Key::Right);
    }
    assert_eq!(s.state.at, Some(cell(0, 7)));
    let (a, h) = (s.rect("A"), s.rect("H"));
    assert_eq!(a.min.x, PLACE.min.x, "it stays");
    assert!(h.max.x <= PLACE.max.x + 0.5 && h.min.x > a.max.x, "{h:?}");
    // The cells of both can be clicked where they are seen.
    s.click(s.place(cell(3, 0)));
    assert_eq!(s.state.at, Some(cell(3, 0)));
    s.click(vec2(h.center().x, s.place(cell(4, 0)).y));
    assert_eq!(s.state.at, Some(cell(4, 7)));
    // Going back shows what lies below the first column.
    for _ in 0..6 {
        s.key(Key::Left);
    }
    assert_eq!(s.state.at, Some(cell(4, 1)));
    assert!((s.rect("B").min.x - s.rect("A").max.x).abs() < 1.0);
    // Too many of them are scrolled like the others.
    s.state.frozen = 7;
    s.idle(2);
    for _ in 0..6 {
        s.key(Key::Right);
    }
    assert!(s.rect("A").min.x < PLACE.min.x);
    s.rests();
}

#[test]
fn filters_hide_rows() {
    let mut s = sheet(30, 3);
    let id = s.find("Filter, A").expect("a field").id;
    s.ctx.access_request(id, AccessRequest::Focus);
    s.idle(2);
    s.frame([Event::Text("12".into())]);
    s.idle(3);
    assert_eq!((s.state.filters.join("|"), s.state.filtered), ("12||".into(), 1));
    assert!(s.find("12:0, 12:1, 12:2").is_some() && s.find("0:0, 0:1, 0:2").is_none());
    assert!(s.find("sum 0 of 1, sum 1 of 1, sum 2 of 1").is_some(), "the sums follow");
    s.frame([Event::Text("x".into())]);
    s.idle(3);
    assert!(s.find("sum 0 of 0, sum 1 of 0, sum 2 of 0").is_some());
}

/// A screen reader may click a title while somebody writes a filter.
#[test]
fn a_filter_is_told_of_even_when_something_else_happens() {
    let state = (Vec::new(), Vec::new());
    let mut s: Sim<(Vec<String>, Vec<GridEvent>)> = Sim::new(state, |ui, (filters, events)| {
        let columns = [Column::new("A").width(100.0).sortable().filterable()];
        let grid = DataGrid::new("Sheet", &columns).filters(filters);
        events.extend(grid.show(ui, 5, |c| c.row.to_string().into()));
    });
    let [field, title] = ["Filter, A", "A"].map(|name| s.find(name).expect(name).id);
    s.ctx.access_request(field, AccessRequest::Focus);
    s.idle(2);
    s.ctx.access_request(title, AccessRequest::Click);
    s.frame([Event::Text("2".into())]);
    s.idle(3);
    assert_eq!(s.state.0, ["2"]);
    assert!(
        matches!(s.state.1[..], [GridEvent::Sorted(_), GridEvent::Filtered]),
        "{:?}",
        s.state.1
    );
}

#[test]
fn odd_ranges_do_no_harm() {
    let mut s = sheet(5, 3);
    (s.state.at, s.state.range) =
        (Some(cell(1, 1)), Some(GridRange::new(cell(1, 1), cell(90, 90))));
    s.idle(2);
    assert_eq!(s.state.range, None);
    s.select(cell(1, 1), cell(4, 2));
    s.state.rows.truncate(2);
    s.idle(2);
    assert_eq!(s.state.range, None);
    s.state.rows.clear();
    s.frame([Event::Paste("a\tb".into())]);
    s.pull(s.place(cell(0, 0)), s.place(cell(2, 2)));
    s.frame([Event::PointerUp]);
    s.key(Key::Delete);
    s.rests();
}

#[test]
fn a_cell_with_several_lines_is_pasted_as_one() {
    let mut s = sheet(4, 4);
    s.state.rows[1][1] = "one\ntwo\tthree".into();
    s.click(s.place(cell(1, 1)));
    let copied = s.copies().expect("it was copied");
    s.click(s.place(cell(2, 0)));
    s.frame([Event::Paste(copied)]);
    s.idle(3);
    assert_eq!(s.state.rows[2], ["one two\tthree", "2:1", "2:2", "2:3"], "a cell has one line");
    assert_eq!(s.state.rows[3][0], "3:0");
    // Also in a row that is copied as a whole.
    s.state.by_cell = false;
    s.state.at = Some(cell(1, 0));
    s.idle(3);
    let row = s.copies().expect("it was copied");
    assert_eq!(row, "1:0\t\"one\ntwo\tthree\"\t1:2\t1:3");
}

#[test]
fn shift_and_a_click_go_on_from_the_selected_cell() {
    let mut s = sheet(20, 5);
    s.click(s.place(cell(0, 0)));
    s.key(Key::Down);
    s.key(Key::Down);
    s.holds(true, false);
    s.frame([Event::PointerMoved(s.place(cell(4, 2)))]);
    s.frame([Event::PointerDown]);
    s.idle(5);
    s.frame([Event::PointerUp]);
    s.holds(false, false);
    assert_eq!(s.state.at, Some(cell(2, 0)));
    assert_eq!(s.state.range, Some(GridRange::new(cell(2, 0), cell(4, 2))));
}

#[test]
fn pulling_scrolls_as_fast_on_any_screen() {
    let reached = |rate: u32| {
        let mut s = sheet(2000, 5);
        s.pull(s.place(cell(1, 1)), vec2(200.0, 400.0));
        let (view, start) = (s.view, s.ctx.time());
        for i in 1..=rate {
            let (state, page) = (&mut s.state, s.page);
            let time = start + f64::from(i) / f64::from(rate);
            s.ctx.run(view, time, [], |ctx| alovira_widgets::run(ctx, |ui| page(ui, state)));
        }
        s.state.range.expect("cells").to.row
    };
    let (slow, fast) = (reached(60), reached(120));
    assert!(slow > 25 && slow.abs_diff(fast) <= 2, "{slow} and {fast}");
}
