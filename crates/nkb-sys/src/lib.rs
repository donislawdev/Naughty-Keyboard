//! Talking to the operating system, and nothing else.
//!
//! This package knows what a keystroke is. It does not know what a pack is, what
//! a value is, or that a catalogue exists - and it depends on no other crate of
//! ours, which is what keeps that true.
//!
//! # Why this crate exists at all
//!
//! The workspace sets `unsafe_code = "forbid"`, and `forbid` cannot be lifted
//! from inside the code: measured 2026-09-08, `#![allow(unsafe_code)]` under it
//! is `error[E0453]`. Rather than weaken the rule for four packages that have no
//! business calling the system, `unsafe` was given one small room of its own.
//! `tests/unsafe_lives_here_only.rs` is what keeps everyone else out of it.

pub mod appearance;
// Windows feeds it, the tests run it everywhere. Elsewhere it would be dead code,
// and `clippy -D warnings` refuses that on macOS and Linux (seen 2026-09-23).
#[cfg(any(windows, target_os = "macos", target_os = "linux", test))]
mod cadence;
#[cfg(any(windows, target_os = "macos", test))]
mod confirm;
#[cfg(any(windows, target_os = "macos", target_os = "linux", test))]
mod escape;
pub mod field;
pub mod folders;
pub mod held;
pub mod hotkey;
pub mod layout;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(any(target_os = "linux", test))]
mod linux_at_once;
#[cfg(any(target_os = "linux", test))]
mod linux_atspi_rules;
#[cfg(any(target_os = "linux", test))]
mod linux_clearing_rules;
#[cfg(any(target_os = "linux", test))]
mod linux_folder_rules;
#[cfg(any(target_os = "linux", test))]
mod linux_hotkeys;
#[cfg(any(target_os = "linux", test))]
mod linux_ibus_rules;
#[cfg(any(target_os = "linux", test))]
mod linux_portal_rules;
#[cfg(any(target_os = "linux", test))]
mod linux_remap_rules;
#[cfg(any(target_os = "linux", test))]
mod linux_rules;
#[cfg(any(target_os = "linux", test))]
mod linux_shifted_chord_rules;
#[cfg(any(target_os = "linux", test))]
mod linux_window_rules;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(any(target_os = "macos", test))]
mod macos_hotkeys;
#[cfg(any(target_os = "macos", test))]
mod macos_rules;
pub mod memory;
pub mod portal;
pub mod privilege;
pub mod program;
#[cfg(any(windows, test))]
mod queue_rules;
pub mod screens;
mod send;
pub mod spaces;
pub mod startup;
#[cfg(any(windows, target_os = "macos", target_os = "linux", test))]
mod text_keys;
pub mod text_services;
#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
mod unsupported;
pub mod window;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
mod windows_keys;

pub use send::{
    Chord, Following, MODIFIER_RELEASE_WAIT, NavKey, SendError, SendOutcome, SendProgress,
    StopReason, UNNAMED_WINDOW, Waiting, WindowRef, can_press_chords, can_send, foreground_window,
    route_refusal, send_allowed, send_chords, send_target, send_text,
};
