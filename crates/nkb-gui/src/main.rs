//! The nkb palette.
//!
//! A full product in its own right, not a windowless CLI with a window bolted
//! on - D25. It shares `core` and `app` with `nkb` and shares the same catalogue
//! on disk, and neither executable can start the other.
//!
//! # What it does today, and what it does not
//!
//! It opens the palette on a pack, registers the ten global shortcuts and runs
//! the sequence from them: press the one for the next value in any field, and
//! that value lands there while the palette says what went out. The run itself
//! is in the library (`nkb_gui::run`), with the reason it has two threads.
//!
//! It also refuses the keyboard focus, which `ux-spec.md` 2 calls the sharpest
//! technical requirement in the product: the window will not activate when
//! clicked, and it hands the foreground back to whoever held it. Measured rather
//! than assumed, and the measurement corrected the plan - `focus` carries the
//! table. Where it cannot be done the palette says so instead of pretending.
//!
//! The catalogue of components stays reachable behind an argument, which is what
//! document 13 section 4 asks for - it is a view for whoever is BUILDING the
//! interface, not for a tester.
//!
//! # No console window, and what had to exist first
//!
//! The attribute below stops Windows from giving this process a console. Without
//! it, a tester launching the palette from the desktop gets a black window
//! beside it with the full path to the binary in its title (`OBS-101`).
//!
//! 🔴 It is UNCONDITIONAL rather than release-only, and that is deliberate: a
//! release that behaves differently from what a session looks at is the failure
//! class of `OBS-83`, where the thing being judged is not the thing being
//! shipped.
//!
//! The attribute could not go in on its own. Slint has no runtime fallback from
//! its hardware renderer to the software one, so a machine without a graphics
//! context gets a `PlatformError` back out of `run()` and nothing else
//! (`OBS-103`). Before this change that error reached a console. After it, with
//! no channel of its own, it would reach NOBODY - which is exactly the silence
//! untouchable rule 1 forbids. So the console disappears in the same commit as
//! `report_window_failure`, which says the failure through standard error when
//! there is one and through a message box when there is not.
//!
//! ⚠️ What this still does NOT do: try the software renderer by itself. Which
//! route Slint 1.17 allows after a failed `run()` is unmeasured - the platform
//! is set once per process - and there is no machine here without OpenGL 2 to
//! measure it on. The gap is named in `OBS-103` and the sentence the tester sees
//! names the environment variable instead. Minimum of rule 1 is to SHOW the
//! failure, not to repair it quietly.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::process::ExitCode;

use nkb_app::RouteRequest;
use nkb_gui::Gallery;
use nkb_gui::focus;
use nkb_gui::run::{Failure, run};
use slint::ComponentHandle;

fn main() -> ExitCode {
    match start(request()) {
        // A run whose worker stopped on a fault ends with a failure too, and
        // says nothing more here: the palette said it while it stood (R08).
        Ok(code) => code,
        Err(failure) => {
            // The channel is reported rather than ignored, but there is nothing
            // left to do with `Nowhere` except exit non-zero - which is why the
            // exit code below does not depend on it. Untouchable rule 1 is
            // satisfied by having tried every channel there is, in the order
            // that does not block an unattended run.
            failure.report();
            // The same code this binary returned before the attribute went in,
            // so nobody's script changes behaviour. `ux-spec.md` 10 governs the
            // CLI's table and is untouched: this is the other executable.
            ExitCode::FAILURE
        }
    }
}

/// What the command line asked for.
///
/// Deliberately tiny: three shapes, no flags to combine, no parser. `nkb` is
/// the executable with a command surface and `ux-spec.md` 10 is its contract.
/// This one is a window, and a window that grows an option grammar has started
/// to become the other binary.
///
/// ⚠️ The third shape, `--clipboard`, went in on purpose (`D71`) and it is
/// still not a grammar: one word, in the first place only, before the optional
/// pack - `nkb-gui --clipboard whitespace`. Switching the mode while the
/// palette runs is a click on the palette (`D99`), never another global
/// shortcut: each one is a new collision in somebody's application.
enum Request {
    /// The palette, on this pack or on the one it remembers, delivering values
    /// this way.
    Palette {
        pack: Option<String>,
        route: RouteRequest,
    },
    /// The component catalogue - document 13 section 3.
    Gallery,
}

fn request() -> Request {
    // Not `std::env::args`, which ends the process with a panic on a word that
    // is not Unicode. Such a word cannot name a pack, and read lossily it says
    // "not found" like any other name that does not.
    let mut arguments = std::env::args_os()
        .skip(1)
        .map(|word| word.to_string_lossy().into_owned());
    let first = arguments.next();
    let (route, pack) = match first.as_deref() {
        Some("--gallery") => return Request::Gallery,
        Some("--clipboard") => (RouteRequest::Clipboard, arguments.next()),
        _ => (RouteRequest::Direct, first),
    };
    Request::Palette { pack, route }
}

/// Everything that can fail before there is a window to fail in.
fn start(request: Request) -> Result<ExitCode, Failure> {
    match request {
        Request::Gallery => {
            Gallery::new()?.run()?;
            Ok(ExitCode::SUCCESS)
        }
        Request::Palette { pack, route } => {
            // 🔴 Before the first window of the process: every window is made with
            // the theme of its title bar, and on macOS the process and every
            // window are set so that the palette does not take the front.
            #[cfg(any(windows, target_os = "macos"))]
            focus::select_backend()?;
            // Whether the system gives the palette's window no frame, so it draws its own
            // (Linux on Wayland, `D145` point 38).
            #[cfg(target_os = "linux")]
            let own_frame = focus::select_backend()?;
            #[cfg(not(target_os = "linux"))]
            let own_frame = false;
            run(pack, route, own_frame)
        }
    }
}
