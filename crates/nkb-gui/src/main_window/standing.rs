//! Where the main window stands and how large it is: beside the small window
//! when it opens, and where a person left it when it opens again.
//!
//! What is kept is kept for the run of the program and in memory only. A place
//! that is on no screen any more - one was unplugged - is not gone back to.

use nkb_adapters::screens;
use nkb_core::screens::Point;
use slint::winit_030::WinitWindowAccessor;
use slint::{ComponentHandle, LogicalSize, Window};

use crate::beside::{beside_small, framed};
use crate::look::MainWindow;
use crate::{on_request, place};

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

/// Whether a place kept is still on a screen. No, where the system does not
/// say what screens there are.
fn is_shown(at: Point) -> bool {
    screens::layout().is_some_and(|layout| layout.shows(at))
}
