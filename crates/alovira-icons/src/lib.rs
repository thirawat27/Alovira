//! Icons for the [Alovira](https://docs.rs/alovira) UI framework.
//!
//! Each is a constant that goes wherever a built in icon goes. Programs only hold those they use.
//!
//! ```
//! use alovira_core::Icon;
//!
//! const SAVE: Icon = alovira_icons::DOCUMENT_CHECK;
//! assert_eq!(SAVE.label(), "Document, done");
//! ```
//!
//! [A picture](https://github.com/thirawat27/Alovira/blob/main/assets/pictures/all-icons.png) shows
//! all of them with their names. The names follow these rules:
//!
//! - `BELL_SOLID` is the filled form of `BELL`, and `STAR_LINE` the outline of the full `STAR`.
//! - `CIRCLE_PLUS`, `SQUARE_PLUS`, `CIRCLE_PLUS_SOLID` and `SQUARE_PLUS_SOLID` have a frame.
//! - `DOCUMENT_PLUS` has a small mark in its corner. The marks are `PLUS`, `MINUS`, `CLOSE`,
//!   `CHECK`, `UPLOAD`, `DOWNLOAD`, `SHARE`, `ALERT`, `CLOCK`, `SEARCH`, `HEART` and `STAR`.
//! - `BELL_OFF` is crossed out.

#[rustfmt::skip]
mod list;

pub use list::*;

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn there_are_more_than_a_thousand() {
        assert!(ALL.len() >= 1024, "{}", ALL.len());
    }

    #[test]
    fn every_icon_draws_inside_its_square() {
        const SIDE: usize = 48;
        for (name, icon) in ALL {
            // Paths with mistakes panic here.
            let px = icon.rasterize(SIDE as u32);
            let covered = px.iter().filter(|v| **v > 128).count();
            assert!(covered > 40 && covered < 1800, "{name} covers {covered}");
            for i in 0..SIDE {
                let sides = [i, (SIDE - 1) * SIDE + i, i * SIDE, i * SIDE + SIDE - 1];
                assert!(sides.iter().all(|at| px[*at] == 0), "{name} touches the edge");
            }
            assert!(!icon.label().is_empty(), "{name}");
        }
    }

    #[test]
    fn no_two_icons_look_the_same() {
        let mut seen = HashMap::new();
        for (name, icon) in ALL {
            if let Some(other) = seen.insert(icon.rasterize(48), name) {
                panic!("{name} looks like {other}");
            }
        }
    }
}
