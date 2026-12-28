//! The translations of the windows and the extension, held to what the program
//! says (`D224`).
//!
//! A language file is complete when it has every sentence of the source and
//! nothing else, so a sentence added, reworded or removed in English shows up
//! here in every language. What cannot be checked here is whether a translation
//! is a good one: that is read by a person.
//!
//! With `NKB_WRITE_LANGUAGES=1` the files are rewritten in the order of the
//! source, with an empty text for every sentence that has no translation yet
//! and without what the program no longer says:
//!
//! ```text
//! NKB_WRITE_LANGUAGES=1 cargo test -p nkb-adapters --test languages
//! ```
//!
//! An empty text fails the check, so such a file cannot be released.

// A failed expectation in a test is a failed test.
#![allow(clippy::panic, clippy::expect_used)]

#[allow(dead_code)]
#[path = "../../nkb-core/tests/repo_text/mod.rs"]
mod repo_text;
#[path = "languages/sentences.rs"]
mod sentences;
#[allow(dead_code)]
#[path = "../../nkb-core/tests/test_files/mod.rs"]
mod test_files;

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::PathBuf;

use nkb_adapters::language::{ENGLISH, LANGUAGES, section_of};
use nkb_core::text::needs_escaping;
use sentences::{Module, modules};
use toml_edit::{DocumentMut, Item};

/// Where the language files are, from the root of the repository.
const FOLDER: &str = "languages";

/// The fewest sentences the source can have. A reader that stopped finding the
/// tables would otherwise call an empty file complete.
const SENTENCES_AT_LEAST: usize = 800;

/// Spaces that do not break a line, which French and Czech typography ask for.
/// Written as an escape in the file, so that a reader sees them.
const KEPT_SPACES: [char; 2] = ['\u{a0}', '\u{202f}'];

/// Text in the modules of the tables that stands outside them on purpose: the
/// commands a sentence names, which are typed as they are.
const OUTSIDE: [(&str, &str); 3] = [
    ("generator", "nkb show {pack}"),
    ("generator", "nkb emit {pack}"),
    ("settings-window", "nkb mcp config"),
];

fn folder() -> PathBuf {
    repo_text::workspace_root().join(FOLDER)
}

/// The languages with a file, as [`LANGUAGES`] lists them.
fn translated() -> impl Iterator<Item = &'static str> {
    LANGUAGES
        .iter()
        .filter(|language| **language != ENGLISH)
        .map(|language| language.code)
}

/// The `{names}` of a sentence, as often as each stands in it.
fn placeholders(text: &str) -> Vec<&str> {
    let mut found: Vec<&str> = text
        .split('{')
        .skip(1)
        .filter_map(|rest| rest.split_once('}').map(|(name, _)| name))
        .collect();
    found.sort_unstable();
    found.dedup();
    found
}

/// The marks that end a sentence, each with what other scripts end one with.
fn ending(text: &str) -> Option<char> {
    match text.chars().last()? {
        '.' | '\u{3002}' => Some('.'),
        ':' | '\u{ff1a}' => Some(':'),
        '?' | '\u{ff1f}' => Some('?'),
        _ => None,
    }
}

/// What is wrong with one translation, `None` for nothing.
fn wrong(english: &str, translated: &str) -> Option<String> {
    if translated.is_empty() {
        return Some(String::from("has no translation"));
    }
    if placeholders(english) != placeholders(translated) {
        return Some(format!(
            "has {:?} where English has {:?}",
            placeholders(translated),
            placeholders(english)
        ));
    }
    if ending(english) != ending(translated) {
        return Some(format!("does not end the way English does: {translated}"));
    }
    if translated.trim() != translated && english.trim() == english {
        return Some(format!("starts or ends with a space: {translated:?}"));
    }
    translated
        .chars()
        .find(|character| needs_escaping(*character, false) && !KEPT_SPACES.contains(character))
        .map(|character| format!("holds U+{:04X}, which nobody sees", u32::from(character)))
}

/// Everything wrong with the text of one language file.
fn problems(text: &str, modules: &[Module]) -> Vec<String> {
    let document: DocumentMut = match text.parse() {
        Ok(document) => document,
        Err(error) => return vec![format!("is not TOML: {error}")],
    };
    let mut found: Vec<String> = text
        .chars()
        .filter(|character| *character != '\n' && needs_escaping(*character, false))
        .map(|character| format!("has U+{:04X} written as itself", u32::from(character)))
        .collect();
    let mut known: BTreeSet<(String, &str)> = BTreeSet::new();
    for module in modules {
        let section = section_of(&module.path);
        let table = document.get(&section).and_then(Item::as_table);
        for english in &module.sentences {
            let translated = table
                .and_then(|table| table.get(english))
                .and_then(Item::as_str)
                .unwrap_or_default();
            if let Some(wrong) = wrong(english, translated) {
                found.push(format!("[{section}] {english:?} {wrong}"));
            }
            known.insert((section.clone(), english));
        }
    }
    for (section, table) in document.iter() {
        let Some(table) = table.as_table() else {
            found.push(format!("{section:?} stands outside every table"));
            continue;
        };
        for (english, _) in table {
            if !known.contains(&(section.to_owned(), english)) {
                found.push(format!(
                    "[{section}] {english:?} is no sentence of the program"
                ));
            }
        }
    }
    found
}

/// A text as a basic string of TOML.
fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for character in text.chars() {
        match character {
            '"' | '\\' => {
                out.push('\\');
                out.push(character);
            }
            '\n' => out.push_str("\\n"),
            other if needs_escaping(other, false) => {
                write!(out, "\\u{:04X}", u32::from(other)).expect("a text takes text");
            }
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// The file of a language in the order of the source: what `before` has, and an
/// empty text for what it does not.
fn rewritten(name: &str, before: &str, modules: &[Module]) -> String {
    let document: DocumentMut = before.parse().expect("a language file is TOML");
    let mut out = format!(
        "# The words of the windows and the browser extension in {name}.\n\
         #\n\
         # Left is the English sentence, exactly as the program has it, and right is its\n\
         # translation. What stands in {{braces}} is filled in by the program and keeps its\n\
         # English name. Names of keys, commands and files stay as they are.\n"
    );
    for module in modules {
        let section = section_of(&module.path);
        let table = document.get(&section).and_then(Item::as_table);
        write!(out, "\n[{section}]\n").expect("a text takes text");
        for english in &module.sentences {
            let translated = table
                .and_then(|table| table.get(english))
                .and_then(Item::as_str)
                .unwrap_or_default();
            writeln!(out, "{} = {}", quoted(english), quoted(translated))
                .expect("a text takes text");
        }
    }
    out
}

#[test]
fn every_language_says_everything_the_program_says_and_nothing_else() {
    let modules = modules();
    let sentences: usize = modules.iter().map(|module| module.sentences.len()).sum();
    assert!(
        sentences >= SENTENCES_AT_LEAST,
        "only {sentences} sentences were found in the source"
    );
    let write = std::env::var_os("NKB_WRITE_LANGUAGES").is_some_and(|value| value == "1");
    let mut found = Vec::new();
    for language in LANGUAGES.iter().filter(|language| **language != ENGLISH) {
        let path = folder().join(format!("{}.toml", language.code));
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text.replace("\r\n", "\n"),
            Err(_) if write => String::new(),
            Err(error) => panic!("{}: {error}", path.display()),
        };
        if write {
            let text = rewritten(language.own_name, &text, &modules);
            std::fs::write(&path, &text).expect("the language file is written");
            println!("wrote {}", path.display());
        }
        found.extend(
            problems(&text, &modules)
                .into_iter()
                .map(|problem| format!("{}: {problem}", language.code)),
        );
    }
    assert!(
        found.is_empty() || write,
        "{} problems, the first ones:\n{}",
        found.len(),
        found[..found.len().min(40)].join("\n")
    );
}

#[test]
fn the_list_of_languages_is_the_folder() {
    let mut files: Vec<String> = std::fs::read_dir(folder())
        .expect("the folder of the languages")
        .map(|entry| {
            let name = entry.expect("an entry").file_name();
            name.to_string_lossy().into_owned()
        })
        .collect();
    files.sort();
    let mut listed: Vec<String> = translated().map(|code| format!("{code}.toml")).collect();
    listed.sort();
    assert_eq!(files, listed);
}

#[test]
fn a_sentence_shown_to_a_person_stands_in_a_table() {
    let outside: BTreeSet<(String, String)> = modules()
        .into_iter()
        .flat_map(|module| {
            let section = section_of(&module.path);
            module
                .outside
                .into_iter()
                .map(move |text| (section.clone(), text))
        })
        .collect();
    let exempt: BTreeSet<(String, String)> = OUTSIDE
        .iter()
        .map(|(section, text)| ((*section).to_owned(), (*text).to_owned()))
        .collect();
    let new: Vec<_> = outside.difference(&exempt).collect();
    assert!(new.is_empty(), "outside every table: {new:#?}");
    let gone: Vec<_> = exempt.difference(&outside).collect();
    assert!(gone.is_empty(), "no longer in the source: {gone:#?}");
}

/// The canary: a fault of each kind is planted, and each has to be found.
#[test]
fn a_fault_in_a_translation_is_found() {
    let module = sentences::read(
        "i18n/palette.rs",
        concat!(
            "fn pattern_x(x: X) -> &'static str {\n",
            "    said!(match x {\n",
            "        X::A => \"Copy {name}.\",\n",
            "        // A comment with \"quotes\" (and a bracket.\n",
            "        X::B if cfg!(target_os = \"macos\") => \"Say \\\"no\\\"\",\n",
            "    })\n",
            "}\n",
            "const OTHER: &str = \"Two words\";\n",
            "#[cfg(test)]\nmod tests {\n    const T: &str = said!(\"In a test\");\n}\n",
        ),
    );
    assert_eq!(module.path, "nkb_adapters::i18n::palette");
    assert_eq!(module.sentences, ["Copy {name}.", "Say \"no\""]);
    assert_eq!(module.outside, ["Two words"]);

    let modules = [module];
    let file = |copy: &str, rest: &str| {
        format!("[palette]\n\"Copy {{name}}.\" = {copy}\n\"Say \\\"no\\\"\" = \"Nie\"\n{rest}")
    };
    assert_eq!(
        problems(&file("\"Kopiuj {name}.\"", ""), &modules),
        Vec::<String>::new()
    );
    for (copy, rest, says) in [
        ("\"\"", "", "has no translation"),
        ("\"Kopiuj.\"", "", "where English has"),
        ("\"Kopiuj {nazwa}.\"", "", "where English has"),
        ("\"Kopiuj {name}\"", "", "does not end"),
        ("\" Kopiuj {name}.\"", "", "starts or ends with a space"),
        ("\"Kopiuj\\u200B {name}.\"", "", "U+200B, which nobody sees"),
        ("\"Kopiuj\u{a0}{name}.\"", "", "U+00A0 written as itself"),
        (
            "\"Kopiuj {name}.\"",
            "\"Gone\" = \"Nie ma\"\n",
            "is no sentence",
        ),
        (
            "\"Kopiuj {name}.\"",
            "[packs]\n\"Say \\\"no\\\"\" = \"Nie\"\n",
            "is no sentence",
        ),
        ("5", "", "has no translation"),
        ("\"unfinished", "", "is not TOML"),
    ] {
        let found = problems(&file(copy, rest), &modules);
        assert!(
            found.len() == 1 && found[0].contains(says),
            "{copy} {rest}: {found:?}"
        );
    }

    // What the writer writes is what the check reads, and an old translation
    // stays when the file is put in order.
    let written = rewritten("Polski", &file("\"Kopiuj {name}.\"", ""), &modules);
    assert_eq!(problems(&written, &modules), Vec::<String>::new());
}
