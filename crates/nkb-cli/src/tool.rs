//! `nkb tool` - the tools of the "Tools" window, on the command line (`D207`).
//!
//! # The words of this command arrive as the system gave them
//!
//! Every other command refuses a word that is not Unicode text before it looks
//! at it (`main.rs`). A text handed to a tool may be exactly that, and showing
//! it is the tool's whole job: on Windows a command line is UTF-16
//! and may carry a lone surrogate, and on Linux and macOS a word may carry
//! bytes that are not UTF-8. So `main` hands this command its words untouched,
//! and only a text keeps them so - the name of a tool and every option still
//! has to be text.

mod compare;
mod input;
mod inspect;
mod rows;

use crate::exit::ExitCode;
use crate::help::print_tool_help;
use nkb_core::text::escaped_prose;
use std::ffi::OsString;
use std::io::Write;

/// The tools, in the order `nkb tool` lists them: the name a person types and
/// the line the list gives it. One list for the dispatcher and the help, so a
/// tool cannot be reachable and unlisted.
pub(crate) const TOOLS: [(&str, &str); 2] = [
    (
        "inspect",
        "Show every character of a text: code point, name, category, size",
    ),
    (
        "compare",
        "Compare two texts: identical, the same after normalization, or where not",
    ),
];

/// `nkb tool [<name> [options]]`
pub(crate) fn tool(args: &[OsString]) -> ExitCode {
    let Some(first) = args.first() else {
        print_tool_help();
        return ExitCode::Ok;
    };
    let rest = args.get(1..).unwrap_or_default();
    match first.to_str() {
        Some("-h" | "--help") => {
            print_tool_help();
            ExitCode::Ok
        }
        Some("inspect") => inspect::inspect(rest),
        Some("compare") => compare::compare(rest),
        _ => {
            let shown = escaped_prose(&first.to_string_lossy());
            let mut err = crate::output::err();
            let _ = writeln!(err, "nkb tool: there is no tool '{shown}'.");
            let _ = writeln!(err, "Run 'nkb tool' to see the tools there are.");
            ExitCode::Usage
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_listed_tool_is_one_the_dispatcher_answers() {
        // A name in the list that the match does not know would be a tool the
        // help offers and the command refuses.
        let source = include_str!("tool.rs");
        for (name, _) in TOOLS {
            assert!(
                source.contains(&format!("Some(\"{name}\") =>")),
                "{name} is listed and not dispatched"
            );
        }
    }
}
