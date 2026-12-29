//! Where a window stands that opens beside the small one: next to it, never over
//! it, and on the same screen.

use nkb_adapters::screens::IN_POINTS;
use nkb_core::screens::{Point, Rect, clear_of, middle};
use slint::{ComponentHandle, LogicalSize, Window};

use crate::{minimized, on_request, place, room};

/// Where a window stands with its frame.
pub(crate) fn framed(window: &Window) -> Rect {
    let (at, size) = (window.position(), on_request::outer_size(window));
    Rect {
        x: at.x,
        y: at.y,
        width: size.0,
        height: size.1,
    }
}

/// The place beside the small window for a window of `size`, and the size it
/// has there - which is less where the screen has no room for all of it, down
/// to `least` wide. In the middle of the screen while there is no small window to
/// see: it is minimized, or the start page has not been left yet.
pub(crate) fn beside_small(size: LogicalSize, least: f32) -> Option<(Point, LogicalSize)> {
    let small = on_request::small_window()?;
    let anchor = small.window();
    let screen = on_request::screen_of(anchor)?;
    let scale = anchor.scale_factor();
    // The frame of the small window, for one the system has not made yet: the
    // two have the same title bar.
    let frame = room::content_and_frame(anchor).map_or((0, 0), |(_, frame)| frame);
    let wanted = (
        physical(size.width, scale).saturating_add(frame.0),
        physical(size.height, scale).saturating_add(frame.1),
    );
    let stands = if minimized::is_minimized(&small) || !anchor.is_visible() {
        let at = middle(wanted, screen);
        Rect {
            x: at.x,
            y: at.y,
            width: wanted.0.min(screen.width),
            height: wanted.1.min(screen.height),
        }
    } else {
        clear_of(
            framed(anchor),
            wanted,
            physical(least, scale).saturating_add(frame.0),
            screen,
            physical(on_request::GAP, scale),
        )
    };
    // The corner a window is made at is that of its content where the layout is
    // in points, and of its frame where it is in pixels (`place`).
    let above = if IN_POINTS { frame.1 } else { 0 };
    let corner = slint::PhysicalPosition::new(
        stands.x,
        stands
            .y
            .saturating_add(i32::try_from(above).unwrap_or_default()),
    );
    let content = slint::PhysicalSize::new(
        stands.width.saturating_sub(frame.0).max(1),
        stands.height.saturating_sub(frame.1).max(1),
    );
    Some((place::kept(corner, scale), content.to_logical(scale)))
}

/// The place once more, for a window that is on the screen now: a window
/// manager of X11 places a window it maps by its own rule, and keeps only a
/// move of a window already mapped. Measured 2026-11-16 under openbox
/// (`tools/sondy/linux/dymek-x11.py`): the window stood in the middle of the
/// free part of the screen, the place given before `show()` ignored.
pub(crate) fn again(window: &Window, at: Option<Point>) {
    if cfg!(target_os = "linux")
        && let Some(at) = at
        && !window.is_maximized()
    {
        window.set_position(place::restore(at));
    }
}

/// A length of a view in the pixels of a screen of this scale.
fn physical(length: f32, scale: f32) -> u32 {
    let pixels = (length * scale).round();
    // A window is a few thousand pixels at most, and what is no number or below
    // zero comes out as none.
    if pixels.is_finite() && pixels > 0.0 {
        pixels as u32
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_length_becomes_pixels_and_what_is_no_length_none() {
        assert_eq!(physical(8.0, 1.5), 12);
        assert_eq!(physical(-8.0, 1.5), 0);
        assert_eq!(physical(8.0, f32::NAN), 0);
        assert_eq!(physical(8.0, f32::INFINITY), 0);
    }
}
