//! The keyboard, taken for a window of the program and handed back.
//!
//! The small window refuses the keyboard for the whole run (`D62`), so whatever
//! needs one - a search, a rule to type, a chord to record - is a window of its
//! own, and on closing the keyboard goes back to the field it was taken from, or
//! the program says it could not (`ux-spec.md` 5.2).
//!
//! # Asking, and reading back
//!
//! Showing a window does not give it the keyboard, and that is measured rather
//! than read: `tools/sonda-okno-paczek`, 2026-09-29, the shortcut sent from a
//! third process. Shown alone the window stayed behind the application under
//! test 3 times out of 3 and the letters meant for the search went into the
//! field under test. Asking for the foreground on this thread after the shortcut
//! worked 3 out of 3, and handing it back BEFORE hiding put the next letter in
//! the field again 3 out of 3. So a window that opens asks and reads back, and
//! one that closes hands back and then hides - in that order.
//!
//! # Coming in while the shortcut is still held
//!
//! A window can get the keyboard of its own thread before it gets the
//! foreground: `show()` activates it there, and winit then reports every key
//! held at that moment as pressed - the shortcut's Alt and Shift. The person
//! lets go while the application under test is still in front, so the releases
//! go there, and Slint keeps believing the keys held. It forgets modifiers when
//! a window goes inactive, never when one becomes active, and it keeps them for
//! the whole process. Once the foreground arrives, every letter came with Alt
//! and the search took it for a shortcut - the person typed and nothing
//! happened, without a word (`OBS-151`, `slint.md` 2.34, read in winit 0.30.13
//! and i-slint-core 1.18.1). So a window forgets them itself when it becomes
//! active: [`forget_held_modifiers`].

use std::cell::Cell;

use nkb_adapters::LentFocus;
use nkb_adapters::i18n;

use crate::on_request;

/// Moving the keyboard to a window and back.
///
/// A trait so what the window does with the answers is tested without a
/// system that has windows to move between. The errors are the system layer's
/// own words, because they go into a sentence as its reason.
pub trait Keyboard {
    /// Remembers who holds the keyboard - before the window shows, because
    /// afterwards the answer is the window itself.
    fn remember(&self);
    /// Whether the one remembered is a window of another program - a field a
    /// value may go to. A window of ours that had the keyboard is a place to go
    /// back to, never one to type a value in.
    fn remembers_a_field(&self) -> bool;
    /// Takes the keyboard for `window`, its raw handle.
    ///
    /// # Errors
    ///
    /// Why it stayed elsewhere.
    fn take(&self, window: Option<u64>) -> Result<(), String>;
    /// Gives it back to whoever was remembered.
    ///
    /// # Errors
    ///
    /// Why it could not be given back.
    fn give_back(&self, window: Option<u64>) -> Result<(), String>;
}

/// The system's keyboard, through [`LentFocus`].
#[derive(Debug, Default)]
pub struct SystemKeyboard {
    lent: Cell<Option<LentFocus>>,
    /// A window of ours had the keyboard when it was remembered.
    from_ours: Cell<bool>,
}

impl Keyboard for SystemKeyboard {
    fn remember(&self) {
        self.from_ours.set(on_request::ours_hold());
        self.lent.set(Some(LentFocus::remember()));
    }

    fn remembers_a_field(&self) -> bool {
        !self.from_ours.get()
    }

    fn take(&self, window: Option<u64>) -> Result<(), String> {
        self.lent
            .get()
            .unwrap_or_else(LentFocus::remember)
            .take_for(window)
            .map_err(|error| i18n::focus_reason(&error))
    }

    fn give_back(&self, window: Option<u64>) -> Result<(), String> {
        // Nothing remembered means nothing was lent: the window never opened.
        self.lent.take().map_or(Ok(()), |lent| {
            lent.give_back(window)
                .map_err(|error| i18n::focus_reason(&error))
        })
    }
}

/// Every modifier key Slint keeps a pressed state for - `InternalKeyboardModifierState`
/// in i-slint-core 1.18.1, read, not guessed. A key missing here would stay
/// stuck, so the list is all of them rather than the shortcut's own.
pub(crate) const MODIFIERS: [slint::platform::Key; 8] = [
    slint::platform::Key::Alt,
    slint::platform::Key::AltGr,
    slint::platform::Key::Control,
    slint::platform::Key::ControlR,
    slint::platform::Key::Shift,
    slint::platform::Key::ShiftR,
    slint::platform::Key::Meta,
    slint::platform::Key::MetaR,
];

/// Tells `window` that no modifier is held - on the moment the window becomes
/// active, for the reason the module header gives.
///
/// Releases, not a reset: Slint has no public way to clear its modifier state,
/// and a release of each key is the one event that clears it. A key still
/// physically held at that moment is forgotten too, and the cost is named: a
/// letter typed while the tester keeps holding the shortcut's Alt goes into
/// the search instead of being passed on as `Alt+letter`. The windows have
/// no such shortcut, and the tool's own shortcuts are taken by the system
/// before any window sees them. The reverse error - every letter lost - is
/// what `OBS-151` measured.
///
/// Public so the probe `tools/sonda-klawisze` (`akord naprawa`) runs this very
/// code on a live window.
pub fn forget_held_modifiers(window: &slint::Window) {
    for key in MODIFIERS {
        window.dispatch_event(slint::platform::WindowEvent::KeyReleased { text: key.into() });
    }
}

/// Makes `window` build its whole element tree now, so that the size the
/// backend creates it with is the size its layout asks for.
///
/// 🔴 Measured, not read (`OBS-154`, `slint.md` 2.40, Slint 1.18.1, winit
/// backend). The backend creates every window, hidden, as the event loop
/// starts, at the preferred size of its layout, and a later `show()` keeps that
/// size. A window that was never shown, drawn or sent an event has not built
/// its whole tree, and its layout then reports a maximum no larger than its
/// content's minimum: the pack window was created 360 x 560 instead of
/// 440 x 560. Once the tree is built the same window asks for 440 x 560, with
/// no maximum, and is created at that size.
///
/// A pointer leaving the window is the lightest event Slint answers by building
/// the tree first (`process_mouse_input`), and on a window nothing hovers over
/// it does nothing else. Slint has no public call that only builds the tree.
/// Should a later Slint build it before answering for the layout, this becomes
/// a no-op.
pub(crate) fn build_before_the_loop(window: &slint::Window) {
    window.dispatch_event(slint::platform::WindowEvent::PointerExited);
}
