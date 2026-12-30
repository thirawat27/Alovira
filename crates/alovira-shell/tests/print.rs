//! Draws pages for paper.
#![cfg(feature = "print")]

use alovira_shell::{Paper, Print};
use alovira_widgets::{Pages, Widgets};

#[test]
fn a_document_has_its_pages() {
    let mut seen = Vec::new();
    let print = Print::new("รายงาน").paper(Paper::A5.landscape()).dots(72.0);
    let out = print.pages(3, |ui, page| {
        seen.push(page);
        assert!((ui.available_width() - 657.6).abs() < 1.0, "{}", ui.available_width());
        ui.heading(format!("Page {page}"));
        ui.spinner();
    });
    let out = out.expect("a graphics card");
    seen.dedup();
    assert_eq!((out.count(), seen), (3, vec![0, 1, 2]));
    let size = out.size(0);
    assert!((size.x - 595.3).abs() < 0.1 && (size.y - 419.5).abs() < 0.1, "{size:?}");
    let file = out.to_pdf();
    assert!(file.starts_with(b"%PDF-1.7") && file.ends_with(b"%%EOF\n"));
    assert!(file.len() < 300_000, "{}", file.len());
    let none = Print::new("").pages(0, |_, _| unreachable!()).expect("nothing to draw");
    assert_eq!(none.count(), 0);
}

/// No graphics card has pictures that are 47244 pixels wide.
#[test]
fn a_page_that_is_too_large_for_the_card_is_all_there() {
    let paper = Paper::new(2000.0, 20.0);
    let mut wide = 0.0;
    let print = Print::new("Banner").paper(paper).margin(0.0).dots(600.0);
    let out = print.pages(1, |ui, _| {
        assert!(ui.ctx.screen().width() + 1.0 > ui.area().width(), "{:?}", ui.ctx.screen());
        wide = ui.area().width();
    });
    let out = out.expect("a graphics card");
    assert!((wide - 2000.0 / 25.4 * 96.0).abs() < 1.0, "{wide}");
    assert!((out.size(0).x - 5669.3).abs() < 0.5, "{:?}", out.size(0));
}
