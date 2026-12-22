//! A build for a system with no route to the keyboard: every answer says so by name.
//!
//! The browser extension's module is built this way too, for WebAssembly, and never calls it.

use crate::{SendError, SendOutcome, SendProgress, WindowRef};
use core::sync::atomic::AtomicBool;

/// Named rather than "this platform", so the message says something the
/// reader can act on.
const SYSTEM: &str = "this system";

/// Nothing sends here, so nothing is allowed to.
pub fn send_allowed() -> bool {
    false
}

pub fn foreground_window() -> Option<WindowRef> {
    None
}

pub fn send_text(
    _text: &str,
    _target: WindowRef,
    _halt: &AtomicBool,
    _progress: &mut dyn FnMut(SendProgress),
) -> Result<SendOutcome, SendError> {
    Err(SendError::Unsupported { system: SYSTEM })
}

pub fn send_chords(
    _chords: &[crate::Chord],
    _target: WindowRef,
    _halt: &AtomicBool,
) -> Result<usize, SendError> {
    Err(SendError::Unsupported { system: SYSTEM })
}
