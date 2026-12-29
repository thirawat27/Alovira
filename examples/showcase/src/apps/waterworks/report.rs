//! A form for the report of a month, and the report on paper.

use std::sync::mpsc::{Receiver, channel};

use alovira::prelude::*;
use alovira::{PageView, Paper, Print, Printout};

/// What stands in the report.
#[derive(Clone, PartialEq)]
struct Draft {
    by: String,
    mail: String,
    lost: String,
    text: String,
    landscape: bool,
}

/// The form and the pages.
pub struct Report {
    draft: Draft,
    made: Option<(Draft, Result<Printout, String>)>,
    making: Option<Receiver<(Draft, Result<Printout, String>)>>,
}

const WEEKS: [(&str, &str, &str); 5] = [
    ("Week 1", "35,120", "1.9%"),
    ("Week 2", "36,480", "2.0%"),
    ("Week 3", "41,010", "2.6%"),
    ("Week 4", "37,300", "2.1%"),
    ("Sum", "149,910", "2.2%"),
];

impl Default for Report {
    fn default() -> Self {
        let text = "In the third week a pipe broke below the filter. It was dry for six hours, and the \
                    tank on the hill was enough for the town. The new pump saves a fifth of the power.";
        let draft = Draft {
            by: "Ines Moreau".into(),
            mail: "ines@example.org".into(),
            lost: "2.2".into(),
            text: text.into(),
            landscape: false,
        };
        Self { draft, made: None, making: None }
    }
}

/// One page of the report.
fn page(ui: &mut Ui, d: &Draft, page: usize) {
    ui.spacing = 12.0;
    if page == 0 {
        ui.heading("The water of the city");
        ui.secondary(format!("May 2027, by {} ({})", d.by, d.mail));
        ui.separator();
        ui.label(d.text.as_str());
        ui.space(6.0);
        let flow = [35.1, 36.5, 41.0, 37.3];
        let chart = Chart::new("Water").bars("Pumped", &flow).unit(" Ml");
        ui.add(chart.labels(&["Week 1", "Week 2", "Week 3", "Week 4"]).height(220.0));
    } else {
        ui.heading("Week by week");
        let columns = [
            Column::new("Week").fill(),
            Column::new("Pumped, m³").width(130.0).at_end(),
            Column::new("Lost").width(90.0).at_end(),
        ];
        DataGrid::new("Weeks", &columns).show(ui, WEEKS.len(), |c| {
            let week = WEEKS[c.row];
            [week.0, week.1, week.2][c.column].into()
        });
        ui.label(format!("{}% of the water was lost on its way.", d.lost));
    }
}

fn make(d: Draft) -> (Draft, Result<Printout, String>) {
    let paper = if d.landscape { Paper::A4.landscape() } else { Paper::A4 };
    let print = Print::new("The water of the city").paper(paper).dots(150.0);
    let made = print.pages(2, |ui, i| page(ui, &d, i)).map_err(|e| e.to_string());
    (d, made)
}

impl Report {
    pub(super) fn ui(&mut self, ui: &mut Ui) {
        self.keep_making(ui.ctx);
        ui.heading("Report");
        let height = ui.available_height();
        // Below each other they are higher than a narrow window.
        Scroll::vertical().show(ui, |ui| {
            ui.stacking(&[Length::Fill(1.0), Length::Fill(1.6)], |ui, i| {
                if i == 0 { self.form(ui) } else { self.pages(ui, height) }
            });
        });
    }

    /// Draws the pages again when something else stands in them. That is done on another thread.
    fn keep_making(&mut self, ctx: &mut Context) {
        if let Some(done) = self.making.as_ref().and_then(|m| m.try_recv().ok()) {
            if let Some((_, Ok(old))) = &mut self.made {
                old.images_lost(ctx);
            }
            (self.made, self.making) = (Some(done), None);
        }
        let old = self.made.as_ref().is_none_or(|m| m.0 != self.draft);
        if !old || self.making.is_some() || ctx.input.down {
            return;
        }
        let (sender, done) = channel();
        let (draft, waker) = (self.draft.clone(), ctx.waker.clone());
        let work = move || {
            // It can only fail when the program is ending anyway.
            _ = sender.send(make(draft));
        };
        match waker {
            Some(waker) => {
                std::thread::spawn(move || {
                    work();
                    waker.wake();
                });
            }
            None => {
                work();
                ctx.request_repaint();
            }
        }
        self.making = Some(done);
    }

    fn form(&mut self, ui: &mut Ui) {
        let d = &mut self.draft;
        let send = Form::new("Report").show(ui, |form| {
            form.text("Written by", TextField::new("Name", &mut d.by), &[Rule::Needed]);
            form.text("Mail", TextField::new("Mail", &mut d.mail), &[Rule::Needed, Rule::Email]);
            let lost = TextField::new("Percent", &mut d.lost);
            form.text("Lost, in percent", lost, &[Rule::Between(0.0, 100.0)]);
            let text = TextField::new("What happened", &mut d.text).rows(5);
            form.text("What happened", text, &[Rule::Needed, Rule::Most(600)]);
            form.ui.toggle("Paper on its side", &mut d.landscape);
            form.submit("Print")
        });
        if !send {
            return;
        }
        match &self.made {
            Some((made, Ok(pages))) if *made == self.draft => {
                if let Err(e) = pages.open() {
                    ui.toast_with(Icon::Warning, format!("It does not open: {e}"));
                }
            }
            _ => ui.toast("The pages are not ready yet"),
        }
    }

    fn pages(&mut self, ui: &mut Ui, height: f32) {
        match &mut self.made {
            Some((_, Ok(pages))) => ui.add(PageView::new("Report", pages).height(height)),
            Some((_, Err(e))) => ui.secondary(format!("No pages: {e}")),
            None => ui.spinner(),
        };
    }

    pub(super) fn images_lost(&mut self, ctx: &mut Context) {
        if let Some((_, Ok(pages))) = &mut self.made {
            pages.images_lost(ctx);
        }
    }
}
