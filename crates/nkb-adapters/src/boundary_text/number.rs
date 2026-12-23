//! The words of the values made for a range of numbers.

use nkb_core::boundary::{Decimal, NumberKind, NumberRange, NumberValue, Separator, Side};

use crate::i18n::fill;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NumberPhrase {
    SetName,
    BoundsAtMost,
    BoundsAtLeast,
    BoundsBetween,
    /// After the bounds, where the field states a step.
    InSteps,
    CommandMin,
    CommandMax,
    CommandStep,
    CommandSeparator,
    ExpectAccepted,
    ExpectRefused,
    /// Between the bounds, on no step the field states.
    ExpectOffStep,
    ExpectEmpty,
    /// A number between two steps nobody stated.
    ExpectFiner,
    /// A number of the range written another way.
    ExpectSameNumber,
}

fn pattern_number_phrase(phrase: NumberPhrase) -> &'static str {
    match phrase {
        NumberPhrase::SetName => "Number range: {bounds}",
        NumberPhrase::BoundsAtMost => "at most {max}",
        NumberPhrase::BoundsAtLeast => "at least {min}",
        NumberPhrase::BoundsBetween => "{min} to {max}",
        NumberPhrase::InSteps => "{bounds} in steps of {step}",
        NumberPhrase::CommandMin => " --min-number {number}",
        NumberPhrase::CommandMax => " --max-number {number}",
        NumberPhrase::CommandStep => " --step {number}",
        NumberPhrase::CommandSeparator => " --decimal-separator {separator}",
        NumberPhrase::ExpectAccepted => "Accepted: the field takes {bounds}.",
        NumberPhrase::ExpectRefused => {
            "Refused, with a message that says why: the field takes {bounds}. Never changed to a number inside the range without a word."
        }
        NumberPhrase::ExpectOffStep => {
            "Refused, with a message that says why: the field takes {bounds}. Never rounded without a word."
        }
        NumberPhrase::ExpectEmpty => {
            "Refused where the field must be filled in. Where it may stay empty, saved as empty and never as 0."
        }
        NumberPhrase::ExpectFiner => {
            "Accepted as it is, or refused where the field takes fewer decimal places. Never rounded without a word."
        }
        NumberPhrase::ExpectSameNumber => {
            "Taken as {number}, or refused. Never taken as another number."
        }
    }
}

/// What a person calls a value of this kind. The number itself stands beside
/// the name everywhere the name does.
pub(super) fn value_name(kind: NumberKind) -> &'static str {
    match kind {
        NumberKind::Empty => "Empty value",
        NumberKind::BelowMin => "Just under the least",
        NumberKind::Min => "The least",
        NumberKind::AboveMin => "Just over the least",
        NumberKind::BelowMax => "Just under the most",
        NumberKind::Max => "The most",
        NumberKind::AboveMax => "Just over the most",
        NumberKind::Zero => "Zero",
        NumberKind::Negated => "The other sign",
        NumberKind::BetweenSteps => "Between two steps",
        NumberKind::LeadingZeros => "Zeros in front",
        NumberKind::PlusSign => "A plus in front",
        NumberKind::Exponent => "With a power of ten",
        NumberKind::TrailingZero => "One more zero after the decimal sign",
        NumberKind::OtherSeparator => "The other decimal sign",
        NumberKind::Grouped => "Thousands set apart by the other decimal sign",
        NumberKind::GroupedSpace => "Thousands set apart by spaces",
    }
}

/// What mishandling a value of this kind shows.
pub(super) fn breaks(kind: NumberKind) -> &'static str {
    match kind {
        NumberKind::Empty => {
            "A field that must be filled in, and code that reads an empty text as zero."
        }
        NumberKind::BelowMin | NumberKind::AboveMax => {
            "A check that is one step off, or that only the browser makes: the server saves a number the field should not take."
        }
        NumberKind::Min | NumberKind::Max => {
            "A check written as less than where it should be less than or equal: the bound itself is refused."
        }
        NumberKind::AboveMin | NumberKind::BelowMax => {
            "A check that is one step off: a number inside the range is refused."
        }
        NumberKind::Zero => {
            "A check that takes zero for nothing typed, and code that divides by what it was given."
        }
        NumberKind::Negated => {
            "A check that looks at the size of the number and not at its sign, and an amount that turns a payment into a refund."
        }
        NumberKind::BetweenSteps => {
            "A number rounded or cut without a word, so the one saved is not the one typed."
        }
        NumberKind::LeadingZeros => {
            "Code that reads a number starting with zero in base eight, and code that compares numbers as text."
        }
        NumberKind::PlusSign => {
            "A check that takes digits only, and a plus that arrives as a space after a web form is sent."
        }
        NumberKind::Exponent => {
            "A check that takes digits only on one side and a number parser on the other: one refuses what the other reads."
        }
        NumberKind::TrailingZero => {
            "A check on the number of decimal places that counts what was typed, and code for whole numbers that stops at the decimal sign."
        }
        NumberKind::OtherSeparator => {
            "A parser set to another country: the decimal sign is read as one that sets thousands apart, and the number grows ten or a hundred times."
        }
        NumberKind::Grouped => {
            "A parser that stops at the first sign it does not know, or reads it as the decimal sign: thousands become units."
        }
        NumberKind::GroupedSpace => {
            "A number copied from a spreadsheet or a document: a parser that stops at the space keeps only the thousands."
        }
    }
}

/// What a field that keeps to `range` does with `value`.
pub(super) fn expected(range: NumberRange, value: &NumberValue) -> String {
    let phrase = match (value.kind(), value.side()) {
        (NumberKind::Empty, _) => NumberPhrase::ExpectEmpty,
        (_, Side::Accepted) => NumberPhrase::ExpectAccepted,
        (NumberKind::BetweenSteps, Side::Refused) => NumberPhrase::ExpectOffStep,
        (_, Side::Refused) => NumberPhrase::ExpectRefused,
        (NumberKind::BetweenSteps, Side::Depends) => NumberPhrase::ExpectFiner,
        (_, Side::Depends) => NumberPhrase::ExpectSameNumber,
    };
    let number = value
        .number()
        .map_or_else(String::new, |number| number.written(range.separator()));
    fill(
        pattern_number_phrase(phrase),
        &[("bounds", &bounds(range)), ("number", &number)],
    )
}

pub(super) fn set_name(range: NumberRange) -> String {
    fill(
        pattern_number_phrase(NumberPhrase::SetName),
        &[("bounds", &bounds(range))],
    )
}

/// The range in words, its numbers the way the field writes them: `1 to 100`,
/// `at least 0,01`, `0 to 100 in steps of 5`.
fn bounds(range: NumberRange) -> String {
    let written = |number: Option<Decimal>| {
        number.map_or_else(String::new, |number| number.written(range.separator()))
    };
    let phrase = match (range.min(), range.max()) {
        (Some(_), Some(_)) => NumberPhrase::BoundsBetween,
        (Some(_), None) => NumberPhrase::BoundsAtLeast,
        (None, _) => NumberPhrase::BoundsAtMost,
    };
    let bounds = fill(
        pattern_number_phrase(phrase),
        &[
            ("min", &written(range.min())),
            ("max", &written(range.max())),
        ],
    );
    if range.step().is_none() {
        return bounds;
    }
    fill(
        pattern_number_phrase(NumberPhrase::InSteps),
        &[("bounds", &bounds), ("step", &written(range.step()))],
    )
}

/// The options that say `range`. A number is written with a dot there
/// whatever the field writes, because that is how the command reads one.
pub(super) fn command(range: NumberRange) -> String {
    let option = |phrase, number: Option<Decimal>| {
        number.map_or_else(String::new, |number| {
            fill(
                pattern_number_phrase(phrase),
                &[("number", &number.written(Separator::Dot))],
            )
        })
    };
    let separator = match range.separator() {
        Separator::Dot => String::new(),
        other @ Separator::Comma => fill(
            pattern_number_phrase(NumberPhrase::CommandSeparator),
            &[("separator", other.id())],
        ),
    };
    super::length::COMMAND.to_owned()
        + &option(NumberPhrase::CommandMin, range.min())
        + &option(NumberPhrase::CommandMax, range.max())
        + &option(NumberPhrase::CommandStep, range.step())
        + &separator
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use nkb_core::boundary::{FieldRule, MadeValue, values};

    fn range(min: &str, max: &str, step: &str, separator: Separator) -> NumberRange {
        let number = |text: &str| Decimal::parse(text).ok();
        NumberRange::new(number(min), number(max), number(step), separator).expect("a range")
    }

    fn expected_of(range: NumberRange, id: &str) -> String {
        let value = values(FieldRule::Number(range))
            .into_iter()
            .find(|value| value.id() == id)
            .unwrap_or_else(|| panic!("no value called {id}"));
        match value {
            MadeValue::Number(value) => expected(range, &value),
            other => panic!("not a number: {other:?}"),
        }
    }

    #[test]
    fn a_range_is_named_with_the_numbers_as_the_field_writes_them() {
        let named = |min, max, step, separator| set_name(range(min, max, step, separator));
        assert_eq!(
            named("1", "100", "", Separator::Dot),
            "Number range: 1 to 100"
        );
        assert_eq!(
            named("0.01", "", "", Separator::Comma),
            "Number range: at least 0,01"
        );
        assert_eq!(
            named("", "100", "0.5", Separator::Dot),
            "Number range: at most 100 in steps of 0.5"
        );
    }

    #[test]
    fn the_command_writes_a_dot_and_names_the_comma() {
        assert_eq!(
            command(range("-1.50", "100", "0.5", Separator::Comma)),
            "nkb boundary --min-number -1.50 --max-number 100 --step 0.5 --decimal-separator comma"
        );
        assert_eq!(
            command(range("", "100", "", Separator::Dot)),
            "nkb boundary --max-number 100"
        );
    }

    #[test]
    fn what_to_expect_says_what_may_not_happen_where_the_field_may_choose() {
        let money = range("0.01", "1000", "", Separator::Dot);
        assert_eq!(
            expected_of(money, "max"),
            "Accepted: the field takes 0.01 to 1000."
        );
        assert_eq!(
            expected_of(money, "above-max"),
            "Refused, with a message that says why: the field takes 0.01 to 1000. Never changed to a number inside the range without a word."
        );
        assert_eq!(
            expected_of(money, "exponent"),
            "Taken as 1000, or refused. Never taken as another number."
        );
        assert!(expected_of(money, "between-steps").starts_with("Accepted as it is, or refused"));
        let steps = range("0", "100", "5", Separator::Dot);
        assert_eq!(
            expected_of(steps, "between-steps"),
            "Refused, with a message that says why: the field takes 0 to 100 in steps of 5. Never rounded without a word."
        );
    }
}
