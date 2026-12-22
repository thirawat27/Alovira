//! A file browser with a hundred thousand files, a spreadsheet, all icons, and a long log.

use std::time::Duration;

use alovira::prelude::*;
use alovira::{AccessNode, Role, icons};

use crate::shell::DOCK;

const COUNT: usize = 100_000;
const KINDS: [(&str, Icon); 4] = [
    ("Document", Icon::Document),
    ("Picture", Icon::Photo),
    ("Song", Icon::Music),
    ("Code", Icon::Code),
];

/// The app.
pub struct Files {
    /// 0 is the list, 1 the sheet, 2 the icons and 3 the log.
    pub view: usize,
    icons: Icons,
    log: Log,
    sort: usize,
    selected: usize,
    history: Vec<usize>,
    updating: bool,
}

impl Default for Files {
    fn default() -> Self {
        Self {
            view: 0,
            icons: Icons::default(),
            log: Log::default(),
            sort: 0,
            selected: 3,
            history: Vec::new(),
            updating: false,
        }
    }
}

fn kind(i: usize) -> (&'static str, Icon) {
    KINDS[(i * 7 + i / 5) % KINDS.len()]
}

fn size(i: usize) -> String {
    format!("{} KB", (i * 7919) % 9000 + 12)
}

impl Files {
    /// Shows the app.
    pub fn ui(&mut self, ui: &mut Ui) {
        ui.padded(Insets { left: 24.0, top: 20.0, right: 24.0, bottom: 0.0 }, |ui| {
            ui.spacing = 14.0;
            ui.row(|ui| {
                ui.heading("Files");
                ui.segmented(&mut self.view, &["List", "Sheet", "Icons", "Log"]);
                ui.row_right(|ui| {
                    if self.view == 3 {
                        ui.toggle("Live", &mut self.log.live);
                        return;
                    }
                    if self.view == 2 {
                        let field = TextField::new("Search icons", &mut self.icons.search);
                        ui.add(field.icon(Icon::Search).width(ui.available_width().min(240.0)));
                        if ui.available_width() > 130.0 {
                            let lines = Slider::new("Thickness", &mut self.icons.weight, 0.5..=1.5);
                            ui.add(lines.width(110.0)).tooltip(ui, "How thick the lines are");
                        }
                        return;
                    }
                    ui.combo_sized("Sort", &mut self.sort, &["Newest", "Oldest"], 130.0);
                    let back = ui.enabled(!self.history.is_empty(), |ui| {
                        ui.add(Button::icon_only(Icon::ChevronLeft)).tooltip(ui, "Back")
                    });
                    if back.clicked()
                        && let Some(i) = self.history.pop()
                    {
                        self.selected = i;
                    }
                });
            });
            if self.view == 1 {
                sheet(ui);
                return;
            }
            if self.view == 2 {
                self.icons.ui(ui);
                return;
            }
            if self.view == 3 {
                self.log.ui(ui);
                return;
            }
            let area = ui.available();
            // A narrow window only has room for the list.
            let side = if area.width() > 640.0 { 250.0 } else { -18.0 };
            let list = Rect::from_min_max(area.min, area.max - vec2(side + 18.0, 0.0));
            let info = Rect::from_min_max(vec2(area.max.x - side, area.min.y), area.max);
            ui.at(Id::new("files"), list, |ui| self.list(ui));
            if side > 0.0 {
                ui.at(Id::new("details"), info, |ui| {
                    Scroll::vertical().insets(0.0, DOCK).show(ui, |ui| self.details(ui));
                });
            }
        });
    }

    fn list(&mut self, ui: &mut Ui) {
        ui.spacing = 0.0;
        let newest = self.sort == 0;
        Scroll::vertical().insets(0.0, DOCK).fade(0.0, 30.0).show_rows(
            ui,
            38.0,
            COUNT,
            |ui, rows| {
                for row in rows {
                    let i = if newest { COUNT - row } else { row + 1 };
                    let id = ui.name(("file", i));
                    let r =
                        ui.allocate_response(id, vec2(ui.available_width(), 38.0), Sense::Click);
                    let name = format!("Scan {i}");
                    let layout = ui.layout_text(&name, &ui.ctx.theme.body(), None);
                    let size = ui.layout_text(&size(i), &ui.ctx.theme.body().monospace(), None);
                    let (s, accent) = (ui.surface, ui.ctx.theme.accent);
                    let on = i == self.selected;
                    let fill = if on {
                        accent
                    } else if r.hovered {
                        s.strong_fill()
                    } else {
                        s.fill().fade(if row % 2 == 0 { 0.8 } else { 0.0 })
                    };
                    let (ink, soft) = if on {
                        (accent.contrasting(), accent.contrasting())
                    } else {
                        (s.text(), s.secondary())
                    };
                    let y = r.rect.center().y;
                    let mut painter = ui.painter();
                    painter.fill(r.rect, 10.0, fill);
                    painter.icon(vec2(r.rect.min.x + 22.0, y), 18.0, kind(i).1, ink);
                    painter.text(vec2(r.rect.min.x + 44.0, y - layout.size.y * 0.5), &layout, ink);
                    let x = r.rect.max.x - 18.0 - size.size.x;
                    painter.text(vec2(x, y - size.size.y * 0.5), &size, soft);
                    ui.describe(|| {
                        let node =
                            alovira::AccessNode::new(id, alovira::Role::ListItem, r.rect, name);
                        node.selected(on)
                    });
                    if r.clicked && !on {
                        self.history.push(self.selected);
                        self.selected = i;
                    }
                }
            },
        );
    }

    fn details(&mut self, ui: &mut Ui) {
        let i = self.selected;
        let (name, icon) = kind(i);
        ui.section(format!("Scan {i}"), |ui| {
            ui.row(|ui| {
                let r = ui.allocate(vec2(64.0, 64.0));
                let accent = ui.ctx.theme.accent;
                ui.painter().fill(r, 14.0, Paint::vertical(accent.lerp(Color::WHITE, 0.3), accent));
                ui.painter().icon(r.center(), 34.0, icon, accent.contrasting());
                ui.column(120.0, |ui| {
                    ui.spacing = 2.0;
                    ui.strong(name);
                    ui.secondary(size(i));
                });
            });
            ui.collapsing_open("Information", |ui| {
                let rows = [["Owner", "You"], ["Pages", "4"], ["Shared", "No"]];
                ui.table(&["Property", "Value"], &rows);
            });
            ui.collapsing("Where it is", |ui| ui.secondary("Documents, Scans, 2026"));
        });
        ui.section("Storage", |ui| {
            ui.row(|ui| {
                ui.add(Gauge::new("64%", 0.64).diameter(64.0).tint(Color::BLUE));
                ui.column(130.0, |ui| {
                    ui.strong("128 of 200 GB");
                    if ui.link("Empty the trash").clicked() {
                        ui.toast_with(Icon::Trash, "The trash is empty");
                    }
                });
            });
            ui.row(|ui| {
                let label = if self.updating { "Stop" } else { "Update" };
                self.updating ^= ui.add(Button::new(label).small().id("update")).clicked();
                if self.updating {
                    ui.spinner();
                }
            });
        });
    }
}

/// Cells that scroll in both directions.
fn sheet(ui: &mut Ui) {
    const CELL: Vec2 = vec2(96.0, 30.0);
    let (columns, rows) = (26, 60);
    let area = Scroll::both().id("sheet").insets(0.0, DOCK);
    area.show(ui, |ui| {
        let size = vec2(CELL.x * columns as f32, CELL.y * rows as f32);
        let r = ui.allocate(size);
        let seen = ui.clip();
        let (style, line) = (ui.ctx.theme.body(), ui.surface.separator());
        let (ink, soft) = (ui.surface.text(), ui.surface.secondary());
        for row in 0..rows {
            for column in 0..columns {
                let at = r.min + vec2(CELL.x * column as f32, CELL.y * row as f32);
                let cell = Rect::from_min_size(at, CELL);
                if !cell.intersects(seen) {
                    continue;
                }
                let letter = char::from(b'A' + column as u8);
                let (text, ink) = match row {
                    0 => (letter.to_string(), soft),
                    _ => (format!("{}", (row * 37 + column * 91) % 1000), ink),
                };
                let layout = ui.layout_text(&text, &style, None);
                let mut painter = ui.painter();
                painter.text(at + vec2(10.0, (CELL.y - layout.size.y) * 0.5), &layout, ink);
                painter.fill(rect(at.x, cell.max.y - 1.0, CELL.x, 1.0), 0.0, line);
                painter.fill(rect(cell.max.x - 1.0, at.y, 1.0, CELL.y), 0.0, line);
            }
        }
    });
}

/// What a computer has done, a hundred thousand lines of any height.
struct Log {
    count: usize,
    live: bool,
    /// When the next line comes.
    next: f64,
    open: Option<usize>,
}

impl Default for Log {
    fn default() -> Self {
        Self { count: COUNT, live: false, next: 0.0, open: None }
    }
}

impl Log {
    fn ui(&mut self, ui: &mut Ui) {
        if self.live {
            let now = ui.ctx.time();
            if now >= self.next {
                self.count += 1;
                self.next = now + 0.7;
            }
            ui.ctx.request_repaint_after(Duration::from_secs_f64((self.next - now).max(0.01)));
        }
        let area = Scroll::vertical().id("log").insets(0.0, DOCK).fade(16.0, 30.0).stick_to_end();
        ui.spacing = 4.0;
        let mut clicked = None;
        area.show_items(
            ui,
            36.0,
            self.count,
            |i| i,
            |ui, i| {
                if line(ui, i, self.open == Some(i)).clicked {
                    clicked = Some(i);
                }
            },
        );
        if clicked.is_some() {
            self.open = clicked.filter(|_| clicked != self.open);
            ui.ctx.request_repaint();
        }
    }
}

const EVENTS: [(&str, Color); 6] = [
    ("Saved the letter", Color::GREEN),
    (
        "Copied 214 pictures to the memory card. It has room for about 1,900 more of this size, \
         which is enough for the whole journey and for the way back through the mountains",
        Color::BLUE,
    ),
    ("The printer does not answer", Color::RED),
    ("สำรองข้อมูลเรียบร้อยแล้ว ไฟล์ทั้งหมดอยู่ในโฟลเดอร์ที่ตั้งชื่อตามวันที่ของวันนี้", Color::GREEN),
    ("Battery at 20 %", Color::ORANGE),
    ("Looked for updates and found none", Color::BLUE),
];

/// A line of the log, with more about it once it is open.
fn line(ui: &mut Ui, i: usize, open: bool) -> Response {
    let (text, color) = EVENTS[(i * 7 + i / 5) % EVENTS.len()];
    let seconds = i * 41;
    let time = format!("{:02}:{:02}:{:02}", seconds / 3600 % 24, seconds / 60 % 60, seconds % 60);
    let (width, body) = (ui.available_width(), ui.ctx.theme.body());
    let room = Some((width - 130.0).max(40.0));
    let time = ui.layout_text(&time, &body.monospace(), None);
    let layout = ui.layout_text(text, &body, room);
    let more = format!("Line {} of the log. Click it again to close it.", i + 1);
    let more = open.then(|| ui.layout_text(&more, &ui.ctx.theme.caption(), room));
    let below = more.as_ref().map_or(0.0, |m| m.size.y + 4.0);
    let id = ui.name("line");
    let r = ui.allocate_response(id, vec2(width, layout.size.y + below + 16.0), Sense::Click);
    ui.focusable(&r);
    ui.describe(|| AccessNode::new(id, Role::ListItem, r.rect, text).selected(open));
    let s = ui.surface;
    let fill = if r.hovered || open { s.strong_fill() } else { s.fill().fade(0.6) };
    let at = r.rect.min;
    let dot = Rect::from_center_size(at + vec2(16.0, 8.0 + time.size.y * 0.5), vec2(8.0, 8.0));
    let mut painter = ui.painter();
    painter.fill(r.rect, 10.0, fill);
    painter.fill(dot, Corners::Capsule, color);
    painter.text(at + vec2(30.0, 8.0), &time, s.secondary());
    painter.text(at + vec2(116.0, 8.0), &layout, s.text());
    if let Some(more) = more {
        painter.text(at + vec2(116.0, 12.0 + layout.size.y), &more, s.secondary());
    }
    ui.focus_ring(id, r.rect, 10.0);
    r
}

/// Every icon there is, found by its name.
struct Icons {
    search: String,
    /// How thick the lines are.
    weight: f32,
    /// What was searched, and the indices of what was found.
    found: Option<(String, Vec<usize>)>,
}

impl Default for Icons {
    fn default() -> Self {
        Self { search: String::new(), weight: 1.0, found: None }
    }
}

impl Icons {
    fn ui(&mut self, ui: &mut Ui) {
        let searched = self.found.take().filter(|f| f.0 == self.search);
        let (search, found) = searched.unwrap_or_else(|| (self.search.clone(), find(&self.search)));
        ui.secondary(match found.len() {
            0 => "No icon has this name. Try a simpler word.".to_string(),
            1 => "1 icon. Click it to copy its name.".to_string(),
            n => format!("{n} icons. Click one to copy its name."),
        });
        const CELL: f32 = 104.0;
        ui.spacing = 8.0;
        let columns = (((ui.available_width() + 8.0) / (CELL + 8.0)) as usize).max(1);
        let width = (ui.available_width() + 8.0) / columns as f32 - 8.0;
        let area = Scroll::vertical().id(("icons", &search)).insets(0.0, DOCK).fade(16.0, 30.0);
        area.show_rows(ui, 84.0, found.len().div_ceil(columns), |ui, rows| {
            for row in rows {
                ui.row(|ui| {
                    for i in found.iter().skip(row * columns).take(columns) {
                        let (name, icon) = icons::ALL[*i];
                        cell(ui, name, icon.weight(self.weight), vec2(width, 84.0));
                    }
                });
            }
        });
        self.found = Some((search, found));
    }
}

/// Icons whose name has all of the words.
fn find(search: &str) -> Vec<usize> {
    let search = search.to_lowercase();
    let has = |(name, icon): &(&str, Icon)| {
        let text = format!("{} {}", name.to_lowercase(), icon.label().to_lowercase());
        search.split_whitespace().all(|word| text.contains(word))
    };
    (0..icons::ALL.len()).filter(|i| has(&icons::ALL[*i])).collect()
}

fn cell(ui: &mut Ui, name: &str, icon: Icon, size: Vec2) {
    let id = ui.name(("icon", name));
    let r = ui.allocate_response(id, size, Sense::Click);
    ui.focusable(&r);
    ui.describe(|| AccessNode::new(id, Role::Button, r.rect, icon.label()));
    let (s, caption) = (ui.surface, ui.ctx.theme.caption().max_lines(1));
    let label = ui.layout_text(icon.label(), &caption, Some(size.x - 12.0));
    let fill = if r.hovered { s.strong_fill() } else { s.fill().fade(0.6) };
    let (top, x) = (r.rect.min.y, r.rect.center().x);
    let below = Rect::from_center_size(vec2(x, top + 66.0), vec2(size.x - 12.0, 18.0));
    let mut painter = ui.painter();
    painter.fill(r.rect, 14.0, fill);
    painter.icon(vec2(x, top + 32.0), 28.0, icon, s.text());
    painter.text_centered(below, &label, s.secondary(), 1.0);
    ui.focus_ring(id, r.rect, 14.0);
    if r.hovered {
        ui.ctx.set_cursor(Cursor::Hand);
    }
    if r.clicked {
        ui.ctx.copy_text(format!("icons::{name}"));
        ui.toast_with(icon, format!("Copied icons::{name}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_are_found_by_all_words() {
        assert_eq!(find("").len(), icons::ALL.len());
        assert_eq!(find("  ").len(), icons::ALL.len());
        let found: Vec<_> = find("PLUS document").into_iter().map(|i| icons::ALL[i].0).collect();
        assert!(found.contains(&"DOCUMENT_PLUS"), "{found:?}");
        assert!(found.iter().all(|n| n.contains("PLUS")), "{found:?}");
        assert!(find("no such icon anywhere").is_empty());
        assert!(find("ไอคอน").is_empty());
    }
}
