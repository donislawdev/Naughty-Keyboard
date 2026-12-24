//! The rule of a field as a command reads it from its arguments: how long a
//! text may be (`--max-length`), which numbers are taken (`--min-number`) or
//! which days (`--min-date`), each with the options that go with it (`D177`,
//! `D178`, `D217`).
//!
//! One reader for `nkb boundary` and `nkb send`, so the two commands cannot
//! take one call two ways: the same words are refused, with the same
//! sentences, and the same choice is the default.
//!
//! # One rule in one call
//!
//! The options of a length, of a range of numbers and of a range of days ask
//! for three different sets. Two kinds in one call are refused rather than
//! answered with one of them, or with both in a document that names one rule.

use nkb_core::boundary::date::{DateProblem, parse_day};
use nkb_core::boundary::decimal::{MAX_PLACES, MAX_WHOLE_DIGITS};
use nkb_core::boundary::number::NumberProblem;
use nkb_core::boundary::{
    Content, DateNotation, DateRange, Decimal, DecimalProblem, FieldRule, Generator, Limit,
    LimitProblem, MAX_LIMIT, NumberRange, Separator, Unit,
};
use nkb_core::calendar::Day;

/// Two lines on standard error: what is wrong, and what to do about it.
pub(crate) type Refusal = [String; 2];

/// An option that gives a part of a rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RuleOption {
    MaxLength,
    MinLength,
    Unit,
    Content,
    MinNumber,
    MaxNumber,
    Step,
    DecimalSeparator,
    MinDate,
    MaxDate,
    DateFormat,
}

impl RuleOption {
    pub(crate) const ALL: [Self; 11] = [
        Self::MaxLength,
        Self::MinLength,
        Self::Unit,
        Self::Content,
        Self::MinNumber,
        Self::MaxNumber,
        Self::Step,
        Self::DecimalSeparator,
        Self::MinDate,
        Self::MaxDate,
        Self::DateFormat,
    ];

    pub(crate) fn of(option: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|one| one.option() == option)
    }

    pub(crate) const fn option(self) -> &'static str {
        match self {
            Self::MaxLength => "--max-length",
            Self::MinLength => "--min-length",
            Self::Unit => "--unit",
            Self::Content => "--content",
            Self::MinNumber => "--min-number",
            Self::MaxNumber => "--max-number",
            Self::Step => "--step",
            Self::DecimalSeparator => "--decimal-separator",
            Self::MinDate => "--min-date",
            Self::MaxDate => "--max-date",
            Self::DateFormat => "--date-format",
        }
    }

    /// Which of the three rules the option belongs to.
    const fn generator(self) -> Generator {
        match self {
            Self::MaxLength | Self::MinLength | Self::Unit | Self::Content => Generator::Length,
            Self::MinNumber | Self::MaxNumber | Self::Step | Self::DecimalSeparator => {
                Generator::Number
            }
            Self::MinDate | Self::MaxDate | Self::DateFormat => Generator::Date,
        }
    }
}

/// The parts of a rule the arguments gave, as far as they gave them.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct RuleWishes {
    /// Every option given, in the order it was.
    given: Vec<RuleOption>,
    max_length: Option<u32>,
    min_length: Option<u32>,
    unit: Option<Unit>,
    content: Option<Content>,
    min_number: Option<Decimal>,
    max_number: Option<Decimal>,
    step: Option<Decimal>,
    separator: Option<Separator>,
    min_date: Option<Day>,
    max_date: Option<Day>,
    notation: Option<DateNotation>,
}

/// Where to look when a call is wrong.
pub(crate) fn see_help(command: &str) -> String {
    format!("Run 'nkb {command} --help' to see what is available.")
}

/// A whole number from 1 to the largest limit, written in plain digits.
///
/// Digits only, checked before the number is read: the standard reading of a
/// number also takes a plus sign, and `+50` is a typing mistake here rather
/// than a limit.
fn length(word: &str) -> Option<u32> {
    if word.is_empty() || !word.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    word.parse()
        .ok()
        .filter(|number| (1..=MAX_LIMIT).contains(number))
}

fn out_of_range(option: &str) -> String {
    format!("{option} needs a whole number from 1 to {MAX_LIMIT}")
}

/// The option being read, and the command it was given to, for the sentences
/// that say what is wrong with the word after it.
#[derive(Clone, Copy)]
struct Reading<'a> {
    option: &'static str,
    command: &'a str,
    word: Option<&'a str>,
}

impl Reading<'_> {
    /// `needed`, and what was given instead where something was.
    fn refusal(self, needed: &str) -> Refusal {
        let said = self.word.map_or_else(
            || format!("{needed}."),
            |word| format!("{needed}, got '{word}'."),
        );
        [said, see_help(self.command)]
    }

    fn length(self) -> Result<u32, Refusal> {
        self.word
            .and_then(length)
            .ok_or_else(|| self.refusal(&out_of_range(self.option)))
    }

    /// A number written with a dot, whatever the field writes: a comma would
    /// be a guess between a decimal sign and one that sets thousands apart.
    fn number(self) -> Result<Decimal, Refusal> {
        let option = self.option;
        Decimal::parse(self.word.unwrap_or_default()).map_err(|problem| match problem {
            DecimalProblem::NotANumber => self.refusal(&format!(
                "{option} needs a number such as 100, -5 or 0.01, with a dot as the decimal sign"
            )),
            DecimalProblem::TooLong => self.refusal(&format!(
                "{option} takes up to {MAX_WHOLE_DIGITS} digits before the dot and {MAX_PLACES} after it"
            )),
        })
    }

    fn day(self) -> Result<Day, Refusal> {
        self.word.and_then(parse_day).ok_or_else(|| {
            self.refusal(&format!(
                "{} needs a day of the calendar written as 2026-12-31",
                self.option
            ))
        })
    }

    /// One of a few words. `what` is what they name.
    fn one_of<T: Copy, const N: usize>(
        self,
        what: &str,
        all: [T; N],
        id: fn(T) -> &'static str,
    ) -> Result<T, Refusal> {
        let word = self.word.unwrap_or_default();
        all.into_iter().find(|&one| id(one) == word).ok_or_else(|| {
            let said = self.word.map_or_else(
                || format!("{} needs a name.", self.option),
                |word| format!("unknown {what} '{word}'"),
            );
            let words: Vec<&str> = all.into_iter().map(id).collect();
            [said, format!("Available: {}.", words.join(", "))]
        })
    }
}

impl RuleWishes {
    /// Takes the word after `option`. An option given twice is refused rather
    /// than settled quietly, because the two bounds of a rule are easy to
    /// mistype for each other.
    pub(crate) fn take(
        &mut self,
        option: RuleOption,
        word: Option<&str>,
        command: &str,
    ) -> Result<(), Refusal> {
        let typed = option.option();
        if self.given.contains(&option) {
            return Err([format!("{typed} was given twice."), see_help(command)]);
        }
        let read = Reading {
            option: typed,
            command,
            word,
        };
        match option {
            RuleOption::MaxLength => self.max_length = Some(read.length()?),
            RuleOption::MinLength => self.min_length = Some(read.length()?),
            RuleOption::Unit => self.unit = Some(read.one_of("unit", Unit::ALL, Unit::id)?),
            RuleOption::Content => {
                self.content = Some(read.one_of("content", Content::ALL, Content::id)?);
            }
            RuleOption::MinNumber => self.min_number = Some(read.number()?),
            RuleOption::MaxNumber => self.max_number = Some(read.number()?),
            RuleOption::Step => self.step = Some(read.number()?),
            RuleOption::DecimalSeparator => {
                self.separator =
                    Some(read.one_of("decimal separator", Separator::ALL, Separator::id)?);
            }
            RuleOption::MinDate => self.min_date = Some(read.day()?),
            RuleOption::MaxDate => self.max_date = Some(read.day()?),
            RuleOption::DateFormat => {
                self.notation =
                    Some(read.one_of("date format", DateNotation::ALL, DateNotation::id)?);
            }
        }
        self.given.push(option);
        Ok(())
    }

    /// Whether any part of a rule was given.
    pub(crate) const fn any(&self) -> bool {
        !self.given.is_empty()
    }

    /// The rule these parts come to, with the default of every choice that was
    /// not made: any text counted in graphemes, a decimal dot, days as
    /// 2026-12-31.
    pub(crate) fn settled(&self, command: &str) -> Result<FieldRule, Refusal> {
        let Some(&first) = self.given.first() else {
            return Err([
                "give the rule of the field: --max-length, --max-number or --max-date, or the least of the same."
                    .to_owned(),
                see_help(command),
            ]);
        };
        if let Some(other) = self
            .given
            .iter()
            .find(|one| one.generator() != first.generator())
        {
            return Err([
                format!(
                    "{} and {} belong to two different rules.",
                    first.option(),
                    other.option()
                ),
                "One run answers one: a length, a range of numbers or a range of days.".to_owned(),
            ]);
        }
        match first.generator() {
            Generator::Length => self.limit(command),
            Generator::Number => self.number_range(command),
            Generator::Date => self.date_range(command),
        }
    }

    fn limit(&self, command: &str) -> Result<FieldRule, Refusal> {
        Limit::new(
            self.unit.unwrap_or(Unit::Graphemes),
            self.min_length,
            self.max_length,
        )
        .and_then(|limit| limit.of_content(self.content.unwrap_or(Content::Text)))
        .map(FieldRule::Length)
        .map_err(|problem| match problem {
            LimitProblem::NoBound => no_bound(
                "limit",
                RuleOption::MaxLength,
                RuleOption::MinLength,
                command,
            ),
            LimitProblem::MinAboveMax => [
                format!(
                    "--min-length {} is above --max-length {}.",
                    self.min_length.unwrap_or_default(),
                    self.max_length.unwrap_or_default()
                ),
                LEAST_ABOVE_MOST.to_owned(),
            ],
            LimitProblem::TooShortFor(content) => [
                format!(
                    "--content {} makes addresses of {} or more, and this limit asks for none that long.",
                    content.id(),
                    content.shortest()
                ),
                "Give a higher limit, or leave --content out.".to_owned(),
            ],
            // `length` lets no such number through. Said all the same, so that
            // the two checks drifting apart is a sentence, not a crash.
            LimitProblem::MinOutOfRange | LimitProblem::MaxOutOfRange => {
                [out_of_range("a limit"), see_help(command)]
            }
        })
    }

    fn number_range(&self, command: &str) -> Result<FieldRule, Refusal> {
        NumberRange::new(
            self.min_number,
            self.max_number,
            self.step,
            self.separator.unwrap_or(Separator::Dot),
        )
        .map(FieldRule::Number)
        .map_err(|problem| match problem {
            NumberProblem::NoBound => no_bound(
                "range",
                RuleOption::MinNumber,
                RuleOption::MaxNumber,
                command,
            ),
            NumberProblem::MinAboveMax => [
                format!(
                    "--min-number {} is above --max-number {}.",
                    written(self.min_number),
                    written(self.max_number)
                ),
                LEAST_ABOVE_MOST.to_owned(),
            ],
            NumberProblem::StepNotPositive => [
                format!(
                    "--step needs a number above 0, got '{}'.",
                    written(self.step)
                ),
                see_help(command),
            ],
        })
    }

    fn date_range(&self, command: &str) -> Result<FieldRule, Refusal> {
        DateRange::new(
            self.min_date,
            self.max_date,
            self.notation.unwrap_or(DateNotation::Iso),
        )
        .map(FieldRule::Date)
        .map_err(|problem| match problem {
            DateProblem::NoBound => {
                no_bound("range", RuleOption::MinDate, RuleOption::MaxDate, command)
            }
            DateProblem::FirstAfterLast => {
                let day = |day: Option<Day>| {
                    day.map_or_else(String::new, |day| DateNotation::Iso.written(day))
                };
                [
                    format!(
                        "--min-date {} is after --max-date {}.",
                        day(self.min_date),
                        day(self.max_date)
                    ),
                    "The first day a field takes cannot be after the last.".to_owned(),
                ]
            }
        })
    }
}

const LEAST_ABOVE_MOST: &str = "The least a field takes cannot be more than the most.";

fn written(number: Option<Decimal>) -> String {
    number.map_or_else(String::new, |number| number.written(Separator::Dot))
}

/// A choice that goes with a rule, and no bound of the rule itself.
fn no_bound(what: &str, one: RuleOption, other: RuleOption, command: &str) -> Refusal {
    [
        format!(
            "give the {what} of the field: {}, {} or both.",
            one.option(),
            other.option()
        ),
        see_help(command),
    ]
}

#[cfg(test)]
#[allow(
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use nkb_adapters::boundary_text::command;

    fn settled(words: &[&str]) -> Result<FieldRule, Refusal> {
        let mut wishes = RuleWishes::default();
        for pair in words.chunks(2) {
            let option = RuleOption::of(pair[0])
                .unwrap_or_else(|| panic!("{} is no option of a rule", pair[0]));
            wishes.take(option, pair.get(1).copied(), "send")?;
        }
        wishes.settled("send")
    }

    fn refused(words: &[&str]) -> String {
        match settled(words) {
            Err(lines) => lines.join(" | "),
            Ok(rule) => panic!("{words:?} was taken as {rule:?}"),
        }
    }

    #[test]
    fn a_length_is_plain_digits_from_one_to_the_largest_limit() {
        assert_eq!(length("1"), Some(1));
        assert_eq!(length("050"), Some(50), "leading zeros are still digits");
        assert_eq!(length("100000"), Some(MAX_LIMIT));
        for word in [
            "",
            "0",
            "100001",
            "+50",
            "-5",
            "5.0",
            " 5",
            "5 ",
            "0x32",
            "1e3",
            "fifty",
            "99999999999999999999",
            "\u{0665}\u{0660}",
        ] {
            assert_eq!(length(word), None, "{word:?}");
        }
    }

    #[test]
    fn nothing_given_is_no_rule_and_a_choice_alone_is_part_of_one() {
        assert!(!RuleWishes::default().any());
        assert!(refused(&[]).starts_with("give the rule of the field: "));
        assert_eq!(
            refused(&["--unit", "bytes"]),
            "give the limit of the field: --max-length, --min-length or both. | \
             Run 'nkb send --help' to see what is available."
        );
        assert!(
            refused(&["--decimal-separator", "comma"])
                .starts_with("give the range of the field: --min-number, --max-number or both.")
        );
        assert!(
            refused(&["--date-format", "iso"])
                .starts_with("give the range of the field: --min-date, --max-date or both.")
        );
    }

    #[test]
    fn every_option_is_known_by_the_word_it_is_typed_as() {
        for option in RuleOption::ALL {
            assert_eq!(RuleOption::of(option.option()), Some(option));
        }
        assert_eq!(RuleOption::of("--max"), None);
        assert_eq!(RuleOption::of("--format"), None);
    }

    #[test]
    fn a_word_that_is_no_number_or_day_is_named_with_what_was_needed() {
        assert_eq!(
            refused(&["--min-number", "0,01"]),
            "--min-number needs a number such as 100, -5 or 0.01, with a dot as the decimal sign, \
             got '0,01'. | Run 'nkb send --help' to see what is available."
        );
        for word in ["1e2", "+5", "", "5.", ".5", "--5", "1 000", "NaN", "--step"] {
            assert!(
                refused(&["--max-number", word]).contains(&format!("got '{word}'")),
                "{word:?}"
            );
        }
        assert!(
            refused(&["--max-number", "123456789012345678901"])
                .starts_with("--max-number takes up to 20 digits before the dot and 10 after it")
        );
        assert!(refused(&["--step", "0.00000000001"]).starts_with("--step takes up to"));
        for word in [
            "31.12.2026",
            "2026-02-30",
            "2026-1-5",
            "2026-13-01",
            "today",
            "",
        ] {
            assert!(
                refused(&["--min-date", word]).starts_with(&format!(
                    "--min-date needs a day of the calendar written as 2026-12-31, got '{word}'."
                )),
                "{word:?}"
            );
        }
        assert!(
            refused(&["--max-date"])
                .starts_with("--max-date needs a day of the calendar written as 2026-12-31. |")
        );
    }

    #[test]
    fn bounds_the_wrong_way_round_and_an_impossible_step_are_refused() {
        assert_eq!(
            refused(&["--min-number", "5", "--max-number", "-0.5"]),
            "--min-number 5 is above --max-number -0.5. | \
             The least a field takes cannot be more than the most."
        );
        assert_eq!(
            refused(&["--min-date", "2026-12-31", "--max-date", "2026-01-01"]),
            "--min-date 2026-12-31 is after --max-date 2026-01-01. | \
             The first day a field takes cannot be after the last."
        );
        for step in ["0", "-1", "0.0"] {
            assert!(
                refused(&["--max-number", "5", "--step", step])
                    .starts_with(&format!("--step needs a number above 0, got '{step}'.")),
                "{step}"
            );
        }
        assert_eq!(
            refused(&["--max-length", "11", "--content", "email"]),
            "--content email makes addresses of 13 or more, and this limit asks for none that \
             long. | Give a higher limit, or leave --content out."
        );
    }

    #[test]
    fn one_call_answers_one_rule() {
        assert_eq!(
            refused(&["--max-length", "5", "--min-date", "2026-01-01"]),
            "--max-length and --min-date belong to two different rules. | \
             One run answers one: a length, a range of numbers or a range of days."
        );
        assert!(refused(&["--unit", "bytes", "--max-number", "5"]).contains("two different rules"));
    }

    #[test]
    fn an_unknown_choice_is_answered_with_the_ones_there_are() {
        for (option, answer) in [
            (
                "--unit",
                "unknown unit 'x' | Available: graphemes, code-points, utf16, bytes.",
            ),
            (
                "--content",
                "unknown content 'x' | Available: text, email, url.",
            ),
            (
                "--decimal-separator",
                "unknown decimal separator 'x' | Available: dot, comma.",
            ),
            (
                "--date-format",
                "unknown date format 'x' | Available: iso, dotted, day-first, month-first.",
            ),
        ] {
            assert_eq!(refused(&[option, "x"]), answer);
            assert!(refused(&[option]).starts_with(&format!("{option} needs a name. | ")));
        }
    }

    /// Whatever is typed, the reader answers: with a rule, or with two whole
    /// lines. And a rule it took is one whose command it takes again, so what
    /// a report tells somebody to run makes the values the report is about.
    #[test]
    fn any_words_come_to_a_rule_or_a_refusal_and_a_rule_to_its_own_command() {
        const WORDS: [&str; 26] = [
            "1",
            "50",
            "100000",
            "100001",
            "0",
            "-5",
            "0.01",
            "-0.50",
            "0,5",
            "1e9",
            "",
            " ",
            "bytes",
            "utf16",
            "email",
            "url",
            "text",
            "comma",
            "dot",
            "iso",
            "month-first",
            "2026-01-01",
            "2024-02-29",
            "2026-02-30",
            "99999999999999999999.9999999999",
            "\u{0665}\u{1F600}",
        ];
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut next = |under: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            usize::try_from(state >> 33).unwrap_or(0) % under
        };
        let mut taken = 0;
        for _ in 0..40_000 {
            let mut words = Vec::new();
            for _ in 0..next(5) {
                words.push(RuleOption::ALL[next(RuleOption::ALL.len())].option());
                words.push(WORDS[next(WORDS.len())]);
            }
            match settled(&words) {
                Ok(rule) => {
                    taken += 1;
                    let text = command(rule);
                    let again: Vec<&str> = text.split(' ').skip(2).collect();
                    assert_eq!(settled(&again), Ok(rule), "{words:?} -> {text}");
                }
                Err(lines) => assert!(lines.iter().all(|line| !line.is_empty()), "{words:?}"),
            }
        }
        assert!(
            taken > 500,
            "only {taken} calls were right, so this proves little"
        );
    }
}
