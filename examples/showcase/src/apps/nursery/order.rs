//! An order in four steps.

use alovira::icons;
use alovira::prelude::*;

use super::{MOMENTS, Nursery, PLACES, WEEK};

impl Nursery {
    pub(super) fn order(&mut self, ui: &mut Ui) {
        ui.steps(&["Plants", "Delivery", "Payment", "Done"], self.step);
        ui.space(6.0);
        let columns = if ui.available_width() > 640.0 { 2 } else { 1 };
        let step = self.step;
        let mut part = |ui: &mut Ui, first: bool| {
            ui.spacing = 8.0;
            match step {
                0 => self.wishes(ui, first),
                1 => self.delivery(ui, first),
                2 => self.payment(ui, first),
                _ => self.packing(ui, first),
            }
        };
        if columns == 2 {
            ui.grid(2, 28.0, |ui, i| part(ui, i == 0));
        } else {
            ui.keyed("where", |ui| part(ui, true));
            ui.keyed("what", |ui| part(ui, false));
        }
        ui.space(4.0);
        ui.row(|ui| {
            if ui.enabled(self.step > 0, |ui| ui.button("Back")).clicked() {
                self.step -= 1;
            }
            if ui.enabled(self.step < 4, |ui| ui.prominent_button("Continue")).clicked() {
                self.step += 1;
            }
        });
    }

    fn wishes(&mut self, ui: &mut Ui, first: bool) {
        let width = ui.available_width();
        if first {
            let (low, high) = self.price;
            ui.caption(format!("Price from ฿{low} to ฿{high}"));
            let slider = RangeSlider::new("Price", &mut self.price, 0..=1500).step(50);
            ui.add(slider.width(width));
            ui.caption("How many pots");
            let field = NumberField::new("How many pots", &mut self.pots).range(1..=40);
            ui.add(field.suffix("pots").width(width));
        } else {
            ui.caption("What matters to you, up to five wishes");
            ui.add(TagField::new("Add a wish", &mut self.tags).most(5));
            ui.caption("How was the last one?");
            ui.add(Rating::new("Last order", &mut self.stars));
            ui.caption("What others say");
            ui.row(|ui| {
                ui.add(Rating::new("Others", &mut 4).size(16.0).read_only());
                ui.caption("from 218 orders");
            });
        }
    }

    fn delivery(&mut self, ui: &mut Ui, first: bool) {
        let width = ui.available_width();
        if first {
            ui.caption("Where to");
            ComboBox::new("Where to", &mut self.place, &PLACES).width(width).show(ui);
            ui.caption("When it suits you");
            let field = Autocomplete::new("Such as in the evening", &mut self.moment, &MOMENTS);
            ui.add(field.icon(Icon::Clock).width(width));
            ui.caption("Days that suit you");
            DateRangePicker::new("Days that suit you", &mut self.days).width(width).show(ui);
        } else {
            ui.caption("When we may call");
            let days = MultiSelect::new("When we may call", &mut self.calls, &WEEK);
            days.hint("Never").width(width).show(ui);
            ui.caption("Phone");
            let short = !self.phone.is_empty() && self.phone.len() < 9;
            let error = if short { "A number has 9 digits after +66" } else { "" };
            let field = TextField::new("Phone", &mut self.phone).prefix("+66").max_length(9);
            ui.add(field.accept(|c| c.is_ascii_digit()).error(error).width(width));
            ui.caption("At the door");
            let field = TextField::new("Such as beware of the dog", &mut self.door);
            ui.add(field.icon(icons::PAW).max_length(60).width(width));
        }
    }

    fn payment(&mut self, ui: &mut Ui, first: bool) {
        let width = ui.available_width();
        if first {
            ui.caption("Code from the message");
            let field = CodeField::new("Code from the message", &mut self.code, 6);
            if ui.add(field).submitted(ui) {
                ui.toast_with(Icon::Check, "The code is right");
            }
            ui.caption("Voucher");
            let field = TextField::new("Up to 8 letters and digits", &mut self.voucher);
            let field = field.accept(|c| c.is_ascii_alphanumeric()).max_length(8);
            ui.add(field.icon(Icon::Tag).width(width));
        } else {
            ui.caption("To pay");
            let mut sum = format!("{}", 350 * self.pots + self.tip);
            let field = TextField::new("To pay", &mut sum).read_only().prefix("฿");
            ui.add(field.suffix("with delivery").width(width));
            ui.caption("For the driver");
            ui.row(|ui| {
                ui.add(DragValue::new("Tip", &mut self.tip).range(0..=200).prefix("฿").width(80.0));
                ui.add(Stepper::new("Tip in steps", &mut self.tip, 0..=200).step(10));
            });
        }
    }

    fn packing(&mut self, ui: &mut Ui, first: bool) {
        if first {
            let banner = Banner::success("Thank you for your order").icon(icons::FLOWER);
            banner.text("We pick the plants tomorrow morning.").show(ui);
        } else {
            ui.row(|ui| {
                ui.add(Spinner::new().diameter(18.0).tint(ui.ctx.theme.accent));
                ui.secondary("Looking for a driver");
            });
            ui.add(Progress::new("Packing", 0.4).width(ui.available_width().min(260.0)));
        }
    }
}
