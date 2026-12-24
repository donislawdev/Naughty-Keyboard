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

pub(crate) mod compare;
mod input;
mod inspect;
mod rows;

use crate::exit::ExitCode;
use crate::help::print_tool_help;
use nkb_app::Tool;
use nkb_core::text::escaped_prose;
use std::ffi::OsString;
use std::io::Write;

/// The word a person types for a tool. The list itself is `Tool::ALL`, the
/// window's too, so a tool cannot be in one and missing from the other.
pub(crate) const fn name(tool: Tool) -> &'static str {
    match tool {
        Tool::Inspect => "inspect",
        Tool::Compare => "compare",
    }
}

/// The line `nkb tool` gives a tool in its list.
pub(crate) const fn line(tool: Tool) -> &'static str {
    match tool {
        Tool::Inspect => "Show every character of a text: code point, name, category, size",
        Tool::Compare => "Compare two texts: identical, the same after normalization, or where not",
    }
}

/// `nkb tool [<name> [options]]`
pub(crate) fn tool(args: &[OsString]) -> ExitCode {
    let Some(first) = args.first() else {
        print_tool_help();
        return ExitCode::Ok;
    };
    let rest = args.get(1..).unwrap_or_default();
    let word = first.to_str();
    if matches!(word, Some("-h" | "--help")) {
        print_tool_help();
        return ExitCode::Ok;
    }
    match Tool::ALL.into_iter().find(|tool| word == Some(name(*tool))) {
        Some(Tool::Inspect) => inspect::inspect(rest),
        Some(Tool::Compare) => compare::compare(rest),
        None => {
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
    fn every_tool_has_a_name_of_its_own() {
        let names: Vec<&str> = Tool::ALL.into_iter().map(name).collect();
        assert_eq!(names, ["inspect", "compare"]);
    }
}
