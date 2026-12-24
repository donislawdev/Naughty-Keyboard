//! What the assistant asked for, a line a request, on standard error. An app keeps
//! that stream of its servers in a file, and that file is where a person looks to
//! see what was done in their name.
//!
//! # Why a thread writes it
//!
//! The protocol lets an app never read that stream. A pipe nobody reads is full after
//! a few hundred lines, and the next write to it waits for ever, which would stop the
//! answers too. So the lines go through a queue, and one that finds it full is
//! counted and dropped.

use std::cell::Cell;
use std::io::Write as _;
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel};
use std::time::Duration;

/// How many lines may wait to be written.
const WAITING: usize = 1000;

/// How long the last lines get to be written once the connection is over.
const LAST_LINES: Duration = Duration::from_secs(1);

pub(super) struct Log {
    lines: SyncSender<String>,
    dropped: Cell<usize>,
    /// Whether the faults of the program come here.
    takes_faults: Cell<bool>,
    /// Closed by the thread once it wrote everything.
    written: Receiver<()>,
}

impl Log {
    pub(super) fn start() -> Self {
        Self::to(|line| {
            let _ = writeln!(crate::output::err(), "nkb mcp: {line}");
        })
    }

    fn to(write: impl Fn(&str) + Send + 'static) -> Self {
        let (lines, waiting) = sync_channel::<String>(WAITING);
        let (done, written) = sync_channel::<()>(0);
        std::thread::spawn(move || {
            for line in waiting {
                write(&line);
            }
            drop(done);
        });
        Self {
            lines,
            dropped: Cell::new(0),
            takes_faults: Cell::new(false),
            written,
        }
    }

    /// Writes one line, or counts it when there is no room.
    pub(super) fn say(&self, line: String) {
        let dropped = self.dropped.get();
        if dropped > 0 {
            let said =
                format!("{dropped} log lines were dropped, because the app did not read this log");
            if self.lines.try_send(said).is_err() {
                self.dropped.set(dropped + 1);
                return;
            }
            self.dropped.set(0);
        }
        if self.lines.try_send(line).is_err() {
            self.dropped.set(self.dropped.get() + 1);
        }
    }

    /// Until [`Self::end`], a fault in this program goes into the log as the place it
    /// happened at. What it says by itself may repeat the text a tool was looking at.
    pub(super) fn take_faults(&self) {
        let lines = self.lines.clone();
        self.takes_faults.set(true);
        std::panic::set_hook(Box::new(move |fault| {
            let place = fault
                .location()
                .map_or_else(String::new, |place| format!(" at {place}"));
            let _ = lines.try_send(format!("a fault in this program{place}"));
        }));
    }

    /// Waits for what was said to be written, for a moment at most. A write nobody
    /// reads cannot be called back, so its thread ends with the process.
    pub(super) fn end(self) {
        let Self {
            lines,
            takes_faults,
            written,
            ..
        } = self;
        // The thread ends once every sender is gone, the one for faults included.
        if takes_faults.get() {
            drop(std::panic::take_hook());
        }
        drop(lines);
        let ended = written.recv_timeout(LAST_LINES);
        debug_assert!(
            matches!(
                ended,
                Err(RecvTimeoutError::Disconnected | RecvTimeoutError::Timeout)
            ),
            "nothing is ever sent there"
        );
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[test]
    fn what_is_said_is_written_in_order_before_the_log_ends() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&seen);
        let log = Log::to(move |line| kept.lock().expect("lock").push(line.to_owned()));
        for number in 0..50 {
            log.say(number.to_string());
        }
        log.end();
        let seen = seen.lock().expect("lock");
        assert!(
            seen.iter().map(String::as_str).eq((0..50)
                .map(|n| n.to_string())
                .collect::<Vec<_>>()
                .iter()
                .map(String::as_str))
        );
    }

    #[test]
    fn a_fault_is_logged_by_its_place_and_never_by_its_words() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&seen);
        let log = Log::to(move |line| kept.lock().expect("lock").push(line.to_owned()));
        log.take_faults();
        let fault = std::panic::catch_unwind(|| panic!("correct horse battery staple"));
        let began = std::time::Instant::now();
        log.end();
        assert!(fault.is_err());
        assert!(began.elapsed() < LAST_LINES, "the log waited for itself");
        let seen = seen.lock().expect("lock").join("\n");
        assert!(seen.contains("a fault in this program at "), "{seen}");
        assert!(
            seen.contains("log.rs:") && !seen.contains("horse"),
            "{seen}"
        );
    }

    #[test]
    fn a_log_nobody_reads_drops_lines_counts_them_and_never_waits() {
        let (let_go, held) = sync_channel::<()>(0);
        let held = Mutex::new(held);
        let seen = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&seen);
        let log = Log::to(move |line| {
            // Held until the test lets go, as a write to a full pipe is.
            let _ = held.lock().expect("lock").recv();
            kept.lock().expect("lock").push(line.to_owned());
        });
        // One line is with the thread or in the queue, the rest of the room is full.
        for _ in 0..WAITING + 50 {
            log.say("line".to_owned());
        }
        assert!((49..=50).contains(&log.dropped.get()));
        drop(let_go);
        // Everything that found room was written, so there is room again.
        while seen.lock().expect("lock").len() < WAITING {
            std::thread::yield_now();
        }
        log.say("after".to_owned());
        log.end();
        let seen = seen.lock().expect("lock");
        assert!(
            seen.iter()
                .any(|line| line.contains("log lines were dropped"))
        );
        assert_eq!(seen.last().map(String::as_str), Some("after"));
    }
}
