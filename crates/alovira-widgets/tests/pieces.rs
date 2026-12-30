//! Pages put together from headers, tabs, cards, rows and numbers, and used by a person.

mod common;
mod person;

use std::path::PathBuf;

use alovira_core::context::Command;
use alovira_core::input::{Event, Key};
use alovira_core::paint::Op;
use alovira_core::{Color, Icon, Id, Rect, Ui, rect, vec2};
use alovira_widgets::{
    Accordion, Avatar, AvatarGroup, Breakdown, Carousel, ChatBubble, ChoiceCards, Drawer,
    EmptyState, FileDrop, Heatmap, ListRow, PageHeader, PriceCard, Scroll, Stat, Tabs, Timeline,
    ToggleGroup, Widgets,
};
use common::Sim;

/// Where most pages of these tests are.
const PAGE: Rect = rect(50.0, 40.0, 500.0, 480.0);

fn on_page(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    ui.at(Id::new("page"), PAGE, content);
}

impl<S> Sim<S> {
    fn click_on(&mut self, name: &str) {
        self.click(self.rect(name).center());
    }

    fn keys(&mut self, keys: &[Key]) {
        keys.iter().for_each(|k| self.key(*k));
    }

    /// What a screen reader says after a name.
    fn says(&self, name: &str) -> &str {
        let node = self.find(name).unwrap_or_else(|| panic!("no {name:?}"));
        node.value.as_deref().unwrap_or_default()
    }

    fn draws(&self, text: &str) -> bool {
        let mut draws = self.out.draws.draws.iter();
        draws.any(|d| matches!(&d.op, Op::Text { layout, .. } if layout.text() == text))
    }
}

// ---- From page to page ----

#[test]
fn a_tab_opens_by_a_click_and_by_the_arrows() {
    let mut s = Sim::new((0, 0), |ui, (open, changes)| {
        let tabs = Tabs::new(open).tab("New").count(12).tab("Paid").icon(Icon::Cart).tab("Sent");
        on_page(ui, |ui| *changes += usize::from(ui.add(tabs).changed));
    });
    assert_eq!(s.says("New"), "12");
    s.click_on("Paid");
    assert_eq!(s.state, (1, 1));
    let selected = |s: &Sim<_>| ["New", "Paid", "Sent"].map(|n| s.find(n).unwrap().selected);
    assert_eq!(selected(&s), [Some(false), Some(true), Some(false)]);
    // The first one has the focus after a Tab. Both ends are the end.
    s.keys(&[Key::Tab, Key::Left]);
    assert_eq!(s.state.0, 0);
    s.keys(&[Key::Right, Key::Right, Key::Right, Key::Left]);
    assert_eq!(s.state, (1, 5));
    s.frame([Event::Key(Key::Right), Event::Key(Key::Left), Event::Key(Key::Left)]);
    s.idle(1);
    assert_eq!(s.state.0, 0, "each press of a frame counts");
    s.rests();
}

#[test]
fn many_tabs_scroll_to_the_one_that_opens() {
    let mut s = Sim::new((0, 12), |ui, (open, count)| {
        let tabs = (0..*count).fold(Tabs::new(open), |t, i| t.tab(format!("Page {i}")));
        ui.at(Id::new("narrow"), rect(50.0, 40.0, 260.0, 60.0), |ui| _ = ui.add(tabs));
    });
    let room = rect(49.0, 30.0, 262.0, 80.0);
    assert!(!room.intersects(s.rect("Page 11")));
    s.state.0 = 11;
    s.idle(90);
    assert!(room.contains_rect(s.rect("Page 11")), "{:?}", s.rect("Page 11"));
    s.click_on("Page 10");
    assert_eq!(s.state.0, 10);
    // One that is not there, and no tabs at all.
    for state in [(99, 3), (99, 0)] {
        s.state = state;
        s.rests();
        assert_eq!(s.state, state);
    }
}

#[test]
fn a_header_puts_its_buttons_where_there_is_room() {
    let mut s = Sim::new((700.0, 0), |ui, (width, clicks)| {
        ui.at(Id::new("page"), rect(50.0, 40.0, *width, 400.0), |ui| {
            let head = PageHeader::new("Orders").text("What people bought in this shop.");
            *clicks += u32::from(head.show(ui, |ui| ui.button("Export")).clicked());
            ui.label("Below");
        });
    });
    let words = "What people bought in this shop.";
    let head = s.rect("Orders").union(s.rect(words));
    let button = s.rect("Export");
    assert!(
        (button.max.x - 750.0).abs() < 1.0 && (button.center().y - head.center().y).abs() < 1.0
    );
    s.state.0 = 240.0;
    s.idle(3);
    let (words, button, below) = (s.rect(words), s.rect("Export"), s.rect("Below"));
    assert!(words.max.y < button.min.y && button.max.y < below.min.y);
    assert!((button.min.x - 50.0).abs() < 1.0);
    s.click(button.center());
    assert_eq!(s.state.1, 1);
    s.rests();
    s.state.0 = 700.0;
    s.idle(3);
    assert!(s.rect("Export").min.x > 600.0, "it goes back");
}

struct Album {
    page: usize,
    count: usize,
    likes: u32,
    enabled: bool,
}

fn album(ui: &mut Ui, s: &mut Album) {
    on_page(ui, |ui| {
        ui.enabled(s.enabled, |ui| {
            Carousel::new("Album", &mut s.page, s.count).height(240.0).show(ui, |ui, i| {
                ui.space(100.0);
                ui.row(|ui| {
                    ui.space(200.0);
                    s.likes += u32::from(ui.button(format!("Like {i}")).clicked());
                });
            });
        });
    });
}

const ALBUM: Album = Album { page: 0, count: 4, likes: 0, enabled: true };

#[test]
fn a_carousel_goes_on_by_all_means() {
    let mut s = Sim::new(ALBUM, album);
    assert_eq!(s.says("Album"), "1 / 4");
    assert!(s.find("Previous page").unwrap().disabled);
    s.click_on("Next page");
    assert_eq!(s.state.page, 1);
    // By hand: a pull, a short throw, and one that is too short.
    let from = vec2(400.0, 70.0);
    s.drag(from, from - vec2(320.0, 0.0));
    assert_eq!(s.state.page, 2);
    s.frame([Event::PointerMoved(from)]);
    s.frame([Event::PointerDown]);
    (1..=5).for_each(|i| s.frame([Event::PointerMoved(from + vec2(24.0 * i as f32, 0.0))]));
    s.frame([Event::PointerUp]);
    s.idle(60);
    assert_eq!(s.state.page, 1, "it was thrown");
    s.drag(from, from - vec2(60.0, 0.0));
    s.drag(from, from - vec2(0.0, 60.0));
    assert_eq!(s.state.page, 1);
    // The last of four dots, which are 16 points apart.
    s.click(vec2(PAGE.center().x + 24.0, PAGE.min.y + 253.0));
    assert_eq!(s.state.page, 3);
    assert!(s.find("Next page").unwrap().disabled);
    s.drag(from, from - vec2(320.0, 0.0));
    s.keys(&[Key::Tab, Key::Right]);
    assert_eq!(s.state.page, 3, "that was the last one");
    s.key(Key::Left);
    assert_eq!(s.state.page, 2);
    s.rests();
}

#[test]
fn a_pull_that_begins_on_a_button_is_no_click() {
    let mut s = Sim::new(ALBUM, album);
    let like = s.rect("Like 0").center();
    s.drag(like, like - vec2(280.0, 0.0));
    assert_eq!((s.state.page, s.state.likes), (1, 0));
    assert!(s.find("Like 0").is_none() && s.find("Like 2").is_none(), "one page is there at rest");
    s.click_on("Like 1");
    assert_eq!((s.state.page, s.state.likes), (1, 1));
    s.state.enabled = false;
    s.idle(2);
    s.drag(like, like - vec2(280.0, 0.0));
    assert_eq!(s.state.page, 1);
}

#[test]
fn a_header_and_a_setting_with_nothing_in_them_rest() {
    let mut s =
        Sim::new((), |ui, _| on_page(ui, |ui| PageHeader::new("Projects").show(ui, |_| ())));
    s.rests();
    let mut s = Sim::new((), |ui, _| on_page(ui, |ui| ui.setting("Name", |_| ())));
    s.rests();
}

#[test]
fn a_carousel_shows_the_last_page_that_there_is() {
    let mut s = Sim::new(Album { page: 7, count: 0, ..ALBUM }, album);
    s.rests();
    assert_eq!(s.state.page, 7, "without pages there is nothing to decide");
    s.state.count = 3;
    s.rests();
    assert_eq!((s.state.page, s.says("Album")), (2, "3 / 3"));
    s.state.count = usize::MAX;
    s.rests();
    s.state.count = 1;
    s.rests();
    assert!(s.find("Next page").is_none());
}

#[test]
fn a_carousel_is_never_empty_when_pages_go() {
    let mut s = Sim::new(Album { page: 9, count: 10, ..ALBUM }, album);
    s.state.count = 3;
    s.frame([]);
    assert_eq!(s.says("Album"), "3 / 3");
    assert!(s.find("Like 2").is_some());
}

// ---- What opens ----

#[test]
fn an_accordion_has_one_open_part() {
    let mut s = Sim::new(None, |ui, open| {
        on_page(ui, |ui| {
            Accordion::new(open).show(ui, &["Size", "Color", "Wash"], |ui, i| {
                ui.label(["One fits all", "As shown", "Cold"][i]);
            });
            ui.label("Below");
        });
    });
    let closed = s.rect("Below");
    s.click_on("Color");
    assert_eq!(s.state, Some(1));
    let (inside, next) = (s.rect("As shown"), s.rect("Wash"));
    assert!(s.rect("Color").max.y <= inside.min.y && inside.max.y < next.min.y);
    assert!(s.rect("Below").min.y > closed.min.y + 15.0);
    s.click_on("Wash");
    assert_eq!(s.state, Some(2));
    assert!(s.find("As shown").is_none() && s.find("Cold").is_some());
    s.click_on("Wash");
    assert_eq!((s.state, s.rect("Below")), (None, closed));
    s.keys(&[Key::Tab, Key::Tab]);
    s.key(Key::Space);
    assert!(s.state.is_some());
    s.state = Some(50);
    s.rests();
    assert_eq!(s.rect("Below"), closed);
}

#[test]
fn a_drawer_covers_everything_until_it_is_closed() {
    let mut s = Sim::new((true, false, 0), |ui, (open, on, clicks)| {
        on_page(ui, |ui| *clicks += u32::from(ui.button("Behind").clicked()));
        Drawer::new("Filter", open).width(300.0).show(ui, |ui| ui.checkbox("New only", on));
    });
    s.rests();
    let title = s.rect("Filter");
    assert!(title.min.x > 480.0 && title.max.x < 800.0, "{title:?}");
    s.click_on("New only");
    assert_eq!(s.state, (true, true, 0));
    s.click_on("Behind");
    assert_eq!(s.state, (false, true, 0), "the click only closed it");
    assert!(s.find("Filter").is_none());
    s.rests();
    s.click_on("Behind");
    assert_eq!(s.state.2, 1);
    for close in [|s: &mut Sim<_>| s.key(Key::Escape), |s: &mut Sim<_>| s.click_on("Close")] {
        s.state.0 = true;
        s.idle(60);
        close(&mut s);
        assert!(!s.state.0);
    }
}

#[test]
fn a_drawer_never_leaves_the_window() {
    let mut s = Sim::new(true, |ui, open| {
        _ = Drawer::new("Filter", open).left().width(5000.0).show(ui, |ui| {
            (0..60).for_each(|i| _ = ui.label(format!("Brand {i}")));
        });
    });
    for size in [vec2(320.0, 240.0), vec2(120.0, 90.0), vec2(1.0, 1.0)] {
        s.view.size = size;
        s.idle(60);
        assert!(size.x < 2.0 || s.rect("Close").max.x <= size.x, "{size:?}");
    }
}

// ---- Choices ----

#[test]
fn one_of_some_cards_is_chosen() {
    let mut s = Sim::new(0, |ui, plan| {
        let cards = ChoiceCards::new(plan).card("Small", "Two rooms").icon(Icon::Star).note("฿90");
        let cards = cards.card("Medium", "Four rooms, with a very long story about each of them");
        on_page(ui, |ui| _ = ui.add(cards.card("Large", "").columns(2)));
    });
    assert_eq!((s.says("Small"), s.says("Large")), ("Two rooms, ฿90", ""));
    let [small, medium, large] = ["Small", "Medium", "Large"].map(|n| s.rect(n));
    assert_eq!((small.min.y, small.size()), (medium.min.y, medium.size()));
    assert!(large.min.y > small.max.y && large.min.x == small.min.x);
    s.click(medium.center());
    assert_eq!(s.state, 1);
    let on = |s: &Sim<_>| ["Small", "Medium", "Large"].map(|n| s.find(n).unwrap().toggled);
    assert_eq!(on(&s), [Some(false), Some(true), Some(false)]);
    s.keys(&[Key::Tab, Key::Tab, Key::Tab, Key::Enter]);
    assert_eq!(s.state, 2);
    s.rests();
}

#[test]
fn any_buttons_of_a_group_are_on() {
    const ITEMS: [(Icon, &str); 3] =
        [(Icon::Bolt, "Power"), (Icon::Drop, "Water"), (Icon::Cloud, "Nowhere kept")];
    let mut s = Sim::new([true, false], |ui, on| {
        on_page(ui, |ui| _ = ui.add(ToggleGroup::new(on, &ITEMS)));
    });
    s.click_on("Water");
    assert_eq!(s.state, [true, true]);
    s.click_on("Power");
    assert_eq!(s.state, [false, true]);
    assert_eq!(s.find("Water").unwrap().toggled, Some(true));
    assert!(s.find("Nowhere kept").is_none(), "there is no value for it");
    s.rests();
}

#[test]
fn a_price_card_says_what_is_in_it() {
    let mut s = Sim::new(0, |ui, bought| {
        on_page(ui, |ui| {
            let team = PriceCard::new("Team", "$12").per("a seat").text("For up to ten.");
            let team = team.feature("Backups").missing("Phone support").badge("New");
            *bought += u32::from(ui.add(team.highlighted().action("Buy")).clicked());
            *bought += u32::from(ui.add(PriceCard::new("Free", "$0")).clicked());
        });
    });
    assert!(s.find("$12 a seat").is_some() && s.find("$0").is_some());
    let has = |s: &Sim<_>, name| s.find(name).unwrap().toggled;
    assert_eq!((has(&s, "Backups"), has(&s, "Phone support")), (Some(true), Some(false)));
    s.click_on("Buy");
    s.click_on("Free");
    assert_eq!(s.state, 1);
    s.rests();
}

// ---- Numbers ----

#[test]
fn a_stat_says_all_of_it() {
    let mut s = Sim::new(vec![3.0, 1.0, 4.0], |ui, values| {
        on_page(ui, |ui| {
            let mail = Stat::new("Mail", "318").icon(Icon::Mail).change(-6.04).note("in a week");
            ui.add(mail.less_is_better().values(values));
            ui.row(|ui| {
                ui.add(Stat::new("Calls", "7").change(f32::NEG_INFINITY));
                ui.add(Stat::new("Visits", "0").change(0.02));
            });
        });
    });
    // The small picture of the values has the same name, and comes later.
    assert_eq!(s.says("Mail"), "318 -6% in a week");
    assert_eq!((s.says("Calls"), s.says("Visits")), ("7", "0 0%"));
    assert!(s.rect("Calls").max.x < s.rect("Visits").min.x, "beside each other in a row");
    for values in [vec![], vec![f32::NAN; 3], vec![f32::MIN, f32::MAX, f32::INFINITY]] {
        s.state = values;
        s.rests();
    }
}

#[test]
fn a_breakdown_says_the_shares_and_fades_the_others() {
    let mut s = Sim::new([3.0, 1.0, 0.004], |ui, parts| {
        let trip = Breakdown::new("Trip").part("Bus", parts[0]).part("Food", parts[1]);
        on_page(ui, |ui| _ = ui.add(trip.part("Tips", parts[2]).tint(Color::PINK)));
    });
    assert_eq!(s.says("Trip"), "Bus 75%, Food 25%, Tips <1%");
    let last_bar = |s: &Sim<_>| {
        let mut draws = s.out.draws.draws.iter();
        let bar = s.rect("Trip");
        let is_food = |r: Rect| (r.min.x - bar.min.x - 0.75 * bar.width()).abs() < 1.0;
        draws.find_map(|d| match &d.op {
            Op::Fill { outline, paint, .. } if is_food(outline.rect) => Some(format!("{paint:?}")),
            _ => None,
        })
    };
    let before = last_bar(&s).expect("the part for the food");
    s.frame([Event::PointerMoved(s.rect("Trip").min + vec2(30.0, 5.0))]);
    s.rests();
    assert_ne!(last_bar(&s), Some(before), "the pointer is on the bus");
    for (parts, said) in [
        ([0.0; 3], "Bus 0%, Food 0%, Tips 0%"),
        ([f32::NAN, 2.0, -5.0], "Bus 0%, Food 100%, Tips 0%"),
        ([f32::MAX, f32::MAX, f32::INFINITY], "Bus 50%, Food 50%, Tips 0%"),
    ] {
        s.state = parts;
        s.rests();
        assert_eq!(s.says("Trip"), said);
    }
}

#[test]
fn a_square_says_its_value_to_the_pointer() {
    let mut s = Sim::new(vec![1.5, f32::NAN, 0.5, 4.0], |ui, values| {
        let map = Heatmap::new("Load", values, 2).rows(&["AM", "PM"]).columns(&["Sat", "Sun"]);
        on_page(ui, |ui| _ = ui.add(map.unit(" kW").decimals(1).cell(40.0)));
    });
    assert_eq!(s.says("Load"), "0.5 – 4.0 kW");
    let corner = s.rect("Load").max;
    let point = |s: &mut Sim<_>, from_corner| {
        s.frame([Event::PointerMoved(corner - from_corner)]);
        s.idle(90);
    };
    point(&mut s, vec2(20.0, 20.0));
    assert!(s.draws("PM, Sun: 4.0 kW"));
    point(&mut s, vec2(63.0, 63.0));
    assert!(s.draws("AM, Sat: 1.5 kW"));
    point(&mut s, vec2(20.0, 63.0));
    assert!(!s.out.draws.draws.iter().any(
        |d| matches!(&d.op, Op::Text { layout, .. } if layout.text().contains("AM, Sun")),
    ));
    for values in [vec![], vec![f32::NAN], vec![2.0; 5], vec![f32::MIN, f32::MAX]] {
        s.state = values;
        s.rests();
    }
}

/// A year of minutes in a region that scrolls. Only what can be seen costs time.
#[test]
fn a_huge_heatmap_draws_what_is_in_sight() {
    let values: Vec<f32> = (0..200_000).map(|i| (i % 97) as f32).collect();
    let s = Sim::new(values, |ui, values| {
        on_page(ui, |ui| {
            Scroll::vertical().show(ui, |ui| _ = ui.add(Heatmap::new("Year", values, 10)));
        });
    });
    let count = s.out.draws.draws.len();
    assert!((100..600).contains(&count), "{count}");
}

// ---- Rows ----

#[test]
fn a_row_is_one_thing_to_click() {
    let mut s = Sim::new(None, |ui, chosen| {
        on_page(ui, |ui| {
            for (i, name) in ["Pim", "Lek"].into_iter().enumerate() {
                let row = ListRow::new(name).text("Teacher").detail("Room 4");
                let row = if i == 0 { row.avatar(Avatar::new(name)) } else { row.arrow() };
                if ui.add(row.selected(*chosen == Some(i))).clicked() {
                    *chosen = Some(i);
                }
            }
        });
    });
    assert_eq!(s.says("Pim"), "Teacher, Room 4");
    s.click_on("Lek");
    assert_eq!((s.state, s.find("Lek").unwrap().selected), (Some(1), Some(true)));
    s.keys(&[Key::Tab, Key::Enter]);
    assert_eq!((s.state, s.find("Lek").unwrap().selected), (Some(0), Some(false)));
    s.rests();
}

#[test]
fn a_group_shows_some_faces_and_names_all() {
    let s = Sim::new((), |ui, ()| {
        on_page(ui, |ui| {
            let people = ["Oa Ek", "Bee Ti", "Cat Um", "Dao Yi"];
            ui.add(AvatarGroup::new(people.map(Avatar::new)).most(2).diameter(50.0));
            ui.add(AvatarGroup::new(["Solo"].map(Avatar::new)));
        });
    });
    let group = s.rect("Oa Ek, Bee Ti, Cat Um, Dao Yi");
    assert_eq!(group.size(), vec2(50.0 + 2.0 * 0.84 * 50.0, 50.0), "two and a number");
    assert!(s.draws("+2") && s.draws("BT") && !s.draws("CU"));
    assert_eq!(s.rect("Solo").width(), 32.0);
}

#[test]
fn both_sides_of_a_talk_can_be_told_apart() {
    let mut s = Sim::new("so ".repeat(200), |ui, long| {
        on_page(ui, |ui| {
            ui.add(
                ChatBubble::new("Hungry?").author("Pim").avatar(Avatar::new("Pim")).note("8:01"),
            );
            ui.add(ChatBubble::new("Always").mine().avatar(Avatar::new("Me")));
            ui.add(ChatBubble::new(long.as_str()).mine().tint(Color::BLACK));
        });
    });
    assert_eq!((s.says("Hungry?"), s.says("Always")), ("Pim, 8:01", ""));
    let (theirs, mine, long) = (s.rect("Hungry?"), s.rect("Always"), s.rect(&s.state));
    assert!((theirs.min.x - PAGE.min.x - 38.0).abs() < 1.0, "room for the picture: {theirs:?}");
    assert!((PAGE.max.x - mine.max.x - 38.0).abs() < 1.0, "{mine:?}");
    assert!((long.max.x - PAGE.max.x).abs() < 1.0 && long.width() <= 0.8 * PAGE.width() + 1.0);
    s.rests();
}

#[test]
fn events_and_facts_stand_below_each_other() {
    let mut s = Sim::new((), |ui, ()| {
        on_page(ui, |ui| {
            let parcel = Timeline::new().icon(Icon::Star).event("Left").time("Mon");
            let parcel =
                parcel.text("From the north. ".repeat(9)).event("Arrived").tint(Color::RED);
            ui.add(parcel.icon(Icon::Check));
            ui.facts(&[("Weight", "2 kg".to_owned()), ("Inside", "Mangoes. ".repeat(30))]);
            ui.facts::<&str, &str>(&[]);
            ui.divider("end");
        });
    });
    assert_eq!((s.says("Left").get(..5), s.says("Weight")), (Some("Mon, "), "2 kg"));
    let order = ["Left", "Arrived", "Weight", "Inside", "end"].map(|n| s.rect(n));
    for pair in order.windows(2) {
        assert!(pair[0].max.y <= pair[1].min.y, "{pair:?}");
    }
    assert!(order[3].height() > 2.0 * order[2].height(), "the long one has several lines");
    s.rests();
}

#[test]
fn an_empty_page_has_a_way_out() {
    let mut s = Sim::new(0, |ui, clicks| {
        on_page(ui, |ui| {
            let none = EmptyState::new(Icon::Folder, "No projects").text("Start with a small one.");
            *clicks += u32::from(ui.add(none.action("Start")).clicked());
            *clicks += u32::from(ui.add(EmptyState::new(Icon::Star, "Nothing else")).clicked());
        });
    });
    for name in ["No projects", "Start with a small one.", "Start"] {
        assert!((s.rect(name).center().x - PAGE.center().x).abs() < 1.0, "{name}");
    }
    s.click_on("Start");
    s.click_on("Nothing else");
    assert_eq!(s.state, 1);
    s.rests();
}

// ---- Files, the clipboard and keys ----

#[test]
fn files_land_once_and_only_where_one_can_reach() {
    struct Page {
        files: Vec<PathBuf>,
        clicks: u32,
        asks: bool,
        enabled: bool,
    }
    let page = Page { files: Vec::new(), clicks: 0, asks: false, enabled: true };
    let mut s = Sim::new(page, |ui, s| {
        on_page(ui, |ui| {
            ui.enabled(s.enabled, |ui| {
                let place = FileDrop::new("Your photos").text("or click here").height(150.0);
                s.clicks += u32::from(place.show(ui, &mut s.files).clicked());
            });
        });
        ui.modal("sure", &mut s.asks, 220.0, |ui| ui.label("Are you sure?"));
    });
    let drop = |s: &mut Sim<Page>, names: &[&str]| {
        s.frame(names.iter().map(|n| Event::FileDropped(n.into())));
        s.idle(3);
    };
    drop(&mut s, &["1.jpg", "2.jpg"]);
    assert_eq!(s.state.files, ["1.jpg", "2.jpg"].map(PathBuf::from));
    s.click_on("Your photos");
    s.keys(&[Key::Tab, Key::Space]);
    assert_eq!(s.state.clicks, 2);
    s.rests();
    s.state.enabled = false;
    s.idle(2);
    drop(&mut s, &["3.jpg"]);
    s.state.enabled = true;
    s.idle(2);
    assert_eq!(s.state.files.len(), 2);
    s.state.asks = true;
    s.idle(60);
    drop(&mut s, &["4.jpg"]);
    assert_eq!(s.state.files.len(), 2, "a question lies above it");
}

#[test]
fn a_click_copies_and_says_so_for_a_while() {
    let mut s = Sim::new((), |ui, ()| {
        on_page(ui, |ui| {
            ui.copyable("AB-12");
            ui.keys(&["Shift", "F5"]);
            ui.keys::<&str>(&[]);
        });
    });
    s.frame([Event::PointerMoved(s.rect("Copy AB-12").center())]);
    s.frame([Event::PointerDown]);
    s.frame([Event::PointerUp]);
    assert_eq!(s.out.commands, [Command::Copy("AB-12".into())]);
    assert_eq!(s.says("Copy AB-12"), "Copied");
    s.rests();
    assert_eq!(s.says("Copy AB-12"), "");
    assert!(s.find("Shift + F5").is_some());
}

/// Every piece, with one text for all that can be written on it.
fn all_pieces(ui: &mut Ui, t: &str) {
    let (mut at, mut on, mut open) = (0, [false, true], Some(1));
    ui.add(Tabs::new(&mut at).tab(t).count(0).tab(t).icon(Icon::Star).count(usize::MAX));
    PageHeader::new(t).text(t).show(ui, |ui| _ = ui.button(t));
    Carousel::new(t, &mut at, 30).height(f32::NAN).show(ui, |ui, _| _ = ui.label(t));
    Accordion::new(&mut open).show(ui, &[t, t], |ui, _| _ = ui.label(t));
    ui.add(ChoiceCards::new(&mut at).card(t, t).icon(Icon::Star).note(t).card(t, "").columns(0));
    ui.add(ToggleGroup::new(&mut on, &[(Icon::Star, t), (Icon::Sun, t)]));
    let price = PriceCard::new(t, t).per(t).text(t).feature(t).missing(t).badge(t).action(t);
    ui.add(price.highlighted());
    ui.add(Stat::new(t, t).change(f32::MIN).note(t).icon(Icon::Star).values(&[f32::NAN, 1.0]));
    ui.add(Breakdown::new(t).part(t, f32::MAX).part(t, 1.0).height(f32::INFINITY));
    ui.add(Heatmap::new(t, &[1.0; 9], usize::MAX).rows(&[t; 3]).columns(&[t; 3]).unit(t));
    ui.add(Heatmap::new(t, &[1.0; 9], 0).rows(&[t; 3]).cell(f32::NAN).decimals(200));
    ui.add(ListRow::new(t).text(t).detail(t).avatar(Avatar::new(t)).arrow().selected(true));
    ui.add(AvatarGroup::new([t; 5].map(Avatar::new)).most(0).diameter(f32::NAN));
    ui.add(ChatBubble::new(t).author(t).note(t).avatar(Avatar::new(t)).mine());
    ui.add(Timeline::new().event(t).text(t).time(t).event(t).icon(Icon::Star).tint(Color::RED));
    ui.add(EmptyState::new(Icon::Star, t).text(t).action(t));
    FileDrop::new(t).text(t).height(-9.0).show(ui, &mut Vec::new());
    ui.facts(&[(t, t), (t, t)]);
    ui.copyable(t);
    ui.keys(&[t, t]);
    ui.divider(t);
}

#[test]
fn every_piece_stands_any_text_in_any_room() {
    let long = "ยาวมากจนไม่มีที่ว่าง ".repeat(25);
    for text in ["", "Aa", "\r\n\t", "\u{202e}שלום\u{2029}é 👨‍👩‍👧", &long] {
        let mut s = Sim::new((0.0, text.to_owned()), |ui, (width, text)| {
            ui.at(Id::new("page"), rect(10.0, 10.0, *width, 300.0), |ui| {
                all_pieces(ui, text);
                ui.keyed("row", |ui| ui.row(|ui| all_pieces(ui, text)));
                ui.keyed("scroll", |ui| ui.scroll(|ui| all_pieces(ui, text)));
            });
        });
        for width in [0.0, 0.5, 33.0, 150.0, 780.0] {
            s.state.0 = width;
            s.idle(3);
            for d in &s.out.draws.draws {
                let r = d.reach();
                assert!(!r.min.x.is_nan() && !r.max.y.is_nan(), "{text:?} in {width}: {:?}", d.op);
            }
        }
    }
}

#[test]
fn the_line_around_a_price_card_has_its_corners() {
    use alovira_core::{Part, PartLook, Vec2};
    let mut s = Sim::new((), |ui, ()| {
        on_page(ui, |ui| _ = ui.add(PriceCard::new("Team", "$12").highlighted()));
    });
    s.ctx.theme.parts = s.ctx.theme.parts.with(Part::Card, PartLook::USUAL.round(0.25));
    s.idle(3);
    let line = s.out.draws.draws.iter().find_map(|d| match &d.op {
        Op::Stroke { outline, width: 2.0, .. } => Some(outline),
        _ => None,
    });
    let theme = &s.ctx.theme;
    let line = line.expect("a line");
    assert_eq!(line.corners, theme.corners_of(Part::Card, 20.0, Vec2::splat(300.0)));
}
