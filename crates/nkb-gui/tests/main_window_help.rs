//! The page of the help in the main window (`D233`), wired as the program wires
//! it, with no screen: F1 from every page and back, the shortcuts it names, and
//! where its buttons lead.
//!
//! What a topic says is tested in `nkb-adapters` (`help_page`).

// A failed expectation in a test is a failed test.
#![allow(clippy::panic, clippy::expect_used)]

#[allow(dead_code)]
mod keyboard;
#[allow(dead_code)]
mod main_kit;
#[allow(dead_code)]
mod offscreen;

use std::rc::Rc;

use keyboard::{tap_key, tap_with_control, type_text};
use main_kit::{Kit, kit, settle};
use nkb_adapters::help_page::HelpTopic;
use nkb_adapters::settings_page::Topic;
use nkb_adapters::web_page::WebPage;
use nkb_adapters::{default_bindings, i18n};
use nkb_core::hotkeys::{HotkeyAction, HotkeyChord};
use nkb_gui::live::{Command, MainNews};
use nkb_gui::look::{
    HelpBlock, HelpData, HelpKind, MainWindow, Page, SettingsData, ToolsData, Topic as TopicShown,
};
use nkb_gui::main_window::{Elsewhere, Open, Place};
use nkb_gui::web_pages::Online;
use slint::platform::software_renderer::MinimalSoftwareWindow;
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize, Model};

fn data(window: &MainWindow) -> HelpData<'_> {
    window.global::<HelpData<'_>>()
}

/// The window on `place`, the keyboard in it.
fn opened(surface: &Rc<MinimalSoftwareWindow>, kit: &Kit, place: Place) -> Rc<Open> {
    kit.main.open_at(place);
    let open = kit.main.window().expect("the window is open");
    open.take_with(None);
    settle(surface);
    open
}

fn blocks(window: &MainWindow) -> Vec<HelpBlock> {
    data(window).get_blocks().iter().collect()
}

fn topic(window: &MainWindow) -> String {
    window.get_head().name.to_string()
}

#[test]
fn f1_is_the_help_on_the_page_and_escape_goes_back_to_it() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    for (place, page, help) in [
        (Place::Page(Page::Values), Page::Values, "Values"),
        (
            Place::Page(Page::Generators),
            Page::Generators,
            "Generators",
        ),
        (Place::Page(Page::Tools), Page::Tools, "Tools"),
        (
            Place::Setting(Topic::Shortcuts),
            Page::Settings,
            "Shortcuts",
        ),
        (
            Place::Setting(Topic::Packs),
            Page::Settings,
            "Packs of your own",
        ),
        (
            Place::Setting(Topic::Language),
            Page::Settings,
            "First steps",
        ),
    ] {
        let open = opened(&surface, &kit, place);
        let window = open.view();
        tap_key(window, Key::F1);
        settle(&surface);
        assert_eq!(window.get_page(), Page::Help, "{place:?}");
        assert_eq!(topic(window), help, "{place:?}");
        assert!(blocks(window).len() > 2, "{place:?}");

        // A second one is about the help itself, and there is nothing to add.
        tap_key(window, Key::F1);
        assert_eq!(topic(window), help);

        tap_key(window, Key::Escape);
        settle(&surface);
        assert!(open.is_open(), "Esc went back a step, not out");
        assert_eq!(window.get_page(), page, "{place:?}");
    }
    let open = kit.main.window().expect("the window is open");
    tap_key(open.view(), Key::Escape);
    assert!(!open.is_open());
}

/// Turned to like any page, the help is one: Esc closes the window.
#[test]
fn at_the_left_edge_the_help_is_a_page_like_the_others() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = opened(&surface, &kit, Place::Page(Page::Tools));
    let window = open.view();
    tap_key(window, Key::F1);
    // Another page forgets where the help was asked for.
    tap_with_control(window, "2");
    tap_with_control(window, "4");
    settle(&surface);
    assert_eq!(window.get_page(), Page::Help);
    assert_eq!(topic(window), "Tools", "as it was left");
    type_text(window, "emoji");
    assert_eq!(topic(window), "When nothing is typed");
    tap_key(window, Key::Escape);
    assert_eq!(window.get_query(), "", "the search first");
    assert!(open.is_open());
    tap_key(window, Key::Escape);
    assert!(!open.is_open());
}

/// A box of a tool takes nearly every key, and F1 is still the help in it. That a
/// new shortcut keeps every key it waits for is tested with the shortcuts.
#[test]
fn f1_reaches_the_window_from_a_box() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = opened(&surface, &kit, Place::Page(Page::Tools));
    let window = open.view();
    assert!(!window.get_keys_free(), "a box has the keyboard");
    type_text(window, "ab");
    tap_key(window, Key::F1);
    settle(&surface);
    assert_eq!(window.get_page(), Page::Help);
    tap_key(window, Key::Escape);
    settle(&surface);
    let first = window.global::<ToolsData<'_>>().get_boxes().row_data(0);
    let first = first.expect("a box");
    assert_eq!(first.plain, "ab", "F1 typed nothing into it");
}

/// The help names the shortcuts a person has, and follows them while it is open.
#[test]
fn the_shortcuts_on_the_page_are_the_ones_in_effect() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = opened(&surface, &kit, Place::Help(HelpTopic::Shortcuts));
    let window = open.view();
    let keys = |window: &MainWindow| -> Vec<String> {
        let all = blocks(window).into_iter();
        all.filter(|block| block.kind == HelpKind::Keys)
            .map(|block| block.about.to_string())
            .collect()
    };
    assert_eq!(keys(window)[0], "", "nobody has said them yet");

    let chord = HotkeyChord::parse("Ctrl+Shift+F9").expect("a shortcut");
    let (mine, refused) = default_bindings().with(&[(HotkeyAction::NextValue, chord)]);
    assert!(refused.is_empty());
    kit.in_use.lock().expect("the slot").shortcuts = Some(mine);
    kit.main.heard(MainNews::InUse);
    settle(&surface);
    assert_eq!(keys(window)[0], i18n::chord(chord));
    assert!(keys(window).contains(&String::from("F1")));
}

#[test]
fn the_buttons_lead_to_the_settings_and_to_the_website() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = opened(&surface, &kit, Place::Help(HelpTopic::OwnPacks));
    let window = open.view();
    assert_eq!(
        data(window).get_setting(),
        "Open \"Your packs\" in Settings"
    );
    data(window).invoke_read_more();
    assert_eq!(
        kit.went.take(),
        [Elsewhere::Web(Online::Site(WebPage::WriteAPack))]
    );
    *kit.refusal.borrow_mut() = Some(String::from("The browser did not open."));
    data(window).invoke_read_more();
    assert_eq!(window.get_said(), "The browser did not open.");

    data(window).invoke_open_setting();
    settle(&surface);
    assert_eq!(window.get_page(), Page::Settings);
    let settings = window.global::<SettingsData<'_>>();
    assert_eq!(settings.get_topic(), TopicShown::Packs);
    // And the way back to how a pack is written.
    settings.invoke_how_to_write();
    settle(&surface);
    assert_eq!(topic(window), "Packs of your own");
    tap_key(window, Key::Escape);
    assert_eq!(window.get_page(), Page::Settings);

    opened(&surface, &kit, Place::Help(HelpTopic::Values));
    assert_eq!(data(window).get_setting(), "", "nothing to set there");
    data(window).invoke_open_setting();
    assert_eq!(window.get_page(), Page::Help, "so the button does nothing");
    assert_eq!(kit.asked(), Vec::<Command>::new());
}

/// The arrows scroll the text once they are in it, and another topic begins at
/// its top. A low window, so there is something to scroll.
#[test]
fn a_topic_is_read_from_its_top() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = opened(&surface, &kit, Place::Help(HelpTopic::NothingTyped));
    let window = open.view();
    // The window as it stands on a low screen, once all that follows a change has.
    let shown = || {
        let size = LogicalSize::new(1000.0, 440.0);
        (window.window()).dispatch_event(WindowEvent::Resized { size });
        for _ in 0..3 {
            slint::platform::update_timers_and_animations();
            let _ = offscreen::draw(&surface, 1000, 440);
        }
        offscreen::draw(&surface, 1000, 440)
    };
    let _ = shown();
    tap_key(window, Key::Return);
    let top = shown();
    assert!(!window.get_keys_free(), "the text has the arrows");
    for _ in 0..4 {
        tap_key(window, Key::DownArrow);
    }
    assert!(shown() != top, "it scrolled");

    kit.main.open_at(Place::Help(HelpTopic::OnThisComputer));
    open.take_with(None);
    let _ = shown();
    kit.main.open_at(Place::Help(HelpTopic::NothingTyped));
    open.take_with(None);
    let _ = shown();
    tap_key(window, Key::Return);
    assert!(shown() == top, "from its beginning again");
}
