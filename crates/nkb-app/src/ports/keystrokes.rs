//! Pressing the few keys that are not part of a value: the ones that clear a field.

use super::{StopReason, TargetRef, Waiting};
use nkb_core::keys::KeyChord;
use std::fmt;
use std::sync::atomic::AtomicBool;

/// Why a keystroke sequence was not sent, or not all of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeystrokeError {
    /// This route does not exist on this system. Named, never a shrug.
    Unsupported { system: String },
    /// Nothing holds the keyboard focus, so there is nowhere to press keys.
    NoTarget,
    /// A modifier is physically held on the keyboard and did not come up in
    /// time. The chords were NOT sent: `Home` under a held `Ctrl` is the start
    /// of the document, and `Shift+End` under it is the end of the document,
    /// so the sequence would have selected and deleted far beyond the field.
    /// This is the one race the recipe itself cannot see, and refusing is the
    /// only answer that keeps untouchable rule 17.
    ModifierHeld { which: String },
    /// Fewer presses acted than were handed over - at least one, never zero
    /// (that is [`KeystrokeError::NothingArrived`]). The field is in an unknown
    /// state between "untouched" and "cleared", and saying so is what lets the
    /// caller refuse to send a value on top of it.
    Partial {
        chords_sent: usize,
        chords_expected: usize,
        reason: StopReason,
    },
    /// The keys stopped before a single press acted, so the field is exactly as
    /// it was (`OBS-157`).
    NothingArrived { reason: StopReason },
    /// The window in front runs with higher privileges than the tool, so no
    /// key was pressed: the system would have dropped them all and reported
    /// success (`OBS-128`, `D72`). The field is untouched.
    HigherPrivileges,
    /// The system does not let this program press keys for the person (the
    /// accessibility permission on macOS), so none was pressed and the field is
    /// untouched. Not the window: the whole route, until the person allows it.
    NeedsPermission,
    /// The keyboard focus is surely not in a text field, so no key was
    /// pressed: on a list of files `Home`, `Shift+End`, `Delete` select every
    /// file and delete them (`D73`, `OBS-135`). Nothing was touched.
    NoTextField,
    /// The focus could not be confirmed as a text field, so no key was
    /// pressed. The recipe keeps "never beyond the field" only inside a field,
    /// and an application that does not say what holds its focus may be a grid:
    /// measured in a spreadsheet, the recipe emptied a whole row (`D76`). Not a
    /// refusal of the value - the caller sends it without clearing and says so.
    FieldUnconfirmed,
    /// The focus is a terminal, so no key was pressed. A terminal answers the
    /// same with a prompt and with a full-screen program running in it, and
    /// what `Home`, `Shift+End`, `Delete` do there is that program's choice -
    /// a file manager may select to the last file and delete (`OBS-141`). Not
    /// a refusal of the value - the caller sends it without clearing and says
    /// why.
    InTerminal,
    /// The focus is a window that shows the system nothing inside it - Firefox
    /// while it keeps accessibility services out (`D125`) - so no key was
    /// pressed, for [`KeystrokeError::FieldUnconfirmed`]'s reason. Named apart
    /// because its cause is known: the caller sends the value without clearing
    /// and names the setting.
    ClosedToAccessibility,
    /// The system did not identify the focus in time - the application did not
    /// answer within the limit of the question (`OBS-258`) - so no key was
    /// pressed, for [`KeystrokeError::FieldUnconfirmed`]'s reason. Named apart
    /// because the tester is told the cause: an application busy or opening a
    /// page answers late, and the next press may find it ready.
    FocusUnanswered,
    /// This build types on this system but cannot press the clearing keys in another
    /// application (Linux, where the keys are another route than the text, `D145`). No
    /// key was pressed, so the caller sends the value without clearing and says why.
    NoClearingKeys,
}

impl fmt::Display for KeystrokeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported { system } => write!(f, "unsupported-on-{system}"),
            Self::NoTarget => f.write_str("no-target"),
            Self::ModifierHeld { which } => write!(f, "modifier-held-{which}"),
            Self::Partial {
                chords_sent,
                chords_expected,
                reason,
            } => write!(f, "partial-{chords_sent}-of-{chords_expected}-{reason}"),
            Self::NothingArrived { reason } => write!(f, "nothing-arrived-{reason}"),
            Self::HigherPrivileges => f.write_str("higher-privileges"),
            Self::NeedsPermission => f.write_str("needs-permission"),
            Self::NoTextField => f.write_str("no-text-field"),
            Self::FieldUnconfirmed => f.write_str("field-unconfirmed"),
            Self::InTerminal => f.write_str("in-terminal"),
            Self::ClosedToAccessibility => f.write_str("closed-to-accessibility"),
            Self::FocusUnanswered => f.write_str("focus-unanswered"),
            Self::NoClearingKeys => f.write_str("no-clearing-keys"),
        }
    }
}

/// Presses keys that are NOT content.
///
/// # One door: clearing the field
///
/// `ux-spec.md` 4: clearing the field is the only place where the tool sends
/// keystrokes other than the value, and architektura.md 5 turns that into a
/// list of call sites with ONE entry.
/// `crates/nkb-app/tests/keystrokes_have_named_doors.rs` names it and goes red
/// when a second appears.
///
/// 🔴 Until 2026-09-23 this said "exactly two, and the second is the paste of
/// the clipboard route". That was wrong (`D71`): clipboard mode presses
/// NOTHING, the tester pastes, because every reason that leads to clipboard
/// mode also blocks the channel a synthetic paste would travel. A second door
/// arrives only with an automatic paste as a separate route the tester chooses.
///
/// # What the vocabulary cannot say
///
/// The argument is a slice of [`KeyChord`], whose only keys are `Home`, `End`
/// and `Delete` and whose only modifier is `Shift`. "Select all" is not a
/// thing this port can be asked for - see `nkb_core::keys`.
///
/// # Errors
///
/// A physically held modifier is a refusal, not a wait forever: the
/// implementation gives it a bounded moment to come up and then returns
/// [`KeystrokeError::ModifierHeld`] without pressing anything.
pub trait KeystrokeSender {
    /// Presses `chords` in order, each as a full press-and-release, in the focused
    /// field of `target`. `waiting` hears what the press stands on besides the
    /// keys, on the sending thread and before the first key: a route with nothing
    /// to wait for never calls it, and it must return quickly.
    ///
    /// `target` is the window the send began with, and the field the recipe may
    /// be pressed in is looked at in that window only. Another window in front by
    /// the first key - after the wait for a held modifier, which can last two
    /// seconds - presses nothing: the recipe keeps "never beyond the field" only
    /// in the field that was confirmed (untouchable rule 17, `D76`).
    ///
    /// `halt` stops the presses before the next one, as in
    /// [`ValueDelivery::deliver`](super::ValueDelivery::deliver).
    ///
    /// # Errors
    ///
    /// Returns [`KeystrokeError`] when there is no route, no target, a held
    /// modifier, or when only part of the sequence was accepted.
    fn send_keystrokes(
        &self,
        chords: &[KeyChord],
        target: TargetRef,
        halt: &AtomicBool,
        waiting: &mut dyn FnMut(Waiting),
    ) -> Result<(), KeystrokeError>;
}
