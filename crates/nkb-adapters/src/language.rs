//! The language the windows and the extension speak, and the words they speak it
//! with (`D224`).
//!
//! # The English sentence is the key
//!
//! A sentence is written once, in English, in the table of its module under
//! [`crate::i18n`]. A translation stands in `languages/<code>.toml`, under the
//! name of that module and beside the sentence it translates:
//!
//! ```toml
//! [palette]
//! "Shortcuts" = "..."
//! ```
//!
//! So a sentence reworded in English has no translation any more, and
//! `tests/languages.rs` names it in every language. A key invented for each
//! sentence would keep the old translation in place, and nobody would hear that
//! it no longer says the same.
//!
//! # One language for the whole program
//!
//! The words are shown from the thread that draws and written on the threads
//! that work, so the language belongs to the program and not to a call. Nothing
//! is spoken until [`speak`] is called, and nothing spoken means English: `nkb`
//! never calls it, which is how the command line stays English for good
//! (untouchable rule 8).
//!
//! # What is English in every language
//!
//! The block for a ticket (`D68`) is read by whoever fixes the fault, so it is
//! made inside [`in_english`] whatever the windows speak.
//!
//! # A missing word is never a missing sentence
//!
//! What has no translation is shown in English. The guards keep the files
//! complete, and a window with one English line in it is still better than one
//! that does not open.

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::{PoisonError, RwLock};

use toml_edit::DocumentMut;

/// A language the program has its words in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Language {
    /// The name of its file and its name in the settings file. A public name
    /// (untouchable rule 3), the same one the website uses in its addresses.
    pub code: &'static str,
    /// What the people who speak it call it, so that somebody who opened the
    /// program in a language they cannot read still finds their own.
    pub own_name: &'static str,
}

/// The language the sentences are written in.
pub const ENGLISH: Language = Language {
    code: "en",
    own_name: "English",
};

/// Every language, English first and the others by their own name - the order
/// the lists show them in. One is here when its file is in `languages/`, and
/// `tests/languages.rs` holds the two to each other.
pub const LANGUAGES: [Language; 2] = [ENGLISH, language("pl", "Polski")];

const fn language(code: &'static str, own_name: &'static str) -> Language {
    Language { code, own_name }
}

/// The language with this code, exactly as [`LANGUAGES`] writes it.
#[must_use]
pub fn language_named(code: &str) -> Option<Language> {
    LANGUAGES.into_iter().find(|language| language.code == code)
}

/// The first of the languages a person prefers that the program has, and
/// English when it has none of them.
///
/// `preferred` is what the system or the browser says, the most wanted first,
/// as language tags: `pl-PL`, `zh-Hant-TW`, or `pt_BR` as Linux writes one. The
/// region is not asked for - a person who reads German in Austria reads our
/// German - with two exceptions where it decides what can be read: Chinese is
/// written in two scripts, and our Portuguese is the one of Brazil, which is
/// still closer to a reader in Portugal than English is.
#[must_use]
pub fn best_language<S: AsRef<str>>(preferred: &[S]) -> Language {
    preferred
        .iter()
        .find_map(|tag| language_of_tag(tag.as_ref()))
        .unwrap_or(ENGLISH)
}

/// The script Chinese is written in, when a tag names it, and the regions that
/// write the traditional one when it does not.
const TRADITIONAL_CHINESE: [&str; 4] = ["hant", "tw", "hk", "mo"];
const SIMPLIFIED_CHINESE: &str = "hans";

fn language_of_tag(tag: &str) -> Option<Language> {
    language_named(&code_of_tag(tag)?)
}

/// The code this program would give the language of a tag, whether or not it has
/// that language.
fn code_of_tag(tag: &str) -> Option<String> {
    // `pl_PL.UTF-8` and `ca_ES@valencia` are how Linux writes one.
    let tag = tag.split(['.', '@']).next()?.to_ascii_lowercase();
    let parts: Vec<&str> = tag.split(['-', '_']).collect();
    let code = match *parts.first()? {
        "zh" if parts.contains(&SIMPLIFIED_CHINESE) => "zh-hans",
        "zh" if parts.iter().any(|part| TRADITIONAL_CHINESE.contains(part)) => "zh-hant",
        "zh" => "zh-hans",
        "pt" => "pt-br",
        // The code Indonesian had before 1989, which old systems still give.
        "in" => "id",
        other => other,
    };
    Some(code.to_owned())
}

/// The words of one language: every English sentence of the program with its
/// translation.
///
/// Built once for a language and kept for as long as the program runs, so a
/// sentence can be handed out as the `&'static str` its English one is.
#[derive(Debug, Default)]
pub struct Words {
    /// By the English sentence, then by the module that says it: the same word
    /// can be a button in one window and a heading in another.
    said: HashMap<Box<str>, Vec<(Box<str>, &'static str)>>,
}

impl Words {
    /// Reads the text of a `languages/<code>.toml`.
    ///
    /// The translations are leaked, so this is called once for a language.
    ///
    /// # Errors
    ///
    /// The parser's own words, when the text is not TOML. Something in it that
    /// is not a sentence in a table is left out, and the guards say so before a
    /// release does.
    pub fn read(text: &str) -> Result<Self, String> {
        let document: DocumentMut = text
            .parse()
            .map_err(|error: toml_edit::TomlError| error.message().to_owned())?;
        let mut words = Self::default();
        for (section, table) in document.iter() {
            for (english, translated) in table.as_table_like().iter().flat_map(|it| it.iter()) {
                words.keep(section, english, translated.as_str().unwrap_or_default());
            }
        }
        Ok(words)
    }

    /// Keeps one translation. An empty one is a sentence nobody has translated
    /// yet, which stays in English.
    fn keep(&mut self, section: &str, english: &str, translated: &str) {
        if !translated.is_empty() {
            let translated = Box::leak(Box::from(translated));
            let said = self.said.entry(english.into()).or_default();
            said.push((section.into(), translated));
        }
    }

    /// What `english`, said by `module`, is in this language.
    fn find(&self, module: &str, english: &str) -> Option<&'static str> {
        let said = self.said.get(english)?;
        let asked = section_of(module);
        said.iter()
            .find(|(section, _)| **section == *asked)
            .map(|(_, translated)| *translated)
    }
}

/// The name the table of a module has in a language file: the path of the module
/// without the crate and without `i18n`, with a hyphen where Rust has `::` or an
/// underscore. The module `i18n` itself is `general`.
///
/// The one place that says it, read by the guards too.
#[must_use]
pub fn section_of(module: &str) -> String {
    let inside = module.split_once("::").map_or("", |(_, inside)| inside);
    match inside.strip_prefix("i18n").unwrap_or(inside) {
        "" => String::from("general"),
        named => named
            .trim_start_matches("::")
            .replace("::", "-")
            .replace('_', "-"),
    }
}

/// The words spoken now. `None` is English.
static SPOKEN: RwLock<Option<&'static Words>> = RwLock::new(None);

thread_local! {
    /// How many [`in_english`] calls this thread is inside.
    static ENGLISH_ONLY: Cell<usize> = const { Cell::new(0) };
}

/// From now on every sentence is said with `words`, on every thread. `None` is
/// English.
pub fn speak(words: Option<&'static Words>) {
    *SPOKEN.write().unwrap_or_else(PoisonError::into_inner) = words;
}

/// Runs `make` with every sentence in English, on this thread and for this call
/// only - for a text that somebody else is going to read.
pub fn in_english<T>(make: impl FnOnce() -> T) -> T {
    struct Inside;
    impl Drop for Inside {
        // Counted down when `make` panics too, or a panic caught further up
        // would leave this thread in English for good.
        fn drop(&mut self) {
            ENGLISH_ONLY.with(|depth| depth.set(depth.get().saturating_sub(1)));
        }
    }
    ENGLISH_ONLY.with(|depth| depth.set(depth.get().saturating_add(1)));
    let _inside = Inside;
    make()
}

/// A sentence of a table, or whatever a table holds sentences in.
pub trait Sentence {
    /// The same in the language spoken now. `module` is the module that says it.
    #[must_use]
    fn said_by(self, module: &str) -> Self;
}

impl Sentence for &'static str {
    fn said_by(self, module: &str) -> Self {
        if ENGLISH_ONLY.with(Cell::get) > 0 {
            return self;
        }
        let spoken = *SPOKEN.read().unwrap_or_else(PoisonError::into_inner);
        spoken
            .and_then(|words| words.find(module, self))
            .unwrap_or(self)
    }
}

/// A key that has no sentence stays without one.
impl Sentence for Option<&'static str> {
    fn said_by(self, module: &str) -> Self {
        self.map(|sentence| sentence.said_by(module))
    }
}

/// A name and the sentence under it.
impl Sentence for (&'static str, &'static str) {
    fn said_by(self, module: &str) -> Self {
        (self.0.said_by(module), self.1.said_by(module))
    }
}

/// Wraps a table of sentences, so that what comes out of it is in the language
/// spoken now.
///
/// 🔴 Every text literal inside the brackets is a sentence to translate, and
/// `tests/languages.rs` asks each language for it. A name of a key, a command
/// or a file therefore stays outside.
macro_rules! said {
    ($sentences:expr) => {
        $crate::language::Sentence::said_by($sentences, module_path!())
    };
}

pub(crate) use said;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tag_names_a_language_in_the_shapes_systems_write_it() {
        for (tag, code) in [
            ("pl-PL", "pl"),
            ("pl", "pl"),
            ("pl_PL.UTF-8", "pl"),
            ("DE-at", "de"),
            ("ca_ES@valencia", "ca"),
            ("pt-PT", "pt-br"),
            ("pt_BR", "pt-br"),
            ("zh-CN", "zh-hans"),
            ("zh-Hans-HK", "zh-hans"),
            ("zh-Hant-TW", "zh-hant"),
            ("zh_TW.UTF-8", "zh-hant"),
            ("zh", "zh-hans"),
            ("in-ID", "id"),
        ] {
            assert_eq!(code_of_tag(tag).as_deref(), Some(code), "{tag}");
        }
    }

    #[test]
    fn the_first_language_the_program_has_is_taken_and_english_when_it_has_none() {
        let best = |tags: &[&str]| best_language(tags).code;
        // The first one we have, not the first one wanted.
        assert_eq!(best(&["nb-NO", "pl-PL", "en-US"]), "pl");
        // English wanted before a language we have is English.
        assert_eq!(best(&["en-GB", "pl-PL"]), "en");
        for none in [
            &["hi-IN", "ar-SA"][..],
            &["C", "POSIX", "", "-", "@", "."],
            &[],
        ] {
            assert_eq!(best(none), "en", "{none:?}");
        }
    }

    #[test]
    fn a_table_is_named_after_its_module() {
        for (module, section) in [
            ("nkb_adapters::i18n", "general"),
            ("nkb_adapters::i18n::palette", "palette"),
            ("nkb_adapters::i18n::browser::form", "browser-form"),
            (
                "nkb_adapters::boundary_text::length",
                "boundary-text-length",
            ),
        ] {
            assert_eq!(section_of(module), section);
        }
    }

    #[test]
    fn a_word_is_looked_up_under_the_module_that_says_it() {
        let words = Words::read(concat!(
            "[palette]\n\"Copy\" = \"Kopiuj\"\n",
            "[tools]\n\"Copy\" = \"Kopia\"\n\"Odd\" = 5\n\"New\" = \"\"\n",
        ))
        .unwrap_or_default();
        assert_eq!(words.find("a::i18n::palette", "Copy"), Some("Kopiuj"));
        assert_eq!(words.find("a::i18n::tools", "Copy"), Some("Kopia"));
        assert_eq!(words.find("a::i18n::packs", "Copy"), None);
        assert_eq!(words.find("a::i18n::tools", "Odd"), None);
        assert_eq!(words.find("a::i18n::tools", "New"), None);
        assert!(Words::read("[palette").is_err());
    }
}
