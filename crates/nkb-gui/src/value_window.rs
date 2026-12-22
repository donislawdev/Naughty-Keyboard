//! The value window as the windows it opens see it - the length limit's and
//! the pack folders' - and when it gives way to them.
//!
//! # It gives way once the other window holds the keyboard, not before
//!
//! The tester has just pressed Enter and may be typing already - a number for
//! the limit, or the Enter itself still held down. Wherever the keyboard is
//! meanwhile, the keys go - and a hidden window that held the foreground has
//! the system give it to the next window in line, which is the application
//! under test. So the value window stays, holding the keyboard, through both
//! waits of the opening:
//!
//! 1. The other window is made at its first opening (R23, `D167`), and that
//!    opening waits for the window's graphics context - a tenth of a second and
//!    more. Had the value window closed at the Enter, the digits typed in that
//!    wait went into the field under test (`OBS-148`).
//! 2. Showing the window and taking the keyboard come after it. Had the value
//!    window hidden first, the application under test held the foreground until
//!    the other window took it: measured with `tools/okno-paczek.ps1`, scene
//!    `pospiech`, 2026-11-12. On a debug build from 120-160 ms after the Enter
//!    to 300 ms, and five digits of about fifty in the field. On a release
//!    build from 27 ms to 78 ms, and one digit (`OBS-248`).
//!
//! So the value window hands over the keyboard it lent just before the other
//! one shows ([`ValueWindow::hands_over`]) - showing it makes the value window
//! inactive, and an inactive one closes - and hides only once the other has
//! taken the keyboard, or could not ([`ValueWindow::gives_way`]). Hidden then,
//! it is not the active window, and the foreground stays where it is.

use std::cell::Cell;
use std::rc::Rc;

use nkb_adapters::LentFocus;

/// The keyboard the value window lent, on its way to the window it opens.
pub type HandedOver = Rc<Cell<Option<LentFocus>>>;

/// The value window, for a window it opens.
pub struct ValueWindow {
    handed_over: HandedOver,
    hand_over: Box<dyn Fn()>,
    give_way: Box<dyn Fn()>,
    /// Set by an opening the value window stays up for, until it gives way:
    /// once, whatever ends the opening.
    up: Cell<bool>,
}

impl ValueWindow {
    /// `hand_over` has the value window leave the keyboard it lent in
    /// `handed_over`, and `give_way` has it close.
    #[must_use]
    pub fn new(handed_over: HandedOver, hand_over: Box<dyn Fn()>, give_way: Box<dyn Fn()>) -> Self {
        Self {
            handed_over,
            hand_over,
            give_way,
            up: Cell::new(false),
        }
    }

    /// The keyboard the value window lent, asked for just before the other
    /// window shows. `None` when the value window holds none - the tester left
    /// it while the other one was made.
    pub fn hands_over(&self) -> Option<LentFocus> {
        (self.hand_over)();
        self.up.set(true);
        self.handed_over.take()
    }

    /// Has the value window close, if an opening left it up: once, and whatever
    /// ended the opening - the keyboard taken, the window that could not show,
    /// or closed before it got a handle - so it never stays behind.
    pub fn gives_way(&self) {
        if self.up.replace(false) {
            (self.give_way)();
        }
    }
}
