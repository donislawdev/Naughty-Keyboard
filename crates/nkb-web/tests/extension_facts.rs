//! The browser extension's shortcuts are the program's, because it reads them
//! from here.
//!
//! # What this writes, and why it is a test
//!
//! The extension answers to the letters of the program's shortcut table
//! (`D209` point 7): the same key for the same action, in a family of modifiers
//! the browsers accept, which `extension/build.py` chooses for each browser and
//! system beside the measurements behind it. None of the keys is typed into the
//! extension. This test asks the program for every action, its name and its
//! keys, and keeps the answer in `extension/facts/shortcuts.json`, where
//! `extension/build.py` reads it to write the two manifests.
//!
//! - `key` is the key of the action in the program's table for Windows, the
//!   one whose family the extension uses on Windows and Linux.
//! - `mac_key` is the key in the program's table for macOS, which differs where
//!   a chord is the system's own there (`Space` is `F`).
//! - `firefox` is the key Firefox is asked for on Linux, `firefox_windows` the
//!   one on Windows, both beside `Alt+Shift`, and `firefox_instead` the one the
//!   extension takes in its place where a menu of the browser's language has
//!   that letter (`crates/nkb-web/src/firefox_keys.rs`). `null` is none.
//! - `name` is what the program's shortcuts window calls the action, and the
//!   extension shows the same words beside the shortcut.
//!
//! With `NKB_WRITE_EXTENSION=1` it writes the file. Without it, it compares the
//! file with what the program says now and fails on any difference, so a new
//! action, a changed key or a renamed action cannot reach `main` while the
//! extension still answers to the old one.
//!
//! # What it cannot see
//!
//! Which of the program's keys Chrome, and Firefox on a Mac, let the extension
//! suggest. That was measured, and the rules it gave live in
//! `extension/build.py`, beside the reason for each.

#![allow(clippy::panic, clippy::expect_used)]

use std::path::{Path, PathBuf};

use nkb_adapters::i18n::action_name;
use nkb_core::hotkeys::{Convention, HotkeyAction, default_bindings};
use nkb_web::firefox_keys::{instead, suggested};

const FILE: &str = "shortcuts.json";

/// The kept facts, and the command that writes them again.
const WRITE: &str = "NKB_WRITE_EXTENSION=1 cargo test -p nkb-web --test extension_facts";

fn facts_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../extension/facts")
}

/// The key a convention's default table binds to `action`.
fn key_in(convention: Convention, action: HotkeyAction) -> &'static str {
    default_bindings(convention)
        .iter()
        .find(|(bound, _)| *bound == action)
        .map(|(_, chord)| chord.key.name())
        .expect("every action is in every default table")
}

/// A JSON string. The names and keys are plain ASCII, and anything else is a
/// finding: a manifest of a browser extension is no place to find out how a
/// browser reads an escape.
fn quoted(text: &str) -> String {
    assert!(
        text.chars()
            .all(|c| (' '..='~').contains(&c) && c != '"' && c != '\\'),
        "{text:?} is not plain ASCII without quotes"
    );
    format!("\"{text}\"")
}

/// The key as JSON, `null` for none.
fn key_or_null(key: Option<&str>) -> String {
    key.map_or_else(|| "null".to_owned(), quoted)
}

/// The file as the program says it should be now.
fn facts() -> String {
    let mut out = String::from("{\n  \"schema\": 1,\n  \"actions\": [\n");
    let lines: Vec<String> = HotkeyAction::ALL
        .iter()
        .map(|&action| {
            format!(
                "    {{\"id\": {}, \"name\": {}, \"key\": {}, \"mac_key\": {}, \
                 \"firefox\": {}, \"firefox_windows\": {}, \"firefox_instead\": {}}}",
                quoted(action.id()),
                quoted(action_name(action)),
                quoted(key_in(Convention::Windows, action)),
                quoted(key_in(Convention::MacOs, action)),
                key_or_null(suggested(action, false)),
                key_or_null(suggested(action, true)),
                key_or_null(instead(action)),
            )
        })
        .collect();
    out.push_str(&lines.join(",\n"));
    out.push_str("\n  ]\n}\n");
    out
}

#[test]
fn the_extension_answers_to_the_programs_shortcuts() {
    let path = facts_dir().join(FILE);
    let now = facts();
    if std::env::var_os("NKB_WRITE_EXTENSION").is_some_and(|v| v == "1") {
        std::fs::create_dir_all(facts_dir()).expect("extension/facts can be made");
        std::fs::write(&path, &now)
            .unwrap_or_else(|e| panic!("{} could not be written: {e}", path.display()));
        return;
    }
    let kept = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "{} could not be read ({e}). Write it: {WRITE}",
            path.display()
        )
    });
    // Compared line by line, so a checkout that turned the line ends into CRLF
    // is not a difference.
    let kept: Vec<&str> = kept.lines().collect();
    let now_lines: Vec<&str> = now.lines().collect();
    if let Some(at) =
        (0..kept.len().max(now_lines.len())).find(|&i| kept.get(i) != now_lines.get(i))
    {
        panic!(
            "\nextension/facts/{FILE} says something other than the program says now, \
             first at line {}.\n  kept: {:?}\n  now:  {:?}\n\n\
             If the program is right, write the facts again and look at the diff:\n  {WRITE}\n",
            at + 1,
            kept.get(at).copied().unwrap_or(""),
            now_lines.get(at).copied().unwrap_or("")
        );
    }
}

/// The canary: a file that says one key differently is a difference.
#[test]
fn a_changed_key_is_seen() {
    let now = facts();
    let changed = now.replacen("\"key\": \"N\"", "\"key\": \"M\"", 1);
    assert_ne!(now, changed, "the facts no longer hold the key N");
    assert!(now.lines().zip(changed.lines()).any(|(a, b)| a != b));
}

#[test]
fn every_action_is_written_once() {
    let now = facts();
    for action in HotkeyAction::ALL {
        let id = format!("\"id\": \"{}\"", action.id());
        assert_eq!(now.matches(&id).count(), 1, "{id}");
    }
}
