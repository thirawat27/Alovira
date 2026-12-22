//! Tables for a lot of data, which can be sorted, selected and edited.

use std::hash::Hash;

use alovira_core::access::{AccessNode, AccessRequest, Role};
use alovira_core::input::{Event, Key};
use alovira_core::{Corners, Cursor, Icon, Id, Rect, Response, Sense, Ui, Vec2, rect, vec2};

use crate::field::TextField;
use crate::scroll::Scroll;
use crate::util::{Text, fade, semibold, turning_arrow};
use crate::widgets::ResponseExt;

/// A column of a [`DataGrid`].
#[derive(Clone, Debug)]
#[must_use = "a column does nothing by itself"]
pub struct Column<'a> {
    title: Text<'a>,
    width: f32,
    fills: bool,
    at_end: bool,
    sortable: bool,
    largest_first: bool,
    editable: bool,
}

impl<'a> Column<'a> {
    /// Narrower than this nothing can be read.
    const LEAST: f32 = 44.0;

    /// A column with a title.
    pub fn new(title: impl Into<Text<'a>>) -> Self {
        Self {
            title: title.into(),
            width: 120.0,
            fills: false,
            at_end: false,
            sortable: false,
            largest_first: false,
            editable: false,
        }
    }

    /// Width in points, until the user changes it.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(Self::LEAST);
        self
    }

    /// Takes the space that the others leave. Otherwise the last column does.
    pub fn fill(mut self) -> Self {
        self.fills = true;
        self
    }

    /// Puts the text at the end of the cells, as for numbers.
    pub fn at_end(mut self) -> Self {
        self.at_end = true;
        self
    }

    /// Lets a click on the title sort by this column.
    pub fn sortable(mut self) -> Self {
        self.sortable = true;
        self
    }

    /// Sorts the largest to the top with the first click, as is usual for numbers of which the
    /// largest matter. The second click turns it around.
    pub fn largest_first(mut self) -> Self {
        self.sortable = true;
        self.largest_first = true;
        self
    }

    /// Lets the user write into the cells, in a grid with [`DataGrid::by_cell`].
    pub fn editable(mut self) -> Self {
        self.editable = true;
        self
    }
}

/// What a [`DataGrid`] is sorted by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sort {
    /// Index of the column.
    pub column: usize,
    /// The largest comes first.
    pub descending: bool,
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
pub struct Nesting {
    /// How many rows it lies in.
    pub depth: usize,
    /// Whether it is open, for a row that can have others in it.
    pub open: Option<bool>,
}

/// What the user did with a [`DataGrid`].
#[derive(Clone, Debug, PartialEq, Eq)]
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
}

type Draw<'a> = Box<dyn FnMut(&mut Ui, GridCell) -> bool + 'a>;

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
    /// A title that was clicked while a cell was written into.
    sort: Option<Sort>,
}

/// A cell that is written into.
#[derive(Clone)]
struct Edit {
    cell: GridCell,
    /// Stays with the row when that moves.
    key: Option<Id>,
    text: String,
    /// Frames since it began.
    age: u32,
}

/// Where the columns begin and end, from the start of the content.
struct Places(Vec<f32>);

impl Places {
    fn new(columns: &[Column], widths: &[Option<f32>], room: f32) -> Self {
        let width = |(i, c): (usize, &Column)| widths.get(i).copied().flatten().unwrap_or(c.width);
        let mut widths: Vec<f32> = columns.iter().enumerate().map(width).collect();
        let left = (room - widths.iter().sum::<f32>()).max(0.0);
        let fills = columns.iter().filter(|c| c.fills).count();
        for (w, _) in widths.iter_mut().zip(columns).filter(|(_, c)| c.fills) {
            *w += left / fills as f32;
        }
        if let Some(last) = widths.last_mut().filter(|_| fills == 0) {
            *last += left;
        }
        let mut end = 0.0;
        let ends = widths.into_iter().map(|w| {
            end += w;
            end
        });
        Self(std::iter::once(0.0).chain(ends).collect())
    }

    fn width(&self) -> f32 {
        self.0.last().copied().unwrap_or(0.0)
    }

    fn span(&self, column: usize) -> (f32, f32) {
        (self.0[column], self.0[column + 1])
    }

    /// The column at a distance from the start.
    fn at(&self, x: f32) -> usize {
        self.0.iter().skip(1).take_while(|end| x >= **end).count()
    }
}

/// Where the first row that is shown begins. Far down in a long table, the way from the first of
/// all rows is no precise number.
#[derive(Clone, Copy)]
struct Origin {
    row: usize,
    at: Vec2,
}

/// What the keys and the pointer work on.
struct Table<'f, 't> {
    rows: usize,
    places: Places,
    text: &'f dyn Fn(GridCell) -> Text<'t>,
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
    ///         (i, None) => Nesting { depth: 0, open: Some(shelves[i].open) },
    ///         _ => Nesting { depth: 1, open: None },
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
        let height = self.height.unwrap_or(ui.available_height());
        let height = height.max(Self::HEAD + self.row_height);
        let area = ui.allocate(vec2(ui.available_width(), height));
        ui.at(id, area, |ui| {
            ui.spacing = 0.0;
            self.show_in(ui, id, area, rows, &text)
        })
        .inner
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
        if let Some(kept) = self.widths.as_deref() {
            // They may come from a file.
            let usual = |w: f32| w.is_finite().then(|| w.clamp(Column::LEAST, 100_000.0));
            s.widths = kept.iter().map(|w| w.and_then(usual)).collect();
        }
        s.widths.resize(self.columns.len(), None);
        let head = rect(area.min.x, area.min.y, area.width(), Self::HEAD);
        let body = Rect::from_min_max(vec2(area.min.x, head.max.y), area.max);
        let scroll = Scroll::both().id("rows").width(body.width()).height(body.height());
        ui.describe(|| AccessNode::new(id, Role::Group, area, &*self.name));

        let places = Places::new(self.columns, &s.widths, area.width());
        let shown = scroll.shown(ui);
        let waiting = s.sort.take();
        let sorted = self.use_titles(ui, id, &mut s, head, &places, shown.x);
        let places = Places::new(self.columns, &s.widths, area.width());
        let table = Table { rows, places, text };

        // What lies in the cells is registered later, and gets its clicks.
        let r = ui.interact(id, body, Sense::Click);
        let before = self.selected.as_deref().copied().flatten();
        let mut at = before.filter(|c| c.row < rows && c.column < self.columns.len());
        if let Some((from, to)) = self.follow_row(&mut s, rows) {
            if from == before {
                at = to;
            }
            if to.is_none() {
                ui.ctx.set_focus(Some(id));
            }
        }
        let mut event = None;
        let selects = self.selected.is_some();
        if selects || self.nested.is_some() {
            event = self.use_pointer(ui, &mut s, &r, (body.min, shown), &table, &mut at);
        }
        if selects {
            ui.focusable(&r);
            if s.edit.is_none() && rows > 0 {
                let page = ((body.height() / self.row_height) as usize).max(1);
                event = event.or(self.use_keys(ui, &mut s, &r, page, &table, &mut at));
            }
        }
        if at != before
            && let Some(c) = at
        {
            self.reveal(ui, &scroll, c, &table.places, body.size());
        }

        ui.advance_to(body.min, body.min);
        let edited = scroll.clone().show_rows(ui, self.row_height, rows, |ui, visible| {
            let origin = Origin { row: visible.start, at: vec2(ui.area().min.x, ui.cursor().y) };
            ui.reserve(vec2(table.places.width(), 0.0));
            for row in visible {
                let row_id = id.with(("row", row));
                let asked = |q: &AccessRequest| *q == AccessRequest::Click;
                let opens = self.nesting(row).open.is_some();
                if (selects || opens) && ui.ctx.take_access(row_id, asked).is_some() {
                    if selects {
                        at = Some(GridCell { row, column: at.map_or(0, |c| c.column) });
                    }
                    if opens {
                        event = Some(GridEvent::Turned(row));
                    }
                    ui.ctx.request_repaint();
                }
                self.show_row(ui, row_id, &r, origin, row, at, &table);
            }
            self.show_editor(ui, id, &mut s, origin, &table)
        });
        if rows == 0 {
            let empty = self.empty.as_deref().unwrap_or(ui.ctx.theme.words.nothing_here);
            let layout = ui.layout_text(empty, &ui.ctx.theme.body(), Some(body.width()));
            let ink = ui.surface.secondary();
            ui.painter().text_centered(body, &layout, ink, 1.0);
        }
        let shown = scroll.shown(ui);
        self.draw_titles(ui, id, head, &table.places, shown.x);
        ui.focus_ring(id, area.shrink(3.5), 8.5);
        if let Some(selected) = self.selected.as_deref_mut() {
            *selected = at;
        }
        if let Some(kept) = self.widths.as_deref_mut() {
            kept.clone_from(&s.widths);
        }
        let sorted = sorted.or(waiting);
        // Leaving a cell for a title keeps its text, and the rows are sorted one frame later.
        if edited.is_some() && sorted.is_some() {
            s.sort = sorted;
            ui.ctx.request_repaint();
        }
        ui.ctx.set(id, s);
        edited.or(sorted.map(GridEvent::Sorted)).or(event)
    }

    /// Finds the row that is written into after it moved. Returns the cell before and after that.
    fn follow_row(
        &self,
        s: &mut State,
        rows: usize,
    ) -> Option<(Option<GridCell>, Option<GridCell>)> {
        let edit = s.edit.as_mut()?;
        let (keys, key) = (self.keys.as_ref()?, edit.key?);
        let before = edit.cell;
        if before.row < rows && keys(before.row) == key {
            return None;
        }
        let Some(row) = (0..rows).find(|row| keys(*row) == key) else {
            s.edit = None;
            return Some((Some(before), None));
        };
        edit.cell.row = row;
        Some((Some(before), Some(edit.cell)))
    }

    fn start_edit(&self, s: &mut State, cell: GridCell, text: String) {
        let key = self.keys.as_ref().map(|key| key(cell.row));
        s.edit = Some(Edit { cell, key, text, age: 0 });
    }

    fn nesting(&self, row: usize) -> Nesting {
        self.nested.as_ref().map_or(Nesting::default(), |n| n(row))
    }

    /// How far in the content of the first column begins, behind the arrow.
    fn inset(&self, n: Nesting) -> f32 {
        if self.nested.is_some() { (n.depth + 1) as f32 * Self::ARROW } else { 0.0 }
    }

    fn title_place(head: Rect, (from, to): (f32, f32), shown: f32) -> Rect {
        rect(head.min.x + from - shown, head.min.y, to - from, head.height())
    }

    /// Sorts by a title that is clicked, and changes widths. It runs before the rows, so that
    /// screen readers and the Tab key reach the titles first.
    fn use_titles(
        &self,
        ui: &mut Ui,
        id: Id,
        s: &mut State,
        head: Rect,
        places: &Places,
        shown: f32,
    ) -> Option<Sort> {
        let mut asked = None;
        let words = ui.ctx.theme.words;
        ui.clipped(head, |ui| {
            for (i, c) in self.columns.iter().enumerate() {
                let place = Self::title_place(head, places.span(i), shown);
                let title = id.with(("title", i));
                let sorted = self.sort.filter(|s| s.column == i);
                if c.sortable {
                    let r = ui.interact(title, place, Sense::Click);
                    ui.focusable(&r);
                    if r.hovered {
                        ui.ctx.set_cursor(Cursor::Hand);
                    }
                    if r.clicked {
                        let descending = sorted.map_or(c.largest_first, |s| !s.descending);
                        asked = Some(Sort { column: i, descending });
                    }
                }
                ui.describe(|| {
                    let role = if c.sortable { Role::Button } else { Role::Label };
                    let node = AccessNode::new(title, role, place, &*c.title);
                    match sorted {
                        Some(s) if s.descending => node.value(words.descending),
                        Some(_) => node.value(words.ascending),
                        None => node,
                    }
                });
            }
            for i in 0..self.columns.len() {
                let place = Self::title_place(head, places.span(i), shown);
                let edge = rect(place.max.x - 5.0, head.min.y, 10.0, head.height());
                let r = ui.interact(id.with(("edge", i)), edge, Sense::Drag);
                if r.hovered || r.held {
                    ui.ctx.set_cursor(Cursor::ResizeHorizontal);
                }
                if r.pressed {
                    s.grabbed = place.width();
                }
                if r.double_clicked {
                    s.widths[i] = None;
                    ui.ctx.request_repaint();
                } else if r.held && r.delta.x != 0.0 {
                    let pulled = r.pointer.map_or(0.0, |p| p.x - ui.ctx.input.press_origin.x);
                    s.widths[i] = Some((s.grabbed + pulled).max(Column::LEAST));
                    ui.ctx.request_repaint();
                }
            }
        });
        asked
    }

    fn draw_titles(&self, ui: &mut Ui, id: Id, head: Rect, places: &Places, shown: f32) {
        let surface = ui.surface;
        ui.clipped(head, |ui| {
            for (i, c) in self.columns.iter().enumerate() {
                let place = Self::title_place(head, places.span(i), shown);
                let sorted = self.sort.filter(|s| s.column == i);
                let ink = if sorted.is_some() { surface.text() } else { surface.secondary() };
                let arrow = if sorted.is_some() { 16.0 } else { 0.0 };
                let room = (place.width() - 2.0 * Self::PAD - arrow).max(8.0);
                let layout = ui.layout_text(&c.title, &semibold(12.0).max_lines(1), Some(room));
                let (wide, y) = (layout.size.x, place.center().y);
                let x =
                    if c.at_end { place.max.x - Self::PAD - wide } else { place.min.x + Self::PAD };
                let mut painter = ui.painter();
                painter.text(vec2(x, y - layout.size.y * 0.5), &layout, ink);
                if let Some(s) = sorted {
                    let icon = if s.descending { Icon::ArrowDown } else { Icon::ArrowUp };
                    let x = if c.at_end { x - 9.0 } else { x + wide + 9.0 };
                    painter.icon(vec2(x, y), 12.0, icon, ink);
                }
                if i + 1 < self.columns.len() {
                    let line = rect(place.max.x - 1.0, head.min.y + 9.0, 1.0, head.height() - 18.0);
                    painter.fill(line, Corners::Sharp, surface.separator());
                }
                ui.focus_ring(id.with(("title", i)), place.shrink(5.0), 5.0);
            }
        });
        let rule = rect(head.min.x, head.max.y - 1.0, head.width(), 1.0);
        ui.painter().fill(rule, Corners::Sharp, surface.separator());
    }

    /// Selects what is clicked in the area at `corner`, which is scrolled by `shown`.
    fn use_pointer(
        &self,
        ui: &mut Ui,
        s: &mut State,
        r: &Response,
        (corner, shown): (Vec2, Vec2),
        table: &Table,
        at: &mut Option<GridCell>,
    ) -> Option<GridEvent> {
        if r.pressed {
            s.double = r.double_clicked;
        }
        let p = r.pointer.filter(|_| r.clicked && r.released)? - corner;
        let down = f64::from(p.y) + f64::from(shown.y);
        let row = (down.max(0.0) / f64::from(self.row_height)) as usize;
        let p = p + vec2(shown.x, 0.0);
        if row >= table.rows || p.x >= table.places.width() {
            return None;
        }
        let cell = GridCell { row, column: table.places.at(p.x) };
        let mut before = None;
        if self.selected.is_some() {
            ui.ctx.set_focus(Some(r.id));
            before = at.replace(cell);
        }
        let n = self.nesting(row);
        if n.open.is_some() && cell.column == 0 && p.x < Self::PAD + self.inset(n) {
            s.double = false;
            ui.ctx.request_repaint();
            return Some(GridEvent::Turned(row));
        }
        let same = if self.by_cell { before == *at } else { before.is_some_and(|c| c.row == row) };
        if std::mem::take(&mut s.double) && same { self.enter(ui, s, cell, table) } else { None }
    }

    /// Moves through the cells with the keys, and copies or writes what is selected.
    fn use_keys(
        &self,
        ui: &mut Ui,
        s: &mut State,
        r: &Response,
        page: usize,
        table: &Table,
        at: &mut Option<GridCell>,
    ) -> Option<GridEvent> {
        // Enter comes as a click once the grid got the focus from the keyboard.
        let mut entered = r.clicked && !r.released;
        if !r.focused && !entered {
            return None;
        }
        let last = GridCell { row: table.rows - 1, column: self.columns.len().saturating_sub(1) };
        let to_ends = ui.ctx.input.modifiers.command || !self.by_cell;
        for key in ui.ctx.input.take_keys() {
            let c = at.unwrap_or_default();
            // The first key only selects the first cell.
            let from = |step: GridCell| Some(if at.is_some() { step } else { c });
            // In the first column, left and right go through what lies in each other.
            let nests = at.is_some() && self.nested.is_some() && (!self.by_cell || c.column == 0);
            let n = if nests { self.nesting(c.row) } else { Nesting::default() };
            let to = match key {
                Key::Up => from(GridCell { row: c.row.saturating_sub(1), ..c }),
                Key::Down => from(GridCell { row: (c.row + 1).min(last.row), ..c }),
                Key::PageUp => from(GridCell { row: c.row.saturating_sub(page), ..c }),
                Key::PageDown => from(GridCell { row: (c.row + page).min(last.row), ..c }),
                Key::Left if n.open == Some(true) => {
                    ui.ctx.request_repaint();
                    return Some(GridEvent::Turned(c.row));
                }
                Key::Right if n.open == Some(false) => {
                    ui.ctx.request_repaint();
                    return Some(GridEvent::Turned(c.row));
                }
                Key::Left if nests => {
                    let outer = (0..c.row).rev().find(|r| self.nesting(*r).depth < n.depth);
                    outer.map(|row| GridCell { row, ..c })
                }
                Key::Right if nests && !self.by_cell => {
                    // What lies in it comes right after it, if there is anything.
                    let next = Some(c.row + 1).filter(|r| *r <= last.row);
                    let inner = next.filter(|r| self.nesting(*r).depth > n.depth);
                    inner.map(|row| GridCell { row, ..c })
                }
                Key::Left if self.by_cell => {
                    from(GridCell { column: c.column.saturating_sub(1), ..c })
                }
                Key::Right if self.by_cell => {
                    from(GridCell { column: (c.column + 1).min(last.column), ..c })
                }
                Key::Home if to_ends => from(GridCell { row: 0, ..c }),
                Key::End if to_ends => from(GridCell { row: last.row, ..c }),
                Key::Home => from(GridCell { column: 0, ..c }),
                Key::End => from(GridCell { column: last.column, ..c }),
                Key::Enter => {
                    entered = true;
                    None
                }
                Key::Delete | Key::Backspace if self.writes(*at) => {
                    return Some(GridEvent::Edited(c, String::new()));
                }
                Key::Char('c') if ui.ctx.input.modifiers.command && at.is_some() => {
                    let texts = (0..self.columns.len())
                        .map(|column| (table.text)(GridCell { column, ..c }));
                    let text = if self.by_cell {
                        (table.text)(c).into_owned()
                    } else {
                        texts.collect::<Vec<_>>().join("\t")
                    };
                    ui.ctx.copy_text(text);
                    None
                }
                other => {
                    // Not for a grid, maybe a shortcut of the program.
                    let time = ui.ctx.time();
                    ui.ctx.input.apply(&Event::Key(other), time);
                    None
                }
            };
            *at = to.or(*at);
        }
        let cell = (*at)?;
        let input = &mut ui.ctx.input;
        if self.writes(*at) && (!input.text.is_empty() || !input.composition.is_empty()) {
            let text = std::mem::take(&mut input.text);
            self.start_edit(s, cell, text);
            return None;
        }
        if entered { self.enter(ui, s, cell, table) } else { None }
    }

    /// Whether the selected cell can be written into.
    fn writes(&self, at: Option<GridCell>) -> bool {
        self.by_cell && at.and_then(|c| self.columns.get(c.column)).is_some_and(|c| c.editable)
    }

    /// Opens a row, or starts to write into a cell.
    fn enter(
        &self,
        ui: &mut Ui,
        s: &mut State,
        cell: GridCell,
        table: &Table,
    ) -> Option<GridEvent> {
        if self.writes(Some(cell)) {
            self.start_edit(s, cell, (table.text)(cell).into_owned());
            ui.ctx.request_repaint();
            return None;
        }
        Some(GridEvent::Opened(cell.row))
    }

    /// Scrolls just enough to show a cell.
    fn reveal(&self, ui: &mut Ui, scroll: &Scroll, c: GridCell, places: &Places, view: Vec2) {
        let at = scroll.offset(ui);
        let top = c.row as f32 * self.row_height;
        let y = at.y.min(top).max(top + self.row_height - view.y);
        let x = if self.by_cell {
            let (from, to) = places.span(c.column);
            at.x.max(to - view.x).min(from)
        } else {
            at.x
        };
        if vec2(x, y) != at {
            scroll.scroll_to(ui, vec2(x, y));
        }
    }

    fn row_top(&self, origin: Origin, row: usize) -> f32 {
        origin.at.y + (row as f64 - origin.row as f64) as f32 * self.row_height
    }

    fn cell_place(&self, origin: Origin, places: &Places, c: GridCell) -> Rect {
        let (from, to) = places.span(c.column);
        let y = self.row_top(origin, c.row);
        rect(origin.at.x + from, y, to - from, self.row_height)
    }

    #[allow(clippy::too_many_arguments)]
    fn show_row(
        &mut self,
        ui: &mut Ui,
        id: Id,
        body: &Response,
        origin: Origin,
        row: usize,
        at: Option<GridCell>,
        table: &Table,
    ) {
        let (s, accent) = (ui.surface, ui.ctx.theme.accent);
        let y = self.row_top(origin, row);
        let place = rect(origin.at.x, y, table.places.width(), self.row_height);
        let chosen = at.filter(|c| c.row == row);
        let hovered = body.hovered && body.pointer.is_some_and(|p| place.contains(p));
        let hover = fade(ui.ctx, id, hovered);
        let line = rect(place.min.x, place.max.y - 1.0, place.width(), 1.0);
        let mut painter = ui.painter();
        painter.fill(place, Corners::Sharp, s.fill().fade(0.6 * hover));
        painter.fill(line, Corners::Sharp, s.separator().fade(0.6));
        if chosen.is_some() {
            let strength = if self.by_cell { 0.07 } else { 0.2 };
            painter.fill(place, Corners::Sharp, accent.alpha(strength));
        }

        let nesting = self.nesting(row);
        let turned = fade(ui.ctx, id.with("open"), nesting.open == Some(true));
        let (clip, style) = (ui.clip(), ui.ctx.theme.body().max_lines(1));
        for (column, c) in self.columns.iter().enumerate() {
            let cell = GridCell { row, column };
            let place = self.cell_place(origin, &table.places, cell);
            if place.intersect(clip).is_empty() {
                continue;
            }
            let mut inner = place.expand2(vec2(-Self::PAD, 0.0));
            if column == 0 && self.nested.is_some() {
                inner.min.x += self.inset(nesting);
                if nesting.open.is_some() {
                    let center = vec2(inner.min.x - 0.5 * Self::ARROW - 2.0, inner.center().y);
                    let mut painter = ui.painter().clipped(place.intersect(clip));
                    turning_arrow(&mut painter, center, turned, s.secondary());
                }
                // Deep in others there may be no room left.
                inner.min.x = inner.min.x.min(inner.max.x);
            }
            let drawn = self.draw.as_mut().is_some_and(|draw| {
                let widgets = |ui: &mut Ui| {
                    ui.at(id.with(column), inner, |ui| {
                        ui.spacing = ui.ctx.theme.spacing;
                        ui.row(|ui| {
                            ui.reserve(vec2(0.0, inner.height()));
                            draw(ui, cell)
                        })
                    })
                    .inner
                    .inner
                };
                ui.clipped(place, widgets)
            });
            if !drawn {
                let text = (table.text)(cell);
                let layout = ui.layout_text(&text, &style, Some(inner.width().max(8.0)));
                let x = if c.at_end { inner.max.x - layout.size.x } else { inner.min.x };
                let ink = s.text();
                ui.painter().text(vec2(x, inner.center().y - layout.size.y * 0.5), &layout, ink);
            }
            if self.by_cell && at == Some(cell) {
                ui.painter().stroke(place.shrink(1.0), 5.0, 2.0, accent);
            }
        }
        ui.describe(|| {
            let texts =
                (0..self.columns.len()).map(|column| (table.text)(GridCell { row, column }));
            let name = texts.collect::<Vec<_>>().join(", ");
            let node = AccessNode::new(id, Role::ListItem, place, name).selected(chosen.is_some());
            let node = match nesting.open {
                Some(open) => node.expanded(open),
                None => node,
            };
            match chosen.filter(|_| self.by_cell) {
                Some(c) => node.value((table.text)(c)),
                None => node,
            }
        });
    }

    /// Shows the field over the cell that is written into.
    fn show_editor(
        &self,
        ui: &mut Ui,
        id: Id,
        s: &mut State,
        origin: Origin,
        table: &Table,
    ) -> Option<GridEvent> {
        let edit = s.edit.as_mut()?;
        let cell = edit.cell;
        let composing = !ui.ctx.input.composition.is_empty();
        let stays = cell.row < table.rows && cell.column < self.columns.len();
        if !stays || (!composing && ui.ctx.input.take_key(Key::Escape)) {
            s.edit = None;
            ui.ctx.set_focus(Some(id));
            return None;
        }
        if edit.age == 1 {
            // The caret goes behind what is there.
            let time = ui.ctx.time();
            ui.ctx.input.apply(&Event::Key(Key::End), time);
        }
        let place = self.cell_place(origin, &table.places, cell).shrink(1.0);
        let usual = std::mem::replace(&mut ui.ctx.theme.control_height, place.height());
        let field = TextField::new(&*self.columns[cell.column].title, &mut edit.text);
        let field = field.width(place.width());
        let r = ui.at(id.with("editor"), place, |ui| ui.add(field)).inner;
        ui.ctx.theme.control_height = usual;
        if edit.age == 0 {
            ui.ctx.set_focus(Some(r.id));
            ui.ctx.request_repaint();
        }
        edit.age += 1;
        let entered = r.submitted(ui);
        if !entered && ui.ctx.focus() == Some(r.id) {
            return None;
        }
        if entered {
            ui.ctx.set_focus(Some(id));
        }
        let text = std::mem::take(&mut edit.text);
        s.edit = None;
        ui.ctx.request_repaint();
        Some(GridEvent::Edited(cell, text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_share_the_space_that_is_left() {
        let columns = [Column::new("a").width(100.0), Column::new("b").width(50.0).fill()];
        assert_eq!(Places::new(&columns, &[], 400.0).0, [0.0, 100.0, 400.0]);
        assert_eq!(Places::new(&columns, &[], 90.0).0, [0.0, 100.0, 150.0], "it scrolls then");
        assert_eq!(Places::new(&columns, &[Some(200.0)], 400.0).0, [0.0, 200.0, 400.0]);
        assert_eq!(Places::new(&columns[..1], &[], 400.0).0, [0.0, 400.0]);
        assert_eq!(Places::new(&[], &[], 400.0).width(), 0.0);
    }

    #[test]
    fn every_place_belongs_to_one_column() {
        let places = Places(vec![0.0, 10.0, 30.0]);
        assert_eq!([0.0, 9.9, 10.0, 29.9].map(|x| places.at(x)), [0, 0, 1, 1]);
    }
}
