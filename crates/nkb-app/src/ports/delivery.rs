//! Getting a value into a field: how far it got, why it stopped, and what it was aimed at.

use nkb_core::report::Target;
use nkb_core::substitutions::Substitutions;
use std::fmt;
use std::sync::atomic::AtomicBool;

/// How much of a value actually reached the field.
///
/// Counted in UTF-16 code units rather than characters, and that is not an
/// implementation detail leaking upwards - it is the only count that cannot
/// lie. A character above the basic plane crosses as a surrogate PAIR, so a
/// delivery cut short can end between the halves. Reporting "seven characters
/// arrived" would then be a guess about something that is not a character.
/// The layer that talks to a person converts, and says so.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Delivered {
    pub utf16_units: usize,
    /// How far the route could follow the value after it left, and so what may
    /// be said about where it went (`D95`, `D145`). The clipboard route has no
    /// keys to follow and reports [`Following::Application`].
    pub following: Following,
}

/// How far a delivery could be followed after it left (`D95`, `OBS-158`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Following {
    /// The application holding the focus took every key, not only the system.
    Application,
    /// Only the system took the keys: the route could not follow the queue of
    /// the application, so characters may be missing if it was busy, and that
    /// has to be said.
    System,
    /// The application took every key, and it is Notepad from the Store, which
    /// drops or changes characters it has taken while its spell check is on
    /// (`OBS-272`). Whether the spell check is on is not read, so what it does
    /// and where to turn it off has to be said.
    NotepadSpellCheck,
    /// The value was handed whole to the desktop's input method, which gives
    /// it to whatever has the keyboard focus (Wayland, `D145`). No key was
    /// pressed, and not even whether anything with a field had the focus can
    /// be followed, so the route says "handed", never "in the field".
    HandedOver,
}

/// How far a value got on its way into the field, said while it goes
/// (`OBS-160`). A route that has nothing to say on the way - the clipboard, a
/// send shorter than the route's first report - says nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    /// UTF-16 units the application has taken so far.
    pub units_arrived: usize,
    /// UTF-16 units in the whole value.
    pub units_total: usize,
}

/// What a send waits for besides the application it types into, said while it
/// waits (`D145` point 76). Nothing is pressed meanwhile, and only the person
/// can end the wait, so a send that stands without saying why looks like one that
/// hangs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waiting {
    /// The system is about to ask the person whether this program may press keys,
    /// because it holds no answer of theirs from before (a Wayland desktop, the
    /// first time). Said BEFORE the question is put, so that a window that stands
    /// over everything can get out of the way of the window the system is about
    /// to show (`D145` point 77).
    Asking,
    /// The system is asking the person whether this program may press keys, and the
    /// send stands until they answer. Said once, when the question has stood for a
    /// moment: a desktop that remembers the answer asks nothing, and nothing is said.
    ForConsent,
    /// The question is answered, whichever way. Said once after every
    /// [`Waiting::Asking`] or [`Waiting::ForConsent`], so what was done for the
    /// question can be undone.
    Answered,
}

/// Why a send stopped before its end (`D95`). The same answers for a value and
/// for the clearing keys, because the route stops for the same reasons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopReason {
    /// The system did not take a key: another program blocking input, a
    /// keyboard hook swallowing it, or a window with higher privileges.
    Dropped,
    /// Another window came to the front, so the next key would have landed
    /// there. Also how a tester stops a long send: by clicking elsewhere.
    FocusMoved,
    /// The application holding the focus stopped taking keys - the system
    /// calls it not responding, or it took nothing for as long.
    NotTaking,
    /// The tester pressed `Escape`, which the route holds for as long as a send
    /// lasts and no longer (race `W3`, `D96`).
    Escape,
    /// The tester pressed a modifier while the send was going: one that stops it
    /// at once (`Alt`, which turns characters into menu commands), or one held
    /// longer than the route waits for it (`D149`). `key` is its name on the
    /// system the route runs on.
    KeyPressed { key: &'static str },
    /// The program asked the send to stop before its next key: the palette is
    /// closing (R03). Nobody is left to read the sentence, and the counter stays
    /// as for `Escape`.
    Halted,
    /// The field lost the keyboard focus while the value went in, so the rest
    /// was not sent (Wayland, `D159`).
    FieldLeft,
    /// Nothing that takes typed text had the keyboard focus, so nothing was sent
    /// (Wayland, `D159`).
    NoField,
    /// The keyboard was switched to another layout while the value went in, so
    /// the rest would have been other characters (X11, `D160`).
    LayoutChanged,
}

impl fmt::Display for StopReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Dropped => f.write_str("dropped"),
            Self::FocusMoved => f.write_str("focus-moved"),
            Self::NotTaking => f.write_str("not-taking"),
            Self::Escape => f.write_str("escape"),
            // A name of two words (`Caps Lock`, `D160`) keeps the token one word.
            Self::KeyPressed { key } => {
                write!(f, "{}-pressed", key.to_ascii_lowercase().replace(' ', "-"))
            }
            Self::Halted => f.write_str("halted"),
            Self::FieldLeft => f.write_str("field-left"),
            Self::NoField => f.write_str("no-field"),
            Self::LayoutChanged => f.write_str("layout-changed"),
        }
    }
}

/// Why a value did not reach the field, or did not reach all of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeliveryError {
    /// This route does not exist on this system. Named, never a shrug -
    /// untouchable rule 1.
    Unsupported { system: String },
    /// Nothing holds the keyboard focus, so there is nowhere to deliver to.
    NoTarget,
    /// A modifier is physically held and did not come up in time, so nothing
    /// was sent: under a held modifier the value's characters mean something
    /// else to many applications. The ordinary case right after a hotkey.
    ModifierHeld { which: String },
    /// Caps Lock is on, so nothing went out: on X11 the toolkit turns the letters
    /// it is handed into capitals (`OBS-202` point 8), and the field would hold
    /// another value than the one sent. A state somebody left on, not a key held,
    /// so it is refused and not waited for.
    CapsLockOn,
    /// Part of the value arrived - at least one unit, never zero (that is
    /// [`DeliveryError::NothingArrived`]). The field now holds a fragment, and
    /// saying so is the entire reason this variant is separate from the others:
    /// a tool that reported plain failure here would leave a half-written value
    /// in somebody else's form looking like that application's own doing.
    Partial {
        units_sent: usize,
        units_expected: usize,
        reason: StopReason,
    },
    /// The send stopped before a single unit arrived, so the field holds none
    /// of the value (`OBS-157`): calling this "partial" sent testers to clear a
    /// field that still held only its own content.
    NothingArrived { reason: StopReason },
    /// The send stopped while keys were still on their way to the application
    /// (`D158`): `units_sent` arrived for certain - possibly none - and more of
    /// the value may still arrive when the application reads them. Neither
    /// [`DeliveryError::Partial`], whose count is exact, nor
    /// [`DeliveryError::NothingArrived`]: a tester told "nothing" presses again
    /// and gets the value twice.
    InFlight {
        units_sent: usize,
        units_expected: usize,
        reason: StopReason,
    },
    /// The route is held by somebody else for longer than the implementation
    /// waits, and nothing went out. Passing - the same request may work in a
    /// moment. The clipboard route reports it for a clipboard another
    /// application holds, the direct one on X11 for a display another send of
    /// this program is typing on (`D157`).
    Busy,
    /// The route refused, and nothing went out. The words are the route's own:
    /// they are the one specific thing a ticket about the tool can quote.
    Refused { detail: String },
    /// The route cannot carry this character whole, so nothing went out.
    /// Refused by name rather than delivered cut short - the clipboard ends its
    /// text at `U+0000`, and a paste would stop there without a sign (`D71`).
    CannotCarry { character: char },
    /// The system does not let this program type for the person: on macOS the
    /// accessibility permission is not granted. Nothing went out, and the system
    /// would have dropped every key while accepting it (`OBS-70`). The permission
    /// can be taken back while the program runs, so it is asked before each send.
    NeedsPermission,
    /// The window in front runs with higher privileges than the tool, so the
    /// system would drop every keystroke while reporting success (`OBS-128`).
    /// Nothing went out: the route asks BEFORE sending, because after the fact
    /// a blocked send cannot be told from a delivered one (`D72`).
    HigherPrivileges,
    /// The keyboard focus is surely not in a text field - a button, a link, a
    /// list item, a page that is not editable - so nothing went out: keys
    /// there act on the control (`D73`, `OBS-135`). Only a type that takes no
    /// text by definition answers this - a focus the route cannot read sends.
    NoTextField,
}

impl fmt::Display for DeliveryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported { system } => write!(f, "unsupported-on-{system}"),
            Self::NoTarget => f.write_str("no-target"),
            Self::ModifierHeld { which } => write!(f, "modifier-held-{which}"),
            Self::CapsLockOn => f.write_str("caps-lock-on"),
            Self::Partial {
                units_sent,
                units_expected,
                reason,
            } => {
                write!(f, "partial-{units_sent}-of-{units_expected}-{reason}")
            }
            Self::NothingArrived { reason } => write!(f, "nothing-arrived-{reason}"),
            Self::InFlight {
                units_sent,
                units_expected,
                reason,
            } => write!(f, "in-flight-{units_sent}-of-{units_expected}-{reason}"),
            Self::Busy => f.write_str("busy"),
            Self::Refused { detail } => write!(f, "refused: {detail}"),
            Self::CannotCarry { character } => {
                write!(f, "cannot-carry-U+{:04X}", u32::from(*character))
            }
            Self::HigherPrivileges => f.write_str("higher-privileges"),
            Self::NoTextField => f.write_str("no-text-field"),
            Self::NeedsPermission => f.write_str("needs-permission"),
        }
    }
}

/// An opaque handle to whatever will receive the value.
///
/// A number, never a name. [`TargetInspector`] reads the program's name from it
/// at the press (`D104`), and a window title would need the `WindowTitle` type
/// that hides it by default - architektura.md section 5. This carries neither:
/// two of these can be compared, and nothing else.
///
/// # Why the port needs it at all
///
/// Measured 2026-09-08, and it is the reason this method exists: `nkb send` run
/// from a terminal reported `sent` while the characters went into the terminal
/// itself. The system had accepted the events, so nothing was false - and the
/// message was still read as "the value is in the field you meant". Untouchable
/// rule 1 says a run that did less than it promised must say so, and without a
/// handle to compare there is nothing to say it with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TargetRef(pub u64);

impl TargetRef {
    /// "Whatever has the keyboard focus", on a session that cannot name the window in
    /// front: a Wayland compositor does not tell a client which window has it (`D145`).
    /// Two of these are equal whatever happened between, so a caller that compares
    /// targets to see whether the focus moved learns nothing from them.
    pub const UNNAMED: Self = Self(u64::MAX);

    /// Whether this is [`TargetRef::UNNAMED`].
    #[must_use]
    pub const fn is_unnamed(self) -> bool {
        self.0 == Self::UNNAMED.0
    }
}

/// Whether a delivery route can be used here at all.
///
/// Asked BEFORE the work of building a value, so that a system without a route
/// says so instead of failing after the fact. The palette asks it before the
/// first press and, when direct input has no route, starts in clipboard mode
/// rather than pretending (`ux-spec.md` 8, `D71`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Availability {
    Ready,
    Unavailable {
        reason: String,
    },
    /// A route exists, and the system will not let this program use it until the
    /// person allows it: the accessibility permission on macOS. Not the same as
    /// [`Availability::Unavailable`] - the tester can change this one, and the
    /// sentence says how. Asked again before every send, because it can be
    /// granted or taken back while the program runs.
    NeedsPermission,
}

/// Puts a value into whatever field currently has the keyboard focus.
///
/// # Why one port with two implementations rather than two paths
///
/// architektura.md section 3 is explicit: `DirectInjection` and
/// `ClipboardDelivery` are two implementations of THIS trait, not two branches
/// in a caller. The moment a caller writes `if clipboard_mode { ... } else`,
/// every later feature has to be written twice and the second copy drifts. The
/// one place that chooses between them is `AdvanceSequence::send`, by the
/// sequence's delivery axis, and everything past that choice is shared.
///
/// # What this port deliberately cannot do
///
/// It cannot read. There is no method here that returns what a field contains,
/// or what window is in front, or what any of it is called - architektura.md
/// section 5 makes "does not read the contents of windows" hold because the
/// capability is *undeclared*, and this trait is one of the places where that
/// could quietly stop being true.
pub trait ValueDelivery {
    /// Whether this route works on this machine, asked before any work.
    fn availability(&self) -> Availability;

    /// What would receive a value right now, if anything would.
    ///
    /// Asked twice around a wait, so a caller can notice that nothing moved -
    /// which usually means the value is about to go back into the window it was
    /// launched from. Asked ONCE per send otherwise: the answer is the `target`
    /// every later step of that send is aimed at.
    fn target(&self) -> Option<TargetRef>;

    /// Sends `text` to the focused field of `target`, telling `progress` how far
    /// it got on the way. `progress` runs on the sending thread between two keys
    /// and must return quickly - the next key waits for it.
    ///
    /// `target` is what [`ValueDelivery::target`] answered when the send began.
    /// A route that types stops before its first key when another window is in
    /// front by then, rather than typing into it: the field was looked at in
    /// `target`, and in no other window. A route with one target of its own (the
    /// clipboard) takes the value whatever `target` says.
    ///
    /// `halt`, set from another thread, asks a route that types to stop before its
    /// next key, as `Escape` does, with [`StopReason::Halted`] (R03: the palette
    /// closing while a long value is still going). A route that is done at once
    /// does not look at it.
    ///
    /// # Errors
    ///
    /// Returns [`DeliveryError`] when there is no route, no target, or when only
    /// part of the value arrived.
    fn deliver(
        &self,
        text: &str,
        target: TargetRef,
        halt: &AtomicBool,
        progress: &mut dyn FnMut(Progress),
    ) -> Result<Delivered, DeliveryError>;

    /// Which of the system's automatic text services are on AND could act on
    /// `text` - the ones that may have changed what the field holds from what
    /// was typed (`nkb_core::substitutions`). Asked after a value went in.
    ///
    /// Nothing by default: a route that types nothing the system rewrites, or a
    /// system with no such services, has nothing to say.
    fn may_alter(&self, _text: &str) -> Substitutions {
        Substitutions::NONE
    }
}

/// What the target of a typed value is, read at the press (UX8, `D104`): the
/// file name of its program and the kind of control with the keyboard focus.
///
/// # Half of the port the architecture drew, on purpose
///
/// `architektura.md` 3 drew this port to return an application name AND a
/// window title. The title is still not read: it is what the tester was
/// looking at, and it would need the `WindowTitle` type that hides it by
/// default before anything could hold it. The owner chose the program and the
/// kind of control (`UX-GUI-013`), so that is all this returns.
///
/// 🔴 Asked once per press, on the target of that press - never in between,
/// never to learn which windows the tester moves between.
pub trait TargetInspector {
    /// The program and the kind of control behind `target`.
    fn inspect(&self, target: TargetRef) -> Target;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stop reason is one word of the marker it stands in, and two reasons never
    /// read alike - a key named in two words included (`D160`).
    #[test]
    fn stop_reasons_render_as_one_marker_word_each() {
        assert_eq!(
            StopReason::KeyPressed { key: "Caps Lock" }.to_string(),
            "caps-lock-pressed"
        );
        assert_eq!(
            StopReason::KeyPressed { key: "Alt" }.to_string(),
            "alt-pressed"
        );
        assert_eq!(StopReason::LayoutChanged.to_string(), "layout-changed");
        assert!(
            DeliveryError::NothingArrived {
                reason: StopReason::LayoutChanged
            }
            .to_string()
            .ends_with("-layout-changed")
        );
    }
}
