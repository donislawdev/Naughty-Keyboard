//! The page of the tools in the main window (`D207`), wired as the program wires
//! it, with no screen and no system clipboard: what a key, a paste and a click
//! come to, and where the keyboard is.
//!
//! What the page says of a text is tested in `nkb-adapters` (`tools_page`). What
//! this cannot do is read the real clipboard - a test must never touch the
//! owner's - so a paste here reads one of the test's own.

// A failed expectation in a test is a failed test.
#![allow(clippy::panic, clippy::expect_used)]

#[allow(dead_code)]
mod keyboard;
#[allow(dead_code)]
mod main_kit;
#[allow(dead_code)]
mod offscreen;

use std::rc::Rc;
use std::sync::mpsc;
use std::time::Duration;

use keyboard::{tap, tap_key, tap_with, tap_with_control, type_text};
use main_kit::{Kit, kit, settle, wait_until};
use nkb_app::ports::PasteError;
use nkb_core::inspect::Item;
use nkb_gui::look::{MainWindow, Page, SaidKind, SignLine, ToolBox, ToolsData};
use nkb_gui::main_window::{Open, Place};
use slint::platform::Key;
use slint::platform::software_renderer::MinimalSoftwareWindow;
use slint::{ComponentHandle, Model, SharedString};

/// The most a box takes, which the sentences below say too.
const MOST: usize = 65_536;

fn boxes(window: &MainWindow) -> Vec<ToolBox> {
    window
        .global::<ToolsData<'_>>()
        .get_boxes()
        .iter()
        .collect()
}

/// The text of the box at `at`, as a screen reader hears it.
fn held(window: &MainWindow, at: usize) -> String {
    boxes(window)[at].plain.to_string()
}

fn signs(window: &MainWindow) -> Vec<SignLine> {
    window
        .global::<ToolsData<'_>>()
        .get_signs()
        .iter()
        .collect()
}

fn verdict(window: &MainWindow) -> String {
    window.global::<ToolsData<'_>>().get_verdict().to_string()
}

/// The tool whose page is shown.
fn shown(window: &MainWindow) -> String {
    window.get_head().name.to_string()
}

/// The window on the page of the tools, the keyboard in the box of the first.
fn opened(surface: &Rc<MinimalSoftwareWindow>, kit: &Kit) -> Rc<Open> {
    let open = kit.opened();
    settle(surface);
    tap_with_control(open.view(), "3");
    settle(surface);
    assert_eq!(open.view().get_page(), Page::Tools);
    open
}

#[test]
fn a_text_is_typed_and_pasted_and_every_character_of_it_is_listed() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = opened(&surface, &kit);
    let window = open.view();
    assert_eq!(shown(window), "Inspect a text");
    assert_eq!(boxes(window).len(), 1);
    assert!(signs(window).is_empty());
    let data = window.global::<ToolsData<'_>>();
    assert_ne!(data.get_nothing(), "", "an empty page says what to do");

    // Typed at once: the keyboard is in the box, and the search stays empty.
    type_text(window, "Cafe\u{301}");
    let of = &boxes(window)[0];
    assert_eq!(window.get_query(), "");
    assert_eq!(
        [&of.characters, &of.code_points, &of.bytes, &of.units],
        ["4", "5", "6", "5"]
    );
    assert_eq!(data.get_nothing(), "");
    let rows = signs(window);
    assert_eq!(rows.len(), 5);
    assert_eq!(rows[4].name, "COMBINING ACUTE ACCENT");
    assert_eq!(rows[4].lead, "", "it belongs to the letter before it");

    // Backspace takes what a person sees as one character.
    tap_key(window, Key::Backspace);
    assert_eq!(signs(window).len(), 3);

    // The paste key brings the clipboard as the system keeps it, read once and
    // for as much as the box has room for.
    kit.clipboard.holds(Ok(vec![Item::LoneSurrogate(0xD800)]));
    tap_with_control(window, "v");
    assert_eq!(kit.clipboard.reads(), [MOST - 3]);
    let last = signs(window).pop().expect("a fourth row");
    assert!(last.broken);
    assert_eq!(last.code, "U+D800");

    // Enter is a new line of the text, and uses no value.
    tap_key(window, Key::Return);
    assert_eq!(signs(window).pop().expect("a fifth row").code, "U+000A");
    assert!(kit.asked().is_empty());

    // Clear, and the box waits for the next text. Escape closes the window.
    data.invoke_clear(0);
    assert_eq!(held(window, 0), "");
    settle(&surface);
    type_text(window, "x");
    assert_eq!(held(window, 0), "x");
    tap_key(window, Key::Escape);
    assert!(kit.main.window().is_none());
    assert_eq!(kit.keyboard.taken(), ["give back"]);
}

/// A paste that brings nothing says why, and the sentence goes with the next
/// change of the text.
#[test]
fn a_paste_that_brings_nothing_says_why() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = opened(&surface, &kit);
    let window = open.view();
    let data = window.global::<ToolsData<'_>>();
    let said = [
        (
            Err(PasteError::NoText),
            SaidKind::Warn,
            "The clipboard holds no text, so nothing was pasted.",
        ),
        (
            Err(PasteError::TooLong),
            SaidKind::Warn,
            "Nothing was pasted: with the text in the clipboard, the box would hold more than 65536 code points.",
        ),
        (
            Err(PasteError::Busy),
            SaidKind::Warn,
            "Another program is using the clipboard, so nothing was pasted. Paste again in a moment.",
        ),
        (
            Err(PasteError::NotUtf8),
            SaidKind::Warn,
            "The text in the clipboard is not valid UTF-8, so nothing was pasted. To see its bytes, save it to a file and give the file to nkb tool inspect --file.",
        ),
        (
            Err(PasteError::Failed {
                detail: "the display went away".to_owned(),
            }),
            SaidKind::Bad,
            "The clipboard could not be read: the display went away. Nothing was pasted.",
        ),
        (
            Ok(Vec::new()),
            SaidKind::Warn,
            "The clipboard holds no text, so nothing was pasted.",
        ),
    ];
    for (read, kind, sentence) in said {
        kit.clipboard.holds(read);
        data.invoke_paste(0);
        assert_eq!(window.get_said(), sentence);
        assert_eq!(window.get_said_kind(), kind, "{sentence}");
        assert_eq!(held(window, 0), "");
    }
    settle(&surface);
    type_text(window, "x");
    assert_eq!(window.get_said(), "", "it was about the text before");

    // A full box says so without a read, and keeps what it holds.
    kit.clipboard.holds(Ok(vec![Item::Scalar('a'); MOST - 1]));
    data.invoke_paste(0);
    assert_eq!(signs(window).len(), MOST);
    let reads = kit.clipboard.reads().len();
    data.invoke_paste(0);
    assert_eq!(kit.clipboard.reads().len(), reads);
    assert_eq!(window.get_said_kind(), SaidKind::Warn);
    assert!(window.get_said().contains("65536"), "{}", window.get_said());
    assert_eq!(boxes(window)[0].code_points, "65536");
}

#[test]
fn the_comparison_waits_for_both_texts_and_then_says_what_differs() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = opened(&surface, &kit);
    let window = open.view();
    let tab = SharedString::from(Key::Tab);
    let data = window.global::<ToolsData<'_>>();

    // Ctrl+Tab is the next tool, from the box of the one before.
    tap_with_control(window, &tab);
    settle(&surface);
    assert_eq!(shown(window), "Compare two texts");
    assert_eq!(boxes(window).len(), 2);
    assert!(data.get_comparing());
    assert_eq!(verdict(window), "");
    assert_eq!(
        data.get_nothing(),
        "Type or paste two texts to compare them."
    );

    type_text(window, "Caf\u{E9}");
    assert_eq!(
        data.get_nothing(),
        "Type or paste the second text to compare the two."
    );
    assert!(boxes(window)[1].next, "its button is the main one now");
    tap(window, &tab);
    settle(&surface);
    type_text(window, "Cafe\u{301}");
    assert_eq!(
        [held(window, 0), held(window, 1)].map(|text| text.is_empty()),
        [false, false],
        "Tab goes from the first box to the second"
    );
    assert_ne!(verdict(window), "");
    assert!(!data.get_same());
    let rows = signs(window);
    assert_eq!(rows.len(), 4, "a heading and three characters");
    assert!(rows[0].heading);
    assert_eq!(
        rows[0].name,
        "From character 4 in the first text and 4 in the second"
    );

    data.invoke_clear(1);
    assert_eq!(verdict(window), "");
    settle(&surface);
    type_text(window, "Caf\u{E9}");
    assert!(data.get_same());
    assert!(signs(window).is_empty());
    assert_eq!(kit.clipboard.reads(), [0_usize; 0], "nothing read it");

    // Round to the first tool again, and back.
    tap_with_control(window, &tab);
    settle(&surface);
    assert_eq!(shown(window), "Inspect a text");
    tap_with_control(window, &SharedString::from(Key::Backtab));
    settle(&surface);
    assert_eq!(shown(window), "Compare two texts");
}

/// The list of the tools answers like every other list of the window, and Enter
/// in it goes to the box.
#[test]
fn the_list_of_tools_is_searched_and_walked_like_every_other() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = opened(&surface, &kit);
    let window = open.view();
    tap_with_control(window, "f");
    type_text(window, "compare");
    assert_eq!(window.get_query(), "compare");
    let found: Vec<_> = window
        .get_lines()
        .iter()
        .filter(|line| !line.group)
        .map(|line| line.name.to_string())
        .collect();
    assert_eq!(found, ["Compare two texts"]);
    assert_eq!(shown(window), "Compare two texts");
    tap_key(window, Key::Return);
    settle(&surface);
    type_text(window, "a");
    assert_eq!(held(window, 0), "a", "the keyboard is in the box");
}

/// The window is made at every opening, and a text pasted to be looked at is
/// still wanted after a look at another window.
#[test]
fn the_texts_are_there_again_at_the_next_opening() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = opened(&surface, &kit);
    tap_with_control(open.view(), &SharedString::from(Key::Tab));
    settle(&surface);
    type_text(open.view(), "left here");
    open.close();
    drop(open);
    slint::platform::update_timers_and_animations();
    assert!(kit.main.window().is_none());

    // From the small window, straight to the page of the tools.
    kit.main.open_at(Place::Page(Page::Tools));
    let open = kit.main.window().expect("the window is open");
    open.take_with(None);
    settle(&surface);
    let window = open.view();
    assert_eq!(window.get_page(), Page::Tools);
    assert_eq!(shown(window), "Compare two texts");
    assert_eq!(held(window, 0), "left here");
    type_text(window, "!");
    assert_eq!(held(window, 0), "left here!");

    // And while it stands open on another page.
    tap_with_control(window, "1");
    assert_eq!(window.get_page(), Page::Values);
    kit.main.open_at(Place::Page(Page::Tools));
    assert_eq!(window.get_page(), Page::Tools);
}

/// The list under the boxes is longer than a screen, and the arrows of the box
/// scroll it.
#[test]
fn the_characters_of_a_long_text_scroll_and_a_new_text_starts_at_its_top() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = opened(&surface, &kit);
    let window = open.view();
    let long: Vec<Item> = "0123456789abcdefghijklmnopqrstuvwxyz"
        .chars()
        .cycle()
        .take(MOST)
        .map(Item::Scalar)
        .collect();
    kit.clipboard.holds(Ok(long));
    tap_with_control(window, "v");
    let draw = |name: &str| {
        settle(&surface);
        let picture = offscreen::draw(&surface, 1240, 760);
        offscreen::save(&picture, 1240, 760, &format!("main-tools-{name}.png"));
        picture
    };
    let top = draw("long-top");
    assert_eq!(
        boxes(window)[0].left_out,
        "showing 100 of 65536 code points"
    );
    let press = |key: Key| tap_key(window, key);
    press(Key::UpArrow);
    assert!(draw("long-top") == top, "there is nothing above the first");
    press(Key::DownArrow);
    let one_down = draw("long-one-down");
    assert!(one_down != top);
    press(Key::UpArrow);
    assert!(draw("long-top") == top);
    press(Key::PageDown);
    let page_down = draw("long-page-down");
    assert!(page_down != top && page_down != one_down);
    press(Key::End);
    let end = draw("long-end");
    press(Key::PageDown);
    assert!(draw("long-end") == end, "there is nothing under the last");
    press(Key::Home);
    assert!(draw("long-top") == top);

    // Another tool and back: its list is read from the top.
    press(Key::End);
    settle(&surface);
    let tab = SharedString::from(Key::Tab);
    tap_with_control(window, &tab);
    settle(&surface);
    tap_with(window, Key::Control, &tab);
    assert!(draw("long-top-again") == top);
}

/// A program that holds the clipboard and does not answer must not freeze the
/// window.
#[test]
fn a_slow_clipboard_says_so_and_the_paste_lands_when_it_answers() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = opened(&surface, &kit);
    let window = open.view();
    let data = window.global::<ToolsData<'_>>();
    kit.main.set_paste_wait(Duration::ZERO);
    let (answer, held_back) = mpsc::channel();
    kit.clipboard.waits_for(held_back);

    data.invoke_paste(0);
    assert_eq!(window.get_said(), "Reading the clipboard.");
    assert_eq!(window.get_said_kind(), SaidKind::Info);
    data.invoke_paste(0);
    wait_until(|| !kit.clipboard.reads().is_empty());
    answer
        .send(Ok(vec![Item::Scalar('z')]))
        .expect("the read waits");
    wait_until(|| held(window, 0) == "z");
    assert_eq!(
        kit.clipboard.reads().len(),
        1,
        "a second paste waits for the first"
    );
    assert_eq!(window.get_said(), "");

    // One that comes after the window went lands nowhere, and the text it would
    // have joined is there at the next opening.
    let (late, held_back) = mpsc::channel();
    kit.clipboard.waits_for(held_back);
    data.invoke_paste(0);
    open.close();
    wait_until(|| kit.clipboard.reads().len() == 2);
    late.send(Ok(vec![Item::Scalar('y')])).expect("it waits");
    std::thread::sleep(Duration::from_millis(50));
    slint::platform::update_timers_and_animations();
    kit.main.open_at(Place::Page(Page::Tools));
    let open = kit.main.window().expect("the window is open");
    assert_eq!(held(open.view(), 0), "z");
}
