//! The palette's place when none is remembered (`UX-GUI-102`): the top right
//! corner of the screen the system opens it on.
//!
//! A place is remembered per layout of screens (`nkb_core::screens`), so this is
//! the first run, a layout never seen before, a remembered place that is off
//! every screen now - and every run on Linux, where the layout is not read. The
//! system puts a new window near the middle of the screen, over the field the
//! tester came to test.
//!
//! Where exactly is the core's rule, `nkb_core::screens::top_right`.

use nkb_core::screens::top_right;
use slint::winit_030::WinitWindowAccessor;
use slint::{ComponentHandle, PhysicalPosition, PlatformError};

use crate::{Palette, on_request, room};

/// The room between the palette and the right edge of the screen, in logical
/// pixels.
const ASIDE: f32 = 16.0;

/// The room above the palette, in logical pixels: the title bar of an
/// application that fills the screen, whose buttons stand in this corner on
/// Windows and on most desktops of Linux. The palette stays on top, so over
/// those buttons it would keep the tester from the window under test.
const DOWN: f32 = 48.0;

/// Shows the palette in the corner.
///
/// Placed before it is shown, where the palette has a native window by then - on
/// the first run, after the start page - so it does not flash where the system put
/// it. And again once it is shown: a window gets the height of its content only
/// then, and a window manager of X11 places a window by its own rule as it maps
/// it and keeps only a move of a window already mapped (measured: `again` in
/// `main_window::standing`). At a start without that page the native window comes
/// only once the event loop runs, so the palette may stand at the system's place
/// for a moment.
///
/// # Errors
///
/// The toolkit's own, when the palette cannot be shown.
pub(crate) fn show_in(palette: &Palette) -> Result<(), PlatformError> {
    place(palette);
    palette.show()?;
    if palette.window().has_winit_window() {
        place(palette);
        return Ok(());
    }
    let weak = palette.as_weak();
    // A task that cannot be started leaves the palette where the system put it,
    // which is where every window stood before this.
    let _ = slint::spawn_local(async move {
        let Some(palette) = weak.upgrade() else {
            return;
        };
        if palette.window().winit_window().await.is_ok() {
            place(&palette);
            // From the corner down there is another room than from the place
            // before (`D190`).
            room::fit_palette(&palette);
        }
    });
    Ok(())
}

/// Moves the palette to the corner of the screen it stands on, when the system
/// says where that is.
fn place(palette: &Palette) {
    let window = palette.window();
    let Some(area) = room::work_area_of(window) else {
        return;
    };
    let scale = window.scale_factor();
    let at = top_right(
        on_request::outer_size(window),
        area,
        physical(ASIDE, scale),
        physical(DOWN, scale),
    );
    window.set_position(PhysicalPosition::new(at.x, at.y));
}

/// Logical pixels as physical ones. A scale that is no positive number is taken
/// as one, as everywhere a window is placed (`place`, `room`).
fn physical(logical: f32, scale: f32) -> u32 {
    let scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    // A few dozen pixels at any scale a screen is set to.
    (logical * scale).round() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_room_around_the_palette_grows_with_the_scale() {
        assert_eq!(physical(ASIDE, 1.0), 16);
        assert_eq!(physical(ASIDE, 1.5), 24);
        assert_eq!(physical(DOWN, 2.0), 96);
        for scale in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            assert_eq!(physical(DOWN, scale), 48, "{scale}");
        }
    }
}
