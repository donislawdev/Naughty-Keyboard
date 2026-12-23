//! The pack window as the product wires it - keys in, a choice out, the
//! keyboard handed back - with no screen and no system focus to move.
//!
//! # What this proves that `picker.rs` and `packs_keys.rs` cannot
//!
//! `picker.rs` decides what Enter comes to, with no window. `packs_keys.rs`
//! sends keys to a window wired by hand. Neither sees the product's own wiring
//! in `nkb_gui::packs`: which callback moves the selection, whether Enter on
//! another pack reaches the worker as a command, whether Escape closes without
//! one, whether the keyboard is handed back on EVERY way out the window offers -
//! and NOT when the tester leaves for another window. Here the keys
//! go to the window as the system would send them, and the answers are read
//! from the channel, the window and a keyboard that records what it was asked.
//!
//! # What it cannot
//!
//! Move a real focus. The keyboard here is a stand-in, and whether the system
//! actually hands the foreground over is measured on live windows
//! (`tools/sonda-okno-paczek`, and the level 1 proof of K3.2d).
//!
//! One test in its own binary for the reason `palette_appearance.rs` gives:
//! one platform per process.

#![allow(clippy::panic, clippy::expect_used)]

#[allow(dead_code)]
mod offscreen;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use nkb_adapters::generator_form::Opening;
use nkb_core::boundary::{FieldRule, Generator, Limit, Unit};
use nkb_core::hotkeys::HotkeyChord;
use nkb_gui::PacksWindow;
use nkb_gui::live::{self, Command};
use nkb_gui::packs::{Keyboard, Packs};
use slint::platform::WindowEvent;
use slint::{ComponentHandle, Model, SharedString};

/// The packs the tool carries.
const PACKS: usize = 30;
/// The rows with every pack folded: the generators under their heading, then
/// the row that adds packs and the packs under theirs.
const FOLDED: usize = 1 + Generator::ALL.len() + 1 + 1 + PACKS;

const RETURN: &str = "\n";
const ESCAPE: &str = "\u{1b}";
const UP: &str = "\u{F700}";
const DOWN: &str = "\u{F701}";
const LEFT: &str = "\u{F702}";
const RIGHT: &str = "\u{F703}";

fn tap(window: &PacksWindow, text: &str) {
    for event in [
        WindowEvent::KeyPressed {
            text: SharedString::from(text),
        },
        WindowEvent::KeyReleased {
            text: SharedString::from(text),
        },
    ] {
        window.window().dispatch_event(event);
    }
}

fn type_text(window: &PacksWindow, text: &str) {
    for c in text.chars() {
        tap(window, &c.to_string());
    }
}

/// A keyboard that records what it was asked, and fails when told to.
#[derive(Default)]
struct Recorded {
    calls: RefCell<Vec<&'static str>>,
    take_fails: RefCell<bool>,
    give_back_fails: RefCell<bool>,
    /// Whether the window was still shown at each give-back. The order is
    /// measured (`slint.md` 2.30): once hidden, the system has already given
    /// the foreground to somebody, and ours is no longer ours to give.
    shown_at_give_back: RefCell<Vec<bool>>,
    window_shown: RefCell<Option<Box<dyn Fn() -> bool>>>,
}

/// The stand-in the window gets, sharing its record with the test.
struct Shared(Rc<Recorded>);

impl Keyboard for Shared {
    fn remember(&self) {
        self.0.calls.borrow_mut().push("remember");
    }
    fn take(&self, _window: Option<u64>) -> Result<(), String> {
        self.0.calls.borrow_mut().push("take");
        if *self.0.take_fails.borrow() {
            Err(String::from("kept elsewhere"))
        } else {
            Ok(())
        }
    }
    fn pass_on(&self) -> Option<nkb_adapters::LentFocus> {
        self.0.calls.borrow_mut().push("pass on");
        None
    }
    fn give_back(&self, _window: Option<u64>) -> Result<(), String> {
        self.0.calls.borrow_mut().push("give back");
        let shown = self
            .0
            .window_shown
            .borrow()
            .as_ref()
            .is_some_and(|shown| shown());
        self.0.shown_at_give_back.borrow_mut().push(shown);
        if *self.0.give_back_fails.borrow() {
            Err(String::from("stayed here"))
        } else {
            Ok(())
        }
    }
}

fn calls(keyboard: &Rc<Recorded>) -> Vec<&'static str> {
    std::mem::take(&mut *keyboard.calls.borrow_mut())
}

fn titles(window: &PacksWindow) -> Vec<String> {
    window
        .get_rows()
        .iter()
        .map(|row| row.title.to_string())
        .collect()
}

/// The value window with a keyboard that records, a worker that is a channel
/// and no pack folders, on the pack `whitespace`.
struct Kit {
    packs: Rc<Packs>,
    keyboard: Rc<Recorded>,
    commands: mpsc::Receiver<Command>,
    in_use: live::InUse,
    said: Rc<RefCell<Vec<String>>>,
}

fn kit() -> Kit {
    let keyboard = Rc::new(Recorded::default());
    let (choose, commands) = mpsc::channel();
    let in_use = live::in_use();
    in_use.lock().expect("a fresh lock").pack = Some(String::from("whitespace"));
    let said: Rc<RefCell<Vec<String>>> = Rc::default();
    let packs = Packs::new(
        PacksWindow::new().expect("the pack window must build"),
        Box::new(Shared(Rc::clone(&keyboard))),
        choose,
        std::sync::Arc::clone(&in_use),
        Box::new({
            let said = Rc::clone(&said);
            move |line| said.borrow_mut().push(line)
        }),
        nkb_gui::pack_folders::FolderLink::new(nkb_adapters::PackFolders::none()),
    );
    // The list with the window, however slow the build reading it.
    packs.set_list_wait(Duration::from_secs(60));
    Kit {
        packs,
        keyboard,
        commands,
        in_use,
        said,
    }
}

/// Lets the main thread take the list once it is read - what the event loop
/// does for the tester.
fn wait_for_the_list(packs: &Packs) {
    let started = Instant::now();
    while packs.is_reading() {
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "the list never came"
        );
        std::thread::sleep(Duration::from_millis(5));
        slint::platform::update_timers_and_animations();
    }
}

fn selected_title(window: &PacksWindow) -> String {
    let at = usize::try_from(window.get_selected()).expect("a row is selected");
    titles(window)[at].clone()
}

#[test]
fn the_pack_window_chooses_closes_and_always_hands_the_keyboard_back() {
    let _surface = offscreen::start(440, 560);
    let keyboard = Rc::new(Recorded::default());
    let (choose, commands) = mpsc::channel();
    let in_use = live::in_use();
    // No next value yet - the window then opens on the pack in use (UX2).
    *in_use.lock().expect("a fresh lock") = live::InUseNow {
        pack: Some(String::from("whitespace")),
        pack_name: Some(String::from("Whitespace")),
        next: None,
        restart: HotkeyChord::parse("Alt+Shift+F9").ok(),
        recent: Vec::new(),
        made: None,
    };
    let in_use_slot = std::sync::Arc::clone(&in_use);
    let said: Rc<RefCell<Vec<String>>> = Rc::default();
    let heard = Rc::clone(&said);
    let packs = Packs::new(
        PacksWindow::new().expect("the pack window must build"),
        Box::new(Shared(Rc::clone(&keyboard))),
        choose,
        in_use,
        Box::new(move |line| heard.borrow_mut().push(line)),
        // An own folder that is not there: the window says where own packs
        // go, and reads nothing from it (`D173`).
        nkb_gui::pack_folders::FolderLink::new(nkb_adapters::PackFolders::new(
            Err(nkb_app::SourceSkipped::NotSet),
            Ok(std::path::PathBuf::from("nkb-test-own-folder-not-made")),
        )),
    );
    let window = packs.window();
    // The list with the window, however slow the build reading it.
    packs.set_list_wait(Duration::from_secs(60));
    let weak = std::rc::Rc::downgrade(&packs);
    *keyboard.window_shown.borrow_mut() = Some(Box::new(move || {
        weak.upgrade()
            .is_some_and(|packs| packs.window().window().is_visible())
    }));

    // ---- labelled once, from the dictionary --------------------------------
    assert_eq!(window.get_window_title(), "Naughty Keyboard - find a value");
    assert_eq!(
        window.get_hints().row_count(),
        4,
        "Enter, Esc, the up and down arrows and the fold arrows are named in the footer"
    );

    // ---- opening on the pack in use, every pack folded (points 4 to 6) ------
    packs.open();
    assert!(packs.is_open());
    assert_eq!(
        calls(&keyboard),
        vec!["remember"],
        "remembered before showing - the keyboard is taken once the handle exists"
    );
    assert_eq!(
        titles(window).len(),
        FOLDED,
        "the generators' rows under their heading, then the row that adds packs and every shipped pack under one heading, no value spread out: {:?}",
        titles(window)
    );
    assert_eq!(
        titles(window)[..6],
        [
            "Generators",
            "Length limit",
            "Number range",
            "Date range",
            "Packs",
            "Add your own packs"
        ]
    );
    assert!(
        window
            .get_rows()
            .iter()
            .skip(FOLDED - PACKS)
            .all(|row| row.tree && row.foldable && !row.open && row.detail_wraps),
        "every pack a closed fold whose description wraps"
    );
    assert_eq!(
        selected_title(window),
        "Whitespace",
        "it opens on the pack in use"
    );
    assert_eq!(
        window.get_notes().row_count(),
        1,
        "under the list, where own packs go - and nothing about a folder not set"
    );

    // ---- the right arrow opens the pack, again steps into it ----------------
    // UX-GUI-007: the way back to the start, first under the pack in use, as
    // a row of the shortcuts window's shape - one line, the shortcut of the
    // table in effect at its end, choosable.
    let whitespace = window.get_selected();
    tap(window, RIGHT);
    assert_eq!(titles(window).len(), FOLDED + 1 + 12);
    assert_eq!(window.get_selected(), whitespace, "the pack stays selected");
    tap(window, RIGHT);
    let restart = window
        .get_rows()
        .row_data(usize::try_from(window.get_selected()).expect("a row is selected"))
        .expect("the selected row");
    assert_eq!(restart.title, "Restart pack");
    assert!(restart.enabled && !restart.heading && restart.single_line && restart.child);
    assert!(restart.has_key);
    // In the words of the system the tests run on: Option and Command on macOS.
    let wanted = HotkeyChord::parse("Alt+Shift+F9").expect("a chord");
    assert_eq!(restart.key, nkb_adapters::i18n::chord(wanted));
    let values: Vec<_> = window
        .get_rows()
        .iter()
        .filter(|row| row.child && row.detail_mono)
        .collect();
    assert_eq!(
        values.len(),
        12,
        "each value says what it types, in the typeface of values"
    );
    // The left arrow steps out to the pack, and again folds it.
    tap(window, LEFT);
    assert_eq!(window.get_selected(), whitespace);
    tap(window, LEFT);
    assert_eq!(titles(window).len(), FOLDED);
    // A click on a fold mark opens and closes it, and selects the pack.
    let unicode = titles(window)
        .iter()
        .position(|title| title == "Unicode and text")
        .expect("a shipped pack");
    let unicode = i32::try_from(unicode).expect("a small index");
    window.invoke_toggled(unicode);
    assert_eq!(
        titles(window).len(),
        FOLDED + 12,
        "no restart row under another pack"
    );
    assert_eq!(window.get_selected(), unicode);
    window.invoke_toggled(unicode);
    assert_eq!(titles(window).len(), FOLDED);
    assert!(
        packs.is_open(),
        "folding chooses nothing and closes nothing"
    );
    assert_eq!(commands.try_recv(), Err(mpsc::TryRecvError::Empty));
    tap(window, ESCAPE);
    let _ = calls(&keyboard);
    packs.open();
    let _ = calls(&keyboard);

    // ---- asked again while open: the same window, the same place ------------
    packs.open();
    assert!(
        calls(&keyboard).is_empty(),
        "reopening remembered the pack window itself as the place to go back to"
    );

    // ---- typing filters, Enter on another pack reaches the worker -----------
    // The id, because "unicode" alone also matches the whitespace pack, whose
    // description is about Unicode spaces - the query searches descriptions.
    type_text(window, "unicode-text");
    assert_eq!(window.get_query(), "unicode-text");
    assert_eq!(
        titles(window),
        vec![String::from("Packs"), String::from("Unicode and text")],
        "the pack, and none of its values - a value matches on its own fields"
    );
    tap(window, RETURN);
    assert_eq!(
        commands.try_recv(),
        Ok(Command::Choose(String::from("unicode-text")))
    );
    assert!(!packs.is_open(), "a choice closes the window");
    assert_eq!(calls(&keyboard), vec!["give back"]);
    assert!(said.borrow().is_empty(), "{:?}", said.borrow());

    // ---- a value found in another pack: Enter makes it the next one ---------
    // The owner's case (UX-GUI-002): PESEL is a value of `locale-pl`.
    packs.open();
    let _ = calls(&keyboard);
    type_text(window, "pesel");
    assert_eq!(titles(window)[0], "Values");
    tap(window, RETURN);
    assert_eq!(
        commands.try_recv(),
        Ok(Command::ChooseValue {
            pack: String::from("locale-pl"),
            value: String::from("pesel-valid"),
        })
    );
    assert!(!packs.is_open());
    assert_eq!(calls(&keyboard), vec!["give back"]);

    // ---- with a next value known, the window still opens on the pack --------
    // Opened, the pack marks the next value with its pill.
    in_use_slot.lock().expect("the slot").next = Some(String::from("leading-space"));
    packs.open();
    let _ = calls(&keyboard);
    assert_eq!(selected_title(window), "Whitespace");
    tap(window, RIGHT);
    let next = window
        .get_rows()
        .iter()
        .find(|row| row.title == "Leading space")
        .expect("the next value under its pack");
    assert!(
        next.has_badge && next.badge_current,
        "the next value wears its pill"
    );
    tap(window, ESCAPE);
    in_use_slot.lock().expect("the slot").next = None;
    let _ = calls(&keyboard);

    // ---- the restart row: value one next, but no value chosen (D106) ------
    // Its own command, so the worker does not note value one as recent.
    packs.open();
    let _ = calls(&keyboard);
    tap(window, RIGHT);
    tap(window, RIGHT);
    assert_eq!(selected_title(window), "Restart pack");
    tap(window, RETURN);
    assert_eq!(
        commands.try_recv(),
        Ok(Command::Restart {
            pack: String::from("whitespace"),
            value: String::from("trailing-space"),
        })
    );
    assert!(!packs.is_open());
    assert_eq!(calls(&keyboard), vec!["give back"]);

    // ---- Escape closes and chooses nothing ---------------------------------
    packs.open();
    assert_eq!(
        window.get_query(),
        "",
        "every opening starts a fresh search"
    );
    let _ = calls(&keyboard);
    tap(window, DOWN);
    tap(window, ESCAPE);
    assert!(!packs.is_open());
    assert_eq!(commands.try_recv(), Err(mpsc::TryRecvError::Empty));
    assert_eq!(calls(&keyboard), vec!["give back"]);

    // ---- Enter on the pack in use only closes ------------------------------
    // `7 / 34` must not go back to the start because the tester confirmed
    // what was already open.
    packs.open();
    let _ = calls(&keyboard);
    tap(window, RETURN);
    assert!(!packs.is_open());
    assert_eq!(commands.try_recv(), Err(mpsc::TryRecvError::Empty));
    assert_eq!(calls(&keyboard), vec!["give back"]);

    // ---- nothing matches: Enter keeps the window open -----------------------
    packs.open();
    type_text(window, "qqqq");
    assert!(titles(window).is_empty());
    tap(window, RETURN);
    assert!(
        packs.is_open(),
        "closing on no match would look like a choice"
    );
    assert_eq!(commands.try_recv(), Err(mpsc::TryRecvError::Empty));

    // ---- the window's own close button hands the keyboard back as well -----
    let _ = calls(&keyboard);
    window.window().dispatch_event(WindowEvent::CloseRequested);
    assert!(!packs.is_open());
    assert_eq!(calls(&keyboard), vec!["give back"]);

    // ---- the tester clicks another window: closed, and NOT handed back ------
    // The keyboard is where the tester put it, and handing it back would take
    // it from there (`OBS-147`). What the system sends is the window going
    // inactive - Slint's `WindowActiveChanged`, reaching the query line as
    // focus lost for `window-activation`.
    packs.open();
    type_text(window, "uni");
    let _ = calls(&keyboard);
    window
        .window()
        .dispatch_event(WindowEvent::WindowActiveChanged(true));
    assert!(
        packs.is_open(),
        "becoming active is not leaving - the window must survive its own opening"
    );
    window
        .window()
        .dispatch_event(WindowEvent::WindowActiveChanged(false));
    assert!(
        !packs.is_open(),
        "a window the tester left stays on top without the keyboard (OBS-147)"
    );
    // Hidden once the event is over - the test below says why (`OBS-183`).
    slint::platform::update_timers_and_animations();
    assert!(!window.window().is_visible(), "closed means hidden");
    assert!(
        calls(&keyboard).is_empty(),
        "leaving hands nothing back - the keyboard stays where the tester put it"
    );
    assert_eq!(
        commands.try_recv(),
        Err(mpsc::TryRecvError::Empty),
        "leaving is not a choice"
    );
    assert!(said.borrow().is_empty(), "{:?}", said.borrow());

    // ---- the next opening after leaving is a fresh one ----------------------
    packs.open();
    assert_eq!(
        calls(&keyboard),
        vec!["remember"],
        "remembered anew - the old place to go back to is gone"
    );
    assert_eq!(window.get_query(), "", "the search starts empty again");

    // ---- our own hand-back makes the window inactive too: nothing more ------
    // Enter and Escape give the keyboard back, the system then reports the
    // window inactive - after the window is closed. That report must not do
    // anything a second time.
    tap(window, ESCAPE);
    assert_eq!(calls(&keyboard), vec!["give back"]);
    window
        .window()
        .dispatch_event(WindowEvent::WindowActiveChanged(false));
    assert!(!packs.is_open());
    assert!(calls(&keyboard).is_empty());
    assert!(said.borrow().is_empty(), "{:?}", said.borrow());

    // ---- a shortcut still held as the window comes in is not left held ------
    // The window can get its thread's keyboard while the shortcut is down:
    // winit reports Alt and Shift as pressed then, and the tester's release goes
    // to the application under test (`OBS-151`). The window becoming active
    // must forget them, or every letter of the search arrives with Alt and is
    // taken for a shortcut - the tester types and nothing happens.
    packs.open();
    for key in [slint::platform::Key::Alt, slint::platform::Key::Shift] {
        window
            .window()
            .dispatch_event(WindowEvent::KeyPressed { text: key.into() });
    }
    window
        .window()
        .dispatch_event(WindowEvent::WindowActiveChanged(true));
    type_text(window, "uni");
    assert_eq!(
        window.get_query(),
        "uni",
        "letters after the window came in with the shortcut held (OBS-151)"
    );
    assert!(packs.is_open(), "coming in is not leaving");
    tap(window, ESCAPE);
    assert!(!packs.is_open());
    let _ = calls(&keyboard);
    assert!(said.borrow().is_empty(), "{:?}", said.borrow());

    // ---- a keyboard that stays elsewhere is said, in both directions --------
    *keyboard.take_fails.borrow_mut() = true;
    packs.open();
    packs.take_with(Some(1));
    *keyboard.give_back_fails.borrow_mut() = true;
    tap(window, ESCAPE);
    let lines = said.borrow().clone();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(
        lines[0].starts_with("The pack window could not take the keyboard focus: kept elsewhere."),
        "{lines:?}"
    );
    assert!(
        lines[1].starts_with("The keyboard focus could not be returned")
            && lines[1].contains("stayed here"),
        "{lines:?}"
    );
    said.borrow_mut().clear();
    *keyboard.take_fails.borrow_mut() = false;
    *keyboard.give_back_fails.borrow_mut() = false;

    // ---- a choice with nobody left to carry it out is not lost in silence ---
    drop(commands);
    packs.open();
    type_text(window, "unicode-text");
    tap(window, RETURN);
    assert!(!packs.is_open());
    assert_eq!(
        said.borrow().as_slice(),
        [String::from(
            "The shortcut listener has stopped, so no shortcut will respond. Restart the palette."
        )]
    );

    // ---- every give-back happened BEFORE the window went away ---------------
    let order = keyboard.shown_at_give_back.borrow().clone();
    assert!(
        order.len() >= 6 && order.iter().all(|&shown| shown),
        "the keyboard was handed back after the window was hidden: {order:?}"
    );
}

/// The row of a generator asks for its window, and this one stays up,
/// holding the keyboard, until that one has taken it (`D178`, `OBS-248`): it
/// hands the keyboard over just before that window shows, and gives way after.
/// Not at the Enter that asked - that window is made at its first opening, and
/// the digits typed meanwhile must not reach the field under test.
#[test]
fn the_row_of_a_generator_asks_for_its_window_and_gives_way() {
    let _surface = offscreen::start(440, 560);
    let Kit {
        packs,
        keyboard,
        commands,
        in_use,
        said,
    } = kit();
    let window = packs.window();
    let asked: Rc<RefCell<Vec<Opening>>> = Rc::default();
    packs.set_open_generator(Box::new({
        let asked = Rc::clone(&asked);
        move |opening| asked.borrow_mut().push(opening)
    }));
    packs.open();
    let _ = calls(&keyboard);
    tap(window, UP);
    tap(window, UP);
    assert_eq!(
        selected_title(window),
        "Date range",
        "up from the first pack, past the row that adds packs and the heading"
    );
    tap(window, RETURN);
    let empty = |generator| Opening {
        generator,
        rule: None,
    };
    assert_eq!(asked.take(), [empty(Generator::Date)]);
    assert!(
        packs.is_open(),
        "the window went before the other one was ready"
    );
    assert!(calls(&keyboard).is_empty());
    assert_eq!(commands.try_recv(), Err(mpsc::TryRecvError::Empty));
    assert!(said.borrow().is_empty(), "{:?}", said.borrow());
    packs.hand_keyboard_over();
    assert_eq!(calls(&keyboard), ["pass on"]);
    assert!(
        packs.is_open() && window.window().is_visible(),
        "handing the keyboard over closed the window: the field under test would hold the foreground until the other window took it"
    );
    packs.give_way();
    assert!(!packs.is_open());
    assert!(!window.window().is_visible(), "giving way hides the window");
    assert!(
        calls(&keyboard).is_empty(),
        "giving way hands nothing over a second time, and never back"
    );
    packs.give_way();
    packs.hand_keyboard_over();
    assert!(
        calls(&keyboard).is_empty(),
        "a closed window gave way or handed over again"
    );
    // A number in the search is the limit: its row is first, Enter takes it,
    // and the other window is asked to open with the number.
    let limit =
        |unit, most| FieldRule::Length(Limit::new(unit, None, Some(most)).expect("a limit"));
    packs.open();
    type_text(window, "255");
    assert_eq!(
        titles(window)[..2],
        ["Generators", "Length limit: at most 255 graphemes"]
    );
    assert_eq!(window.get_selected(), 1);
    tap(window, RETURN);
    assert_eq!(
        asked.take(),
        [Opening {
            generator: Generator::Length,
            rule: Some(limit(Unit::Graphemes, 255)),
        }]
    );
    tap(window, ESCAPE);
    let _ = calls(&keyboard);

    // While the palette walks the values of a limit, the window opens on the
    // row of that limit, and no pack is the one in use.
    {
        let mut now = in_use.lock().expect("the slot");
        now.pack = None;
        now.made = Some(limit(Unit::Bytes, 50));
    }
    packs.open();
    assert_eq!(selected_title(window), "Length limit: at most 50 bytes");
    let row = window
        .get_rows()
        .row_data(1)
        .expect("the row under the heading");
    assert!(row.current, "the limit in use does not say so");
    assert!(
        window.get_rows().iter().skip(2).all(|row| !row.current),
        "a pack is marked in use beside a limit"
    );
    tap(window, RETURN);
    assert_eq!(
        asked.take(),
        [Opening {
            generator: Generator::Length,
            rule: Some(limit(Unit::Bytes, 50)),
        }],
        "the window opens on the limit in use, to change it from there"
    );
}

/// The row that adds the tester's own packs, by Enter, and the button in the
/// header, by a click, ask for one window, and this one stays up for it until
/// that one has the keyboard: an Enter still held down must not reach the field
/// under test, where it sends a form.
#[test]
fn the_row_and_the_button_of_own_packs_ask_for_their_window_and_give_way() {
    let _surface = offscreen::start(440, 560);
    let Kit {
        packs,
        keyboard,
        commands,
        said,
        ..
    } = kit();
    let window = packs.window();
    let asked = Rc::new(std::cell::Cell::new(0));
    packs.set_open_folders(Box::new({
        let asked = Rc::clone(&asked);
        move || asked.set(asked.get() + 1)
    }));
    let by_enter = |window: &PacksWindow| {
        tap(window, UP);
        assert_eq!(selected_title(window), "Add your own packs");
        tap(window, RETURN);
    };
    let by_button = |window: &PacksWindow| window.invoke_open_folders();
    let ways: [&dyn Fn(&PacksWindow); 2] = [&by_enter, &by_button];
    for (way, ask) in ways.into_iter().enumerate() {
        packs.open();
        let _ = calls(&keyboard);
        ask(window);
        assert_eq!(asked.get(), way + 1);
        assert!(
            packs.is_open() && window.window().is_visible(),
            "the window went before the other one was ready"
        );
        assert!(calls(&keyboard).is_empty());
        packs.hand_keyboard_over();
        assert_eq!(calls(&keyboard), ["pass on"]);
        packs.give_way();
        assert!(!packs.is_open() && !window.window().is_visible());
        assert!(calls(&keyboard).is_empty(), "nothing is handed back");
    }
    assert_eq!(commands.try_recv(), Err(mpsc::TryRecvError::Empty));
    assert!(said.borrow().is_empty(), "{:?}", said.borrow());
}

/// Minimizing the window is leaving it (`OBS-183`). Measured on live windows
/// before this held: the next opening came up minimized - with the keyboard,
/// and nothing on the screen - and a window left standing while closed
/// answered no key, and neither Esc nor its close button closed it.
#[test]
fn a_minimized_window_is_left_and_comes_back_on_the_screen() {
    let _surface = offscreen::start(440, 560);
    let Kit {
        packs,
        keyboard,
        said,
        ..
    } = kit();
    let window = packs.window();
    let shown = || window.window().is_visible();

    // ---- minimized: left, and hidden once the event is over ----------------
    packs.open();
    window
        .window()
        .dispatch_event(WindowEvent::WindowActiveChanged(true));
    window.window().set_minimized(true);
    window
        .window()
        .dispatch_event(WindowEvent::WindowActiveChanged(false));
    assert!(!packs.is_open(), "minimizing is leaving");
    // Hidden inside the event, a window being minimized stayed in the taskbar.
    assert!(shown(), "hidden inside the event");
    slint::platform::update_timers_and_animations();
    assert!(!shown(), "closed means hidden");
    assert_eq!(
        calls(&keyboard),
        vec!["remember"],
        "leaving hands nothing back"
    );

    // ---- opened again: on the screen, not in the taskbar --------------------
    packs.open();
    assert!(packs.is_open() && shown());
    assert!(
        !window.window().is_minimized(),
        "opened as it was hidden - minimized"
    );

    // ---- left, and opened again before the hide came: it stays -------------
    window
        .window()
        .dispatch_event(WindowEvent::WindowActiveChanged(true));
    window
        .window()
        .dispatch_event(WindowEvent::WindowActiveChanged(false));
    packs.open();
    slint::platform::update_timers_and_animations();
    assert!(
        packs.is_open() && shown(),
        "the late hide took a window opened again"
    );

    // ---- minimized without leaving, then asked again: back, query kept ------
    // A window that never got the keyboard is not left when it is minimized.
    type_text(window, "uni");
    window.window().set_minimized(true);
    let _ = calls(&keyboard);
    packs.open();
    assert!(!window.window().is_minimized());
    assert_eq!(window.get_query(), "uni", "the same opening, not a new one");
    assert!(calls(&keyboard).is_empty(), "nothing remembered anew");

    // ---- standing while closed: Esc, its close button and leaving hide it ---
    // The system can show a window its owner took for closed - the hide lost
    // inside the minimizing, then a click on the taskbar button.
    tap(window, ESCAPE);
    assert!(!packs.is_open() && !shown());
    assert_eq!(calls(&keyboard), vec!["give back"]);
    window.window().show().expect("the system shows it");
    tap(window, ESCAPE);
    assert!(!shown(), "Esc closes a window left standing");
    window.window().show().expect("the system shows it");
    window.window().dispatch_event(WindowEvent::CloseRequested);
    assert!(!shown(), "its close button closes it");
    window.window().show().expect("the system shows it");
    window
        .window()
        .dispatch_event(WindowEvent::WindowActiveChanged(true));
    window
        .window()
        .dispatch_event(WindowEvent::WindowActiveChanged(false));
    slint::platform::update_timers_and_animations();
    assert!(!shown(), "leaving it hides it");
    assert!(
        calls(&keyboard).is_empty(),
        "nothing was lent, nothing is handed back"
    );
    assert!(!packs.is_open(), "standing is not opening");
    assert!(said.borrow().is_empty(), "{:?}", said.borrow());
}

/// The urgent report's point 9: a list that takes longer than the opening
/// waits for it comes when it is read. Meanwhile the window says it reads,
/// keeps what the tester types and chooses nothing - and a list read for a
/// window closed since goes nowhere.
#[test]
fn a_list_read_late_comes_with_what_was_typed_meanwhile() {
    let _surface = offscreen::start(440, 560);
    let Kit {
        packs, commands, ..
    } = kit();
    let window = packs.window();
    // No wait at all: the window shows before any catalogue is read.
    packs.set_list_wait(Duration::ZERO);

    // ---- shown while it reads: the sentence, the query, no choice -----------
    packs.open();
    assert!(packs.is_open() && packs.is_reading());
    assert_eq!(window.get_rows().row_count(), 0);
    assert_eq!(
        window.get_empty_text(),
        "Reading the packs. A pack folder on a network share can take a few seconds."
    );
    type_text(window, "unicode-text");
    assert_eq!(window.get_query(), "unicode-text", "typed while it reads");
    tap(window, DOWN);
    tap(window, RETURN);
    assert_eq!(
        commands.try_recv(),
        Err(mpsc::TryRecvError::Empty),
        "nothing to choose before the list"
    );
    assert!(packs.is_open(), "Enter with no list closes nothing");

    // ---- the list comes, filtered by what was typed -------------------------
    wait_for_the_list(&packs);
    assert_eq!(window.get_query(), "unicode-text");
    assert_eq!(
        titles(window),
        vec![String::from("Packs"), String::from("Unicode and text")],
        "the list took the query typed while it was read"
    );
    assert_eq!(window.get_empty_text(), "");
    tap(window, RETURN);
    assert_eq!(
        commands.try_recv(),
        Ok(Command::Choose(String::from("unicode-text")))
    );

    // ---- closed while it reads: the list read for it goes nowhere -----------
    packs.open();
    assert!(packs.is_reading());
    tap(window, ESCAPE);
    assert!(!packs.is_open());
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(1) {
        std::thread::sleep(Duration::from_millis(10));
        slint::platform::update_timers_and_animations();
    }
    assert!(
        !packs.is_open() && !window.window().is_visible(),
        "a list read for a closed window opened it"
    );

    // ---- an opening that waits long enough opens with its list --------------
    packs.set_list_wait(Duration::from_secs(60));
    packs.open();
    assert!(!packs.is_reading());
    assert_eq!(titles(window).len(), FOLDED);
    assert_eq!(window.get_query(), "", "a new opening starts with no query");
}
