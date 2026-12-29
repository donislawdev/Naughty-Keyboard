//! Where the main window stands and how large it is: beside the small window
//! when it opens, and where a person left it when it opens again.
//!
//! What is kept is kept for the run of the program and in memory only. A place
//! that is on no screen any more - one was unplugged - is not gone back to.

use nkb_adapters::screens::{self, IN_POINTS};
use nkb_core::screens::{Point, Rect, clear_of, middle};
use slint::winit_030::WinitWindowAccessor;
use slint::{ComponentHandle, LogicalSize, Window};

use crate::look::MainWindow;
use crate::{minimized, on_request, place, room};

/// How a person left the window.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct Left {
    /// Its place and its size while it was neither maximized nor minimized.
    at: Option<(Point, LogicalSize)>,
    maximized: bool,
}

impl Left {
    /// How `window` is left, now that it closes. One that is minimized or
    /// maximized has no place of its own, so the one before it stays.
    pub(super) fn by(self, window: &Window) -> Self {
        let minimized = window
            .with_winit_window(|window| window.is_minimized())
            .flatten()
            == Some(true);
        let maximized = window.is_maximized();
        // A window the system never made has no place to come back to.
        let stood = !minimized && !maximized && window.has_winit_window();
        let at = stood.then(|| {
            let size = window.size().to_logical(window.scale_factor());
            (place::standing(window), size)
        });
        Self {
            at: at.or(self.at),
            maximized: if minimized { self.maximized } else { maximized },
        }
    }
}

/// Puts `window`, which is not on the screen yet, where it is to open, and
/// answers with the place, for [`again`]. `None` with no small window to stand
/// beside, or on a system that does not say where it is: the window then opens
/// where the system puts it.
pub(super) fn stand(window: &MainWindow, left: Left) -> Option<Point> {
    let usual = LogicalSize::new(window.get_wanted_width(), window.get_wanted_height());
    let size = left.at.map_or(usual, |(_, size)| size);
    let stood = left.at.map(|(at, _)| at).filter(|at| is_shown(*at));
    let (at, size) = match stood {
        Some(at) => (Some(at), size),
        None => beside_small(size, window.get_least_beside())
            .map_or((None, size), |(at, size)| (Some(at), size)),
    };
    let window = window.window();
    if let Some(at) = at {
        window.set_position(place::restore(at));
    }
    window.set_size(size);
    window.set_maximized(left.maximized);
    at
}

/// The place once more, for a window that is on the screen now: a window
/// manager of X11 places a window it maps by its own rule, and keeps only a
/// move of a window already mapped. Measured 2026-11-16 under openbox
/// (`tools/sondy/linux/dymek-x11.py`): the window stood in the middle of the
/// free part of the screen, the place given before `show()` ignored.
pub(super) fn again(window: &Window, at: Option<Point>) {
    if cfg!(target_os = "linux")
        && let Some(at) = at
        && !window.is_maximized()
    {
        window.set_position(place::restore(at));
    }
}

/// Moves `window`, which is on the screen, beside the small window that has just
/// come, when that one stands over it. A maximized one stays: nothing is beside it.
pub(super) fn make_room(window: &MainWindow) {
    let own = window.window();
    let Some(small) = on_request::small_window() else {
        return;
    };
    if own.is_maximized() || framed(own).meet(framed(small.window())).is_none() {
        return;
    }
    let size = own.size().to_logical(own.scale_factor());
    if let Some((at, size)) = beside_small(size, window.get_least_beside()) {
        own.set_position(place::restore(at));
        own.set_size(size);
    }
}

/// Where a window stands with its frame.
fn framed(window: &Window) -> Rect {
    let (at, size) = (window.position(), on_request::outer_size(window));
    Rect {
        x: at.x,
        y: at.y,
        width: size.0,
        height: size.1,
    }
}

/// Whether a place kept is still on a screen. No, where the system does not
/// say what screens there are.
fn is_shown(at: Point) -> bool {
    screens::layout().is_some_and(|layout| layout.shows(at))
}

/// The place beside the small window for a window of `size`, and the size it
/// has there - which is less where the screen has no room for all of it, down
/// to `least` wide. In the middle of the screen while there is no small window to
/// see: it is minimized, or the start page has not been left yet.
fn beside_small(size: LogicalSize, least: f32) -> Option<(Point, LogicalSize)> {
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
