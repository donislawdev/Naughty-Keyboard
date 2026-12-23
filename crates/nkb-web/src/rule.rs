//! The rule a set of values was made for, in the words the extension keeps it
//! in between two presses (`state.rs`, `find.rs`).
//!
//! The values themselves are never kept: the rule makes the same ones again
//! (`nkb_core::boundary`). Its bounds are written the way a tester types them
//! in the program - a number with a dot, a day as `2026-12-31` - whatever
//! signs the field takes, and a bound the rule does not have is an empty word.

use nkb_core::boundary::date::parse_day;
use nkb_core::boundary::{
    Content, DateNotation, DateRange, Decimal, FieldRule, Limit, NumberRange, Separator, Unit,
};
use nkb_core::calendar::Day;

const LENGTH: &str = "length";
const NUMBER: &str = "number";
const DATE: &str = "date";

/// The record `tag` of `rule`: the kind of the rule, then its bounds and what
/// the field takes.
pub fn words(tag: &str, rule: FieldRule) -> Vec<String> {
    let said: [String; 5] = match rule {
        FieldRule::Length(limit) => {
            let bound = |bound: Option<u32>| bound.map_or_else(String::new, |at| at.to_string());
            [
                LENGTH.to_owned(),
                bound(limit.min()),
                bound(limit.max()),
                limit.unit().id().to_owned(),
                limit.content().id().to_owned(),
            ]
        }
        FieldRule::Number(range) => {
            let bound = |bound: Option<Decimal>| {
                bound.map_or_else(String::new, |at| at.written(Separator::Dot))
            };
            [
                NUMBER.to_owned(),
                bound(range.min()),
                bound(range.max()),
                bound(range.step()),
                range.separator().id().to_owned(),
            ]
        }
        FieldRule::Date(range) => {
            let bound = |bound: Option<Day>| {
                bound.map_or_else(String::new, |at| DateNotation::Iso.written(at))
            };
            [
                DATE.to_owned(),
                bound(range.first()),
                bound(range.last()),
                String::new(),
                range.notation().id().to_owned(),
            ]
        }
    };
    let mut words = vec![tag.to_owned()];
    words.extend(said);
    words
}

/// The rule the words after a record's tag name, or `None` where they name
/// none: another form, a bound that does not read, a rule with no bound.
pub fn of(words: &[&str]) -> Option<FieldRule> {
    let &[kind, least, most, third, last] = words else {
        return None;
    };
    match kind {
        LENGTH => {
            // The unit stands where the other kinds keep a third bound.
            Limit::new(
                Unit::parse(third)?,
                bound(least, whole)?,
                bound(most, whole)?,
            )
            .ok()?
            .of_content(Content::parse(last)?)
            .ok()
            .map(FieldRule::Length)
        }
        NUMBER => NumberRange::new(
            bound(least, number)?,
            bound(most, number)?,
            bound(third, number)?,
            Separator::parse(last)?,
        )
        .ok()
        .map(FieldRule::Number),
        DATE => DateRange::new(
            bound(least, parse_day)?,
            bound(most, parse_day)?,
            DateNotation::parse(last)?,
        )
        .ok()
        .map(FieldRule::Date),
        _ => None,
    }
}

/// A bound from its word, `Some(None)` where the word is empty: no bound. A
/// word that does not `read` is `None`, and so is the rule it stands in.
#[allow(
    clippy::option_option,
    reason = "a bound that is not there and one that does not read are two answers"
)]
pub fn bound<T>(word: &str, read: impl Fn(&str) -> Option<T>) -> Option<Option<T>> {
    if word.is_empty() {
        Some(None)
    } else {
        read(word).map(Some)
    }
}

/// A length, written in ASCII digits alone.
pub fn whole(word: &str) -> Option<u32> {
    word.bytes()
        .all(|byte| byte.is_ascii_digit())
        .then(|| word.parse().ok())?
}

/// A number written with a dot.
pub fn number(word: &str) -> Option<Decimal> {
    Decimal::parse(word).ok()
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;

    fn some_rules() -> Vec<FieldRule> {
        let day = |text| parse_day(text).expect("a day");
        let decimal = |text| Decimal::parse(text).expect("a number");
        let length = Limit::new(Unit::Bytes, Some(18), Some(50)).expect("a limit");
        vec![
            FieldRule::Length(length),
            FieldRule::Length(length.of_content(Content::Email).expect("a limit")),
            FieldRule::Length(Limit::new(Unit::Utf16, None, Some(7)).expect("a limit")),
            FieldRule::Number(
                NumberRange::new(
                    Some(decimal("-1.50")),
                    Some(decimal("10")),
                    Some(decimal("0.5")),
                    Separator::Comma,
                )
                .expect("a range"),
            ),
            FieldRule::Number(
                NumberRange::new(Some(decimal("0")), None, None, Separator::Dot).expect("a range"),
            ),
            FieldRule::Date(
                DateRange::new(
                    Some(day("2026-01-01")),
                    Some(day("2026-12-31")),
                    DateNotation::MonthFirst,
                )
                .expect("a range"),
            ),
            FieldRule::Date(
                DateRange::new(None, Some(day("2026-02-28")), DateNotation::Iso).expect("a range"),
            ),
        ]
    }

    #[test]
    fn every_rule_comes_back_from_its_words() {
        for rule in some_rules() {
            let written = words("made", rule);
            let words: Vec<&str> = written.iter().map(String::as_str).collect();
            assert_eq!(words[0], "made");
            assert_eq!(of(&words[1..]), Some(rule), "{written:?}");
        }
    }

    #[test]
    fn words_that_name_no_rule_are_none() {
        for broken in [
            // No bound at all.
            "length\t\t\tbytes\ttext",
            "number\t\t\t1\tdot",
            "date\t\t\t\tiso",
            // A bound that does not read.
            "length\t+5\t\tbytes\ttext",
            "length\t\t0\tbytes\ttext",
            "number\t1,5\t\t\tdot",
            "date\t2026-02-30\t\t\tiso",
            // The least above the most.
            "length\t9\t5\tbytes\ttext",
            "number\t9\t5\t\tdot",
            "date\t2026-12-31\t2026-01-01\t\tiso",
            // A word this module does not know, and too few or too many.
            "length\t\t5\tinches\ttext",
            "length\t\t5\tbytes\tpoem",
            "number\t\t5\t\tslash",
            "date\t\t2026-01-01\t\tlong",
            "colour\t\t5\tbytes\ttext",
            "length\t\t5\tbytes",
            "length\t\t5\tbytes\ttext\tmore",
            // The form before the ranges came (D217).
            "bytes\t2\t50",
            "",
        ] {
            let words: Vec<&str> = broken.split('\t').collect();
            assert_eq!(of(&words), None, "{broken:?}");
        }
    }
}
