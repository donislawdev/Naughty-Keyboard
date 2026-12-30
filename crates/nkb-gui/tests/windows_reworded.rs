//! A window told to speak another language looks exactly like one that was made
//! in it (`D224`).
//!
//! Each window is drawn twice in a language made up here - every sentence of
//! the program with a mark in front of it. Once made in English and told to say
//! its words again, once made in that language from the start. The two pictures
//! must be the same, so a word set only when a window is made cannot stay
//! behind in English, whichever word it is.
//!
//! Each picture is drawn on a thread of its own, because a thread has one
//! platform, and the language belongs to the whole program. So this is one
//! test: a second one beside it would hear this one's words.
//!
//! With `NKB_RENDER_LANGUAGE=pl` the language is the real one, and the picture
//! of every window in it stays in `target/tmp/appearance-pl/window-*.png` -
//! for a person to look for words that are cut or do not fit.

#![allow(clippy::panic, clippy::expect_used)]

#[allow(dead_code)]
mod keyboard;
#[allow(dead_code)]
mod offscreen;

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use keyboard::{HeldKeys, StandIn};
use nkb_adapters::help_page::HelpTopic;
use nkb_adapters::language::{Words, speak};
use nkb_adapters::settings_page::{Chosen, Topic};
use nkb_adapters::shortcuts_page::ShortcutsNow;
use nkb_adapters::system_folders::{PickAnswer, PickRequest, ShowAnswer};
use nkb_adapters::{PackFolders, SettingsFile, default_bindings};
use nkb_app::ports::{ClipboardReader, PasteError, ShortcutRegistration};
use nkb_core::inspect::Item;
use nkb_gui::folder_system::FolderSystem;
use nkb_gui::live::{self, ShortcutsNews};
use nkb_gui::look::{Page, ToolsData};
use nkb_gui::main_window::{self, Main, Place};
use slint::ComponentHandle as _;
use slint::platform::software_renderer::MinimalSoftwareWindow;

const WIDTH: u32 = 1240;
const HEIGHT: u32 = 900;

/// In front of every sentence of the made-up language.
const MARK: char = '\u{25c6}';

/// Every sentence of the program with the mark in front of it. The sentences
/// are the left sides of a translation file, which the guards of `languages/`
/// hold to the source.
fn made_up() -> &'static Words {
    let file: String = include_str!("../../../languages/pl.toml")
        .lines()
        .map(|line| match line.split_once("\" = \"") {
            Some((english, _)) => {
                let english = english.trim_start_matches('"');
                format!("\"{english}\" = \"{MARK}{english}\"\n")
            }
            None => format!("{line}\n"),
        })
        .collect();
    Box::leak(Box::new(Words::read(&file).expect("the file is TOML")))
}

/// Makes a window, with what it needs to stay up for as long as it is drawn.
type Make = fn() -> MainDrawn;

fn quiet() -> Box<dyn Fn(String)> {
    Box::new(|line| panic!("a window said {line:?} in the palette"))
}

/// A file or a folder that is not there, the same for every picture.
fn missing(name: &str) -> PathBuf {
    std::env::temp_dir()
        .join("nkb-reworded-not-made")
        .join(name)
}

struct NoSystem;

impl FolderSystem for NoSystem {
    fn pick(&self, _request: PickRequest, _answer: PickAnswer) {}
    fn show(&self, _folder: &std::path::Path, _answer: ShowAnswer) {}
}

/// The shortcuts of a program whose third one another program holds, so there is
/// something to say of it.
fn one_taken() -> ShortcutsNow {
    let bindings = default_bindings();
    let mut registered: Vec<_> = (bindings.as_slice().iter())
        .map(|(action, held)| (*action, *held, ShortcutRegistration::Registered))
        .collect();
    registered[2].2 = ShortcutRegistration::Taken;
    ShortcutsNow {
        bindings,
        registered,
        desktop: None,
    }
}

struct NoClipboard;

impl ClipboardReader for NoClipboard {
    fn read_text(&self, _most: usize) -> Result<Vec<Item>, PasteError> {
        Err(PasteError::NoText)
    }
}

/// The text the character inspector is given: a letter, a space nobody sees and
/// an accent of its own.
const INSPECTED: [&str; 3] = ["a", "\u{200b}", "\u{301}"];

/// The main window, standing at `place`.
struct MainDrawn {
    main: Rc<Main>,
    place: Place,
}

fn setting(topic: Topic) -> MainDrawn {
    main_window(Place::Setting(topic))
}

fn page(page: Page) -> MainDrawn {
    main_window(Place::Page(page))
}

fn main_window(place: Place) -> MainDrawn {
    let (commands, _) = mpsc::channel();
    let in_use = live::in_use();
    in_use.lock().expect("a fresh lock").pack = Some(String::from("whitespace"));
    let main = Main::new(
        main_window::Wiring {
            keyboard: Box::new(StandIn::default()),
            commands,
            in_use,
            keys: Box::new(HeldKeys::default()),
            clipboard: Arc::new(NoClipboard),
            store: SettingsFile::at(missing("settings.toml")),
            system: Box::new(NoSystem),
            reword: Box::new(|| {}),
            say: quiet(),
            go: Box::new(|to| panic!("nobody asked to go to {to:?}")),
        },
        Chosen::default(),
        PackFolders::none(),
    );
    // The list with the window, however slow the build reading it.
    main.set_list_wait(Duration::from_secs(60));
    MainDrawn { main, place }
}

impl MainDrawn {
    fn wait(&self) {
        let started = Instant::now();
        while self.main.window().is_some_and(|open| open.is_reading()) {
            assert!(
                started.elapsed() < Duration::from_secs(60),
                "the list never came"
            );
            std::thread::sleep(Duration::from_millis(5));
            slint::platform::update_timers_and_animations();
        }
    }

    fn open(&self) {
        self.main.open_at(self.place);
        self.wait();
        if self.place == Place::Setting(Topic::Shortcuts) {
            (self.main).heard_of_shortcuts(ShortcutsNews::Stand(one_taken()));
        }
        if self.place == Place::Page(Page::Tools) {
            let open = self.main.window().expect("the window is open");
            let data = open.view().global::<ToolsData<'_>>();
            for text in INSPECTED {
                assert!(data.invoke_typed(0, text.into(), false, false, false, false));
            }
        }
    }

    fn reword(&self) {
        self.main.reword();
        self.wait();
    }
}

/// When a window hears of the other language.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Heard {
    /// Never: it is made and opened in English.
    Never,
    /// Before it is opened, as a window that was closed.
    Closed,
    /// While it stands open.
    Open,
    /// It is made in the other language.
    Made,
}

/// One picture of the window, drawn on a thread of its own.
fn picture(make: Make, told: Heard, words: &'static Words) -> Vec<offscreen::Pixel> {
    let drawing = std::thread::spawn(move || {
        let surface: Rc<MinimalSoftwareWindow> = offscreen::start(WIDTH, HEIGHT);
        speak((told == Heard::Made).then_some(words));
        let window = make();
        if told == Heard::Closed {
            speak(Some(words));
            window.reword();
        }
        window.open();
        if told == Heard::Open {
            let _ = offscreen::draw(&surface, WIDTH, HEIGHT);
            speak(Some(words));
            window.reword();
        }
        offscreen::draw(&surface, WIDTH, HEIGHT)
    });
    let drawn = drawing.join();
    speak(None);
    drawn.expect("the window draws")
}

#[test]
fn a_window_told_of_another_language_looks_like_one_made_in_it() {
    let asked = offscreen::asked_words();
    let words = asked.unwrap_or_else(made_up);
    let pages: [(&str, Make); 12] = [
        ("start", || page(Page::Start)),
        ("values", || page(Page::Values)),
        ("generators", || page(Page::Generators)),
        ("tools", || page(Page::Tools)),
        ("appearance", || setting(Topic::Appearance)),
        ("shortcuts", || setting(Topic::Shortcuts)),
        ("packs", || setting(Topic::Packs)),
        ("language", || setting(Topic::Language)),
        ("assistants", || setting(Topic::Assistants)),
        ("about", || setting(Topic::About)),
        ("help", || main_window(Place::Help(HelpTopic::FirstSteps))),
        ("help-shortcuts", || {
            main_window(Place::Help(HelpTopic::Shortcuts))
        }),
    ];
    for (name, make) in pages {
        let wanted = picture(make, Heard::Made, words);
        let save = |drawn: &[offscreen::Pixel], how: &str| {
            offscreen::save(drawn, WIDTH, HEIGHT, &format!("reworded-{name}-{how}.png"))
        };
        if asked.is_some() {
            offscreen::save(&wanted, WIDTH, HEIGHT, &format!("window-{name}.png"));
        }
        assert!(
            picture(make, Heard::Never, words) != wanted,
            "the page {name} looks the same in English - this test sees nothing"
        );
        for (told, how) in [(Heard::Closed, "closed"), (Heard::Open, "open")] {
            let drawn = picture(make, told, words);
            assert!(
                drawn == wanted,
                "the page {name}, {how} when the language changed, does not look like one made \
                 in it. Compare {} with {}",
                save(&drawn, how).display(),
                save(&wanted, "wanted").display()
            );
        }
    }
}
