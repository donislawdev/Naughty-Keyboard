//! The language of the windows: the one the person chose, or the first language
//! of their system the program has (`D224`).
//!
//! The files with the words are carried inside this program, as the packs are,
//! so a language is there without a folder beside it. `nkb` carries none of
//! them: it speaks English only (untouchable rule 8). The browser extension has
//! each as a file of its own and loads one.
//!
//! A file is read when its language is first spoken, never at a start in
//! another one, and stays read: going back to it costs nothing.

use std::sync::OnceLock;

use nkb_adapters::language::{ENGLISH, Language, Words, best_language, language_named, speak};

/// Each language but English, with the contents of its file.
macro_rules! carried {
    ($($code:literal),+ $(,)?) => {
        [$(Carried {
            code: $code,
            text: include_str!(concat!("../../../languages/", $code, ".toml")),
            words: OnceLock::new(),
        }),+]
    };
}

struct Carried {
    code: &'static str,
    text: &'static str,
    words: OnceLock<Words>,
}

static CARRIED: [Carried; 1] = carried!["pl"];

/// Speaks the language with the code `chosen`, or the one the system prefers
/// when none was chosen, and says which it is.
pub fn speak_chosen(chosen: Option<&str>) -> Language {
    let language = chosen
        .and_then(language_named)
        .unwrap_or_else(system_language);
    speak(words_of(language));
    language
}

/// The first language the person has set in their system that the program has.
#[must_use]
pub fn system_language() -> Language {
    best_language(&sys_locale::get_locales().collect::<Vec<_>>())
}

/// The words of a language, `None` for English, which needs none.
///
/// A file that does not read would be English too. The guards read every one of
/// them, so a program that ships holds none.
fn words_of(language: Language) -> Option<&'static Words> {
    if language == ENGLISH {
        return None;
    }
    let carried = CARRIED.iter().find(|held| held.code == language.code)?;
    Some(
        carried
            .words
            .get_or_init(|| Words::read(carried.text).unwrap_or_default()),
    )
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use nkb_adapters::language::LANGUAGES;

    use super::*;

    /// A language in the list and not in here would open every window in
    /// English after the person chose it.
    #[test]
    fn every_language_is_carried_and_its_file_reads() {
        let carried: BTreeSet<&str> = CARRIED.iter().map(|held| held.code).collect();
        let listed: BTreeSet<&str> = LANGUAGES
            .iter()
            .filter(|language| **language != ENGLISH)
            .map(|language| language.code)
            .collect();
        assert_eq!(carried, listed);
        assert_eq!(CARRIED.len(), listed.len(), "one carried twice");
        for held in &CARRIED {
            assert!(Words::read(held.text).is_ok(), "{}", held.code);
        }
        for language in LANGUAGES {
            assert_eq!(words_of(language).is_none(), language == ENGLISH);
        }
    }
}
