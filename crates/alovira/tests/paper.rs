//! What is printed can be read again.
#![cfg(all(feature = "print", feature = "pdf"))]

use alovira::prelude::*;
use alovira::{Pages, PdfFile, Print};

#[test]
fn a_printed_document_is_a_pdf_file() {
    let print = Print::new("รายงาน ๒๕๖๙").dots(100.0);
    let out = print.pages(2, |ui, page| {
        ui.heading(format!("รายงานหน้า {}", page + 1));
        ui.label("ข้อความยาวที่ต้องตัดบรรทัดให้ถูกต้องตามคำในภาษาไทย ".repeat(12));
    });
    let out = out.expect("a graphics card");
    let file = PdfFile::new(out.to_pdf()).expect("a file");
    assert_eq!(file.count(), 2);
    let (a, b) = (file.size(1), out.size(1));
    assert!((a.x - b.x).abs() < 0.01 && (a.y - b.y).abs() < 0.01, "{a:?} {b:?}");
    if let Some(folder) = std::env::var_os("ALOVIRA_PAPER") {
        out.save(std::path::Path::new(&folder).join("paper.pdf")).expect("a file");
    }
}
