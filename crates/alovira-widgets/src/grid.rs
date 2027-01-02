//! Tables for a lot of data, which can be sorted, selected and edited.

mod column;
mod editor;
mod filter;
mod input;
mod range;
mod rows;
mod summary;
mod titles;

use std::hash::Hash;

use alovira_core::access::{AccessNode, AccessRequest, Role};
use alovira_core::input::Key;
use alovira_core::{Id, Rect, Response, Sense, Ui, rect, vec2};

pub use self::column::Column;
use self::column::{Places, Slide};
use self::editor::Edit;
pub use self::range::GridRange;
pub(crate) use self::range::copied_range;
use self::rows::Origin;
use self::titles::draw_edge;
use crate::scroll::Scroll;
use crate::util::{Text, asked};

/// What a [`DataGrid`] is sorted by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Sort {
    /// Index of the column.
    pub column: usize,
    /// The largest comes first.
    pub descending: bool,
}

impl Sort {
    /// Sorted by a column, with the largest first if it is `descending`.
    pub const fn new(column: usize, descending: bool) -> Self {
        Self { column, descending }
    }
}

/// A cell of a [`DataGrid`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct GridCell {
    /// Index of the row.
    pub row: usize,
    /// Index of the column.
    pub column: usize,
}

/// How a row of a [`DataGrid`] lies in the ones above it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Nesting {
    /// How many rows it lies in.
    pub depth: usize,
    /// Whether it is open, for a row that can have others in it.
    pub open: Option<bool>,
}

impl Nesting {
    /// A row that lies in `depth` others, and has none in it.
    pub const fn leaf(depth: usize) -> Self {
        Self { depth, open: None }
    }

    /// A row that lies in `depth` others, and shows the ones in it while it is `open`.
    pub const fn branch(depth: usize, open: bool) -> Self {
        Self { depth, open: Some(open) }
    }
}

/// What the user did with a [`DataGrid`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum GridEvent {
    /// The rows have to be put in another order. The program does that.
    Sorted(Sort),
    /// A row was double clicked, or Enter was pressed on it.
    Opened(usize),
    /// A row with others in it has to open, or to close if it is open. The program does that, by
    /// adding the rows below it or leaving them out.
    Turned(usize),
    /// A text was written into a cell. The program stores it.
    Edited(GridCell, String),
    /// Several cells were pasted or emptied, in a grid with [`DataGrid::range`]. The program stores
    /// the texts. They are all in rows that there are, and in columns that can be edited.
    Changed(Vec<(GridCell, String)>),
    /// A filter was written, see [`DataGrid::filters`]. The program chooses the rows that fit.
    Filtered,
}

type Summary<'a> = Box<dyn Fn(usize) -> Text<'a> + 'a>;
type Written<'a> = Box<dyn Fn(GridCell) -> Text<'a> + 'a>;
type Draw<'a> = Box<dyn FnMut(&mut Ui, GridCell) -> bool + 'a>;

/// How a single cell looks in a [`Spreadsheet`](crate::Spreadsheet).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CellLook {
    /// A text, which begins at the left.
    Text,
    /// A number, which ends at the right.
    Number,
    /// The number of the row.
    Head,
}

/// A table that only asks for the rows that are visible, so it can have any number of them.
///
/// The user changes the width of columns by dragging the edge of their title, and gets the first
/// width back with a double click. With [`DataGrid::selected`] the arrow keys go through the
/// rows, or through the cells with [`DataGrid::by_cell`], and Ctrl+C copies what is selected.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{GridCell, Column, DataGrid, GridEvent, Sort};
///
/// struct Part {
///     name: String,
///     price: f64,
/// }
///
/// fn parts(ui: &mut Ui, parts: &mut [Part], sort: &mut Option<Sort>, at: &mut Option<GridCell>) {
///     let columns = [
///         Column::new("Name").fill().sortable().editable(),
///         Column::new("Price").width(90.0).at_end().sortable(),
///     ];
///     let grid = DataGrid::new("Parts", &columns).sort(*sort).selected(at).by_cell();
///     let event = grid.show(ui, parts.len(), |c| match c.column {
///         0 => parts[c.row].name.as_str().into(),
///         _ => format!("{:.2}", parts[c.row].price).into(),
///     });
///     match event {
///         Some(GridEvent::Sorted(s)) => {
///             parts.sort_by(|a, b| match s.column {
///                 0 => a.name.cmp(&b.name),
///                 _ => a.price.total_cmp(&b.price),
///             });
///             if s.descending {
///                 parts.reverse();
///             }
///             *sort = Some(s);
///         }
///         Some(GridEvent::Edited(c, text)) => parts[c.row].name = text,
///         _ => {}
///     }
/// }
/// ```
#[must_use = "a grid only appears with `show`"]
pub struct DataGrid<'a> {
    name: Text<'a>,
    columns: &'a [Column<'a>],
    sort: Option<Sort>,
    selected: Option<&'a mut Option<GridCell>>,
    widths: Option<&'a mut Vec<Option<f32>>>,
    by_cell: bool,
    row_height: f32,
    height: Option<f32>,
    empty: Option<Text<'a>>,
    draw: Option<Draw<'a>>,
    nested: Option<Box<dyn Fn(usize) -> Nesting + 'a>>,
    keys: Option<Box<dyn Fn(usize) -> Id + 'a>>,
    frozen: usize,
    range: Option<&'a mut Option<GridRange>>,
    filters: Option<&'a mut Vec<String>>,
    summary: Option<Summary<'a>>,
    written: Option<Written<'a>>,
    looks: Option<Box<dyn Fn(GridCell) -> CellLook + 'a>>,
}

#[derive(Clone, Default)]
struct State {
    /// Widths that the user chose.
    widths: Vec<Option<f32>>,
    /// Width of the column when its edge was grabbed.
    grabbed: f32,
    /// The press that goes on is the second of a double click.
    double: bool,
    edit: Option<Edit>,
    /// What a click did that also ended the writing into a cell.
    late: Option<GridEvent>,
    /// A filter was written, and the program only heard of something else in that frame.
    filtered: bool,
    /// Keys that wait for the next frame, because the rows change through the one before them.
    keys: Vec<Key>,
    /// The other end of several cells that are selected.
    to: Option<GridCell>,
    /// The cell where the pointer began to pull over others.
    start: Option<GridCell>,
    pulls: bool,
    /// The cell to select after something was pasted.
    moved: Option<GridCell>,
}

/// What the visible rows have in common.
struct Shown<'s> {
    /// The area below the titles.
    body: &'s Response,
    origin: Origin,
    /// The cell that is selected.
    at: Option<GridCell>,
    /// All cells that are, if they are more than one.
    range: Option<GridRange>,
}

/// What the keys and the pointer work on.
struct Table<'f, 't> {
    rows: usize,
    places: Places,
    slide: Slide,
    text: &'f dyn Fn(GridCell) -> Text<'t>,
}

impl Table<'_, '_> {
    /// The column at a distance from the left of the view, which is scrolled by `shown`.
    fn column_at(&self, x: f32, shown: f32) -> usize {
        let stays = x < self.slide.end && shown > 0.0;
        self.places.at(if stays { x } else { x + shown })
    }
}

impl<'a> DataGrid<'a> {
    const HEAD: f32 = 32.0;
    const PAD: f32 = 10.0;
    /// Width of the arrow that opens a row, and how much further in the rows in it begin.
    const ARROW: f32 = 18.0;

    /// A table with columns. The name is for screen readers.
    pub fn new(name: impl Into<Text<'a>>, columns: &'a [Column<'a>]) -> Self {
        Self {
            name: name.into(),
            columns,
            sort: None,
            selected: None,
            widths: None,
            by_cell: false,
            row_height: 34.0,
            height: None,
            empty: None,
            draw: None,
            nested: None,
            keys: None,
            frozen: 0,
            range: None,
            filters: None,
            summary: None,
            written: None,
            looks: None,
        }
    }

    /// Marks the column that the rows are sorted by.
    pub fn sort(mut self, sort: Option<Sort>) -> Self {
        self.sort = sort;
        self
    }

    /// Lets the user select a row.
    pub fn selected(mut self, cell: &'a mut Option<GridCell>) -> Self {
        self.selected = Some(cell);
        self
    }

    /// Keeps the widths that the user chose, so you can store them. `None` is a column as wide as
    /// the program made it.
    pub fn widths(mut self, widths: &'a mut Vec<Option<f32>>) -> Self {
        self.widths = Some(widths);
        self
    }

    /// Selects single cells, as in a spreadsheet. Writing into one starts by typing, with Enter or
    /// with a double click. Delete empties it.
    pub fn by_cell(mut self) -> Self {
        self.by_cell = true;
        self
    }

    /// Lets the user select several cells, or rows without [`DataGrid::by_cell`], by pulling over
    /// them, with a click or an arrow key while Shift is held, or all of them with Ctrl+A. It goes
    /// with [`DataGrid::selected`], and is `None` for a single cell.
    ///
    /// Ctrl+C copies them as a table that spreadsheets take, and one that was copied there can be
    /// pasted. That and the Delete key come as [`GridEvent::Changed`].
    ///
    /// ```
    /// use alovira_core::Ui;
    /// use alovira_widgets::{Column, DataGrid, GridCell, GridEvent, GridRange};
    ///
    /// #[derive(Default)]
    /// struct Sheet {
    ///     rows: Vec<[String; 3]>,
    ///     at: Option<GridCell>,
    ///     range: Option<GridRange>,
    /// }
    ///
    /// fn sheet(ui: &mut Ui, s: &mut Sheet) {
    ///     let columns = ["A", "B", "C"].map(|name| Column::new(name).editable());
    ///     let grid = DataGrid::new("Sheet", &columns).by_cell();
    ///     let grid = grid.selected(&mut s.at).range(&mut s.range);
    ///     let event = grid.show(ui, s.rows.len(), |c| s.rows[c.row][c.column].as_str().into());
    ///     let changes = match event {
    ///         Some(GridEvent::Edited(cell, text)) => vec![(cell, text)],
    ///         Some(GridEvent::Changed(changes)) => changes,
    ///         _ => vec![],
    ///     };
    ///     for (cell, text) in changes {
    ///         s.rows[cell.row][cell.column] = text;
    ///     }
    /// }
    /// ```
    pub fn range(mut self, range: &'a mut Option<GridRange>) -> Self {
        self.range = Some(range);
        self
    }

    /// Keeps the first columns in sight when the rest is scrolled sideways. In a grid that is too
    /// narrow for that they are scrolled as well.
    pub fn frozen(mut self, columns: usize) -> Self {
        self.frozen = columns;
        self
    }

    /// Shows a field below the title of every [`Column::filterable`], and keeps what is written
    /// into them, one for each column. The program shows the rows that [`DataGrid::fits`], again
    /// after each [`GridEvent::Filtered`].
    ///
    /// ```
    /// use alovira_core::Ui;
    /// use alovira_widgets::{Column, DataGrid};
    ///
    /// fn cities(ui: &mut Ui, cities: &[[&str; 2]], filters: &mut Vec<String>) {
    ///     let fits = |c: &&[&str; 2]| DataGrid::fits(filters, |column| c[column].into());
    ///     let rows: Vec<_> = cities.iter().filter(fits).collect();
    ///     let columns = ["City", "People"].map(|name| Column::new(name).filterable());
    ///     let grid = DataGrid::new("Cities", &columns).filters(filters);
    ///     grid.show(ui, rows.len(), |c| rows[c.row][c.column].into());
    /// }
    /// ```
    pub fn filters(mut self, filters: &'a mut Vec<String>) -> Self {
        self.filters = Some(filters);
        self
    }

    /// Shows a row at the bottom that stays there, such as one with sums. `text` tells what is in
    /// each column of it.
    pub fn summary(mut self, text: impl Fn(usize) -> Text<'a> + 'a) -> Self {
        self.summary = Some(Box::new(text));
        self
    }

    /// What a cell is written into with, where that is not what it shows, such as the formula of a
    /// result.
    ///
    /// ```
    /// use alovira_core::Ui;
    /// use alovira_widgets::{Column, DataGrid, GridCell, GridEvent};
    ///
    /// fn prices(ui: &mut Ui, prices: &mut [f64], at: &mut Option<GridCell>) {
    ///     let columns = [Column::new("Price").editable()];
    ///     let now = prices.to_vec();
    ///     let grid = DataGrid::new("Prices", &columns).selected(at).by_cell();
    ///     let grid = grid.written(|c| now[c.row].to_string().into());
    ///     let event = grid.show(ui, now.len(), |c| format!("{:.2} €", now[c.row]).into());
    ///     if let Some(GridEvent::Edited(c, text)) = event {
    ///         prices[c.row] = text.parse().unwrap_or(prices[c.row]);
    ///     }
    /// }
    /// ```
    pub fn written(mut self, text: impl Fn(GridCell) -> Text<'a> + 'a) -> Self {
        self.written = Some(Box::new(text));
        self
    }

    /// Lets every cell look for itself, with lines between the columns.
    pub(crate) fn looks(mut self, look: impl Fn(GridCell) -> CellLook + 'a) -> Self {
        self.looks = Some(Box::new(look));
        self
    }

    /// Height of a row in points.
    pub fn row_height(mut self, height: f32) -> Self {
        self.row_height = height.max(16.0);
        self
    }

    /// Height in points. Otherwise it takes what is left.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// What it says without rows.
    pub fn empty(mut self, text: impl Into<Text<'a>>) -> Self {
        self.empty = Some(text.into());
        self
    }

    /// Shows widgets in cells. The code runs for every visible cell and places widgets in a row. It
    /// returns false for cells that show their text.
    pub fn draw(mut self, draw: impl FnMut(&mut Ui, GridCell) -> bool + 'a) -> Self {
        self.draw = Some(Box::new(draw));
        self
    }

    /// Shows rows that lie in others. `nested` tells how each row does, and the first column shows
    /// it. The program hands in only the rows that can be seen, and opens and closes them when it
    /// gets [`GridEvent::Turned`]. With [`DataGrid::selected`], the left and right arrow keys do
    /// it too.
    ///
    /// ```
    /// use alovira_core::Ui;
    /// use alovira_widgets::{Column, DataGrid, GridEvent, Nesting};
    ///
    /// struct Shelf {
    ///     name: &'static str,
    ///     books: Vec<&'static str>,
    ///     open: bool,
    /// }
    ///
    /// fn library(ui: &mut Ui, shelves: &mut [Shelf]) {
    ///     // The number of a shelf, and that of a book in it.
    ///     let mut rows = Vec::new();
    ///     for (i, s) in shelves.iter().enumerate() {
    ///         rows.push((i, None));
    ///         rows.extend((0..s.books.len()).filter(|_| s.open).map(|b| (i, Some(b))));
    ///     }
    ///     let columns = [Column::new("Name")];
    ///     let grid = DataGrid::new("Library", &columns).nested(|row| match rows[row] {
    ///         (i, None) => Nesting::branch(0, shelves[i].open),
    ///         _ => Nesting::leaf(1),
    ///     });
    ///     let event = grid.show(ui, rows.len(), |c| match rows[c.row] {
    ///         (i, None) => shelves[i].name.into(),
    ///         (i, Some(b)) => shelves[i].books[b].into(),
    ///     });
    ///     if let Some(GridEvent::Turned(row)) = event {
    ///         let shelf = &mut shelves[rows[row].0];
    ///         shelf.open = !shelf.open;
    ///     }
    /// }
    /// ```
    pub fn nested(mut self, nested: impl Fn(usize) -> Nesting + 'a) -> Self {
        self.nested = Some(Box::new(nested));
        self
    }

    /// Tells rows apart, for a table whose rows may move or go while the user writes into a cell,
    /// such as one that is filled by another thread. The key of a row stays the same when its index
    /// changes. What is written then goes to the row where it began, and is dropped when that is
    /// gone. Without keys it goes to the row that has the index by then.
    ///
    /// ```
    /// use alovira_core::Ui;
    /// use alovira_widgets::{Column, DataGrid, GridCell, GridEvent};
    ///
    /// struct Order { number: u64, note: String }
    ///
    /// fn orders(ui: &mut Ui, orders: &mut [Order], at: &mut Option<GridCell>) {
    ///     let columns = [Column::new("Note").editable()];
    ///     let grid = DataGrid::new("Orders", &columns).selected(at).by_cell();
    ///     let grid = grid.keys(|row| orders[row].number);
    ///     let event = grid.show(ui, orders.len(), |c| orders[c.row].note.as_str().into());
    ///     if let Some(GridEvent::Edited(c, text)) = event {
    ///         orders[c.row].note = text;
    ///     }
    /// }
    /// ```
    pub fn keys<K: Hash>(mut self, key: impl Fn(usize) -> K + 'a) -> Self {
        self.keys = Some(Box::new(move |row| Id::new(key(row))));
        self
    }

    /// Shows a number of rows. `text` tells what is in a cell, which is also what screen readers
    /// say and what is copied.
    pub fn show<'t>(
        mut self,
        ui: &mut Ui,
        rows: usize,
        text: impl Fn(GridCell) -> Text<'t>,
    ) -> Option<GridEvent> {
        let id = ui.name(("grid", &*self.name));
        self.row_height = ui.ctx.theme.dense(self.row_height);
        let height = self.height.unwrap_or(ui.available_height());
        let height = height.max(Self::HEAD + self.row_height);
        let area = ui.allocate(vec2(ui.available_width(), height));
        ui.at(id, area, |ui| {
            ui.spacing = 0.0;
            self.show_in(ui, id, area, rows, &text)
        })
        .inner
    }

    /// Selects the row that a screen reader clicks, and opens or closes what lies in it.
    fn answer(
        &self,
        ui: &mut Ui,
        id: Id,
        row: usize,
        at: &mut Option<GridCell>,
    ) -> Option<GridEvent> {
        let (selects, opens) = (self.selected.is_some(), self.nesting(row).open.is_some());
        let clicks = |q: &AccessRequest| *q == AccessRequest::Click;
        if !(selects || opens) || asked(ui, id, clicks).is_none() {
            return None;
        }
        if selects {
            *at = Some(GridCell { row, column: at.map_or(0, |c| c.column) });
        }
        ui.ctx.request_repaint();
        opens.then_some(GridEvent::Turned(row))
    }

    /// Shows the rows that can be seen, and the field of a cell that is edited. What a screen
    /// reader asks for goes to the selection and the event. Returns what was written into the cell.
    fn show_rows(
        &mut self,
        ui: &mut Ui,
        id: Id,
        s: &mut State,
        (scroll, body): (&Scroll, &Response),
        table: &Table,
        (at_cell, event): (&mut Option<GridCell>, &mut Option<GridEvent>),
    ) -> Option<GridEvent> {
        scroll.clone().show_rows(ui, self.row_height, table.rows, |ui, visible| {
            let at = vec2(ui.area().min.x, ui.cursor().y);
            let origin = Origin { row: visible.start, at, left: body.rect.min.x.max(at.x) };
            let range = self.chosen(s, *at_cell);
            ui.reserve(vec2(table.places.width(), 0.0));
            for row in visible {
                let row_id = id.with(("row", row));
                *event = self.answer(ui, row_id, row, at_cell).or(event.take());
                self.show_row(ui, row_id, row, &Shown { body, origin, at: *at_cell, range }, table);
            }
            self.show_editor(ui, id, s, origin, table)
        })
    }

    /// Follows a cell that was selected `before` and whose row went elsewhere since it was edited.
    /// It may be gone, and there is nothing to follow in most frames.
    fn selected_now(
        &self,
        ui: &mut Ui,
        id: Id,
        s: &mut State,
        rows: usize,
        before: Option<GridCell>,
    ) -> Option<Option<GridCell>> {
        let (from, to) = self.follow_row(s, rows)?;
        if to.is_none() {
            ui.ctx.set_focus(Some(id));
        }
        (from == before).then_some(to)
    }

    /// Stores the selected cell and the widths of the columns where the program wants them.
    fn keep(&mut self, s: &State, at: Option<GridCell>) {
        if let Some(selected) = self.selected.as_deref_mut() {
            *selected = at;
        }
        if let Some(range) = self.range.as_deref_mut() {
            *range = at.zip(s.to).map(|(from, to)| GridRange::new(from, to));
        }
        if let Some(kept) = self.widths.as_deref_mut() {
            kept.clone_from(&s.widths);
        }
    }

    fn show_in<'t>(
        &mut self,
        ui: &mut Ui,
        id: Id,
        area: Rect,
        rows: usize,
        text: &dyn Fn(GridCell) -> Text<'t>,
    ) -> Option<GridEvent> {
        let mut s: State = ui.ctx.take(id).unwrap_or_default();
        self.load_widths(&mut s);
        let head = rect(area.min.x, area.min.y, area.width(), Self::HEAD);
        let fields = if self.has_filters() { 36.0 } else { 0.0 };
        let fields = rect(area.min.x, head.max.y, area.width(), fields);
        let foot = if self.summary.is_some() { self.row_height } else { 0.0 };
        let foot = rect(area.min.x, area.max.y - foot, area.width(), foot);
        let body = Rect::from_min_max(vec2(area.min.x, fields.max.y), vec2(area.max.x, foot.min.y));
        let scroll = Scroll::both().id("rows").width(body.width()).height(body.height());
        ui.describe(|| {
            let node = AccessNode::new(id, Role::Table, area, &*self.name);
            node.size(rows, self.columns.len())
        });
        let since = ui.ctx.described();

        let places = Places::new(self.columns, &s.widths, area.width());
        let shown = scroll.shown(ui);
        let late = s.late.take();
        let sorted = self.use_titles(ui, id, &mut s, head, &places, shown.x);
        let places = Places::new(self.columns, &s.widths, area.width());
        let filtered = self.show_filters(ui, id, fields, &places, shown.x);
        let slide = self.slide(&places, area.width());
        let table = Table { rows, places, slide, text };

        // What lies in the cells is registered later, and gets its clicks.
        let r = ui.interact(id, body, Sense::Click);
        let before = self.selected.as_deref().copied().flatten();
        let known = before.filter(|c| c.row < rows && c.column < self.columns.len());
        let mut at = self.selected_now(ui, id, &mut s, rows, before).unwrap_or(known);
        let range = self.range.as_deref().copied().flatten().filter(|r| Some(r.from) == at);
        let kept = range.map(|r| r.to).filter(|c| c.row < rows && c.column < self.columns.len());
        s.to = kept;
        let mut event = self.select(ui, &mut s, &r, (&scroll, shown), &table, &mut at);
        // What is pulled scrolls by itself.
        if (at, s.to) != (before, kept)
            && !s.pulls
            && let Some(c) = s.to.or(at)
        {
            self.reveal(ui, &scroll, c, &table, body.size());
        }

        ui.advance_to(body.min, body.min);
        let edited = self.show_rows(ui, id, &mut s, (&scroll, &r), &table, (&mut at, &mut event));
        if rows == 0 {
            self.say_empty(ui, body);
        }
        let shown = scroll.shown(ui);
        self.draw_titles(ui, id, head, &table.places, shown.x);
        self.draw_summary(ui, id, foot, &table, shown.x);
        draw_edge(ui, area, &table, shown.x);
        ui.focus_ring(id, area.shrink(3.5), 8.5);
        ui.ctx.describe_parts(since, id);
        self.keep(&s, at);
        let event = sorted.map(GridEvent::Sorted).or(late).or(event);
        // Leaving a cell for a title or an arrow keeps its text, and what that does comes one frame later.
        let event = if edited.is_some() {
            let waits = |e: &GridEvent| matches!(e, GridEvent::Sorted(_) | GridEvent::Turned(_));
            s.late = event.filter(waits);
            edited
        } else {
            event
        };
        let filtered = filtered || s.filtered;
        s.filtered = filtered && event.is_some();
        let event = event.or(filtered.then_some(GridEvent::Filtered));
        // The rows were shown before the program does what it is told, and what is before the grid
        // was shown with the old selection.
        if event.is_some() || (at, s.to) != (known, kept) || !s.keys.is_empty() {
            ui.ctx.request_repaint();
        }
        ui.ctx.set(id, s);
        event
    }
}
