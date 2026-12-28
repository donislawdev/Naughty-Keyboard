//! The Settings window as the product wires it (`D225`), with no screen: what a
//! click and a key ask the worker for, what its answer changes, that the switch
//! shows what the settings FILE says, and where the keyboard goes when another
//! window is opened from here.
//!
//! # What it cannot
//!
//! Move a real focus - that is measured on a real screen, as for every window.
//! What the worker does with a choice is tested beside it (`live/settings.rs`).

#![allow(clippy::panic, clippy::expect_used)]

#[allow(dead_code)]
mod keyboard;
#[allow(dead_code)]
mod offscreen;

use keyboard::{StandIn, tap, tap_key};

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver};

use nkb_adapters::SettingsFile;
use nkb_adapters::language::LANGUAGES;
use nkb_adapters::system_folders::{PickAnswer, PickRequest, ShowAnswer};
use nkb_app::keep_settings::ChangeSaved;
use nkb_app::ports::SaveError;
use nkb_gui::SettingsWindow;
use nkb_gui::live::{Command, SettingsNews};
use nkb_gui::pack_folders::FolderSystem;
use nkb_gui::settings::{SettingsView, Wiring};
use slint::Model;
use slint::platform::Key;

/// The settings file of one test, in a folder of its own, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir()
            .join("nkb-settings-window-tests")
            .join(format!("{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("a scratch folder");
        Self(path)
    }

    fn file(&self) -> PathBuf {
        self.0.join("settings.toml")
    }

    fn holds(&self, text: &str) {
        std::fs::write(self.file(), text).expect("a settings file");
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const ALLOWED: &str = "schema = 1\n\n[assistants]\nallowed = true\n";
const REFUSED: &str = "schema = 1\n\n[assistants]\nallowed = false\n";

/// The file manager, writing down which folders it was asked to show.
struct FileManager(Rc<RefCell<Vec<PathBuf>>>);

impl FolderSystem for FileManager {
    fn pick(&self, _request: PickRequest, _answer: PickAnswer) {
        panic!("the Settings window asked for a folder");
    }
    fn show(&self, folder: &Path, _answer: ShowAnswer) {
        self.0.borrow_mut().push(folder.to_path_buf());
    }
}

struct Opened {
    view: Rc<SettingsView>,
    /// The folders the file manager was asked to show.
    folders: Rc<RefCell<Vec<PathBuf>>>,
    /// What the keyboard was asked, with the other windows and the words of the
    /// palette written in the same order.
    recorded: Rc<keyboard::Recorded>,
    /// What the window said in the palette.
    said: Rc<RefCell<Vec<String>>>,
    commands: Receiver<Command>,
    // Held so the window has somewhere to draw.
    _surface: Rc<slint::platform::software_renderer::MinimalSoftwareWindow>,
}

impl Opened {
    fn window(&self) -> &SettingsWindow {
        self.view.window()
    }

    /// The row with the pill, and nothing else has one.
    fn in_use(&self) -> usize {
        let rows: Vec<bool> = self
            .window()
            .get_languages()
            .iter()
            .map(|row| row.current)
            .collect();
        assert_eq!(rows.iter().filter(|current| **current).count(), 1);
        rows.iter().position(|current| *current).expect("a pill")
    }

    fn notes(&self) -> Vec<String> {
        self.window()
            .get_notes()
            .iter()
            .map(|note| note.to_string())
            .collect()
    }

    /// What the worker was asked since the last time, a language as its code.
    fn asked(&self) -> Vec<String> {
        self.commands
            .try_iter()
            .map(|command| match command {
                Command::Language(chosen) => chosen.unwrap_or_else(|| String::from("the system's")),
                Command::Assistants(allowed) => format!("assistants {allowed}"),
                other => panic!("the Settings window asked for {other:?}"),
            })
            .collect()
    }
}

fn opened(scratch: &Scratch, chosen: Option<&str>) -> Opened {
    let surface = offscreen::start(480, 900);
    let recorded = Rc::new(keyboard::Recorded::default());
    let said = Rc::new(RefCell::new(Vec::new()));
    let folders = Rc::new(RefCell::new(Vec::new()));
    let (sent, commands) = mpsc::channel();
    let notes = |what: &'static str| -> Box<dyn Fn()> {
        let recorded = Rc::clone(&recorded);
        Box::new(move || recorded.calls.borrow_mut().push(what))
    };
    let view = SettingsView::new(
        SettingsWindow::new().expect("the Settings window must build"),
        Box::new(StandIn(Rc::clone(&recorded))),
        Box::new(FileManager(Rc::clone(&folders))),
        Wiring {
            commands: sent,
            store: SettingsFile::at(scratch.file()),
            chosen: chosen.map(str::to_owned),
            reword: notes("reword"),
            open_shortcuts: notes("shortcuts"),
            open_folders: notes("folders"),
        },
        Box::new({
            let said = Rc::clone(&said);
            move |line| said.borrow_mut().push(line)
        }),
    );
    view.open();
    let _ = offscreen::draw(&surface, 480, 900);
    Opened {
        view,
        folders,
        recorded,
        said,
        commands,
        _surface: surface,
    }
}

#[test]
fn a_first_opening_shows_the_language_of_the_system_and_assistants_off() {
    let scratch = Scratch::new("first");
    let run = opened(&scratch, None);
    let window = run.window();
    assert_eq!(window.get_window_title(), "Naughty Keyboard - settings");
    assert_eq!(window.get_heading(), "Settings");
    assert_eq!(run.in_use(), 0);
    assert_eq!(window.get_language_selected(), 0);
    assert_eq!(window.get_languages().row_count(), LANGUAGES.len() + 1);
    assert_eq!(window.get_assistants_selected(), 0, "off until a yes");
    assert!(
        !window.get_file_fault(),
        "no file yet is no fault: {:?}",
        window.get_file_state()
    );
    assert_eq!(window.get_file_path(), scratch.file().display().to_string());
    assert!(!window.get_file_there(), "a button for a file there is not");
    assert!(run.notes().is_empty());
    assert_eq!(run.recorded.taken(), ["remember"]);
}

#[test]
fn a_language_is_chosen_with_a_click_or_with_the_keys_and_the_answer_moves_the_pill() {
    let scratch = Scratch::new("language");
    let run = opened(&scratch, Some("en"));
    let window = run.window();
    let last = LANGUAGES.len();
    assert_eq!(run.in_use(), 1);
    assert_eq!(window.get_language_selected(), 1);

    tap_key(window, Key::UpArrow);
    tap(window, " ");
    tap_key(window, Key::Return);
    assert_eq!(run.asked(), ["the system's", "the system's"]);
    for _ in 0..last + 3 {
        tap_key(window, Key::DownArrow);
    }
    assert_eq!(
        window.get_language_selected(),
        i32::try_from(last).expect("few languages"),
        "the arrows ran off the list"
    );
    assert!(run.asked().is_empty(), "an arrow chose a language");
    window.invoke_language_clicked(2);
    assert_eq!(run.asked(), [LANGUAGES[1].code]);
    assert_eq!(run.in_use(), 1, "the pill moved before the worker answered");

    let _ = run.recorded.taken();
    run.view.heard(SettingsNews::Language {
        chosen: Some(LANGUAGES[1].code.to_owned()),
        saved: ChangeSaved::Saved,
    });
    assert_eq!(run.in_use(), 2);
    assert!(run.notes().is_empty());
    assert_eq!(
        run.recorded.taken(),
        ["reword"],
        "the other windows kept their words"
    );

    // A language that could not be saved is used, and the window says so.
    run.view.heard(SettingsNews::Language {
        chosen: None,
        saved: ChangeSaved::NotSaved(Some(SaveError::Unwritable)),
    });
    assert_eq!(run.in_use(), 0);
    assert_eq!(
        run.notes(),
        [
            "This language is used until the palette closes, and it was not saved: the settings \
             file settings.toml could not be written to."
        ]
    );
    // The next answer replaces the sentence.
    run.view.heard(SettingsNews::Language {
        chosen: None,
        saved: ChangeSaved::Saved,
    });
    assert!(run.notes().is_empty());
}

#[test]
fn the_switch_shows_what_the_settings_file_says_whoever_wrote_it() {
    let scratch = Scratch::new("switch");
    scratch.holds(REFUSED);
    let run = opened(&scratch, Some("en"));
    let window = run.window();
    assert_eq!(window.get_assistants_selected(), 0);

    window.invoke_assistants_chosen(1);
    assert_eq!(run.asked(), ["assistants true"]);
    assert_eq!(
        window.get_assistants_selected(),
        0,
        "the switch said on before the file did"
    );
    // The worker says it saved, and the file does not say yes: the file wins.
    run.view.heard(SettingsNews::Assistants(ChangeSaved::Saved));
    assert_eq!(window.get_assistants_selected(), 0);
    scratch.holds(ALLOWED);
    run.view.heard(SettingsNews::Assistants(ChangeSaved::Saved));
    assert_eq!(window.get_assistants_selected(), 1);

    // `nkb mcp deny` in a terminal, and back to the window.
    window.invoke_deactivated();
    scratch.holds(REFUSED);
    window.invoke_activated();
    assert_eq!(window.get_assistants_selected(), 0);

    // A file nobody can use allows nothing, and the window says what is wrong
    // with it.
    scratch.holds("allowed = true\n");
    run.view
        .heard(SettingsNews::Assistants(ChangeSaved::NotSaved(None)));
    assert_eq!(window.get_assistants_selected(), 0);
    assert!(window.get_file_fault());
    assert_eq!(
        run.notes(),
        [
            "AI assistants are still off, because the change was not saved: the settings file has \
             the problem described above."
        ]
    );
}

/// A person who has to repair the file finds it with one click.
#[test]
fn the_folder_of_the_settings_file_opens_once_there_is_a_file() {
    let scratch = Scratch::new("folder");
    scratch.holds("no schema\n");
    let run = opened(&scratch, Some("en"));
    let window = run.window();
    assert!(window.get_file_fault() && window.get_file_there());
    window.invoke_open_file_clicked();
    assert_eq!(*run.folders.borrow(), std::slice::from_ref(&scratch.0));
    assert!(run.view.is_open(), "the window left with the click");

    scratch.holds(REFUSED);
    window.invoke_activated();
    assert!(!window.get_file_fault(), "repaired, and still a fault");
    assert!(window.get_file_there());
}

/// Tab goes to the switch and back. There the arrows change the switch and
/// leave the languages alone.
#[test]
fn the_arrows_belong_to_the_one_of_the_two_that_has_the_keyboard() {
    let scratch = Scratch::new("keys");
    scratch.holds(REFUSED);
    let run = opened(&scratch, Some("en"));
    let window = run.window();
    assert!(!window.get_switch_has_focus());
    tap_key(window, Key::RightArrow);
    assert!(run.asked().is_empty(), "an arrow for the switch, not on it");

    tap_key(window, Key::Tab);
    assert!(
        window.get_switch_has_focus(),
        "Tab did not reach the switch"
    );
    tap_key(window, Key::LeftArrow);
    assert!(run.asked().is_empty(), "off was asked for while it is off");
    tap_key(window, Key::RightArrow);
    assert_eq!(run.asked(), ["assistants true"]);
    let row = window.get_language_selected();
    tap_key(window, Key::DownArrow);
    tap_key(window, Key::Return);
    assert_eq!(window.get_language_selected(), row);
    assert!(
        run.asked().is_empty(),
        "a language was chosen from the switch"
    );

    tap_key(window, Key::Tab);
    assert!(!window.get_switch_has_focus(), "Tab did not come back");
    tap_key(window, Key::Escape);
    assert!(!run.view.is_open());
}

#[test]
fn another_window_opens_after_this_one_gave_the_keyboard_back() {
    let scratch = Scratch::new("other");
    let run = opened(&scratch, Some("en"));
    let _ = run.recorded.taken();
    run.window().invoke_shortcuts_clicked();
    assert!(!run.view.is_open());
    assert_eq!(run.recorded.taken(), ["give back", "shortcuts"]);

    run.view.open();
    assert_eq!(run.recorded.taken(), ["remember"]);
    run.window().invoke_folders_clicked();
    assert_eq!(run.recorded.taken(), ["give back", "folders"]);
}

#[test]
fn the_window_stays_when_the_tester_leaves_and_then_hands_the_keyboard_to_nobody() {
    let scratch = Scratch::new("leave");
    let run = opened(&scratch, Some("en"));
    let _ = run.recorded.taken();
    run.window().invoke_deactivated();
    assert!(run.view.is_open(), "the window closed when the tester left");
    run.window().invoke_close_clicked();
    assert!(!run.view.is_open());
    assert!(
        run.recorded.taken().is_empty(),
        "the keyboard was taken from where the tester put it"
    );
}

/// A choice made and the window closed at once: the answer comes to a window
/// nobody sees, so the palette says what was not kept - and nothing when all
/// went well.
#[test]
fn an_answer_that_comes_after_the_window_closed_is_said_in_the_palette() {
    let scratch = Scratch::new("late");
    let run = opened(&scratch, Some("en"));
    run.view.close();
    run.view.heard(SettingsNews::Assistants(ChangeSaved::Saved));
    assert!(run.said.borrow().is_empty());
    run.view
        .heard(SettingsNews::Assistants(ChangeSaved::NotSaved(Some(
            SaveError::Unwritable,
        ))));
    // With the whole path, which the window shows and the palette does not.
    assert_eq!(
        *run.said.borrow(),
        [format!(
            "AI assistants are still off, because the change was not saved: the settings file {} \
             could not be written to.",
            scratch.file().display()
        )]
    );
    // Said there, so the next opening does not say it a second time.
    run.view.open();
    assert!(run.notes().is_empty(), "{:?}", run.notes());
}
