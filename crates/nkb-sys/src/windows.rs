//! Typing on Windows: `SendInput`, one event at a time, each one confirmed before the next.
//!
//! # What was measured before this was written
//!
//! A probe on 2026-09-08 (Windows 11, own test window, oracle computed before
//! the run) sent nine characters through `SendInput` with `KEYEVENTF_UNICODE`
//! and read back what the field actually held:
//!
//! - ASCII, `U+00A0`, `U+200B`, `U+4E2D` and `U+1F600` all arrived intact.
//! - the astral character crossed as a SURROGATE PAIR - nine characters became
//!   ten UTF-16 units and twenty events - and recombined on the far side.
//! - the system accepted all twenty events it was given.
//! - with the probe not run, the same window reported an empty field, so the
//!   measurement distinguishes arrival from intent.
//!
//! Measured again on 2026-11-11, with each event sent alone as below: a Win32 edit
//! control and Edge put every pair back together, and a field of an application
//! built on winit 0.30 (Slint is one) drops every character above the basic plane,
//! however the events are ordered and with the whole value in one `SendInput` too.
//! Each `VK_PACKET` press gives one `WM_CHAR`, winit builds the text of a press from
//! the `WM_CHAR`s that follow it, and a lone half of a pair is no text. Nothing on
//! this side can change that, so the public limits say it.
//!
//! That is why the unit of work below is a UTF-16 code unit rather than a
//! `char`: the API takes one `u16` per event, so anything above the basic plane
//! is two events and there is no way to make it one.

use crate::cadence::{Cadence, PROGRESS_INTERVAL};
use crate::confirm::{
    Hand, Held, Pressed, Step, TAKEN_WAIT, TARGET_WAIT, Waits, Watch, chord_steps, chords_acted,
    hand, press_confirmed, text_stopped,
};
use crate::escape::{ReservedEscape, SystemEscape};
use crate::send::still_in_front;
use crate::windows_keys::{chord_event, steps_for};
use crate::{
    Chord, Following, MODIFIER_RELEASE_WAIT, NavKey, SendError, SendOutcome, SendProgress,
    StopReason, WindowRef,
};
use core::sync::atomic::{AtomicBool, Ordering};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetFocus, GetKeyState, INPUT, SendInput, VIRTUAL_KEY, VK_CONTROL, VK_DELETE,
    VK_END, VK_HOME, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GUITHREADINFO, GetForegroundWindow, GetGUIThreadInfo, GetWindowThreadProcessId,
    IsHungAppWindow, MSG, PM_NOREMOVE, PeekMessageW,
};

/// The modifiers whose being held changes what every other key means.
const MODIFIERS: [(VIRTUAL_KEY, &str); 5] = [
    (VK_CONTROL, "Ctrl"),
    (VK_MENU, "Alt"),
    (VK_SHIFT, "Shift"),
    (VK_LWIN, "Win"),
    (VK_RWIN, "Win"),
];

fn held_modifier() -> Option<&'static str> {
    MODIFIERS
        .iter()
        .find_map(|(key, name)| is_down(*key).then_some(*name))
}

/// Whether `key` is down right now, for the system. The high bit says "down
/// right now". The low bit is history and is deliberately ignored.
fn is_down(key: VIRTUAL_KEY) -> bool {
    let state = unsafe { GetAsyncKeyState(i32::from(key)) };
    (state as u16) & 0x8000 != 0
}

/// Why the wait before the first key ended with a modifier still down.
enum NotReleased {
    /// Still held when the wait ran out.
    Held(&'static str),
    /// The caller asked the send to stop while it waited (R03).
    Halted,
}

/// Waits for every modifier to come up, for at most `MODIFIER_RELEASE_WAIT`,
/// and no longer than the caller lets the send go on.
fn wait_for_modifiers_released(halt: &AtomicBool) -> Result<(), NotReleased> {
    let deadline = std::time::Instant::now() + MODIFIER_RELEASE_WAIT;
    loop {
        let Some(key) = held_modifier() else {
            return Ok(());
        };
        if halt.load(Ordering::Relaxed) {
            return Err(NotReleased::Halted);
        }
        if std::time::Instant::now() >= deadline {
            return Err(NotReleased::Held(key));
        }
        std::thread::sleep(core::time::Duration::from_millis(10));
    }
}

fn virtual_key(key: NavKey) -> VIRTUAL_KEY {
    match key {
        NavKey::Home => VK_HOME,
        NavKey::End => VK_END,
        NavKey::Delete => VK_DELETE,
    }
}

/// One event to the system. True when it accepted it - which is not yet
/// "it arrived" (`confirm`).
fn send_one(event: INPUT) -> bool {
    let size = core::mem::size_of::<INPUT>() as i32;
    unsafe { SendInput(1, &event, size) == 1 }
}

/// Our thread joined to the input queue of the thread that holds the
/// keyboard focus, for as long as one send lasts (`D95`). Leaves on drop -
/// on every way out, a panic included - because a thread left joined would
/// share that application's keyboard state for the rest of our life.
struct Joined {
    ours: u32,
    theirs: u32,
}

impl Drop for Joined {
    fn drop(&mut self) {
        unsafe { AttachThreadInput(self.ours, self.theirs, 0) };
    }
}

/// Joins the queue that the keys will go to, or says why it cannot.
///
/// The queue is the one of the window HOLDING THE FOCUS, which need not be
/// the thread of the window in front. And joining is real only if, once
/// joined, `GetFocus` names a window: that is the system saying the keyboard
/// focus is in the queue we joined. Anything else - our own thread, a join
/// the system refuses, a focus held in another queue (applications framed by
/// another process), a window that loses keys while its queue is joined
/// (WPF, `queue_rules.rs`) - is `None`, and the send goes on unpaced and
/// says so.
fn join_focus(window: HWND) -> Option<Joined> {
    let focus = focus_in(window)?;
    // Asked before anything is joined: the join itself is what loses the
    // keys (`D182`, `OBS-249`).
    if !crate::queue_rules::window_joinable(focus) {
        return None;
    }
    let theirs = unsafe { GetWindowThreadProcessId(focus, core::ptr::null_mut()) };
    let ours = unsafe { GetCurrentThreadId() };
    if theirs == 0 || theirs == ours {
        // Our own queue would never show the keys taken - we do not take
        // them - so following it would wait for nothing.
        return None;
    }
    // A thread without a message queue cannot be joined, and asking for a
    // message gives it one. `PM_NOREMOVE` takes nothing out, and the
    // threads that send have no windows that a sent message could reach.
    let mut message = MSG::default();
    unsafe { PeekMessageW(&mut message, core::ptr::null_mut(), 0, 0, PM_NOREMOVE) };
    if unsafe { AttachThreadInput(ours, theirs, 1) } == 0 {
        return None;
    }
    let joined = Joined { ours, theirs };
    if unsafe { GetFocus() }.is_null() {
        return None;
    }
    Some(joined)
}

/// The window holding the keyboard focus in the thread of `window`, or
/// `window` itself when the system names none - `None` for a window whose
/// thread is gone.
fn focus_in(window: HWND) -> Option<HWND> {
    let mut process = 0u32;
    let front = unsafe { GetWindowThreadProcessId(window, &mut process) };
    if front == 0 {
        return None;
    }
    let mut info = GUITHREADINFO {
        cbSize: core::mem::size_of::<GUITHREADINFO>() as u32,
        ..GUITHREADINFO::default()
    };
    Some(
        if unsafe { GetGUIThreadInfo(front, &mut info) } != 0 && !info.hwndFocus.is_null() {
            info.hwndFocus
        } else {
            window
        },
    )
}

/// Whether the window in front is Notepad from the Store, which changes keys
/// it has taken while its spell check is on (`OBS-272`). Asked once per send,
/// before the first key, like the join - the program name first, and the
/// class of the focused window only for a program on the list.
fn notepad_spell_check(target: WindowRef, window: HWND) -> bool {
    let program = crate::program::program_name(target);
    focus_in(window)
        .is_some_and(|focus| crate::queue_rules::window_spell_checked(program.as_deref(), focus))
}

/// The system as `confirm` asks it, around the window that was in front
/// when the send began, with `Escape` held for as long as the send lasts and
/// the caller's flag to stop it (R03).
struct SystemWire<'a> {
    window: HWND,
    escape: ReservedEscape,
    halt: &'a AtomicBool,
}

impl crate::confirm::Wire<INPUT> for SystemWire<'_> {
    fn send(&mut self, event: INPUT) -> bool {
        send_one(event)
    }
    fn system_down(&mut self, key: u16) -> bool {
        is_down(key)
    }
    fn target_down(&mut self, key: u16) -> bool {
        // Joined, our synchronous state IS the focused queue's (`D95`).
        let state = unsafe { GetKeyState(i32::from(key)) };
        (state as u16) & 0x8000 != 0
    }
    fn hand(&mut self, shift_counts: bool) -> Hand {
        // The system's state, the one the next event meets: a key down when
        // `SendInput` takes our event is down for that event (`OBS-233`).
        let held = Held {
            ctrl: is_down(VK_CONTROL),
            alt: is_down(VK_MENU),
            shift: is_down(VK_SHIFT),
            win: is_down(VK_LWIN) || is_down(VK_RWIN),
        };
        hand(held, shift_counts)
    }
    fn watch(&mut self) -> Watch {
        // First: a person who pressed Escape asked for exactly this stop,
        // whatever else is true of the window by now.
        if self.escape.pressed() {
            Watch::Escape
        } else if self.halt.load(Ordering::Relaxed) {
            Watch::Halted
        } else if unsafe { GetForegroundWindow() } != self.window {
            Watch::Moved
        } else if unsafe { IsHungAppWindow(self.window) } != 0 {
            Watch::Hung
        } else {
            Watch::Steady
        }
    }
    fn pause(&mut self, how_long: core::time::Duration) {
        std::thread::sleep(how_long);
    }
}

/// The window in front, the queue joined to it if it could be, and the
/// waits that follow from that. One per send: `Escape` is given back and the
/// queue is left on drop - in that order, the fields' own.
struct Session<'a> {
    wire: SystemWire<'a>,
    joined: Option<Joined>,
}

impl<'a> Session<'a> {
    /// The session around `target`, or nothing when another window - or
    /// none - is in front by now (`D148`).
    fn begin(target: WindowRef, halt: &'a AtomicBool) -> Option<Self> {
        let window = unsafe { GetForegroundWindow() };
        if !still_in_front(target, window_ref(window)) {
            return None;
        }
        // Reserved on THIS thread, the one that asks it between events:
        // `WM_HOTKEY` goes to the thread that registered (`D96`).
        Some(Self {
            wire: SystemWire {
                window,
                escape: SystemEscape::reserve(),
                halt,
            },
            joined: join_focus(window),
        })
    }

    fn waits(&self) -> Waits {
        Waits {
            system: TAKEN_WAIT,
            target: self.joined.as_ref().map(|_| TARGET_WAIT),
            release: MODIFIER_RELEASE_WAIT,
        }
    }

    fn press(&mut self, steps: &[Step<INPUT>]) -> Pressed {
        let waits = self.waits();
        press_confirmed(steps, &mut self.wire, waits)
    }
}

pub fn send_chords(
    chords: &[Chord],
    target: WindowRef,
    halt: &AtomicBool,
) -> Result<usize, SendError> {
    if chords.is_empty() {
        return Ok(0);
    }
    let nothing_pressed = |reason| SendError::ChordsTruncated {
        chords_sent: 0,
        chords_expected: chords.len(),
        reason,
    };
    wait_for_modifiers_released(halt).map_err(|why| match why {
        NotReleased::Held(key) => SendError::ModifierHeld { key },
        NotReleased::Halted => nothing_pressed(StopReason::Halted),
    })?;
    let Some(mut session) = Session::begin(target, halt) else {
        // Not the window the clearing was meant for, or none: nothing to
        // press into, and nothing pressed.
        return Err(nothing_pressed(StopReason::FocusMoved));
    };
    // Each event alone, the next only once it is shown (`D94`) and, when the
    // focused queue could be joined, taken (`D95`). A chord that stopped is
    // reported in chords that ACTED, and nothing is pressed after it.
    for (index, chord) in chords.iter().enumerate() {
        let key = virtual_key(chord.key);
        let shift = chord.shift.then_some(VK_SHIFT);
        let steps = chord_steps(key, shift, chord_event);
        let pressed = session.press(&steps);
        if let Some(reason) = pressed.stop {
            // Unconfirmed on purpose: a key the system did not take is not
            // down, so its release is harmless - and one it took must not
            // stay down, least of all `Shift`.
            let _ = send_one(chord_event(key, true));
            if let Some(shift) = shift {
                let _ = send_one(chord_event(shift, true));
            }
            // A chord on its way (`pressed.in_flight`, `OBS-259`) is not
            // counted, and the sentences stay true: past zero they already
            // say the field may be half-cleared, and at zero only the first
            // chord can be on its way - `Home` of `line_clearing_recipe`,
            // which moves the caret and changes no text.
            return Err(SendError::ChordsTruncated {
                chords_sent: chords_acted(index, pressed.taken, shift.is_some()),
                chords_expected: chords.len(),
                reason,
            });
        }
    }
    Ok(chords.len())
}

/// Windows needs no permission to type: a window with higher privileges is
/// refused per window (`privilege.rs`), not for the program as a whole.
pub fn send_allowed() -> bool {
    true
}

/// The handle as the rest of the program compares it, or nothing for none.
fn window_ref(handle: HWND) -> Option<WindowRef> {
    if handle.is_null() {
        None
    } else {
        Some(WindowRef(handle as usize as u64))
    }
}

pub fn foreground_window() -> Option<WindowRef> {
    window_ref(unsafe { GetForegroundWindow() })
}

pub fn send_text(
    text: &str,
    target: WindowRef,
    halt: &AtomicBool,
    progress: &mut dyn FnMut(SendProgress),
) -> Result<SendOutcome, SendError> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let expected = units.len();
    if expected == 0 {
        // Nothing to send, so nothing to wait for: an empty value is a real
        // catalogue entry (`len-0`) and must not fail on a held key. Nothing
        // needed following, so nothing was sent unpaced either.
        return Ok(SendOutcome {
            units: 0,
            events: 0,
            following: Following::Application,
        });
    }
    let nothing_sent = |reason| SendError::Truncated {
        units_sent: 0,
        units_expected: expected,
        reason,
    };
    wait_for_modifiers_released(halt).map_err(|why| match why {
        NotReleased::Held(key) => SendError::ModifierHeld { key },
        NotReleased::Halted => nothing_sent(StopReason::Halted),
    })?;
    let Some(mut session) = Session::begin(target, halt) else {
        return Err(nothing_sent(StopReason::FocusMoved));
    };
    let following = if session.joined.is_none() {
        Following::System
    } else if notepad_spell_check(target, session.wire.window) {
        Following::NotepadSpellCheck
    } else {
        Following::Application
    };

    // One unit at a time, each event shown by the system (`D94`) and, when
    // the focused queue could be joined, taken by the application before
    // the next (`D95`) - so no two key-downs ever wait in its queue to be
    // combined into one (`OBS-158`). Not one buffer: a value may legitimately
    // be a million code points (`E026`). And not chunks: a chunk confirmed by
    // its last event hides a hole in its middle. Each unit is also where the
    // window in front is looked at (`W2`).
    let mut cadence = Cadence::starting(std::time::Instant::now(), PROGRESS_INTERVAL);
    for (index, unit) in units.iter().enumerate() {
        let steps = steps_for(*unit);
        let up = steps[1].event;
        let pressed = session.press(&steps);
        if let Some(reason) = pressed.stop {
            // Always, unconfirmed: a down that was not taken makes the
            // release harmless, and a down that WAS taken - a stop between
            // the two halves of a unit, which `Escape` makes common - must
            // not leave the key held for the system and the next send
            // (`D96` ⊕). In another window it is a release without a press.
            let _ = send_one(up);
            // Stop at the first unit not taken. Carrying on would send the
            // rest of the value into a field that just lost part of it.
            return Err(text_stopped(index, expected, pressed, reason));
        }
        // Between units, after this one was taken: the count is what the
        // application holds, never what is merely on its way.
        if cadence.due(std::time::Instant::now()) {
            progress(SendProgress {
                units_arrived: index + 1,
                units_total: expected,
            });
        }
    }

    Ok(SendOutcome {
        units: expected,
        events: expected * 2,
        following,
    })
}
