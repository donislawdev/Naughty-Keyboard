//! The nkb palette.
//!
//! A full product in its own right, not a windowless CLI with a window bolted
//! on - D25. It shares `core` and `app` with `nkb` and shares the same catalogue
//! on disk, and neither executable can start the other.
//!
//! # What it does today, and what it does not
//!
//! It opens the palette on a pack, registers the ten global shortcuts and runs
//! the sequence from them: press `Ctrl+Alt+N` in any field and the next value of
//! the pack lands there while the palette says what went out. Two threads, and
//! `live` holds the reason they are two.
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

use std::cell::RefCell;
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use nkb_adapters::i18n::PaletteLabel;
use nkb_adapters::{
    KeptFocus, PackFolders, SettingsFile, default_bindings, i18n, layout_character,
    report_window_failure, report_worker_failure, screens,
};
use nkb_app::ports::Settings;
use nkb_app::{KeptSettings, RouteRequest};
use nkb_core::hotkeys::{Bindings, HotkeyAction};
use nkb_gui::about::About;
use nkb_gui::length_limit::LengthLimit;
use nkb_gui::on_request::Later;
use nkb_gui::pack_folders::{FolderLink, Folders, Wiring};
use nkb_gui::packs::{Packs, SystemKeyboard};
use nkb_gui::shortcuts::Shortcuts;
use nkb_gui::tools::Tools;
use nkb_gui::welcome::Welcome;
use nkb_gui::{
    Gallery, HeaderLinkKind, PacksWindow, Palette, WelcomeWindow, focus, header_links, live,
    own_frame, place, room,
};
use slint::ComponentHandle;

/// The pack the palette opens on when the command line names none and the
/// settings remember none.
///
/// One of the packs that ship inside the binary (D51), so the palette has
/// something real to show on a machine with no catalogue on disk at all.
const DEFAULT_PACK: &str = "whitespace";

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

/// Why the palette could not run.
enum Failure {
    /// A window could not be made or shown.
    Window(slint::PlatformError),
    /// The system would not give the worker its thread (R08).
    Worker(std::io::Error),
}

impl From<slint::PlatformError> for Failure {
    fn from(error: slint::PlatformError) -> Self {
        Self::Window(error)
    }
}

impl Failure {
    /// Says it through the system, each failure with its own sentence.
    fn report(&self) {
        let _channel = match self {
            Self::Window(error) => report_window_failure(&error.to_string()),
            Self::Worker(error) => report_worker_failure(&error.to_string()),
        };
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
            run_palette(pack, route, own_frame)
        }
    }
}

/// The clicks of the palette that only ask the worker for something.
///
/// The windows a press that types a value closes first, when they hold the
/// keyboard, so the value goes to the field the tester was in and never into
/// a window of ours (`OBS-269`). The length limit and folders windows before
/// the value window, whose keyboard they take over.
fn out_of_the_way(
    length_limit: &Rc<Later<LengthLimit>>,
    pack_folders: &Rc<Later<Folders>>,
    packs: &Rc<Packs>,
    windows: [Rc<dyn nkb_gui::on_request::InTheWay>; 2],
) {
    let mut named = vec![
        Rc::clone(length_limit) as Rc<dyn nkb_gui::on_request::InTheWay>,
        Rc::clone(pack_folders) as _,
        Rc::clone(packs) as _,
    ];
    named.extend(windows);
    nkb_gui::on_request::in_the_way_of_a_value(named);
}

/// The links in the header (the owner's points of 2026-10-14): two pages in
/// the browser, the Tools window and the About window.
fn wire_header_links(palette: &Palette, about: &Rc<Later<About>>, tools: &Rc<Later<Tools>>) {
    palette.on_open_link({
        let about = Rc::clone(about);
        let tools = Rc::clone(tools);
        let palette = palette.as_weak();
        move |link| match link {
            HeaderLinkKind::About => about.open(),
            HeaderLinkKind::Tools => tools.open(),
            HeaderLinkKind::SourceCode | HeaderLinkKind::Donate => {
                if let Some(palette) = palette.upgrade() {
                    header_links::open_page(&palette, link);
                }
            }
        }
    });
}

/// The pack folders window (`D175`): made at its first opening, the About
/// window's way, and opened by the value window's link, which hands it the
/// keyboard it lent. Its choices go to the worker, which keeps the settings.
fn wire_folders(
    palette: &Palette,
    packs: &Rc<Packs>,
    choose: &std::sync::mpsc::Sender<live::Command>,
    link: FolderLink,
    store: &SettingsFile,
) -> Rc<Later<Folders>> {
    let folders = Folders::later(
        Wiring {
            commands: choose.clone(),
            folders: link.folders,
            handed_over: link.handed_over,
            settings_file: store.path().map(std::path::Path::to_path_buf),
        },
        say_in(palette),
    );
    packs.set_open_folders(Box::new({
        let folders = Rc::clone(&folders);
        move || folders.open()
    }));
    folders
}

/// The length limit window (`D178`): made at its first opening, and opened by
/// the first row of the value window, which hands it the keyboard it lent just
/// before it shows and gives way once it has taken the keyboard (`OBS-248`).
/// Its values go to the worker, which holds the sequence.
fn wire_limit(
    palette: &Palette,
    packs: &Rc<Packs>,
    choose: &std::sync::mpsc::Sender<live::Command>,
    in_use: &live::InUse,
    link: &FolderLink,
) -> Rc<Later<LengthLimit>> {
    let suggested = nkb_gui::length_limit::Suggested::default();
    let limit = LengthLimit::later(
        nkb_gui::length_limit::Wiring {
            commands: choose.clone(),
            in_use: Arc::clone(in_use),
            handed_over: Rc::clone(&link.handed_over),
            suggested: Rc::clone(&suggested),
            hand_keyboard_over: Box::new({
                let packs = Rc::downgrade(packs);
                move || {
                    if let Some(packs) = packs.upgrade() {
                        packs.hand_keyboard_over();
                    }
                }
            }),
            give_way: Box::new({
                let packs = Rc::downgrade(packs);
                move || {
                    if let Some(packs) = packs.upgrade() {
                        packs.give_way();
                    }
                }
            }),
        },
        say_in(palette),
    );
    packs.set_open_limit(Box::new({
        let limit = Rc::clone(&limit);
        move |most| {
            suggested.set(most);
            limit.open();
        }
    }));
    limit
}

/// The worker holds the sequence and the settings, so each click sends a command,
/// as the shortcut of the same action does.
fn wire_clicks(palette: &Palette, choose: &std::sync::mpsc::Sender<live::Command>) {
    palette.on_copy_next(copy_on_click(
        palette,
        choose,
        Palette::get_next_key,
        live::CopyButton::Next,
    ));
    palette.on_copy_last(copy_on_click(
        palette,
        choose,
        Palette::get_last_key,
        live::CopyButton::Last,
    ));
    // The report block's Copy is the report shortcut's action (`D121`).
    palette.on_copy_report(ask_on_click(choose, live::Command::CopyReport));
    // The arrows that walk the pack without typing (`D120`).
    palette.on_back_one_value(ask_on_click(choose, live::Command::Back));
    palette.on_skip_value(ask_on_click(choose, live::Command::Skip));
    // Clipboard mode on and off (`D99`).
    palette.on_choose_route(ask_for_way(choose, live::route_command));
    palette.on_turn_off_clipboard(ask_on_click(choose, live::Command::TurnOffClipboard));
    // Collapse and expand: the worker owns the switch and remembers it (`D84`).
    palette.on_toggle_compact(ask_on_click(choose, live::Command::ToggleCompact));
    // The list of shortcuts folds in the window at once, and the worker only
    // remembers it (`D123`).
    live::wire_shortcut_list(palette, choose);
    // The way of meeting the field (`D101`) - the worker holds the choice, and
    // its view brings back the way in effect.
    palette.on_choose_clearing(ask_for_way(choose, live::clearing_command));
}

/// The palette, with the shortcuts driving it.
///
/// # The shape of the two threads, and why the join is not optional
///
/// The main thread builds the window and then belongs to Slint. The worker
/// registers the shortcuts, runs the sequence and hands finished views back
/// (`live`). `run()` returns when the window closes. The flag then stops the
/// worker within one tick.
///
/// 🔴 The worker is JOINED, never detached. It owns the registered shortcuts and
/// releases them when its handle drops - a detached thread would leave
/// `Ctrl+Alt+N` and nine others taken from whoever wants them next, for as long
/// as the process lingers. Joining also means no key of a send goes out once the
/// palette is gone: the flag stops a send in flight before its next key (R03),
/// and the run ends only after it has stopped.
///
/// A worker that stops on a fault says so in the palette, which stays until
/// the tester closes it, and the run then ends with a failure (R08,
/// `live::guarded`).
fn run_palette(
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
    let (settings, mut said) = KeptSettings::open(&store);
    // The team's and the tester's own pack folders (`D173`), from what the
    // settings said - the value window and the worker read the same ones.
    let folders = PackFolders::for_run(&store, settings.settings(), &said, None);
    // The shortcuts of this run, once, here: the hint bar on this thread and
    // the registration on the worker must show and take the same ones. What
    // the tester wrote and could not be used is said with the other settings -
    // a `Ctrl+Alt` chord (`Option` on a Mac) a keyboard layout types a character
    // on included (K4d, `D141`). This is the main thread, so the layouts are read
    // here for the worker to answer from.
    let (bindings, refused) = settings.bindings(default_bindings(), &layout_character);
    said.extend(refused);
    let compact = live::starts_compact(settings.settings());
    // Asked here, before the settings move to the worker (UX7, `D103`).
    let welcome_due = settings.welcome_due();
    #[cfg(target_os = "linux")]
    let palette = focus::new_palette()?;
    #[cfg(not(target_os = "linux"))]
    let palette = Palette::new()?;
    if own_frame {
        own_frame::wire(&palette);
    }
    said.extend(stand(&palette, &settings));
    label_palette(&palette, &bindings, compact, settings.settings());

    // The two threads meet here. `focus` runs on this one and may produce a
    // sentence saying the palette could not refuse the focus. The worker rebuilds
    // the message band on every view and has to find that sentence again.
    let standing = focus::standing();

    let stop = Arc::new(AtomicBool::new(false));
    // What the pack window asks of the worker between presses - another pack.
    // The closing goes through `stop`, never through this: a channel whose
    // sender is gone answers "nothing waiting", which must not read as "stop".
    let (choose, commands) = std::sync::mpsc::channel::<live::Command>();
    // The pack in use, published by the worker, read by the pack window.
    let in_use = live::in_use();

    // Created once and shown on request. Unlike the palette it has no flag to
    // lose when hidden, so hiding it between openings costs nothing.
    let link = FolderLink::new(folders.clone());
    let packs = Packs::new(
        PacksWindow::new()?,
        Box::new(SystemKeyboard::default()),
        choose.clone(),
        Arc::clone(&in_use),
        say_in(&palette),
        link.clone(),
    );
    let length_limit = wire_limit(&palette, &packs, &choose, &in_use, &link);
    let pack_folders = wire_folders(&palette, &packs, &choose, link, &store);
    wire_clicks(&palette, &choose);
    // Shown on request too, but made at its first opening and kept from then
    // on: a window holds a graphics context from the moment it is made (R23,
    // `D167`). The one window the worker's answers about shortcuts are
    // delivered to (`shortcuts::tell`), from the moment it is made.
    let shortcuts = Shortcuts::later(choose.clone(), say_in(&palette));
    live::wire_shortcut_links(
        &palette,
        {
            let shortcuts = std::rc::Rc::clone(&shortcuts);
            move || shortcuts.open()
        },
        &choose,
    );
    // The About window (the owner's point 4): made at its first opening, the
    // shortcuts window's way.
    let about = About::later(say_in(&palette));
    // The Tools window (`D207`): made at its first opening, About's way.
    let tools = Tools::later(say_in(&palette));
    out_of_the_way(
        &length_limit,
        &pack_folders,
        &packs,
        [Rc::clone(&about) as _, Rc::clone(&tools) as _],
    );
    wire_header_links(&palette, &about, &tools);
    palette.on_open_packs({
        let packs = std::rc::Rc::clone(&packs);
        move || packs.open()
    });
    // Showing the palette, once: at start, or - on the first run - when the
    // welcome goes (the owner's point 1, `D109`). A palette that cannot be
    // shown ends the run with the error, as `run()` did before.
    let failed: Rc<RefCell<Option<slint::PlatformError>>> = Rc::default();
    let appear = {
        let palette = palette.as_weak();
        let standing = Arc::clone(&standing);
        let failed = Rc::clone(&failed);
        move || {
            let Some(palette) = palette.upgrade() else {
                return;
            };
            if let Err(error) = show_palette(&palette, kept, &standing) {
                *failed.borrow_mut() = Some(error);
                let _ = slint::quit_event_loop();
            }
        }
    };
    // The first run's window (UX7, `ux-spec.md` 5.1, `D105`), ALONE until it
    // goes: two windows at once, with nothing saying which is which, was the
    // owner's first complaint (`D109`).
    let welcome = if welcome_due {
        let welcome = Welcome::new(
            WelcomeWindow::new()?,
            Box::new(SystemKeyboard::default()),
            choose.clone(),
            &bindings,
            say_in(&palette),
            Box::new(appear),
        );
        welcome.open_on_start(Arc::clone(&in_use), std::time::Instant::now());
        Some(welcome)
    } else {
        appear();
        None
    };
    // Closing the palette closes the pack window too - otherwise the event
    // loop would wait for it, and the process would outlive the palette.
    // Where it stood is read here, while the window is still up (UX7).
    let closed_at = std::rc::Rc::new(std::cell::Cell::new(None));
    palette.window().on_close_requested({
        let packs = std::rc::Rc::clone(&packs);
        let shortcuts = std::rc::Rc::clone(&shortcuts);
        let about = Rc::clone(&about);
        let tools = Rc::clone(&tools);
        let pack_folders = Rc::clone(&pack_folders);
        let length_limit = Rc::clone(&length_limit);
        let closed_at = std::rc::Rc::clone(&closed_at);
        let palette = palette.as_weak();
        let welcome = welcome.clone();
        move || {
            if let Some(palette) = palette.upgrade() {
                closed_at.set(Some(place::standing(palette.window())));
            }
            packs.close();
            shortcuts.close();
            about.close();
            tools.close();
            pack_folders.close();
            length_limit.close();
            if let Some(welcome) = &welcome {
                welcome.dismiss();
            }
            slint::CloseRequestResponse::HideWindow
        }
    });
    let remembers = store.clone();
    // Through the builder, because `std::thread::spawn` panics when the system
    // refuses a thread, and a refusal is a sentence (R08).
    let worker = std::thread::Builder::new().name(String::from("nkb-worker"));
    let worker = worker.spawn({
        let palette = palette.as_weak();
        let stop = Arc::clone(&stop);
        let standing = std::sync::Arc::clone(&standing);
        let in_use = Arc::clone(&in_use);
        let start = live::Start {
            asked: pack,
            default_pack: DEFAULT_PACK,
            route,
            store,
            kept: settings,
            said,
            folders,
            bindings,
            // To the shortcuts window, through the main thread's event loop.
            tell: nkb_gui::shortcuts::tell(),
        };
        // Measured: work handed to the event loop before `run()` is delivered
        // once it starts (`slint.md` 1.9), so this thread may say something
        // before the window is running and nothing is lost.
        move || {
            live::guarded(&palette, &standing, || {
                live::drive(&palette, &stop, &commands, &in_use, start, &standing);
            })
        }
    });
    let worker = worker.map_err(Failure::Worker)?;

    // The loop rather than `palette.run()`, which would show the palette at
    // once: on the first run the welcome stands alone until it goes.
    let ran = slint::run_event_loop().and_then(|()| failed.take().map_or(Ok(()), Err));
    stop.store(true, Ordering::Relaxed);
    // A worker that stopped on a fault has lost its shortcuts to its own unwind
    // and said so in the palette (`live::guarded`). A fault that got past the
    // guard - one while its words were put together - is the same failure.
    let ended = worker.join().unwrap_or(live::WorkerEnd::Failed);
    // The place is remembered here, with the worker joined: the worker reads
    // the stop flag before any command, so one sent on closing would be lost,
    // and two writers at once is the race `W4` names. On the layout of THIS
    // moment - a screen unplugged while the palette ran changed it. Read again,
    // so a change the worker saved in this run is not written back over, and
    // a file that cannot be used is still left alone (`D84`). A failure has
    // nobody left to hear it: the window is gone.
    if let (Some(at), Some(layout)) = (closed_at.take(), screens::layout()) {
        let (mut kept, _) = KeptSettings::open(&remembers);
        let _ = kept.keep_position(&remembers, &layout, at);
    }
    ran?;
    Ok(match ended {
        live::WorkerEnd::Closed => ExitCode::SUCCESS,
        live::WorkerEnd::Failed => ExitCode::FAILURE,
    })
}

/// Every word of the palette that does not come with a view, and the state it
/// starts in - set once, before the window is shown.
/// Where the palette stands, and where the windows it opens stand: the place
/// the tester left it on this layout of screens (UX7), and beside it for the
/// windows opened on request (the owner's point 3, 2026-11-16). The sentence
/// about a place that is off every screen now, if there is one.
///
/// After the window is built, because from then on the process sees physical
/// pixels (`nkb_adapters::screens`), and before it is shown, because the
/// backend keeps a place given to a window not yet created and creates it
/// there (i-slint-backend-winit 1.18.1, `set_position`).
fn stand(palette: &Palette, settings: &KeptSettings) -> Option<nkb_app::SettingsMessage> {
    let (place, off_screen) = settings.position_on(screens::layout().as_ref());
    if let Some(at) = place {
        palette.window().set_position(place::restore(at));
    }
    nkb_gui::on_request::open_beside(palette);
    off_screen
}

fn label_palette(palette: &Palette, bindings: &Bindings, compact: bool, settings: &Settings) {
    palette.set_window_title(i18n::label(PaletteLabel::Title).into());
    // The clipboard bar's words come with each view, because two conditions
    // share the bar and say different things (`D72`) - see `live::View`. The
    // words naming the shortcuts come from the table of this run, by the same
    // function the worker uses when the table changes.
    live::show_legend(palette, live::legend(bindings));
    // Under a heading that folds them, open on a first run (`D123`).
    live::label_shortcut_list(palette, settings);
    // The pack's name opens the pack window when clicked, and UI Automation
    // names that click with the words the hint bar gives the shortcut.
    palette.set_open_packs_label(i18n::action_name(HotkeyAction::OpenPacks).into());
    // The link under the hint bar opens the shortcuts window (K5.5), and the
    // three in the header two pages and the About window.
    header_links::show(palette);
    // The value band's heading: since UX-GUI-001 the band of the next value
    // stands above it, and two values on screen need telling apart.
    palette.set_last_sent_label(i18n::label(PaletteLabel::LastSent).into());
    // Folded at every start, opened by a click on the heading (point 7) -
    // and the report block under it the same way (`D121`).
    palette.set_last_sent_action(i18n::label(PaletteLabel::LastSentAction).into());
    live::wire_folds(palette);
    // The Copy buttons beside the next value, the last one sent and its
    // report block (`D98`, `D121`), and the word each says after a copy.
    live::label_copies(palette);
    // The two switches under the hint bar (point 2), and the way out of
    // clipboard mode on the standing bar (`D99`).
    live::label_switches(palette);
    live::label_arrows(palette);
    palette.set_turn_off_label(i18n::label(PaletteLabel::TurnOff).into());
    palette.set_turn_off_action(i18n::label(PaletteLabel::TurnOffClipboard).into());
    // The button at the end of the pack band, in both states (`UX-GUI-004`).
    palette.set_collapse_label(i18n::label(PaletteLabel::Collapse).into());
    palette.set_expand_label(i18n::label(PaletteLabel::Expand).into());
    // Expanded at first run, with the hints up and nothing sent yet -
    // `ux-spec.md` 5.1 - and as the tester left it on every run after that.
    // The worker fills the pack and the counter, because the sequence that
    // knows them lives over there.
    palette.set_compact(compact);
    palette.set_has_value(false);
    // How a typed value meets the field, from the first frame (`D101`): the
    // worker starts from the same answer and says it again with its first view.
    live::show_clearing(palette, live::starts_clearing(settings));
}

/// Shows the palette and makes it refuse the keyboard - the two belong
/// together, because the handle `focus` waits for exists only once the window
/// is shown, and a palette that took the keyboard would take it from the field
/// under test (`D62`). Called once per run, never after a hide (`OBS-80`).
fn show_palette(
    palette: &Palette,
    kept: KeptFocus,
    standing: &focus::Standing,
) -> Result<(), slint::PlatformError> {
    palette.show()?;
    // The room its screen has for it, now that it stands somewhere, and again
    // whenever its content wants another height (`D190`).
    room::fit_palette(palette);
    palette.on_content_resized({
        let palette = palette.as_weak();
        move || {
            if let Some(palette) = palette.upgrade() {
                room::fit_palette(&palette);
            }
        }
    });
    // And at every move on Linux, where the window manager places the window
    // after this first fit (`palette.slint` says why).
    #[cfg(target_os = "linux")]
    room::refit_on_move(palette);
    focus::refuse_focus(palette, kept, standing, || {});
    // A click takes the front on macOS all the same, and is answered (`focus`).
    #[cfg(target_os = "macos")]
    focus::hand_back_on_press(palette, standing);
    Ok(())
}

/// What a click on a Copy button does: reads the key the palette holds beside
/// that button's band and asks the worker, which holds the pack and the
/// clipboard (`D98`) - naming the button, which says "Copied" if the copy
/// goes through (`D121`).
fn copy_on_click(
    palette: &Palette,
    asks: &std::sync::mpsc::Sender<live::Command>,
    key: fn(&Palette) -> nkb_gui::ValueKey,
    button: live::CopyButton,
) -> impl Fn() + 'static {
    let palette = palette.as_weak();
    let asks = asks.clone();
    move || {
        if let Some(command) = palette
            .upgrade()
            .and_then(|palette| live::copy_command(&key(&palette), button))
        {
            // A send that fails is a palette already closing - nobody is left
            // to tell.
            let _ = asks.send(command);
        }
    }
}

/// What a click on a button that needs nothing from the palette does: asks the
/// worker for `command`.
fn ask_on_click(
    asks: &std::sync::mpsc::Sender<live::Command>,
    command: live::Command,
) -> impl Fn() + 'static {
    let asks = asks.clone();
    // A send that fails is a palette already closing - nobody is left to tell.
    move || drop(asks.send(command.clone()))
}

/// What a click on way `index` of a switch does: asks the worker for what
/// `meaning` says that way means. An index the switch does not show asks for
/// nothing.
fn ask_for_way(
    asks: &std::sync::mpsc::Sender<live::Command>,
    meaning: fn(i32) -> Option<live::Command>,
) -> impl Fn(i32) + 'static {
    let asks = asks.clone();
    // A send that fails is a palette already closing - nobody is left to tell.
    move |index| {
        if let Some(command) = meaning(index) {
            let _ = asks.send(command);
        }
    }
}

/// A line into the palette's message band, for a window that has something to
/// say after it closed - the pack window and the shortcuts window alike.
fn say_in(palette: &Palette) -> Box<dyn Fn(String)> {
    let palette = palette.as_weak();
    Box::new(move |line| {
        if let Some(palette) = palette.upgrade() {
            live::say_now(&palette, line);
        }
    })
}
