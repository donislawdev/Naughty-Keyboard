//! `nkb tool compare` - two texts side by side: identical, the same after
//! normalization, or where they differ (`D207`, tool A2).
//!
//! # Where the two texts come from
//!
//! Each is a word of the command line or a file named with `--file`, in the
//! order given: the first is the first text. With one given and something
//! piped in, the pipe is the first text, as it stands first on the command
//! line. How much is read, and how, is `input.rs`.
//!
//! # The exit code
//!
//! 0 when the texts are identical and 1 for any other verdict, the same after
//! NFC included, as `cmp` does - a pipeline asks "the same or not", and the
//! verdict says how they differ (owner's decision, `D207`).

pub(crate) mod output;

use super::input::{Source, items_of, starts_with_dash};
use crate::exit::ExitCode;
use crate::help::print_tool_compare_help;
use crate::output::{is_open, out};
use crate::rule_args::{Refusal, see_help};
use nkb_core::compare::{Verdict, compare as compared};
use nkb_core::text::escaped_prose;
use std::ffi::OsString;
use std::io::{IsTerminal, Write};
use std::path::PathBuf;

/// The command, for the sentences that send a person to its help.
const COMMAND: &str = "tool compare";

/// What the arguments came to.
#[derive(Debug, PartialEq, Eq)]
enum Asked {
    Help,
    Compare { sources: [Source; 2], json: bool },
}

/// Reads the arguments. `piped` says whether standard input is something
/// other than a terminal, which is when a call with one text reads the other.
fn asked(args: &[OsString], piped: bool) -> Result<Asked, Refusal> {
    let mut json = false;
    let mut sources: Vec<Source> = Vec::new();
    let mut options_end = false;
    let mut words = args.iter();
    while let Some(word) = words.next() {
        let option = word.to_str().filter(|w| !options_end && w.starts_with('-'));
        match option {
            Some("-h" | "--help") => return Ok(Asked::Help),
            Some("--json") => json = true,
            Some("--") => options_end = true,
            Some("--file") => {
                let Some(name) = words.next().filter(|name| !name.is_empty()) else {
                    return Err([
                        "--file needs the name of a file.".to_owned(),
                        see_help(COMMAND),
                    ]);
                };
                sources.push(Source::File(PathBuf::from(name)));
            }
            Some(other) => {
                let shown = escaped_prose(other);
                return Err([format!("unknown option '{shown}'"), see_help(COMMAND)]);
            }
            None if !options_end && word.to_str().is_none() && starts_with_dash(word) => {
                return Err([
                    "an option is not valid Unicode text.".to_owned(),
                    see_help(COMMAND),
                ]);
            }
            None => sources.push(Source::Argument(word.clone())),
        }
    }
    if sources.len() == 1 && piped {
        sources.insert(0, Source::Input);
    }
    match <[Source; 2]>::try_from(sources) {
        Ok(sources) => Ok(Asked::Compare { sources, json }),
        Err(given) if given.len() > 2 => Err([
            "give two texts. A text with spaces goes in quotes.".to_owned(),
            see_help(COMMAND),
        ]),
        Err(_) => Err([
            "give two texts to compare: as words, with --file, or one through a pipe.".to_owned(),
            see_help(COMMAND),
        ]),
    }
}

/// `nkb tool compare <first> <second> [--json]`, either text a word or
/// `--file <file>`.
pub(crate) fn compare(args: &[OsString]) -> ExitCode {
    let piped = !std::io::stdin().is_terminal();
    let (sources, json) = match asked(args, piped) {
        Ok(Asked::Help) => {
            print_tool_compare_help();
            return ExitCode::Ok;
        }
        Ok(Asked::Compare { sources, json }) => (sources, json),
        Err([said, help]) => {
            let mut err = crate::output::err();
            let _ = writeln!(err, "nkb {COMMAND}: {said}");
            let _ = writeln!(err, "{help}");
            return ExitCode::Usage;
        }
    };
    let [first, second] = &sources;
    let first = match items_of(first, COMMAND) {
        Ok(items) => items,
        Err(code) => return code,
    };
    let second = match items_of(second, COMMAND) {
        Ok(items) => items,
        Err(code) => return code,
    };
    let comparison = compared(&first, &second);
    let texts = output::Texts {
        first: &first,
        second: &second,
        comparison: &comparison,
    };
    let put = |piece: &str| {
        out!("{piece}");
        is_open()
    };
    if json {
        output::write_json(&texts, put);
    } else {
        output::write_text(&texts, put);
    }
    exit_code(comparison.verdict)
}

/// 0 for identical texts, 1 for any other verdict.
fn exit_code(verdict: Verdict) -> ExitCode {
    if verdict == Verdict::Identical {
        ExitCode::Ok
    } else {
        ExitCode::CheckFailed
    }
}

#[cfg(test)]
#[allow(
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;

    fn read(words: &[&str], piped: bool) -> Result<Asked, Refusal> {
        let args: Vec<OsString> = words.iter().map(OsString::from).collect();
        asked(&args, piped)
    }

    fn refused(words: &[&str], piped: bool) -> String {
        match read(words, piped) {
            Err(lines) => lines.join(" | "),
            Ok(asked) => panic!("{words:?} was taken as {asked:?}"),
        }
    }

    fn argument(text: &str) -> Source {
        Source::Argument(OsString::from(text))
    }

    #[test]
    fn two_texts_come_in_the_order_given_words_and_files_alike() {
        assert_eq!(
            read(&["caf\u{E9}", "--file", "b.txt", "--json"], false),
            Ok(Asked::Compare {
                sources: [argument("caf\u{E9}"), Source::File(PathBuf::from("b.txt"))],
                json: true
            })
        );
        assert_eq!(
            read(&["--file", "a.txt", "b"], true),
            Ok(Asked::Compare {
                sources: [Source::File(PathBuf::from("a.txt")), argument("b")],
                json: false
            }),
            "two texts given: the pipe is not read"
        );
    }

    #[test]
    fn with_one_text_given_the_pipe_is_the_first() {
        assert_eq!(
            read(&["expected"], true),
            Ok(Asked::Compare {
                sources: [Source::Input, argument("expected")],
                json: false
            })
        );
    }

    #[test]
    fn one_text_or_three_is_a_wrong_call() {
        assert!(refused(&["a"], false).starts_with("give two texts to compare"));
        assert!(refused(&[], true).starts_with("give two texts to compare"));
        assert!(refused(&["a", "b", "c"], false).starts_with("give two texts."));
        assert!(refused(&["a", "--file"], false).starts_with("--file needs the name of a file."));
    }

    #[test]
    fn a_text_that_starts_with_a_dash_comes_after_the_double_dash() {
        assert_eq!(
            read(&["--", "-1", "-2"], false),
            Ok(Asked::Compare {
                sources: [argument("-1"), argument("-2")],
                json: false
            })
        );
        assert_eq!(
            refused(&["-1", "x"], false),
            "unknown option '-1' | Run 'nkb tool compare --help' to see what is available."
        );
    }

    #[test]
    fn help_is_help_wherever_it_stands() {
        assert_eq!(read(&["a", "--help"], false), Ok(Asked::Help));
    }

    #[test]
    fn only_identical_texts_end_with_0_and_every_other_verdict_with_1() {
        // A pipeline asks "the same or not": the same after NFC is not the
        // same bytes, so it fails the check like any other difference.
        assert_eq!(exit_code(Verdict::Identical), ExitCode::Ok);
        for verdict in [
            Verdict::SameAfterNfc,
            Verdict::SameAfterNfkc,
            Verdict::WhiteSpaceAtEnds,
            Verdict::Invisible,
            Verdict::Different,
        ] {
            assert_eq!(exit_code(verdict), ExitCode::CheckFailed, "{verdict:?}");
            assert_eq!(exit_code(verdict).as_i32(), 1);
        }
    }
}
