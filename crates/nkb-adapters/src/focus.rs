//! Keeping the keyboard focus where the tester put it.
//!
//! # Why this thin file exists rather than a direct call
//!
//! The same reason as `startup.rs`, one layer over. `nkb-gui` depends on `core`,
//! `app` and this package, never on `nkb-sys`: `architektura.md` 2.3 makes the
//! graphical package an ADAPTER, and an adapter that calls the operating system
//! directly has stopped being one. Adding `nkb-sys` to it would also mean
//! widening the explicit allow-list in `tools/sprawdz-warstwy.ps1`, which buys
//! nothing and opens the door for every later call.
//!
//! The other half of the reason is specific to this seam. Measured 2026-09-22
//! with `tools/sonda-ognisko`, ten runs per variant: `WS_EX_NOACTIVATE` on its
//! own leaves the palette holding the foreground nine times out of ten, and
//! handing the foreground back on its own leaves a click on the palette stealing
//! the focus five times out of five. Each half looks like a fix and neither is
//! one. So they are not exported separately from here: [`KeptFocus`] is the only
//! way to reach them, and it does both or reports why not.
//!
//! # Why remembering is a separate step, and a type rather than an argument
//!
//! The window whose focus is being protected has to be read BEFORE the palette
//! opens, and the flag can only go on AFTER the window manager has created the
//! window - measured at 258 to 489 ms later. Those two moments are far apart in
//! the caller's code, and an argument passed between them is an argument that
//! can be forgotten or invented. A value that can only be made by
//! [`KeptFocus::remember`] cannot be either.

use nkb_sys::WindowRef;
use nkb_sys::program::is_ours;
use nkb_sys::spaces::SpacesError;
use nkb_sys::window::{
    FocusError, KeyMenuError, can_refuse_focus, hand_back_foreground, holds_foreground,
    refuse_activation, show_quietly, take_foreground,
};

/// Which window held the keyboard focus before the palette opened.
///
/// Make one with [`Self::remember`] before showing the window, then call
/// [`Self::refuse_for`] once the window handle exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeptFocus {
    /// `None` when nothing held the foreground - a fresh session, a desktop with
    /// no window up. There is then nobody to hand it back to, which is a fact
    /// about the desktop rather than a failure of ours.
    previous: Option<WindowRef>,
}

impl KeptFocus {
    /// Reads who holds the keyboard focus right now.
    ///
    /// Call this BEFORE the palette's window exists. Afterwards the answer is
    /// the palette itself, and handing the focus back to ourselves is a no-op
    /// that looks like a success.
    #[must_use]
    pub fn remember() -> Self {
        Self {
            previous: nkb_sys::foreground_window(),
        }
    }

    /// The same, unless a window of this program has the focus now: that one is on
    /// its way out, and what `self` remembers stays.
    #[must_use]
    pub fn or_now(self) -> Self {
        let now = Self::remember();
        if now.previous.is_some_and(is_ours) {
            self
        } else {
            now
        }
    }

    /// Whether this build can refuse the focus at all.
    ///
    /// Lets a caller say so once instead of repeating a `cfg`, and lets a test
    /// ask the question without knowing which system it is on.
    #[must_use]
    pub fn possible() -> bool {
        can_refuse_focus()
    }

    /// Whether the windows of this program stand on XWayland, the X server inside a
    /// Wayland compositor. The palette is then made as a notification with no frame of the
    /// system's, so that a click on it does not take the keyboard, and it draws a frame of
    /// its own (`D145` point 38). Asked once, before the window is made.
    #[must_use]
    pub fn on_xwayland() -> bool {
        nkb_sys::window::on_xwayland()
    }

    /// Whether `window` - the raw handle of our own window, `None` while the
    /// library has none to give - is the one in front right now.
    ///
    /// Asked on macOS, where a click on the palette takes the front a moment
    /// after the press and the palette gives it back (`macos/window.rs`): the
    /// give-back is only called once the front is ours, and a front that is not
    /// is waited for, not assumed.
    #[must_use]
    pub fn is_in_front(window: Option<u64>) -> bool {
        window.is_some_and(|window| nkb_sys::foreground_window() == Some(WindowRef(window)))
    }

    /// Makes `window` refuse activation and hands the focus back.
    ///
    /// `window` is the raw handle of the palette's own window, as the graphical
    /// library reports it, and `None` when the library has none to give yet. A
    /// plain number rather than a type of ours on purpose: it is exactly what
    /// the caller knows, and widening it into something richer here would invent
    /// knowledge this layer does not have.
    ///
    /// The `Option` is in the signature rather than in the caller because the
    /// missing handle has a SENTENCE, and a caller left to invent one would put
    /// a literal where untouchable rule 9 forbids it.
    ///
    /// Both halves run, in this order, and the FIRST failure is returned. The
    /// order matters: the flag going on before the hand-back means that the
    /// moment the focus moves the window is already unable to take it again.
    ///
    /// # Errors
    ///
    /// Whatever `nkb-sys` reports: the style not taking, the palette still
    /// holding the foreground, or no route on this system.
    pub fn refuse_for(self, window: Option<u64>) -> Result<(), FocusError> {
        let window = WindowRef(window.ok_or(FocusError::HandleUnavailable)?);
        refuse_activation(window)?;
        hand_back_foreground(window, self.previous)
    }

    /// Gives the focus back once more, if the window took it again: no flag, only the
    /// hand-back of [`Self::refuse_for`], which does nothing when the window does not hold
    /// the focus.
    ///
    /// On X11 the toolkit asks the window manager to activate a window as it shows it, and
    /// that request comes AFTER the handle exists (`nkb-sys`, `linux/window.rs`), so the
    /// hand-back of `refuse_for` can find the focus not yet taken. The caller that knows
    /// there is such a request coming asks again for a moment.
    ///
    /// # Errors
    ///
    /// The same as `refuse_for` for its second half.
    pub fn hand_back_for(self, window: Option<u64>) -> Result<(), FocusError> {
        let ours = window.map(WindowRef).ok_or(FocusError::HandleUnavailable)?;
        hand_back_foreground(ours, self.previous)
    }

    /// Puts `window`, which the tester minimized, back on the screen and leaves
    /// the keyboard where it was (`UX-GUI-101`).
    ///
    /// `by_toolkit` is the toolkit's own way back, taken where the system gives
    /// us none or ours did not show the window. It may take the keyboard, and so
    /// may a window manager with a window it shows, so the hand-back of
    /// [`Self::refuse_for`] follows either way. Make `self` with
    /// [`Self::remember`] right before, while the tester's window is in front.
    ///
    /// # Errors
    ///
    /// The same as `refuse_for` for its second half.
    pub fn bring_back_for(
        self,
        window: Option<u64>,
        by_toolkit: impl FnOnce(),
    ) -> Result<(), FocusError> {
        let shown = window
            .map(WindowRef)
            .ok_or(FocusError::HandleUnavailable)
            .and_then(show_quietly);
        if shown.is_err() {
            by_toolkit();
        }
        self.hand_back_for(window)
    }
}

/// The keyboard focus lent to a window of ours that must take it - the main
/// window - and the window it goes back to.
///
/// The palette's [`KeptFocus`] turned inside out: that window never takes the
/// focus, this one takes it on opening and gives it back on closing
/// (`ux-spec.md` 5.2). A separate type rather than a mode of the other, so a
/// caller cannot take the focus for the palette by picking the wrong flag.
///
/// Remembered BEFORE the window shows, for the reason [`KeptFocus::remember`]
/// gives: afterwards the answer is our own window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LentFocus {
    /// `None` when nothing held the foreground - then there is nobody to give
    /// it back to, and giving back says so.
    previous: Option<WindowRef>,
}

impl LentFocus {
    /// Reads who holds the keyboard focus right now.
    #[must_use]
    pub fn remember() -> Self {
        Self {
            previous: nkb_sys::foreground_window(),
        }
    }

    /// Whether a window of another program has the keyboard after us, so that a
    /// value may be typed there: the one remembered, or whichever one the desktop
    /// picks where it is the one to pick ([`Self::goes_back_by_hiding`]).
    #[must_use]
    pub fn goes_to_another_program(self) -> bool {
        match self.previous {
            Some(window) => !is_ours(window),
            None => Self::goes_back_by_hiding(),
        }
    }

    /// Whether the keyboard leaves a window of ours only when that window is
    /// hidden. So it is on `XWayland`: a program there can neither name the
    /// application that had the keyboard nor give it to it, and the desktop does
    /// it once the window is gone (`OBS-221`).
    #[must_use]
    pub fn goes_back_by_hiding() -> bool {
        KeptFocus::on_xwayland()
    }

    /// Brings `window` - the raw handle of our own window, `None` while the
    /// library has none to give - to the foreground.
    ///
    /// # Errors
    ///
    /// The handle missing, the system keeping another window in front, or no
    /// route on this system.
    pub fn take_for(&self, window: Option<u64>) -> Result<(), FocusError> {
        take_foreground(WindowRef(window.ok_or(FocusError::HandleUnavailable)?))
    }

    /// Gives the foreground back to the window remembered, if `window` holds
    /// it. A window that lost it already - the tester clicked elsewhere - has
    /// nothing to give back, and that is a success.
    ///
    /// # Errors
    ///
    /// The handle missing, our window still in front after the attempt, or no
    /// route on this system.
    pub fn give_back(self, window: Option<u64>) -> Result<(), FocusError> {
        let window = WindowRef(window.ok_or(FocusError::HandleUnavailable)?);
        hand_back_foreground(window, self.previous)
    }
}

/// Waits until the system says what has the keyboard, once a window of ours gave it back,
/// so that the field is asked about and not that window (`nkb_sys::field::await_focus`).
/// For a thread that may wait half a second, never the one of the windows.
pub fn await_the_field() {
    nkb_sys::field::await_focus();
}

/// Keeps the menu of `window` - the raw handle of our own window, `None`
/// while the library has none to give - from opening from the keyboard, so
/// `Alt+Space` pressed as a new shortcut opens no menu over the page
/// (K5.4, `slint.md` 2.37). Called for every window the program makes for it.
///
/// # Errors
///
/// The handle missing, the system refusing, or no route on this system.
pub fn no_keyboard_menu(window: Option<u64>) -> Result<(), KeyMenuError> {
    nkb_sys::window::no_keyboard_menu(WindowRef(window.ok_or(KeyMenuError::HandleUnavailable)?))
}

/// Whether `window` - the raw handle of our own window, `None` while the
/// library has none to give - holds the keyboard, as the system says it now.
/// `None` where the system is not asked, which is everywhere but X11
/// (`nkb_sys::window::holds_foreground` says why), and without a handle.
#[must_use]
pub fn holds_keyboard(window: Option<u64>) -> Option<bool> {
    holds_foreground(WindowRef(window?))
}

/// Whether `window` - the raw handle of our own window - is where the keys go
/// now. Asked before a value is typed, so that it does not go into a window of
/// ours. `None` where the system cannot say it of one window - macOS answers
/// for a whole program - and without a handle.
#[must_use]
pub fn is_in_front(window: Option<u64>) -> Option<bool> {
    let window = window?;
    if cfg!(windows) {
        return Some(nkb_sys::foreground_window() == Some(WindowRef(window)));
    }
    holds_keyboard(Some(window))
}

/// What the palette's window stood as before it stepped aside, and how it can fail
/// (`D145` point 77). Types of `nkb-sys` passed on as they are: the graphical package does
/// not depend on it.
pub use nkb_sys::window::{Aside, StackingError};

/// Takes `window` - the raw handle of the palette's own window, `None` while the library has
/// none to give - off the top of the other windows, for the time the system shows a window of
/// its own that asks the person something (`D145` point 77, `OBS-232`).
///
/// Call it BEFORE the question is put and keep what it returns until the answer: a window that
/// leaves the top after the window of the system has opened stays above it.
///
/// # Errors
///
/// The handle missing, or the window manager keeping the palette on top.
pub fn step_aside(window: Option<u64>) -> Result<Aside, StackingError> {
    nkb_sys::window::step_aside(WindowRef(window.ok_or(StackingError::HandleUnavailable)?))
}

/// Puts `window` back on top, as `aside` says it stood.
///
/// # Errors
///
/// The handle missing, or the window manager not putting the palette back, which leaves it
/// behind the application under test.
pub fn step_back(window: Option<u64>, aside: &Aside) -> Result<(), StackingError> {
    nkb_sys::window::step_back(
        WindowRef(window.ok_or(StackingError::HandleUnavailable)?),
        aside,
    )
}

/// Lets every window of this program that exists now stand in the space of an
/// application in full screen, and answers how many it did that for (`OBS-193`).
///
/// Here with the focus calls because it is asked at the same moment: once the
/// window manager has made the palette's window, on the thread that owns it. On
/// every system but macOS there is no such space and the answer is `Ok(0)`.
///
/// # Errors
///
/// The program having no window yet, the system keeping the old setting, or the
/// windows being asked from a thread that does not own them.
pub fn stand_over_full_screen() -> Result<usize, SpacesError> {
    nkb_sys::spaces::stand_over_full_screen()
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;

    #[test]
    fn a_lent_focus_with_no_handle_says_the_handle_is_missing_on_every_system() {
        let lent = LentFocus::remember();
        assert_eq!(lent.take_for(None), Err(FocusError::HandleUnavailable));
        assert_eq!(lent.give_back(None), Err(FocusError::HandleUnavailable));
    }

    #[test]
    fn handing_back_again_with_no_handle_says_the_handle_is_missing_on_every_system() {
        // The answer of the repeated hand-back at the end of the settling is shown to the
        // tester, so a missing handle must not read as a hand-back that went well.
        assert_eq!(
            KeptFocus::remember().hand_back_for(None),
            Err(FocusError::HandleUnavailable)
        );
    }

    #[test]
    fn handing_back_again_for_a_window_that_holds_nothing_is_not_a_failure() {
        // Zero is no window, so it never holds the focus and there is nothing to give back.
        let outcome = KeptFocus::remember().hand_back_for(Some(0));
        if KeptFocus::possible() {
            assert_eq!(outcome, Ok(()));
        } else {
            assert!(matches!(outcome, Err(FocusError::Unsupported { .. })));
        }
    }

    /// The toolkit is asked where the system did not show the window - without a
    /// handle, and on macOS always - and the missing handle is still said.
    #[test]
    fn a_window_the_system_cannot_bring_back_is_left_to_the_toolkit() {
        let mut asked = false;
        let outcome = KeptFocus::remember().bring_back_for(None, || asked = true);
        assert!(asked, "nobody brought the window back");
        assert_eq!(outcome, Err(FocusError::HandleUnavailable));
    }

    #[test]
    fn stepping_aside_with_no_handle_says_the_handle_is_missing_on_every_system() {
        // The same answer everywhere, as for the focus: the branch is ours, not the system's.
        assert_eq!(
            step_aside(None).err(),
            Some(StackingError::HandleUnavailable)
        );
        // A window that was never put aside can be put back only where there is a window.
        if let Ok(aside) = step_aside(Some(0)) {
            assert_eq!(
                step_back(None, &aside),
                Err(StackingError::HandleUnavailable)
            );
        }
    }

    #[test]
    fn a_keyboard_menu_with_no_handle_says_the_handle_is_missing_on_every_system() {
        assert_eq!(no_keyboard_menu(None), Err(KeyMenuError::HandleUnavailable));
    }

    #[test]
    fn a_window_that_is_not_there_never_holds_the_keyboard() {
        // No handle is not asked about, and a window that left is closed on that answer.
        assert_eq!(holds_keyboard(None), None);
        // Zero is no window: where the system is asked, it holds nothing.
        assert_ne!(holds_keyboard(Some(0)), Some(true));
    }

    #[test]
    fn a_lent_focus_never_reports_taking_a_window_that_is_not_there() {
        // The read-back is the verdict: a null handle is never in front.
        let outcome = LentFocus::remember().take_for(Some(0));
        if KeptFocus::possible() {
            assert_eq!(outcome, Err(FocusError::NotTaken));
        } else {
            assert!(matches!(outcome, Err(FocusError::Unsupported { .. })));
        }
    }

    #[test]
    fn no_handle_at_all_is_reported_as_the_missing_handle_on_every_system() {
        // Checked before the platform question, because this branch is ours
        // rather than the system's: it must answer the same way everywhere, or
        // a tester on Linux would be told the wrong thing about the same event.
        assert_eq!(
            KeptFocus::remember().refuse_for(None),
            Err(FocusError::HandleUnavailable)
        );
    }

    #[test]
    fn a_window_system_that_is_xwayland_is_one_that_can_refuse_the_focus() {
        // XWayland is a place the palette can be kept from the keyboard (`D145` point 38),
        // so a build that says it stands there and also says it cannot refuse is wrong.
        if KeptFocus::on_xwayland() {
            assert!(KeptFocus::possible());
        }
    }

    #[test]
    fn remembering_twice_in_a_row_answers_the_same_thing() {
        // Nothing here is supposed to CHANGE the foreground, and a session that
        // discovers otherwise has found a real problem rather than a flaky test.
        assert_eq!(KeptFocus::remember(), KeptFocus::remember());
    }

    #[test]
    fn a_handle_that_is_no_window_fails_rather_than_reporting_success() {
        // Zero is never a window. The point is not that it fails, it is that it
        // does not QUIETLY SUCCEED: the style write goes to a null handle, and a
        // version of this that trusted the write instead of reading it back
        // would report that the palette now refuses the focus when it does not.
        let kept = KeptFocus::remember();
        let outcome = kept.refuse_for(Some(0));
        if KeptFocus::possible() {
            assert_eq!(
                outcome,
                Err(FocusError::StyleRefused),
                "a style that did not take must be reported as not taken"
            );
        } else {
            assert!(matches!(outcome, Err(FocusError::Unsupported { .. })));
        }
    }

    #[test]
    fn the_answer_to_possible_matches_what_the_calls_actually_do() {
        // One fact in one place, checked against the other place. A build where
        // these disagree would have a caller printing "this system cannot" while
        // the call works, or the other way round.
        let says = KeptFocus::possible();
        let does = !matches!(
            KeptFocus::remember().refuse_for(Some(0)),
            Err(FocusError::Unsupported { .. })
        );
        assert_eq!(says, does);
    }
}
