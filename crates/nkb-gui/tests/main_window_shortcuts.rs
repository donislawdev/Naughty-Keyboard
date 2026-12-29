//! The page of the shortcuts in the main window (`D228`, `D235`), wired as the
//! program wires it, with no screen, no keyboard of a person and no worker: what
//! each step asks the worker for, what its answers do, and above all that the
//! program's own shortcuts are always taken again.
//!
//! What a row says is tested in `nkb-adapters` (`shortcuts_page`), and what the
//! worker does with a command in `live/taking.rs`.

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

use keyboard::{tap, tap_key, tap_with_control};
use main_kit::{Kit, kit, settle, wait_until};
use nkb_adapters::ChordHeld;
use nkb_adapters::default_bindings;
use nkb_adapters::i18n;
use nkb_adapters::settings_page::Topic;
use nkb_adapters::shortcuts_page::{ChangedIn, DesktopNow, ShortcutsNow};
use nkb_app::ShortcutChange;
use nkb_app::ports::{GivenShortcut, ShortcutRegistration};
use nkb_core::hotkeys::{Bindings, HotkeyAction, HotkeyChord, Refusal, Refused};
use nkb_gui::live::{Command, ShortcutsNews};
use nkb_gui::look::{Page, SaidKind, SettingsData, ShortcutLine};
use nkb_gui::main_window::{Open, Place};
use slint::platform::software_renderer::MinimalSoftwareWindow;
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, Model};

const FIRST: HotkeyAction = HotkeyAction::READING_ORDER[0];

fn chord(text: &str) -> HotkeyChord {
    HotkeyChord::parse(text).expect("a chord the test writes reads")
}

fn of(bindings: Bindings) -> ShortcutsNow {
    ShortcutsNow {
        bindings,
        registered: bindings
            .as_slice()
            .iter()
            .map(|(action, held)| (*action, *held, ShortcutRegistration::Registered))
            .collect(),
        desktop: None,
    }
}

fn now() -> ShortcutsNow {
    of(default_bindings())
}

/// The table with one other shortcut for the first action.
fn other(keys: &str) -> Bindings {
    default_bindings().with(&[(FIRST, chord(keys))]).0
}

fn changed(keys: &str) -> ShortcutsNews {
    ShortcutsNews::Changed {
        action: FIRST,
        change: ShortcutChange::Changed {
            bindings: other(keys),
            also: Vec::new(),
            unchecked: None,
            risk: None,
        },
        not_saved: None,
    }
}

/// The window on the page, the worker having said how the shortcuts stand.
fn opened(surface: &Rc<MinimalSoftwareWindow>, kit: &Kit) -> Rc<Open> {
    kit.main.open_at(Place::Setting(Topic::Shortcuts));
    let open = kit.main.window().expect("the window is open");
    open.take_with(None);
    settle(surface);
    let _ = kit.keyboard.taken();
    assert_eq!(kit.asked(), [Command::Shortcuts], "how they stand is asked");
    kit.main.heard_of_shortcuts(ShortcutsNews::Stand(now()));
    settle(surface);
    open
}

/// The keyboard on the keys of the first shortcut, and new ones waited for.
fn waiting(surface: &Rc<MinimalSoftwareWindow>, kit: &Kit) -> Rc<Open> {
    let open = opened(surface, kit);
    tap_key(open.view(), Key::Return);
    settle(surface);
    tap_key(open.view(), Key::Return);
    assert_eq!(kit.asked(), [Command::Pause]);
    kit.main.heard_of_shortcuts(ShortcutsNews::GivenBack(now()));
    settle(surface);
    assert!(row(&open, 0).waits, "nothing is waited for");
    open
}

fn data(open: &Open) -> SettingsData<'_> {
    open.view().global::<SettingsData<'_>>()
}

fn row(open: &Open, at: usize) -> ShortcutLine {
    data(open).get_shortcuts().row_data(at).expect("a row")
}

/// What the worker is asked for once some time has passed.
fn asked_once_waited(kit: &Kit) -> Vec<Command> {
    let asked = RefCell::default();
    wait_until(|| {
        let mut asked = asked.borrow_mut();
        *asked = kit.asked();
        !asked.is_empty()
    });
    asked.into_inner()
}

/// What the worker is asked for whenever the shortcuts are taken again.
const TAKEN_AGAIN: [Command; 2] = [Command::Resume, Command::Shortcuts];

#[test]
fn a_new_shortcut_is_waited_for_once_the_programs_own_are_given_back() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = opened(&surface, &kit);
    assert_eq!(
        data(&open).get_shortcuts().row_count(),
        HotkeyAction::ALL.len()
    );
    assert_eq!(
        row(&open, 0).keys,
        i18n::chord(default_bindings().chord(FIRST)).as_str()
    );
    assert!(!data(&open).get_shortcuts_changed());

    tap_key(open.view(), Key::Return);
    settle(&surface);
    assert!(
        kit.asked().is_empty(),
        "the keyboard came, nothing was clicked"
    );
    tap(open.view(), " ");
    assert_eq!(kit.asked(), [Command::Pause]);
    kit.keys.held.set(ChordHeld::Chord(chord("Ctrl+Shift+F7")));
    tap(open.view(), "X");
    assert!(
        kit.asked().is_empty(),
        "the shortcuts are not given back yet"
    );
    kit.main.heard_of_shortcuts(ShortcutsNews::GivenBack(now()));
    settle(&surface);

    tap_key(open.view(), Key::Shift);
    assert!(kit.asked().is_empty(), "a modifier is half a shortcut");
    tap(open.view(), "X");
    let asked = Command::Shortcut {
        action: FIRST,
        chord: Some(chord("Ctrl+Shift+F7")),
    };
    assert_eq!(
        kit.asked(),
        [asked],
        "taken again, it would type a value now"
    );
    kit.main.heard_of_shortcuts(changed("Ctrl+Shift+F7"));
    assert_eq!(
        row(&open, 0).keys,
        i18n::chord(chord("Ctrl+Shift+F7")).as_str()
    );
    assert!(!row(&open, 0).waits);
    assert_eq!(open.view().get_said_kind(), SaidKind::Good);
    assert!(data(&open).get_shortcuts_changed());
    assert!(kit.asked().is_empty(), "the keys are still down");

    kit.keys.held.set(ChordHeld::NoKey);
    assert_eq!(asked_once_waited(&kit), TAKEN_AGAIN);
    std::thread::sleep(std::time::Duration::from_millis(120));
    slint::platform::update_timers_and_animations();
    assert!(kit.asked().is_empty(), "taken again twice");
}

/// The key that began it is still down when the wait begins, and Space is a key
/// a shortcut may end with.
#[test]
fn a_key_that_is_only_held_is_no_new_shortcut() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = opened(&surface, &kit);
    tap_key(open.view(), Key::Return);
    settle(&surface);
    let space = slint::SharedString::from(" ");
    let press = |event| open.view().window().dispatch_event(event);
    press(WindowEvent::KeyPressed {
        text: space.clone(),
    });
    press(WindowEvent::KeyPressRepeated {
        text: space.clone(),
    });
    assert_eq!(kit.asked(), [Command::Pause], "a click for each repeat");
    kit.main.heard_of_shortcuts(ShortcutsNews::GivenBack(now()));
    kit.keys.held.set(ChordHeld::Chord(chord("Space")));
    press(WindowEvent::KeyPressRepeated {
        text: space.clone(),
    });
    assert!(kit.asked().is_empty());
    assert!(row(&open, 0).waits);
    press(WindowEvent::KeyReleased { text: space });
}

/// A release that went to another window is never seen here.
#[test]
fn keys_that_seem_to_stay_down_do_not_keep_the_shortcuts_away() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = waiting(&surface, &kit);
    kit.keys.held.set(ChordHeld::Chord(chord("Ctrl+Shift+F7")));
    tap(open.view(), "X");
    assert_eq!(kit.asked().len(), 1);
    assert_eq!(asked_once_waited(&kit), TAKEN_AGAIN);
}

#[test]
fn esc_keeps_the_shortcut_and_the_window() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = waiting(&surface, &kit);
    tap_key(open.view(), Key::Escape);
    assert_eq!(kit.asked(), TAKEN_AGAIN);
    assert!(!row(&open, 0).waits);

    // Before the worker has given the shortcuts back, too.
    tap_key(open.view(), Key::Return);
    assert_eq!(kit.asked(), [Command::Pause]);
    tap_key(open.view(), Key::Escape);
    assert_eq!(kit.asked(), TAKEN_AGAIN);
    kit.main.heard_of_shortcuts(ShortcutsNews::GivenBack(now()));
    assert!(!row(&open, 0).waits, "waited for after Esc");
    assert!(open.is_open());

    tap_key(open.view(), Key::Escape);
    assert!(!open.is_open());
    assert!(kit.asked().is_empty(), "nothing was given back");
}

/// 🔴 The promise of the page: whatever ends the wait, the program's own
/// shortcuts are asked for again, once.
#[test]
fn whatever_ends_the_wait_the_shortcuts_are_taken_again() {
    type Goes = fn(&Rc<MinimalSoftwareWindow>, &Open);
    let ways: [(&str, Goes); 6] = [
        ("another window", |_, open| open.left()),
        ("the closing", |_, open| open.close()),
        ("another page", |_, open| {
            open.view().invoke_turn_to(Page::Tools);
        }),
        ("another topic", |_, open| open.view().invoke_pick(0)),
        ("another shortcut", |surface, open| {
            tap_with_tab(open);
            settle(surface);
        }),
        ("the list", |surface, open| {
            tap_with_control_f(open);
            open.view().invoke_focus_keys();
            settle(surface);
        }),
    ];
    let surface = offscreen::start(1240, 760);
    for (way, goes) in ways {
        let kit = kit();
        let open = waiting(&surface, &kit);
        goes(&surface, &open);
        assert_eq!(kit.asked(), TAKEN_AGAIN, "{way}");
        kit.main.close();
        assert!(kit.asked().is_empty(), "{way}: taken again twice");
    }
}

/// The toolkit moves the keyboard, which is what the Tab key does where nothing
/// takes it. While a shortcut is waited for, Tab is one of its keys.
fn tap_with_tab(open: &Open) {
    open.view().invoke_focus_keys();
}

fn tap_with_control_f(open: &Open) {
    // Taken by the wait as any other key, and no shortcut with the keys up.
    tap_with_control(open.view(), "f");
    assert_eq!(open.view().get_page(), Page::Settings);
}

#[test]
fn what_is_refused_stays_at_the_shortcut_and_what_is_not_saved_is_said() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = waiting(&surface, &kit);
    kit.keys.held.set(ChordHeld::SeveralKeys);
    tap(open.view(), "x");
    let note = row(&open, 0);
    assert_eq!(note.kind, SaidKind::Bad);
    assert!(note.waits, "one more try: {}", note.note);

    kit.keys.held.set(ChordHeld::Chord(chord("Ctrl+Shift+F8")));
    tap(open.view(), "x");
    kit.keys.held.set(ChordHeld::NoKey);
    assert_eq!(kit.asked().len(), 1);
    kit.main.heard_of_shortcuts(ShortcutsNews::Changed {
        action: FIRST,
        change: ShortcutChange::Refused(Refused {
            action: FIRST,
            chord: chord("Ctrl+Shift+F8"),
            why: Refusal::SameAs(HotkeyAction::RepeatLast),
        }),
        not_saved: None,
    });
    assert_eq!(row(&open, 0).kind, SaidKind::Bad);
    assert!(open.view().get_said().is_empty(), "said twice");
    assert_eq!(
        row(&open, 0).keys,
        i18n::chord(default_bindings().chord(FIRST)).as_str()
    );

    kit.main.heard_of_shortcuts(ShortcutsNews::Changed {
        action: FIRST,
        change: ShortcutChange::Changed {
            bindings: other("Ctrl+Shift+F8"),
            also: Vec::new(),
            unchecked: None,
            risk: None,
        },
        not_saved: Some(String::from("The disk is full.")),
    });
    assert_eq!(open.view().get_said_kind(), SaidKind::Warn);
    assert!(open.view().get_said().ends_with("The disk is full."));
}

#[test]
fn a_default_given_back_needs_no_key_and_pauses_nothing() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = opened(&surface, &kit);
    data(&open).invoke_restore_shortcuts();
    assert!(kit.asked().is_empty(), "they are the default ones");
    kit.main
        .heard_of_shortcuts(ShortcutsNews::Stand(of(other("Ctrl+Shift+F7"))));
    assert!(!row(&open, 0).restore.is_empty());
    assert!(row(&open, 1).restore.is_empty());

    let one = Command::Shortcut {
        action: FIRST,
        chord: None,
    };
    data(&open).invoke_restore_shortcut(0);
    assert_eq!(kit.asked(), std::slice::from_ref(&one));
    data(&open).invoke_restore_shortcut(0);
    assert!(kit.asked().is_empty(), "asked for twice");
    kit.main.heard_of_shortcuts(ShortcutsNews::Changed {
        action: FIRST,
        change: ShortcutChange::Changed {
            bindings: default_bindings(),
            also: Vec::new(),
            unchecked: None,
            risk: None,
        },
        not_saved: None,
    });
    assert_eq!(kit.asked(), [Command::Shortcuts], "how it fared");
    assert!(!data(&open).get_shortcuts_changed());

    // All of them, in the middle of a wait for one.
    kit.main
        .heard_of_shortcuts(ShortcutsNews::Stand(of(other("Ctrl+Shift+F7"))));
    data(&open).invoke_change_shortcut(3);
    kit.main
        .heard_of_shortcuts(ShortcutsNews::GivenBack(of(other("Ctrl+Shift+F7"))));
    assert_eq!(kit.asked(), [Command::Pause]);
    data(&open).invoke_restore_shortcuts();
    let [resume, shortcuts] = TAKEN_AGAIN;
    assert_eq!(kit.asked(), [resume, shortcuts, Command::DefaultShortcuts]);
    kit.main
        .heard_of_shortcuts(ShortcutsNews::Defaults { not_saved: None });
    assert_eq!(kit.asked(), [Command::Shortcuts]);
    assert_eq!(open.view().get_said_kind(), SaidKind::Good);
    settle(&surface);
}

/// The window may be closed by the time the worker has saved.
#[test]
fn an_answer_that_comes_late_is_said_in_the_small_window() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = opened(&surface, &kit);
    open.close();
    kit.main.heard_of_shortcuts(ShortcutsNews::Stand(now()));
    assert!(kit.said.borrow().is_empty());
    kit.main.heard_of_shortcuts(changed("Ctrl+Shift+F7"));
    assert_eq!(kit.said.borrow().len(), 1);
    let keys = i18n::chord(chord("Ctrl+Shift+F7"));
    assert!(kit.said.borrow()[0].contains(&keys));
    kit.main
        .heard_of_shortcuts(ShortcutsNews::Defaults { not_saved: None });
    assert_eq!(kit.said.borrow().len(), 2);
}

/// The arrows go from one shortcut to the next, and the row comes into sight.
#[test]
fn the_arrows_go_from_one_shortcut_to_the_next() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = opened(&surface, &kit);
    tap_key(open.view(), Key::Return);
    settle(&surface);
    let last = HotkeyAction::ALL.len() - 1;
    for _ in 0..last + 3 {
        tap_key(open.view(), Key::DownArrow);
        settle(&surface);
    }
    tap_key(open.view(), Key::Return);
    assert_eq!(kit.asked(), [Command::Pause]);
    kit.main.heard_of_shortcuts(ShortcutsNews::GivenBack(now()));
    assert!(row(&open, last).waits);
    tap_key(open.view(), Key::Escape);
    let _ = kit.asked();
    tap_key(open.view(), Key::UpArrow);
    settle(&surface);
    tap_key(open.view(), Key::Return);
    kit.main.heard_of_shortcuts(ShortcutsNews::GivenBack(now()));
    assert!(row(&open, last - 1).waits);
    tap_key(open.view(), Key::Escape);
    let _ = kit.asked();
    tap_key(open.view(), Key::LeftArrow);
    settle(&surface);
    assert!(open.view().get_keys_free(), "back in the list");
}

#[test]
fn a_menu_that_may_open_is_said_once() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    *kit.keys.menu_fails.borrow_mut() = Some(String::from("no such window"));
    let open = waiting(&surface, &kit);
    assert!(open.view().get_said().contains("no such window"));
    assert_eq!(open.view().get_said_kind(), SaidKind::Warn);
    tap_key(open.view(), Key::Escape);
    tap_key(open.view(), Key::Return);
    assert!(open.view().get_said().is_empty());
    assert_eq!(kit.keys.menus.get(), 1);
}

/// Where the desktop gives the shortcuts, or the system does not say which keys
/// are held, the page shows them and changes none.
#[test]
fn where_they_are_changed_elsewhere_the_page_only_shows_them() {
    let surface = offscreen::start(1240, 760);
    for changed_in in [ChangedIn::Desktop, ChangedIn::File] {
        let kit = kit();
        kit.keys.changed_in.set(changed_in);
        let open = opened(&surface, &kit);
        if changed_in == ChangedIn::Desktop {
            let desktop = |standing| DesktopNow {
                given: vec![(
                    FIRST,
                    GivenShortcut {
                        words: String::from("Press Meta+N"),
                        chord: None,
                    },
                )],
                waiting: false,
                standing,
            };
            kit.main
                .heard_of_shortcuts(ShortcutsNews::Stand(ShortcutsNow {
                    desktop: Some(desktop(Some(String::from("It asks you.")))),
                    ..now()
                }));
            assert_eq!(data(&open).get_shortcuts_standing(), "It asks you.");
            kit.main
                .heard_of_shortcuts(ShortcutsNews::Desktop(desktop(None)));
            assert_eq!(data(&open).get_shortcuts_standing(), "");
            assert_eq!(row(&open, 0).keys, "Press Meta+N");
        }
        assert!(!data(&open).get_shortcuts_here());
        settle(&surface);
        tap_key(open.view(), Key::Return);
        settle(&surface);
        assert!(!data(&open).get_wanted(), "the keyboard went nowhere");
        tap_key(open.view(), Key::Return);
        data(&open).invoke_change_shortcut(0);
        data(&open).invoke_restore_shortcut(0);
        data(&open).invoke_restore_shortcuts();
        assert!(kit.asked().is_empty(), "{changed_in:?}");
        kit.main.close();
    }
}
