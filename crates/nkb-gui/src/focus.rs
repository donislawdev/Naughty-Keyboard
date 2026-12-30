//! Making the palette refuse the keyboard focus, once there is a window to ask.
//!
//! # Why this is a poll and not a line after `show()`
//!
//! Slint hands out a window handle only after the window manager has created the
//! window, which its own documentation places at "typically after at least one
//! iteration of the event loop following a call to `show()`". Measured
//! 2026-09-22 with `tools/sonda-ognisko` on Windows 11, that is **258 to 489 ms**
//! after the first ask, and the first timer tick does not even run before then.
//! A fixed delay would therefore be a guess dressed as a number, and a guess that
//! is too short fails silently: `refuse_for` would be handed nothing.
//!
//! So this asks repeatedly, acts the moment the handle exists, and gives up
//! loudly after [`HANDLE_WAIT`].
//!
//! # What runs where
//!
//! All of it on the MAIN thread. The window belongs to Slint and a `Weak` is the
//! only handle that may cross a thread boundary, so the worker in `live` cannot
//! do this and does not try. The two threads meet at [`Standing`], which is a
//! sentence rather than a state: the worker rebuilds the message band on every
//! view, so a sentence produced here has to be somewhere the worker will read it
//! again.
//!
//! # macOS: no flag on the window, so the process and the window are set before
//! they exist, and a click is answered
//!
//! `macos/window.rs` in `nkb-sys` has the measurements. `select_backend` sets
//! the three things that together keep the palette from taking the front at
//! start, and `hand_back_on_press` answers the click, which takes the front all
//! the same, by putting the application that had it back in front within a tenth
//! of a second.
//!
//! On Windows `select_backend` sets nothing about the focus. It is here because
//! the backend is selected here on every system, and there it only gives every
//! window the theme of its title bar (`title_bar`).
//!
//! # macOS: the palette in the space of an application in full screen
//!
//! The same poll lets the palette's window stand in the space of an application
//! in full screen, once there is a window to let (`nkb-sys`, `spaces.rs`). Without
//! it the shortcut was heard and the value arrived, and the tester saw nothing
//! (`OBS-193`).
//!
//! # What this does NOT do
//!
//! It does not keep watch. The flag and the hand-back happen once, and measured
//! in the same probe they survive both the hand-back and later writes to the
//! window's properties. A palette that re-checked every second would be spending
//! a timer on an answer that does not change.

use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use nkb_adapters::i18n::{self, Environment};
use nkb_adapters::{FocusError, KeptFocus};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::Palette;
use crate::callbacks::on;

/// How long the window manager is given to produce a window handle.
///
/// Six times the slowest measurement on this machine. Generous on purpose: the
/// cost of waiting is that the palette holds the focus a moment longer, and the
/// cost of giving up early is a sentence that blames the environment for our own
/// impatience.
pub const HANDLE_WAIT: Duration = Duration::from_secs(3);

/// How often the handle is asked for.
///
/// One screen frame at 60 Hz. Short enough that nothing perceptible is added to
/// the 258 ms the handle costs anyway, long enough that the poll is not a spin.
pub(crate) const POLL: Duration = Duration::from_millis(16);

/// How long, after the palette refused the focus, it is handed back again when the
/// palette has taken it once more. Only where the toolkit's own request to be activated
/// is known to arrive after the handle does, which is X11 (`nkb-sys`, `linux/window.rs`):
/// measured on `openbox` the palette was made active 10 to 40 ms after the properties
/// were set, three times of three. The measurements of the other systems do not show it.
const SETTLE: Duration = if cfg!(target_os = "linux") {
    Duration::from_millis(600)
} else {
    Duration::ZERO
};

/// A sentence that stays true for the rest of the run, shared with the worker.
///
/// `None` while nothing is wrong, which is the ordinary case and costs a lock
/// per view. Not a channel: a channel delivers once, and this has to be readable
/// again every time the worker rebuilds the message band.
pub type Standing = Arc<Mutex<Option<String>>>;

/// A fresh, empty standing message.
#[must_use]
pub fn standing() -> Standing {
    Arc::new(Mutex::new(None))
}

/// Reads the standing sentence, if there is one.
///
/// A poisoned lock answers `None` rather than panicking. The alternative is a
/// crash in front of a tester over a message ABOUT something having gone wrong,
/// which trades a small failure for the largest one.
#[must_use]
pub fn standing_line(standing: &Standing) -> Option<String> {
    standing.lock().ok().and_then(|held| held.clone())
}

/// Starts the poll. Returns immediately. The work happens on the event loop.
///
/// Call it before `run()`: work handed to the loop beforehand is delivered once
/// the loop starts, measured in `tools/sonda-petla` (`slint.md` 1.9).
pub fn refuse_focus(palette: &Palette, kept: KeptFocus, standing: &Standing) {
    keep_aside(palette, kept, said_in(palette, standing));
}

/// [`refuse_focus`] for any window of ours that never takes the keyboard. `failed`
/// says it when the window may have.
pub(crate) fn keep_aside<W: ComponentHandle + 'static>(
    window: &W,
    kept: KeptFocus,
    failed: impl Fn(String) + 'static,
) {
    let weak = window.as_weak();
    let started = Instant::now();
    // The moment the focus was refused, and the handle, once there is one: from then on
    // the timer hands the focus back for `SETTLE` more.
    let mut settling: Option<(Instant, Option<u64>)> = None;
    // One look, and whether it was the last one.
    let mut look = move || {
        let Some(window) = weak.upgrade() else {
            return true;
        };
        if let Some((since, handle)) = settling {
            let over = since.elapsed() >= SETTLE;
            // An answer is wanted only at the end: while the toolkit's request may still
            // be on its way, "the palette holds the focus" is not yet a failure.
            let answer = kept.hand_back_for(handle);
            if !over {
                return false;
            }
            if let Err(error) = answer {
                failed(not_refused(&error));
            }
            return true;
        }
        let handle = window_handle(window.window());
        if handle.is_none() && started.elapsed() < HANDLE_WAIT {
            return false;
        }
        let outcome = kept.refuse_for(handle);
        if outcome.is_ok() && handle.is_some() && !SETTLE.is_zero() {
            settling = Some((Instant::now(), handle));
            return false;
        }
        if let Err(error) = outcome {
            failed(not_refused(&error));
        }
        #[cfg(target_os = "macos")]
        if handle.is_some()
            && let Err(error) = nkb_adapters::stand_over_full_screen()
        {
            failed(i18n::environment(
                Environment::NotOverFullScreen,
                &i18n::spaces_reason(&error),
            ));
        }
        true
    };
    // At once where the window has its handle by now: the main window may be going as
    // this one comes, and the system then gives the keyboard to the next window that
    // takes one.
    if look() {
        return;
    }
    // Dropping a timer cancels it. This one lives in its own callback, which stops
    // it.
    let timer = Rc::new(slint::Timer::default());
    let itself = Rc::clone(&timer);
    timer.start(slint::TimerMode::Repeated, POLL, move || {
        if look() {
            itself.stop();
        }
    });
}

fn not_refused(error: &FocusError) -> String {
    i18n::environment(Environment::FocusNotRefused, &i18n::focus_reason(error))
}

/// What says a sentence in the palette, now and in every later view.
pub(crate) fn said_in(palette: &Palette, standing: &Standing) -> impl Fn(String) + 'static {
    let palette = palette.as_weak();
    let standing = Arc::clone(standing);
    move |line| {
        if let Some(palette) = palette.upgrade() {
            say(&palette, &standing, &line);
        }
    }
}

/// Runs `then` with the handle of a window that has just been shown: at once,
/// or as soon as the window manager has made one, asked every [`POLL`]. After
/// [`HANDLE_WAIT`] it runs with none, for `then` to say so. A window closed
/// meanwhile ends the wait, and nothing runs.
///
/// The handle comes a moment after `show()` - 15 to 17 ms for a window
/// in the probe, 258 to 489 ms for the palette at start.
pub(crate) fn with_handle<T: 'static>(
    view: &Rc<T>,
    window: fn(&T) -> &slint::Window,
    is_open: fn(&T) -> bool,
    then: fn(&T, Option<u64>),
) {
    look_for_handle(view, window, is_open, then, Instant::now());
}

fn look_for_handle<T: 'static>(
    view: &Rc<T>,
    window: fn(&T) -> &slint::Window,
    is_open: fn(&T) -> bool,
    then: fn(&T, Option<u64>),
    started: Instant,
) {
    let handle = window_handle(window(view));
    if handle.is_some() || started.elapsed() >= HANDLE_WAIT {
        then(view, handle);
        return;
    }
    slint::Timer::single_shot(
        POLL,
        on(view, move |view| {
            if is_open(view) {
                look_for_handle(view, window, is_open, then, started);
            }
        }),
    );
}

/// A window's own handle, if the window manager has made one - the palette's
/// here, the main window's in `main_window`.
///
/// A number rather than a type: it is what the adapter takes, and it is all this
/// layer knows. On Windows it is the `HWND`. On macOS it is the process, because
/// that is the unit the system's front application is told in and nothing is done
/// to a single window there (`nkb-sys`, `macos/window.rs`). On X11 it is the id of
/// the window, which the toolkit gives as an Xlib or an XCB handle depending on how
/// the connection was made. Anything else (Wayland) answers `None`, and the adapter
/// says in words that there is no route.
pub(crate) fn window_handle(window: &slint::Window) -> Option<u64> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let window = window.window_handle();
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get() as u64),
        RawWindowHandle::AppKit(_) => Some(u64::from(std::process::id())),
        RawWindowHandle::Xlib(handle) => Some(xlib_id(handle.window)),
        RawWindowHandle::Xcb(handle) => Some(u64::from(handle.window.get())),
        _ => None,
    }
}

/// An Xlib window id as the number the adapters take. `c_ulong` is 64 bits on a 64 bit
/// system, where it is a plain `u64` and clippy sees a cast of a type to itself, and 32 on
/// a 32 bit one, where the cast widens. One cast serves both.
#[allow(
    clippy::unnecessary_cast,
    reason = "c_ulong is u64 on 64 bit systems and u32 on 32 bit ones"
)]
fn xlib_id(window: core::ffi::c_ulong) -> u64 {
    window as u64
}

/// The windowing backend with the renderer the product ships (`D229`). Named on
/// every system, so what is selected does not depend on the environment the
/// program was started in.
fn drawn_by_the_processor() -> slint::BackendSelector {
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name("software".into())
}

/// Selects the windowing backend with the three settings that keep the palette
/// from taking the front at start - the accessory activation policy, no
/// `activateIgnoringOtherApps` from winit, and windows created not active.
/// Measured: all three together held the front in 17 runs of 17, and with any
/// of them left out the palette took it in 5 runs of 5.
///
/// 🔴 Before the first window of the process. Windows made later get the same
/// attributes, so a window opened on request takes the front itself, through
/// `on_request::take_the_front`. Every window is also made with the theme of its
/// title bar (`title_bar`).
///
/// # Errors
///
/// The toolkit's own, when no backend can be selected.
#[cfg(target_os = "macos")]
pub fn select_backend() -> Result<(), slint::PlatformError> {
    use slint::winit_030::EventLoopBuilder;
    use slint::winit_030::winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
    let mut builder: EventLoopBuilder =
        slint::winit_030::winit::event_loop::EventLoop::with_user_event();
    builder
        .with_activation_policy(ActivationPolicy::Accessory)
        .with_activate_ignoring_other_apps(false);
    drawn_by_the_processor()
        .with_winit_event_loop_builder(builder)
        .with_winit_window_attributes_hook(|attributes| {
            attributes
                .with_active(false)
                .with_theme(crate::title_bar::of_the_next())
        })
        .select()
}

/// Selects the windowing backend so that every window is made with the theme of
/// its title bar (`title_bar`, `OBS-263`). Given at the making, winit
/// keeps it when the system's settings change, where a theme set later would be
/// asked of the system again at the next change.
///
/// And so that a window that stays aside (`made_aside`) is shown without being
/// activated. It refuses the keyboard as soon as it has a handle, and what was
/// typed before that moment would go to it.
///
/// 🔴 Before the first window of the process.
///
/// # Errors
///
/// The toolkit's own, when no backend can be selected.
#[cfg(windows)]
pub fn select_backend() -> Result<(), slint::PlatformError> {
    drawn_by_the_processor()
        .with_winit_window_attributes_hook(|attributes| {
            attributes
                .with_active(!NEXT_STAYS_ASIDE.replace(false))
                .with_theme(crate::title_bar::of_the_next())
        })
        .select()
}

/// Selects the windowing backend, on a Wayland session so that the palette can be kept
/// from taking the keyboard, and answers whether it did that - which is also whether the
/// palette has to draw a frame of its own (`own_frame`, `D145` point 38).
///
/// On GNOME a click on a window of Wayland always gives it the keyboard, and the field
/// under test would lose it. The palette is made a client of XWayland instead, as a
/// window of the notification type, which mutter does not give the keyboard to when it
/// also holds the hint that it takes no input (`nkb-sys`, `linux_window_rules.rs`). Winit
/// prefers Wayland whenever the session names one, so XWayland is asked for.
///
/// 🔴 The type is given when the window is MADE, through the attributes of its creation,
/// and only to a window that stays aside (`made_aside`): the windows opened on request take
/// the keyboard on purpose and stay normal windows with a frame of the system's. Before
/// the first window of the process.
///
/// Where the windows do not stand on XWayland the backend gets no setting of its own
/// and the answer is `false`.
///
/// # Errors
///
/// The toolkit's own, when no backend can be selected.
#[cfg(target_os = "linux")]
pub fn select_backend() -> Result<bool, slint::PlatformError> {
    use slint::winit_030::EventLoopBuilder;
    use slint::winit_030::winit::platform::x11::{
        EventLoopBuilderExtX11, WindowAttributesExtX11, WindowType,
    };
    if !KeptFocus::on_xwayland() {
        drawn_by_the_processor().select()?;
        return Ok(false);
    }
    let mut builder: EventLoopBuilder =
        slint::winit_030::winit::event_loop::EventLoop::with_user_event();
    builder.with_x11();
    drawn_by_the_processor()
        .with_winit_event_loop_builder(builder)
        .with_winit_window_attributes_hook(|attributes| {
            if NEXT_STAYS_ASIDE.replace(false) {
                attributes
                    .with_decorations(false)
                    .with_x11_window_type(vec![WindowType::Notification])
            } else {
                attributes
            }
        })
        .select()?;
    Ok(true)
}

#[cfg(any(windows, target_os = "linux"))]
thread_local! {
    /// Whether the window being made is one that never takes the keyboard. The toolkit
    /// calls the hook above for every window it makes, before it has said which one, so
    /// [`made_aside`] says so first.
    static NEXT_STAYS_ASIDE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Makes a window that never takes the keyboard - the palette, and the one that asks
/// for support. On Windows it is shown without being activated, on Linux it is the
/// notification `select_backend` makes of it where there is one to make, and on macOS
/// every window is made so. It refuses the keyboard once it is there (`keep_aside`).
///
/// # Errors
///
/// The toolkit's own, when the window cannot be made.
pub fn made_aside<W>(
    make: impl FnOnce() -> Result<W, slint::PlatformError>,
) -> Result<W, slint::PlatformError> {
    #[cfg(any(windows, target_os = "linux"))]
    NEXT_STAYS_ASIDE.set(true);
    let made = make();
    #[cfg(any(windows, target_os = "linux"))]
    NEXT_STAYS_ASIDE.set(false);
    made
}

/// How often the front is looked at after a press, and how long a press is waited
/// for. The activation was seen 47 to 61 ms after the press (5 runs of 5).
#[cfg(target_os = "macos")]
const PRESS_POLL: Duration = Duration::from_millis(5);
#[cfg(target_os = "macos")]
const PRESS_WAIT: Duration = Duration::from_millis(400);

/// Answers a click on the palette, or on another window that stays aside: it takes
/// the front a moment after the press,
/// and this gives it back to the application that held it at the press.
///
/// "Who held it" is read IN the press event - the application was still in front
/// there in 3 runs of 3 - and the give-back waits for the front to be ours, 5 ms
/// at a time, for at most [`PRESS_WAIT`]. A press that never took the front gives
/// nothing back.
///
/// Call it after the window is shown, once. `failed` says it when the front could
/// not be given back, the way a start that could not refuse it does.
#[cfg(target_os = "macos")]
pub(crate) fn hand_back_on_press<W: ComponentHandle + 'static>(
    window: &W,
    failed: impl Fn(String) + 'static,
) {
    use slint::winit_030::winit::event::{ElementState, WindowEvent};
    use slint::winit_030::{EventResult, WinitWindowAccessor};
    let weak = window.as_weak();
    let failed = Rc::new(failed);
    let timer = Rc::new(slint::Timer::default());
    // The application to go back to. A second press before the first is answered
    // finds the palette in front, and what it remembers then is the palette, so
    // it is only taken while the palette is NOT in front.
    let pending = Rc::new(std::cell::Cell::new(None::<KeptFocus>));
    window.window().on_winit_window_event(move |window, event| {
        if let WindowEvent::MouseInput {
            state: ElementState::Pressed,
            ..
        } = event
        {
            if !KeptFocus::is_in_front(window_handle(window)) {
                pending.set(Some(KeptFocus::remember()));
            }
            let started = Instant::now();
            let (weak, failed) = (weak.clone(), Rc::clone(&failed));
            let (itself, pending) = (Rc::downgrade(&timer), Rc::clone(&pending));
            timer.start(slint::TimerMode::Repeated, PRESS_POLL, move || {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let handle = window_handle(window.window());
                let ours = KeptFocus::is_in_front(handle);
                if !ours && started.elapsed() < PRESS_WAIT {
                    return;
                }
                if let Some(timer) = itself.upgrade() {
                    timer.stop();
                }
                if ours
                    && let Some(kept) = pending.take()
                    && let Err(error) = kept.refuse_for(handle)
                {
                    failed(not_refused(&error));
                }
            });
        }
        EventResult::Propagate
    });
}

/// Puts `line` in front of the tester now, and keeps it for later views.
///
/// Both halves are needed and neither is enough. The worker rebuilds the message
/// band from scratch on every view, so writing only to the window would lose the
/// sentence at the first shortcut. And the worker may be waiting on a press that
/// never comes, so writing only to [`Standing`] would leave the tester with a
/// palette that looks fine.
pub(crate) fn say(palette: &Palette, standing: &Standing, line: &str) {
    if let Ok(mut held) = standing.lock() {
        *held = Some(line.to_owned());
    }
    let mut lines = vec![SharedString::from(line)];
    lines.extend(palette.get_messages().iter());
    palette.set_messages(ModelRc::new(VecModel::from(lines)));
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
    fn a_standing_line_starts_empty_and_holds_what_it_was_given() {
        let standing = standing();
        assert_eq!(standing_line(&standing), None);
        *standing.lock().expect("a fresh lock is not poisoned") = Some(String::from("x"));
        assert_eq!(standing_line(&standing), Some(String::from("x")));
    }

    #[test]
    fn a_poisoned_lock_answers_nothing_rather_than_bringing_the_palette_down() {
        // The sentence this carries is ABOUT something having gone wrong, so a
        // panic here would replace a small failure with the largest one.
        let standing = standing();
        // 🔴 The value goes in BEFORE the poisoning, and that is what makes this
        // test able to fail. With an empty slot, an implementation that reached
        // past the poison with `into_inner` would answer `None` as well, and the
        // two would be indistinguishable.
        *standing.lock().expect("a fresh lock is not poisoned") = Some(String::from("kept"));
        let held = Arc::clone(&standing);
        let _ = std::thread::spawn(move || {
            let _guard = held.lock().expect("first lock");
            panic!("poisoning on purpose");
        })
        .join();
        assert!(standing.lock().is_err(), "the lock must really be poisoned");
        assert_eq!(standing_line(&standing), None);
    }

    /// The wait is longer than every measurement, and by a margin that is
    /// stated rather than felt.
    #[test]
    fn the_handle_wait_leaves_room_over_the_slowest_measurement() {
        // 489 ms is the slowest handle seen by `tools/sonda-ognisko` on this
        // machine. A wait that crept below it would start blaming the
        // environment for our own impatience.
        assert!(HANDLE_WAIT >= Duration::from_millis(489) * 6);
        assert!(POLL < Duration::from_millis(100), "a poll, not a nap");
    }
}
