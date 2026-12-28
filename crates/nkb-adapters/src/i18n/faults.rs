//! What the tool says when it fails itself (`ux-spec.md` 6 B): before there is a
//! palette to say it in, and after the thread behind the palette stopped.

use super::fill;
use crate::language::said;

/// A failure that happens before the palette exists.
///
/// Declared here rather than matched from `app` or `core`, because there is no
/// type to match on. The failure comes out of the graphics library as its own error, and the KINDS of startup
/// failure are not something this product models - it models packs, values and
/// sequences. A key still has to be a variant rather than a bare function, so
/// that `ux-spec.md` 6 and `tools/sprawdz-kontrakt.py` see it the same shape as
/// every other sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Startup {
    /// The window could not be created at all.
    WindowFailed,
    /// The system would not give the palette the thread that holds its
    /// shortcuts and runs its sequence (R08).
    WorkerFailed,
}

/// The pattern for a startup failure. `ux-spec.md` 6, section B.
///
/// ⚠️ The sentence names an environment variable, which document `08` section 3
/// would normally call an implementation detail. It stays because the same
/// document's section 4 is stronger here: an option that will do nothing in
/// somebody's setup MUST say so, and this is the only thing a tester can
/// actually do today. Slint has no runtime fallback from its hardware renderer
/// to the software one (`OBS-103`), so without the variable the answer would be
/// "it does not work", full stop.
fn pattern_startup(failure: Startup) -> &'static str {
    said!(match failure {
        Startup::WindowFailed => {
            "Naughty Keyboard could not open its window: {reason}. If this machine has no graphics acceleration, set SLINT_BACKEND=winit-software and start it again."
        }
        Startup::WorkerFailed => {
            "Naughty Keyboard could not start listening for its shortcuts: {reason}. Start it again, and report it with this text if it happens again."
        }
    })
}

/// What the tool says when it could not start.
///
/// `reason` is the graphics library's or the system's own error text: English,
/// untranslatable, and in the sentence because without it a tester has nothing
/// to put in a bug report.
#[must_use]
pub fn startup_failure(failure: Startup, reason: &str) -> String {
    fill(pattern_startup(failure), &[("reason", reason)])
}

/// A fault of the tool itself, said in the palette while it still stands.
/// `ux-spec.md` 6, section B.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// The thread behind the palette stopped on a fault, and the fault came
    /// with words of its own (R08).
    WorkerStopped,
    /// The same, for a fault that came with none.
    WorkerStoppedWithoutReason,
}

/// The pattern for a fault of the tool. `ux-spec.md` 6, section B.
///
/// The palette stays on the screen after the thread behind it is gone, and
/// without these words it would look ready while no shortcut does anything.
fn pattern_fault(fault: Fault) -> &'static str {
    said!(match fault {
        Fault::WorkerStopped => {
            "The palette stopped answering its shortcuts after a fault in the program: {reason}. Close it, start it again, and report the fault with this text."
        }
        Fault::WorkerStoppedWithoutReason => {
            "The palette stopped answering its shortcuts after a fault in the program. Close it, start it again, and report the fault."
        }
    })
}

/// What the palette says when the thread behind it stopped on a fault.
///
/// `reason` is the fault's own text, English like every internal message
/// (untouchable rule 6), and in the sentence because it is what a bug report
/// needs. `None` when the fault carried no text.
#[must_use]
pub fn worker_stopped(reason: Option<&str>) -> String {
    match reason {
        Some(reason) => fill(pattern_fault(Fault::WorkerStopped), &[("reason", reason)]),
        None => pattern_fault(Fault::WorkerStoppedWithoutReason).to_owned(),
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// Every sentence of this file, for the rules that hold for all of them.
    ///
    /// The reasons carry no full stop of their own: the rule that counts
    /// sentences is about ours, and an error text of a library with three full
    /// stops would fail it for something we did not write.
    pub(in crate::i18n) fn every_sentence() -> Vec<String> {
        vec![
            startup_failure(Startup::WindowFailed, "no OpenGL context"),
            startup_failure(Startup::WorkerFailed, "out of memory"),
            worker_stopped(Some("index out of bounds")),
            worker_stopped(None),
        ]
    }
}
