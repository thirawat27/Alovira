//! Fields below the titles of a grid that hide rows, and what is written into them.

use alovira_core::{Id, Rect, Ui};

use super::DataGrid;
use super::column::Places;
use crate::field::TextField;
use crate::util::Text;

/// The number in a text such as `1,250.50 USD`.
fn number(text: &str) -> Option<f64> {
    let digits = |c: &char| c.is_ascii_digit() || matches!(c, '.' | '-');
    let start = text.find(|c: char| digits(&c))?;
    let part = text[start..].chars().filter(|c| *c != ',').take_while(digits);
    part.collect::<String>().parse().ok()
}

/// Whether a text fits what was written into a filter.
fn fits(filter: &str, text: &str) -> bool {
    let filter = filter.trim();
    if let Some((from, to)) = filter.split_once("..")
        && let (Ok(from), Ok(to)) = (from.trim().parse::<f64>(), to.trim().parse::<f64>())
    {
        return number(text).is_some_and(|n| (from..=to).contains(&n));
    }
    type Test = fn(f64, f64) -> bool;
    let signs: [(&str, Test); 5] = [
        (">=", |a, b| a >= b),
        ("<=", |a, b| a <= b),
        (">", |a, b| a > b),
        ("<", |a, b| a < b),
        ("=", |a, b| a == b),
    ];
    for (sign, test) in signs {
        let Some(rest) = filter.strip_prefix(sign) else { continue };
        let rest = rest.trim();
        if let Ok(than) = rest.parse::<f64>() {
            return number(text).is_some_and(|n| test(n, than));
        }
        if sign == "=" {
            return text.trim().to_lowercase() == rest.to_lowercase();
        }
    }
    text.to_lowercase().contains(&filter.to_lowercase())
}

impl DataGrid<'_> {
    /// Whether a row fits all filters, see [`DataGrid::filters`]. `text` tells what is in a column
    /// of the row.
    ///
    /// Large and small letters are the same. With numbers a filter can also be `>10`, `<=2.5`,
    /// `=7` or `10..20`.
    ///
    /// ```
    /// use alovira_widgets::DataGrid;
    ///
    /// let row = ["Rice", "1,250.50 USD"];
    /// let fits = |filters: [&str; 2]| DataGrid::fits(&filters, |column| row[column].into());
    /// assert!(fits(["", ""]) && fits(["ric", ">1000"]) && !fits(["", "0..500"]));
    /// ```
    pub fn fits<'t, S: AsRef<str>>(filters: &[S], text: impl Fn(usize) -> Text<'t>) -> bool {
        let filters = filters.iter().map(AsRef::as_ref).enumerate();
        filters.filter(|(_, f)| !f.trim().is_empty()).all(|(i, f)| fits(f, &text(i)))
    }

    /// Whether there are fields to filter with.
    pub(super) fn has_filters(&self) -> bool {
        self.filters.is_some() && self.columns.iter().any(|c| c.filterable)
    }

    /// Shows the fields. Returns whether one of them changed.
    pub(super) fn show_filters(
        &mut self,
        ui: &mut Ui,
        id: Id,
        area: Rect,
        places: &Places,
        shown: f32,
    ) -> bool {
        let slide = self.slide(places, area.width());
        let hint = ui.ctx.theme.words.filter;
        let columns = self.columns;
        let Some(filters) = self.filters.as_deref_mut().filter(|_| !area.is_empty()) else {
            return false;
        };
        filters.resize(columns.len(), String::new());
        let usual = std::mem::replace(&mut ui.ctx.theme.control_height, area.height() - 8.0);
        let mut changed = false;
        for (i, (column, filter)) in columns.iter().zip(filters).enumerate() {
            if !column.filterable {
                continue;
            }
            let place = slide.title(area, places, i, shown).expand2((-4.0, -4.0).into());
            ui.clipped(slide.room(area, i), |ui| {
                ui.at(id.with(("filter", i)), place, |ui| {
                    let name = format!("{hint}, {}", column.title);
                    let field = TextField::new(hint, filter).name(name).width(place.width());
                    changed |= ui.add(field).changed();
                });
            });
        }
        ui.ctx.theme.control_height = usual;
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_found_in_texts() {
        assert_eq!(number("1,250.50 USD"), Some(1250.5));
        assert_eq!(number("฿ -3"), Some(-3.0));
        assert_eq!((number("none"), number("-")), (None, None));
    }

    #[test]
    fn filters_look_for_words_and_numbers() {
        assert!(fits("ri", "Rice") && fits(" RICE ", "rice") && !fits("rye", "Rice"));
        assert!(fits(">=10", "10") && !fits("> 10", "10") && fits("<10", "9.5"));
        assert!(fits("=7", "7.0") && !fits("=7", "17") && fits("= rice", "Rice"));
        assert!(fits("10..20", "15 g") && !fits("10..20", "none"));
        assert!(fits(">", "a > b") && fits("..", "wait.."));
        assert!(fits("ข้าว", "ข้าวหอม"));
    }
}
