//! Where the text of a tool comes from: a word of the command line, a file
//! named with `--file`, or standard input - read the same way by every tool.
//!
//! # How much
//!
//! At most [`LIMIT`] bytes from a file or a pipe, read no further than one
//! byte past it (R06). A megabyte is a million rows of inspector output, more
//! than anybody reads and still a few seconds of work (measured at `Blocks`
//! in `rows.rs`). A word of the command line is bounded by the system before
//! it gets here.
//!
//! # As the system gave it
//!
//! Nothing is cleaned on the way in: bytes that are not UTF-8 and lone UTF-16
//! surrogates become items of their own (`nkb_core::inspect`), because showing
//! them is what the tools are for.

use crate::exit::ExitCode;
use nkb_adapters::{read_at_most, read_file_at_most};
use nkb_app::SourceError;
use nkb_core::inspect::{Item, items_of_utf8};
use nkb_core::text::escaped_prose;
use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::path::PathBuf;

/// The most bytes read from a file or a pipe: 1 MiB.
const LIMIT: u64 = 1024 * 1024;

/// Where one text is.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Source {
    Argument(OsString),
    File(PathBuf),
    Input,
}

/// Whether a word that is not text begins like an option.
pub(super) fn starts_with_dash(word: &OsStr) -> bool {
    word.as_encoded_bytes().first() == Some(&b'-')
}

/// The text, as items. When it cannot be read, says why as `nkb <command>`
/// and gives the exit code.
pub(super) fn items_of(source: &Source, command: &str) -> Result<Vec<Item>, ExitCode> {
    let (read, shown) = match source {
        Source::Argument(text) => return Ok(items_of_argument(text)),
        Source::File(path) => (
            read_file_at_most(path, LIMIT),
            format!("'{}'", escaped_prose(&path.to_string_lossy())),
        ),
        Source::Input => (
            read_at_most(std::io::stdin().lock(), LIMIT),
            "standard input".to_owned(),
        ),
    };
    let error = match read {
        Ok(bytes) => return Ok(items_of_utf8(&bytes)),
        Err(error) => error,
    };
    let mut err = crate::output::err();
    let (said, code) = match error {
        SourceError::NotFound => (format!("no file at {shown}."), ExitCode::NotFound),
        SourceError::TooLarge => (
            format!("{shown} holds more than 1 MiB (1048576 bytes), the most this command reads."),
            ExitCode::IoFailed,
        ),
        SourceError::Unreadable | SourceError::NotUtf8 => {
            (format!("{shown} could not be read."), ExitCode::IoFailed)
        }
    };
    let _ = writeln!(err, "nkb {command}: {said}");
    Err(code)
}

/// The items of a word of the command line, as the system gave it: UTF-16 on
/// Windows, bytes elsewhere.
#[cfg(windows)]
fn items_of_argument(text: &OsStr) -> Vec<Item> {
    use std::os::windows::ffi::OsStrExt;
    let units: Vec<u16> = text.encode_wide().collect();
    nkb_core::inspect::items_of_utf16(&units)
}

/// The items of a word of the command line, as the system gave it: UTF-16 on
/// Windows, bytes elsewhere.
#[cfg(not(windows))]
fn items_of_argument(text: &OsStr) -> Vec<Item> {
    items_of_utf8(text.as_encoded_bytes())
}
