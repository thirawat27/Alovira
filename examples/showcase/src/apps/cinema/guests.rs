//! Who comes often, found with conditions.

use alovira::prelude::*;

const KINDS: [&str; 3] = ["Friend", "Student", "Guest"];
/// Name, kind, visits and what they paid.
const GUESTS: [[&str; 4]; 10] = [
    ["Anong", "Friend", "42", "7,560"],
    ["Bas", "Student", "18", "2,160"],
    ["Chai", "Guest", "2", "360"],
    ["Duangjai", "Friend", "27", "5,940"],
    ["Ekkachai", "Guest", "5", "1,240"],
    ["Fon", "Student", "31", "3,720"],
    ["Gun", "Guest", "1", "180"],
    ["Hathai", "Friend", "64", "14,080"],
    ["Ing", "Student", "9", "1,080"],
    ["Jit", "Guest", "3", "860"],
];

/// The conditions.
pub struct Guests {
    set: FilterSet,
}

impl Default for Guests {
    fn default() -> Self {
        let rule = |field, test, value: &str| FilterRule { field, test, value: value.into() };
        let rules = vec![rule(1, FilterTest::IsNot, "Guest"), rule(2, FilterTest::MoreThan, "20")];
        Self { set: FilterSet { any: false, rules } }
    }
}

impl Guests {
    pub(super) fn ui(&mut self, ui: &mut Ui) {
        ui.heading("Guests");
        ui.secondary("Put conditions together to find who gets a free ticket.");
        Scroll::vertical().fade(8.0, 20.0).show(ui, |ui| {
            let fields = [
                FilterField::text("Name"),
                FilterField::choice("Kind", &KINDS),
                FilterField::number("Visits"),
                FilterField::number("Paid"),
            ];
            ui.add(Filters::new("Guests", &fields, &mut self.set));
            ui.space(6.0);
            let found = GUESTS.iter().filter(|g| self.set.fits(|field| g[field].into()));
            let found: Vec<_> = found.collect();
            ui.strong(&format!("{} of {}", found.len(), GUESTS.len()));
            Masonry::new("Found", 200.0).gap(10.0).show(ui, found.len(), |ui, i| {
                let [name, kind, visits, paid] = found[i];
                ui.card(|ui| {
                    ui.strong(*name);
                    ui.caption(*kind);
                    if *kind == "Friend" {
                        ui.secondary("Gets the news first, and a drink with each film.");
                    }
                    ui.label(&format!("{visits} visits, {paid} ฿"));
                });
            });
            ui.space(30.0);
        });
    }
}
