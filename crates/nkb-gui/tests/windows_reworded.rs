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

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use keyboard::StandIn;
use nkb_adapters::language::{Words, speak};
use nkb_adapters::system_folders::{PickAnswer, PickRequest, ShowAnswer};
use nkb_adapters::theme::theme_named;
use nkb_adapters::{ChordHeld, PackFolders, SettingsFile, default_bindings};
use nkb_app::SourceSkipped;
use nkb_app::ports::{ClipboardReader, PasteError, ShortcutRegistration};
use nkb_core::inspect::Item;
use nkb_gui::about::About;
use nkb_gui::dress::Look;
use nkb_gui::live::{self, Command, ShortcutsNow, Told};
use nkb_gui::look::Page;
use nkb_gui::main_window::{self, Main};
use nkb_gui::on_request::Requested;
use nkb_gui::pack_folders::{self, FolderSystem, Folders};
use nkb_gui::settings::{self, SettingsView};
use nkb_gui::shortcuts::{Shortcuts, SystemKeys};
use nkb_gui::tools::Tools;
use nkb_gui::{AboutWindow, FoldersWindow, SettingsWindow, ShortcutsWindow, ToolsWindow};
use slint::platform::software_renderer::MinimalSoftwareWindow;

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

/// A window that can be opened and drawn.
trait Drawn {
    fn open(&self);
    fn reword(&self);
}

/// Makes a window, with what it needs to stay up for as long as it is drawn.
type Make = fn() -> Box<dyn Drawn>;

struct Window<T, Open> {
    view: Rc<T>,
    open: Open,
}

impl<T: Requested, Open: Fn(&Rc<T>)> Drawn for Window<T, Open> {
    fn open(&self) {
        (self.open)(&self.view);
    }
    fn reword(&self) {
        self.view.reword();
    }
}

fn window<T: Requested + 'static>(view: Rc<T>, open: impl Fn(&Rc<T>) + 'static) -> Box<dyn Drawn> {
    Box::new(Window { view, open })
}

fn quiet() -> Box<dyn Fn(String)> {
    Box::new(|line| panic!("a window said {line:?} in the palette"))
}

/// A file or a folder that is not there, the same for every picture.
fn missing(name: &str) -> PathBuf {
    std::env::temp_dir()
        .join("nkb-reworded-not-made")
        .join(name)
}

fn about() -> Box<dyn Drawn> {
    let view = About::new(
        AboutWindow::new().expect("the About window must build"),
        Box::new(StandIn::default()),
        quiet(),
    );
    window(view, About::open)
}

struct NoSystem;

impl FolderSystem for NoSystem {
    fn pick(&self, _request: PickRequest, _answer: PickAnswer) {}
    fn show(&self, _folder: &std::path::Path, _answer: ShowAnswer) {}
}

fn folders() -> Box<dyn Drawn> {
    let (commands, _) = mpsc::channel();
    let folders = PackFolders::new(Err(SourceSkipped::NotSet), Ok(missing("packs")));
    let view = Folders::new(
        FoldersWindow::new().expect("the pack folders window must build"),
        Box::new(StandIn::default()),
        Box::new(NoSystem),
        pack_folders::Wiring {
            commands,
            folders: Rc::new(RefCell::new(folders)),
            settings_file: None,
        },
        quiet(),
    );
    window(view, Folders::open)
}

fn settings() -> Box<dyn Drawn> {
    let (commands, _) = mpsc::channel();
    let view = SettingsView::new(
        SettingsWindow::new().expect("the Settings window must build"),
        Box::new(StandIn::default()),
        Box::new(NoSystem),
        settings::Wiring {
            commands,
            store: SettingsFile::at(missing("settings.toml")),
            chosen: None,
            reword: Box::new(|| {}),
            open_shortcuts: Box::new(|| {}),
            open_folders: Box::new(|| {}),
        },
        quiet(),
    );
    window(view, SettingsView::open)
}

struct NoKeys;

impl SystemKeys for NoKeys {
    fn chord_held(&self) -> ChordHeld {
        ChordHeld::NoKey
    }
    fn keep_menu_shut(&self, _window: Option<u64>) -> Result<(), String> {
        Ok(())
    }
}

fn shortcuts() -> Box<dyn Drawn> {
    // Held by the opening: without anybody to ask, the window says that the
    // shortcuts are gone instead of opening.
    let (commands, asked) = mpsc::channel();
    let view = Shortcuts::new(
        ShortcutsWindow::new().expect("the shortcuts window must build"),
        Box::new(StandIn::default()),
        Box::new(NoKeys),
        commands,
        quiet(),
    );
    window(view, move |view| {
        view.open();
        assert_eq!(asked.try_recv(), Ok(Command::Pause));
        let bindings = default_bindings();
        // One shortcut another program holds, so a pill and its words are drawn.
        view.told(Told::Paused(ShortcutsNow {
            bindings,
            registered: bindings
                .as_slice()
                .iter()
                .enumerate()
                .map(|(at, (action, held))| {
                    let registered = if at == 2 {
                        ShortcutRegistration::Taken
                    } else {
                        ShortcutRegistration::Registered
                    };
                    (*action, *held, registered)
                })
                .collect(),
            desktop: None,
        }));
    })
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

fn tools() -> Box<dyn Drawn> {
    let view = Tools::new(
        ToolsWindow::new().expect("the Tools window must build"),
        Box::new(StandIn::default()),
        Arc::new(NoClipboard),
        quiet(),
    );
    for text in INSPECTED {
        view.window()
            .invoke_inspect_pressed(text.into(), false, false, false, false);
    }
    window(view, Tools::open)
}

/// The main window, standing on `page`.
struct MainDrawn {
    main: Rc<Main>,
    page: Page,
}

fn main_window(page: Page) -> Box<dyn Drawn> {
    let (commands, _) = mpsc::channel();
    let in_use = live::in_use();
    in_use.lock().expect("a fresh lock").pack = Some(String::from("whitespace"));
    let main = Main::new(
        main_window::Wiring {
            keyboard: Box::new(StandIn::default()),
            commands,
            in_use,
            folders: Rc::new(RefCell::new(PackFolders::none())),
            say: quiet(),
            go: Box::new(|to| panic!("nobody asked to go to {to:?}")),
        },
        Look::usual(*theme_named("dark").expect("a theme of the table")),
    );
    // The list with the window, however slow the build reading it.
    main.set_list_wait(Duration::from_secs(60));
    Box::new(MainDrawn { main, page })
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
}

impl Drawn for MainDrawn {
    fn open(&self) {
        self.main.open();
        self.wait();
        let open = self.main.window().expect("the window is open");
        open.view().invoke_turn_to(self.page);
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
fn picture(make: Make, width: u32, told: Heard, words: &'static Words) -> Vec<offscreen::Pixel> {
    let drawing = std::thread::spawn(move || {
        let surface: Rc<MinimalSoftwareWindow> = offscreen::start(width, HEIGHT);
        speak((told == Heard::Made).then_some(words));
        let window = make();
        if told == Heard::Closed {
            speak(Some(words));
            window.reword();
        }
        window.open();
        if told == Heard::Open {
            let _ = offscreen::draw(&surface, width, HEIGHT);
            speak(Some(words));
            window.reword();
        }
        offscreen::draw(&surface, width, HEIGHT)
    });
    let drawn = drawing.join();
    speak(None);
    drawn.expect("the window draws")
}

#[test]
fn a_window_told_of_another_language_looks_like_one_made_in_it() {
    let asked = offscreen::asked_words();
    let words = asked.unwrap_or_else(made_up);
    // The windows that stay when the tester goes elsewhere can stand open
    // beside the Settings window. The others are closed by then. Each is drawn
    // as wide as `tokens.slint` opens it.
    let windows: [(&str, Make, u32, bool); 7] = [
        ("about", about, 480, false),
        ("folders", folders, 480, true),
        ("settings", settings, 480, true),
        ("shortcuts", shortcuts, 480, false),
        ("tools", tools, 840, true),
        ("values", || main_window(Page::Values), 1240, true),
        ("generators", || main_window(Page::Generators), 1240, true),
    ];
    for (name, make, width, stays) in windows {
        let wanted = picture(make, width, Heard::Made, words);
        let save = |drawn: &[offscreen::Pixel], how: &str| {
            offscreen::save(drawn, width, HEIGHT, &format!("reworded-{name}-{how}.png"))
        };
        if asked.is_some() {
            offscreen::save(&wanted, width, HEIGHT, &format!("window-{name}.png"));
        }
        assert!(
            picture(make, width, Heard::Never, words) != wanted,
            "the {name} window looks the same in English - this test sees nothing"
        );
        let mut ways = vec![(Heard::Closed, "closed")];
        if stays {
            ways.push((Heard::Open, "open"));
        }
        for (told, how) in ways {
            let drawn = picture(make, width, told, words);
            assert!(
                drawn == wanted,
                "the {name} window, {how} when the language changed, does not look like one made \
                 in it. Compare {} with {}",
                save(&drawn, how).display(),
                save(&wanted, "wanted").display()
            );
        }
    }
}
