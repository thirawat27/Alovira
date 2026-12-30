//! Looks for what cannot be read or hit on any page.

use std::collections::HashMap;
use std::mem::discriminant;
use std::path::Path;

use alovira::{Finding, Flaw, ScreenCheck};

use crate::capture::{Result, Studio, pages};

/// What may end in dots, with the page: the beginning of a message, whose rest is one click away, and
/// names of records, which nobody translates.
const MAY_BE_SHORTENED: [&str; 2] = ["Messages", "Music"];

/// Prints what is wrong on every page, or on the one with this name. What several pages share, such as the
/// dock, is named once. Fails when there is something.
pub fn run(only: Option<&str>) -> Result {
    let mut s = Studio::new((760, 600, 1.0), Path::new("."))?;
    // Where each was seen first, and how often it came again.
    let mut found: Vec<(&str, Finding, usize)> = Vec::new();
    let mut places = HashMap::new();
    for (page, wallpaper) in pages().filter(|p| only.is_none_or(|o| o == p.0)) {
        for (look, dark) in [(1, false), (2, true)] {
            s.app.appearance = look;
            s.open(page, wallpaper)?;
            let check = ScreenCheck::new().sizes([(760, 600), (1180, 800)]).dark([dark]);
            for finding in check.run_in(&mut s.h, &mut s.app) {
                if finding.flaw == Flaw::Shortened && MAY_BE_SHORTENED.contains(&page) {
                    continue;
                }
                let key = (discriminant(&finding.flaw), finding.what.clone());
                let at = *places.entry(key).or_insert(found.len());
                match found.get_mut(at) {
                    Some(same) => same.2 += 1,
                    None => found.push((page, finding, 0)),
                }
            }
        }
    }
    for (page, finding, again) in &found {
        let more = if *again > 0 { format!(", and {again} times more") } else { String::new() };
        println!("{page}: {finding}{more}");
    }
    if !found.is_empty() {
        return Err(format!("{} found", found.len()).into());
    }
    println!("Everything can be read and hit.");
    Ok(())
}
