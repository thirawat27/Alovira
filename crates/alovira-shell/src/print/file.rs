//! Writes PDF files with a picture on each page.

use std::fmt::Write as _;

use alovira_core::Vec2;

use super::Sheet;

/// Objects of a file, and where they begin.
struct Objects {
    bytes: Vec<u8>,
    places: Vec<usize>,
}

impl Objects {
    fn add(&mut self, words: &str, stream: Option<&[u8]>) {
        self.places.push(self.bytes.len());
        self.bytes.extend(format!("{} 0 obj\n{words}\n", self.places.len()).bytes());
        if let Some(stream) = stream {
            self.bytes.extend(b"stream\n");
            self.bytes.extend(stream);
            self.bytes.extend(b"\nendstream\n");
        }
        self.bytes.extend(b"endobj\n");
    }
}

/// A text in any script, written so that nothing in it can mean something in the file.
fn text(text: &str) -> String {
    let mut out = String::from("<FEFF");
    text.encode_utf16().for_each(|u| _ = write!(out, "{u:04X}"));
    out + ">"
}

pub(super) fn write(title: &str, size: Vec2, sheets: &[Sheet]) -> Vec<u8> {
    let mut o = Objects { bytes: b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n".to_vec(), places: Vec::new() };
    // Three objects for the whole, and then three for each page.
    let first = 4;
    let pages: Vec<String> = (0..sheets.len()).map(|i| format!("{} 0 R", first + 3 * i)).collect();
    o.add("<</Type/Catalog/Pages 2 0 R/ViewerPreferences<</DisplayDocTitle true>>>>", None);
    let (count, pages) = (sheets.len(), pages.join(" "));
    o.add(&format!("<</Type/Pages/Count {count}/Kids[{pages}]>>"), None);
    o.add(&format!("<</Title{}/Producer(Alovira)>>", text(title)), None);
    let (w, h) = (size.x, size.y);
    for (i, sheet) in sheets.iter().enumerate() {
        let at = first + 3 * i;
        let (content, image) = (at + 1, at + 2);
        o.add(
            &format!(
                "<</Type/Page/Parent 2 0 R/MediaBox[0 0 {w:.3} {h:.3}]/Contents {content} 0 R\
                 /Resources<</XObject<</P {image} 0 R>>>>>>"
            ),
            None,
        );
        let draw = format!("q {w:.3} 0 0 {h:.3} 0 0 cm /P Do Q");
        o.add(&format!("<</Length {}>>", draw.len()), Some(draw.as_bytes()));
        o.add(
            &format!(
                "<</Type/XObject/Subtype/Image/Width {}/Height {}/ColorSpace/DeviceRGB\
                 /BitsPerComponent 8/Filter/FlateDecode/Length {}>>",
                sheet.width,
                sheet.height,
                sheet.packed.len()
            ),
            Some(&sheet.packed),
        );
    }
    let start = o.bytes.len();
    let count = o.places.len() + 1;
    let mut end = format!("xref\n0 {count}\n0000000000 65535 f \n");
    o.places.iter().for_each(|p| _ = writeln!(end, "{p:010} 00000 n "));
    _ = write!(
        end,
        "trailer\n<</Size {count}/Root 1 0 R/Info 3 0 R>>\nstartxref\n{start}\n%%EOF\n"
    );
    o.bytes.extend(end.bytes());
    o.bytes
}

#[cfg(test)]
mod tests {
    use super::*;
    use alovira_core::vec2;

    #[test]
    fn every_object_is_where_the_table_says() {
        let sheets = [Sheet::new(1, 1, &[9; 4]), Sheet::new(2, 1, &[9; 8])];
        let file = write("ก (x) >>", vec2(595.0, 842.0), &sheets);
        let find = |what: &[u8]| file.windows(what.len()).rposition(|w| w == what);
        let table = find(b"\nxref\n").expect("a table") + 1;
        assert_eq!(find(format!("startxref\n{table}\n").as_bytes()).map(|_| ()), Some(()));
        let rows = String::from_utf8(file[table..].to_vec()).expect("only letters");
        let places = rows.lines().filter(|l| l.ends_with(" n ")).map(|l| l[..10].parse());
        let places: Vec<usize> = places.collect::<Result<_, _>>().expect("numbers");
        assert_eq!(places.len(), 9);
        for (i, at) in places.iter().enumerate() {
            assert!(file[*at..].starts_with(format!("{} 0 obj\n", i + 1).as_bytes()));
        }
        assert!(find(b"<FEFF0E010020002800780029").is_some());
    }
}
