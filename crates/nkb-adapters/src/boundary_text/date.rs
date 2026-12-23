//! The words of the values made for a range of days.

use nkb_core::boundary::{DateKind, DateNotation, DateRange, DateValue, Side};
use nkb_core::calendar::Day;

use crate::i18n::fill;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DatePhrase {
    SetName,
    BoundsUntil,
    BoundsFrom,
    BoundsBetween,
    CommandMin,
    CommandMax,
    CommandNotation,
    ExpectAccepted,
    ExpectRefused,
    ExpectEmpty,
    ExpectNoSuchDay,
    /// A day of the range written another way.
    ExpectSameDay,
    ExpectEndOfDay,
}

fn pattern_date_phrase(phrase: DatePhrase) -> &'static str {
    match phrase {
        DatePhrase::SetName => "Date range: {bounds}",
        DatePhrase::BoundsUntil => "until {last}",
        DatePhrase::BoundsFrom => "from {first}",
        DatePhrase::BoundsBetween => "{first} to {last}",
        DatePhrase::CommandMin => " --min-date {day}",
        DatePhrase::CommandMax => " --max-date {day}",
        DatePhrase::CommandNotation => " --date-format {notation}",
        DatePhrase::ExpectAccepted => "Accepted: the field takes days {bounds}.",
        DatePhrase::ExpectRefused => {
            "Refused, with a message that says why: the field takes days {bounds}."
        }
        DatePhrase::ExpectEmpty => {
            "Refused where the field must be filled in. Where it may stay empty, saved as empty and never as today or 1970-01-01."
        }
        DatePhrase::ExpectNoSuchDay => {
            "Refused: there is no such day. Never saved as the first day of the next month."
        }
        DatePhrase::ExpectSameDay => "Taken as {day}, or refused. Never taken as another day.",
        DatePhrase::ExpectEndOfDay => {
            "Taken as {day}, or refused. Never moved to the day after by a time zone."
        }
    }
}

/// What a person calls a value of this kind. The day itself stands beside the
/// name everywhere the name does.
pub(super) fn value_name(kind: DateKind) -> &'static str {
    match kind {
        DateKind::Empty => "Empty value",
        DateKind::BeforeFirst => "The day before the first",
        DateKind::First => "The first day",
        DateKind::AfterFirst => "The day after the first",
        DateKind::BeforeLast => "The day before the last",
        DateKind::Last => "The last day",
        DateKind::AfterLast => "The day after the last",
        DateKind::LeapDay => "29 February",
        DateKind::NoSuchDay => "A day in no calendar",
        DateKind::Iso => "Year first",
        DateKind::Dotted => "Day first, with dots",
        DateKind::DayFirst => "Day first, with slashes",
        DateKind::MonthFirst => "Month first, with slashes",
        DateKind::ShortYear => "Two digits of the year",
        DateKind::NoLeadingZeros => "Without zeros in front",
        DateKind::EndOfDay => "The last second of the last day",
    }
}

/// What mishandling a value of this kind shows.
pub(super) fn breaks(kind: DateKind) -> &'static str {
    match kind {
        DateKind::Empty => {
            "A field that must be filled in, and code that saves an empty date as today or as the first day of 1970."
        }
        DateKind::BeforeFirst | DateKind::AfterLast => {
            "A check that is one day off, or that only the calendar in the page makes: a typed day outside the range is saved."
        }
        DateKind::First | DateKind::Last => {
            "A check written as before where it should be before or on: the bound itself is refused, most often because the last day is compared at midnight."
        }
        DateKind::AfterFirst | DateKind::BeforeLast => {
            "A check that is one day off, or a day moved by a time zone between the page and the server."
        }
        DateKind::LeapDay => {
            "A calendar of 28 days in every February, and code that adds a year and lands on a day that is not there."
        }
        DateKind::NoSuchDay => {
            "A parser that carries the extra days over: the day is saved as the first of the next month without a word."
        }
        DateKind::Iso | DateKind::Dotted => {
            "A parser that knows one way of writing a day and reads the numbers of another in its own order."
        }
        DateKind::DayFirst | DateKind::MonthFirst => {
            "A parser set to another country: both numbers are twelve or less, so the month and the day change places and nothing looks wrong."
        }
        DateKind::ShortYear => {
            "A year read as one of the first century, or put into the wrong hundred years."
        }
        DateKind::NoLeadingZeros => {
            "A check that counts characters instead of reading the day, and a parser that takes the numbers from fixed places."
        }
        DateKind::EndOfDay => {
            "A day moved to the next one when a time zone is added, and a last day that ends at midnight before it starts."
        }
    }
}

/// What a field that keeps to `range` does with `value`.
pub(super) fn expected(range: DateRange, value: &DateValue) -> String {
    let phrase = match (value.kind(), value.side()) {
        (DateKind::Empty, _) => DatePhrase::ExpectEmpty,
        (DateKind::NoSuchDay, _) => DatePhrase::ExpectNoSuchDay,
        (DateKind::EndOfDay, _) => DatePhrase::ExpectEndOfDay,
        (_, Side::Accepted) => DatePhrase::ExpectAccepted,
        (_, Side::Refused) => DatePhrase::ExpectRefused,
        (_, Side::Depends) => DatePhrase::ExpectSameDay,
    };
    fill(
        pattern_date_phrase(phrase),
        &[
            ("bounds", &bounds(range)),
            ("day", &value.day().map_or_else(String::new, iso)),
        ],
    )
}

pub(super) fn set_name(range: DateRange) -> String {
    fill(
        pattern_date_phrase(DatePhrase::SetName),
        &[("bounds", &bounds(range))],
    )
}

/// The range in words. Its days are always written the ISO way, which nobody
/// reads two ways, whatever the field under test writes.
fn bounds(range: DateRange) -> String {
    let phrase = match (range.first(), range.last()) {
        (Some(_), Some(_)) => DatePhrase::BoundsBetween,
        (Some(_), None) => DatePhrase::BoundsFrom,
        (None, _) => DatePhrase::BoundsUntil,
    };
    let written = |day: Option<Day>| day.map_or_else(String::new, iso);
    fill(
        pattern_date_phrase(phrase),
        &[
            ("first", &written(range.first())),
            ("last", &written(range.last())),
        ],
    )
}

fn iso(day: Day) -> String {
    DateNotation::Iso.written(day)
}

/// The options that say `range`.
pub(super) fn command(range: DateRange) -> String {
    let option = |phrase, day: Option<Day>| {
        day.map_or_else(String::new, |day| {
            fill(pattern_date_phrase(phrase), &[("day", &iso(day))])
        })
    };
    let notation = match range.notation() {
        DateNotation::Iso => String::new(),
        other => fill(
            pattern_date_phrase(DatePhrase::CommandNotation),
            &[("notation", other.id())],
        ),
    };
    super::length::COMMAND.to_owned()
        + &option(DatePhrase::CommandMin, range.first())
        + &option(DatePhrase::CommandMax, range.last())
        + &notation
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use nkb_core::boundary::date::parse_day;
    use nkb_core::boundary::{FieldRule, MadeValue, values};

    fn range(first: &str, last: &str, notation: DateNotation) -> DateRange {
        DateRange::new(parse_day(first), parse_day(last), notation).expect("a range")
    }

    fn expected_of(range: DateRange, id: &str) -> String {
        let value = values(FieldRule::Date(range))
            .into_iter()
            .find(|value| value.id() == id)
            .unwrap_or_else(|| panic!("no value called {id}"));
        match value {
            MadeValue::Date(value) => expected(range, &value),
            other => panic!("not a day: {other:?}"),
        }
    }

    #[test]
    fn a_range_is_named_and_commanded_with_days_nobody_reads_two_ways() {
        let year = range("2026-01-01", "2026-12-31", DateNotation::MonthFirst);
        assert_eq!(set_name(year), "Date range: 2026-01-01 to 2026-12-31");
        assert_eq!(
            command(year),
            "nkb boundary --min-date 2026-01-01 --max-date 2026-12-31 --date-format month-first"
        );
        let from = range("2026-01-01", "", DateNotation::Iso);
        assert_eq!(set_name(from), "Date range: from 2026-01-01");
        assert_eq!(command(from), "nkb boundary --min-date 2026-01-01");
        let until = range("", "2026-12-31", DateNotation::Iso);
        assert_eq!(set_name(until), "Date range: until 2026-12-31");
    }

    #[test]
    fn what_to_expect_names_the_day_a_text_stands_for() {
        let year = range("2026-01-01", "2026-12-31", DateNotation::Iso);
        assert_eq!(
            expected_of(year, "last"),
            "Accepted: the field takes days 2026-01-01 to 2026-12-31."
        );
        assert_eq!(
            expected_of(year, "after-last"),
            "Refused, with a message that says why: the field takes days 2026-01-01 to 2026-12-31."
        );
        assert_eq!(
            expected_of(year, "month-first"),
            "Taken as 2026-09-08, or refused. Never taken as another day."
        );
        assert_eq!(
            expected_of(year, "no-such-day"),
            "Refused: there is no such day. Never saved as the first day of the next month."
        );
    }
}
