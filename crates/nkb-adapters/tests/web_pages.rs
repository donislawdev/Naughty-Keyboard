//! Every page of the website the program leads to is there, in every language of
//! the windows. A link that leads nowhere is found by a person, after a release.

// A failed expectation in a test is a failed test.
#![allow(clippy::panic, clippy::expect_used)]

use std::path::{Path, PathBuf};

use nkb_adapters::language::{LANGUAGES, section_of};
use nkb_adapters::web_page::{WebPage, path_of};
use toml_edit::DocumentMut;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the workspace")
}

/// What the front matter of a page of the site says of `key`.
fn said_of(page: &Path, key: &str) -> Option<String> {
    let text = std::fs::read_to_string(page).ok()?;
    let mut parts = text.split("---");
    let front = parts.nth(1)?;
    front.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        (name.trim() == key).then(|| value.trim().trim_matches('"').to_owned())
    })
}

/// The last part of the address of a page: what it is called there, or the name
/// of its file.
fn called(page: &Path) -> String {
    let named = page.file_stem().expect("a file").to_string_lossy();
    said_of(page, "slug").unwrap_or_else(|| named.into_owned())
}

/// Where the site puts the page kept in the file `file` for a language, or `None`
/// where it has no such page in it.
fn address(language: &str, file: &str) -> Option<String> {
    let content = root().join("web/content").join(language);
    let page = content.join(format!("{file}.md"));
    if !page.is_file() || said_of(&page, "url").is_some() {
        return None;
    }
    let mut parts = Vec::new();
    if language != "en" {
        parts.push(language.to_owned());
    }
    if let Some((section, _)) = file.split_once('/') {
        let index = content.join(section).join("_index.md");
        parts.push(said_of(&index, "slug").unwrap_or_else(|| section.to_owned()));
    }
    parts.push(called(&page));
    Some(format!("{}/", parts.join("/")))
}

#[test]
fn every_page_the_program_leads_to_is_on_the_site() {
    for page in WebPage::ALL {
        let english = path_of(page);
        let file = english.trim_end_matches('/');
        assert_eq!(
            address("en", file).as_deref(),
            Some(english),
            "{page:?} in English"
        );
        for language in LANGUAGES.iter().filter(|language| language.code != "en") {
            let words = root()
                .join("languages")
                .join(format!("{}.toml", language.code));
            let text = std::fs::read_to_string(&words).expect("the words of a language");
            let words: DocumentMut = text.parse().expect("TOML");
            let said = words
                .get(&section_of("nkb_adapters::web_page"))
                .and_then(|section| section.get(english))
                .and_then(|path| path.as_str())
                .unwrap_or_default();
            // The language has the page, or it leads to the English one.
            let there = address(language.code, file).unwrap_or_else(|| english.to_owned());
            assert_eq!(said, there, "{page:?} in {}", language.own_name);
        }
    }
}

/// The canary: the check knows a page that is not there, and the name a page has
/// in another language.
#[test]
fn a_page_that_is_not_there_is_seen() {
    assert_eq!(address("en", "docs/no-such-page"), None);
    assert_eq!(
        address("en", "docs/shortcuts").as_deref(),
        Some("docs/shortcuts/")
    );
    assert_ne!(
        address("pl", "docs/shortcuts"),
        address("en", "docs/shortcuts")
    );
}
