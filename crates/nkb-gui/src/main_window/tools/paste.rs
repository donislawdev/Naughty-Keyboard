//! The one place the program reads the clipboard (`D207`, untouchable rule 17):
//! a paste into a box of a tool, when the tester presses the paste key or clicks
//! Paste. `clipboard_has_named_doors.rs` counts the call below and
//! refuses one anywhere else.
//!
//! # On a helper thread
//!
//! Reading the clipboard can mean waiting for the program that put the text
//! there: Windows asks a program that renders its text late for it, and X11
//! has nothing to read until the owner of the selection answers. A program
//! that does not answer must not freeze the window, so the read happens on a
//! thread of its own, and the window waits for it [`PASTE_WAIT`] at most - a
//! paste that comes in time goes into the box at once, as a paste does
//! anywhere, and a later one when it comes, the bottom of the window saying
//! meanwhile that the clipboard is being read. One paste at a time.

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::Duration;

use nkb_app::ports::{ClipboardReader, PasteError};
use nkb_core::inspect::Item;

/// How long a paste waits for the clipboard before the window goes on without
/// it - the wait of the pack list (`main_window/reading.rs`), and for its
/// reason: about where a delay starts to be noticed, an estimate.
pub const PASTE_WAIT: Duration = Duration::from_millis(100);

/// What a read of the clipboard brings.
pub(super) type Read = Result<Vec<Item>, PasteError>;

/// What came of waiting for a read.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Came {
    /// The read ended and brought this.
    Read(Read),
    /// The read is still under way.
    NotYet,
    /// Nothing will come: the thread reading ended without an answer.
    Lost,
}

/// A read of the clipboard under way.
pub(super) struct Reading {
    answer: Receiver<Read>,
    /// Why no thread could be started, when none was.
    refused: Option<String>,
}

/// Starts reading the clipboard's text, `most` items at most, on a thread of
/// its own.
pub(super) fn begin(reader: Arc<dyn ClipboardReader>, most: usize) -> Reading {
    let (send, answer) = mpsc::channel();
    let started = std::thread::Builder::new()
        .name("nkb-paste".to_owned())
        .spawn(move || {
            // Nobody waits for a paste of a window closed since.
            let _ = send.send(reader.read_text(most));
        });
    Reading {
        answer,
        refused: started.err().map(|error| error.to_string()),
    }
}

impl Reading {
    /// What came of the read, waiting `wait` for it at most.
    pub(super) fn wait(&self, wait: Duration) -> Came {
        if let Some(why) = &self.refused {
            return Came::Read(Err(PasteError::Failed {
                detail: why.trim_end_matches('.').to_owned(),
            }));
        }
        match self.answer.recv_timeout(wait) {
            Ok(read) => Came::Read(read),
            Err(RecvTimeoutError::Timeout) => Came::NotYet,
            Err(RecvTimeoutError::Disconnected) => Came::Lost,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// A clipboard that answers when the test lets it.
    struct Held(Mutex<Option<mpsc::Receiver<Read>>>);

    impl ClipboardReader for Held {
        fn read_text(&self, _most: usize) -> Result<Vec<Item>, PasteError> {
            let answer = self.0.lock().ok().and_then(|mut slot| slot.take());
            answer
                .and_then(|answer| answer.recv().ok())
                .unwrap_or(Err(PasteError::NoText))
        }
    }

    #[test]
    fn a_slow_clipboard_does_not_hold_the_window_and_comes_when_it_answers() {
        let (answer, held) = mpsc::channel();
        let reading = begin(Arc::new(Held(Mutex::new(Some(held)))), 10);
        assert_eq!(reading.wait(Duration::from_millis(20)), Came::NotYet);
        let _ = answer.send(Ok(vec![Item::Scalar('a')]));
        assert_eq!(
            reading.wait(Duration::from_secs(10)),
            Came::Read(Ok(vec![Item::Scalar('a')]))
        );
    }
}
