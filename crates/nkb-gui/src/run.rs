//! One run of the palette: made, shown, driven by its worker, closed.
//!
//! In the library rather than beside `main.rs`, which reads the command line
//! and turns the answer into an exit code and does nothing else. The windows the
//! palette opens on request are in `windows`, what a click asks for in
//! `clicks`, and the words and the place it starts with in `palette`.
//!
//! # The shape of the two threads, and why the join is not optional
//!
//! The main thread builds the window and then belongs to Slint. The worker
//! registers the shortcuts, runs the sequence and hands finished views back
//! (`live`). The event loop ends when the window closes. The flag then stops
//! the worker within one tick.
//!
//! 🔴 The worker is JOINED, never detached. It owns the registered shortcuts and
//! releases them when its handle drops - a detached thread would keep every one
//! of them from whoever wants it next, for as long as the process lingers.
//! Joining also means no key of a send goes out once the palette is gone: the
//! flag stops a send in flight before its next key (R03), and the run ends only
//! after it has stopped.
//!
//! A worker that stops on a fault says so in the palette, which stays until
//! the tester closes it, and the run then ends with a failure (R08,
//! `live::guarded`).

use std::cell::{Cell, RefCell};
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;

use nkb_adapters::{
    KeptFocus, SettingsFile, report_window_failure, report_worker_failure, screens,
};
use nkb_app::{KeptSettings, RouteRequest};
use nkb_core::hotkeys::Bindings;
use nkb_core::screens::Point;
use slint::{CloseRequestResponse, ComponentHandle, PlatformError};

use crate::focus::{self, Standing};
use crate::keyboard::SystemKeyboard;
use crate::live::{self, Command, InUse, PackAtStart, SettingsAtStart, Start, WorkerEnd};
use crate::welcome::Welcome;
use crate::{Palette, WelcomeWindow, own_frame, place, shortcuts, spoken};

mod clicks;
mod palette;
mod windows;

use palette::say_in;
use windows::Windows;

/// The pack the palette opens on when the command line names none and the
/// settings remember none.
///
/// One of the packs that ship inside the binary (D51), so the palette has
/// something real to show on a machine with no catalogue on disk at all.
const DEFAULT_PACK: &str = "whitespace";

/// Why the palette could not run.
pub enum Failure {
    /// A window could not be made or shown.
    Window(PlatformError),
    /// The system would not give the worker its thread (R08).
    Worker(std::io::Error),
}

impl From<PlatformError> for Failure {
    fn from(error: PlatformError) -> Self {
        Self::Window(error)
    }
}

impl Failure {
    /// Says it through the system, each failure with its own sentence.
    pub fn report(&self) {
        let _channel = match self {
            Self::Window(error) => report_window_failure(&error.to_string()),
            Self::Worker(error) => report_worker_failure(&error.to_string()),
        };
    }
}

/// Runs the palette until it closes, with the shortcuts driving it.
///
/// `own_frame` is whether the system gives its window no frame, so that it
/// draws its own.
///
/// # Errors
///
/// A window that cannot be made or shown, and a system that will not give the
/// worker its thread.
pub fn run(
    pack: Option<String>,
    route: RouteRequest,
    own_frame: bool,
) -> Result<ExitCode, Failure> {
    // 🔴 BEFORE the window exists. Afterwards the answer is the palette itself,
    // and handing the focus back to ourselves is a no-op that reports success -
    // the failure shape this project keeps meeting (`slint.md` 2.17).
    let kept = KeptFocus::remember();
    // Also before the window: whether it starts collapsed has to be known
    // before it is drawn (`D84`). A small file, read once - the saving happens
    // on the worker.
    let store = SettingsFile::for_this_user();
    let mut settings = SettingsAtStart::read(&store);
    // Before the first word is put on a window.
    spoken::speak_chosen(settings.kept.settings().language.as_deref());
    #[cfg(target_os = "linux")]
    let palette = focus::new_palette()?;
    #[cfg(not(target_os = "linux"))]
    let palette = Palette::new()?;
    if own_frame {
        own_frame::wire(&palette);
    }
    let place = palette::stand(&palette, &settings.kept);
    settings.said.extend(place.said);
    palette::label(&palette);
    palette::start(&palette, &settings.bindings, settings.kept.settings());

    // The two threads meet here. `focus` runs on this one and may produce a
    // sentence saying the palette could not refuse the focus. The worker rebuilds
    // the message band on every view and has to find that sentence again.
    let standing = focus::standing();
    let stop = Arc::new(AtomicBool::new(false));
    // What the windows and the clicks ask of the worker between presses. The
    // closing goes through `stop`, never through this: a channel whose sender
    // is gone answers "nothing waiting", which must not read as "stop".
    let (asks, commands) = channel::<Command>();
    // The pack in use, published by the worker, read by the main window.
    let in_use = live::in_use();

    let windows = Windows::wired(&palette, &asks, &in_use, &store, &settings);
    clicks::wire(&palette, &asks);
    let failed: FailedToShow = Rc::default();
    let appear = appearing(&palette, kept, &standing, place.remembered, &failed);
    let welcome = if settings.kept.welcome_due() {
        Some(welcomed(
            &palette,
            &asks,
            &in_use,
            &settings.bindings,
            appear,
        )?)
    } else {
        appear();
        None
    };
    let closed_at = close_together(&palette, windows, welcome);
    let start = Start {
        pack: PackAtStart {
            asked: pack,
            default_pack: DEFAULT_PACK,
        },
        route,
        store: store.clone(),
        settings,
        // To the shortcuts window, through the main thread's event loop.
        tell: shortcuts::tell(),
    };
    let worker = start_worker(&palette, &stop, commands, &in_use, &standing, start)?;

    // The loop rather than `palette.run()`, which would show the palette at
    // once: on the first run the welcome stands alone until it goes.
    let ran = slint::run_event_loop().and_then(|()| failed.take().map_or(Ok(()), Err));
    stop.store(true, Ordering::Relaxed);
    // A worker that stopped on a fault has lost its shortcuts to its own unwind
    // and said so in the palette (`live::guarded`). A fault that got past the
    // guard - one while its words were put together - is the same failure.
    let ended = worker.join().unwrap_or(WorkerEnd::Failed);
    if let Some(at) = closed_at.take() {
        keep_place(&store, at);
    }
    ran?;
    Ok(match ended {
        WorkerEnd::Closed => ExitCode::SUCCESS,
        WorkerEnd::Failed => ExitCode::FAILURE,
    })
}

/// Why the palette could not be shown, once it could not.
type FailedToShow = Rc<RefCell<Option<PlatformError>>>;

/// What shows the palette, once: at start, or - on the first run - when the
/// welcome goes (the owner's point 1, `D109`). A palette that cannot be shown
/// ends the run with the error, which waits in `failed` until the event loop
/// has stopped.
fn appearing(
    palette: &Palette,
    kept: KeptFocus,
    standing: &Standing,
    remembered: bool,
    failed: &FailedToShow,
) -> impl Fn() + 'static {
    let palette = palette.as_weak();
    let standing = Arc::clone(standing);
    let failed = Rc::clone(failed);
    move || {
        let Some(palette) = palette.upgrade() else {
            return;
        };
        if let Err(error) = palette::show(&palette, kept, &standing, remembered) {
            *failed.borrow_mut() = Some(error);
            let _ = slint::quit_event_loop();
        }
    }
}

/// The first run's window (UX7, `ux-spec.md` 5.1, `D105`), open and ALONE until
/// it goes, and `appear` shows the palette then: two windows at once, with
/// nothing saying which is which, was the owner's first complaint (`D109`).
fn welcomed(
    palette: &Palette,
    asks: &Sender<Command>,
    in_use: &InUse,
    bindings: &Bindings,
    appear: impl Fn() + 'static,
) -> Result<Rc<Welcome>, PlatformError> {
    let welcome = Welcome::new(
        WelcomeWindow::new()?,
        Box::new(SystemKeyboard::default()),
        asks.clone(),
        bindings,
        say_in(palette),
        Box::new(appear),
    );
    welcome.open_on_start(Arc::clone(in_use), std::time::Instant::now());
    Ok(welcome)
}

/// Closing the palette closes every other window too - otherwise the event
/// loop would wait for them, and the process would outlive the palette. Where
/// the palette stood is read then, while its window is still up (UX7), and
/// waits in what this gives back.
fn close_together(
    palette: &Palette,
    windows: Windows,
    welcome: Option<Rc<Welcome>>,
) -> Rc<Cell<Option<Point>>> {
    let closed_at = Rc::new(Cell::new(None));
    palette.window().on_close_requested({
        let closed_at = Rc::clone(&closed_at);
        let palette = palette.as_weak();
        move || {
            if let Some(palette) = palette.upgrade() {
                closed_at.set(Some(place::standing(palette.window())));
            }
            windows.close();
            if let Some(welcome) = &welcome {
                welcome.dismiss();
            }
            CloseRequestResponse::HideWindow
        }
    });
    closed_at
}

/// The worker on its own thread, driving the palette from `start` until `stop`
/// is set.
///
/// Through the builder, because `std::thread::spawn` panics when the system
/// refuses a thread, and a refusal is a sentence (R08).
///
/// Measured: work handed to the event loop before it runs is delivered once it
/// starts (`slint.md` 1.9), so this thread may say something before the window
/// is running and nothing is lost.
fn start_worker(
    palette: &Palette,
    stop: &Arc<AtomicBool>,
    commands: Receiver<Command>,
    in_use: &InUse,
    standing: &Standing,
    start: Start,
) -> Result<JoinHandle<WorkerEnd>, Failure> {
    let palette = palette.as_weak();
    let stop = Arc::clone(stop);
    let in_use = Arc::clone(in_use);
    let standing = Arc::clone(standing);
    std::thread::Builder::new()
        .name(String::from("nkb-worker"))
        .spawn(move || {
            live::guarded(&palette, &standing, || {
                live::drive(&palette, &stop, &commands, &in_use, start, &standing);
            })
        })
        .map_err(Failure::Worker)
}

/// Remembers where the palette stood when it closed.
///
/// With the worker joined: the worker reads the stop flag before any command, so
/// one sent on closing would be lost, and two writers at once is the race `W4`
/// names. On the layout of THIS moment - a screen unplugged while the palette
/// ran changed it. The settings are read again, so a change the worker saved in
/// this run is not written back over, and a file that cannot be used is still
/// left alone (`D84`). A failure has nobody left to hear it: the window is gone.
fn keep_place(store: &SettingsFile, at: Point) {
    if let Some(layout) = screens::layout() {
        let (mut kept, _) = KeptSettings::open(store);
        let _ = kept.keep_position(store, &layout, at);
    }
}
