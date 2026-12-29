//! Panes for the work of the day.

use alovira::prelude::*;

use super::{Nursery, Tool};

/// What somebody wrote down already.
pub(super) fn notes() -> StyledText {
    const TEXT: &str = "Repot the monstera.\nThe basil wants more sun.\nรดน้ำกล้วยไม้ทุกเช้า";
    let part = |words: &str, mark| {
        let start = TEXT.find(words).unwrap_or(0);
        Span::new(start..start + words.len(), mark)
    };
    let marks = [
        part("monstera", Mark::BOLD),
        part("more sun", Mark::ITALIC),
        part("ทุกเช้า", Mark::BOLD.and(Mark::UNDERLINE)),
    ];
    StyledText::with_spans(TEXT, &marks)
}

impl Nursery {
    pub(super) fn desk(&mut self, ui: &mut Ui) {
        let (notes, misted) = (&mut self.notes, &mut self.misted);
        let title = |t: &Tool| t.name().into();
        DockArea::new("desk").show(ui, &mut self.desk, title, |ui, tool| {
            ui.spacing = 8.0;
            match tool {
                Tool::Orders => ui.scroll(|ui| {
                    let rows = [
                        ["Malee", "3 peonies", "today"],
                        ["Jonas", "Lemongrass", "tomorrow"],
                        ["Priya", "2 calatheas", "Friday"],
                    ];
                    ui.table(&["Who", "What", "When"], &rows);
                }),
                Tool::Notes => {
                    let (width, height) = (ui.available_width(), ui.available_height() - 26.0);
                    // The buttons take 36 points, which a low pane has no room for.
                    let tools = height > 100.0;
                    let rows = (height - if tools { 36.0 } else { 0.0 }) / 18.0;
                    let field = TextField::styled("Notes", notes).rows(rows.max(1.0) as usize);
                    let field = if tools { field } else { field.without_tools() };
                    ui.add(field.width(width));
                }
                Tool::Greenhouse => ui.scroll(|ui| {
                    for (on, name) in misted.iter_mut().zip(["Orchids", "Ferns", "Herbs"]) {
                        ui.toggle(name, on);
                    }
                }),
                Tool::Sales => {
                    let height = (ui.available_height() - 8.0).max(90.0);
                    let sold = [12.0, 18.0, 9.0, 22.0, 31.0, 27.0, 14.0];
                    let days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
                    ui.add(Chart::new("Sales").bars("Plants", &sold).labels(&days).height(height));
                }
            }
        });
    }
}
