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
    /// Why it could not be given back. The one remembered is remembered still,
    /// so that asking again is asking the system again.
    fn give_back(&self, window: Option<u64>) -> Result<(), String>;
    /// Whether the keyboard goes back only with the window, once it is hidden: a
    /// window that stays on the screen there keeps the keyboard, whatever
    /// [`Self::give_back`] answered.
    fn goes_back_by_hiding(&self) -> bool;
}

/// The system's keyboard, through [`LentFocus`].
#[derive(Debug, Default)]
pub struct SystemKeyboard {
    lent: Cell<Option<LentFocus>>,
    /// The answer of [`Keyboard::remembers_a_field`], found when the keyboard is
    /// remembered: windows ask for it after they have given the keyboard back.
    a_field: Cell<bool>,
}

impl Keyboard for SystemKeyboard {
    fn remember(&self) {
        let lent = LentFocus::remember();
        self.a_field
            .set(!on_request::ours_hold() && lent.has_somewhere_to_go());
        self.lent.set(Some(lent));
    }

    fn remembers_a_field(&self) -> bool {
        self.a_field.get()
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
        let Some(lent) = self.lent.get() else {
            return Ok(());
        };
        lent.give_back(window)
            .map_err(|error| i18n::focus_reason(&error))?;
        // Only now. Forgotten before the system did it, the next question would
        // be answered with a yes and the keyboard would still be here.
        self.lent.set(None);
        Ok(())
    }

    fn goes_back_by_hiding(&self) -> bool {
        LentFocus::goes_back_by_hiding()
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

#[cfg(test)]
mod tests {
    use super::{Keyboard as _, SystemKeyboard};

    /// A hand-back that failed is not answered with a yes the second time: a
    /// value would then be typed into the window the keyboard never left. A
    /// window without a handle fails on every system, and moves nothing.
    #[test]
    fn a_hand_back_that_failed_fails_again_when_asked_again() {
        let keyboard = SystemKeyboard::default();
        assert_eq!(keyboard.give_back(None), Ok(()), "nothing was lent");
        keyboard.remember();
        let first = keyboard.give_back(None);
        assert!(first.is_err());
        assert_eq!(keyboard.give_back(None), first);
    }

    /// The windows that close for a value ask whether there is a field for it
    /// once the keyboard is back there. Meaningful where a window is in front
    /// while the test runs, which is every desktop.
    #[test]
    fn the_field_is_known_still_when_the_keyboard_is_back_in_it() {
        let keyboard = SystemKeyboard::default();
        keyboard.remember();
        let known = keyboard.remembers_a_field();
        // No window has this handle, so nothing of ours is in front.
        let _ = keyboard.give_back(Some(u64::from(u32::MAX)));
        assert_eq!(keyboard.remembers_a_field(), known);
    }
}
