//! Reads documents and maps like a person would.

mod common;
mod person;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use alovira_core::input::{Event, Key, Modifiers, Pinch};
use alovira_core::paint::Op;
use alovira_core::{Color, Context, Id, ImageId, Ui, Vec2, rect, vec2};
use alovira_widgets::{Map, MapPlace, MapTiles, MapView, PageView, Pages};
use common::Sim;

fn images<S>(s: &Sim<S>) -> usize {
    s.out.draws.draws.iter().filter(|d| matches!(d.op, Op::Image { .. })).count()
}

/// Runs frames until something is so, or fails after some seconds.
fn wait<S>(s: &mut Sim<S>, done: impl Fn(&Sim<S>) -> bool) {
    let begin = Instant::now();
    while !done(s) {
        assert!(begin.elapsed() < Duration::from_secs(20), "it takes too long");
        std::thread::sleep(Duration::from_millis(5));
        s.frame([]);
    }
}

#[derive(Default)]
struct Book {
    asked: Vec<(usize, u32)>,
    count: usize,
}

impl Pages for Book {
    fn count(&self) -> usize {
        self.count
    }

    fn size(&self, page: usize) -> Vec2 {
        if page == 1 { vec2(800.0, 400.0) } else { vec2(400.0, 600.0) }
    }

    fn picture(&mut self, _: &mut Context, page: usize, width: u32) -> Option<ImageId> {
        self.asked.push((page, width));
        None
    }
}

fn book(count: usize) -> Sim<Book> {
    Sim::new(Book { count, ..Book::default() }, |ui: &mut Ui, book| {
        ui.at(Id::new("at"), rect(20.0, 20.0, 600.0, 500.0), |ui| {
            book.asked.clear();
            ui.add(PageView::new("Manual", book));
        });
    })
}

/// The number of the page in the bar.
fn number(s: &Sim<Book>) -> String {
    let texts = s.out.draws.draws.iter().filter_map(|d| match &d.op {
        Op::Text { layout, .. } => Some(layout.text().to_owned()),
        _ => None,
    });
    texts.into_iter().find(|t| t.contains(" / ")).expect("a number")
}

#[test]
fn pages_are_turned() {
    let mut s = book(500);
    assert_eq!(number(&s), "1 / 500");
    assert!(s.state.asked.len() < 5, "only what is seen: {:?}", s.state.asked);
    s.click(s.rect("Next page").center());
    assert_eq!(number(&s), "2 / 500");
    s.click(s.rect("Manual").center());
    s.key(Key::End);
    assert_eq!(number(&s), "500 / 500");
    assert!(s.state.asked.iter().any(|a| a.0 == 499));
    s.key(Key::Home);
    s.key(Key::PageDown);
    assert_eq!(number(&s), "2 / 500");
    s.rests();
}

#[test]
fn pages_are_zoomed_at_the_pointer() {
    let mut s = book(20);
    s.click(s.rect("Manual").center());
    let before = s.rect("Page 1");
    let at = vec2(300.0, 300.0);
    let part = (at - before.min) / before.width();
    s.frame([Event::Pinch(Pinch { center: at, scale: 2.0, moved: Vec2::ZERO })]);
    s.idle(30);
    let now = s.rect("Page 1");
    assert!((now.width() - 2.0 * before.width()).abs() < 2.0);
    assert!((now.min + part * now.width() - at).length() < 3.0, "{now:?}");
    assert!(s.state.asked.contains(&(0, now.width().round() as u32)));
    s.click(s.rect("Show all").center());
    assert!((s.rect("Page 1").width() - before.width()).abs() < 1.0);
    // Ctrl and the wheel do the same.
    s.frame([Event::PointerMoved(at)]);
    let ctrl = Modifiers { ctrl: true, command: true, ..Modifiers::default() };
    s.frame([Event::Modifiers(ctrl)]);
    s.frame([Event::Scroll(vec2(0.0, 100.0))]);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.idle(30);
    assert!(s.rect("Page 1").width() > 1.2 * before.width());
    s.rests();
}

#[test]
fn a_document_may_be_empty() {
    let mut s = book(0);
    assert_eq!(number(&s), "0 / 0");
    s.click(s.rect("Manual").center());
    s.key(Key::PageDown);
    s.key(Key::End);
    s.rests();
}

struct Trip {
    view: MapView,
    tiles: MapTiles,
    clicks: u32,
}

const BANGKOK: MapPlace = MapPlace::new(13.7563, 100.5018);

fn trip(tiles: MapTiles) -> Sim<Trip> {
    let trip = Trip { view: MapView::new(BANGKOK, 10.0), tiles, clicks: 0 };
    Sim::new(trip, |ui: &mut Ui, t| {
        ui.at(Id::new("at"), rect(20.0, 20.0, 600.0, 400.0), |ui| {
            let map = Map::new("City", &mut t.view, &mut t.tiles).height(400.0).credit("Me");
            map.show(ui, |map| {
                map.line(&[BANGKOK, MapPlace::new(14.0, 101.0)], 3.0, Color::BLUE);
                t.clicks += u32::from(map.pin("Office", BANGKOK).clicked);
            });
        });
    })
}

fn gray() -> MapTiles {
    MapTiles::new(|_| Some((1, 1, vec![128, 128, 128, 255])))
}

#[test]
fn a_map_loads_what_is_seen() {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let log = asked.clone();
    let mut s = trip(MapTiles::new(move |tile| {
        log.lock().expect("no panic").push(tile);
        Some((1, 1, vec![128, 128, 128, 255]))
    }));
    wait(&mut s, |s| images(s) >= 6 && !s.state.tiles.is_busy());
    s.rests();
    let asked = asked.lock().expect("no panic");
    assert!(asked.len() < 20 && asked.iter().all(|t| t.zoom == 10));
}

#[test]
fn a_map_is_moved_and_zoomed() {
    let mut s = trip(gray());
    let middle = vec2(320.0, 220.0);
    let far = |s: &Sim<Trip>| s.state.view.center.meters_to(BANGKOK);
    s.drag(middle + vec2(80.0, 50.0), middle + vec2(-20.0, 50.0));
    assert!((10_000.0..20_000.0).contains(&far(&s)), "{}", far(&s));
    s.drag(middle + vec2(-20.0, 50.0), middle + vec2(80.0, 50.0));
    assert!(far(&s) < 10.0, "{}", far(&s));
    s.click(s.rect("Zoom in").center());
    assert!((s.state.view.zoom - 11.0).abs() < 1e-6);
    s.frame([Event::PointerMoved(middle)]);
    s.frame([Event::Scroll(vec2(0.0, 240.0))]);
    assert!((s.state.view.zoom - 12.0).abs() < 1e-3 && far(&s) < 10.0);
    // The keys, after a click on it.
    s.click(middle + vec2(100.0, 100.0));
    s.frame([Event::Text("--".into())]);
    s.key(Key::Up);
    assert!((s.state.view.zoom - 10.0).abs() < 1e-3);
    assert!(s.state.view.center.latitude > BANGKOK.latitude);
    // A pin is clicked through none of this.
    s.state.view = MapView::new(BANGKOK, 10.0);
    s.idle(2);
    s.click(s.rect("Office").center());
    assert_eq!(s.state.clicks, 1);
}

#[test]
fn a_map_shows_nothing_beside_the_earth() {
    struct World(MapView, MapTiles, f32);
    let mut s =
        Sim::new(World(MapView::new(MapPlace::new(10.0, 20.0), 0.0), gray(), 0.0), |ui, w| {
            let north = MapPlace::new(85.051, 0.0);
            w.2 = Map::new("World", &mut w.0, &mut w.1).height(400.0).show(ui, |m| m.at(north).y);
        });
    let area = s.rect("World");
    // The middle stays where it is when it cannot become smaller.
    s.frame([Event::PointerMoved(vec2(area.min.x + 20.0, area.center().y))]);
    let before = s.state.0;
    for _ in 0..10 {
        s.frame([Event::Scroll(vec2(0.0, -120.0))]);
        s.idle(2);
    }
    assert!((s.state.0.center.longitude - before.center.longitude).abs() < 0.01, "{:?}", s.state.0);
    s.state.0 = MapView::new(MapPlace::new(10.0, 20.0), 2.0);
    s.idle(2);
    s.frame([Event::PointerMoved(area.center()), Event::PointerDown]);
    for i in 1..40 {
        s.frame([Event::PointerMoved(area.center() + vec2(0.0, 25.0 * i as f32))]);
        assert!(s.state.2 <= area.min.y + 0.5, "{} is below {}", s.state.2, area.min.y);
    }
}

#[test]
fn a_map_takes_what_does_not_work() {
    let tries = Arc::new(AtomicUsize::new(0));
    let count = tries.clone();
    let mut s = trip(MapTiles::new(move |tile| {
        count.fetch_add(1, Ordering::Relaxed);
        match tile.x % 3 {
            0 => None,
            1 => Some((9, 9, vec![1, 2, 3])),
            _ => panic!("a loader of the program may do this"),
        }
    }));
    wait(&mut s, |s| !s.state.tiles.is_busy());
    let before = tries.load(Ordering::Relaxed);
    assert!(before > 5);
    s.idle(30);
    assert_eq!(tries.load(Ordering::Relaxed), before, "not again and again");
    // After some seconds it tries again.
    s.idle(60 * 16);
    wait(&mut s, |s| !s.state.tiles.is_busy());
    assert!(tries.load(Ordering::Relaxed) > before);
    assert_eq!(images(&s), 0);
}

#[cfg(feature = "pdf")]
mod pdf {
    use alovira_widgets::{PdfFile, PdfProblem};

    use super::*;

    /// A small file with two pages, of which the second one has a black square.
    fn file() -> Vec<u8> {
        let square = "0 g 50 50 100 100 re f";
        let parts = [
            "<</Type/Catalog/Pages 2 0 R>>".to_owned(),
            "<</Type/Pages/Kids[3 0 R 4 0 R]/Count 2/MediaBox[0 0 200 300]>>".to_owned(),
            "<</Type/Page/Parent 2 0 R>>".to_owned(),
            "<</Type/Page/Parent 2 0 R/Contents 5 0 R>>".to_owned(),
            format!("<</Length {}>>stream\n{square}\nendstream", square.len()),
        ];
        let mut all = String::from("%PDF-1.4\n");
        let mut places = Vec::new();
        for (i, part) in parts.iter().enumerate() {
            places.push(all.len());
            all += &format!("{} 0 obj{part}endobj\n", i + 1);
        }
        let start = all.len();
        all += "xref\n0 6\n0000000000 65535 f \n";
        places.iter().for_each(|p| all += &format!("{p:010} 00000 n \n"));
        all += &format!("trailer<</Size 6/Root 1 0 R>>\nstartxref\n{start}\n%%EOF");
        all.into_bytes()
    }

    #[test]
    fn a_pdf_file_is_shown() {
        let file = PdfFile::new(file()).expect("a file");
        assert_eq!((file.count(), file.size(1)), (2, vec2(200.0, 300.0)));
        let mut s = Sim::new(file, |ui: &mut Ui, file| {
            ui.at(Id::new("at"), rect(20.0, 20.0, 300.0, 500.0), |ui| {
                ui.add(PageView::new("Manual", file));
            });
        });
        wait(&mut s, |s| images(s) == 2 && !s.state.is_busy());
        s.rests();
        s.state.images_lost(&mut s.ctx);
        s.idle(1);
        wait(&mut s, |s| images(s) == 2 && !s.state.is_busy());
    }

    #[test]
    fn broken_files_are_told_apart() {
        for odd in [vec![], b"hello".to_vec(), vec![0; 5000]] {
            assert_eq!(PdfFile::new(odd).err(), Some(PdfProblem::Broken));
        }
        // Cut off anywhere it opens or fails, but never ends the program.
        let whole = file();
        for end in 0..whole.len() {
            if let Ok(file) = PdfFile::new(whole[..end].to_vec()) {
                assert!(file.count() > 0);
            }
        }
    }
}

struct Slides;

impl Pages for Slides {
    fn count(&self) -> usize {
        20
    }

    fn size(&self, _: usize) -> Vec2 {
        vec2(1600.0, 400.0)
    }

    fn picture(&mut self, _: &mut Context, _: usize, _: u32) -> Option<ImageId> {
        None
    }
}

#[test]
fn short_pages_are_turned_one_by_one() {
    let mut s = Sim::new(Slides, |ui, slides| {
        ui.at(Id::new("at"), rect(20.0, 20.0, 600.0, 500.0), |ui| {
            ui.add(PageView::new("Manual", slides));
        });
    });
    let top = s.rect("Page 1").min.y;
    s.click(s.rect("Manual").center());
    let mut at = |key, page: &str| {
        s.key(key);
        let y = s.rect(page).min.y;
        assert!((y - top).abs() < 1.0, "{page} is at {y} and not at {top}");
    };
    at(Key::PageDown, "Page 2");
    at(Key::PageDown, "Page 3");
    at(Key::PageUp, "Page 2");
    at(Key::PageUp, "Page 1");
    // At the end several of them are seen, and the last ones cannot go to the top.
    s.key(Key::End);
    let first = |s: &Sim<Slides>| {
        let seen =
            |n: &usize| s.find(&format!("Page {n}")).is_some_and(|p| p.rect.min.y > top - 1.0);
        (1..=20).find(seen).expect("a page")
    };
    let last = first(&s);
    s.key(Key::PageUp);
    assert_eq!(first(&s), last - 1);
}
