//! The system clipboard, as two ports: one that only writes and one that only reads.

use nkb_core::inspect::Item;
use std::fmt;

/// Why the clipboard did not take the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClipboardError {
    /// Another application held the clipboard for longer than the adapter
    /// waits. Passing, so the tester is told to press again - not that the
    /// tool cannot do it.
    Busy,
    /// The clipboard refused, and the words are the library's: this is the one
    /// specific thing a tester can put in a ticket about the tool itself.
    Failed { detail: String },
}

impl fmt::Display for ClipboardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Busy => f.write_str("busy"),
            Self::Failed { detail } => write!(f, "failed: {detail}"),
        }
    }
}

/// Whether what goes on the clipboard may stay in the system's clipboard
/// history - `Win+V` on Windows, and the history managers of the other two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum History {
    /// Stays in the history. The report block does, on purpose: a tester who
    /// copied three blocks and pastes them into three tickets reaches for
    /// exactly that list (`D68`).
    Keep,
    /// Kept out of it. Values do (`D71`): walking a pack in clipboard mode
    /// would otherwise push the tester's own items out of a history that holds
    /// twenty-five, one value at a time.
    Skip,
}

/// Puts text on the system clipboard, replacing what was there.
///
/// # Exactly two doors
///
/// Untouchable rule 17: the tool writes the clipboard in three places -
/// copying the report block, clipboard mode delivering a value and the Copy
/// buttons (`D98`), the last two through one door - and nowhere else. That is
/// a promise nobody can see in use, so `architektura.md` 5 turns it into a
/// count, and `crates/nkb-app/tests/clipboard_has_named_doors.rs` names the
/// places and goes red when another appears.
///
/// # What this port deliberately cannot do
///
/// It cannot READ. Clipboard mode does not need to either - `ux-spec.md` 12
/// item 2 recommends against restoring the tester's previous clipboard, because
/// a restore writes into shared state at a moment the tool does not know. The
/// one place that reads, a box of the Tools window, reads through a port of
/// its own, [`ClipboardReader`], so a write can never become a read.
pub trait Clipboard {
    /// Replaces the clipboard's text with `text`, in or out of the history.
    ///
    /// # Errors
    ///
    /// [`ClipboardError`] when the clipboard is held by somebody else or
    /// refuses outright. Nothing is ever reported as copied that was not.
    fn put_text(&self, text: &str, history: History) -> Result<(), ClipboardError>;
}

/// Why a paste brought nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PasteError {
    /// The clipboard holds nothing that is text.
    NoText,
    /// The text is longer than the reader was asked to take.
    TooLong,
    /// Another application held the clipboard for longer than the adapter
    /// waits. Passing: pasting again a moment later works.
    Busy,
    /// The text is not valid UTF-8, and the system hands it over only as
    /// UTF-8 (X11, and XWayland under GNOME), so it cannot be read as it is.
    NotUtf8,
    /// The clipboard refused, in the library's words.
    Failed { detail: String },
}

/// Reads the text on the system clipboard: a box of the Tools window does, and
/// only when the tester pastes into it (`D207`, untouchable rule 17).
///
/// # A port of its own
///
/// The port that writes stays unable to read, and this one cannot write. Each
/// is counted where it is called (`clipboard_has_named_doors.rs`), so the
/// places that read are the callers of this port and nothing else.
///
/// # As the system holds it
///
/// The text comes as items, not as a `String`: Windows keeps it in UTF-16,
/// where a surrogate can stand without its partner, and that is exactly what
/// the inspector has to show rather than a replacement character.
///
/// # On a helper thread
///
/// `Send` and `Sync`, because a paste is read off the window's thread: on
/// every system the clipboard may have to ask the program that put the text
/// there for it, and a program that does not answer must not freeze the
/// window (untouchable rule 32).
pub trait ClipboardReader: Send + Sync {
    /// The text on the clipboard as items, when it is at most `most` items.
    ///
    /// # Errors
    ///
    /// [`PasteError`] when there is no text, it is longer than `most`, the
    /// clipboard is held by somebody else, or it refuses.
    fn read_text(&self, most: usize) -> Result<Vec<Item>, PasteError>;
}
