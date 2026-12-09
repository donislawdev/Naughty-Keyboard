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

use nkb_core::hotkeys::{Convention, HotkeyAction, default_bindings};

mod states;

use states::states;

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
    /// The copy of an imported folder: empty for none.
    packs: String,
    session: String,
    open: &'static [&'static str],
    shows: &'static str,
    /// Where "Find a value" stands, when it is open: the text the keys
    /// pressed in it left.
    find: Option<String>,
    /// Where the length limit window stands, when it is open, the same way.
    limit: Option<String>,
    /// What the pack folder window says came of the last click, when it is
    /// open: the JSON the module gave, or `null`.
    folder: Option<String>,
}

impl State {
    /// The three texts as the scripts hand them to the module.
    fn kept(&self) -> Vec<String> {
        vec![
            self.settings.clone(),
            self.packs.clone(),
            self.session.clone(),
        ]
    }

    fn model(&self) -> String {
        let (names, shortcuts) = self.browser.commands();
        let open = self.open.iter().map(|&fold| fold.to_owned()).collect();
        crate::panel_model(self.kept(), names, shortcuts, open, TODAY)
    }

    fn find_model(&self) -> Option<String> {
        let finding = self.find.as_ref()?;
        let (names, shortcuts) = self.browser.commands();
        Some(crate::find_model(
            self.kept(),
            finding,
            names,
            shortcuts,
            TODAY,
        ))
    }

    fn limit_model(&self) -> Option<String> {
        self.limit.as_deref().map(crate::limit_model)
    }

    /// The pack folder window, with what came of the last click in it, as
    /// the panel's script puts the two together.
    fn folder_model(&self) -> Option<String> {
        let news = self.folder.as_deref()?;
        let model = crate::folder_model(&self.packs);
        let open = model.strip_suffix('}').expect("an object");
        Some(format!("{open},\"news\":{news}}}"))
    }

    /// The panel and the window open over it, as the panel draws them.
    fn drawn(&self) -> String {
        format!(
            "{}{}{}{}",
            self.model(),
            self.find_model().unwrap_or_default(),
            self.limit_model().unwrap_or_default(),
            self.folder_model().unwrap_or_default()
        )
    }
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
        let limit = state.limit_model().map_or_else(String::new, |limit| {
            format!(", \"limit\": {}", ascii(&limit))
        });
        let folder = state.folder_model().map_or_else(String::new, |folder| {
            format!(", \"folder\": {}", ascii(&folder))
        });
        if [&model, &find, &limit, &folder]
            .into_iter()
            .any(|part| quotes_a_semicolon(part))
        {
            out.push_str(
                "  // prose-punctuation-exempt: the pack's own prose, where a semicolon is allowed (D31)\n",
            );
        }
        let _ = writeln!(
            out,
            "  \"{}\": {{ \"browser\": \"{}\", \"model\": {model}{find}{limit}{folder} }},",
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
