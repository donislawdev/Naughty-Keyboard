//! `nkb boundary` - the values that test the rule a field states: how long its
//! text may be, which numbers it takes or which days (`D177`, `D217`).
//!
//! The one command that reads no pack: its values are made from the rule
//! itself (`nkb_core::boundary`). It touches no file and no clock, so it
//! calls the core directly, and the only ways it can end are a success, a
//! wrong call and an answer that could not be written.

pub(crate) mod output;

use crate::emit_output::{EmitFormat, Form};
use crate::exit::ExitCode;
use crate::help::print_boundary_help;
use crate::output::{is_open, out};
use crate::rule_args::{Refusal, RuleOption, RuleWishes, see_help};
use nkb_core::boundary::{FieldRule, values};
use output::Shape;
use std::io::Write;

/// The name of this command, for the sentences that send a person to its help.
const COMMAND: &str = "boundary";

/// An option of this command that takes a word after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Awaited {
    Rule(RuleOption),
    Format,
}

impl Awaited {
    fn of(option: &str) -> Option<Self> {
        if option == "--format" {
            return Some(Self::Format);
        }
        RuleOption::of(option).map(Self::Rule)
    }
}

/// What was asked for, as far as the arguments said.
#[derive(Debug, Default, PartialEq, Eq)]
struct Wishes {
    rule: RuleWishes,
    format: Option<EmitFormat>,
    form: Option<Form>,
    base64: bool,
}

/// What the arguments came to.
#[derive(Debug, PartialEq, Eq)]
enum Asked {
    Help,
    Values(FieldRule, Shape),
}

impl Wishes {
    /// Takes the word after an option. An option given twice is refused
    /// rather than settled quietly, as `rule_args` refuses a part of the rule
    /// given twice.
    fn take(&mut self, awaited: Awaited, word: Option<&str>) -> Result<(), Refusal> {
        let Awaited::Rule(option) = awaited else {
            return self.take_format(word);
        };
        self.rule.take(option, word, COMMAND)
    }

    fn take_format(&mut self, word: Option<&str>) -> Result<(), Refusal> {
        if self.format.is_some() {
            return Err(["--format was given twice.".to_owned(), see_help(COMMAND)]);
        }
        self.format = Some(word.and_then(EmitFormat::parse).ok_or_else(|| {
            let said = word.map_or_else(
                || "--format needs a name.".to_owned(),
                |word| format!("unknown format '{word}'"),
            );
            [said, "Available: json, csv, lines.".to_owned()]
        })?);
        Ok(())
    }

    /// `--escaped` and `--raw`: one axis in two directions, as in `nkb emit`.
    fn take_form(&mut self, asked: Form) -> Result<(), Refusal> {
        if self.form.is_some_and(|already| already != asked) {
            return Err([
                "--escaped and --raw ask for opposite things.".to_owned(),
                "Pick one, or neither to take the format's default.".to_owned(),
            ]);
        }
        self.form = Some(asked);
        Ok(())
    }

    /// The rule and the shape these wishes come to.
    fn settled(self) -> Result<Asked, Refusal> {
        let rule = self.rule.settled(COMMAND)?;
        let shape = Shape {
            format: self.format.unwrap_or(EmitFormat::Json),
            form: self.form,
            base64: self.base64,
        };
        Ok(Asked::Values(rule, shape))
    }
}

/// Reads the arguments of `nkb boundary`.
fn asked(args: &[String]) -> Result<Asked, Refusal> {
    let mut wishes = Wishes::default();
    let mut words = args.iter().map(String::as_str);
    while let Some(word) = words.next() {
        match word {
            "-h" | "--help" => return Ok(Asked::Help),
            "--escaped" => wishes.take_form(Form::Escaped)?,
            "--raw" => wishes.take_form(Form::Literal)?,
            "--base64" => wishes.base64 = true,
            other => {
                let Some(awaited) = Awaited::of(other) else {
                    return Err(not_an_option(other));
                };
                wishes.take(awaited, words.next())?;
            }
        }
    }
    wishes.settled()
}

fn not_an_option(word: &str) -> Refusal {
    if word.starts_with('-') {
        return [format!("unknown option '{word}'"), see_help(COMMAND)];
    }
    [
        format!("'{word}' is not an option, and this command takes no name."),
        "The rule of a field is given with options, as in: nkb boundary --max-length 50".to_owned(),
    ]
}

/// `nkb boundary [--max-length N] [--min-length N] [--unit U] [--content C]`,
/// the same with the options of a range of numbers or of days, and `[--format
/// F]` for each.
///
/// Values go to standard output and the account of them to standard error, as
/// with `nkb emit`. Nothing here can fail but the call itself and the writing.
pub(crate) fn boundary(args: &[String]) -> ExitCode {
    let mut err = crate::output::err();
    let (rule, shape) = match asked(args) {
        Ok(Asked::Help) => {
            print_boundary_help();
            return ExitCode::Ok;
        }
        Ok(Asked::Values(rule, shape)) => (rule, shape),
        Err(lines) => {
            let _ = writeln!(err, "nkb boundary: {}", lines[0]);
            let _ = writeln!(err, "{}", lines[1]);
            return ExitCode::Usage;
        }
    };
    let values = values(rule);
    // The account first, counted from the recipes: it is what a person reads
    // before deciding whether to let the rest arrive.
    for note in output::notes(&values, shape) {
        let _ = writeln!(err, "nkb boundary: {note}");
    }
    output::write(rule, &values, shape, |piece| {
        out!("{piece}");
        is_open()
    });
    ExitCode::Ok
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use nkb_core::boundary::{Limit, Unit};

    fn read(words: &[&str]) -> Result<Asked, Refusal> {
        let args: Vec<String> = words.iter().map(|&word| word.to_owned()).collect();
        asked(&args)
    }

    fn refused(words: &[&str]) -> String {
        match read(words) {
            Err(lines) => lines.join(" | "),
            Ok(asked) => panic!("{words:?} was taken as {asked:?}"),
        }
    }

    fn taken(words: &[&str]) -> (Limit, Shape) {
        match read(words) {
            Ok(Asked::Values(FieldRule::Length(limit), shape)) => (limit, shape),
            other => panic!("{words:?} came to {other:?}"),
        }
    }

    #[test]
    fn a_most_alone_is_counted_in_graphemes_and_printed_as_json() {
        let (limit, shape) = taken(&["--max-length", "50"]);
        assert_eq!(
            (limit.unit(), limit.min(), limit.max()),
            (Unit::Graphemes, None, Some(50))
        );
        assert_eq!(
            shape,
            Shape {
                format: EmitFormat::Json,
                form: None,
                base64: false
            }
        );
    }

    #[test]
    fn every_option_is_read_in_any_order() {
        let (limit, shape) = taken(&[
            "--base64",
            "--format",
            "csv",
            "--unit",
            "utf16",
            "--raw",
            "--min-length",
            "3",
            "--max-length",
            "100000",
        ]);
        assert_eq!(
            (limit.unit(), limit.min(), limit.max()),
            (Unit::Utf16, Some(3), Some(100_000))
        );
        assert_eq!(
            shape,
            Shape {
                format: EmitFormat::Csv,
                form: Some(Form::Literal),
                base64: true
            }
        );
        let (least, _) = taken(&["--min-length", "8"]);
        assert_eq!((least.min(), least.max()), (Some(8), None));
    }

    #[test]
    fn help_is_help_wherever_it_stands() {
        assert_eq!(read(&["--help"]), Ok(Asked::Help));
        assert_eq!(read(&["--max-length", "50", "-h"]), Ok(Asked::Help));
    }

    #[test]
    fn a_wrong_number_is_named_with_the_range_it_had_to_be_in() {
        assert_eq!(
            refused(&["--max-length", "+50"]),
            "--max-length needs a whole number from 1 to 100000, got '+50'. | \
             Run 'nkb boundary --help' to see what is available."
        );
        assert!(
            refused(&["--min-length", "0"])
                .starts_with("--min-length needs a whole number from 1 to 100000, got '0'.")
        );
        // The next option is not a number either, and is not swallowed quietly.
        assert!(refused(&["--max-length", "--unit", "bytes"]).contains("got '--unit'"));
        assert!(
            refused(&["--max-length"])
                .starts_with("--max-length needs a whole number from 1 to 100000. |")
        );
    }

    #[test]
    fn a_call_without_a_bound_or_with_the_bounds_crossed_is_refused() {
        assert!(refused(&[]).starts_with("give the rule of the field"));
        assert!(refused(&["--unit", "bytes"]).starts_with("give the limit of the field"));
        assert_eq!(
            refused(&["--min-length", "51", "--max-length", "50"]),
            "--min-length 51 is above --max-length 50. | \
             The least a field takes cannot be more than the most."
        );
        assert!(read(&["--min-length", "50", "--max-length", "50"]).is_ok());
    }

    #[test]
    fn an_option_given_twice_is_refused_rather_than_settled_quietly() {
        for option in ["--max-length", "--min-length"] {
            assert!(
                refused(&[option, "5", option, "6"])
                    .starts_with(&format!("{option} was given twice.")),
                "{option}"
            );
        }
        assert!(
            refused(&["--max-length", "5", "--unit", "bytes", "--unit", "utf16"])
                .starts_with("--unit was given twice.")
        );
        assert!(
            refused(&["--max-length", "5", "--format", "csv", "--format", "csv"])
                .starts_with("--format was given twice.")
        );
    }

    #[test]
    fn an_unknown_unit_or_format_is_answered_with_the_ones_there_are() {
        assert_eq!(
            refused(&["--max-length", "5", "--unit", "chars"]),
            "unknown unit 'chars' | Available: graphemes, code-points, utf16, bytes."
        );
        assert_eq!(
            refused(&["--max-length", "5", "--unit"]),
            "--unit needs a name. | Available: graphemes, code-points, utf16, bytes."
        );
        assert_eq!(
            refused(&["--max-length", "5", "--format", "xml"]),
            "unknown format 'xml' | Available: json, csv, lines."
        );
    }

    #[test]
    fn opposite_forms_an_unknown_option_and_a_bare_word_are_each_named() {
        assert!(
            refused(&["--max-length", "5", "--raw", "--escaped"])
                .starts_with("--escaped and --raw ask for opposite things.")
        );
        assert!(read(&["--max-length", "5", "--raw", "--raw"]).is_ok());
        assert!(refused(&["--max", "5"]).starts_with("unknown option '--max'"));
        assert_eq!(
            refused(&["50"]),
            "'50' is not an option, and this command takes no name. | \
             The rule of a field is given with options, as in: nkb boundary --max-length 50"
        );
    }

    /// The other two rules are read here as `nkb send` reads them, beside the
    /// options of this command alone.
    #[test]
    fn a_range_of_numbers_and_of_days_take_the_same_shapes() {
        for words in [
            &["--min-number", "-5", "--format", "csv", "--max-number", "5"][..],
            &["--raw", "--min-date", "2026-01-01", "--format", "csv"],
        ] {
            match read(words) {
                Ok(Asked::Values(rule, shape)) => {
                    assert!(!matches!(rule, FieldRule::Length(_)), "{words:?}");
                    assert_eq!(shape.format, EmitFormat::Csv);
                }
                other => panic!("{words:?} came to {other:?}"),
            }
        }
        assert!(
            refused(&["--max-length", "5", "--max-number", "5"]).contains("two different rules")
        );
    }
}
