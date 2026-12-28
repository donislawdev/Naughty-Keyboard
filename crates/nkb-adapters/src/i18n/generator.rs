//! The words of the generator window (`ux-spec.md` 6 Q, `D178`, `D217`): the
//! rule a field states, typed in two or three lines with one or two choices,
//! and the values that test it.
//!
//! # What is said here, and what is not
//!
//! The window's own words: its labels, what its keys do, why what is typed
//! gives no values. What a value is called and what the set is called are not
//! here - those are `boundary_text`'s, English whatever language the palette
//! speaks, because they go into a ticket.
//!
//! # A count stands after its label
//!
//! `bytes: 50`, never "50 bytes": the window has no mechanism for plurals, and
//! a language with three forms would need one (`D80`).

use nkb_app::advance_sequence::{RuleSide, ValueSource};
use nkb_core::boundary::date::{DateProblem, parse_day};
use nkb_core::boundary::number::NumberProblem;
use nkb_core::boundary::{
    Content, DateNotation, Generator, LimitProblem, MAX_LIMIT, MadeValue, Separator, Side, Unit,
};

use super::fill::fill;
use crate::generator_form::FormProblem;
use crate::language::said;

/// The words of the window that carry nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeneratorLabel {
    /// The window's title for each generator, which the system shows in the
    /// task switcher.
    LengthTitle,
    NumberTitle,
    DateTitle,
    /// The heading in the window's header, and the name of the row that opens
    /// the window from the value window.
    LengthHeading,
    NumberHeading,
    DateHeading,
    /// What the row in the value window says beside its name.
    LengthDetail,
    NumberDetail,
    DateDetail,
    /// What it says in place of that when it offers the rule the field in the
    /// page declares - the extension's panel only (`D209`).
    LengthFromField,
    RangeFromField,
    /// The lines of a length limit.
    Most,
    Least,
    /// The lines of a range of numbers.
    From,
    To,
    Step,
    /// The lines of a range of days.
    FirstDay,
    LastDay,
    /// The label of the choice between the four units, and the units.
    Unit,
    UnitGraphemes,
    UnitCodePoints,
    UnitUtf16,
    UnitBytes,
    /// The label of the choice of what the field takes, and what it may be.
    Content,
    ContentText,
    ContentEmail,
    ContentUrl,
    /// The label of the choice of the decimal sign, and the two signs.
    DecimalSign,
    DecimalDot,
    DecimalComma,
    /// The label of the choice of how the field writes a day. Its options are
    /// one day written the four ways.
    Notation,
    Use,
    /// What the button does, as UI Automation reads it.
    UseAction,
    KeyTab,
    /// What Tab does.
    OtherField,
    /// What the left and right arrows do.
    ChangeChoice,
    /// What the up and down arrows do.
    StartAt,
    /// Beside a value a field that keeps to a range takes, and one it does
    /// not. Not "inside the range": 31 February is in no range, and a number
    /// between two steps is inside one and still not taken.
    Allowed,
    NotAllowed,
    /// Beside a value the rule does not decide.
    Depends,
}

fn pattern_generator_label(label: GeneratorLabel) -> &'static str {
    said!(match label {
        GeneratorLabel::LengthTitle => "Naughty Keyboard - length limit",
        GeneratorLabel::NumberTitle => "Naughty Keyboard - number range",
        GeneratorLabel::DateTitle => "Naughty Keyboard - date range",
        GeneratorLabel::LengthHeading => "Length limit",
        GeneratorLabel::NumberHeading => "Number range",
        GeneratorLabel::DateHeading => "Date range",
        GeneratorLabel::LengthDetail => "Values that test how much text a field takes",
        GeneratorLabel::NumberDetail => "Values that test which numbers a field takes",
        GeneratorLabel::DateDetail => "Values that test which days a field takes",
        GeneratorLabel::LengthFromField => "The limit the field in the page declares",
        GeneratorLabel::RangeFromField => "The range the field in the page declares",
        GeneratorLabel::Most => "At most",
        GeneratorLabel::Least => "At least",
        GeneratorLabel::From => "From",
        GeneratorLabel::To => "To",
        GeneratorLabel::Step => "In steps of",
        GeneratorLabel::FirstDay => "First day",
        GeneratorLabel::LastDay => "Last day",
        GeneratorLabel::Unit => "Counted in",
        GeneratorLabel::UnitGraphemes => "Graphemes",
        GeneratorLabel::UnitCodePoints => "Code points",
        GeneratorLabel::UnitUtf16 => "UTF-16 units",
        GeneratorLabel::UnitBytes => "Bytes",
        GeneratorLabel::Content => "The field takes",
        GeneratorLabel::ContentText => "Any text",
        GeneratorLabel::ContentEmail => "E-mail address",
        GeneratorLabel::ContentUrl => "Web address",
        GeneratorLabel::DecimalSign => "Decimal sign",
        GeneratorLabel::DecimalDot => "Dot, 1.5",
        GeneratorLabel::DecimalComma => "Comma, 1,5",
        GeneratorLabel::Notation => "Days written as",
        GeneratorLabel::Use => "Use these values",
        GeneratorLabel::UseAction => "Use these values in the palette",
        GeneratorLabel::KeyTab => "Tab",
        GeneratorLabel::OtherField => "Move between the lines and the choices",
        GeneratorLabel::ChangeChoice => "Change the choice",
        GeneratorLabel::StartAt => "Choose the value to start from",
        GeneratorLabel::Allowed => "allowed",
        GeneratorLabel::NotAllowed => "not allowed",
        GeneratorLabel::Depends => "depends on the field",
    })
}

/// A label of the window, ready to show.
#[must_use]
pub fn generator_label(label: GeneratorLabel) -> &'static str {
    pattern_generator_label(label)
}

/// The window's title while it is `generator`'s.
#[must_use]
pub fn generator_title(generator: Generator) -> &'static str {
    pattern_generator_label(match generator {
        Generator::Length => GeneratorLabel::LengthTitle,
        Generator::Number => GeneratorLabel::NumberTitle,
        Generator::Date => GeneratorLabel::DateTitle,
    })
}

/// What `generator` is called, in the window's header and in the list.
#[must_use]
pub fn generator_heading(generator: Generator) -> &'static str {
    pattern_generator_label(match generator {
        Generator::Length => GeneratorLabel::LengthHeading,
        Generator::Number => GeneratorLabel::NumberHeading,
        Generator::Date => GeneratorLabel::DateHeading,
    })
}

/// What `generator` is for, beside its name in the list - or, where it offers
/// the rule the field in the page declares, where that rule is from.
#[must_use]
pub fn generator_detail(generator: Generator, from_field: bool) -> &'static str {
    pattern_generator_label(match (generator, from_field) {
        (Generator::Length, false) => GeneratorLabel::LengthDetail,
        (Generator::Number, false) => GeneratorLabel::NumberDetail,
        (Generator::Date, false) => GeneratorLabel::DateDetail,
        (Generator::Length, true) => GeneratorLabel::LengthFromField,
        (Generator::Number | Generator::Date, true) => GeneratorLabel::RangeFromField,
    })
}

/// The labels of the lines `generator` has, in the order they stand.
#[must_use]
pub(crate) const fn generator_lines(generator: Generator) -> &'static [GeneratorLabel] {
    match generator {
        Generator::Length => &[GeneratorLabel::Most, GeneratorLabel::Least],
        Generator::Number => &[
            GeneratorLabel::From,
            GeneratorLabel::To,
            GeneratorLabel::Step,
        ],
        Generator::Date => &[GeneratorLabel::FirstDay, GeneratorLabel::LastDay],
    }
}

/// The choices `generator` has, in the order they stand: the label of each and
/// its options, in the order of the core's own lists.
#[must_use]
pub(crate) fn generator_choices(generator: Generator) -> Vec<(GeneratorLabel, Vec<String>)> {
    let named = |label| pattern_generator_label(label).to_owned();
    match generator {
        Generator::Length => vec![
            (
                GeneratorLabel::Unit,
                Unit::ALL
                    .into_iter()
                    .map(|unit| match unit {
                        Unit::Graphemes => named(GeneratorLabel::UnitGraphemes),
                        Unit::CodePoints => named(GeneratorLabel::UnitCodePoints),
                        Unit::Utf16 => named(GeneratorLabel::UnitUtf16),
                        Unit::Bytes => named(GeneratorLabel::UnitBytes),
                    })
                    .collect(),
            ),
            (
                GeneratorLabel::Content,
                Content::ALL
                    .into_iter()
                    .map(|content| match content {
                        Content::Text => named(GeneratorLabel::ContentText),
                        Content::Email => named(GeneratorLabel::ContentEmail),
                        Content::Url => named(GeneratorLabel::ContentUrl),
                    })
                    .collect(),
            ),
        ],
        Generator::Number => vec![(
            GeneratorLabel::DecimalSign,
            Separator::ALL
                .into_iter()
                .map(|separator| match separator {
                    Separator::Dot => named(GeneratorLabel::DecimalDot),
                    Separator::Comma => named(GeneratorLabel::DecimalComma),
                })
                .collect(),
        )],
        Generator::Date => vec![(GeneratorLabel::Notation, notations())],
    }
}

/// The four ways of writing a day, as one day written each way: a name such as
/// "day first" leaves the dots and the slashes to be guessed. The day is one
/// nobody reads two ways.
fn notations() -> Vec<String> {
    let sample = parse_day("2026-12-31");
    DateNotation::ALL
        .into_iter()
        .map(|notation| {
            sample.map_or_else(|| notation.id().to_owned(), |day| notation.written(day))
        })
        .collect()
}

/// What a field that keeps to its rule does with a value of `generator`, in
/// the words the window and the palette write beside it.
///
/// Of a length the words are about the length and nothing else: a field that
/// must be filled in still refuses the empty value, which is inside a limit
/// with no least.
#[must_use]
pub fn made_side(generator: Generator, side: Side) -> &'static str {
    match (generator, side) {
        (Generator::Length, Side::Accepted) => super::palette::limit_side(true),
        (Generator::Length, Side::Refused) => super::palette::limit_side(false),
        (Generator::Number | Generator::Date, Side::Accepted) => {
            pattern_generator_label(GeneratorLabel::Allowed)
        }
        (Generator::Number | Generator::Date, Side::Refused) => {
            pattern_generator_label(GeneratorLabel::NotAllowed)
        }
        (_, Side::Depends) => pattern_generator_label(GeneratorLabel::Depends),
    }
}

/// [`made_side`] of a value the palette holds, which carries the kind of its rule.
#[must_use]
pub fn rule_side(made: RuleSide) -> &'static str {
    made_side(made.generator, made.side)
}

/// How long a value is, counted the way its limit is: `bytes: 49`.
#[must_use]
pub(crate) fn generator_length(unit: Unit, length: u32) -> String {
    let line = match unit {
        Unit::Graphemes => GeneratorLine::LengthGraphemes,
        Unit::CodePoints => GeneratorLine::LengthCodePoints,
        Unit::Utf16 => GeneratorLine::LengthUtf16,
        Unit::Bytes => GeneratorLine::LengthBytes,
    };
    fill(
        pattern_generator_line(line),
        &[("length", &length.to_string())],
    )
}

/// A line of the window that carries numbers, or says why there are no values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GeneratorLine {
    /// How much the values of a length limit come to together.
    Account,
    /// How many values there are, where what they weigh says nothing.
    Count,
    /// The length of one value, in the unit of the limit.
    LengthGraphemes,
    LengthCodePoints,
    LengthUtf16,
    LengthBytes,
    /// Nothing is typed yet: what to type, and what comes of it.
    NoLength,
    NoNumber,
    NoDay,
    MostOutOfRange,
    LeastOutOfRange,
    LeastAboveMost,
    /// No address is as short as the limit.
    TooShortForEmail,
    TooShortForUrl,
    FromAboveTo,
    StepNotPositive,
    NumberUnfinished,
    FirstAfterLast,
    DayUnfinished,
    NoSuchDay,
}

fn pattern_generator_line(line: GeneratorLine) -> &'static str {
    said!(match line {
        // The dot itself, not its escape: `ux-spec.md` 6 holds this pattern
        // byte for byte, as it holds the arrows of the value window's keys.
        GeneratorLine::Account => "values: {values} · code points: {code_points} · bytes: {bytes}",
        GeneratorLine::Count => "values: {values}",
        GeneratorLine::LengthGraphemes => "graphemes: {length}",
        GeneratorLine::LengthCodePoints => "code points: {length}",
        GeneratorLine::LengthUtf16 => "UTF-16 units: {length}",
        GeneratorLine::LengthBytes => "bytes: {length}",
        GeneratorLine::NoLength => {
            "Type the limit the field states. The values worth trying are listed here: nothing, then one under, exactly at and one over each bound."
        }
        GeneratorLine::NoNumber => {
            "Type the least and the most the field takes, or one of them. The values worth trying are listed here: just under, exactly at and just over each bound, then the same number written other ways."
        }
        GeneratorLine::NoDay => {
            "Type the first and the last day the field takes, or one of them, as 2026-12-31. The values worth trying are listed here: the day before, the day itself and the day after each, then one day written other ways."
        }
        GeneratorLine::MostOutOfRange => "The most a field takes is a number from 1 to {limit}.",
        GeneratorLine::LeastOutOfRange => "The least a field takes is a number from 1 to {limit}.",
        GeneratorLine::LeastAboveMost => "The least is more than the most, so no length fits both.",
        GeneratorLine::TooShortForEmail => {
            "The shortest e-mail address made here is {limit} characters long. Type a number of {limit} or more."
        }
        GeneratorLine::TooShortForUrl => {
            "The shortest web address made here is {limit} characters long. Type a number of {limit} or more."
        }
        GeneratorLine::FromAboveTo => "From is more than To, so no number fits both.",
        GeneratorLine::StepNotPositive => "A step is a number above 0.",
        GeneratorLine::NumberUnfinished => "A minus needs a number after it.",
        GeneratorLine::FirstAfterLast => "The first day is after the last, so no day fits both.",
        GeneratorLine::DayUnfinished => "Type the whole day: year, month and day, as 2026-12-31.",
        GeneratorLine::NoSuchDay => "There is no such day in the calendar.",
    })
}

/// How much the values of a length limit come to together: how many there are,
/// and their sizes added up - what `nkb boundary` says before it prints them.
#[must_use]
pub fn length_account(values: &[MadeValue]) -> String {
    let (code_points, bytes) = values.iter().fold((0usize, 0usize), |sum, value| {
        let sizes = value.sizes();
        (
            sum.0.saturating_add(sizes.code_points),
            sum.1.saturating_add(sizes.bytes),
        )
    });
    fill(
        pattern_generator_line(GeneratorLine::Account),
        &[
            ("values", &values.len().to_string()),
            ("code_points", &code_points.to_string()),
            ("bytes", &bytes.to_string()),
        ],
    )
}

/// How many values there are.
#[must_use]
pub fn generator_count(values: usize) -> String {
    fill(
        pattern_generator_line(GeneratorLine::Count),
        &[("values", &values.to_string())],
    )
}

/// Why what is typed gives no values, where the values would be listed.
#[must_use]
pub(crate) fn generator_problem(problem: FormProblem) -> String {
    let (line, limit) = match problem {
        FormProblem::Length(problem) => match problem {
            LimitProblem::NoBound => (GeneratorLine::NoLength, MAX_LIMIT),
            LimitProblem::MaxOutOfRange => (GeneratorLine::MostOutOfRange, MAX_LIMIT),
            LimitProblem::MinOutOfRange => (GeneratorLine::LeastOutOfRange, MAX_LIMIT),
            LimitProblem::MinAboveMax => (GeneratorLine::LeastAboveMost, MAX_LIMIT),
            LimitProblem::TooShortFor(content) => (
                match content {
                    Content::Url => GeneratorLine::TooShortForUrl,
                    // No limit is too short for any text.
                    Content::Email | Content::Text => GeneratorLine::TooShortForEmail,
                },
                content.shortest(),
            ),
        },
        FormProblem::Number(problem) => match problem {
            NumberProblem::NoBound => (GeneratorLine::NoNumber, 0),
            NumberProblem::MinAboveMax => (GeneratorLine::FromAboveTo, 0),
            NumberProblem::StepNotPositive => (GeneratorLine::StepNotPositive, 0),
        },
        FormProblem::Date(problem) => match problem {
            DateProblem::NoBound => (GeneratorLine::NoDay, 0),
            DateProblem::FirstAfterLast => (GeneratorLine::FirstAfterLast, 0),
        },
        FormProblem::NumberUnfinished => (GeneratorLine::NumberUnfinished, 0),
        FormProblem::DayUnfinished => (GeneratorLine::DayUnfinished, 0),
        FormProblem::NoSuchDay(_) => (GeneratorLine::NoSuchDay, 0),
    };
    fill(
        pattern_generator_line(line),
        &[("limit", &limit.to_string())],
    )
}

/// What a command prints, of the two things a failed copy sends the tester
/// to the command line for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Printed {
    /// The facts of the report block.
    Facts,
    /// The value itself.
    Value,
}

fn pattern_printed(printed: Printed) -> &'static str {
    match printed {
        Printed::Facts => "nkb show {pack}",
        Printed::Value => "nkb emit {pack}",
    }
}

/// The command that prints what could not be copied: of a pack, the command
/// that shows or prints it, and of the values made for a rule, the one
/// command that makes them, which prints both.
pub(super) fn printed_by(source: &ValueSource, printed: Printed) -> String {
    match source {
        ValueSource::Pack(pack) => fill(pattern_printed(printed), &[("pack", pack)]),
        ValueSource::Rule(rule) => crate::boundary_text::command(*rule),
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use nkb_core::boundary::{FieldRule, Limit, values};

    fn at_most_fifty_bytes() -> FieldRule {
        FieldRule::Length(Limit::new(Unit::Bytes, None, Some(50)).expect("a limit"))
    }

    #[test]
    fn a_failed_copy_names_the_command_that_prints_the_value() {
        let pack = ValueSource::Pack("whitespace".to_owned());
        assert_eq!(printed_by(&pack, Printed::Facts), "nkb show whitespace");
        assert_eq!(printed_by(&pack, Printed::Value), "nkb emit whitespace");
        for printed in [Printed::Facts, Printed::Value] {
            assert_eq!(
                printed_by(&ValueSource::Rule(at_most_fifty_bytes()), printed),
                "nkb boundary --max-length 50 --unit bytes"
            );
        }
    }

    #[test]
    fn a_length_stands_after_the_name_of_its_unit() {
        assert_eq!(generator_length(Unit::Bytes, 49), "bytes: 49");
        assert_eq!(generator_length(Unit::Graphemes, 1), "graphemes: 1");
        assert_eq!(generator_length(Unit::CodePoints, 0), "code points: 0");
        assert_eq!(generator_length(Unit::Utf16, 100), "UTF-16 units: 100");
    }

    /// The numbers `nkb boundary --max-length 50 --unit bytes` prints.
    #[test]
    fn the_account_of_a_length_names_all_three_counts() {
        assert_eq!(
            length_account(&values(at_most_fifty_bytes())),
            "values: 19 \u{b7} code points: 542 \u{b7} bytes: 900"
        );
        assert_eq!(generator_count(17), "values: 17");
    }

    #[test]
    fn every_problem_has_a_sentence_of_its_own_with_every_place_filled() {
        let problems = [
            FormProblem::Length(LimitProblem::NoBound),
            FormProblem::Length(LimitProblem::MaxOutOfRange),
            FormProblem::Length(LimitProblem::MinOutOfRange),
            FormProblem::Length(LimitProblem::MinAboveMax),
            FormProblem::Length(LimitProblem::TooShortFor(Content::Email)),
            FormProblem::Length(LimitProblem::TooShortFor(Content::Url)),
            FormProblem::Number(NumberProblem::NoBound),
            FormProblem::Number(NumberProblem::MinAboveMax),
            FormProblem::Number(NumberProblem::StepNotPositive),
            FormProblem::Date(DateProblem::NoBound),
            FormProblem::Date(DateProblem::FirstAfterLast),
            FormProblem::NumberUnfinished,
            FormProblem::DayUnfinished,
            FormProblem::NoSuchDay(0),
        ];
        let said: Vec<String> = problems.into_iter().map(generator_problem).collect();
        for (at, sentence) in said.iter().enumerate() {
            assert!(!sentence.contains(['{', '}']), "{sentence}");
            assert!(sentence.ends_with('.'), "{sentence}");
            assert!(
                !said[..at].contains(sentence),
                "two problems share a sentence: {sentence}"
            );
        }
        assert_eq!(
            said[1],
            "The most a field takes is a number from 1 to 100000."
        );
        assert_eq!(
            said[4],
            "The shortest e-mail address made here is 13 characters long. Type a number of 13 or more."
        );
    }

    #[test]
    fn the_choices_name_every_option_apart() {
        let options = |generator, at: usize| generator_choices(generator)[at].1.clone();
        assert_eq!(
            options(Generator::Length, 0),
            ["Graphemes", "Code points", "UTF-16 units", "Bytes"]
        );
        assert_eq!(
            options(Generator::Length, 1),
            ["Any text", "E-mail address", "Web address"]
        );
        assert_eq!(options(Generator::Number, 0), ["Dot, 1.5", "Comma, 1,5"]);
        assert_eq!(
            options(Generator::Date, 0),
            ["2026-12-31", "31.12.2026", "31/12/2026", "12/31/2026"]
        );
    }

    /// A field that breaks its rule and one that keeps to it are told apart in
    /// every generator, and what no rule decides is called neither.
    #[test]
    fn the_three_sides_have_words_of_their_own() {
        for generator in Generator::ALL {
            let said = [Side::Accepted, Side::Refused, Side::Depends]
                .map(|side| made_side(generator, side));
            assert!(said[0] != said[1] && said[1] != said[2] && said[0] != said[2]);
        }
        assert_eq!(
            made_side(Generator::Length, Side::Accepted),
            "inside the limit"
        );
        assert_eq!(made_side(Generator::Date, Side::Refused), "not allowed");
    }
}
