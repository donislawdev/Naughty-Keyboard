//! The start page of the main window (`ux-spec.md` 5.1), wired as the program wires
//! it, with no screen: the box takes a value and names it, every way out of the page
//! brings the small window, and only a person who left it is not shown it again.
//!
//! What a key does to the box is tested in `trial.rs`. A value typed by the program
//! itself into its own window, and where the two windows stand then, need a desktop
//! and are measured on one.

// A failed expectation in a test is a failed test.
#![allow(clippy::panic, clippy::expect_used)]

#[allow(dead_code)]
mod keyboard;
#[allow(dead_code)]
mod main_kit;
#[allow(dead_code)]
mod offscreen;

use std::cell::RefCell;
use std::rc::Rc;

use keyboard::{tap, tap_key, tap_with_control, type_text};
use main_kit::{Kit, kit, settle, wait_until};
use nkb_adapters::{default_bindings, i18n};
use nkb_core::hotkeys::HotkeyAction;
use nkb_gui::live::{Command, MainNews};
use nkb_gui::look::{MainWindow, Page, StartData};
use nkb_gui::main_window::{Elsewhere, Open, Place};
use nkb_gui::on_request::{AtASend, InTheWay as _, MadeWay, make_way};
use slint::platform::software_renderer::MinimalSoftwareWindow;
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, SharedString};

const HOME: &str = "\u{F729}";
const END: &str = "\u{F72B}";
const SHIFT: &str = "\u{10}";
const DELETE: &str = "\u{7f}";

/// What the small window did: whether the main one was still on the screen each
/// time it was to appear.
type Appeared = Rc<RefCell<Vec<bool>>>;

fn data(window: &MainWindow) -> StartData<'_> {
    window.global::<StartData<'_>>()
}

/// The first run of the program: the window on its start page, with the keyboard.
fn first_run(surface: &Rc<MinimalSoftwareWindow>, kit: &Kit) -> (Rc<Open>, Appeared) {
    let appeared: Appeared = Rc::default();
    let seen: Rc<RefCell<Option<slint::Weak<MainWindow>>>> = Rc::default();
    kit.in_use.lock().expect("a lock").shortcuts = Some(default_bindings());
    kit.main.welcome(Box::new({
        let (appeared, seen) = (Rc::clone(&appeared), Rc::clone(&seen));
        move || {
            let main = seen.borrow().as_ref().and_then(slint::Weak::upgrade);
            let shown = main.is_some_and(|main| main.window().is_visible());
            appeared.borrow_mut().push(shown);
        }
    }));
    let open = kit.main.window().expect("the window is open");
    *seen.borrow_mut() = Some(open.view().as_weak());
    open.take_with(None);
    settle(surface);
    assert_eq!(open.view().get_page(), Page::Start);
    (open, appeared)
}

/// The keys the program presses before a value: Home, Shift+End, Delete.
fn clear_the_line(window: &MainWindow) {
    let shift = SharedString::from(SHIFT);
    tap(window, HOME);
    (window.window()).dispatch_event(WindowEvent::KeyPressed {
        text: shift.clone(),
    });
    tap(window, END);
    (window.window()).dispatch_event(WindowEvent::KeyReleased { text: shift });
    tap(window, DELETE);
}

fn typed(name: &str, breaks: &str) -> MainNews {
    MainNews::Typed {
        name: name.to_owned(),
        breaks: breaks.to_owned(),
    }
}

#[test]
fn the_first_value_goes_into_the_box_and_is_named() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let (open, appeared) = first_run(&surface, &kit);
    let window = open.view();
    let next = i18n::chord(default_bindings().chord(HotkeyAction::NextValue));
    assert_eq!(data(window).get_press(), format!("Press {next}"));
    assert_eq!(data(window).get_status(), "Nothing has arrived yet.");

    // The keyboard is in the box, so what is typed is there, with a code for what
    // nobody can see.
    type_text(window, "Kowalski \u{200B}");
    assert_eq!(data(window).get_plain(), "Kowalski \\u{200B}");
    assert_eq!(data(window).get_marked_after(), "");
    assert_eq!(data(window).get_name(), "", "typed by hand");
    assert_ne!(data(window).get_status(), "Nothing has arrived yet.");

    // A value replaces it, and the program says which one that was.
    clear_the_line(window);
    assert_eq!(data(window).get_plain(), "");
    type_text(window, " Kowalski");
    kit.main
        .heard(typed("Leading space", "Trimming on one side only."));
    assert_eq!(data(window).get_name(), "Leading space");
    assert_eq!(data(window).get_about(), "Trimming on one side only.");
    settle(&surface);

    // The name goes with the text, so it never stands over another value.
    clear_the_line(window);
    type_text(window, "x");
    assert_eq!(data(window).get_name(), "", "a value that is gone");

    // With another window in front the value went there.
    open.left();
    kit.main.heard(typed("Elsewhere", "Nothing here."));
    assert_eq!(data(window).get_name(), "", "a value the box did not take");

    assert!(appeared.borrow().is_empty(), "the page stands alone");
    assert!(kit.asked().is_empty(), "nothing to remember yet");
    assert!(kit.said.borrow().is_empty());
}

/// The caret goes back with Home, and what is typed there stands before the rest.
#[test]
fn the_caret_stands_where_the_next_letter_goes() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let (open, _) = first_run(&surface, &kit);
    let window = open.view();
    type_text(window, "old");
    tap(window, HOME);
    type_text(window, "new ");
    assert_eq!(data(window).get_marked(), "new\u{2423}");
    assert_eq!(data(window).get_marked_after(), "old");
}

/// A way out of the page: its name, what the person does, and the page the window
/// is on then - none when it is closed.
type WayOut = (&'static str, fn(&Kit, &Open), Option<Page>);

/// Every way out of the page: the small window comes while this one is still on the
/// screen, or the event loop would end - once - and the worker remembers it.
#[test]
fn every_way_out_of_the_page_brings_the_small_window_and_is_remembered() {
    let ways: [WayOut; 8] = [
        ("begin", |_, open| data(open.view()).invoke_begin(), None),
        ("the frame", |_, open| open.close(), None),
        (
            "browse",
            |_, open| data(open.view()).invoke_browse(),
            Some(Page::Values),
        ),
        (
            "the left edge",
            |_, open| open.view().invoke_turn_to(Page::Tools),
            Some(Page::Tools),
        ),
        (
            "a page's keys",
            |_, open| tap_with_control(open.view(), "2"),
            Some(Page::Generators),
        ),
        (
            "the search",
            |_, open| tap_with_control(open.view(), "f"),
            Some(Page::Values),
        ),
        (
            "the help",
            |_, open| tap_key(open.view(), Key::F1),
            Some(Page::Help),
        ),
        (
            "the program's shortcut",
            |kit, _| kit.main.open_at(Place::Page(Page::Values)),
            Some(Page::Values),
        ),
    ];
    let surface = offscreen::start(1240, 760);
    for (name, leave, page) in ways {
        let kit = kit();
        let (open, appeared) = first_run(&surface, &kit);
        leave(&kit, &open);
        assert_eq!(*appeared.borrow(), [true], "{name}");
        assert_eq!(kit.asked(), [Command::WelcomeDone], "{name}");
        match page {
            None => assert!(!open.is_open(), "{name}"),
            Some(page) => assert_eq!(open.view().get_page(), page, "{name}"),
        }
        open.close();
        assert_eq!(appeared.borrow().len(), 1, "{name}: once in a run");
        assert!(kit.asked().is_empty(), "{name}: remembered once");
    }
}

/// The main button leads to the small window, wherever that one is by now.
#[test]
fn the_main_button_gives_the_keyboard_back_and_goes_to_the_small_window() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let (open, _) = first_run(&surface, &kit);
    let _ = kit.keyboard.taken();
    data(open.view()).invoke_begin();
    assert_eq!(kit.keyboard.taken(), ["give back"]);
    assert_eq!(*kit.went.borrow(), [Elsewhere::SmallWindow]);
}

/// A person who closed the program has not left the page: it comes again.
#[test]
fn closing_the_small_window_leaves_the_page_for_the_next_start() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let (open, appeared) = first_run(&surface, &kit);
    kit.main.close();
    assert!(!open.is_open());
    assert!(!open.view().window().is_visible());
    assert!(appeared.borrow().is_empty());
    assert!(kit.asked().is_empty());
}

/// A press of the shortcut is meant for the box while the window is in front, even
/// when a button has the keyboard, and for the other window when that one is.
#[test]
fn a_value_typed_over_the_page_goes_into_the_box() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let (open, _) = first_run(&surface, &kit);
    let window = open.view();
    // Shift+Tab leaves the box, which keeps a Tab for itself: a value may have one.
    type_text(window, "\t");
    assert_eq!(data(window).get_plain(), "\\u{0009}");
    let back = SharedString::from(Key::Backtab);
    (window.window()).dispatch_event(WindowEvent::KeyPressed { text: back.clone() });
    (window.window()).dispatch_event(WindowEvent::KeyReleased { text: back });
    type_text(window, "x");
    assert_eq!(data(window).get_plain(), "\\u{0009}", "not in the box");

    let _ = kit.keyboard.taken();
    assert_eq!(kit.main.at_a_send(), AtASend::Takes);
    assert_eq!(make_way(&[&*kit.main]), MadeWay::Clear);
    settle(&surface);
    type_text(window, "x");
    assert_eq!(data(window).get_plain(), "\\u{0009}x");
    assert!(
        kit.keyboard.taken().is_empty(),
        "the keyboard stayed in the window"
    );

    open.left();
    assert_eq!(kit.main.at_a_send(), AtASend::Away);
    // On another page the window holds no box, and gives the keyboard back.
    window.invoke_turn_to(Page::Values);
    open.entered();
    assert_eq!(kit.main.at_a_send(), AtASend::Holds);
}

/// The page names the shortcut and the list behind it is whole, so the window waits
/// for the worker to say which pack is in use.
#[test]
fn the_page_waits_for_the_worker() {
    let _surface = offscreen::start(1240, 760);
    let kit = kit();
    let pack = kit.in_use.lock().expect("a lock").pack.take();
    kit.main.welcome(Box::new(|| {}));
    assert!(kit.main.window().is_none());
    kit.in_use.lock().expect("a lock").pack = pack;
    wait_until(|| kit.main.window().is_some());
    let open = kit.main.window().expect("the window is open");
    assert_eq!(open.view().get_page(), Page::Start);
}
