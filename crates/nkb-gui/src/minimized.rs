//! The palette minimized by the tester, and how it comes back by itself
//! (`UX-GUI-101`).
//!
//! The shortcuts work while the palette is minimized: a value is typed, and the
//! tester who sends one after another does not need to see it. Three things go
//! wrong then, and each brings the palette back:
//!
//! - the shortcut that collapses it, which would otherwise change a window
//!   nobody sees and read as a shortcut that does nothing (`live::presses`),
//! - a press that did not do what it was for, because the sentence that says why
//!   stands only in the palette (`View::comes_back`),
//! - the shortcuts no longer being held.
//!
//! A press that went through leaves it where the tester put it.
//!
//! # Without the keyboard
//!
//! The palette never takes the keyboard (`focus`), and coming back is no
//! exception: the tester is typing in the application under test, and the next
//! value goes to the window in front. The toolkit's own way back takes the front
//! on Windows and on X11, so the system is asked first and the toolkit only
//! where that did not do it (`KeptFocus::bring_back_for`).
//!
//! On Wayland the palette has no button that minimizes it (`own_frame`), and
//! winit cannot say whether a window of Wayland's own is minimized. There this
//! answers that nothing had to come back.
//!
//! # On its way back
//!
//! A window manager of X11 may move the real window while it draws the return,
//! and a room read on the way is the room of no place the palette stands at.
//! Measured 2026-12-22 under openbox at 1280 x 800
//! (`tools/sondy/linux/miejsce-i-powrot-palety-linux.py`): the top of the content
//! went 1302, 1164, 67 within some 150 ms, and the palette, fitted below the
//! screen, stayed cut to 276 of its 755 pixels. So on Linux the palette keeps
//! the room it had until the window has come to rest (`is_on_its_way`), and is
//! fitted then.

use std::time::Duration;

use nkb_adapters::KeptFocus;
use slint::ComponentHandle;
use slint::winit_030::WinitWindowAccessor;

use crate::{Palette, focus, room};

/// How long a window manager is given to put the palette back. Openbox takes
/// 150 ms, and a palette fitted a moment later than it could be only keeps the
/// room it had, which is right unless the screens changed meanwhile.
const AT_REST_AFTER: Duration = Duration::from_millis(400);

thread_local! {
    /// Runs while the palette is on its way back - on the MAIN thread, and one
    /// for the palette, so a second return starts it over.
    static ON_ITS_WAY: slint::Timer = slint::Timer::default();
}

/// Whether the window manager may still be moving the palette back to its
/// place, so that where it stands now says nothing.
#[must_use]
pub(crate) fn is_on_its_way() -> bool {
    ON_ITS_WAY.with(slint::Timer::running)
}

/// Keeps the room the palette has for `how_long`, and fits it then.
fn fit_at_rest(palette: &Palette, how_long: Duration) {
    let palette = palette.as_weak();
    ON_ITS_WAY.with(|clock| {
        clock.start(slint::TimerMode::SingleShot, how_long, move || {
            if let Some(palette) = palette.upgrade() {
                room::fit_palette(&palette);
            }
        });
    });
}

/// Whether the palette is minimized now, as the system says it.
#[must_use]
pub fn is_minimized(palette: &Palette) -> bool {
    palette
        .window()
        .with_winit_window(|window| window.is_minimized())
        .flatten()
        == Some(true)
}

/// Brings a minimized palette back to where it stood, and leaves the keyboard
/// with the window that has it. Whether it was minimized - a palette on the
/// screen already is left as it is.
///
/// On the MAIN thread.
pub fn bring_back(palette: &Palette) -> bool {
    if !is_minimized(palette) {
        return false;
    }
    let window = palette.window();
    let by_toolkit = || {
        let _ = window.with_winit_window(|window| window.set_minimized(false));
    };
    // A failure here is the palette in front, which the next press answers by
    // itself: it refuses to type into a window of ours and says so.
    let _ = KeptFocus::remember().bring_back_for(focus::window_handle(window), by_toolkit);
    // On Windows winit remembers by itself that the window was minimized, and
    // writes no style of a window it takes for minimized. Asked for the state
    // the window has already, it only corrects that (winit 0.30.13,
    // `set_minimized`).
    if cfg!(windows) {
        by_toolkit();
    }
    // The screens may have changed while it was minimized.
    if cfg!(target_os = "linux") {
        fit_at_rest(palette, AT_REST_AFTER);
    } else {
        room::fit_palette(palette);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::test_kit::a_palette;

    /// A sentence that comes with the return, or a move the window manager
    /// reports on the way, asks for a fit - and gets none until the window is at
    /// rest. No window stands anywhere here, so a fit that goes through answers
    /// zero, "not known".
    #[test]
    fn a_palette_on_its_way_back_keeps_its_room_and_is_fitted_at_rest() {
        let palette = a_palette();
        let room_is = |expected: f32| (palette.get_room() - expected).abs() < f32::EPSILON;
        palette.set_room(500.0);

        fit_at_rest(&palette, Duration::from_millis(30));
        assert!(is_on_its_way());
        room::fit_palette(&palette);
        assert!(room_is(500.0), "fitted on its way: {}", palette.get_room());

        std::thread::sleep(Duration::from_millis(60));
        slint::platform::update_timers_and_animations();
        assert!(!is_on_its_way());
        assert!(room_is(0.0), "not fitted at rest: {}", palette.get_room());
    }
}
