//! What the windows of the program know of each other: where the small one
//! stands, which of them has the keyboard, and who makes way for a value.
//!
//! # Left, as the system says it
//!
//! 🔴 Measured, not read (`OBS-268`, `tools/sondy/linux/okno-wartosci-x11.py`,
//! 2026-11-18, Xorg with openbox, winit 0.30.13). The toolkit's report that a
//! window went inactive is not always the keyboard moving away. On X11 a
//! global shortcut is a grab of the keyboard, and its start and end reach the
//! window holding the focus as a focus out and a focus in, which winit passes
//! on without saying they came from a grab. The main window can open while
//! its shortcut is still held - some 65 ms after the key went down - and then
//! the tester letting go of the shortcut was the window "left", with the focus
//! of the server never leaving it. So a window asks the system, at the report,
//! whether the tester really went elsewhere: `has_left`. Where the system is
//! not asked, they did.
//!
//! # Out of the way of a value
//!
//! A press that types a value is meant for the field the tester works in. With
//! a window of ours holding the keyboard it went into that window instead: on
//! X11 the search of the main window took it, and the palette counted it as sent
//! (`OBS-269`). So a window that holds the keyboard first gives it back to the
//! field it came from, and the value goes there: [`make_way`]. Every hand-back
//! reads the system until the field's window is in front, so the value does not
//! overtake it. The start page is the exception: its box is where the first value
//! is meant to go, so there the keyboard goes into the box. And while the system's
//! window for choosing a folder stands, the tester is choosing there - nothing
//! moves under them, and the press sends nothing and says why.

use std::cell::RefCell;
use std::rc::Rc;

use nkb_core::screens::Rect;
use slint::ComponentHandle;
use slint::winit_030::WinitWindowAccessor;

/// The room between the palette and the window that stands beside it, in logical
/// pixels - the space between two sections of a window (`Tokens.space-2`), so
/// the two read as two windows and not as one.
pub(crate) const GAP: f32 = 8.0;

thread_local! {
    /// The palette the main window stands beside, on the main thread, where
    /// every window lives. Named once at start (`main.rs`).
    static PALETTE: RefCell<Option<slint::Weak<crate::Palette>>> = const { RefCell::new(None) };

    /// The windows a press that types a value has make way, in the order
    /// [`make_way`] asks them. Named once at start (`main.rs`).
    static IN_THE_WAY: RefCell<Vec<Rc<dyn InTheWay>>> = const { RefCell::new(Vec::new()) };
}

/// Names the palette the main window opens beside.
pub fn open_beside(palette: &crate::Palette) {
    PALETTE.with(|named| *named.borrow_mut() = Some(palette.as_weak()));
}

/// The palette, for the main window to stand beside.
pub(crate) fn small_window() -> Option<crate::Palette> {
    PALETTE.with(|named| named.borrow().as_ref().and_then(slint::Weak::upgrade))
}

/// The part of the screen `anchor` stands on that windows may use, where the
/// system says it, so that a window pushed down stays above the taskbar
/// (`D190`) - else the whole of the screen.
pub(crate) fn screen_of(anchor: &slint::Window) -> Option<Rect> {
    crate::room::work_area_of(anchor).or_else(|| {
        anchor
            .with_winit_window(|window| window.current_monitor())
            .flatten()
            .map(|monitor| {
                let (corner, extent) = (monitor.position(), monitor.size());
                Rect {
                    x: corner.x,
                    y: corner.y,
                    width: extent.width,
                    height: extent.height,
                }
            })
    })
}

/// A window's size with its frame, in physical pixels - its inner size where
/// winit does not back it or cannot say (`room::content_and_frame`).
pub(crate) fn outer_size(window: &slint::Window) -> (u32, u32) {
    crate::room::content_and_frame(window).map_or_else(
        || (window.size().width, window.size().height),
        |(content, frame)| {
            (
                content.0.saturating_add(frame.0),
                content.1.saturating_add(frame.1),
            )
        },
    )
}

/// Brings a window a person asked for, and the keyboard, in front.
///
/// On macOS every window of the palette is created not active, so that the
/// palette itself does not take the front (`focus::select_backend`), and a window
/// that is meant to take it has to be asked. Through winit's own call, which
/// activates the application and makes the window the key one: measured, the three
/// letters typed after it reached the window, where `SetFrontProcess` alone left
/// the keyboard with the application that had it (`nkb-sys`, `macos/window.rs`).
/// Elsewhere the window manager does it on show, and the caller's `LentFocus`
/// makes sure. Needs the event loop to be running, which every opening is.
#[cfg(target_os = "macos")]
pub(crate) fn take_the_front(window: &slint::Window) {
    let _ = window.with_winit_window(|window| window.focus_window());
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn take_the_front(_window: &slint::Window) {}

/// Whether the tester left `window`, which the toolkit has just reported
/// inactive: unless the system says the window holds the keyboard still (the
/// module header, "Left, as the system says it").
///
/// Asked at the report, not later: by the time the report arrives, a manager
/// that gave the keyboard to another window has moved the server's focus
/// already, and a grab never moved it.
pub(crate) fn has_left(window: &slint::Window) -> bool {
    nkb_adapters::holds_keyboard(crate::focus::window_handle(window)) != Some(true)
}

/// Where the keyboard is, as a window finds it when a press that types a value
/// comes (the module header, "Out of the way of a value").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtASend {
    /// Not open.
    Closed,
    /// Open with the keyboard in it, as far as the window knows: the value
    /// would go into it.
    Holds,
    /// Open with the keyboard in it, on a page that has a box for the value.
    Takes,
    /// Open, and the tester went to another window, where the value goes.
    Away,
    /// The system's window for choosing a folder stands over it, and the tester
    /// is choosing there.
    Choosing,
}

/// A window of ours, as a press that types a value finds it.
pub trait InTheWay {
    /// Where the keyboard is, as this window knows it now.
    fn at_a_send(&self) -> AtASend;
    /// Lets the keyboard go back to the field it came from, or to the box where the
    /// window has one for the value. Whether it went there: a window that does not
    /// know the field any more keeps the keyboard and says no.
    fn stand_aside(&self) -> bool;
}

/// What making way for a press that types a value came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MadeWay {
    /// No window of ours held the keyboard, or the one that did has a box for the
    /// value: the press goes on.
    Clear,
    /// A window of ours held the keyboard and gave it back just now: the press goes
    /// on, once the system says what has the keyboard instead.
    GaveBack,
    /// The system's window for choosing a folder stands. Nothing moved, and the
    /// press sends nothing.
    Choosing,
    /// The keyboard is in a window of ours that a person came to by themselves,
    /// so nobody knows which field they mean. The press sends nothing
    /// (`D231`).
    FieldNotKnown,
    /// The main thread did not answer in time. The press sends nothing, so a
    /// value cannot go into a window of ours that is still there.
    NoAnswer,
}

/// Has every window that holds the keyboard stand aside, in the order given -
/// unless the tester is choosing a folder, when nothing moves.
///
/// Each window is asked when its turn comes, not all of them first: one that
/// gives the keyboard back may give it to another of ours.
pub fn make_way(windows: &[&dyn InTheWay]) -> MadeWay {
    if windows
        .iter()
        .any(|window| window.at_a_send() == AtASend::Choosing)
    {
        return MadeWay::Choosing;
    }
    let mut way = MadeWay::Clear;
    for window in windows {
        let at = window.at_a_send();
        if matches!(at, AtASend::Holds | AtASend::Takes) {
            if !window.stand_aside() {
                return MadeWay::FieldNotKnown;
            }
            if at == AtASend::Holds {
                way = MadeWay::GaveBack;
            }
        }
    }
    way
}

/// Names the windows a press that types a value has make way, in the order they
/// are asked: one that takes the keyboard from another before that one.
pub fn in_the_way_of_a_value(windows: Vec<Rc<dyn InTheWay>>) {
    IN_THE_WAY.with(|named| *named.borrow_mut() = windows);
}

/// Whether a window of ours holds the keyboard now, as far as it knows. Asked
/// by a window about to take it: the keyboard goes back there afterwards, and
/// no value is ever typed there.
pub(crate) fn ours_hold() -> bool {
    let windows = IN_THE_WAY.with(|named| named.borrow().clone());
    windows
        .iter()
        .any(|window| matches!(window.at_a_send(), AtASend::Holds | AtASend::Takes))
}

/// [`make_way`] over the windows named at start. On the main thread, where
/// they live - the worker asks for it through the event loop.
#[must_use]
pub fn make_way_now() -> MadeWay {
    // A copy of the list, so a window that closes is not asked while the list
    // is borrowed.
    let windows = IN_THE_WAY.with(|named| named.borrow().clone());
    let windows: Vec<&dyn InTheWay> = windows.iter().map(|window| &**window).collect();
    make_way(&windows)
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use std::cell::Cell;

    use super::*;

    /// A window as a press that types a value finds it, with a count of its
    /// closings - and the one that the keyboard goes to from it, when that is
    /// another of ours.
    struct Standing {
        at: Cell<AtASend>,
        closed: Cell<u32>,
        behind: Option<Rc<Standing>>,
        knows_the_field: bool,
    }

    impl Standing {
        fn new(at: AtASend) -> Rc<Self> {
            Rc::new(Self {
                at: Cell::new(at),
                closed: Cell::new(0),
                behind: None,
                knows_the_field: true,
            })
        }
    }

    impl InTheWay for Standing {
        fn at_a_send(&self) -> AtASend {
            self.at.get()
        }
        fn stand_aside(&self) -> bool {
            if !self.knows_the_field {
                return false;
            }
            self.closed.set(self.closed.get() + 1);
            self.at.set(AtASend::Closed);
            if let Some(behind) = &self.behind {
                behind.at.set(AtASend::Holds);
            }
            true
        }
    }

    /// Every window with the keyboard closes, once. One the tester left for
    /// another window stays, and so does one that is not open.
    #[test]
    fn a_press_that_types_closes_each_window_with_the_keyboard_and_no_other() {
        let holds = Standing::new(AtASend::Holds);
        let away = Standing::new(AtASend::Away);
        let shut = Standing::new(AtASend::Closed);
        let also = Standing::new(AtASend::Holds);
        let windows: [&dyn InTheWay; 4] = [&*holds, &*away, &*shut, &*also];
        assert_eq!(make_way(&windows), MadeWay::GaveBack);
        assert_eq!(
            [
                holds.closed.get(),
                away.closed.get(),
                shut.closed.get(),
                also.closed.get()
            ],
            [1, 0, 0, 1]
        );
        assert_eq!(
            away.at.get(),
            AtASend::Away,
            "a window that is in nobody's way stays"
        );
        // With none of ours in the way there is no field to wait for.
        assert_eq!(make_way(&windows), MadeWay::Clear);
    }

    /// While the system's folder window stands, the tester is choosing: no
    /// window closes under them, the ones before it included.
    #[test]
    fn nothing_closes_while_a_folder_is_being_chosen() {
        let holds = Standing::new(AtASend::Holds);
        let choosing = Standing::new(AtASend::Choosing);
        let windows: [&dyn InTheWay; 2] = [&*holds, &*choosing];
        assert_eq!(make_way(&windows), MadeWay::Choosing);
        assert_eq!(holds.closed.get(), 0);
    }

    /// A window is asked when its turn comes: the main window behind the folders
    /// one has the keyboard once that one closed, and stands aside after it. One
    /// that does not know the field keeps it, and nothing is typed.
    #[test]
    fn the_window_behind_the_first_is_asked_after_it_and_may_refuse() {
        for knows_the_field in [true, false] {
            let main = Rc::new(Standing {
                at: Cell::new(AtASend::Away),
                closed: Cell::new(0),
                behind: None,
                knows_the_field,
            });
            let folders = Rc::new(Standing {
                at: Cell::new(AtASend::Holds),
                closed: Cell::new(0),
                behind: Some(Rc::clone(&main)),
                knows_the_field: true,
            });
            let windows: [&dyn InTheWay; 2] = [&*folders, &*main];
            let (made, stood) = if knows_the_field {
                (MadeWay::GaveBack, 1)
            } else {
                (MadeWay::FieldNotKnown, 0)
            };
            assert_eq!(make_way(&windows), made);
            assert_eq!((folders.closed.get(), main.closed.get()), (1, stood));
        }
    }
}
