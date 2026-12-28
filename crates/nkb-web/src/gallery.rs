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

use nkb_core::hotkeys::HotkeyAction;

use crate::firefox_keys::{chord, suggested};
use crate::json::Object;

mod form_checks;
mod own_packs;
mod states;
mod tool_texts;

use states::states;

/// 2026-12-03.
const TODAY: i32 = 20_790;
const PAGE: &str = "https://shop.example/checkout";
const BROWSER: &str = "Firefox 161";
const FILE: &str = "states.js";
const WRITE: &str = "NKB_WRITE_EXTENSION=1 cargo test -p nkb-web --lib gallery";

/// The browser a state is drawn in, by the shortcuts it gives before the
/// tester sets any, on Linux: Chrome none of the program's letters, Firefox
/// what the manifest asks for - and the same in a Firefox that was turned to
/// Polish after the install, where menus take some of them.
#[derive(Clone, Copy)]
enum Browser {
    Chrome,
    Firefox,
    FirefoxTurnedPolish,
}

impl Browser {
    const fn word(self) -> &'static str {
        match self {
            Self::Chrome => "chrome",
            Self::Firefox | Self::FirefoxTurnedPolish => "firefox",
        }
    }

    /// The browser as the panel's script says it to the module.
    fn on(self) -> Vec<String> {
        let words = match self {
            Self::Chrome => ["chromium", "linux", "en-US"],
            Self::Firefox => ["firefox", "linux", "en-US"],
            Self::FirefoxTurnedPolish => ["firefox", "linux", "pl"],
        };
        words.map(str::to_owned).to_vec()
    }

    /// The browser's list of the extension's commands, as `panel_model` takes
    /// it: the names, and beside them the shortcuts, empty for one not set.
    fn commands(self) -> (Vec<String>, Vec<String>) {
        HotkeyAction::ALL
            .iter()
            .map(|&action| {
                let key = match self {
                    Self::Chrome => None,
                    Self::Firefox | Self::FirefoxTurnedPolish => suggested(action, false),
                };
                (action.id().to_owned(), key.map(chord).unwrap_or_default())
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
    /// Where the generator window stands, when it is open, the same way.
    generator: Option<String>,
    /// What the pack folder window says came of the last click, when it is
    /// open: the JSON the module gave, or `null`.
    folder: Option<String>,
    /// Whether the About window is open over the panel.
    about: bool,
    /// The Tools window, when it is open: its model with every row of its
    /// list, as JSON text.
    tools: Option<String>,
    /// The window "Check the form", when it is open: the check it stands on,
    /// and what it waits for or just did, in the panel script's words.
    check: Option<(String, &'static [&'static str])>,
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
        crate::panel_model(
            self.kept(),
            names,
            shortcuts,
            self.browser.on(),
            open,
            TODAY,
        )
    }

    fn find_model(&self) -> Option<String> {
        let finding = self.find.as_ref()?;
        let (names, shortcuts) = self.browser.commands();
        Some(crate::find_model(
            self.kept(),
            finding,
            names,
            shortcuts,
            self.browser.on(),
            TODAY,
        ))
    }

    /// The shortcut the browser gives each command, by the command's name, for
    /// the list of shortcuts the gallery draws as the panel's script does.
    fn shortcuts(&self) -> String {
        let (names, shortcuts) = self.browser.commands();
        names
            .iter()
            .zip(&shortcuts)
            .fold(Object::new(), |object, (name, shortcut)| {
                object.text(name, shortcut)
            })
            .close()
    }

    fn generator_model(&self) -> Option<String> {
        self.generator.as_deref().map(crate::generator_model)
    }

    /// The pack folder window, with what came of the last click in it, as
    /// the panel's script puts the two together.
    fn folder_model(&self) -> Option<String> {
        let news = self.folder.as_deref()?;
        let model = crate::folder_model(&self.packs);
        let open = model.strip_suffix('}').expect("an object");
        Some(format!("{open},\"news\":{news}}}"))
    }

    fn about_model(&self) -> Option<String> {
        self.about.then(crate::about_model)
    }

    fn check_model(&self) -> Option<String> {
        let (check, doing) = self.check.as_ref()?;
        let (names, shortcuts) = self.browser.commands();
        let doing = doing.iter().map(|&word| word.to_owned()).collect();
        Some(crate::form_model(
            check,
            names,
            shortcuts,
            self.browser.on(),
            doing,
        ))
    }

    /// The models of the panel and of the windows open over it, each by its
    /// name in the file.
    fn parts(&self) -> Vec<(&'static str, String)> {
        [
            ("model", Some(self.model())),
            ("find", self.find_model()),
            ("generator", self.generator_model()),
            ("folder", self.folder_model()),
            ("about", self.about_model()),
            ("tools", self.tools.clone()),
            ("check", self.check_model()),
        ]
        .into_iter()
        .filter_map(|(name, model)| Some((name, model?)))
        .collect()
    }

    /// The panel and the window open over it, as the panel draws them.
    fn drawn(&self) -> String {
        self.parts().into_iter().map(|(_, model)| model).collect()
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
        let parts: Vec<String> = state
            .parts()
            .iter()
            .map(|(name, model)| format!("\"{name}\": {}", ascii(model)))
            .collect();
        let parts = parts.join(", ");
        if quotes_a_semicolon(&parts) {
            out.push_str(
                "  // prose-punctuation-exempt: the pack's own prose, where a semicolon is allowed (D31)\n",
            );
        }
        let _ = writeln!(
            out,
            "  \"{}\": {{ \"browser\": \"{}\", \"shortcuts\": {}, {parts} }},",
            state.name,
            state.browser.word(),
            state.shortcuts(),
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
