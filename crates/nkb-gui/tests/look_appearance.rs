//! The rebuilt windows drawn WITHOUT A SCREEN, in every theme and at the ends of
//! every size, for a person to look at (`target/tmp/appearance/look-*.png`) -
//! and measured where a measurement can say that something is wrong.
//!
//! One test in this binary, for the reason `offscreen/mod.rs` gives.

// A failed expectation in a test is a failed test.
#![allow(clippy::panic, clippy::expect_used)]

// Not every test draws with everything the harness has.
#[allow(dead_code)]
mod offscreen;

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use nkb_adapters::coded::with_codes;
use nkb_adapters::folders_page::Held;
use nkb_adapters::generators_page::{self, GeneratorsPage};
use nkb_adapters::help_page::{HelpPage, HelpTopic};
use nkb_adapters::language::{ENGLISH, LANGUAGES, Words, speak};
use nkb_adapters::page::{Changed, Step};
use nkb_adapters::query::KeyPress;
use nkb_adapters::settings_page::{Chosen, Topic};
use nkb_adapters::shortcuts_page::{ChangedIn, ShortcutsNow, ShortcutsPage};
use nkb_adapters::theme::{THEMES, Theme, theme_named};
use nkb_adapters::tool_text::BoxId;
use nkb_adapters::tools_page::{Kept, ToolsPage};
use nkb_adapters::values_page::{Library, Now, ValuesPage};
use nkb_adapters::{
    BuiltInCatalogue, FolderHolds, PackFolders, SettingsFile, TomlPackFormat, default_bindings,
};
use nkb_app::SourceSkipped;
use nkb_app::browse_packs::list_packs;
use nkb_app::ports::ShortcutRegistration;
use nkb_core::calendar::Day;
use nkb_core::hotkeys::{HotkeyAction, HotkeyChord};
use nkb_core::identity::ValueKey;
use nkb_gui::dress::{Look, dress};
use nkb_gui::live::{InUseNow, wired};
use nkb_gui::look::{MainWindow, Page, PartsGallery, SettingsData, SupportWindow};
use nkb_gui::main_window::folders::Folders;
use nkb_gui::main_window::generators::Generators;
use nkb_gui::main_window::help::{Help, shortcuts_of};
use nkb_gui::main_window::pages::{Shown, Side, side_lines};
use nkb_gui::main_window::settings::Settings;
use nkb_gui::main_window::shortcuts::Shortcuts;
use nkb_gui::main_window::start::Start;
use nkb_gui::main_window::tools::Tools;
use nkb_gui::main_window::values::Values;
use nkb_gui::main_words::say;
use nkb_gui::support;
use nkb_gui::trial::TrialKey;
use offscreen::{Pixel, draw, save, start};
use slint::platform::WindowEvent;
use slint::platform::software_renderer::MinimalSoftwareWindow;
use slint::{ComponentHandle, LogicalSize, ModelRc, VecModel};

/// 2026-10-15, so that a value with a date previews the same in every run.
const TODAY: Day = Day::from_days_since_1970(20_741);

/// The gallery is drawn this wide, and as tall as it asks.
const GALLERY_WIDTH: u32 = 1180;

struct Screen {
    window: Rc<MinimalSoftwareWindow>,
}

impl Screen {
    /// Draws at a size, and keeps the picture under `name`.
    fn at(&self, (width, height): (u32, u32), name: &str) -> Vec<Pixel> {
        self.window
            .set_size(slint::PhysicalSize::new(width, height));
        self.window.dispatch_event(WindowEvent::Resized {
            size: LogicalSize::new(width as f32, height as f32),
        });
        // The first pass places the lists, the second scrolls them.
        let _ = draw(&self.window, width, height);
        let picture = draw(&self.window, width, height);
        save(&picture, width, height, &format!("look-{name}.png"));
        picture
    }
}

fn theme(id: &str) -> Theme {
    *theme_named(id).expect("a theme of the table")
}

fn page() -> ValuesPage {
    let listing = list_packs(&BuiltInCatalogue::new(), &TomlPackFormat).expect("the packs list");
    let recent = |pack: &str| ValueKey {
        pack: pack.to_owned(),
        value: String::new(),
    };
    ValuesPage::new(
        Library::of(Ok(listing), TODAY, Vec::new()),
        Now {
            pack: Some("whitespace".to_owned()),
            next: Some("zero-width-space-x3".to_owned()),
            recent: vec![recent("unicode-text"), recent("numbers-extreme")],
            keys: Some("Alt+Shift+N".to_owned()),
            made: false,
        },
    )
}

/// How many colours a picture has at its edges' own line, which is none where a
/// part was drawn past the window.
fn colours(picture: &[Pixel]) -> usize {
    let mut seen: Vec<(u8, u8, u8)> = picture.iter().map(|p| (p.r, p.g, p.b)).collect();
    seen.sort_unstable();
    seen.dedup();
    seen.len()
}

#[test]
fn every_part_and_the_main_window_are_drawn_in_every_theme() {
    let screen = Screen {
        window: start(GALLERY_WIDTH, 800),
    };
    gallery_in_every_theme(&screen);
    main_window_in_every_theme_and_size(&screen);
    generators_in_every_width(&screen);
    tools_in_every_width(&screen);
    settings_in_every_width(&screen);
    help_in_every_width(&screen);
    start_in_every_width(&screen);
    shortcuts_in_every_theme(&screen);
    folders_in_every_state(&screen);
    support_in_every_theme(&screen);
    pages_in_every_language(&screen);
}

fn gallery_in_every_theme(screen: &Screen) {
    let gallery = PartsGallery::new().expect("the gallery builds");
    say(&gallery);
    let mut page = page();
    page.step(Step::Down);
    let lines = side_lines(&page.lines());
    gallery.set_lines(ModelRc::new(VecModel::from(lines)));
    gallery.set_coded(with_codes("first\u{200B}last").into());
    gallery.show().expect("the gallery shows");
    for of in THEMES {
        dress(&gallery, Look::usual(of));
        let _ = screen.at((GALLERY_WIDTH, 800), "parts-measured");
        let height = gallery.get_needed().ceil() as u32;
        let picture = screen.at((GALLERY_WIDTH, height), &format!("parts-{}", of.id));
        assert!(colours(&picture) > 40, "{} drew next to nothing", of.id);
    }
    gallery.hide().expect("the gallery hides");
}

fn main_window_in_every_theme_and_size(screen: &Screen) {
    let window = MainWindow::new().expect("the main window builds");
    say(&window);
    let side = Side::on(&window);
    let page = Values::on(&window, page());
    page.draw(&window, &side, Changed::ALL);
    window.show().expect("the main window shows");
    for of in THEMES {
        dress(&window, Look::usual(of));
        screen.at((1120, 720), &format!("main-{}", of.id));
    }

    let mut dark = Look::usual(theme("dark"));
    dress(&window, dark);
    screen.at((640, 440), "main-least-page");
    window.set_at_list(true);
    screen.at((640, 440), "main-least-list");
    window.set_at_list(false);
    screen.at((1920, 1040), "main-full-screen");

    for (text_size, window_size) in [(150, 100), (100, 150), (90, 80)] {
        dark.text_size = text_size;
        dark.window_size = window_size;
        dress(&window, dark);
        screen.at(
            (1120, 720),
            &format!("main-text-{text_size}-window-{window_size}"),
        );
    }

    dress(&window, Look::usual(theme("dark")));
    for letter in "zero width".chars() {
        let (_, changed) = page.press(press(&letter.to_string()));
        page.draw(&window, &side, changed);
        page.look_there(&window);
    }
    screen.at((1120, 720), "main-search");
    page.wipe();
    page.draw(&window, &side, Changed::ALL);
    page.step(&window, Step::In);
    let changed = page.step(&window, Step::Last);
    page.draw(&window, &side, changed);
    page.look_there(&window);
    screen.at((1120, 720), "main-last-value");
}

fn press(text: &str) -> KeyPress<'_> {
    KeyPress {
        text,
        control: false,
        alt: false,
        meta: false,
    }
}

/// The page of a generator: with nothing typed, with a limit, and as wide and as
/// narrow as the window gets.
fn generators_in_every_width(screen: &Screen) {
    let window = MainWindow::new().expect("the main window builds");
    say(&window);
    dress(&window, Look::usual(theme("dark")));
    let side = Side::on(&window);
    window.set_page(Page::Generators);
    let keys = Some("Alt+Shift+N".to_owned());
    let mut empty = GeneratorsPage::new(generators_page::Now {
        keys: keys.clone(),
        ..generators_page::Now::default()
    });
    let drawn = Generators::on(&window, empty.clone());
    drawn.draw(&window, &side, Changed::ALL);
    window.show().expect("the main window shows");
    screen.at((1240, 760), "generators-empty");

    for digit in "255".chars() {
        empty.typed(0, press(&digit.to_string()));
    }
    let made = Generators::on(&window, empty.clone());
    made.draw(&window, &side, Changed::ALL);
    screen.at((1240, 760), "generators-length");
    screen.at((1000, 640), "generators-beside");
    screen.at((640, 440), "generators-least");
    screen.at((1920, 1040), "generators-full-screen");

    let chosen = empty.chosen().expect("the limit makes values");
    let in_use = Generators::on(
        &window,
        GeneratorsPage::new(generators_page::Now {
            rule: Some(chosen.rule),
            next: Some("empty".to_owned()),
            keys,
        }),
    );
    in_use.draw(&window, &side, Changed::ALL);
    dress(&window, Look::usual(theme("light")));
    screen.at((1240, 760), "generators-in-use-light");

    for word in ["number", "date"] {
        let mut page = GeneratorsPage::new(generators_page::Now::default());
        for letter in word.chars() {
            page.press(press(&letter.to_string()));
        }
        for digit in "20261231".chars().take(if word == "date" { 8 } else { 2 }) {
            page.typed(0, press(&digit.to_string()));
        }
        let drawn = Generators::on(&window, page);
        drawn.draw(&window, &side, Changed::ALL);
        dress(&window, Look::usual(theme("dark")));
        screen.at((1240, 760), &format!("generators-{word}"));
    }
}

/// A text with every kind of character a person cannot see or tell apart: an
/// accent of its own, a space of no width, a letter from another script and a
/// line end.
const HARD: &str = "Cafe\u{301} \u{200B}p\u{430}ypal \u{202E}gnp.exe\n";

/// The page of the character inspector, or of the comparison, with these texts
/// in its boxes.
fn tools_page(texts: &[&str], compare: bool) -> Kept {
    let mut page = ToolsPage::new(Kept::default());
    if compare {
        page.next_tool();
    }
    let boxes = if compare {
        [BoxId::First, BoxId::Second]
    } else {
        [BoxId::Inspect; 2]
    };
    for (of, text) in boxes.into_iter().zip(texts) {
        page.typed(of, text).expect("it fits");
    }
    page.keep()
}

/// The page of the tools: empty, with a text and with two, and as wide and as
/// narrow as the window gets.
fn tools_in_every_width(screen: &Screen) {
    let window = MainWindow::new().expect("the main window builds");
    say(&window);
    dress(&window, Look::usual(theme("dark")));
    let side = Side::on(&window);
    window.set_page(Page::Tools);
    window.show().expect("the main window shows");
    let long = "The quick brown fox jumps over the lazy dog. ".repeat(40);
    let cases: [(&str, &[&str], bool); 6] = [
        ("inspect-empty", &[], false),
        ("inspect", &[HARD], false),
        ("inspect-long", &[&long], false),
        ("compare-empty", &[], true),
        ("compare", &["Caf\u{E9} 100 zl", HARD], true),
        ("compare-same", &["the same", "the same"], true),
    ];
    for (name, texts, compare) in cases {
        let tools = Tools::on(&window, tools_page(texts, compare));
        tools.draw(&window, &side, Changed::ALL);
        for (size, how) in [
            ((1240, 760), ""),
            ((1000, 640), "-beside"),
            ((640, 440), "-least"),
            ((1920, 1040), "-full-screen"),
        ] {
            screen.at(size, &format!("tools-{name}{how}"));
        }
    }
    let tools = Tools::on(&window, tools_page(&[HARD], false));
    tools.draw(&window, &side, Changed::ALL);
    for theme in THEMES {
        dress(&window, Look::usual(theme));
        screen.at((1240, 760), &format!("tools-inspect-{}", theme.id));
    }
}

/// The page of the settings, as somebody has it who chose `chosen`.
fn settings_page(window: &MainWindow, chosen: Chosen) -> Settings {
    let nowhere = std::env::temp_dir()
        .join("nkb-look-not-made")
        .join("settings.toml");
    Settings::on(
        window,
        Rc::new(RefCell::new(chosen)),
        SettingsFile::at(nowhere),
        Rc::new(folders(Err(SourceSkipped::NotSet), None)),
        ChangedIn::Page,
    )
}

/// Where packs come from besides the program: a folder of a person's own that is
/// not there yet, and what a look found in the team's.
fn folders(team: Result<&str, SourceSkipped>, holds: Option<FolderHolds>) -> Folders {
    let own = PathBuf::from("C:/Users/tester/AppData/Roaming/Naughty Keyboard/packs");
    let folders = Folders::new(PackFolders::new(team.map(PathBuf::from), Ok(own)));
    folders.found(Held {
        own: Some(FolderHolds::Skipped(SourceSkipped::Missing)),
        team: holds,
    });
    folders
}

/// The folders packs come from in each state a person may meet, and with one
/// held over the window.
fn folders_in_every_state(screen: &Screen) {
    const SHARE: &str = "//fileserver/quality-assurance/shared test data/naughty keyboard packs of the payments team";
    let window = MainWindow::new().expect("the main window builds");
    say(&window);
    dress(&window, Look::usual(theme("dark")));
    let side = Side::on(&window);
    window.set_page(Page::Settings);
    window.show().expect("the main window shows");
    let settings = settings_page(&window, Chosen::default());
    settings.draw(&window, &side, Changed::ALL);
    let changed = settings.show(Topic::Packs);
    settings.draw(&window, &side, changed);
    let data = window.global::<SettingsData<'_>>();
    let packs = FolderHolds::Packs {
        count: 12,
        instead: 2,
        misnamed: 1,
    };
    for (name, team, holds) in [
        ("read", Ok(SHARE), Some(packs)),
        ("reading", Ok(SHARE), None),
        (
            "no-answer",
            Ok(SHARE),
            Some(FolderHolds::Skipped(SourceSkipped::Unreachable)),
        ),
        ("setting-no-use", Err(SourceSkipped::SettingUnusable), None),
    ] {
        folders(team, holds).draw(&window);
        screen.at((1240, 760), &format!("packs-{name}"));
    }
    folders(Ok(SHARE), Some(packs)).draw(&window);
    data.set_dropping(true);
    screen.at((1240, 760), "packs-drop");
    data.set_dropping(false);
    data.set_choosing(true);
    screen.at((1240, 760), "packs-choosing");
    data.set_choosing(false);
    screen.at((640, 440), "packs-read-least");
    for theme in THEMES {
        dress(&window, Look::usual(theme));
        screen.at((1240, 760), &format!("packs-{}", theme.id));
    }
    let mut large = Look::usual(theme("dark"));
    (large.text_size, large.window_size) = (150, 150);
    dress(&window, large);
    screen.at((1240, 760), "packs-largest");
}

/// The page of the shortcuts, once the worker has said how they stand: the first
/// one waited for, one that another program holds, one that types a letter of a
/// keyboard, and one with other keys than the default.
fn shortcuts_page(window: &MainWindow) -> Shortcuts {
    let chord = |text| HotkeyChord::parse(text).expect("a chord the test writes reads");
    let defaults = default_bindings();
    let bindings = defaults
        .with(&[
            (HotkeyAction::CopyReport, chord("Ctrl+Alt+E")),
            (HotkeyAction::RestartPack, chord("F8")),
        ])
        .0;
    let mut registered: Vec<_> = (bindings.as_slice().iter())
        .map(|(action, held)| (*action, *held, ShortcutRegistration::Registered))
        .collect();
    for (action, _, outcome) in &mut registered {
        if *action == HotkeyAction::SkipValue {
            *outcome = ShortcutRegistration::Taken;
        }
    }
    let now = ShortcutsNow {
        bindings,
        registered,
        desktop: None,
    };
    let types = |held: HotkeyChord| held.alt.then_some('\u{119}');
    let mut page = ShortcutsPage::new(defaults, ChangedIn::Page, wired, types);
    page.stands(now.clone());
    assert!(page.begin(0));
    page.given_back(now);
    Shortcuts::with(window, page)
}

/// The shortcuts in every theme and at the ends of every size.
fn shortcuts_in_every_theme(screen: &Screen) {
    let window = MainWindow::new().expect("the main window builds");
    say(&window);
    dress(&window, Look::usual(theme("dark")));
    let side = Side::on(&window);
    window.set_page(Page::Settings);
    window.show().expect("the main window shows");
    let settings = settings_page(&window, Chosen::default());
    settings.draw(&window, &side, Changed::ALL);
    let changed = settings.show(Topic::Shortcuts);
    settings.draw(&window, &side, changed);
    shortcuts_page(&window).draw(&window);
    for (size, name) in [
        ((1240, 1500), "whole"),
        ((1240, 760), "usual"),
        ((640, 440), "least"),
    ] {
        screen.at(size, &format!("shortcuts-{name}"));
    }
    for theme in THEMES {
        dress(&window, Look::usual(theme));
        screen.at((1240, 1100), &format!("shortcuts-{}", theme.id));
    }
    let mut large = Look::usual(theme("dark"));
    (large.text_size, large.window_size) = (150, 150);
    dress(&window, large);
    screen.at((1240, 760), "shortcuts-largest");
}

/// Every topic of the settings, as wide and as narrow as the window gets, and
/// the first of them in every theme.
fn settings_in_every_width(screen: &Screen) {
    let window = MainWindow::new().expect("the main window builds");
    say(&window);
    dress(&window, Look::usual(theme("dark")));
    let side = Side::on(&window);
    window.set_page(Page::Settings);
    window.show().expect("the main window shows");
    let settings = settings_page(&window, Chosen::default());
    settings.draw(&window, &side, Changed::ALL);
    for topic in Topic::ALL {
        let changed = settings.show(topic);
        settings.draw(&window, &side, changed);
        for (size, how) in [
            ((1240, 760), ""),
            ((1000, 640), "-beside"),
            ((640, 440), "-least"),
            ((1920, 1040), "-full-screen"),
        ] {
            let name = format!("{topic:?}{how}").to_lowercase();
            screen.at(size, &format!("settings-{name}"));
        }
    }
    let changed = settings.show(Topic::Appearance);
    settings.draw(&window, &side, changed);
    for (at, theme) in THEMES.into_iter().enumerate() {
        let of = settings_page(
            &window,
            Chosen {
                theme: Some(theme.id.to_owned()),
                ..Chosen::default()
            },
        );
        of.draw(&window, &side, Changed::ALL);
        assert_eq!(
            window.global::<SettingsData<'_>>().get_theme(),
            i32::try_from(at).expect("few themes")
        );
        dress(&window, Look::usual(theme));
        screen.at((1240, 760), &format!("settings-theme-{}", theme.id));
    }
    let mut large = Look::usual(theme("dark"));
    (large.text_size, large.window_size) = (150, 150);
    dress(&window, large);
    screen.at((1240, 760), "settings-largest");
}

/// The help, with the shortcuts of a new start.
fn help_page(window: &MainWindow) -> Help {
    let now = InUseNow {
        shortcuts: Some(default_bindings()),
        ..InUseNow::default()
    };
    let page = HelpPage::new(HelpTopic::default(), shortcuts_of(&now));
    Help::on(window, page)
}

/// Every topic of the help, as wide and as narrow as the window gets, and the
/// first of them in every theme.
fn help_in_every_width(screen: &Screen) {
    let window = MainWindow::new().expect("the main window builds");
    say(&window);
    dress(&window, Look::usual(theme("dark")));
    let side = Side::on(&window);
    window.set_page(Page::Help);
    window.show().expect("the main window shows");
    let help = help_page(&window);
    help.draw(&window, &side, Changed::ALL);
    for topic in HelpTopic::ALL {
        let changed = help.show(topic);
        help.draw(&window, &side, changed);
        let name = format!("{topic:?}").to_lowercase();
        screen.at((1240, 760), &format!("help-{name}"));
        screen.at((640, 440), &format!("help-{name}-least"));
    }
    let changed = help.show(HelpTopic::FirstSteps);
    help.draw(&window, &side, changed);
    screen.at((1920, 1040), "help-full-screen");
    for theme in THEMES {
        dress(&window, Look::usual(theme));
        screen.at((1240, 760), &format!("help-theme-{}", theme.id));
    }
    let mut large = Look::usual(theme("dark"));
    (large.text_size, large.window_size) = (150, 150);
    dress(&window, large);
    screen.at((1240, 760), "help-largest");

    // The bar at the left edge with its icons alone.
    window.set_collapsed(true);
    screen.at((1240, 760), "collapsed-largest");
    for name in ["dark", "light", "contrast"] {
        dress(&window, Look::usual(theme(name)));
        screen.at((1240, 760), &format!("collapsed-{name}"));
    }
    dress(&window, Look::usual(theme("dark")));
    for size in [(640, 440), (640, 480), (1000, 640)] {
        screen.at(size, &format!("collapsed-{}x{}", size.0, size.1));
        window.set_collapsed(false);
        screen.at(size, &format!("expanded-{}x{}", size.0, size.1));
        window.set_collapsed(true);
    }
}

/// The start page of a new start, with nothing in its box yet.
fn start_page(window: &MainWindow) -> Start {
    window.set_page(Page::Start);
    Start::new(&InUseNow {
        shortcuts: Some(default_bindings()),
        ..InUseNow::default()
    })
}

/// Types `text` into the box of the start page, as the value `name`.
fn arrives(window: &MainWindow, page: &Start, text: &str, name: &str, breaks: &str) {
    for key in text.chars().map(String::from) {
        let key = TrialKey {
            text: &key,
            control: false,
            alt: false,
            shift: false,
            meta: false,
        };
        assert!(page.typed(window, key));
    }
    page.name(window, name.to_owned(), breaks.to_owned());
}

/// The start page before a value came and after, in every width and theme.
fn start_in_every_width(screen: &Screen) {
    let window = MainWindow::new().expect("the main window builds");
    say(&window);
    dress(&window, Look::usual(theme("dark")));
    let side = Side::on(&window);
    window.show().expect("the main window shows");
    let start = start_page(&window);
    start.draw(&window, &side, Changed::ALL);
    let sizes = [(1240, 760), (1920, 1040), (940, 640), (640, 440)];
    for size in sizes {
        screen.at(size, &format!("start-{}x{}", size.0, size.1));
    }
    arrives(
        &window,
        &start,
        " Kowalski",
        "Leading space",
        "Trimming that is done on one side only, and a comparison that then fails.",
    );
    for size in sizes {
        screen.at(size, &format!("start-arrived-{}x{}", size.0, size.1));
    }
    for theme in THEMES {
        dress(&window, Look::usual(theme));
        screen.at((1240, 760), &format!("start-theme-{}", theme.id));
    }
    let mut large = Look::usual(theme("dark"));
    (large.text_size, large.window_size) = (150, 150);
    dress(&window, large);
    screen.at((1240, 760), "start-largest");

    // A long value of what nobody can see, and more said of it than there is room.
    dress(&window, Look::usual(theme("dark")));
    let long = "\u{200B}\u{A0}x".repeat(60);
    let breaks = "A sentence that runs past the lines it is given. ".repeat(12);
    arrives(&window, &start, &long, "A value with a name", &breaks);
    screen.at((1240, 760), "start-long");
    window.hide().expect("the main window hides");
}

/// The window that asks for support, as large as it asks to be.
fn support_window(screen: &Screen, look: Look, failed: &str, name: &str) {
    let window = SupportWindow::new().expect("the window builds");
    support::say(&window);
    dress(&window, look);
    window.set_failed(failed.into());
    window.set_own_frame(true);
    window.show().expect("the window shows");
    let (width, height) = (window.get_wanted_width(), window.get_wanted_height());
    screen.at((width.ceil() as u32, height.ceil() as u32), name);
    window.hide().expect("the window hides");
}

fn support_in_every_theme(screen: &Screen) {
    for theme in THEMES {
        let name = format!("support-{}", theme.id);
        support_window(screen, Look::usual(theme), "", &name);
    }
    let mut large = Look::usual(theme("dark"));
    (large.text_size, large.window_size) = (150, 150);
    support_window(screen, large, "", "support-largest");
    let failed = "Your browser did not open. The page is https://donislawdev.com/support/";
    support_window(
        screen,
        Look::usual(theme("light")),
        failed,
        "support-failed",
    );
}

/// Sentences are longer in most languages than in English, so the pages are
/// drawn in each where they have the least room for them.
fn pages_in_every_language(screen: &Screen) {
    for language in LANGUAGES {
        if language == ENGLISH {
            continue;
        }
        let code = language.code;
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../languages/");
        let file = std::fs::read_to_string(format!("{folder}{code}.toml"))
            .expect("the language has its file");
        let words = Words::read(&file).expect("the file is TOML");
        speak(Some(Box::leak(Box::new(words))));

        let window = MainWindow::new().expect("the main window builds");
        say(&window);
        dress(&window, Look::usual(theme("dark")));
        let side = Side::on(&window);
        let values = Values::on(&window, page());
        values.draw(&window, &side, Changed::ALL);
        window.show().expect("the main window shows");
        screen.at((640, 440), &format!("language-{code}-next-least"));
        values.step(&window, Step::In);
        let changed = values.step(&window, Step::Last);
        values.draw(&window, &side, changed);
        values.look_there(&window);
        screen.at((1120, 720), &format!("language-{code}-values"));

        window.set_page(Page::Generators);
        let mut page = GeneratorsPage::new(generators_page::Now {
            keys: Some("Alt+Shift+N".to_owned()),
            ..generators_page::Now::default()
        });
        for digit in "255".chars() {
            page.typed(0, press(&digit.to_string()));
        }
        let generators = Generators::on(&window, page);
        generators.draw(&window, &side, Changed::ALL);
        screen.at((1240, 760), &format!("language-{code}-generators"));
        screen.at((640, 440), &format!("language-{code}-generators-least"));

        window.set_page(Page::Tools);
        for (name, texts, compare) in [
            ("inspect", &[HARD][..], false),
            ("compare", &["Caf\u{E9}", HARD][..], true),
        ] {
            let tools = Tools::on(&window, tools_page(texts, compare));
            tools.draw(&window, &side, Changed::ALL);
            screen.at((1240, 760), &format!("language-{code}-{name}"));
            screen.at((640, 440), &format!("language-{code}-{name}-least"));
        }

        window.set_page(Page::Settings);
        let settings = settings_page(&window, Chosen::default());
        settings.draw(&window, &side, Changed::ALL);
        for topic in Topic::ALL {
            let changed = settings.show(topic);
            settings.draw(&window, &side, changed);
            let name = format!("{topic:?}").to_lowercase();
            if topic == Topic::Shortcuts {
                shortcuts_page(&window).draw(&window);
                screen.at((1240, 1500), &format!("language-{code}-{name}-whole"));
            }
            screen.at((1240, 760), &format!("language-{code}-{name}"));
            screen.at((640, 440), &format!("language-{code}-{name}-least"));
        }

        window.set_page(Page::Help);
        let help = help_page(&window);
        help.draw(&window, &side, Changed::ALL);
        for topic in HelpTopic::ALL {
            let changed = help.show(topic);
            help.draw(&window, &side, changed);
            let name = format!("{topic:?}").to_lowercase();
            screen.at((1240, 760), &format!("language-{code}-help-{name}"));
        }

        let start = start_page(&window);
        start.draw(&window, &side, Changed::ALL);
        screen.at((1240, 760), &format!("language-{code}-start"));
        screen.at((640, 440), &format!("language-{code}-start-least"));
        window.hide().expect("the main window hides");
        let look = Look::usual(theme("dark"));
        support_window(screen, look, "", &format!("language-{code}-support"));
        speak(None);
    }
}
