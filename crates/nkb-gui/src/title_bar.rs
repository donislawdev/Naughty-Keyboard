//! The title bar the system draws over the windows: dark or light, as they are.
//!
//! A window has the colours of its theme, but the bar above it is the system's, and
//! the system knows two: a dark one and a light one. Left without a word, winit 0.30
//! asks Windows whether applications should be dark through an undocumented call that
//! answers no to a process that has not asked for dark itself (measured 2026-11-18 on
//! Windows 11 build 26300 with dark applications on, `slint.md` 2.95), and the bar
//! came out white over a dark window (`OBS-263`). So every window is told: light where
//! its theme is light, and dark everywhere else, whatever the system's choice.
//!
//! It is told as the window is made ([`made_for`]), because winit asks the system
//! again at every change of its settings about a window made without a theme. A theme
//! chosen while the window is open is passed on then ([`follow`]).
//!
//! Under high contrast on Windows the bar is left to the system, which draws it
//! in the colours of the contrast theme - there the system's colours are the
//! point (`D48`). The theme is asked as each window is made, so a window made
//! after the setting changed follows it.
//!
//! On Linux nothing is given here: the frame is the window manager's, and Slint
//! hands winit the desktop's colour preference right after it makes a window and
//! again at every change of it, so a theme given at the making would not last. A
//! dark desktop gives a dark frame there (measured under GNOME 50, `slint.md`
//! 2.95).

use slint::PlatformError;
#[cfg(any(windows, target_os = "macos"))]
use slint::winit_030::{WinitWindowAccessor, winit::window::Theme as Bar};

#[cfg(any(windows, target_os = "macos"))]
use nkb_adapters::theme::Theme;

#[cfg(any(windows, target_os = "macos"))]
thread_local! {
    /// Whether the bar of the window being made is light. The toolkit asks for every
    /// window it makes before it has said which one, so [`made_for`] says it first.
    static LIGHT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Makes a window that will have the colours of `theme`.
///
/// # Errors
///
/// The toolkit's own, when the window cannot be made.
#[cfg(any(windows, target_os = "macos"))]
pub(crate) fn made_for<W>(
    theme: &Theme,
    make: impl FnOnce() -> Result<W, PlatformError>,
) -> Result<W, PlatformError> {
    LIGHT.set(theme.is_light());
    let made = make();
    LIGHT.set(false);
    made
}

#[cfg(target_os = "linux")]
pub(crate) fn made_for<W>(
    _theme: &nkb_adapters::theme::Theme,
    make: impl FnOnce() -> Result<W, PlatformError>,
) -> Result<W, PlatformError> {
    make()
}

/// The bar of the window being made. `None` leaves it to the system.
#[cfg(any(windows, target_os = "macos"))]
#[must_use]
pub fn of_the_next() -> Option<Bar> {
    bar(LIGHT.get())
}

/// Gives a window that is open the bar of `theme`, which it was just given the
/// colours of. One that the system has not made yet has it from [`made_for`].
#[cfg(any(windows, target_os = "macos"))]
pub(crate) fn follow(window: &slint::Window, theme: &Theme) {
    let bar = bar(theme.is_light());
    let _ = window.with_winit_window(|window| window.set_theme(bar));
}

#[cfg(target_os = "linux")]
pub(crate) const fn follow(_window: &slint::Window, _theme: &nkb_adapters::theme::Theme) {}

#[cfg(windows)]
fn bar(light: bool) -> Option<Bar> {
    (!nkb_adapters::appearance::high_contrast()).then_some(of_two(light))
}

/// AppKit draws either in its own high-contrast form when Increase contrast is on.
#[cfg(target_os = "macos")]
const fn bar(light: bool) -> Option<Bar> {
    Some(of_two(light))
}

#[cfg(any(windows, target_os = "macos"))]
const fn of_two(light: bool) -> Bar {
    if light { Bar::Light } else { Bar::Dark }
}
