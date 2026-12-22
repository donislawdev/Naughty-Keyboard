//! Putting keys into the window in front: what a send is asked, what it answers, and
//! the functions the program calls for it.
//!
//! One contract for three systems. How the keys get there stands with each system -
//! `windows.rs`, `macos/` and `linux/` - and `unsupported.rs` answers for the rest.

use core::sync::atomic::AtomicBool;

#[cfg(windows)]
use crate::windows as platform;

#[cfg(target_os = "macos")]
use crate::macos as platform;

#[cfg(target_os = "linux")]
use crate::linux as platform;

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
use crate::unsupported as platform;

/// What a successful send actually did.
///
/// Both numbers are reported because they differ, and the difference is the
/// astral characters: a caller that logs only one of them cannot tell a value
/// full of emoji from a value twice as long.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SendOutcome {
    /// UTF-16 code units sent. Two per character above the basic plane.
    pub units: usize,
    /// Key events sent. Two per unit - one down, one up. On a route that hands
    /// the text over whole, the pieces it went in.
    pub events: usize,
    /// How far the send could be followed after it left, and so what the caller
    /// may say about where it went (`D95`, `OBS-158`, `D145`).
    pub following: Following,
}

/// How far a send could be followed after it left this program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Following {
    /// Every event was taken by the application holding the keyboard focus, not
    /// only by the system (`D95`). Also what a send of nothing is: there was
    /// nothing to follow.
    Application,
    /// Only the system took the events: the queue of the application could not
    /// be followed, so characters may be missing if it was busy (`OBS-158`), and
    /// the caller has to say so.
    System,
    /// Every event was taken by the application, and the application is Notepad
    /// from the Store, which drops or changes characters it has taken while its
    /// spell check is on (`OBS-272`, `queue_rules.rs`). Whether the spell check
    /// is on is not read, so the caller says what it does and where to turn it off.
    NotepadSpellCheck,
    /// The text was handed whole to the desktop's input method, which gives it to
    /// whatever has the keyboard focus (Wayland, `D145`). No key was pressed and
    /// nothing after the hand-over can be followed: a focus that belongs to nobody
    /// stops the send before it (`D159`), but whether the field took the text
    /// cannot be told, so the caller says "handed", never "in the field".
    HandedOver,
}

/// How far a send got, said on the way (`OBS-160`) - at most once per
/// `PROGRESS_INTERVAL`, and not at all for a send that ends sooner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SendProgress {
    /// UTF-16 units the application has taken so far - counted the way a
    /// stopped send counts them, so the last report and the end agree.
    pub units_arrived: usize,
    /// UTF-16 units in the whole text.
    pub units_total: usize,
}

/// What a send waits for besides the application it types into, said on the way
/// (`D145` point 76). Nothing is pressed while it waits, so the person is the only one
/// who can end it, and a send that stands without saying why looks like one that hangs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waiting {
    /// The system is about to ask the person whether this program may press keys, because
    /// it holds no answer of theirs from before (the portal of a Wayland session, the first
    /// time). Said BEFORE the question is put, so that a window of ours that stands over
    /// everything can get out of the way of the window the system is about to show: one
    /// that leaves the top after that window has opened stays above it (`D145` point 77).
    Asking,
    /// The system is asking the person whether this program may press keys, and the send
    /// stands until they answer. Said once, when the question has stood for a moment: a
    /// desktop that remembers the answer asks nothing, and nothing is said.
    ForConsent,
    /// The question is answered, whichever way. Said once after every [`Waiting::Asking`]
    /// or [`Waiting::ForConsent`], so what was done for the question can be undone.
    Answered,
}

/// Why a send stopped before its end (`D95`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopReason {
    /// The system did not take an event - another program blocking input
    /// (`BlockInput`), a keyboard hook swallowing it, or a window with higher
    /// privileges (`D94`, all three measured to look the same).
    Dropped,
    /// Another window came to the front, so the next key would have landed
    /// there (race `W2`, at the level of the window).
    FocusMoved,
    /// The application holding the focus did not take an event: the system
    /// calls its window not responding, or it took nothing for as long.
    NotTaking,
    /// The person pressed `Escape`, which the send holds for as long as it
    /// lasts and no longer (race `W3`, `D96`).
    Escape,
    /// A modifier went down while the send was going: `Alt`, which stops it at
    /// once, or another held longer than [`MODIFIER_RELEASE_WAIT`] (`D149`,
    /// `OBS-233`). `key` is its name on this system.
    KeyPressed { key: &'static str },
    /// The caller asked the send to stop through the flag it handed over: the
    /// palette is closing (R03). Answered like `Escape`, before the next event.
    Halted,
    /// The field the send typed into lost the keyboard focus, so the rest could
    /// have gone to another application (Wayland, `D159`). Said where the route
    /// can tell the field from the window, which on Wayland it cannot.
    FieldLeft,
    /// Nothing that takes typed text had the keyboard focus, so what the send
    /// would have handed over reaches nobody (Wayland, `D159`).
    NoField,
    /// The keyboard was switched to another layout group while the send was going,
    /// so a key of the layout would type a character of that one (X11, `D160`).
    LayoutChanged,
}

impl core::fmt::Display for StopReason {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Dropped => f.write_str("the system did not take the keys"),
            Self::FocusMoved => f.write_str("another window came to the front"),
            Self::NotTaking => f.write_str("the application stopped taking keys"),
            Self::Escape => f.write_str("Escape was pressed"),
            Self::KeyPressed { key } => write!(f, "{key} was pressed"),
            Self::Halted => f.write_str("the send was asked to stop"),
            Self::FieldLeft => f.write_str("the keyboard focus left the field"),
            Self::NoField => f.write_str("no field that takes typed text had the keyboard focus"),
            Self::LayoutChanged => f.write_str("the keyboard layout changed"),
        }
    }
}

/// Why a send did not happen, or did not finish.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SendError {
    /// This system has no implementation yet. Never silence - untouchable
    /// rule 1 - so the caller is told which system it is standing on.
    Unsupported { system: &'static str },
    /// Fewer units arrived than were handed over, and `reason` says why the
    /// send stopped (`D94`, `D95`). `units_sent` counts the units that arrived -
    /// possibly zero, which the caller must not call a partial value. Past zero
    /// the field holds a fragment, and saying so is the whole point: a tool that
    /// reports success here would leave a half-written value looking like a
    /// whole one.
    Truncated {
        units_sent: usize,
        units_expected: usize,
        reason: StopReason,
    },
    /// The send stopped while keys it had sent were still on their way to the
    /// application (`D158`): `units_sent` arrived for certain, and the
    /// application holds keys it has not read yet, which it types whenever it
    /// reads them. So the count is a floor - possibly zero - and the field may
    /// get more of the value after the send is over. Apart from
    /// [`SendError::Truncated`], whose count is exact, because "nothing arrived"
    /// here would send the person to press again and get the value twice.
    InFlight {
        units_sent: usize,
        units_expected: usize,
        reason: StopReason,
    },
    /// A modifier key is physically held and did not come up within the wait.
    /// Nothing was sent. Under a held `Ctrl`, `Home` is the start of the
    /// DOCUMENT and `Shift+End` selects to its end, so the clearing recipe
    /// would delete far beyond the field - and a held modifier changes what
    /// the value's own characters mean to many applications too. The moment a
    /// global hotkey fires is exactly the moment its modifiers are still down,
    /// so this is the ordinary case, not a corner.
    ModifierHeld { key: &'static str },
    /// Fewer chords acted than were handed over, as for [`SendError::Truncated`].
    /// `chords_sent` counts the chords whose main key went down - zero means
    /// nothing was pressed that could change the field (`D95` point 5). Nothing
    /// was pressed after the chord that stopped. Past zero the field is in an
    /// unknown state between untouched and cleared.
    ChordsTruncated {
        chords_sent: usize,
        chords_expected: usize,
        reason: StopReason,
    },
    /// The system does not let this program type for the person: on macOS, the
    /// accessibility permission is not granted. Nothing was sent. Asked before
    /// every send, because the permission can be granted or taken back while the
    /// program runs - and because the system accepts the events of a program that
    /// lacks it and drops them without a word (`OBS-70`).
    NeedsPermission,
    /// Caps Lock is on, so nothing was sent. On X11 the toolkit turns the letters
    /// it is handed into capitals whatever key typed them (GTK, `OBS-202` point 8),
    /// so the field would hold another value than the one sent. A state somebody
    /// left on, not a key held: waiting for it would be waiting for them.
    CapsLockOn,
    /// The route cannot type this character at all, so nothing was sent. Refused
    /// by name before the first key rather than left out: `U+0000` is no keysym.
    CannotCarry { character: char },
    /// Another send of this program was typing on the same display for longer than
    /// one is waited for, so nothing was sent (`D157`). On X11 the keys of one send
    /// would be read by the other as keys of the layout. Passing: the same send may
    /// go once the other has ended.
    Busy,
}

impl core::fmt::Display for SendError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Unsupported { system } => {
                write!(f, "sending keystrokes is not implemented on {system} yet")
            }
            Self::Truncated {
                units_sent,
                units_expected,
                reason,
            } => write!(
                f,
                "{units_sent} of {units_expected} UTF-16 units arrived before the send \
                 stopped: {reason}"
            ),
            Self::InFlight {
                units_sent,
                units_expected,
                reason,
            } => write!(
                f,
                "{units_sent} of {units_expected} UTF-16 units are known to have arrived \
                 before the send stopped: {reason}, and more may still arrive"
            ),
            Self::ModifierHeld { key } => write!(
                f,
                "{key} is still held on the keyboard, so nothing was sent - release it first"
            ),
            Self::ChordsTruncated {
                chords_sent,
                chords_expected,
                reason,
            } => write!(
                f,
                "{chords_sent} of {chords_expected} key presses acted before the send \
                 stopped: {reason}"
            ),
            Self::NeedsPermission => {
                f.write_str("the system has not given this program permission to send keystrokes")
            }
            Self::CapsLockOn => {
                f.write_str("Caps Lock is on, so nothing was sent - turn it off first")
            }
            Self::CannotCarry { character } => write!(
                f,
                "U+{:04X} cannot be typed on this system, so nothing was sent",
                u32::from(*character)
            ),
            Self::Busy => {
                f.write_str("another send of this program is typing here, so nothing was sent")
            }
        }
    }
}

/// A key the tool presses on its own account. Mirrors `nkb_core::keys::Key`
/// without depending on it - this crate depends on nothing of ours, and the
/// adapter that knows both does the one-line mapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavKey {
    Home,
    End,
    Delete,
}

/// One press, optionally with `Shift` held for its duration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chord {
    pub key: NavKey,
    pub shift: bool,
}

/// How long a held modifier is given to come up before the send is refused.
///
/// Two seconds is longer than any key repeat and shorter than a person's
/// patience: a hotkey's modifiers come up within a few hundred milliseconds
/// of the press, and a modifier still down after two seconds is being held
/// on purpose - for something that is not us.
pub const MODIFIER_RELEASE_WAIT: core::time::Duration = core::time::Duration::from_secs(2);

/// An opaque handle to whatever window is in front.
///
/// Deliberately opaque, and deliberately NOT a title. architektura.md section 5
/// makes "does not read the contents of windows" a promise held up by the
/// absence of a port. A window title is the thin end of that, and it has its own
/// type (`WindowTitle`) and its own port (`TargetInspector`) waiting for the day
/// it is genuinely needed. Comparing two of these answers "is the target still
/// the same one" without learning anything about either.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowRef(pub u64);

/// The handle that stands for "whatever has the keyboard focus", on a session that
/// cannot name the window in front: a Wayland compositor does not tell a client which
/// window has the focus (`D145`). Every question put to it answers "not known", and
/// two of them are equal whatever happened between, so it says nothing about the
/// focus having moved.
pub const UNNAMED_WINDOW: WindowRef = WindowRef(u64::MAX);

/// Whether `front`, the window in front right now, is still `target`, the window
/// the send was meant for (`D148`).
///
/// Asked once the held modifiers are up, which can take two seconds, and before
/// the first key. `false` presses nothing: the field was looked at in `target`,
/// and the clearing keys keep "never beyond the field" only in the field that was
/// confirmed (untouchable rule 17). Nothing in front is not `target` either. Two
/// unnamed windows are equal (a Wayland session, where the route types into
/// whatever has the focus and has no other answer to give). macOS compares the
/// application here and its window with the round trip that paces the send
/// (`macos/send.rs`, R02), and the browser extension's module, built for
/// WebAssembly, sends nothing at all.
#[cfg_attr(not(any(windows, target_os = "linux")), allow(dead_code))]
pub(crate) fn still_in_front(target: WindowRef, front: Option<WindowRef>) -> bool {
    front == Some(target)
}

/// The window in front right now, if there is one.
pub fn foreground_window() -> Option<WindowRef> {
    platform::foreground_window()
}

/// The window a send would go to right now, as [`send_text`] and
/// [`send_chords`] compare it with the one in front once they begin (`D148`).
/// The window in front everywhere but on macOS, where [`foreground_window`] is
/// the application and this adds its window in front (R02).
pub fn send_target() -> Option<WindowRef> {
    #[cfg(target_os = "macos")]
    {
        crate::macos::send_target()
    }
    #[cfg(not(target_os = "macos"))]
    {
        foreground_window()
    }
}

/// Send `text` to the field that holds the keyboard focus in `target`.
///
/// The caller decides WHAT to send and WHERE: `target` is the window the send was
/// meant for, read once when it began (`D148`). This function only puts the
/// characters on the wire. It waits up to [`MODIFIER_RELEASE_WAIT`] for a
/// physically held modifier to come up and refuses with
/// [`SendError::ModifierHeld`] if it does not. Another window in front once the
/// modifiers are up ends the send before its first key, with
/// [`StopReason::FocusMoved`]: the value does not follow the focus into a window
/// nobody looked at. Every event goes
/// alone and the next only once the system shows it taken (`D94`) and, where the
/// queue holding the keyboard focus could be joined, once that application took
/// it (`D95`) - [`SendOutcome::following`] says which. The window in front is looked
/// at before every event, and so is `Escape`, which the send holds for as long as
/// it lasts and gives back once the key is up (`D96`), and so are the modifiers on
/// Windows: `Alt` stops the send, `Ctrl` and `Win` hold the next key until they come
/// up (`D149`). A stop ends the send with [`SendError::Truncated`] and its
/// [`StopReason`].
///
/// `halt` is the caller's way to stop the send from another thread: set, it ends
/// the send where `Escape` would, with [`StopReason::Halted`] (R03, the palette
/// closing while a long value is still going). A Wayland session that waits for
/// the person in the window of its portal does not look at it.
///
/// `progress` hears how far the send got, on the sending thread, between two
/// units: at most once a tenth of a second and never during the first tenth, so
/// a short send says nothing on the way (`OBS-160`). It must return quickly -
/// the next key waits for it.
pub fn send_text(
    text: &str,
    target: WindowRef,
    halt: &AtomicBool,
    progress: &mut dyn FnMut(SendProgress),
) -> Result<SendOutcome, SendError> {
    platform::send_text(text, target, halt, progress)
}

/// Press `chords` in order, each as a complete press-and-release, in the field
/// that holds the keyboard focus in `target`. Returns how many chords were
/// pressed. Another window in front once held modifiers are up presses nothing,
/// as in [`send_text`] - for the clearing keys that is untouchable rule 17: the
/// field they may be pressed in was confirmed in `target` (`D148`).
///
/// These are the keys that are NOT content. The caller (one place in the
/// whole program, guarded there) decides the recipe. This function waits for
/// held modifiers exactly as [`send_text`] does and puts the presses on the
/// wire one chord at a time. On Windows the person's `Shift` also holds back the
/// first key of each chord, before the recipe's own `Shift` is down: `Shift+Home`
/// selects instead of going to the start of the line (`D149`).
///
/// # Errors
///
/// [`SendError::ModifierHeld`] when a modifier stays down past the wait,
/// [`SendError::ChordsTruncated`] when a press was not taken, another window came
/// to the front, the application stopped taking keys, `Escape` was pressed or a
/// modifier went down -
/// every event is confirmed before the next, as in [`send_text`] - and
/// [`SendError::Unsupported`] where there is no route.
///
/// `halt` stops the presses as in [`send_text`].
///
/// `waiting` hears what the send stands on besides the keys, on the sending thread: only a
/// Wayland session has anything to say (the window in which the person allows the keys,
/// `D145` point 76), and every other route never calls it. It must return quickly.
pub fn send_chords(
    chords: &[Chord],
    target: WindowRef,
    halt: &AtomicBool,
    waiting: &mut dyn FnMut(Waiting),
) -> Result<usize, SendError> {
    #[cfg(target_os = "linux")]
    {
        platform::send_chords(chords, target, halt, waiting)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = waiting;
        platform::send_chords(chords, target, halt)
    }
}

/// Whether the system lets this program send keystrokes RIGHT NOW.
///
/// Different from [`can_send`], which is a fact about the build: on macOS the
/// person has to grant the accessibility permission, and can take it back while
/// the program runs, so the answer is asked again before every send. Where there
/// is no route at all it is `false`, and [`can_send`] is the question that names
/// the system.
#[must_use]
pub fn send_allowed() -> bool {
    platform::send_allowed()
}

/// Whether this build, in this session, can press the keys that clear a field (`Home`,
/// `Shift+End`, `Delete`), which is a route of its own from typing text. Windows and macOS
/// always can. Linux can on a Wayland session with an input method (`D145` point 74): the
/// keys go through the remote-desktop portal, which the person allows once, and the engine of
/// the input method stands guard over each. It does not on an X11 session yet. On Linux this
/// makes one connection, to the input method daemon, and drops it.
#[must_use]
pub fn can_press_chords() -> bool {
    #[cfg(any(windows, target_os = "macos"))]
    {
        true
    }
    #[cfg(target_os = "linux")]
    {
        crate::linux::can_press_chords()
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        false
    }
}

/// Whether this build can deliver keystrokes at all.
///
/// Exists so a caller can say so BEFORE doing the work of building a value,
/// rather than after - and so the answer is one fact in one place instead of a
/// `cfg` repeated at every call site.
pub const fn can_send() -> bool {
    cfg!(any(windows, target_os = "macos", target_os = "linux"))
}

/// Why this build, on this machine and in this session, does not type - in the
/// words that follow `on` - when the system can say so before anything is sent.
///
/// A route can exist in principle and be shut for the session: on Linux there is
/// none to a display that is not on this machine, and none to a Wayland session
/// without an IBus daemon to hand the text to (`D145`). On Linux this makes one
/// connection, to the X server or to the daemon, and drops it. `None` means nothing
/// is known to stand in the way, not that a send will succeed.
#[must_use]
pub fn route_refusal() -> Option<&'static str> {
    #[cfg(target_os = "linux")]
    {
        crate::linux::typing_refusal()
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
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
    fn an_empty_text_sends_nothing_and_says_so() {
        // Whatever the platform, sending nothing must not be reported as having
        // sent something.
        match send_text("", UNNAMED_WINDOW, &AtomicBool::new(false), &mut |_| {
            panic!("nothing to send, nothing to report")
        }) {
            Ok(outcome) => assert_eq!(
                outcome,
                SendOutcome {
                    units: 0,
                    events: 0,
                    following: Following::Application
                },
                "an empty text has no units and no events"
            ),
            Err(SendError::Unsupported { .. }) => {}
            Err(other) => panic!("an empty text must not be truncated: {other}"),
        }
    }

    #[test]
    fn a_route_shut_for_the_session_is_named_and_is_not_allowed() {
        // On Linux without an X server, as on a build server, the refusal says what
        // is in the way. Everywhere else nothing is known to be.
        if let Some(reason) = route_refusal() {
            assert!(!reason.is_empty(), "untouchable rule 1: the cause is named");
            assert!(!send_allowed(), "a shut route must not report itself open");
        }
    }

    #[test]
    fn the_unsupported_message_names_the_system_rather_than_shrugging() {
        // Untouchable rule 1: a run that did less than it promised has to say
        // so, and "not supported" without a name is not something a reader can
        // act on.
        if can_send() {
            return;
        }
        let Err(error) = send_text("x", UNNAMED_WINDOW, &AtomicBool::new(false), &mut |_| {})
        else {
            panic!("a build that cannot send must not report success");
        };
        let text = error.to_string();
        assert!(
            text.contains("macOS") || text.contains("Linux") || text.contains("this system"),
            "the message must name the system, got: {text}"
        );
    }

    #[test]
    fn no_chords_press_nothing_and_say_so() {
        match send_chords(&[], UNNAMED_WINDOW, &AtomicBool::new(false), &mut |_| {}) {
            Ok(pressed) => assert_eq!(pressed, 0),
            Err(SendError::Unsupported { .. }) => {}
            Err(other) => panic!("no chords must not fail this way: {other}"),
        }
    }

    #[test]
    fn only_the_window_the_send_was_meant_for_is_still_in_front() {
        // `D148`: the window a send was meant for, and no other, takes its keys.
        let meant = WindowRef(0x20);
        assert!(still_in_front(meant, Some(WindowRef(0x20))));
        assert!(
            !still_in_front(meant, Some(WindowRef(0x30))),
            "another window"
        );
        assert!(
            !still_in_front(meant, None),
            "nothing in front is not the window"
        );
        // A Wayland session names no window, and its route has no other answer.
        assert!(still_in_front(UNNAMED_WINDOW, Some(UNNAMED_WINDOW)));
    }

    #[test]
    fn a_held_modifier_is_named_in_the_refusal() {
        // The message is what a person acts on: "release it" needs a name.
        let error = SendError::ModifierHeld { key: "Ctrl" };
        let text = error.to_string();
        assert!(
            text.contains("Ctrl") && text.contains("release"),
            "got: {text}"
        );
    }

    #[test]
    fn a_truncated_send_reports_both_halves_of_the_bad_news() {
        // The type is what carries the promise, so it is checked here even on
        // platforms that cannot produce it: a caller must be able to tell HOW
        // MUCH arrived, not merely that something went wrong.
        let error = SendError::Truncated {
            units_sent: 7,
            units_expected: 100,
            reason: StopReason::NotTaking,
        };
        let text = error.to_string();
        assert!(text.contains('7') && text.contains("100"), "got: {text}");
        // `D95`: and WHY it stopped. Whether the field holds a fragment is the
        // caller's sentence - at zero it holds none (`OBS-157`).
        assert!(
            text.contains("stopped taking"),
            "the message must name why the send stopped, got: {text}"
        );
    }

    #[test]
    fn every_reason_a_send_stops_has_its_own_words() {
        let words: Vec<String> = [
            StopReason::Dropped,
            StopReason::FocusMoved,
            StopReason::NotTaking,
            StopReason::Escape,
            StopReason::KeyPressed { key: "Alt" },
            StopReason::Halted,
            StopReason::FieldLeft,
            StopReason::NoField,
            StopReason::LayoutChanged,
        ]
        .iter()
        .map(ToString::to_string)
        .collect();
        assert_eq!(words[4], "Alt was pressed", "the key is named");
        for (i, a) in words.iter().enumerate() {
            assert!(!a.is_empty());
            for b in &words[i + 1..] {
                assert_ne!(a, b, "two reasons must not read the same");
            }
        }
    }
}
