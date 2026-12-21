//! A plan for the day and a board, both put in order by dragging.

use std::hash::{Hash, Hasher};

use alovira::prelude::*;

use super::focus::Focus;
use crate::shell::DOCK;

struct Task {
    id: u32,
    text: String,
    done: bool,
}

/// A task keeps its identity when its text or state changes.
impl Hash for Task {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

/// The app.
pub struct Tasks {
    today: Vec<Task>,
    draft: String,
    next: u32,
    board: [Vec<&'static str>; 3],
    party: Date,
    focus: Focus,
}

impl Default for Tasks {
    fn default() -> Self {
        let today = [
            ("Water the plants", true),
            ("Call the printer", false),
            ("Finish the slides", false),
            ("Book the ferry", false),
            ("Buy coffee", false),
        ];
        let task = |(i, (text, done)): (usize, (&str, bool))| Task {
            id: i as u32,
            text: text.into(),
            done,
        };
        Self {
            today: today.into_iter().enumerate().map(task).collect(),
            draft: String::new(),
            next: 100,
            board: [
                vec!["Interview guests", "Choose a venue", "Write the invitation"],
                vec!["Compare caterers"],
                vec!["Set the budget", "Pick a date"],
            ],
            party: Date::new(2027, 6, 19).unwrap_or(Date::MIN),
            focus: Focus::default(),
        }
    }
}

impl Tasks {
    /// Keeps the timer going on every page.
    pub fn tick(&mut self, ui: &mut Ui) {
        self.focus.tick(ui);
    }

    /// Shows the app.
    pub fn ui(&mut self, ui: &mut Ui) {
        Scroll::vertical().insets(24.0, DOCK).show(ui, |ui| {
            ui.padded((26.0, 0.0), |ui| {
                ui.spacing = 14.0;
                self.plan(ui);
                ui.space(10.0);
                self.board(ui);
            });
        });
        let open = self.today.iter().filter(|t| !t.done).count() as u32;
        let timer = Bubble::new("Focus timer", Icon::Clock).badge(open).start((1.0, 0.72));
        timer.width(270.0).show(ui, |ui| self.focus.ui(ui));
    }

    fn plan(&mut self, ui: &mut Ui) {
        let done = self.today.iter().filter(|t| t.done).count();
        ui.row(|ui| {
            ui.heading("Today");
            ui.row_right(|ui| ui.secondary(format!("{done} of {} done", self.today.len())));
        });
        let width = ui.available_width();
        let part = done as f32 / self.today.len().max(1) as f32;
        ui.add(Progress::new("Done today", part).tint(Color::GREEN));
        let field = TextField::new("New task, then Enter", &mut self.draft);
        if ui.add(field.icon(Icon::Plus).width(width)).submitted(ui) {
            let text = std::mem::take(&mut self.draft);
            if !text.trim().is_empty() {
                self.today.push(Task { id: self.next, text: text.trim().into(), done: false });
                self.next += 1;
            }
        }
        ui.keyed("list", |ui| {
            ui.spacing = 6.0;
            let mut toggled = None;
            ui.reorder("today", &mut self.today, |ui, task| {
                card(ui, |ui| {
                    let mut done = task.done;
                    if ui.checkbox(task.text.as_str(), &mut done).changed() {
                        toggled = Some(task.id);
                    }
                });
            });
            if let Some(t) = self.today.iter_mut().find(|t| Some(t.id) == toggled) {
                t.done ^= true;
            }
        });
    }

    fn board(&mut self, ui: &mut Ui) {
        const NAMES: [&str; 3] = ["To do", "Doing", "Done"];
        ui.row(|ui| {
            ui.heading("Summer Party");
            ui.row_right(|ui| DatePicker::new("Day of the party", &mut self.party).show(ui));
        });
        let mut moved = None;
        let board = &self.board;
        ui.grid(3, 16.0, |ui, column| {
            ui.spacing = 8.0;
            ui.strong(format!("{}  {}", NAMES[column], board[column].len()));
            let (_, dropped) = ui.drop_zone::<(usize, usize), _>(column, (0.0, 190.0), |ui| {
                ui.spacing = 6.0;
                let cards = board[column].iter().enumerate();
                ui.list(
                    "cards",
                    cards,
                    |card| card.1,
                    |ui, (i, text)| {
                        ui.drag_source(text, (column, i), |ui| {
                            card(ui, |ui| {
                                let (style, ink) =
                                    (ui.ctx.theme.body().max_lines(1), ui.surface.text());
                                ui.text(text, &style, ink);
                            })
                        });
                    },
                );
            });
            if let Some((from, i)) = dropped {
                moved = Some((from, i, column));
            }
        });
        if let Some((from, i, to)) = moved.filter(|(from, _, to)| from != to) {
            let item = self.board[from].remove(i);
            self.board[to].push(item);
        }
    }
}

/// A card with a grip at its end.
fn card(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    let place = Rect::from_min_size(ui.cursor(), vec2(ui.available_width(), 42.0));
    let (fill, grip) = (ui.surface.fill(), ui.surface.tertiary());
    let mut painter = ui.painter();
    painter.fill(place, 12.0, fill);
    for x in [0.0, 5.0] {
        for y in [-5.0, 0.0, 5.0] {
            let at = vec2(place.max.x - 20.0 + x, place.center().y + y);
            painter.fill(Rect::from_center_size(at, vec2(2.6, 2.6)), Corners::Capsule, grip);
        }
    }
    let inner = Rect::from_min_max(place.min + vec2(12.0, 0.0), place.max - vec2(28.0, 0.0));
    let id = ui.name("card");
    ui.at(id, inner, |ui| {
        ui.row(|ui| {
            ui.reserve(vec2(0.0, place.height()));
            content(ui);
        });
    });
    ui.allocate(place.size());
}
