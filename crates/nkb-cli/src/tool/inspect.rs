//! `nkb tool inspect` - every character of a text, with what the standard
//! says about it (`D207`, tool A1).
//!
//! # Where the text comes from
//!
//! An argument, a file named with `--file`, or standard input when neither is
//! given and something is piped in. A terminal with nothing piped is a wrong
//! call rather than a wait: a person who typed the command alone would see it
//! hang. How much is read, and how, is `input.rs`.

mod output;

use super::input::{Source, items_of, starts_with_dash};
use super::rows::Blocks;
use crate::exit::ExitCode;
use crate::help::print_tool_inspect_help;
use crate::limit_args::{Refusal, see_help};
use crate::output::{is_open, out};
use nkb_core::text::escaped_prose;
use std::ffi::OsString;
use std::io::{IsTerminal, Write};
use std::path::PathBuf;

/// The command, for the sentences that send a person to its help.
const COMMAND: &str = "tool inspect";

/// What the arguments came to.
#[derive(Debug, PartialEq, Eq)]
enum Asked {
    Help,
    Inspect { source: Source, json: bool },
}

/// Reads the arguments. `piped` says whether standard input is something
/// other than a terminal, which is when a call without a text reads it.
fn asked(args: &[OsString], piped: bool) -> Result<Asked, Refusal> {
    let mut json = false;
    let mut file: Option<PathBuf> = None;
    let mut text: Option<OsString> = None;
    let mut options_end = false;
    let mut words = args.iter();
    while let Some(word) = words.next() {
        let option = word.to_str().filter(|w| !options_end && w.starts_with('-'));
        match option {
            Some("-h" | "--help") => return Ok(Asked::Help),
            Some("--json") => json = true,
            Some("--") => options_end = true,
            Some("--file") => {
                if file.is_some() {
                    return Err(["--file was given twice.".to_owned(), see_help(COMMAND)]);
                }
                let name = words.next().filter(|name| !name.is_empty());
                let Some(name) = name else {
                    return Err([
                        "--file needs the name of a file.".to_owned(),
                        see_help(COMMAND),
                    ]);
                };
                file = Some(PathBuf::from(name));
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
            None if text.is_some() => {
                return Err([
                    "give one text. A text with spaces goes in quotes.".to_owned(),
                    see_help(COMMAND),
                ]);
            }
            None => text = Some(word.clone()),
        }
    }
    let source = match (text, file) {
        (Some(_), Some(_)) => {
            return Err([
                "give a text or --file, not both.".to_owned(),
                see_help(COMMAND),
            ]);
        }
        (Some(text), None) => Source::Argument(text),
        (None, Some(file)) => Source::File(file),
        (None, None) if piped => Source::Input,
        (None, None) => {
            return Err([
                "give the text to inspect, name a file with --file, or pipe it in.".to_owned(),
                see_help(COMMAND),
            ]);
        }
    };
    Ok(Asked::Inspect { source, json })
}

/// `nkb tool inspect [<text> | --file <file>] [--json]`
pub(crate) fn inspect(args: &[OsString]) -> ExitCode {
    let piped = !std::io::stdin().is_terminal();
    let (source, json) = match asked(args, piped) {
        Ok(Asked::Help) => {
            print_tool_inspect_help();
            return ExitCode::Ok;
        }
        Ok(Asked::Inspect { source, json }) => (source, json),
        Err([said, help]) => {
            let mut err = crate::output::err();
            let _ = writeln!(err, "nkb {COMMAND}: {said}");
            let _ = writeln!(err, "{help}");
            return ExitCode::Usage;
        }
    };
    let items = match items_of(&source, COMMAND) {
        Ok(items) => items,
        Err(code) => return code,
    };
    let mut blocks = Blocks::new(|block: &str| {
        out!("{block}");
        is_open()
    });
    if json {
        output::write_json(&items, |piece| blocks.push(piece));
    } else {
        output::write_text(&items, |piece| blocks.push(piece));
    }
    blocks.send();
    ExitCode::Ok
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

    fn refused(words: &[&str]) -> String {
        match read(words, false) {
            Err(lines) => lines.join(" | "),
            Ok(asked) => panic!("{words:?} was taken as {asked:?}"),
        }
    }

    #[test]
    fn a_text_a_file_or_a_pipe_is_the_source() {
        assert_eq!(
            read(&["na\u{EF}ve", "--json"], false),
            Ok(Asked::Inspect {
                source: Source::Argument(OsString::from("na\u{EF}ve")),
                json: true
            })
        );
        assert_eq!(
            read(&["--file", "notes.txt"], true),
            Ok(Asked::Inspect {
                source: Source::File(PathBuf::from("notes.txt")),
                json: false
            })
        );
        assert_eq!(
            read(&[], true),
            Ok(Asked::Inspect {
                source: Source::Input,
                json: false
            })
        );
    }

    #[test]
    fn a_text_that_starts_with_a_dash_comes_after_the_double_dash() {
        assert_eq!(
            read(&["--", "-5"], false),
            Ok(Asked::Inspect {
                source: Source::Argument(OsString::from("-5")),
                json: false
            })
        );
        assert_eq!(
            refused(&["-5"]),
            "unknown option '-5' | Run 'nkb tool inspect --help' to see what is available."
        );
    }

    #[test]
    fn a_terminal_with_nothing_to_read_is_a_wrong_call_not_a_wait() {
        assert!(refused(&[]).starts_with("give the text to inspect"));
        assert!(refused(&["--json"]).starts_with("give the text to inspect"));
    }

    #[test]
    fn two_sources_or_two_texts_are_refused_by_name() {
        assert!(refused(&["a", "--file", "b.txt"]).starts_with("give a text or --file, not both."));
        assert!(refused(&["a", "b"]).starts_with("give one text."));
        assert!(refused(&["--file", "a", "--file", "b"]).starts_with("--file was given twice."));
        assert!(refused(&["--file"]).starts_with("--file needs the name of a file."));
        assert!(refused(&["--file", ""]).starts_with("--file needs the name of a file."));
    }

    #[test]
    fn help_is_help_wherever_it_stands() {
        assert_eq!(read(&["text", "-h"], false), Ok(Asked::Help));
        assert_eq!(read(&["--help"], false), Ok(Asked::Help));
    }

    #[test]
    fn an_empty_text_is_a_text() {
        assert_eq!(
            read(&[""], false),
            Ok(Asked::Inspect {
                source: Source::Argument(OsString::new()),
                json: false
            })
        );
    }
}
