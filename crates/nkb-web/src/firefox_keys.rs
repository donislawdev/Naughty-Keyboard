//! The shortcuts Firefox is asked for on Windows and Linux, which of them a
//! menu of the browser takes first, and what stands in for one that is taken
//! (`D209`).
//!
//! # Why the browser's language decides
//!
//! `Alt+Shift` and the letter of a menu opens the menu, and the extension's
//! shortcut on the same keys never fires - while Firefox lists it as set. The
//! letters are the language's: `N` types a value in English and opens the
//! Tools menu in Polish. A manifest gives every language the same shortcuts,
//! so when the extension is installed or updated its background asks
//! `moves` which of them a menu takes, and gives each of those actions its
//! key from [`instead`]. Firefox lets an extension set its own shortcuts, and
//! Chrome does not.
//!
//! The keys in place of letters are digits, the comma and the period, which
//! open no menu in any language, and `J` on Windows. They are the same in every
//! language, so a shortcut is either the program's letter or one other key.
//! Each was pressed in Firefox 162 in English and in Polish, on Windows Server
//! 2025 and on Linux, on 2026-12-21.
//!
//! # What is left
//!
//! A shortcut the tester chose is never moved, and a browser that changed its
//! language since has the old ones. For those the panel says which shortcuts
//! open a menu (`Shortcuts::on` in `view.rs`). A menu whose letter is not Latin
//! is not in the table. Whether it takes a press would depend on the keyboard
//! layout in use, which no script can see, and that was not measured.

use nkb_core::hotkeys::{Convention, HotkeyAction, default_bindings};

use crate::json::{self, Object};

mod menus;

/// The modifiers of the extension's shortcuts on Windows and Linux.
const FAMILY: &str = "Alt+Shift+";

/// The key the program's table for Windows gives `action`.
fn program_key(action: HotkeyAction) -> Option<&'static str> {
    default_bindings(Convention::Windows)
        .iter()
        .find(|(bound, _)| *bound == action)
        .map(|(_, chord)| chord.key.name())
}

/// The key Firefox is asked to give `action`, beside `Alt+Shift`, or none
/// for one left to the tester: the program's own, where no menu of the English
/// browser has it.
///
/// `B`, `H`, `P` and `S` open Bookmarks, Help, Profiles and History there.
/// `Alt+Shift+Space` opens the window's own menu on Windows and never reaches
/// the browser, so "Find a value" has a letter there.
#[must_use]
pub fn suggested(action: HotkeyAction, windows: bool) -> Option<&'static str> {
    match action {
        HotkeyAction::PreviousValue => Some("Comma"),
        HotkeyAction::SkipValue => Some("7"),
        HotkeyAction::CopyReport => Some("9"),
        HotkeyAction::ToggleVisibility => None,
        HotkeyAction::OpenPacks if windows => Some("L"),
        _ => program_key(action),
    }
}

/// The key that stands in for the suggested one where a menu of the
/// browser's language takes it. None for an action whose key is no letter, and
/// so is never taken.
#[must_use]
pub fn instead(action: HotkeyAction) -> Option<&'static str> {
    match action {
        HotkeyAction::NextValue => Some("Period"),
        HotkeyAction::PreviousPack => Some("4"),
        HotkeyAction::NextPack => Some("5"),
        HotkeyAction::BackOneValue => Some("6"),
        HotkeyAction::RepeatLast => Some("8"),
        HotkeyAction::OpenPacks => Some("J"),
        _ => None,
    }
}

/// The shortcut the browser writes for `key`.
#[must_use]
pub fn chord(key: &str) -> String {
    format!("{FAMILY}{key}")
}

/// The letters that open a menu of Firefox in `language`, a tag such as
/// `pl` or `pt-BR`: its own, or those of the language it is a kind of, or the
/// English ones, which is what Firefox shows for a language it has no text in.
fn letters_in(language: &str) -> &'static str {
    let of = |tag: &str| {
        menus::MENUS
            .iter()
            .find(|(known, _)| known.eq_ignore_ascii_case(tag))
            .map(|(_, letters)| *letters)
    };
    let mut tag = language;
    loop {
        if let Some(letters) = of(tag) {
            return letters;
        }
        match tag.rsplit_once('-') {
            Some((kind, _)) => tag = kind,
            None => return of("en-US").unwrap_or_default(),
        }
    }
}

/// The browser the extension runs in, as its scripts say it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Browser {
    /// The letters that open a menu, empty where none does.
    menus: &'static str,
    windows: bool,
    /// Chrome or a browser built on it, on Windows or Linux, where it may
    /// keep the program's letters for shortcuts of its own.
    keeps_letters: bool,
}

impl Browser {
    /// From the browser's kind - `firefox` or another word - its system as
    /// `runtime.getPlatformInfo` names it, and the language of its own texts.
    /// On a Mac no menu opens on a letter.
    pub fn read(words: &[String]) -> Self {
        let word = |at: usize| words.get(at).map_or("", String::as_str);
        let (firefox, system) = (word(0) == "firefox", word(1));
        let desktop = matches!(system, "win" | "linux" | "openbsd");
        Self {
            menus: if firefox && desktop {
                letters_in(word(2))
            } else {
                ""
            },
            windows: system == "win",
            keeps_letters: !firefox && matches!(system, "win" | "linux"),
        }
    }

    /// Whether `shortcut`, as the browser writes it, opens a menu instead of
    /// reaching the extension: `Alt` and the letter of a menu, with `Shift` or
    /// without.
    pub fn opens_menu(&self, shortcut: &str) -> bool {
        let Some((held, key)) = shortcut.rsplit_once('+') else {
            return false;
        };
        key.len() == 1
            && self.menus.contains(key)
            && held.split('+').any(|modifier| modifier == "Alt")
            && held
                .split('+')
                .all(|modifier| matches!(modifier, "Alt" | "Shift"))
    }

    /// The shortcut of the program for `action` where this browser may have
    /// one of its own on the same keys: it is the browser's until the tester
    /// gives it to the extension.
    pub fn browsers_own(&self, action: HotkeyAction) -> Option<String> {
        self.keeps_letters
            .then(|| program_key(action).map(chord))
            .flatten()
    }
}

/// The shortcuts to change right after the extension was installed or
/// updated, as JSON: a list of `name` and `shortcut`, as `commands.update`
/// takes them. Only one that is still what the manifest asked for and that a
/// menu takes - never one the tester chose - and never onto keys another
/// action already has.
pub(crate) fn moves(names: &[String], shortcuts: &[String], browser: &Browser) -> String {
    json::array(
        names
            .iter()
            .zip(shortcuts)
            .filter(|(_, shortcut)| browser.opens_menu(shortcut))
            .filter_map(|(name, shortcut)| {
                let action = HotkeyAction::from_id(name)?;
                let asked = chord(suggested(action, browser.windows)?);
                let other = chord(instead(action)?);
                (*shortcut == asked && !shortcuts.contains(&other)).then(|| {
                    Object::new()
                        .text("name", name)
                        .text("shortcut", &other)
                        .close()
                })
            }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(browser: &str, system: &str, language: &str) -> Browser {
        Browser::read(&[browser, system, language].map(str::to_owned))
    }

    /// The browser's list right after the install: what the manifest asks for.
    fn installed(windows: bool) -> (Vec<String>, Vec<String>) {
        HotkeyAction::ALL
            .iter()
            .map(|&action| {
                let given = suggested(action, windows).map(chord).unwrap_or_default();
                (action.id().to_owned(), given)
            })
            .unzip()
    }

    #[test]
    fn a_polish_firefox_gets_other_keys_for_what_its_menus_take() {
        let (names, shortcuts) = installed(true);
        assert_eq!(
            moves(&names, &shortcuts, &place("firefox", "win", "pl")),
            r#"[{"name":"next-value","shortcut":"Alt+Shift+Period"},{"name":"previous-pack","shortcut":"Alt+Shift+4"}]"#
        );
        for nothing in [
            place("firefox", "win", "en-US"),
            place("firefox", "mac", "pl"),
            place("chromium", "win", "pl"),
        ] {
            assert_eq!(moves(&names, &shortcuts, &nothing), "[]", "{nothing:?}");
        }
    }

    #[test]
    fn a_shortcut_the_tester_chose_stays_and_no_two_actions_share_one() {
        let names = ["next-value", "skip-value"].map(str::to_owned);
        let polish = place("firefox", "linux", "pl");
        let moved = |given: [&str; 2]| moves(&names, &given.map(str::to_owned), &polish);
        assert_eq!(moved(["Alt+Shift+Z", "Alt+Shift+7"]), "[]");
        assert_eq!(moved(["Alt+Shift+N", "Alt+Shift+Period"]), "[]");
        assert_ne!(moved(["Alt+Shift+N", "Alt+Shift+7"]), "[]");
    }

    /// In every language of the table, on both systems, each action the
    /// manifest gives a key ends on one no menu takes, and on its own.
    #[test]
    fn no_language_is_left_with_a_shortcut_that_opens_a_menu() {
        for (language, _) in menus::MENUS {
            for system in ["win", "linux"] {
                let place = place("firefox", system, language);
                let mut taken = Vec::new();
                for action in HotkeyAction::ALL {
                    let Some(asked) = suggested(action, place.windows).map(chord) else {
                        continue;
                    };
                    let given = if place.opens_menu(&asked) {
                        instead(action).map(chord).unwrap_or(asked)
                    } else {
                        asked
                    };
                    assert!(!place.opens_menu(&given), "{language} {system} {given}");
                    assert!(!taken.contains(&given), "{language} {system} {given}");
                    taken.push(given);
                }
            }
        }
    }

    #[test]
    fn the_table_is_one_row_a_language_of_letters_alone() {
        assert!(menus::MENUS.is_sorted_by(|a, b| a.0 < b.0));
        for (language, letters) in menus::MENUS {
            assert!(
                letters.chars().all(|letter| letter.is_ascii_uppercase()),
                "{language} {letters}"
            );
        }
        assert_eq!(letters_in("en-US"), "BEFHPSTV");
        assert_eq!(letters_in("PL"), letters_in("pl"));
        assert_eq!(letters_in("de-AT"), letters_in("de"));
        assert_eq!(letters_in("tlh"), letters_in("en-US"));
        // A language whose menus have no Latin letter is not taken for English.
        assert_eq!(letters_in("uk"), "");
    }

    #[test]
    fn only_alt_and_the_letter_of_a_menu_open_one() {
        let english = place("firefox", "win", "en-US");
        for menu in ["Alt+Shift+F", "Alt+F"] {
            assert!(english.opens_menu(menu), "{menu}");
        }
        for other in [
            "Alt+Shift+N",
            "Ctrl+Shift+F",
            "Ctrl+Alt+F",
            "Alt+Shift+F5",
            "F5",
            "",
        ] {
            assert!(!english.opens_menu(other), "{other}");
        }
    }

    #[test]
    fn only_a_browser_built_on_chrome_has_the_letters_for_itself() {
        let own =
            |browser, system| place(browser, system, "en-US").browsers_own(HotkeyAction::NextValue);
        assert_eq!(own("chromium", "win").as_deref(), Some("Alt+Shift+N"));
        assert_eq!(own("chromium", "linux").as_deref(), Some("Alt+Shift+N"));
        assert_eq!(own("chromium", "mac"), None);
        assert_eq!(own("firefox", "win"), None);
    }
}
