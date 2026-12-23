//! The rows of the value window that open the generator window (`D178`,
//! `D217`): when each stands in the list, what it says, and the rule it hands
//! on.
//!
//! # Rows that are no packs
//!
//! They stand first, above the packs: the values behind them are made for a
//! rule the tester types, not read from a file, so they have no place among
//! the packs and nothing to fold. With nothing typed all of them are there.
//! With a query a row is found by what it could start from: "50" in the
//! search is most likely the limit from a specification, so the length limit
//! offers itself with that number as the most, first again, and the window
//! opens with it typed. The number range offers the same number, below it, and
//! alone where the text is no length, as "0.01" is not - and a whole day typed
//! as 2026-12-31 is offered as the last one of a date range. A row is found by
//! its own words too, like any row - and then it stands LAST, below what else
//! the words find: a tester typing the first letters of a pack's name must not
//! have Enter open this window instead.
//!
//! # The field's own rule
//!
//! In the browser the window can know the rule before anyone types it: the
//! field the tester pressed the window's shortcut in declares one
//! (`maxlength`, `min` and `max`, `D209`). The row of that generator then
//! names the rule and says where it comes from - and one typed in the search
//! still wins, because it is the tester's.

use crate::boundary_text::set_name;
use crate::i18n;
use nkb_core::boundary::date::parse_day;
use nkb_core::boundary::{
    DateNotation, DateRange, Decimal, FieldRule, Generator, Limit, NumberRange, Separator, Unit,
};

use super::haystack::Haystack;
use super::{Row, RowKind};

/// Where a row stands in the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Place {
    First,
    Last,
}

/// The rows, and the rule the palette walks now, if it walks one.
#[derive(Debug, Clone)]
pub(super) struct GeneratorRows {
    /// The rule the values in use were made for.
    made: Option<FieldRule>,
    /// The rule the field in the page declares, where the window opened from
    /// a field that declares one.
    field: Option<FieldRule>,
    /// What a query is matched in, in the order of [`Generator::ALL`].
    haystacks: Vec<Haystack>,
}

impl GeneratorRows {
    pub(super) fn new(made: Option<FieldRule>) -> Self {
        Self {
            made,
            field: None,
            haystacks: Generator::ALL
                .into_iter()
                .map(|generator| {
                    Haystack::new(
                        &[
                            i18n::generator_heading(generator),
                            i18n::generator_detail(generator, false),
                        ],
                        [],
                    )
                })
                .collect(),
        }
    }

    /// The generator whose values the palette walks now.
    pub(super) fn in_use(&self) -> Option<Generator> {
        self.made.map(Generator::of)
    }

    /// Where the row of `generator` stands in the list a query leaves, if it
    /// stands there - the module's header says which place and why.
    pub(super) fn place(
        &self,
        generator: Generator,
        query: &str,
        words: &[String],
    ) -> Option<Place> {
        if words.is_empty() || suggested_rule(generator, query).is_some() {
            return Some(Place::First);
        }
        Generator::ALL
            .iter()
            .zip(&self.haystacks)
            .any(|(&one, haystack)| one == generator && haystack.matches(words))
            .then_some(Place::Last)
    }

    /// The rule the window of `generator` opens with: one typed in the search,
    /// else the field's own, else the one in use.
    fn offered(&self, generator: Generator, query: &str) -> Option<FieldRule> {
        let of_this =
            |rule: Option<FieldRule>| rule.filter(|&rule| Generator::of(rule) == generator);
        suggested_rule(generator, query)
            .or_else(|| of_this(self.field))
            .or_else(|| of_this(self.made))
    }

    /// The row of `generator` as drawn: the name of the rule it would open
    /// with, or its own name, and what it is for - or, for the field's rule,
    /// where it is from.
    pub(super) fn row(&self, generator: Generator, query: &str) -> Row {
        let offered = self.offered(generator, query);
        let from_field = suggested_rule(generator, query).is_none()
            && self.field.map(Generator::of) == Some(generator);
        Row {
            kind: RowKind::Generator,
            title: offered.map_or_else(|| i18n::generator_heading(generator).to_owned(), set_name),
            detail: i18n::generator_detail(generator, from_field).to_owned(),
            // In use, unless the row offers another rule than the one in use.
            current: self.in_use() == Some(generator) && offered == self.made,
            enabled: true,
            ..Row::default()
        }
    }
}

/// The first generator a query reads as the start of: the row Enter takes.
pub(super) fn suggested(query: &str) -> Option<Generator> {
    Generator::ALL
        .into_iter()
        .find(|&generator| suggested_rule(generator, query).is_some())
}

/// The rule of `generator` a query suggests, when the query is one bound of
/// one and nothing else:
///
/// - a whole number as the most characters, counted the way a person counts,
/// - a number as the largest one taken - or a negative one as the smallest,
///   because a range that ends below zero is a rare one,
/// - a day as the last one taken.
fn suggested_rule(generator: Generator, query: &str) -> Option<FieldRule> {
    let query = query.trim();
    match generator {
        Generator::Length => {
            if !query.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            Limit::new(Unit::Graphemes, None, Some(query.parse().ok()?))
                .ok()
                .map(FieldRule::Length)
        }
        Generator::Number => {
            let separator = if query.contains(Separator::Comma.character()) {
                Separator::Comma
            } else {
                Separator::Dot
            };
            let number = Decimal::parse(&query.replace(',', ".")).ok()?;
            let (min, max) = if query.starts_with('-') {
                (Some(number), None)
            } else {
                (None, Some(number))
            };
            NumberRange::new(min, max, None, separator)
                .ok()
                .map(FieldRule::Number)
        }
        Generator::Date => DateRange::new(None, Some(parse_day(query)?), DateNotation::Iso)
            .ok()
            .map(FieldRule::Date),
    }
}

impl super::PackPicker {
    /// The same picker with the row of a generator offering the rule the field
    /// in the page declares, or nothing where it declares none (`D209`).
    /// Called after [`Self::with_rule`], which makes the rows anew.
    #[must_use]
    pub fn with_field_rule(mut self, field: Option<FieldRule>) -> Self {
        self.generators.field = field;
        self
    }

    /// The rule the window of `generator` opens with when its row is chosen:
    /// one typed in the search, else the field's own, else the one in use.
    /// `None` opens it with nothing typed.
    #[must_use]
    pub fn rule_offered(&self, generator: Generator) -> Option<FieldRule> {
        self.generators.offered(generator, self.query.as_str())
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use nkb_app::ports::SourceError;

    use super::*;
    use crate::generator_form::Opening;
    use crate::picker::test_support::{TODAY, listing, of_kind, selected_row, shipped, type_in};
    use crate::picker::{Chosen, Folding, PackPicker};

    fn at_most(most: u32) -> FieldRule {
        length(Unit::Graphemes, None, Some(most))
    }

    fn length(unit: Unit, min: Option<u32>, max: Option<u32>) -> FieldRule {
        FieldRule::Length(Limit::new(unit, min, max).expect("a limit"))
    }

    fn opens(generator: Generator, rule: Option<FieldRule>) -> Chosen {
        Chosen::Generator(Opening { generator, rule })
    }

    fn titles(picker: &PackPicker) -> Vec<String> {
        of_kind(picker, RowKind::Generator)
            .into_iter()
            .map(|row| row.title)
            .collect()
    }

    /// `D178`: the rows of the generators stand first with nothing typed, are
    /// chosen like any row, and ask for their window with nothing typed in.
    #[test]
    fn the_rows_of_the_generators_stand_first_and_open_their_window() {
        let mut picker = shipped(Some("whitespace"));
        let heading = picker.rows()[0].clone();
        assert_eq!(heading.kind, RowKind::Heading, "under a heading of its own");
        assert_eq!(heading.title, "Generators");
        assert_eq!(
            picker.rows()[1..4]
                .iter()
                .map(|row| (row.title.as_str(), row.detail.as_str()))
                .collect::<Vec<_>>(),
            [
                (
                    "Length limit",
                    "Values that test how much text a field takes"
                ),
                (
                    "Number range",
                    "Values that test which numbers a field takes"
                ),
                ("Date range", "Values that test which days a field takes"),
            ]
        );
        for row in &picker.rows()[1..4] {
            assert_eq!(row.kind, RowKind::Generator);
            assert!(row.enabled && row.tree && !row.current);
            assert_eq!(row.fold, None, "it has nothing to fold");
        }
        assert_eq!(
            selected_row(&picker).title,
            "Whitespace",
            "the window still opens on the pack in use"
        );
        for (at, generator) in Generator::ALL.into_iter().enumerate() {
            assert_eq!(picker.click(at + 1), opens(generator, None));
        }
        assert_eq!(picker.toggle(1), Folding::Nothing);
        assert_eq!(picker.fold(), Folding::Nothing);
        assert_eq!(picker.unfold(), Folding::Nothing);
    }

    /// The field the window was opened from declares a limit: the row names
    /// it and where it is from, the window opens with it - and a number the
    /// tester types wins over it.
    #[test]
    fn the_limit_a_field_declares_names_the_row_and_a_typed_number_wins() {
        let field = length(Unit::Utf16, Some(2), Some(50));
        let mut picker = shipped(Some("whitespace")).with_field_rule(Some(field));
        let row = of_kind(&picker, RowKind::Generator)[0].clone();
        assert_eq!(row.title, "Length limit: 2 to 50 UTF-16 units");
        assert_eq!(row.detail, "The limit the field in the page declares");
        assert!(!row.current, "nothing made for a limit is in use");
        assert_eq!(picker.rule_offered(Generator::Length), Some(field));
        assert_eq!(picker.rule_offered(Generator::Number), None);
        assert_eq!(
            titles(&picker)[1..],
            ["Number range", "Date range"],
            "a limit the field declares is no range"
        );
        assert_eq!(
            selected_row(&picker).title,
            "Whitespace",
            "the window still opens on the pack in use"
        );
        type_in(&mut picker, "30");
        let row = of_kind(&picker, RowKind::Generator)[0].clone();
        assert_eq!(row.title, "Length limit: at most 30 graphemes");
        assert_eq!(row.detail, "Values that test how much text a field takes");
        assert_eq!(picker.rule_offered(Generator::Length), Some(at_most(30)));

        // The canary: with no field's limit the row names none.
        let plain = shipped(Some("whitespace"));
        assert_eq!(titles(&plain)[0], "Length limit");
        assert_eq!(plain.rule_offered(Generator::Length), None);
        // The field's limit, when it is the one in use, is in use.
        let same = PackPicker::new(Ok(listing()), TODAY, None, Some("empty"))
            .with_rule(Some(field))
            .with_field_rule(Some(field));
        assert!(of_kind(&same, RowKind::Generator)[0].current);
    }

    #[test]
    fn a_number_in_the_search_suggests_the_limit_with_that_number() {
        let mut picker = shipped(Some("whitespace"));
        type_in(&mut picker, "50");
        let rows = picker.rows();
        assert_eq!(rows[0].title, "Generators");
        assert_eq!(rows[1].kind, RowKind::Generator);
        assert_eq!(rows[1].title, "Length limit: at most 50 graphemes");
        assert_eq!(rows[2].title, "Number range: at most 50");
        assert!(!rows[1].tree, "a search is a flat list");
        assert_eq!(picker.selected(), Some(1), "Enter opens the window");
        assert_eq!(picker.enter(), opens(Generator::Length, Some(at_most(50))));

        // Also when the row selected before the next digit is still listed:
        // "30" is in the name of a value, and the number is a limit all the
        // same.
        let mut on_a_value = shipped(Some("whitespace"));
        type_in(&mut on_a_value, "3");
        for _ in 0..on_a_value.rows().len() {
            if selected_row(&on_a_value).title == "30 February" {
                break;
            }
            on_a_value.next();
        }
        assert_eq!(selected_row(&on_a_value).title, "30 February");
        type_in(&mut on_a_value, "0");
        assert!(
            on_a_value
                .rows()
                .iter()
                .any(|row| row.title == "30 February"),
            "the value the selection stood on is gone, so this proves nothing"
        );
        assert_eq!(
            on_a_value.chosen(),
            opens(Generator::Length, Some(at_most(30)))
        );

        let mut largest = shipped(None);
        type_in(&mut largest, " 100000 ");
        assert_eq!(
            largest.enter(),
            opens(Generator::Length, Some(at_most(100_000)))
        );
    }

    /// What is no length may still be a number or a day, and what is none of
    /// them suggests nothing: a query with a word in it is a search.
    #[test]
    fn a_number_that_is_no_length_and_a_day_suggest_their_own_range() {
        for (query, offered) in [
            ("0", "Number range: at most 0"),
            ("100001", "Number range: at most 100001"),
            ("0.01", "Number range: at most 0.01"),
            ("0,01", "Number range: at most 0,01"),
            ("-5", "Number range: at least -5"),
            ("2026-12-31", "Date range: until 2026-12-31"),
        ] {
            let mut picker = shipped(Some("whitespace"));
            type_in(&mut picker, query);
            assert_eq!(titles(&picker), [offered], "{query}");
            assert_eq!(selected_row(&picker).title, offered, "{query}");
        }
        for query in ["50 a", "+5", "1,2,3", "2026-02-30", "2026-12", "\u{0665}"] {
            let mut picker = shipped(Some("whitespace"));
            type_in(&mut picker, query);
            assert_eq!(titles(&picker), [""; 0], "{query:?} suggested a rule");
        }
    }

    #[test]
    fn the_row_is_found_by_its_own_words_below_what_else_they_find() {
        let mut picker = shipped(Some("whitespace"));
        type_in(&mut picker, "LIMIT length");
        let rows = picker.rows();
        let last = rows.len() - 1;
        assert_eq!(rows[last].kind, RowKind::Generator);
        assert_eq!(rows[last].title, "Length limit", "words suggest no number");
        assert_eq!(
            (rows[last - 1].kind, rows[last - 1].title.as_str()),
            (RowKind::Heading, "Generators"),
            "under its heading at the end too"
        );
        assert_eq!(picker.click(last), opens(Generator::Length, None));

        // Words find packs and values first: a tester typing the start of a
        // name must not have Enter open this window instead.
        let mut shared = shipped(Some("whitespace"));
        type_in(&mut shared, "te");
        let rows = shared.rows();
        assert!(rows.len() > 1, "nothing else holds these letters");
        assert_eq!(rows.last().map(|row| row.kind), Some(RowKind::Generator));
        assert_ne!(selected_row(&shared).kind, RowKind::Generator);

        let mut other = shipped(Some("whitespace"));
        type_in(&mut other, "pesel");
        assert_eq!(titles(&other), [""; 0]);
    }

    /// While the palette walks the values of a limit no pack is in use: the
    /// window opens on the row of the limit, which names it and says so.
    #[test]
    fn a_limit_in_use_is_where_the_window_opens_and_no_pack_is_in_use() {
        let limit = length(Unit::Bytes, Some(8), Some(50));
        let mut picker =
            PackPicker::new(Ok(listing()), TODAY, None, Some("empty")).with_rule(Some(limit));
        assert_eq!(picker.selected(), Some(1));
        let row = selected_row(&picker);
        assert_eq!(row.title, "Length limit: 8 to 50 bytes");
        assert!(row.current, "the row of the limit in use does not say so");
        assert!(
            of_kind(&picker, RowKind::Pack)
                .iter()
                .all(|row| !row.current),
            "a pack is marked in use beside a limit"
        );
        assert_eq!(
            titles(&picker)[1..],
            ["Number range", "Date range"],
            "another generator shows the limit in use"
        );
        assert_eq!(
            picker.enter(),
            opens(Generator::Length, Some(limit)),
            "the window opens on the limit in use"
        );
        // Another number in the search offers that one, and is not in use.
        type_in(&mut picker, "64");
        let row = picker.rows()[1].clone();
        assert_eq!(row.title, "Length limit: at most 64 graphemes");
        assert!(!row.current);
    }

    /// A catalogue that could not be read says so in place of its rows, and
    /// one row above the sentence would hide it.
    #[test]
    fn no_row_stands_over_a_catalogue_that_could_not_be_read() {
        let picker = PackPicker::new(Err(SourceError::Unreadable), TODAY, None, None);
        assert!(picker.rows().is_empty());
        assert_eq!(picker.chosen(), Chosen::Nothing);
    }
}
