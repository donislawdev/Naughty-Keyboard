//! Ports: what this layer needs from the outside, stated as traits.
//!
//! Two things are absent on purpose and their absence is the point.
//!
//! There is **no network port**. Not "unused", not "disabled" - absent, so that
//! the promise of never sending anything anywhere is a property of the shape of
//! this program rather than a sentence in a document that nobody can check.
//!
//! There is **no port for reading a target field**. The tool is deliberately
//! blind until the version that introduces the input oracle, and leaving the
//! capability undeclared means it cannot be reached for by accident.

use nkb_core::boundary::{BoundaryValue, Limit};
use nkb_core::calendar::Day;
use nkb_core::hotkeys::{ChordError, HotkeyAction, HotkeyChord};
use nkb_core::identity::ValueKey;
use nkb_core::inspect::Item;
use nkb_core::keys::KeyChord;
use nkb_core::lint::LintProblem;
use nkb_core::pack::Pack;
use nkb_core::report::{ReportBlock, Target};
use nkb_core::screens::{Layout, Point};
use nkb_core::substitutions::Substitutions;
use std::fmt;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

/// Why a pack could not be provided. Carries no path and no free text, because
/// the layer that reports this decides how much to reveal to a person.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceError {
    /// Nothing to read at the requested location.
    NotFound,
    /// Present, but unreadable - permissions, a device error, a broken handle.
    Unreadable,
    /// Read, but not valid UTF-8, which the pack format requires.
    NotUtf8,
    /// Larger than [`PACK_FILE_LIMIT`], so refused before it was read in full
    /// (R06). Told apart from `Unreadable` because the repair differs: nothing is
    /// wrong with the permissions, the file is the problem.
    TooLarge,
}

/// The most bytes a pack file may hold, 4 MiB: the owner's choice of 2026-10-27
/// (R06), about 650 times the largest shipped pack and room for a literal value
/// of a million four-byte characters. A pack comes from a stranger (untouchable
/// rule 24), and without a limit a file of gigabytes is read whole into memory
/// before anything can look at it. The adapter reads at most one byte more than
/// this, so even a refusal costs no more than the limit.
pub const PACK_FILE_LIMIT: u64 = 4 * 1024 * 1024;

impl fmt::Display for SourceError {
    /// Deliberately terse and English-only: this is a developer-facing marker,
    /// not the text a user reads. User-visible wording is assembled one layer
    /// out, from translation keys.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let marker = match self {
            Self::NotFound => "not-found",
            Self::Unreadable => "unreadable",
            Self::NotUtf8 => "not-utf8",
            Self::TooLarge => "too-large",
        };
        f.write_str(marker)
    }
}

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
    /// [`ValueDelivery::deliver`].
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

/// Why the clipboard did not take the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClipboardError {
    /// Another application held the clipboard for longer than the adapter
    /// waits. Passing, so the tester is told to press again - not that the
    /// tool cannot do it.
    Busy,
    /// The clipboard refused, and the words are the library's: this is the one
    /// specific thing a tester can put in a ticket about the tool itself.
    Failed { detail: String },
}

impl fmt::Display for ClipboardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Busy => f.write_str("busy"),
            Self::Failed { detail } => write!(f, "failed: {detail}"),
        }
    }
}

/// Whether what goes on the clipboard may stay in the system's clipboard
/// history - `Win+V` on Windows, and the history managers of the other two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum History {
    /// Stays in the history. The report block does, on purpose: a tester who
    /// copied three blocks and pastes them into three tickets reaches for
    /// exactly that list (`D68`).
    Keep,
    /// Kept out of it. Values do (`D71`): walking a pack in clipboard mode
    /// would otherwise push the tester's own items out of a history that holds
    /// twenty-five, one value at a time.
    Skip,
}

/// Puts text on the system clipboard, replacing what was there.
///
/// # Exactly two doors
///
/// Untouchable rule 17: the tool writes the clipboard in three places -
/// copying the report block, clipboard mode delivering a value and the Copy
/// buttons (`D98`), the last two through one door - and nowhere else. That is
/// a promise nobody can see in use, so `architektura.md` 5 turns it into a
/// count, and `crates/nkb-app/tests/clipboard_has_named_doors.rs` names the
/// places and goes red when another appears.
///
/// # What this port deliberately cannot do
///
/// It cannot READ. Clipboard mode does not need to either - `ux-spec.md` 12
/// item 2 recommends against restoring the tester's previous clipboard, because
/// a restore writes into shared state at a moment the tool does not know. The
/// one place that reads, a box of the Tools window, reads through a port of
/// its own, [`ClipboardReader`], so a write can never become a read.
pub trait Clipboard {
    /// Replaces the clipboard's text with `text`, in or out of the history.
    ///
    /// # Errors
    ///
    /// [`ClipboardError`] when the clipboard is held by somebody else or
    /// refuses outright. Nothing is ever reported as copied that was not.
    fn put_text(&self, text: &str, history: History) -> Result<(), ClipboardError>;
}

/// Why a paste brought nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PasteError {
    /// The clipboard holds nothing that is text.
    NoText,
    /// The text is longer than the reader was asked to take.
    TooLong,
    /// Another application held the clipboard for longer than the adapter
    /// waits. Passing: pasting again a moment later works.
    Busy,
    /// The text is not valid UTF-8, and the system hands it over only as
    /// UTF-8 (X11, and XWayland under GNOME), so it cannot be read as it is.
    NotUtf8,
    /// The clipboard refused, in the library's words.
    Failed { detail: String },
}

/// Reads the text on the system clipboard: a box of the Tools window does, and
/// only when the tester pastes into it (`D207`, untouchable rule 17).
///
/// # A port of its own
///
/// The port that writes stays unable to read, and this one cannot write. Each
/// is counted where it is called (`clipboard_has_named_doors.rs`), so the
/// places that read are the callers of this port and nothing else.
///
/// # As the system holds it
///
/// The text comes as items, not as a `String`: Windows keeps it in UTF-16,
/// where a surrogate can stand without its partner, and that is exactly what
/// the inspector has to show rather than a replacement character.
///
/// # On a helper thread
///
/// `Send` and `Sync`, because a paste is read off the window's thread: on
/// every system the clipboard may have to ask the program that put the text
/// there for it, and a program that does not answer must not freeze the
/// window (untouchable rule 32).
pub trait ClipboardReader: Send + Sync {
    /// The text on the clipboard as items, when it is at most `most` items.
    ///
    /// # Errors
    ///
    /// [`PasteError`] when there is no text, it is longer than `most`, the
    /// clipboard is held by somebody else, or it refuses.
    fn read_text(&self, most: usize) -> Result<Vec<Item>, PasteError>;
}

/// Turns the facts of a report block into the text a tester pastes.
///
/// # Why text is a port here and nowhere else in `app`
///
/// Everywhere else `app` returns keys and facts, and the surface that shows them
/// turns them into words (untouchable rule 9). The report block is the one case
/// where the WORDS are the payload of an effect `app` performs: they go into the
/// clipboard, not onto a screen, and the use case must know whether that worked.
/// So the words come in through a port, and the adapter behind it holds them -
/// the same shape `nkb session export` will need for its Markdown, which is the
/// second case `architektura.md` 8 asks for before a seam is cut.
pub trait ReportText {
    /// The block, ready to paste.
    fn report_text(&self, block: &ReportBlock) -> String;
}

/// The words of the values made for a limit (`D178`): the name of the set, and
/// of each value what it is called, what it breaks and what to expect.
///
/// # Why text is a port here as well
///
/// The palette holds the values made for a limit the way it holds a pack, and
/// a pack carries its own prose - the name the palette draws, the two
/// sentences a report block quotes. For a pack that prose comes out of a file.
/// For a made set somebody has to write it, and words are never written in
/// `app` (untouchable rule 9), so they come in here. English always, as a
/// pack's prose is: the adapter says why.
pub trait BoundaryText {
    /// What the set is called, where a pack would have its name.
    fn set_name(&self, limit: Limit) -> String;
    fn value_name(&self, value: &BoundaryValue) -> String;
    /// What mishandling this value shows.
    fn breaks(&self, value: &BoundaryValue) -> String;
    /// What a field that keeps to `limit` does with this value.
    fn expected(&self, limit: Limit, value: &BoundaryValue) -> String;
}

/// Supplies the raw text of a pack file.
///
/// Returns text rather than a parsed pack on purpose: parsing belongs to the
/// adapter that knows the file format, and a validator has to see the file as
/// it actually is - including the parts a lenient parser would forgive.
pub trait PackSource {
    /// Reads one pack by an identifier the implementation understands.
    ///
    /// # Errors
    ///
    /// Returns [`SourceError`] when the pack is missing, unreadable, or not
    /// valid UTF-8.
    fn read(&self, id: &str) -> Result<String, SourceError>;
}

/// A place that knows WHICH packs exist, not merely how to read one.
///
/// # Why this is a second trait rather than a method on [`PackSource`]
///
/// The two are different needs and only one of them is universal. `nkb lint` and
/// `nkb fmt` are handed a path and read exactly one file: they never ask what
/// else is around, and a source that could only be used by something able to
/// enumerate would be the wrong shape for them. `nkb packs` is the opposite: it
/// has no path at all and the enumeration IS the answer.
///
/// The supertrait says the part that is genuinely true - anything able to list
/// packs can also read one - without forcing the reverse.
pub trait PackCatalogue: PackSource {
    /// Every pack this catalogue holds, each once, with where it comes from,
    /// in a stable order.
    ///
    /// Stable rather than sorted-here, so that a source with a meaningful order
    /// of its own may keep it. What must not happen is the order changing
    /// between two runs over unchanged data: `nkb packs` output goes into other
    /// people's scripts, and a listing that shuffles turns a diff into noise.
    ///
    /// A pack that overrides another of the same identifier is listed once,
    /// as the one in use, and its [`PackOrigin`] names what it overrides
    /// (`pack-format.md` 12): a silent override would have the tester type
    /// other values than the ones they think they chose.
    ///
    /// # Errors
    ///
    /// Returns [`SourceError`] when the catalogue itself cannot be examined.
    /// A catalogue that is present and holds nothing returns an empty list,
    /// which is a different answer and is never folded into the error.
    fn list(&self) -> Result<Vec<Listed>, SourceError>;

    /// The pack of this identifier that is in use, with where it comes from,
    /// or `None` when no source holds one.
    ///
    /// The origin comes back even when the text does not, because the person
    /// told "could not be read" needs to know WHICH file: a pack in a folder
    /// that overrides a built-in one and cannot be read is not replaced by the
    /// built-in one behind it (`D173`).
    fn find(&self, id: &str) -> Option<Found>;

    /// Which of the sources described by `pack-format.md` 12 this stands for,
    /// and which ones were not consulted at all.
    ///
    /// 🔴 Here because untouchable rule 1 forbids the silence, not because a
    /// caller asked. The format defines THREE sources - built in, team, and the
    /// user's own - loaded in that order, with a later one overriding an earlier
    /// one by `pack.id`. A run that consults one of the three and prints a
    /// list looking exactly like a complete one is a run that did less than it
    /// appeared to, which is the one thing a run may never do.
    fn coverage(&self) -> CatalogueCoverage;
}

/// One pack a catalogue holds, by identifier, with where it comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    pub id: String,
    pub origin: PackOrigin,
}

/// A pack's text as the source in use gave it, with that source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub origin: PackOrigin,
    pub text: Result<String, SourceError>,
}

/// Where a pack in use comes from, and which sources below it hold a pack of
/// the same identifier that it is used instead of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackOrigin {
    pub source: CatalogueSource,
    /// The sources overridden, nearest first: an own pack over a team pack
    /// over a built-in one names the team folder, then the built-in packs.
    /// Empty when nothing is overridden.
    pub overrides: Vec<CatalogueSource>,
}

impl PackOrigin {
    /// A pack carried by the tool, overriding nothing - the only origin a
    /// built-in pack can have, since the built-in source is the first one.
    #[must_use]
    pub fn built_in() -> Self {
        Self {
            source: CatalogueSource::BuiltIn,
            overrides: Vec::new(),
        }
    }
}

/// The three places packs come from, and whether this run looked at them.
///
/// A pack the tool did not see is indistinguishable, in a listing, from a pack
/// that does not exist. This type is what lets the difference be printed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogueCoverage {
    /// Sources that were read, named by the format's own words.
    pub consulted: Vec<CatalogueSource>,
    /// Sources that were not, each with the reason - which is never "no reason".
    pub skipped: Vec<(CatalogueSource, SourceSkipped)>,
    /// Files in a folder that end in `.toml` and were passed over because
    /// their name is not a pack identifier (`pack-format.md` 7), as the folder
    /// gave the name. A pack file a person named `My Pack.toml` would otherwise
    /// vanish from every list with no word about why.
    pub misnamed: Vec<(CatalogueSource, String)>,
}

/// One of the three sources `pack-format.md` 12 defines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogueSource {
    /// Delivered with the tool.
    BuiltIn,
    /// A folder named in settings, shared by a team.
    Team,
    /// The user's own folder.
    Own,
}

impl CatalogueSource {
    /// The stable word for machine readable output.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BuiltIn => "built-in",
            Self::Team => "team",
            Self::Own => "own",
        }
    }
}

/// Why a source was not read. Never a bare "no".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceSkipped {
    /// No folder is named for it: no `team-folder` in the settings file and no
    /// `--team-folder` on the command line.
    NotSet,
    /// The folder's setting is there and could not be used: the settings file
    /// is not one this version can read, or the key is not a full path to a
    /// folder. What exactly is said where the settings file is read.
    SettingUnusable,
    /// The tool has nowhere to look: the own folder lives beside the settings
    /// file, and the variable that places it is not set.
    NoPlace,
    /// Named, and nothing is there.
    Missing,
    /// Named, and it is a file rather than a folder.
    NotAFolder,
    /// There, and listing it failed - permissions, a device error.
    Unreadable,
    /// There, and it did not answer in time - a network share that stopped
    /// responding. Built-in and own packs are offered all the same.
    Unreachable,
    /// More pack files than a pack folder is allowed to hold, which says the
    /// folder is likely the wrong one - a repository's root, a drive.
    TooManyFiles,
    /// The team folder is the own folder, so it was read once, as the own one.
    SameAsOwn,
}

impl SourceSkipped {
    /// The stable marker for machine readable output.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotSet => "not-set",
            Self::SettingUnusable => "setting-unusable",
            Self::NoPlace => "no-place",
            Self::Missing => "missing",
            Self::NotAFolder => "not-a-folder",
            Self::Unreadable => "unreadable",
            Self::Unreachable => "unreachable",
            Self::TooManyFiles => "too-many-files",
            Self::SameAsOwn => "same-as-own",
        }
    }
}

/// Answers the questions that only a parsed pack file can answer.
///
/// # Why this is a port and not a function call
///
/// The layer above owns the order of the checks and the shape of the verdict.
/// The file format belongs one layer out: which parser, which syntax, and where
/// a line number comes from. Stating that boundary as a trait is what lets this
/// use case be exercised with no parser at all, and what keeps the dependency
/// arrow pointing one way rather than resting on somebody remembering it.
///
/// # Two directions, and they are not the same reading
///
/// Most of what follows exists to find fault: it reads a file AS WRITTEN,
/// including the parts a lenient reader would forgive, and returns problems
/// rather than a tidy model. [`PackFormat::parse`] is the other direction - it
/// reads a file AS MEANT and returns the pack.
///
/// ⚠️ Until 2026-09-08 this paragraph said the port does not return a pack, and
/// that was true of every method there was. Keeping the two directions in one
/// trait is deliberate: they are the same knowledge about the same file format,
/// and splitting them would mean two names for one boundary. What must not blur
/// is the order of use - a caller runs `check` first and refuses the pack on any
/// error, because `pack-format.md` 11 loads all of a pack or none of it.
pub trait PackFormat {
    /// Returns every problem the parsed file reveals.
    ///
    /// Reports all of them rather than the first, with the single exception of a
    /// file that does not parse - there is nothing to look inside, so that one
    /// problem comes back alone.
    ///
    /// `expected_id` is the identifier the pack was read under, which for every
    /// implementation of [`PackSource`] that exists is the file name without its
    /// extension. The format requires a pack to declare that same identifier, so
    /// the check needs both halves - and only this layer knows the first one,
    /// while only the implementation below knows where in the file the second one
    /// is written. Splitting the rule between them would leave the line number
    /// behind, which is the difference between a report and a shrug.
    fn check(&self, text: &str, expected_id: &str) -> Vec<LintProblem>;

    /// Which pack this file translates, when it is a translation at all.
    ///
    /// Three answers rather than two, and the third is the reason this is not an
    /// `Option`. "Not a translation" and "a translation naming something that is
    /// not a pack identifier" send the layer above to do different things: the
    /// first means the translation rules do not apply, the second means they
    /// apply and cannot be run. An `Option` would render both as nothing and lose
    /// the second, which is exactly the silence the per file record exists for.
    fn translated_pack(&self, text: &str) -> TranslationTarget;

    /// The problems that only appear when the translation and the pack it
    /// translates are seen together.
    ///
    /// Takes both as text because the layer above holds no parser and the layer
    /// below holds no file system: one of them has to carry the bytes across, and
    /// text is what the source port already deals in.
    fn check_translation(&self, text: &str, translated: &str) -> TranslationCheck;

    /// The pack this file describes, or nothing when it describes none.
    ///
    /// # The other direction of the same format
    ///
    /// Every other method here exists to find fault. This one exists to obey,
    /// and the two must not be confused: `check` is deliberately suspicious and
    /// reads the file as written, while this reads the file as meant. Nothing
    /// here reports a problem and nothing here forgives one - a caller runs
    /// `check` first and refuses on any error, because `pack-format.md` 11 says
    /// a pack with one bad value out of thirty-four loads NOTHING.
    ///
    /// `None` means the text is not a pack file at all, which `E004` has already
    /// said. It is not the answer for a pack that is merely wrong somewhere:
    /// deciding that is the caller's job and it needs the codes, not a shrug.
    fn parse(&self, text: &str) -> Option<Pack>;

    /// The file a brand new pack starts from.
    ///
    /// # Why a template belongs behind the port that reads files
    ///
    /// The trait began as "questions only a parsed file can answer", and this is
    /// not a question. It is here anyway because it is the same knowledge from
    /// the other side: what a pack file looks like. Splitting it into a port of
    /// its own would put one method behind a second name for the same boundary,
    /// and the register of ports is a thing sessions read rather than a place to
    /// file every method separately.
    ///
    /// 🔴 What comes back has to pass [`PackFormat::check`]. There is no written
    /// specification of the format - a contributor meets it through this file and
    /// through the linter's verdict - so the two disagreeing is the two halves of
    /// the published contract disagreeing in front of a stranger.
    fn skeleton(&self, id: &str, today: Date) -> String;

    /// The same file, written the one way the format writes it.
    ///
    /// `None` when the text is not a pack file at all: there is nothing inside to
    /// put in order, and E004 already says so. Told apart from `Some(unchanged)`,
    /// which means the file was read and is already in shape.
    fn canonical(&self, text: &str) -> Option<String>;

    /// Whether two versions of a file would insert the same things.
    ///
    /// 🔴 The guard on the only write path in this tool that touches a file
    /// somebody else wrote. It is asked **after** formatting and **before**
    /// saving, so that a fault in the formatter becomes a refusal instead of a
    /// silently emptied pack. The pack it would damage first is the one made of
    /// characters nobody can see, where a lost escape leaves a value that still
    /// parses and no longer tests anything.
    fn same_insertions(&self, before: &str, after: &str) -> bool;
}

/// A calendar date as year, month and day, the way a pack file writes one.
///
/// A tuple rather than a type of its own, because the skeleton only writes it
/// into a file. The arithmetic a value of type `next-date` needs is done on a
/// [`Day`], in the core.
pub type Date = (i32, u32, u32);

/// Today's date in UTC, from wherever the running program gets it.
///
/// A port rather than a call to the system clock, so that a use case producing
/// dated output can be exercised against a fixed one. The core never asks for
/// the time at all: it receives the answer.
///
/// UTC rather than the machine's own zone, on purpose: a date in UTC needs no
/// time zone from the system, and `next-date` is built to land ahead of today
/// in every zone from it (`nkb_core::next_date::DAYS_AHEAD`). `Debug` so that
/// a use case holding one can say what it holds.
pub trait Clock: fmt::Debug {
    fn today(&self) -> Day;
}

/// Why a new pack file could not be written.
///
/// 🔴 `AlreadyExists` is the reason this port exists as its own thing rather
/// than a call to write a file. Nothing in this tool overwrites what it did not
/// create: a contributor with an hour of work in `locale-cz.toml` and a
/// half-remembered command has to get a refusal, not a fresh skeleton.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SinkError {
    /// Something is already at that name. Never overwritten, never appended to.
    AlreadyExists,
    /// The place cannot be written to: permissions, a missing folder, a device.
    Unwritable,
}

/// Writes pack files.
///
/// Separate from [`PackSource`] because the two carry opposite risks: reading a
/// pack that is not there costs a message, and writing over one that is costs
/// somebody's work.
///
/// # Two methods, because there are two kinds of write and only one is safe
///
/// [`PackSink::create`] refuses when the name is taken, and [`PackSink::replace`]
/// rewrites a file that is already there. They are separate names rather than a
/// flag on one, so that overwriting somebody's pack is something a caller has to
/// ask for by name and cannot reach by leaving a parameter at its default.
pub trait PackSink {
    /// Creates a pack file under this identifier, and refuses if one is there.
    ///
    /// # Errors
    ///
    /// Returns [`SinkError::AlreadyExists`] when the name is taken and
    /// [`SinkError::Unwritable`] when the write itself fails.
    ///
    /// 🔴 The check and the write are one operation for the implementation to
    /// make indivisible. Asking whether a file exists and then writing it is two
    /// operations with a gap in between, and something can arrive in that gap -
    /// the shape of race the architecture notes call TOCTOU.
    fn create(&self, id: &str, text: &str) -> Result<(), SinkError>;

    /// Rewrites a pack file that is already there.
    ///
    /// # Errors
    ///
    /// Returns [`SinkError::Unwritable`] when the write fails, and
    /// [`SinkError::AlreadyExists`] never - the file existing is the point here
    /// rather than the obstacle.
    ///
    /// 🔴 The write has to be atomic: content under a temporary name, then a
    /// rename into place. A formatter interrupted halfway through a plain write
    /// leaves a truncated pack that still looks like a pack, and the file it was
    /// rewriting is the only copy the contributor had.
    fn replace(&self, id: &str, text: &str) -> Result<(), SinkError>;
}

/// Whether the field is cleared before the value goes in.
///
/// Here rather than beside `send_value::deliver_value`, which takes it, because
/// it is also a setting the palette keeps (`Settings::clearing`, `D101`) - and a
/// port that named a use case's type would point the wrong way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clearing {
    /// Send the value on top of whatever the field holds, at the cursor. No
    /// key other than the value's own characters is pressed.
    Keep,
    /// `Home`, `Shift+End`, `Delete`, then the value. Clears the current line
    /// of the field and never reaches beyond it - so it clears only a focus
    /// confirmed as a text field, and sends the value uncleared elsewhere
    /// (`ClearingOutcome::Skipped`, `D76`).
    Line,
}

/// What the tool remembers between two runs of the palette.
///
/// Every field is an `Option`, and `None` means "the file does not say" - never
/// "false" and never "empty". The caller picks the default, because only the
/// caller knows it: the palette opens `whitespace` and starts expanded, and the
/// next caller may want something else. A default written in here would be a
/// second place that decides it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Settings {
    /// The pack the palette last opened on request (`D84`). Only a name with
    /// the shape of a pack identifier ever arrives here.
    pub pack: Option<String>,
    /// Whether the tester last left the palette collapsed (`D83`).
    pub compact: Option<bool>,
    /// Whether the palette clears the line before each typed value or sends it
    /// at the cursor, as the tester last chose (`UX-GUI-005`, `D101`).
    pub clearing: Option<Clearing>,
    /// Whether the palette shows its list of shortcuts or folds it to its
    /// heading, as the tester last left it (`D123`).
    pub shortcut_list: Option<bool>,
    /// The shortcuts the tester wrote (`K4`), in the order the file holds them.
    /// Only chords that READ arrive here - whether each can be used is
    /// [`nkb_core::hotkeys::Bindings::with`]'s question, because the answer
    /// depends on the other nine. Empty means "the file names none", and every
    /// action keeps its default.
    pub shortcuts: Vec<(HotkeyAction, HotkeyChord)>,
    /// Where the tester left the palette, one place per layout of screens
    /// (UX7, `UX-GUI-012`), the most recently changed last. Only a layout that
    /// reads (`Layout::parse`) and a place of two whole numbers arrive here.
    pub positions: Vec<(Layout, Point)>,
    /// Whether the tester closed the welcome window (`ux-spec.md` 5.1).
    pub welcome_done: Option<bool>,
    /// The values the tester last sent or chose in the value window, the most
    /// recent first, at most [`RECENT_KEPT`] and each once (`UX-GUI-016`).
    /// Only a list whose every entry reads as a value (`ValueKey::parse`)
    /// arrives here - by identifiers, never the value itself.
    pub recent: Vec<ValueKey>,
    /// The folder of packs a team shares (`[packs] team-folder`, `D173`), as
    /// written. Only a full path arrives here: a relative one would mean a
    /// different folder for every place the palette is started from.
    pub team_folder: Option<String>,
}

/// One setting the tester changed. A save carries exactly one, so a save can
/// never write back a value it did not mean to touch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingChange {
    Pack(String),
    Compact(bool),
    /// How typed values meet what the field holds (`D101`).
    Clearing(Clearing),
    /// Whether the palette's list of shortcuts stands open (`D123`).
    ShortcutList(bool),
    /// One action's shortcut (K5): `Some` is the chord the tester recorded,
    /// `None` gives the action its default back - by REMOVING the key, so the
    /// action follows the default table of whatever version reads the file
    /// next, rather than pinning today's default (`settings-format.md` 4).
    Shortcut {
        action: HotkeyAction,
        chord: Option<HotkeyChord>,
    },
    /// Where the palette stands on this layout of screens (UX7). The store
    /// keeps the places of the [`POSITIONS_KEPT`] layouts changed most
    /// recently, so a change may also drop the oldest one
    /// (`settings-format.md` 4).
    Position {
        layout: Layout,
        at: Point,
    },
    /// The tester closed the welcome window, so it does not open again.
    WelcomeDone,
    /// The values the tester last used, the most recent first - the whole
    /// list, which is one key, so one save writes it whole (`UX-GUI-016`).
    Recent(Vec<ValueKey>),
    /// The team's pack folder (`[packs] team-folder`, `D175`): `Some` is a full
    /// path the pack folders window was given, `None` stops using one - by
    /// REMOVING the key, so a value the file holds and nobody could read goes
    /// with it.
    TeamFolder(Option<String>),
}

/// How many values the value window remembers as recent (`UX-GUI-016`, the
/// owner's choice). A list a tester reads at a glance above the pack in use,
/// not a history - the session (`session-format.md`) is the history.
pub const RECENT_KEPT: usize = 8;

/// How many layouts of screens the settings remember a place for.
///
/// Every projector a laptop meets is a layout of its own, and without a limit
/// each would stay in the file for good - which has a size limit of its own
/// (`settings-format.md` 3). Sixteen covers a desk, a dock, home and the
/// meeting rooms of one office.
pub const POSITIONS_KEPT: usize = 16;

/// What reading the settings produced.
///
/// Four answers, not two - document `15` section 5. "No file yet" and "a file
/// nobody can use" both end with the defaults, and they are still different
/// answers: after the first the palette saves as usual, after the second it
/// must not write over what the tester wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsLoad {
    /// Nothing is there yet - the first run, or a file the tester removed.
    /// Nothing is created until something is saved.
    Absent,
    /// Read. What was in the file and not used is in `notes`, and an empty list
    /// means the file was read and everything in it was used.
    Read {
        settings: Settings,
        notes: Vec<SettingsNote>,
    },
    /// A file is there and cannot be used. It stays exactly as it is.
    Unusable(SettingsUnusable),
    /// This machine gives the tool no place for settings: the variable that
    /// names the place is not set, or names no absolute path.
    Nowhere { missing: String },
}

/// Something in a readable settings file that was not used - said, not skipped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsNote {
    /// Keys this version does not know, as dotted paths. They stay in the file
    /// exactly as written: a newer version may have put them there, and a typo
    /// the tester made is theirs to see and fix.
    UnknownKeys { keys: Vec<String> },
    /// A key that must be `true` or `false` holds something else.
    NotTrueOrFalse { key: String },
    /// A key that must name a pack holds something that cannot be one.
    NotAPackName { key: String },
    /// A key that must name a way of clearing - `line` or `none` - holds
    /// something else. The line is cleared, as with no key at all.
    NotAClearing { key: String },
    /// A key that must hold a table of settings holds a single value.
    NotATable { key: String },
    /// A key that must hold a shortcut holds something that does not read as
    /// one. The action keeps its default.
    NotAShortcut {
        key: String,
        why: ShortcutUnreadable,
    },
    /// A remembered place of the palette that does not read: a key that is
    /// not a layout of screens, or a value that is not `x` and `y` as whole
    /// numbers. The palette opens where the system puts it on that layout.
    NotAPosition { key: String },
    /// The list of recent values is not a list of texts that each read as
    /// `pack/value`. None of it is used, and the next save writes it anew.
    NotARecentList { key: String },
    /// A key that must name a folder by its full path holds something else -
    /// not text, empty, or a path relative to wherever the program started.
    /// No team folder is read (`D173`).
    NotAFolderPath { key: String },
}

/// Why a shortcut in the settings file did not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShortcutUnreadable {
    /// Not text at all - a number, `true`, a table.
    NotText,
    /// Text that is not a shortcut, with the part that is wrong.
    Grammar(ChordError),
}

/// Why a settings file that is there cannot be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsUnusable {
    /// The file could not be read - permissions, a device, a folder where the
    /// file should be.
    Unreadable,
    /// Read, but not valid UTF-8.
    NotUtf8,
    /// Larger than any settings file this tool writes, so it was not read: a
    /// path pointing at the wrong file is likelier than a real one this big.
    TooLarge { limit_bytes: u64 },
    /// Not TOML. `line` counts from 1, and `detail` is the parser's own words -
    /// English, and the one thing a tester can quote.
    NotToml { line: usize, detail: String },
    /// No `schema`, or one that is not a whole number.
    SchemaNotDeclared,
    /// Written for a schema this version does not know.
    SchemaTooNew { found: i64 },
}

/// Why a change was not saved. Nothing else was touched either way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveError {
    /// There is no place for settings on this machine.
    Nowhere,
    /// The file on disk cannot be read now, so it was left as it is rather
    /// than replaced by a file holding only what this version understands.
    Unusable(SettingsUnusable),
    /// The place cannot be written to: permissions, a device, a read-only
    /// file, or a file somebody else holds open.
    Unwritable,
}

/// Keeps the settings between two runs of the palette.
///
/// # What the implementation owes the tester
///
/// - Reading creates nothing. A first run leaves no file behind until the
///   tester changes something.
/// - A save changes ONE key and leaves every other byte the tester wrote -
///   comments, keys it does not know, their order - as it was. Document `15`
///   sections 9 and 10.
/// - A file that cannot be understood is never replaced. It is the tester's,
///   and the only copy.
/// - A place that cannot be written to is a state, not a failure
///   (`architektura.md` 6.4): an error comes back, and the caller keeps
///   working without remembering.
pub trait SettingsStore {
    /// Reads the settings. Never fails: every way it can go is an answer.
    fn load(&self) -> SettingsLoad;

    /// Saves one change, and nothing but it.
    ///
    /// # Errors
    ///
    /// [`SaveError`] when there is no place, when the file on disk cannot be
    /// read now, or when the write itself fails.
    fn save(&self, change: &SettingChange) -> Result<(), SaveError>;
}

/// What a file's `translates` field points at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TranslationTarget {
    /// Not a translation: the file declares no `translates`.
    NotATranslation,
    /// A translation of the pack with this identifier, which is known to have the
    /// shape the format requires - so it may be looked for on a disk.
    ///
    /// 🔴 That guarantee is load bearing rather than tidy. A pack file comes from
    /// a stranger, and this identifier is joined to a directory to make a path.
    /// An implementation that returned raw text here would let a pack file reach
    /// outside the folder it lives in, so the shape is checked before the name
    /// leaves this port and never after.
    Pack(String),
    /// A translation whose `translates` names no pack: not text, or text outside
    /// the pack identifier alphabet. The rule about that has already been
    /// reported by [`PackFormat::check`]. Nothing here can be resolved.
    Unusable,
}

/// What came of comparing a translation against the pack it translates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TranslationCheck {
    /// The two were compared. Whatever was wrong is in the list, and an empty
    /// list means the comparison happened and found nothing.
    Compared(Vec<LintProblem>),
    /// The pack being translated does not parse, so it holds no identifiers to
    /// compare against and nothing was compared.
    ///
    /// Told apart from `Compared(vec![])` on purpose: an empty comparison and an
    /// impossible one are the two answers this whole mechanism exists to keep
    /// apart. The problem is reported against **that** file when somebody lints
    /// it, not against this one.
    TranslatedPackDidNotParse,
}

/// What became of registering one global shortcut. Three answers, not two -
/// `ux-spec.md` 3 and `D55`.
///
/// The third way a registration can go wrong - accepted by the system, but the
/// event never arrives because something higher intercepts it - is NOT here,
/// because no register call can know it. It is discovered live, by the
/// shortcut-test field, and a value that claimed to know it would be a guess
/// dressed as a fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutRegistration {
    /// The system accepted it. Whether a press actually arrives is the separate
    /// question above.
    Registered,
    /// The combination is already held - by this tool or by another
    /// application. The one failure that means "pick a different shortcut".
    Taken,
    /// Refused for some other reason, carrying the raw system code. Not every
    /// code can be enumerated, so the truthful thing is the number.
    Failed { code: u32 },
    /// The system was asked and did not give this one. Where the desktop
    /// chooses the chords (its portal), the person may leave a shortcut out,
    /// and the desktop never says that a chord is taken, so this is all that
    /// can be told. It is no `Taken`: nobody is known to hold anything.
    NotGiven,
}

/// Why the desktop's own way to give global shortcuts did not give them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesktopRefusal {
    /// The desktop does not know this program yet, because nothing names it
    /// to the desktop. The person can allow that, and nothing does by itself.
    NeedsEntry,
    /// The desktop offers no way to give global shortcuts to a program, or
    /// does not answer when asked.
    NoPortal,
    /// The person closed the window of the system without choosing.
    Closed,
    /// The desktop took the request and did not answer it in time. Told apart from
    /// [`DesktopRefusal::NoPortal`] because the desktop does offer the way, and the
    /// person may simply not have chosen yet.
    NoAnswer,
    /// The desktop ended the request, with the code it gave.
    Ended { code: u32 },
    /// The desktop answered and gave none of the shortcuts asked for.
    NothingGiven,
}

/// Why no shortcut could be registered at all - named, never a shrug.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShortcutsUnavailable {
    /// This build has no route to a global shortcut on the named system.
    Unsupported { system: String },
    /// A route exists, but the thread that would hold the shortcuts could not
    /// be started. Separate from `Unsupported` because it is not about the
    /// platform and can pass on a retry.
    CouldNotStart,
    /// The route is the desktop's own, and the desktop gave nothing.
    Desktop(DesktopRefusal),
}

impl fmt::Display for DesktopRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NeedsEntry => f.write_str("the desktop does not know this program yet"),
            Self::NoPortal => f.write_str("the desktop did not offer global shortcuts to programs"),
            Self::Closed => f.write_str("the window of the system was closed without choosing"),
            Self::NoAnswer => f.write_str("the desktop did not answer the request in time"),
            Self::Ended { code } => write!(f, "the desktop ended the request with code {code}"),
            Self::NothingGiven => f.write_str("the desktop gave none of the shortcuts asked for"),
        }
    }
}

impl fmt::Display for ShortcutsUnavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported { system } => {
                write!(f, "global shortcuts are not implemented on {system} yet")
            }
            Self::CouldNotStart => f.write_str("the shortcut listener could not be started"),
            Self::Desktop(refusal) => refusal.fmt(f),
        }
    }
}

/// A shortcut the system gave, as the system names it. Only a route on which
/// the desktop and the person choose the chords has any: where the program names
/// the chord and the system holds it or refuses it, the chord is the one asked
/// for and there is nothing to add.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GivenShortcut {
    /// The words the desktop gave for the chord, as they came, in the language
    /// of the person. Always there, and all that can be shown when `chord` is not.
    pub words: String,
    /// The chord in those words, when it is one the palette has a name for.
    pub chord: Option<HotkeyChord>,
}

/// What waiting for a press produced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wait {
    /// A shortcut was pressed, and this is the action bound to it.
    Pressed(HotkeyAction),
    /// The wait ran out with nothing pressed. Not an error: the caller asked to
    /// be woken so it could check whether it should still be running.
    Nothing,
    /// The shortcuts are no longer held - the thread behind them has gone. No
    /// press will ever arrive again, so a caller must not wait for one.
    Gone,
}

/// A set of registered shortcuts, alive for as long as this handle is.
///
/// Dropping the handle releases every shortcut it holds. That is the whole of
/// the release mechanism, on purpose: a tool that pretends to be a keyboard must
/// never leave `Ctrl+Alt+N` taken after it has gone, and a release that had to
/// be remembered would be forgotten on the one exit path nobody tested.
///
/// # Why presses are pulled, not pushed
///
/// The handle yields presses on request rather than calling back. A callback
/// would run on the thread that owns the shortcuts - the one that
/// `architektura.md` 6.5 says must do nothing but hand the event on - and it
/// would leave the app with no say over what happens to a press that arrives
/// while the previous one is still being delivered (`W1`). Pulling puts both
/// decisions where the state is: in `app`.
pub trait LiveShortcuts {
    /// How each requested binding fared, in the order the bindings were given.
    fn outcomes(&self) -> &[(HotkeyAction, ShortcutRegistration)];

    /// Waits up to `wait` for the next press.
    ///
    /// A zero wait asks only for what is already queued, which is how a caller
    /// drains presses that arrived while it was busy. A caller that wants to
    /// stop on its own terms waits in short slices and checks between them.
    /// Nothing here blocks for longer than it was asked to.
    fn next(&self, wait: Duration) -> Wait;

    /// What the system gave for each action it holds a shortcut for, when the
    /// system chose the chord and the program only asked (the desktop's portal).
    /// Empty where the chord is the one asked for, which is every other route.
    fn given(&self) -> &[(HotkeyAction, GivenShortcut)] {
        &[]
    }

    /// Whether any binding took.
    ///
    /// A set in which none did can never be pressed, whatever stands behind
    /// it, so a caller has nothing to wait on. An implementation may have
    /// nothing behind it at all then: the Windows listener ends its thread at
    /// once rather than pump for no shortcut, and waiting on that set answers
    /// [`Wait::Gone`], which a caller would read as the listener lost while
    /// the cause is the shortcuts being taken (`OBS-176`).
    fn holds_any(&self) -> bool {
        self.outcomes()
            .iter()
            .any(|(_, outcome)| *outcome == ShortcutRegistration::Registered)
    }
}

/// Registers the tool's global shortcuts with the system.
///
/// All bindings go in at once and come back with one outcome each, so a
/// shortcut that is taken is reported beside the ones that are not, rather than
/// aborting the set. What to do about a taken shortcut is the caller's to
/// decide - the palette says so and keeps running. This port only answers
/// truthfully.
///
/// The bindings are `HotkeyAction` with `HotkeyChord`, the core's vocabulary.
/// The mapping to a platform key code belongs to the implementation, exactly as
/// the clearing keys are mapped by the keyboard adapter. The handle is `Send`
/// because the presses are consumed on a worker thread, never on the thread
/// that draws (`architektura.md` 6.5).
pub trait HotkeyRegistrar {
    /// Registers every binding and hands back the live set.
    ///
    /// # Errors
    ///
    /// [`ShortcutsUnavailable`] when nothing could be registered at all - a
    /// system with no route, or a listener that could not start. A binding that
    /// is merely taken is not an error here: it is an outcome on the handle.
    fn register(
        &self,
        bindings: &[(HotkeyAction, HotkeyChord)],
    ) -> Result<Box<dyn LiveShortcuts + Send>, ShortcutsUnavailable>;
}

/// Why the entry that makes this program known to a desktop was not made or taken
/// away. Named, never a shrug (untouchable rule 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryRefusal {
    /// This account has no folder of applications to put it in, or this system
    /// has no such entries.
    NoPlace,
    /// The program cannot say where it is, as a path that can be written down.
    NoProgram,
    /// The folder or the file could not be written.
    Io,
}

/// What came of making the entry that tells a desktop which program is asking for
/// its shortcuts, or of taking it away.
///
/// One vocabulary for both, because one sentence of the palette says each. Making
/// answers [`EntryNews::Made`], [`EntryNews::AlreadyThere`] or a refusal, and taking
/// away answers [`EntryNews::TakenAway`], [`EntryNews::NotThere`],
/// [`EntryNews::NotOurs`] or a refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryNews {
    /// It was made now, at this place.
    Made(String),
    /// A file of that name was there already - this program's or another's - and was
    /// left as it is.
    AlreadyThere,
    /// The entry this program made was removed.
    TakenAway,
    /// There was no entry in the person's folder to take away.
    NotThere,
    /// A file of that name is there that this program did not make, and it was left.
    NotOurs,
    Refused(EntryRefusal),
}

/// The entry that tells a desktop which program is asking for its shortcuts.
///
/// Only a desktop that chooses the chords wants one (its portal), and making it is a
/// change to the person's own folder. So nothing here is done by the program on its
/// own: [`ProgramEntry::make`] and [`ProgramEntry::take_away`] are the answers to a
/// click, and `take_away` touches only a file this program made (untouchable rule 2).
pub trait ProgramEntry {
    /// Whether the entry in the person's folder is one this program made - the only
    /// one [`ProgramEntry::take_away`] would remove.
    fn ours(&self) -> bool;

    /// Makes the entry in the person's folder, unless a file of that name is there.
    fn make(&self) -> EntryNews;

    /// Takes away the entry this program made, and only that one.
    fn take_away(&self) -> EntryNews;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// The reason ports exist: a use case can be exercised with no file system.
    struct InMemory(HashMap<String, String>);

    impl PackSource for InMemory {
        fn read(&self, id: &str) -> Result<String, SourceError> {
            self.0.get(id).cloned().ok_or(SourceError::NotFound)
        }
    }

    #[test]
    fn a_port_can_be_satisfied_without_touching_a_disk() {
        let mut packs = HashMap::new();
        packs.insert("magic-values".to_owned(), "format = 1\n".to_owned());
        let source = InMemory(packs);

        assert_eq!(source.read("magic-values").as_deref(), Ok("format = 1\n"));
        assert_eq!(source.read("absent"), Err(SourceError::NotFound));
    }

    #[test]
    fn source_errors_render_as_stable_markers() {
        assert_eq!(SourceError::NotFound.to_string(), "not-found");
        assert_eq!(SourceError::NotUtf8.to_string(), "not-utf8");
        assert_eq!(SourceError::TooLarge.to_string(), "too-large");
    }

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

    /// A set answering what it was given, and never pressed.
    struct Outcomes(Vec<(HotkeyAction, ShortcutRegistration)>);

    impl LiveShortcuts for Outcomes {
        fn outcomes(&self) -> &[(HotkeyAction, ShortcutRegistration)] {
            &self.0
        }
        fn next(&self, _: Duration) -> Wait {
            Wait::Nothing
        }
    }

    /// One shortcut that took is enough to hold a set, and nothing else is:
    /// taken, refused, or no binding at all.
    #[test]
    fn a_set_holds_something_only_when_a_shortcut_took() {
        let taken = (HotkeyAction::NextValue, ShortcutRegistration::Taken);
        let failed = (
            HotkeyAction::PreviousValue,
            ShortcutRegistration::Failed { code: 1409 },
        );
        let took = (HotkeyAction::RestartPack, ShortcutRegistration::Registered);

        let not_given = (HotkeyAction::NextPack, ShortcutRegistration::NotGiven);

        assert!(!Outcomes(Vec::new()).holds_any());
        assert!(!Outcomes(vec![taken, failed, not_given]).holds_any());
        assert!(Outcomes(vec![taken, failed, not_given, took]).holds_any());
        assert!(Outcomes(vec![took]).holds_any());
    }

    /// A route on which the program names the chord has nothing to add to it,
    /// and says so by being empty rather than by repeating the chord.
    #[test]
    fn a_set_gives_nothing_of_its_own_unless_it_says_so() {
        assert!(Outcomes(Vec::new()).given().is_empty());
    }

    /// Every refusal of the desktop has words of its own, and the code of an
    /// ended request is in them. Two refusals in the same words would be one.
    #[test]
    fn every_refusal_of_the_desktop_has_words_of_its_own() {
        let refusals = [
            DesktopRefusal::NeedsEntry,
            DesktopRefusal::NoPortal,
            DesktopRefusal::Closed,
            DesktopRefusal::NoAnswer,
            DesktopRefusal::Ended { code: 2 },
            DesktopRefusal::NothingGiven,
        ];
        let words: Vec<String> = refusals.iter().map(ToString::to_string).collect();
        for (index, one) in words.iter().enumerate() {
            assert!(!one.is_empty());
            for other in &words[index + 1..] {
                assert_ne!(one, other);
            }
        }
        assert!(
            DesktopRefusal::Ended { code: 77 }
                .to_string()
                .contains("77")
        );
        assert_eq!(
            ShortcutsUnavailable::Desktop(DesktopRefusal::Closed).to_string(),
            DesktopRefusal::Closed.to_string(),
            "a refusal of the desktop is said in its own words, not wrapped"
        );
    }
}
