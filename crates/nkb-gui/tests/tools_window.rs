//! The Tools window as the product wires it (`D207`), with no screen and no
//! system clipboard: what a key, a paste and a click on the list of tools do
//! to what the window shows, and where the keyboard goes on closing.
//!
//! # What it cannot
//!
//! Read the real clipboard - a test must never touch the owner's clipboard
//! (`clipboard.rs`), so the paste reads a clipboard of the test's own - nor
//! move a real focus. Both are measured on each system (etap 4 of
//! `docs/plan-zakladka-tools.md`).

#![allow(clippy::panic, clippy::expect_used)]

#[allow(dead_code)]
mod offscreen;

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use nkb_app::ports::{ClipboardReader, PasteError};
use nkb_core::inspect::Item;
use nkb_gui::packs::Keyboard;
use nkb_gui::tools::{BoxId, Tools};
use nkb_gui::{Fact, ToolsWindow};
use slint::Model;

#[derive(Default)]
struct Recorded {
    keyboard: RefCell<Vec<&'static str>>,
}

struct Keys(Rc<Recorded>);

impl Keyboard for Keys {
    fn remember(&self) {
        self.0.keyboard.borrow_mut().push("remember");
    }
    fn take(&self, _window: Option<u64>) -> Result<(), String> {
        self.0.keyboard.borrow_mut().push("take");
        Ok(())
    }
    fn give_back(&self, _window: Option<u64>) -> Result<(), String> {
        self.0.keyboard.borrow_mut().push("give back");
        Ok(())
    }
}

type Read = Result<Vec<Item>, PasteError>;

/// The test's own clipboard: what each read brings, in turn, and how many
/// reads there were. A read may wait for the test to answer it.
#[derive(Default)]
struct Clipboard {
    answers: Mutex<VecDeque<Read>>,
    held: Mutex<Option<Receiver<Read>>>,
    reads: Mutex<Vec<usize>>,
}

impl Clipboard {
    fn holds(&self, read: Read) {
        self.answers.lock().expect("answers").push_back(read);
    }
    fn reads(&self) -> Vec<usize> {
        self.reads.lock().expect("reads").clone()
    }
}

impl ClipboardReader for Clipboard {
    fn read_text(&self, most: usize) -> Read {
        self.reads.lock().expect("reads").push(most);
        let held = self.held.lock().expect("held").take();
        if let Some(answer) = held {
            return answer.recv().unwrap_or(Err(PasteError::NoText));
        }
        self.answers
            .lock()
            .expect("answers")
            .pop_front()
            .unwrap_or(Err(PasteError::NoText))
    }
}

struct Opened {
    tools: Rc<Tools>,
    keyboard: Rc<Recorded>,
    clipboard: Arc<Clipboard>,
}

fn opened() -> Opened {
    let keyboard = Rc::new(Recorded::default());
    let clipboard = Arc::new(Clipboard::default());
    let tools = Tools::new(
        ToolsWindow::new().expect("the Tools window must build"),
        Box::new(Keys(Rc::clone(&keyboard))),
        Arc::clone(&clipboard) as Arc<dyn ClipboardReader>,
        Box::new(|line| panic!("nothing is said in the palette: {line}")),
    );
    // A paste lands at once, however slow the build that runs the test.
    tools.set_paste_wait(Duration::from_secs(60));
    tools.open();
    Opened {
        tools,
        keyboard,
        clipboard,
    }
}

fn press(window: &ToolsWindow, into: BoxId, text: &str, control: bool) -> bool {
    let (text, alt, shift, meta) = (text.into(), false, false, false);
    match into {
        BoxId::Inspect => window.invoke_inspect_pressed(text, control, alt, shift, meta),
        BoxId::First => window.invoke_first_pressed(text, control, alt, shift, meta),
        BoxId::Second => window.invoke_second_pressed(text, control, alt, shift, meta),
    }
}

fn typed(window: &ToolsWindow, into: BoxId, text: &str) {
    for character in text.chars() {
        assert!(press(window, into, &character.to_string(), false));
    }
}

fn key(name: slint::platform::Key) -> String {
    slint::SharedString::from(name).to_string()
}

fn facts(model: &slint::ModelRc<Fact>) -> Vec<(String, String)> {
    model
        .iter()
        .map(|fact| (fact.label.to_string(), fact.value.to_string()))
        .collect()
}

fn notes(window: &ToolsWindow) -> Vec<String> {
    window
        .get_notes()
        .iter()
        .map(|note| note.to_string())
        .collect()
}

#[test]
fn the_inspector_shows_what_is_typed_and_pasted_and_the_keyboard_goes_back() {
    let _surface = offscreen::start(840, 640);
    let Opened {
        tools,
        keyboard,
        clipboard,
    } = opened();
    let window = tools.window();

    // ---- labelled once, empty, facts standing from the start ----------------
    assert_eq!(window.get_window_title(), "Naughty Keyboard - Tools");
    assert_eq!(window.get_tools().row_count(), 2);
    assert_eq!(window.get_tool(), 0);
    assert!(window.get_inspect_text().empty);
    assert_eq!(window.get_inspect_count(), 0);
    assert_eq!(
        facts(&window.get_inspect_facts())[0].1,
        "graphemes: 0, code points: 0, bytes: 0, UTF-16 units: 0"
    );
    assert_eq!(
        *keyboard.keyboard.borrow(),
        ["remember"],
        "remembered before showing - taken once the window has a handle, \
         which a window without a screen never has"
    );

    // ---- typed: the box, the facts and the rows in view ---------------------
    typed(window, BoxId::Inspect, "Cafe\u{301}");
    assert_eq!(window.get_inspect_text().shown, "Cafe\u{301}");
    assert!(!window.get_inspect_text().empty);
    assert_eq!(window.get_inspect_count(), 5);
    assert_eq!(
        facts(&window.get_inspect_facts())[0].1,
        "graphemes: 4, code points: 5, bytes: 6, UTF-16 units: 5"
    );
    window.invoke_inspect_viewed(0.0, 10.0);
    let rows: Vec<(String, String)> = window
        .get_inspect_rows()
        .iter()
        .map(|row| (row.lead.to_string(), row.name.to_string()))
        .collect();
    assert_eq!(rows.len(), 5);
    assert_eq!(
        rows[4],
        (String::new(), "COMBINING ACUTE ACCENT".to_owned()),
        "the accent belongs to the cluster before it"
    );

    // ---- Backspace takes what a person sees as one character ----------------
    assert!(press(
        window,
        BoxId::Inspect,
        &key(slint::platform::Key::Backspace),
        false
    ));
    assert_eq!(window.get_inspect_count(), 3);

    // ---- the paste key: the clipboard as the system keeps it ---------------
    clipboard.holds(Ok(vec![Item::LoneSurrogate(0xD800)]));
    assert!(press(window, BoxId::Inspect, "v", true));
    assert_eq!(
        tools.items(BoxId::Inspect),
        [
            Item::Scalar('C'),
            Item::Scalar('a'),
            Item::Scalar('f'),
            Item::LoneSurrogate(0xD800)
        ]
    );
    assert_eq!(
        clipboard.reads(),
        [65_536 - 3],
        "read once, for as much as the box has room for"
    );
    let last = window.get_inspect_rows().row_data(3).expect("a fourth row");
    assert!(last.broken);
    assert_eq!(last.name, "<surrogate-D800> (a lone surrogate)");

    // ---- what a paste that brings nothing says ------------------------------
    let said = [
        (
            Err(PasteError::NoText),
            "The clipboard holds no text, so nothing was pasted.",
        ),
        (
            Err(PasteError::TooLong),
            "Nothing was pasted: with the text in the clipboard, the box would hold more than 65536 code points.",
        ),
        (
            Err(PasteError::Busy),
            "Another program is using the clipboard, so nothing was pasted. Paste again in a moment.",
        ),
        (
            Err(PasteError::NotUtf8),
            "The text in the clipboard is not valid UTF-8, so nothing was pasted. To see its bytes, save it to a file and give the file to nkb tool inspect --file.",
        ),
        (
            Err(PasteError::Failed {
                detail: "the display went away".to_owned(),
            }),
            "The clipboard could not be read: the display went away. Nothing was pasted.",
        ),
        (
            Ok(Vec::new()),
            "The clipboard holds no text, so nothing was pasted.",
        ),
    ];
    for (read, sentence) in said {
        clipboard.holds(read);
        window.invoke_inspect_paste();
        assert_eq!(notes(window), [sentence]);
        assert_eq!(window.get_inspect_count(), 4, "nothing went in");
    }
    typed(window, BoxId::Inspect, "x");
    assert!(
        notes(window).is_empty(),
        "the note was about the text before"
    );

    // ---- Clear, then Esc: the keyboard goes back to the field ---------------
    window.invoke_inspect_clear();
    assert!(window.get_inspect_text().empty);
    assert_eq!(window.get_inspect_count(), 0);
    assert!(press(
        window,
        BoxId::Inspect,
        &key(slint::platform::Key::Escape),
        false
    ));
    assert!(!tools.is_open());
    assert_eq!(*keyboard.keyboard.borrow(), ["remember", "give back"]);
    assert!(
        !press(window, BoxId::Inspect, "c", true),
        "a key the window does not take travels on"
    );
}

#[test]
fn the_comparison_waits_for_both_texts_then_gives_its_verdict() {
    let _surface = offscreen::start(840, 640);
    let Opened {
        tools, keyboard, ..
    } = opened();
    let window = tools.window();

    window.invoke_chosen(1);
    assert_eq!(window.get_tool(), 1);
    assert!(!window.get_has_verdict());
    assert_eq!(
        window.get_verdict_sentence(),
        "Type or paste two texts to compare them."
    );
    assert_eq!(
        window.get_hints().row_count(),
        4,
        "the comparison's footer names Tab too"
    );

    typed(window, BoxId::First, "Caf\u{E9}");
    assert_eq!(
        window.get_verdict_sentence(),
        "Type or paste the second text to compare the two."
    );
    assert!(press(
        window,
        BoxId::First,
        &key(slint::platform::Key::Tab),
        false
    ));
    assert_eq!(window.get_compare_focus_box(), 1, "Tab: the other box");

    typed(window, BoxId::Second, "Cafe\u{301}");
    assert!(window.get_has_verdict());
    assert!(!window.get_identical());
    assert_eq!(window.get_verdict(), "same after NFC");
    assert_eq!(window.get_compare_count(), 4, "a head and three rows");
    window.invoke_compare_viewed(0.0, 10.0);
    let head = window.get_compare_rows().row_data(0).expect("a head");
    assert!(head.heading);
    assert_eq!(head.name, "At 4 in the first text and 4 in the second");

    window.invoke_second_clear();
    assert!(!window.get_has_verdict());
    typed(window, BoxId::Second, "Caf\u{E9}");
    assert!(window.get_identical());
    assert_eq!(window.get_compare_count(), 0);

    assert!(press(
        window,
        BoxId::Second,
        &key(slint::platform::Key::Tab),
        true
    ));
    assert_eq!(
        window.get_tool(),
        0,
        "Ctrl+Tab: the next tool, round to the first"
    );

    // Left for another window, the Tools window stays - and closing it then
    // hands the keyboard to nobody.
    window.invoke_deactivated();
    assert!(tools.is_open());
    tools.close();
    assert_eq!(*keyboard.keyboard.borrow(), ["remember"]);
}

/// Draws the window until what it reports of its lists settles: a drawing
/// runs the view's handlers, which may report a view that moved.
fn settle(
    surface: &Rc<slint::platform::software_renderer::MinimalSoftwareWindow>,
) -> Vec<offscreen::Pixel> {
    let mut drawn = offscreen::draw(surface, 840, 640);
    for _ in 0..4 {
        slint::platform::update_timers_and_animations();
        drawn = offscreen::draw(surface, 840, 640);
    }
    drawn
}

#[test]
fn a_long_text_scrolls_and_an_erased_one_brings_the_view_back() {
    let surface = offscreen::start(840, 640);
    let Opened { tools, .. } = opened();
    let window = tools.window();
    typed(
        window,
        BoxId::Inspect,
        &format!("Caf{}e\u{301} \u{200B}", "a".repeat(300)),
    );
    let top = settle(&surface);
    offscreen::save(&top, 840, 640, "tools-wired-inspect.png");
    assert_eq!(window.get_inspect_first(), 0);
    assert!(
        window.get_inspect_rows().row_count() > 5,
        "the rows in view"
    );
    assert_eq!(
        window.get_inspect_text().note,
        "showing 100 of 307 code points",
        "the box says it shows both ends of a long text"
    );

    assert!(press(
        window,
        BoxId::Inspect,
        &key(slint::platform::Key::End),
        false
    ));
    settle(&surface);
    let bottom = usize::try_from(window.get_inspect_first()).expect("a row");
    assert!(bottom > 280, "End shows the last rows: from {bottom}");
    let last = window
        .get_inspect_rows()
        .iter()
        .last()
        .expect("the last row in view");
    assert_eq!(last.name, "ZERO WIDTH SPACE");

    window.invoke_inspect_clear();
    typed(window, BoxId::Inspect, "b");
    settle(&surface);
    assert_eq!(
        window.get_inspect_first(),
        0,
        "the view came back to the top"
    );
    assert_eq!(window.get_inspect_rows().row_count(), 1);

    window.invoke_chosen(1);
    typed(window, BoxId::First, "Caf\u{E9} ");
    assert!(press(
        window,
        BoxId::First,
        &key(slint::platform::Key::Tab),
        false
    ));
    typed(window, BoxId::Second, "Cafe\u{301}");
    let compare = settle(&surface);
    offscreen::save(&compare, 840, 640, "tools-wired-compare.png");
    assert_eq!(window.get_verdict(), "different");

    // At the window's least size, the list still shows its rows.
    surface.set_size(slint::PhysicalSize::new(720, 600));
    let mut least = offscreen::draw(&surface, 720, 600);
    for _ in 0..4 {
        slint::platform::update_timers_and_animations();
        least = offscreen::draw(&surface, 720, 600);
    }
    offscreen::save(&least, 720, 600, "tools-wired-compare-least.png");
}

#[test]
fn a_slow_clipboard_says_so_and_the_paste_lands_when_it_answers() {
    let _surface = offscreen::start(840, 640);
    let Opened {
        tools, clipboard, ..
    } = opened();
    let window = tools.window();
    tools.set_paste_wait(Duration::ZERO);
    let (answer, held) = mpsc::channel();
    *clipboard.held.lock().expect("held") = Some(held);

    window.invoke_inspect_paste();
    assert_eq!(notes(window), ["Reading the clipboard."]);
    window.invoke_inspect_paste();
    let started = Instant::now();
    while clipboard.reads().is_empty() {
        assert!(started.elapsed() < Duration::from_secs(30), "never read");
        std::thread::sleep(Duration::from_millis(5));
    }
    answer
        .send(Ok(vec![Item::Scalar('z')]))
        .expect("the read waits");
    while window.get_inspect_count() == 0 {
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "the paste never landed"
        );
        std::thread::sleep(Duration::from_millis(5));
        slint::platform::update_timers_and_animations();
    }
    assert_eq!(tools.items(BoxId::Inspect), [Item::Scalar('z')]);
    assert_eq!(
        clipboard.reads().len(),
        1,
        "a second paste waits for the first"
    );
    assert!(notes(window).is_empty());
}
