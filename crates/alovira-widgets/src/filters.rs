//! Conditions that the user puts together.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Icon, Length, Response, Room, Ui, Widget, Words};

use crate::button::Button;
use crate::combo::ComboBox;
use crate::field::TextField;
use crate::numbers::{in_text, written};
use crate::util::{Text, changed};

/// What a [`FilterRule`] looks for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FilterTest {
    /// Exactly the value, no matter whether the letters are large or small.
    #[default]
    Is,
    /// Anything but the value.
    IsNot,
    /// The value is somewhere in it.
    Contains,
    /// A number above the value.
    MoreThan,
    /// A number below the value.
    LessThan,
    /// There is nothing.
    IsEmpty,
}

impl FilterTest {
    const fn name(self, words: &Words) -> &'static str {
        match self {
            Self::Is => words.is,
            Self::IsNot => words.is_not,
            Self::Contains => words.contains,
            Self::MoreThan => words.more_than,
            Self::LessThan => words.less_than,
            Self::IsEmpty => words.is_empty,
        }
    }

    fn fits(self, found: &str, wanted: &str) -> bool {
        let (found, wanted) = (found.trim(), wanted.trim());
        // `1,250 USD` is more than 100, but it is not the same as 1250.
        let numbers = || Some((in_text(found)?, written(wanted)?));
        let same = || match written(found).zip(written(wanted)) {
            Some((a, b)) => a == b,
            None => found.to_lowercase() == wanted.to_lowercase(),
        };
        match self {
            Self::Is => same(),
            Self::IsNot => !same(),
            Self::Contains => found.to_lowercase().contains(&wanted.to_lowercase()),
            Self::MoreThan => numbers().is_some_and(|(a, b)| a > b),
            Self::LessThan => numbers().is_some_and(|(a, b)| a < b),
            Self::IsEmpty => found.is_empty(),
        }
    }
}

/// One condition of a [`FilterSet`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FilterRule {
    /// Place of the field in the list that [`Filters`] got.
    pub field: usize,
    /// How the field is compared.
    pub test: FilterTest,
    /// With what it is compared.
    pub value: String,
}

/// The conditions that the user put together with [`Filters`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FilterSet {
    /// One condition that is true is enough. Otherwise all must be.
    pub any: bool,
    /// The conditions, from the top.
    pub rules: Vec<FilterRule>,
}

impl FilterSet {
    /// Whether something fits the conditions. The code returns what it has in a field. A condition without a
    /// value is not finished yet and does not count.
    ///
    /// ```
    /// use alovira_widgets::{FilterRule, FilterSet, FilterTest};
    ///
    /// let over = FilterRule { field: 1, test: FilterTest::MoreThan, value: "100".into() };
    /// let set = FilterSet { any: false, rules: vec![over] };
    /// let orders = [["Rice", "80"], ["Tea", "120"]];
    /// let found: Vec<_> = orders.iter().filter(|o| set.fits(|field| o[field].into())).collect();
    /// assert_eq!(found, [&["Tea", "120"]]);
    /// ```
    pub fn fits<'v>(&self, mut value: impl FnMut(usize) -> std::borrow::Cow<'v, str>) -> bool {
        let finished =
            |r: &&FilterRule| r.test == FilterTest::IsEmpty || !r.value.trim().is_empty();
        let mut rules = self.rules.iter().filter(finished).peekable();
        let mut fits = |r: &FilterRule| r.test.fits(&value(r.field), &r.value);
        if rules.peek().is_none() {
            true
        } else if self.any {
            rules.any(&mut fits)
        } else {
            rules.all(fits)
        }
    }
}

#[derive(Clone, Debug)]
enum Kind<'a> {
    Text,
    Number,
    Choice(&'a [&'a str]),
}

/// A field that [`Filters`] can ask for.
#[derive(Clone, Debug)]
pub struct FilterField<'a> {
    name: Text<'a>,
    kind: Kind<'a>,
}

impl<'a> FilterField<'a> {
    /// A field with a text.
    pub fn text(name: impl Into<Text<'a>>) -> Self {
        Self { name: name.into(), kind: Kind::Text }
    }

    /// A field with a number.
    pub fn number(name: impl Into<Text<'a>>) -> Self {
        Self { name: name.into(), kind: Kind::Number }
    }

    /// A field that has one of some values.
    pub fn choice(name: impl Into<Text<'a>>, values: &'a [&'a str]) -> Self {
        Self { name: name.into(), kind: Kind::Choice(values) }
    }

    const fn tests(&self) -> &'static [FilterTest] {
        use FilterTest::{Contains, Is, IsEmpty, IsNot, LessThan, MoreThan};
        match self.kind {
            Kind::Text => &[Contains, Is, IsNot, IsEmpty],
            Kind::Number => &[Is, IsNot, MoreThan, LessThan, IsEmpty],
            Kind::Choice(_) => &[Is, IsNot, IsEmpty],
        }
    }

    /// A new condition for it.
    fn rule(&self, field: usize) -> FilterRule {
        let value = match self.kind {
            Kind::Choice(values) => values.first().copied().unwrap_or_default(),
            _ => "",
        };
        FilterRule { field, test: self.tests()[0], value: value.into() }
    }
}

/// Lets the user put conditions together to find something in a long list: a field, how it is compared, and
/// with what. [`FilterSet::fits`] tells what they leave.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{FilterField, FilterSet, Filters};
///
/// fn orders(ui: &mut Ui, set: &mut FilterSet) {
///     let fields = [
///         FilterField::text("Customer"),
///         FilterField::number("Total"),
///         FilterField::choice("State", &["Open", "Paid", "Sent"]),
///     ];
///     ui.add(Filters::new("Orders", &fields, set));
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Filters<'a> {
    name: Text<'a>,
    fields: &'a [FilterField<'a>],
    set: &'a mut FilterSet,
}

impl<'a> Filters<'a> {
    /// The fields to choose from, and the conditions so far.
    pub fn new(
        name: impl Into<Text<'a>>,
        fields: &'a [FilterField<'a>],
        set: &'a mut FilterSet,
    ) -> Self {
        Self { name: name.into(), fields, set }
    }

    /// Shows a condition, and returns whether it goes away.
    fn show_rule(fields: &[FilterField<'_>], ui: &mut Ui, rule: &mut FilterRule) -> bool {
        let words = ui.ctx.theme.words;
        let Some(field) = fields.get(rule.field) else { return true };
        let height = ui.ctx.theme.control_height;
        let mut gone = false;
        let names: Vec<&str> = fields.iter().map(|f| &*f.name).collect();
        let tests = field.tests();
        let shown: Vec<&str> = tests.iter().map(|t| t.name(words)).collect();
        // The name of the field also tells the parts of the conditions apart.
        let about = |ui: &mut Ui, rule: &mut FilterRule, gone: &mut bool, part: usize| {
            let width = ui.available_width();
            match part {
                0 => {
                    let mut i = rule.field;
                    if ui.add(ComboBox::new(words.filter, &mut i, &names).width(width)).changed {
                        *rule = fields[i].rule(i);
                    }
                }
                1 => {
                    let mut i = tests.iter().position(|t| *t == rule.test).unwrap_or(usize::MAX);
                    let name = format!("{}: {}", &*field.name, words.filter);
                    if ui.add(ComboBox::new(name, &mut i, &shown).width(width)).changed {
                        rule.test = tests[i];
                    }
                }
                2 if rule.test == FilterTest::IsEmpty => {}
                2 => match field.kind {
                    Kind::Choice(values) => {
                        let now = values.iter().position(|v| *v == rule.value);
                        let mut i = now.unwrap_or(usize::MAX);
                        if ui.add(ComboBox::new(&*field.name, &mut i, values).width(width)).changed
                        {
                            rule.value = values[i].into();
                        }
                    }
                    Kind::Number => {
                        let number = |c: char| c.is_ascii_digit() || matches!(c, '-' | '.' | ',');
                        let text = TextField::new("0", &mut rule.value).name(&*field.name);
                        ui.add(text.accept(number).width(width));
                    }
                    Kind::Text => {
                        let text = TextField::new("…", &mut rule.value).name(&*field.name);
                        ui.add(text.width(width));
                    }
                },
                _ => {
                    let name = format!("{} {}", words.remove, &*field.name);
                    *gone = ui.add(Button::icon_only(Icon::Close).name(name).plain()).clicked;
                }
            }
        };
        if ui.room() == Room::Narrow {
            // The value has a line of its own.
            let first = [Length::Fill(1.0), Length::Fill(1.0), Length::Fixed(height)];
            ui.columns(&first, |ui, i| about(ui, rule, &mut gone, [0, 1, 3][i]));
            if rule.test != FilterTest::IsEmpty {
                about(ui, rule, &mut gone, 2);
            }
        } else {
            let [a, b, c] = [Length::Fill(1.0), Length::Fill(1.0), Length::Fill(1.4)];
            ui.columns(&[a, b, c, Length::Fixed(height)], |ui, i| about(ui, rule, &mut gone, i));
        }
        gone
    }
}

impl Widget for Filters<'_> {
    /// The response tells whether a condition changed.
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("filters", &*self.name));
        let before = self.set.clone();
        let words = ui.ctx.theme.words;
        let width = ui.available_width();
        let place = ui.keyed(id, |ui| {
            ui.column(width, |ui| {
                if self.set.rules.len() > 1 {
                    let mut any = usize::from(self.set.any);
                    let how = [words.match_all, words.match_any];
                    let name = &*self.name;
                    ui.add(ComboBox::new(name, &mut any, &how).width(220f32.min(width)));
                    self.set.any = any == 1;
                }
                let mut gone = None;
                for (i, rule) in self.set.rules.iter_mut().enumerate() {
                    ui.keyed(i, |ui| {
                        if Self::show_rule(self.fields, ui, rule) {
                            gone = Some(i);
                        }
                    });
                }
                if let Some(i) = gone {
                    self.set.rules.remove(i);
                    ui.ctx.request_repaint();
                }
                let add = Button::new(words.add).icon(Icon::Plus).plain();
                let usable = !self.fields.is_empty();
                if ui.enabled(usable, |ui| ui.add(add)).clicked {
                    self.set.rules.push(self.fields[0].rule(0));
                    ui.ctx.request_repaint();
                }
            })
        });
        ui.describe(|| {
            let count = self.set.rules.len().to_string();
            AccessNode::new(id, Role::Group, place.rect, &*self.name).value(count)
        });
        let new = *self.set != before;
        changed(Response::idle(id, place.rect), new)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(field: usize, test: FilterTest, value: &str) -> FilterRule {
        FilterRule { field, test, value: value.into() }
    }

    #[test]
    fn conditions_find_what_they_say() {
        use FilterTest::*;
        for (test, found, wanted, fits) in [
            (Is, "Rice", " rice", true),
            (Is, "1,200", "1200.0", true),
            (IsNot, "Rice", "Tea", true),
            (Contains, "ข้าวหอมมะลิ", "หอม", true),
            (MoreThan, "9", "10", false),
            (MoreThan, "1,000", "10", true),
            (MoreThan, "1,250 USD", "100", true),
            (Is, "Room 5", "5", false),
            (Is, "Room 5", "House 5", false),
            (LessThan, "-5", "0", true),
            (LessThan, "abc", "0", false),
            (IsEmpty, "  ", "", true),
        ] {
            assert_eq!(test.fits(found, wanted), fits, "{test:?} {found} {wanted}");
        }
    }

    #[test]
    fn all_or_any_of_them_count() {
        let order = ["Rice", "80"];
        let get = |i: usize| order.get(i).copied().unwrap_or_default().into();
        let rules = vec![rule(0, FilterTest::Is, "rice"), rule(1, FilterTest::MoreThan, "100")];
        assert!(!FilterSet { any: false, rules: rules.clone() }.fits(get));
        assert!(FilterSet { any: true, rules }.fits(get));
        let open = vec![rule(0, FilterTest::Is, "  ")];
        assert!(FilterSet { any: true, rules: open }.fits(get), "one that is not finished");
        assert!(FilterSet::default().fits(get));
    }
}
