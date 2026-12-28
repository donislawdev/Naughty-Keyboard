//! The words of the values made for a rule of a field (`D178`, `D217`): what
//! the set is called, what each value is called, what it breaks and what to
//! expect of the field. One file per rule, as in `nkb_core::boundary`.
//!
//! # In the language of the windows, and in English for a ticket
//!
//! These are sentences of the program like any other, so a window shows them in
//! its own language (`D224`), and `nkb boundary`, which speaks English only,
//! prints the English ones from the same functions. A block for a ticket is
//! read by whoever fixes the fault, so it takes its words from here again, in
//! English, whatever the window said ([`crate::report_text`]).

mod date;
mod length;
mod number;

use nkb_app::ports::BoundaryText;
use nkb_core::boundary::{FieldRule, MadeValue};

/// The words of a set made for a rule, in the language spoken now.
#[derive(Debug, Clone, Copy, Default)]
pub struct BoundaryWords;

impl BoundaryText for BoundaryWords {
    fn set_name(&self, rule: FieldRule) -> String {
        set_name(rule)
    }

    fn value_name(&self, value: &MadeValue) -> String {
        value_name(value)
    }

    fn breaks(&self, value: &MadeValue) -> String {
        match value {
            MadeValue::Length(value) => length::breaks(value),
            MadeValue::Number(value) => number::breaks(value.kind()),
            MadeValue::Date(value) => date::breaks(value.kind()),
        }
        .to_owned()
    }

    fn expected(&self, rule: FieldRule, value: &MadeValue) -> String {
        match (rule, value) {
            (FieldRule::Length(limit), MadeValue::Length(value)) => length::expected(limit, value),
            (FieldRule::Number(range), MadeValue::Number(value)) => number::expected(range, value),
            (FieldRule::Date(range), MadeValue::Date(value)) => date::expected(range, value),
            // A value of one rule is never asked about under another: the set
            // is made from its own rule (`MadeSet::new`).
            _ => String::new(),
        }
    }
}

/// What a person calls the value, in plain ASCII.
#[must_use]
pub fn value_name(value: &MadeValue) -> String {
    match value {
        MadeValue::Length(value) => length::value_name(value),
        MadeValue::Number(value) => number::value_name(value.kind()).to_owned(),
        MadeValue::Date(value) => date::value_name(value.kind()).to_owned(),
    }
}

/// What the palette calls the set, where it would name a pack: `Length limit:
/// at most 50 bytes`, `Number range: 1 to 100`.
#[must_use]
pub fn set_name(rule: FieldRule) -> String {
    match rule {
        FieldRule::Length(limit) => length::set_name(limit),
        FieldRule::Number(range) => number::set_name(range),
        FieldRule::Date(range) => date::set_name(range),
    }
}

/// The command that makes the values of `rule`, every option written out:
/// `nkb boundary --max-length 50 --unit bytes`. The words of the options are
/// the command's own (`ux-spec.md` 10).
#[must_use]
pub fn command(rule: FieldRule) -> String {
    match rule {
        FieldRule::Length(limit) => length::command(limit),
        FieldRule::Number(range) => number::command(range),
        FieldRule::Date(range) => date::command(range),
    }
}

/// `nkb boundary` with the options that have a value, in the order given.
fn command_with(options: &[(&str, Option<String>)]) -> String {
    options
        .iter()
        .filter_map(|(option, value)| Some((option, value.as_ref()?)))
        .fold(String::from("nkb boundary"), |command, (option, value)| {
            command + " " + option + " " + value
        })
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use nkb_core::boundary::{
        Content, DateNotation, DateRange, Decimal, Limit, NumberRange, Separator, Unit, date,
        values,
    };

    fn rules() -> Vec<FieldRule> {
        let mut rules = Vec::new();
        for unit in Unit::ALL {
            for content in Content::ALL {
                for (min, max) in [(Some(3), Some(80)), (None, Some(300)), (Some(30), None)] {
                    let limit = Limit::new(unit, min, max)
                        .and_then(|limit| limit.of_content(content))
                        .expect("a limit");
                    rules.push(FieldRule::Length(limit));
                }
            }
        }
        let number = |text: &str| Decimal::parse(text).ok();
        for separator in Separator::ALL {
            for (min, max, step) in [("0.01", "999999.99", ""), ("-5000", "", "5"), ("", "1", "")] {
                let range = NumberRange::new(number(min), number(max), number(step), separator)
                    .expect("a range");
                rules.push(FieldRule::Number(range));
            }
        }
        for notation in DateNotation::ALL {
            for (first, last) in [
                ("2024-01-01", "2026-12-31"),
                ("2026-01-01", ""),
                ("", "2026-05-01"),
            ] {
                let range = DateRange::new(date::parse_day(first), date::parse_day(last), notation)
                    .expect("a range");
                rules.push(FieldRule::Date(range));
            }
        }
        rules
    }

    #[test]
    fn every_value_of_every_rule_has_a_name_of_its_own_and_two_whole_sentences() {
        for rule in rules() {
            let mut names = std::collections::HashSet::new();
            for value in values(rule) {
                let name = value_name(&value);
                assert!(name.is_ascii() && !name.is_empty(), "{name}");
                assert!(names.insert(name.clone()), "{rule:?}: {name} twice");
                for sentence in [
                    BoundaryWords.breaks(&value),
                    BoundaryWords.expected(rule, &value),
                ] {
                    assert!(sentence.ends_with('.'), "{}: {sentence}", value.id());
                    assert!(!sentence.contains('{'), "an unfilled place: {sentence}");
                }
            }
        }
    }

    #[test]
    fn the_name_of_a_set_and_its_command_have_no_place_left_empty() {
        for rule in rules() {
            for text in [set_name(rule), command(rule)] {
                assert!(!text.contains('{') && !text.contains("  "), "{text}");
                assert!(!text.ends_with(' '), "{text}");
            }
        }
    }
}
