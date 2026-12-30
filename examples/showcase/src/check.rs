//! Looks for what cannot be read or hit on any page.

use std::path::Path;

use alovira::ScreenCheck;

use crate::capture::{Result, Studio, pages};

/// Prints what is wrong on every page, or on the one with this name.
pub fn run(only: Option<&str>) -> Result {
    let mut s = Studio::new((1770, 1200, 1.5), Path::new("."))?;
    let mut count = 0;
    for (page, wallpaper) in pages().filter(|p| only.is_none_or(|o| o == p.0)) {
        for (look, dark) in [(1, false), (2, true)] {
            s.app.appearance = look;
            s.open(page, wallpaper)?;
            let check = ScreenCheck::new().sizes([(760, 600), (1180, 800)]).dark([dark]);
            for finding in check.run_in(&mut s.h, &mut s.app) {
                println!("{page}: {finding}");
                count += 1;
            }
        }
    }
    println!("{count} found");
    Ok(())
}
