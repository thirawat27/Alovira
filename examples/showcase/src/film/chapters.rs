//! What happens in the chapters of the long film.

mod apps;
mod charts;
mod pieces;
mod place;
mod work;

use super::reel::Chapter;

macro_rules! chapters {
    ($($module:ident::$name:ident),* $(,)?) => {
        &[$(Chapter { name: stringify!($name), play: $module::$name }),*]
    };
}

pub(super) const CHAPTERS: &[Chapter] = chapters![
    apps::music,
    apps::glass,
    apps::looks,
    apps::everyday,
    work::rows,
    work::moving,
    work::forms,
    work::tables,
    charts::figures,
    charts::maps,
    charts::writing,
    place::time,
    place::counter,
    pieces::assistant,
    pieces::answers,
    pieces::pictures,
    pieces::tools,
    pieces::sheets,
    pieces::past,
    place::everyone,
];
