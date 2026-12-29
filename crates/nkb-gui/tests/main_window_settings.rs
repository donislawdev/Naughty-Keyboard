//! The page of the settings in the main window (`D225`, `D226`, `D228`), wired as
//! the program wires it, with no screen and a settings file of the test's own:
//! what a choice asks for, what the window looks like at once, and what the file
//! has the last word on.
//!
//! What the page says is tested in `nkb-adapters` (`settings_page`), and what a
//! saved choice comes to in the file in `settings_file`.

// A failed expectation in a test is a failed test.
#![allow(clippy::panic, clippy::expect_used)]

#[allow(dead_code)]
mod keyboard;
#[allow(dead_code)]
mod main_kit;
#[allow(dead_code)]
mod offscreen;

use std::path::PathBuf;
use std::rc::Rc;

use keyboard::{tap, tap_key, tap_with, tap_with_control, type_text};
use main_kit::{Kit, Start, kit_from, settle};
use nkb_adapters::SettingsFile;
use nkb_adapters::language::LANGUAGES;
use nkb_adapters::settings_page::{Chosen, Topic};
use nkb_adapters::theme::{TEXT_SIZES, THEMES, WINDOW_SIZES};
use nkb_app::keep_settings::ChangeSaved;
use nkb_app::ports::{SaveError, SettingChange};
use nkb_gui::live::{Command, SettingsNews};
use nkb_gui::look::{MainWindow, Page, Setting, SettingsData, Theme, Topic as TopicShown};
use nkb_gui::main_window::{Open, Place};
use slint::platform::software_renderer::MinimalSoftwareWindow;
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize, Model};

/// The settings file of one test, in a folder of its own, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir()
            .join("nkb-settings-page-tests")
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

    fn kit(&self, chosen: Chosen) -> Kit {
        kit_from(Start {
            store: SettingsFile::at(self.file()),
            chosen,
            ..Start::default()
        })
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const ALLOWED: &str = "schema = 1\n\n[assistants]\nallowed = true\n";
const REFUSED: &str = "schema = 1\n\n[assistants]\nallowed = false\n";

fn data(window: &MainWindow) -> SettingsData<'_> {
    window.global::<SettingsData<'_>>()
}

fn english() -> Chosen {
    Chosen {
        language: Some(String::from("en")),
        ..Chosen::default()
    }
}

/// The window on a topic, the keyboard in the list.
fn opened(surface: &Rc<MinimalSoftwareWindow>, kit: &Kit, topic: Topic) -> Rc<Open> {
    kit.main.open_at(Place::Setting(topic));
    let open = kit.main.window().expect("the window is open");
    open.take_with(None);
    settle(surface);
    let _ = kit.keyboard.taken();
    open
}

/// The keyboard on the first control of the topic, as Enter in the list puts it.
fn in_topic(surface: &Rc<MinimalSoftwareWindow>, open: &Open) {
    tap_key(open.view(), Key::Return);
    settle(surface);
    assert!(!open.view().get_keys_free(), "no control took the keyboard");
}

fn no_room() -> ChangeSaved {
    ChangeSaved::NotSaved(Some(SaveError::Unwritable))
}

/// The bar at the left edge: the button on it and the keys hide the names of its
/// icons, each choice is asked for once, and the next window opens the same way.
#[test]
fn the_bar_at_the_left_is_collapsed_and_stays_so() {
    let surface = offscreen::start(1240, 760);
    let scratch = Scratch::new("sidebar");
    let kit = scratch.kit(Chosen::default());
    let open = kit.opened();
    settle(&surface);
    assert!(!open.view().get_collapsed(), "nobody has chosen");
    open.view().invoke_collapse();
    assert!(open.view().get_collapsed());
    tap_with_control(open.view(), "b");
    assert!(!open.view().get_collapsed());
    type_text(open.view(), "b");
    assert!(!open.view().get_collapsed(), "a letter is for the search");
    tap_with_control(open.view(), "B");
    let asked = [true, false, true].map(|to| Command::Look(SettingChange::SidebarCollapsed(to)));
    assert_eq!(kit.asked(), asked);

    open.close();
    slint::platform::update_timers_and_animations();
    assert!(kit.opened().view().get_collapsed(), "forgotten");

    let kit = scratch.kit(Chosen {
        sidebar_collapsed: true,
        ..Chosen::default()
    });
    assert!(kit.opened().view().get_collapsed(), "chosen in another run");
}

#[test]
fn a_first_opening_shows_what_a_person_never_chose() {
    let surface = offscreen::start(1240, 760);
    let scratch = Scratch::new("first");
    let kit = scratch.kit(Chosen::default());
    let open = kit.opened();
    settle(&surface);
    tap_with_control(open.view(), "5");
    settle(&surface);
    assert_eq!(open.view().get_page(), Page::Settings);
    assert_eq!(open.view().get_head().name, "Appearance");
    let data = data(open.view());
    assert_eq!(data.get_topic(), TopicShown::Appearance);
    assert_eq!(data.get_themes().row_count(), THEMES.len());
    assert_eq!(data.get_theme(), 0, "the usual theme");
    assert_eq!(
        TEXT_SIZES[usize::try_from(data.get_text_size()).expect("one is chosen")],
        100
    );
    assert_eq!(
        WINDOW_SIZES[usize::try_from(data.get_window_size()).expect("one is chosen")],
        100
    );
    assert_eq!(data.get_languages().row_count(), LANGUAGES.len() + 1);
    assert_eq!(data.get_language(), 0, "the language of the system");

    kit.main.open_at(Place::Setting(Topic::About));
    settle(&surface);
    assert_eq!(data.get_topic(), TopicShown::About);
    let file = data.get_file();
    assert_eq!(file.path, scratch.file().display().to_string());
    assert!(!file.fault, "no file yet is no fault: {:?}", file.state);
    assert!(!file.there, "a button for a file there is not");
    assert!(!data.get_assistants(), "off until a yes");
    assert!(kit.asked().is_empty(), "looking asked for something");
}

/// A person watches the window while they choose, so it changes at once, and
/// what is saved is asked of the worker.
#[test]
fn a_theme_and_a_size_change_the_window_at_once() {
    let surface = offscreen::start(1240, 760);
    let scratch = Scratch::new("look");
    let kit = scratch.kit(Chosen::default());
    let open = opened(&surface, &kit, Topic::Appearance);
    let window = open.view();
    in_topic(&surface, &open);

    let dark = window.global::<Theme<'_>>().get_colors().page;
    tap_key(window, Key::RightArrow);
    settle(&surface);
    assert_eq!(data(window).get_theme(), 1);
    assert_ne!(window.global::<Theme<'_>>().get_colors().page, dark);
    let theme = |at: usize| Command::Look(SettingChange::Theme(THEMES[at].id.to_owned()));
    assert_eq!(kit.asked(), [theme(1)]);

    // Off the ends nothing is asked for.
    tap_key(window, Key::LeftArrow);
    tap_key(window, Key::LeftArrow);
    assert_eq!(kit.asked(), [theme(0)]);
    assert_eq!(window.global::<Theme<'_>>().get_colors().page, dark);

    tap_key(window, Key::Tab);
    tap_key(window, Key::RightArrow);
    assert_eq!(
        kit.asked(),
        [Command::Look(SettingChange::TextSize(TEXT_SIZES[2]))]
    );
    tap_key(window, Key::Tab);
    tap_key(window, Key::LeftArrow);
    assert_eq!(
        kit.asked(),
        [Command::Look(SettingChange::WindowSize(WINDOW_SIZES[1]))]
    );

    // Kept for the next opening, which makes the window anew.
    kit.main.close();
    let again = opened(&surface, &kit, Topic::Appearance);
    assert_eq!(data(again.view()).get_text_size(), 2);
    assert_eq!(data(again.view()).get_window_size(), 1);
}

/// A look that was not saved is there all the same, and the window says so until
/// one is.
#[test]
fn a_look_that_was_not_saved_says_so_until_one_is() {
    let surface = offscreen::start(1240, 760);
    let scratch = Scratch::new("look-not-saved");
    let kit = scratch.kit(Chosen::default());
    let open = opened(&surface, &kit, Topic::Appearance);
    open.view()
        .global::<SettingsData<'_>>()
        .invoke_choose(Setting::Theme, 3);
    kit.main.settled(SettingsNews::Look(no_room()));
    let said = open.view().get_said();
    assert!(said.contains("the change was not saved"), "{said}");
    assert!(said.contains(&*scratch.file().display().to_string()));
    assert_eq!(data(open.view()).get_theme(), 3);
    kit.main.settled(SettingsNews::Look(ChangeSaved::Saved));
    assert_eq!(open.view().get_said(), "");
    // It takes back its own words alone.
    open.view().invoke_said_read();
    kit.main.settled(SettingsNews::Look(no_room()));
    *kit.refusal.borrow_mut() = Some(String::from("The browser did not open."));
    open.view().invoke_github();
    kit.main.settled(SettingsNews::Look(ChangeSaved::Saved));
    assert_eq!(open.view().get_said(), "The browser did not open.");
    // A row that is not there chooses nothing.
    let _ = kit.asked();
    for row in [-1, 7, i32::MAX, i32::MIN] {
        data(open.view()).invoke_choose(Setting::Theme, row);
        data(open.view()).invoke_choose(Setting::TextSize, row);
        data(open.view()).invoke_choose(Setting::WindowSize, row);
        data(open.view()).invoke_choose(Setting::Language, row);
    }
    let languages = LANGUAGES.len();
    let asked = kit.asked();
    assert!(
        asked.is_empty() || languages >= 7,
        "asked for what is not in the list: {asked:?}"
    );
}

#[test]
fn a_language_is_chosen_with_a_click_or_with_the_keys_and_the_answer_moves_the_mark() {
    let surface = offscreen::start(1240, 760);
    let scratch = Scratch::new("language");
    let kit = scratch.kit(english());
    let open = opened(&surface, &kit, Topic::Language);
    let window = open.view();
    assert_eq!(data(window).get_language(), 1);
    in_topic(&surface, &open);

    // The arrows go from the one in use, and only Enter and Space choose.
    tap_key(window, Key::UpArrow);
    assert!(kit.asked().is_empty(), "an arrow chose a language");
    tap(window, " ");
    tap_key(window, Key::Return);
    let system = Command::Language(None);
    assert_eq!(kit.asked(), [system.clone(), system]);
    for _ in 0..LANGUAGES.len() + 3 {
        tap_key(window, Key::DownArrow);
    }
    tap_key(window, Key::Return);
    let last = LANGUAGES[LANGUAGES.len() - 1].code;
    assert_eq!(kit.asked(), [Command::Language(Some(last.to_owned()))]);
    assert_eq!(
        data(window).get_language(),
        1,
        "the mark moved before the worker answered"
    );

    let language = |chosen: Option<&str>, saved| SettingsNews::Language {
        chosen: chosen.map(str::to_owned),
        saved,
    };
    kit.main.settled(language(Some(last), ChangeSaved::Saved));
    assert_eq!(data(window).get_language(), LANGUAGES.len() as i32);
    assert_eq!(window.get_said(), "");
    assert_eq!(kit.reworded.get(), 1, "the other windows kept their words");

    // A language that could not be saved is used, and the window says so.
    kit.main.settled(language(None, no_room()));
    assert_eq!(data(window).get_language(), 0);
    let said = window.get_said();
    assert!(said.contains("it was not saved"), "{said}");
    kit.main.settled(language(None, ChangeSaved::Saved));
    assert_eq!(window.get_said(), "");
}

#[test]
fn the_switch_shows_what_the_settings_file_says_whoever_wrote_it() {
    let surface = offscreen::start(1240, 760);
    let scratch = Scratch::new("switch");
    scratch.holds(REFUSED);
    let kit = scratch.kit(english());
    let open = opened(&surface, &kit, Topic::Assistants);
    let window = open.view();
    assert!(!data(window).get_assistants());

    in_topic(&surface, &open);
    tap(window, " ");
    assert_eq!(kit.asked(), [Command::Assistants(true)]);
    assert!(
        !data(window).get_assistants(),
        "the switch said on before the file did"
    );
    // The worker says it saved, and the file does not say yes: the file wins.
    kit.main
        .settled(SettingsNews::Assistants(ChangeSaved::Saved));
    assert!(!data(window).get_assistants());
    scratch.holds(ALLOWED);
    kit.main
        .settled(SettingsNews::Assistants(ChangeSaved::Saved));
    assert!(data(window).get_assistants());
    tap_key(window, Key::Return);
    assert_eq!(kit.asked(), [Command::Assistants(false)]);

    // `nkb mcp deny` in a terminal, and back to the window.
    open.left();
    scratch.holds(REFUSED);
    open.entered();
    assert!(!data(window).get_assistants());

    // A file nobody can use allows nothing, and the window says what is wrong.
    scratch.holds("allowed = true\n");
    kit.main
        .settled(SettingsNews::Assistants(ChangeSaved::NotSaved(None)));
    assert!(!data(window).get_assistants());
    let said = window.get_said();
    assert!(said.contains("still off"), "{said}");
    assert!(said.contains("About, in Settings"), "{said}");
    open.view().invoke_turn_to(Page::Help);
    assert!(data(window).get_file().fault, "and it is not said there");
}

/// A person who has to repair the file finds it with one click.
#[test]
fn the_folder_of_the_settings_file_opens_once_there_is_a_file() {
    let surface = offscreen::start(1240, 760);
    let scratch = Scratch::new("folder");
    scratch.holds("no schema\n");
    let kit = scratch.kit(english());
    let open = opened(&surface, &kit, Topic::About);
    let window = open.view();
    let file = data(window).get_file();
    assert!(file.fault && file.there);
    data(window).invoke_open_file();
    assert_eq!(*kit.system.shown.borrow(), std::slice::from_ref(&scratch.0));

    open.left();
    scratch.holds(REFUSED);
    open.entered();
    let file = data(window).get_file();
    assert!(!file.fault, "repaired, and still a fault");
    assert!(file.there);
}

/// The keys: the list, a control of the topic, and the way back.
#[test]
fn the_keyboard_goes_into_a_topic_and_back_to_the_list() {
    let surface = offscreen::start(1240, 760);
    let scratch = Scratch::new("keys");
    let kit = scratch.kit(english());
    let open = opened(&surface, &kit, Topic::Appearance);
    let window = open.view();
    let topic = || data(window).get_topic();

    // The list: the arrows go through the topics, and none of them chooses.
    tap_key(window, Key::DownArrow);
    settle(&surface);
    assert_eq!(topic(), TopicShown::Shortcuts);
    assert_eq!(kit.asked(), [Command::Shortcuts], "how they stand");
    for _ in 2..Topic::ALL.len() {
        tap_key(window, Key::DownArrow);
    }
    settle(&surface);
    assert_eq!(topic(), TopicShown::About);
    tap_key(window, Key::DownArrow);
    settle(&surface);
    assert_eq!(topic(), TopicShown::About, "the arrows ran off the list");

    // Into the topic with the right arrow, and out with the left one.
    tap_key(window, Key::RightArrow);
    settle(&surface);
    assert!(!window.get_keys_free(), "nothing took the keyboard");
    tap_key(window, Key::LeftArrow);
    settle(&surface);
    assert!(window.get_keys_free(), "the way back does not lead back");

    // A letter searches from the list, and does nothing to a control.
    tap_key(window, Key::RightArrow);
    settle(&surface);
    tap(window, "x");
    assert_eq!(window.get_query(), "");
    tap_with_control(window, "f");
    settle(&surface);
    type_text(window, "theme");
    settle(&surface);
    assert_eq!(window.get_query(), "theme");
    assert_eq!(topic(), TopicShown::Appearance, "it is about the theme");
    assert!(kit.asked().is_empty());

    // Escape takes the search back first, and the window goes with the next.
    tap_key(window, Key::Escape);
    assert_eq!(window.get_query(), "");
    tap_key(window, Key::Escape);
    assert!(kit.main.window().is_none());
}

/// Every topic shows itself where the window is at its least, with the keyboard
/// in the topic and the way back to the list.
#[test]
fn in_one_column_a_topic_has_the_keyboard_at_once() {
    let surface = offscreen::start(640, 440);
    let scratch = Scratch::new("narrow");
    let kit = scratch.kit(english());
    let open = kit.opened();
    let draw = || {
        slint::platform::update_timers_and_animations();
        let _ = offscreen::draw(&surface, 640, 440);
        slint::platform::update_timers_and_animations();
    };
    let size = LogicalSize::new(640.0, 440.0);
    surface.dispatch_event(WindowEvent::Resized { size });
    draw();
    let window = open.view();
    assert!(window.get_one_column());
    tap_with_control(window, "5");
    draw();
    let in_topic = || !window.get_at_list() && !window.get_keys_free();
    assert!(in_topic(), "the list has the keyboard, out of sight");

    // Back to the list, and into the topic a click there chose.
    tap_with_control(window, "f");
    draw();
    assert!(window.get_at_list() && window.get_keys_free());
    let language = (Topic::ALL
        .iter()
        .position(|topic| *topic == Topic::Language))
    .and_then(|at| i32::try_from(at).ok())
    .expect("a topic of the list");
    window.invoke_pick(language);
    window.set_at_list(false);
    draw();
    assert_eq!(data(window).get_topic(), TopicShown::Language);
    assert!(in_topic(), "a topic picked, and the keyboard elsewhere");
    tap_key(window, Key::DownArrow);
    tap_key(window, Key::Return);
    assert_eq!(kit.asked().len(), 1, "the arrows are not in the topic");
}

/// In a low window the sizes stand under the themes, out of sight. A person who
/// goes there with Tab sees where they are, and the way back brings the themes.
#[test]
fn a_control_the_keyboard_comes_to_is_brought_into_sight() {
    const WIDTH: u32 = 640;
    const HEIGHT: u32 = 440;
    let surface = offscreen::start(WIDTH, HEIGHT);
    let scratch = Scratch::new("scroll");
    let kit = scratch.kit(english());
    let open = kit.opened();
    let size = LogicalSize::new(WIDTH as f32, HEIGHT as f32);
    surface.dispatch_event(WindowEvent::Resized { size });
    let window = open.view();
    let drawn = |name: &str| {
        for _ in 0..3 {
            slint::platform::update_timers_and_animations();
            let _ = offscreen::draw(&surface, WIDTH, HEIGHT);
        }
        let picture = offscreen::draw(&surface, WIDTH, HEIGHT);
        offscreen::save(&picture, WIDTH, HEIGHT, name);
        // The page under its heading, where the content scrolls.
        let from = (HEIGHT / 3 * WIDTH) as usize;
        picture[from..]
            .iter()
            .map(|pixel| (pixel.r, pixel.g, pixel.b))
            .collect::<Vec<_>>()
    };
    drawn("settings-scroll-before.png");
    tap_with_control(window, "5");
    let themes = drawn("settings-scroll-themes.png");
    tap_key(window, Key::Tab);
    tap_key(window, Key::Tab);
    let sizes = drawn("settings-scroll-sizes.png");
    let same = themes.iter().zip(&sizes).filter(|(a, b)| a == b).count();
    assert!(
        same * 10 < themes.len() * 9,
        "the page stood still: {same} of {} are the same",
        themes.len()
    );
    tap_key(window, Key::RightArrow);
    assert_eq!(kit.asked().len(), 1, "the keyboard is not on the sizes");
    tap_key(window, Key::LeftArrow);

    tap_with(window, Key::Shift, "\u{19}");
    tap_with(window, Key::Shift, "\u{19}");
    assert!(
        drawn("settings-scroll-back.png") == themes,
        "the themes did not come back"
    );
}

/// A choice made and the window closed at once: the answer comes to a window
/// nobody sees, so the small one says what was not kept - and nothing when all
/// went well.
#[test]
fn an_answer_that_comes_after_the_window_closed_is_said_in_the_small_one() {
    let surface = offscreen::start(1240, 760);
    let scratch = Scratch::new("late");
    let kit = scratch.kit(english());
    let _ = opened(&surface, &kit, Topic::Assistants);
    kit.main.close();
    kit.main
        .settled(SettingsNews::Assistants(ChangeSaved::Saved));
    assert!(kit.said.borrow().is_empty());
    kit.main.settled(SettingsNews::Assistants(no_room()));
    assert_eq!(
        *kit.said.borrow(),
        [format!(
            "AI assistants are still off, because the change was not saved: the settings file {} \
             could not be written to.",
            scratch.file().display()
        )]
    );
    // Said there, so the next opening does not say it a second time, and a
    // language chosen meanwhile is the one it opens in.
    kit.main.settled(SettingsNews::Language {
        chosen: None,
        saved: ChangeSaved::Saved,
    });
    assert_eq!(kit.reworded.get(), 1);
    let again = opened(&surface, &kit, Topic::Language);
    assert_eq!(again.view().get_said(), "");
    assert_eq!(data(again.view()).get_language(), 0);
}
