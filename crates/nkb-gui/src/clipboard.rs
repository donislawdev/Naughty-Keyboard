//! The system clipboard, behind `nkb_app::ports::Clipboard`.
//!
//! # Why this adapter lives in the GUI package
//!
//! Every other adapter sits in `nkb-adapters`, which both executables link. This
//! one cannot: `arboard` brings AppKit on macOS and an X11 client on Linux, and
//! a Cargo feature gating it there would be switched on for the CLI too by any
//! workspace-wide build - feature unification does not ask which binary is being
//! linked. `D25` says `nkb` carries no graphical library, so the adapter lives in
//! the one package that already carries one. It adds no crate: Slint links this
//! very library for its own text fields.
//!
//! # Created on first use, kept for the palette's lifetime
//!
//! On Linux a clipboard is a connection to the display server, and the content
//! is SERVED by the process that set it for as long as it is alive - there is no
//! system copy to hand it to unless a clipboard manager runs. So the handle is
//! opened the first time a report is copied (a palette that never copies never
//! connects) and held until the worker thread ends, which is when the palette
//! closes. `arboard` offers the content to a clipboard manager on that drop. With
//! none running, the block leaves with the palette. Named in `ux-spec.md` 7.
//!
//! # 🔴 Kept off the cloud. In the history or out of it, as asked
//!
//! Windows can upload the clipboard to the owner's account and sync it to their
//! other devices. The tool promises to send nothing over the network, and a copy
//! it triggers must not become an upload it caused - so on Windows EVERYTHING
//! this adapter writes carries the documented `CanUploadToCloudClipboard = 0`.
//! macOS has no such switch in this library - Universal Clipboard may carry the
//! text to a nearby Apple device, and that is recorded in `D68` rather than
//! hidden.
//!
//! The LOCAL history is the caller's choice ([`History`]). The report block
//! stays in it on purpose: a tester who copied three blocks and pastes them
//! into three tickets reaches for exactly that history (`D68`). The values of
//! clipboard mode stay out of it (`D71`), through the one switch the library
//! has on each system: `CanIncludeInClipboardHistory = 0` on Windows, the
//! `org.nspasteboard.ConcealedType` convention on macOS, and KDE's password
//! manager hint on Linux - read from the library's source, 3.6.1. What the
//! managers of other desktops do with it is theirs.

use std::cell::RefCell;

use nkb_app::ports::{Clipboard, ClipboardError, ClipboardReader, History, PasteError};
use nkb_core::inspect::Item;

/// The clipboard of the session the palette runs in.
#[derive(Default)]
pub struct SystemClipboard {
    handle: RefCell<Option<arboard::Clipboard>>,
}

impl SystemClipboard {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl Clipboard for SystemClipboard {
    fn put_text(&self, text: &str, history: History) -> Result<(), ClipboardError> {
        let mut slot = self.handle.borrow_mut();
        if slot.is_none() {
            *slot = Some(arboard::Clipboard::new().map_err(error)?);
        }
        let Some(clipboard) = slot.as_mut() else {
            // Just filled above. Said rather than unwrapped if it ever is not.
            return Err(ClipboardError::Failed {
                detail: "the clipboard handle vanished".to_owned(),
            });
        };
        let set = clipboard.set();
        #[cfg(windows)]
        let set = {
            use arboard::SetExtWindows;
            let set = set.exclude_from_cloud();
            match history {
                History::Keep => set,
                History::Skip => set.exclude_from_history(),
            }
        };
        #[cfg(target_os = "macos")]
        let set = {
            use arboard::SetExtApple;
            match history {
                History::Keep => set,
                History::Skip => set.exclude_from_history(),
            }
        };
        #[cfg(all(unix, not(target_os = "macos")))]
        let set = {
            use arboard::SetExtLinux;
            match history {
                History::Keep => set,
                History::Skip => set.exclude_from_history(),
            }
        };
        set.text(text).map_err(error)
    }
}

/// The clipboard of the session, read for a paste into a box of the Tools
/// window - the one place the tool reads it (`D207`).
///
/// Opened for each paste and closed after it, on the helper thread the paste
/// is read on: a tester pastes now and then, and a handle kept between pastes
/// would be a connection to the display server held for nothing on Linux.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClipboardReader;

impl ClipboardReader for SystemClipboardReader {
    fn read_text(&self, most: usize) -> Result<Vec<Item>, PasteError> {
        let items = read_items(most)?;
        if items.len() > most {
            return Err(PasteError::TooLong);
        }
        Ok(items)
    }
}

/// How many times the clipboard is tried, 5 ms apart, while another program
/// holds it open: 50 ms. Off the window's thread, so a little longer than
/// the 30 ms arboard gives a write.
#[cfg(windows)]
const OPEN_ATTEMPTS: usize = 10;

/// The text on the clipboard of Windows, as the UTF-16 units it is kept in.
///
/// Not through arboard: it turns the units into a `String` on the way, and a
/// lone surrogate comes out as U+FFFD - the inspector would show a character
/// that is not there. The text is `CF_UNICODETEXT`, which the system also
/// makes from text a program put there in another encoding, and it ends at
/// its first NUL, as every reader of that format reads it. Its size is known
/// before it is copied, so a text far too long is refused without being read.
#[cfg(windows)]
fn read_items(most: usize) -> Result<Vec<Item>, PasteError> {
    use clipboard_win::formats::CF_UNICODETEXT;
    use clipboard_win::{Clipboard as Opened, raw};

    let failed = |error: clipboard_win::ErrorCode| PasteError::Failed {
        detail: error.to_string().trim_end_matches('.').to_owned(),
    };
    let _open = Opened::new_attempts(OPEN_ATTEMPTS).map_err(|_| PasteError::Busy)?;
    if !raw::is_format_avail(CF_UNICODETEXT) {
        return Err(PasteError::NoText);
    }
    // An item is two units at most, four bytes, and a NUL ends the text.
    let largest = most.saturating_mul(4).saturating_add(2);
    if raw::size(CF_UNICODETEXT).is_some_and(|size| size.get() > largest) {
        return Err(PasteError::TooLong);
    }
    let mut bytes = Vec::new();
    raw::get_vec(CF_UNICODETEXT, &mut bytes).map_err(failed)?;
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .take_while(|unit| *unit != 0)
        .collect();
    Ok(nkb_core::inspect::items_of_utf16(&units))
}

/// The text on the clipboard of macOS or Linux, through arboard: both keep
/// text that is Unicode, so nothing is lost on the way to a `String`.
#[cfg(not(windows))]
fn read_items(_most: usize) -> Result<Vec<Item>, PasteError> {
    let read_error = |error: arboard::Error| match error {
        arboard::Error::ContentNotAvailable => PasteError::NoText,
        arboard::Error::ClipboardOccupied => PasteError::Busy,
        // On X11 the text comes as UTF-8, and the library refuses bytes that
        // are not, in a sentence about images (measured 2026-12-01 on Ubuntu,
        // tools/sondy/linux/okno-narzedzi-linux.py).
        arboard::Error::ConversionFailure => PasteError::NotUtf8,
        other => PasteError::Failed {
            detail: other.to_string().trim_end_matches('.').to_owned(),
        },
    };
    let text = arboard::Clipboard::new()
        .and_then(|mut clipboard| clipboard.get_text())
        .map_err(read_error)?;
    Ok(text.chars().map(Item::Scalar).collect())
}

/// The library's error, sorted onto the two answers the palette gives.
///
/// Only "held by somebody else" is passing - `arboard` has already retried it
/// (six attempts, five milliseconds apart, on Windows). Everything else keeps
/// the library's own sentence, without its full stop, because it is dropped into
/// the middle of one of ours.
fn error(error: arboard::Error) -> ClipboardError {
    match error {
        arboard::Error::ClipboardOccupied => ClipboardError::Busy,
        other => ClipboardError::Failed {
            detail: other.to_string().trim_end_matches('.').to_owned(),
        },
    }
}

#[cfg(test)]
#[allow(
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;

    // 🔴 No test here writes to the real clipboard, and that is a rule, not an
    // omission: `cargo test` runs while the owner works on this machine, and a
    // test that replaced their clipboard would destroy whatever they had copied.
    // What the real clipboard does is measured by `tools/petla-palety.ps1`, run
    // by hand with a warning first: the text, the history and cloud flags, and
    // the block. What CAN be checked without touching it is the sorting below.

    #[test]
    fn only_a_held_clipboard_is_passing() {
        assert_eq!(
            error(arboard::Error::ClipboardOccupied),
            ClipboardError::Busy
        );
        assert!(matches!(
            error(arboard::Error::ClipboardNotSupported),
            ClipboardError::Failed { .. }
        ));
    }

    #[test]
    fn the_library_sentence_loses_its_full_stop_and_nothing_else() {
        let ClipboardError::Failed { detail } = error(arboard::Error::Unknown {
            description: "the display went away.".to_owned(),
        }) else {
            panic!("an unknown error is not passing");
        };
        assert!(!detail.ends_with('.'), "{detail}");
        assert!(detail.contains("the display went away"), "{detail}");
    }
}
