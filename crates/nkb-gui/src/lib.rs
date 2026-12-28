//! The compiled interface, and nothing else.
//!
//! # Why this file exists at all
//!
//! `slint::include_modules!()` pastes machine-generated Rust into whatever
//! module invokes it. That code is full of `unwrap`, `expect` and `panic`, which
//! this workspace denies - so clippy reported two dozen errors in a file nobody
//! wrote and nobody can edit.
//!
//! The tempting fix is to relax the lints for the whole package. That would also
//! relax them for every line we write by hand, which is the half that actually
//! needs them: a panic in the palette is a crash in front of a tester.
//!
//! So the allowance is scoped to exactly the generated module and no further.
//! Hand-written code in this crate still answers to the full set.
//!
//! The same holds for the shape ceilings. `clippy::all` and `clippy::pedantic`
//! cover three of them, and `cognitive_complexity` is named because it belongs
//! to neither group - measured 2026-10-08, the generated code gave it 2794
//! reports. The count of these names in the workspace is frozen in
//! crates/nkb-adapters/tests/shape.rs, so a second allowance cannot appear quietly.

#[allow(
    clippy::all,
    clippy::pedantic,
    clippy::cognitive_complexity,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::missing_const_for_fn,
    missing_docs
)]
mod generated {
    slint::include_modules!();
}

pub use generated::*;

// One run of the palette, from the settings read before its window exists to
// the place remembered once it closed. Here rather than beside `main.rs`,
// which only reads the command line.
pub mod run;

// The language of the windows: chosen in the settings, or the system's own,
// with the words the program carries (`D224`).
pub mod spoken;

// The bridge between the shortcut thread and the window. It lives in the LIBRARY
// rather than beside `main.rs` for one reason: in the binary it would be
// unreachable from a test, and `apply` maps six fields onto six properties -
// a pair swapped there shows up as two labels trading places, which nothing else
// in this crate would notice.
pub mod live;

// Making the window refuse the keyboard focus. Beside `live` rather than inside
// it for one reason: this runs on the MAIN thread and `live` is the worker, and
// mixing the two in one file is how a session ends up calling a Slint method
// from the wrong side.
pub mod focus;
// What a callback of every window below holds: a weak handle to the value the
// window belongs to, never the value.
mod callbacks;
// The system clipboard, for the report block. Here rather than in nkb-adapters
// because the library behind it must never reach `nkb` - the module says why.
pub mod clipboard;
// The shortcuts window's list: rows, recording and what a change came to,
// tested without a window like `picker` (step 7, K5.5). What a change IS is
// decided on the worker (`D90`).
pub mod shortcut_list;
// The shortcuts window itself, on the main thread - what `shortcut_list`
// decides moved onto the window, opened once the worker paused the palette's
// shortcuts and closed with them taken again (K5.5).
pub mod shortcuts;
// The chord held, read from the key events of the shortcuts window itself - how
// macOS records a shortcut, where the system cannot be asked (`D142`). No
// window in it, so the tracking is tested without one.
pub mod window_keys;
// The pack window itself, on the main thread: what `picker` decides moved onto
// the window, the keyboard taken on opening and handed back on closing. Beside
// `focus` for the reason `focus` gives - it is main-thread code.
pub mod packs;
// The welcome window's box for the first try: its text, caret and selection,
// tested without a window like `query` (UX7, `D105`).
pub mod trial;
// The welcome window itself, on the main thread: opened once at the first run,
// the keyboard taken for the box, closing remembered through the worker.
pub mod welcome;
// The About window, on the main thread: what the program is, which version,
// whose, under which licence - opened by the palette's link (the owner's
// point 4 of 2026-10-10).
pub mod about;
// The pack folders window, on the main thread: where the team's packs and the
// tester's own come from, the team folder chosen or dropped, both opened in the
// file manager (`D175`). It stays open when the tester goes elsewhere, so a
// folder can be dropped on it - the module says why.
pub mod pack_folders;
// The value window as the windows it opens see it: the keyboard it hands over
// to them, and when it gives way.
pub mod value_window;
// The generator window, on the main thread: what the form with no window
// (`nkb_adapters::generator_form`) decides moved onto the window, opened from
// the value window's first rows (`D178`, `D217`).
pub mod generator;
// The Tools window (`D207`): a box with what a key press means in it, and
// what the window shows of its boxes - both without a window, like the
// generators' form - then the window itself, on the main thread, with the one
// place that reads the clipboard, a paste (`tools/paste.rs`).
pub mod tool_keys;
pub mod tools;
// The Settings window, on the main thread (`D225`): the language of the windows,
// the consent for AI assistants, and the way to what is set elsewhere. What a
// choice there does is the worker's (`live/settings.rs`).
pub mod settings;
// The rows of a list on a window, changed in place, for the windows whose list
// keeps its place while it changes.
mod rows;
// How the windows above that open on request stand on the screen and
// go away - never minimized, Close as the only button (`OBS-183`, `D137`).
// One place, because the three got it wrong the same way. And how two of them
// are made at their first opening rather than at start (R23, `D167`).
pub mod on_request;

// The links in the palette's header, and the two pages - the project on
// GitHub and the support page - that two of them open in the browser (the
// owner's points of 2026-10-14). The one place that hands an address to
// anything, and why: the module's own header.
pub mod header_links;

// Where the palette stood, in the unit the layout of screens is in - physical
// pixels on Windows, points on macOS (`D143`). No window in it, so both
// directions are tested without a screen.
pub mod place;

// The palette's place when none is remembered: the top right corner, off the
// field the tester came to test (`UX-GUI-102`).
mod corner;

// The palette minimized, and what brings it back without the keyboard
// (`UX-GUI-101`).
pub mod minimized;

// The frame the palette draws for itself where the system gives its window none
// (Linux on Wayland, `D145` point 38): moving it by the header and closing it.
// The arithmetic of a move needs no window, so it is tested without a screen.
pub mod own_frame;

// The room a screen has for a window as tall as its content - the palette and
// the shortcuts window on a short screen (`D190`). The conversions need no
// window, so they are tested without a screen.
pub mod room;

// The theme every window is made with, so that the title bar the system draws
// over a dark window is dark too (`D48`, `OBS-263`). One place, read by the
// backend selection in `focus` for every window the toolkit makes.
pub mod title_bar;
