//! The states of the side panel the gallery draws (`extension/gallery/`),
//! made by this module the way the panel makes them: presses on a field a test
//! lays out, and the panel's model of what they left.
//!
//! # What this writes, and why it is a test
//!
//! A gallery of models written by hand drifts from the panel: it shows words
//! the panel never says and misses the ones it does. So the gallery draws the
//! models this test makes with [`crate::panel_model`], from the same presses,
//! texts and words the extension runs, kept in `extension/gallery/states.js`.
//! With `NKB_WRITE_EXTENSION=1` it writes the file. Without it, it compares
//! the file with what the module makes now and fails on any difference, so a
//! change of the panel's model or of its words reaches the gallery in the same
//! change. Each state also names the words it is there for, and the test fails
//! on a state whose model no longer holds them.
//!
//! What only the panel's script makes - the list of shortcuts, a panel whose
//! module did not load - the gallery makes itself (`gallery.js`).

#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]

use std::fmt::Write as _;
use std::path::PathBuf;

use nkb_adapters::i18n::browser::Check;
use nkb_core::hotkeys::{Convention, HotkeyAction, default_bindings};
use nkb_core::identity::ValueKey;

use crate::fake_field::FakeField;
use crate::field::{About, Declared};
use crate::state::{Session, Settings, Way};
use nkb_adapters::picker::Stance;

/// 2026-12-03.
const TODAY: i32 = 20_790;
const PAGE: &str = "https://shop.example/checkout";
const BROWSER: &str = "Firefox 161";
const FILE: &str = "states.js";
const WRITE: &str = "NKB_WRITE_EXTENSION=1 cargo test -p nkb-web --lib gallery";

/// The browser a state is drawn in, by the shortcuts it gives before the
/// tester sets any, on Windows and Linux (extension/build.py): Chrome none of
/// the program's letters, Firefox all but the three that open its menus.
#[derive(Clone, Copy)]
enum Browser {
    Chrome,
    Firefox,
}

impl Browser {
    const fn word(self) -> &'static str {
        match self {
            Self::Chrome => "chrome",
            Self::Firefox => "firefox",
        }
    }

    /// The browser's list of the extension's commands, as `panel_model` takes
    /// it: the names, and beside them the shortcuts, empty for one not set.
    fn commands(self) -> (Vec<String>, Vec<String>) {
        let bindings = default_bindings(Convention::Windows);
        HotkeyAction::ALL
            .iter()
            .map(|&action| {
                let key = bindings
                    .iter()
                    .find(|(bound, _)| *bound == action)
                    .map(|(_, chord)| chord.key.name())
                    .expect("every action is in the default table");
                let given = match self {
                    Self::Firefox if !["B", "H", "S"].contains(&key) => {
                        format!("Alt+Shift+{key}")
                    }
                    Self::Chrome | Self::Firefox => String::new(),
                };
                (action.id().to_owned(), given)
            })
            .unzip()
    }
}

/// One state of the panel: the texts the extension keeps after some presses,
/// what the tester holds open, and the words the state is there for.
struct State {
    name: &'static str,
    browser: Browser,
    settings: String,
    session: String,
    open: &'static [&'static str],
    shows: &'static str,
    /// Where "Find a value" stands, when it is open: the text the keys
    /// pressed in it left.
    find: Option<String>,
}

impl State {
    fn model(&self) -> String {
        let (names, shortcuts) = self.browser.commands();
        let open = self.open.iter().map(|&fold| fold.to_owned()).collect();
        crate::panel_model(&self.settings, &self.session, names, shortcuts, open, TODAY)
    }

    fn find_model(&self) -> Option<String> {
        let finding = self.find.as_ref()?;
        let (names, shortcuts) = self.browser.commands();
        Some(crate::find_model(
            &self.settings,
            &self.session,
            finding,
            names,
            shortcuts,
            TODAY,
        ))
    }

    /// The panel and the window open over it, as the panel draws them.
    fn drawn(&self) -> String {
        format!("{}{}", self.model(), self.find_model().unwrap_or_default())
    }
}

fn press(settings: &str, session: &str, action: HotkeyAction, field: &FakeField) -> String {
    crate::press_with(
        settings,
        session,
        action.id(),
        field,
        (PAGE, BROWSER),
        TODAY,
    )
}

/// The session `count` presses of "type the value shown" leave, from the start.
fn typed(settings: &str, count: usize, field: &FakeField) -> String {
    (0..count).fold(String::new(), |session, _| {
        press(settings, &session, HotkeyAction::NextValue, field)
    })
}

fn state(
    name: &'static str,
    browser: Browser,
    (settings, session): (&str, &str),
    open: &'static [&'static str],
    shows: &'static str,
) -> State {
    State {
        name,
        browser,
        settings: settings.to_owned(),
        session: session.to_owned(),
        open,
        shows,
        find: None,
    }
}

/// A state with "Find a value" open over the panel, after `keys` pressed in it,
/// named as the browser names them.
fn finding(
    name: &'static str,
    browser: Browser,
    (settings, session): (&str, &str),
    keys: &[&str],
    shows: &'static str,
) -> State {
    let (kept, now) = (Settings::read(settings), Session::read(session));
    let stance = keys.iter().fold(Stance::default(), |stance, key| {
        crate::find::key(&kept, &now, &stance, key, &[], crate::day(TODAY)).stance
    });
    State {
        find: Some(crate::find::write(&stance)),
        ..state(name, browser, (settings, session), &[], shows)
    }
}

/// Every state the gallery draws, in the order it draws them.
fn states() -> Vec<State> {
    let fresh = "";
    // A form's field as a page names it, so the band and the block show a
    // label and the attributes a developer finds it by.
    let whole = FakeField {
        about: About {
            tag: "input".to_owned(),
            label: "Last name".to_owned(),
            id: "last-name".to_owned(),
            name: "lastName".to_owned(),
            transform: String::new(),
        },
        ..FakeField::keeping_all()
    };
    let first = typed(fresh, 1, &whole);
    let third = typed(fresh, 3, &whole);
    let recent = Settings {
        recent: [
            "unicode-text/rtl-override",
            "whitespace/leading-space",
            "injections/single-quote",
        ]
        .iter()
        .filter_map(|reference| ValueKey::parse(reference))
        .collect(),
        ..Settings::default()
    }
    .write();
    let cut = FakeField {
        keeps: |text| Some(text.chars().take(5).collect()),
        declared: Declared::from(|name| match name {
            "maxlength" => Some("5".to_owned()),
            "required" => Some(String::new()),
            _ => None,
        }),
        about: About {
            transform: "uppercase".to_owned(),
            ..whole.about.clone()
        },
        ..FakeField::keeping_all()
    };
    let password = FakeField {
        kind: "password",
        keeps: |_| None,
        failed: vec![Check::TooShort],
        ..FakeField::keeping_all()
    };
    let date = FakeField {
        kind: "date",
        set: true,
        keeps: |_| Some(String::new()),
        ..FakeField::keeping_all()
    };
    let email = FakeField {
        kind: "email",
        failed: vec![Check::TypeMismatch],
        message: "Please include an \"@\" in the email address.",
        ..FakeField::keeping_all()
    };
    let around = FakeField {
        before: Some("Dear "),
        keeps: |text| Some(format!("Dear {text}")),
        ..FakeField::keeping_all()
    };
    let insert = crate::settings_with_way(fresh, "insert");
    // A pack whose first value the bundled typeface does not draw by itself.
    let emoji = Settings {
        pack: Some("emoji-complex".to_owned()),
        way: Way::Replace,
        ..Settings::default()
    }
    .write();
    let copied = crate::press_in_panel(fresh, &first, "copy-report", TODAY);
    let gone = Settings {
        pack: Some("a-pack-of-another-version".to_owned()),
        way: Way::Replace,
        ..Settings::default()
    }
    .write();
    let (chrome, firefox) = (Browser::Chrome, Browser::Firefox);
    vec![
        state(
            "first-run-chrome",
            chrome,
            (fresh, fresh),
            &[],
            "Set a shortcut for",
        ),
        state(
            "first-run-firefox",
            firefox,
            (fresh, fresh),
            &[],
            "Nothing sent yet",
        ),
        state(
            "next-and-folded",
            firefox,
            (fresh, &third),
            &[],
            "value 4 of 12",
        ),
        state(
            "last-whole",
            firefox,
            (fresh, &first),
            &["last"],
            "kept whole",
        ),
        state(
            "last-cut",
            firefox,
            (fresh, &typed(fresh, 1, &cut)),
            &["last"],
            "cut at its limit",
        ),
        state(
            "report-open",
            firefox,
            (fresh, &first),
            &["last", "report"],
            "Value:    whitespace/trailing-space",
        ),
        state(
            "report-copied",
            firefox,
            (fresh, &copied),
            &["last", "report", "copy-report"],
            "Copied",
        ),
        state(
            "report-failed",
            firefox,
            (
                fresh,
                &crate::report_failed(
                    &copied,
                    "the browser did not let the extension write to the clipboard",
                ),
            ),
            &["last"],
            "was not copied",
        ),
        state(
            "password",
            firefox,
            (fresh, &typed(fresh, 1, &password)),
            &["last"],
            "never read",
        ),
        state(
            "date-set",
            firefox,
            (fresh, &typed(fresh, 1, &date)),
            &["last"],
            "takes no typing",
        ),
        state(
            "browser-check",
            firefox,
            (fresh, &typed(fresh, 1, &email)),
            &["last"],
            "Please include",
        ),
        state(
            "insert-at-cursor",
            firefox,
            (&insert, &typed(&insert, 1, &around)),
            &["last"],
            "\"chosen\":1",
        ),
        state(
            "typeface-note",
            firefox,
            (&emoji, &typed(&emoji, 1, &whole)),
            &["last"],
            "not guaranteed by the bundled font: U+1F468",
        ),
        state(
            "end-of-pack",
            firefox,
            (fresh, &typed(fresh, 12, &whole)),
            &[],
            // No value at the end, and still the lines of stepping back and
            // repeating.
            r#""value":null,"lines":["Alt+Shift+P goes back and types value 11","Alt+Shift+R types value 12 again"]"#,
        ),
        state(
            "end-of-pack-said",
            firefox,
            (fresh, &typed(fresh, 13, &whole)),
            &[],
            "Press again to start over",
        ),
        state(
            "refused-frame",
            firefox,
            (
                fresh,
                &crate::refused(&first, "other-origin-frame", "https://pay.example"),
            ),
            &[],
            "pay.example",
        ),
        state(
            "refused-no-access",
            chrome,
            (fresh, &crate::refused(fresh, "no-access", "")),
            &[],
            "nothing was typed",
        ),
        state(
            "pressed-while-busy",
            firefox,
            (fresh, &crate::pressed_while_busy(&first, "next-value")),
            &[],
            "still",
        ),
        state(
            "pack-gone",
            firefox,
            (&gone, fresh),
            &[],
            "is not in this version",
        ),
        finding(
            "find-opened",
            firefox,
            (fresh, &first),
            &[],
            "Search values and packs",
        ),
        finding(
            "find-pack-open",
            firefox,
            (fresh, &first),
            &["ArrowRight", "ArrowDown", "ArrowDown"],
            "\"kind\":\"restart\"",
        ),
        finding(
            "find-query",
            chrome,
            (fresh, &first),
            &["b", "o", "m"],
            "in its",
        ),
        finding(
            "find-nothing",
            chrome,
            (fresh, &first),
            &["q", "q", "q"],
            "Nothing matches",
        ),
        // The values chosen last in the window, opened above the packs: one of
        // the pack in use and two of others, the most recent first.
        finding(
            "find-recent",
            firefox,
            (&recent, &first),
            &["ArrowUp", "ArrowRight"],
            "\"fold\":true",
        ),
    ]
}

/// A JSON text with every character beyond ASCII written as an escape, so
/// the file holds no character a reader of the repository cannot see.
fn ascii(json: &str) -> String {
    let mut out = String::with_capacity(json.len());
    for character in json.chars() {
        if character.is_ascii() {
            out.push(character);
        } else {
            for unit in character.encode_utf16(&mut [0; 2]) {
                let _ = write!(out, "\\u{unit:04x}");
            }
        }
    }
    out
}

/// Whether `model` quotes a semicolon inside a sentence, which the prose of a
/// pack may hold and the repository's own prose may not: the line gets the
/// exemption the guard of the repository's prose reads
/// (`crates/nkb-core/tests/prose_punctuation.rs`), which fails in turn on an
/// exemption that exempts nothing.
fn quotes_a_semicolon(model: &str) -> bool {
    model
        .as_bytes()
        .windows(3)
        .any(|three| three[0] == b';' && three[1] == b' ' && three[2].is_ascii_alphabetic())
}

/// The file as the module makes it now.
fn file_text(states: &[State]) -> String {
    let mut out = format!(
        "// Written by `{WRITE}` from the module's own model of the\n\
         // side panel (crates/nkb-web/src/gallery.rs): what the panel draws after the\n\
         // presses each state names. Not to be edited: the same test fails when this\n\
         // file and the module disagree.\n\n\"use strict\";\n\nglobalThis.nkbGalleryStates = {{\n"
    );
    for state in states {
        let model = ascii(&state.model());
        let find = state
            .find_model()
            .map_or_else(String::new, |find| format!(", \"find\": {}", ascii(&find)));
        if quotes_a_semicolon(&model) || quotes_a_semicolon(&find) {
            out.push_str(
                "  // prose-punctuation-exempt: the pack's own prose, where a semicolon is allowed (D31)\n",
            );
        }
        let _ = writeln!(
            out,
            "  \"{}\": {{ \"browser\": \"{}\", \"model\": {model}{find} }},",
            state.name,
            state.browser.word(),
        );
    }
    out.push_str("};\n");
    out
}

#[test]
fn every_state_holds_the_words_it_is_there_for_and_no_two_are_alike() {
    let all = states();
    let models: Vec<String> = all.iter().map(State::drawn).collect();
    for (state, model) in all.iter().zip(&models) {
        assert!(
            model.contains(state.shows),
            "{} does not show {:?}: {model}",
            state.name,
            state.shows
        );
    }
    for (at, model) in models.iter().enumerate() {
        let twin = models[..at].iter().position(|earlier| earlier == model);
        assert!(
            twin.is_none(),
            "{} draws what {} draws",
            all[at].name,
            all[twin.unwrap_or(0)].name
        );
    }
}

#[test]
fn the_gallery_draws_the_panel_as_the_module_makes_it() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../extension/gallery")
        .join(FILE);
    let made = file_text(&states());
    if std::env::var_os("NKB_WRITE_EXTENSION").is_some() {
        std::fs::write(&path, &made).expect("the gallery's states are written");
        return;
    }
    let kept = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        kept == made,
        "{} is not what the module makes now. Write it again:\n  {WRITE}",
        path.display()
    );
}
