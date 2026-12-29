//! What the palette says about its settings file (`ux-spec.md` 6 J): that it
//! cannot be used, that something in it was not, and that a change was not saved.

use std::path::Path;

use nkb_app::keep_settings::{ChangeSaved, SettingsMessage};
use nkb_app::ports::{SaveError, SettingsLoad, SettingsNote, SettingsUnusable, ShortcutUnreadable};
use nkb_core::hotkeys::{Bindings, ChordError, HotkeyAction, Refusal, Refused};

use super::foreign::{shown_path, shown_text};
use super::typing::{character_taken, command_modifiers, pattern_file_risk};
use super::{action_name, chord, chord_text, fill};
use crate::language::said;

/// How many unknown keys a sentence names before it counts the rest.
///
/// A file of garbage that happens to be valid TOML would otherwise put a line
/// per key into the message band and push the palette off the screen. Five
/// catches the typo a tester made, which is what the sentence is for.
const UNKNOWN_KEYS_NAMED: usize = 5;

/// How much of a wrongly written part of a shortcut a sentence repeats. Longer
/// than any modifier or key name, so a typo is always shown whole.
const PART_SHOWN: usize = 32;

/// What the palette says about its settings, or nothing when there is nothing
/// to say. `file` is where the settings live, for the tester to find, and
/// `bindings` the shortcuts in effect.
#[must_use]
pub fn settings_message(
    message: &SettingsMessage,
    file: &str,
    bindings: &Bindings,
) -> Option<String> {
    let said = |values: &[(&str, &str)]| {
        pattern_settings_message(message).map(|pattern| fill(pattern, values))
    };
    match message {
        SettingsMessage::Unusable(why) => Some(file_unusable(why, file)),
        SettingsMessage::Note(note) => Some(not_used(note, file)),
        SettingsMessage::NotSaved(error) => {
            pattern_save_error(error).map(|pattern| fill(pattern, &[("file", file)]))
        }
        SettingsMessage::Nowhere { missing } => said(&[("variable", missing)]),
        SettingsMessage::RememberedPackUnavailable { remembered, opened } => said(&[
            ("remembered", remembered),
            ("opened", opened),
            ("shortcut", &chord_text(bindings, HotkeyAction::OpenPacks)),
        ]),
        SettingsMessage::ShortcutNotUsed(refused) => {
            let Refusal::SameAs(other) = refused.why;
            said(&[
                ("file", file),
                ("action", action_name(refused.action)),
                ("wanted", &chord(refused.chord)),
                ("other", action_name(other)),
                ("shortcut", &chord_text(bindings, refused.action)),
            ])
        }
        SettingsMessage::ShortcutRisky(risky) => said(&[
            ("file", file),
            ("action", action_name(risky.action)),
            ("wanted", &chord(risky.chord)),
            ("character", &character_taken(risky.risk)),
            ("modifiers", command_modifiers()),
        ]),
        SettingsMessage::PositionOffScreen { at } => {
            said(&[("x", &at.x.to_string()), ("y", &at.y.to_string())])
        }
    }
}

/// The pattern for the settings messages that are a sentence of their own. The
/// others ask the function for what they carry.
///
/// 🔴 `RememberedPackUnavailable` names the shortcut of the main window, and it
/// could only start doing so once that window opened (K3.2c). Until then it sent
/// the tester to the command line, the one way to choose a pack - the same rule
/// that made `Taken` stop naming a settings screen that did not exist. A pack
/// chosen there is remembered (`D84`), so the sentence needs no second half.
fn pattern_settings_message(message: &SettingsMessage) -> Option<&'static str> {
    said!(match message {
        SettingsMessage::Nowhere { .. } => Some(
            "Settings cannot be kept because {variable} does not name a folder, so nothing will be remembered after the palette closes. Set {variable} to a full path and start the palette again.",
        ),
        SettingsMessage::RememberedPackUnavailable { .. } => Some(
            "The remembered pack \"{remembered}\" could not be opened, so the palette opened \"{opened}\" for now. Press {shortcut} to choose another.",
        ),
        SettingsMessage::ShortcutRisky(risky) => Some(pattern_file_risk(risky.risk)),
        SettingsMessage::ShortcutNotUsed(Refused {
            why: Refusal::SameAs(_),
            ..
        }) => Some(
            "The settings file {file} gives \"{action}\" the shortcut {wanted}, which is already the shortcut for \"{other}\", so the default {shortcut} is used. Choose another combination for one of them.",
        ),
        SettingsMessage::PositionOffScreen { .. } => Some(
            "The place remembered for the palette on these screens, {x} and {y}, is off all of them, so the palette opened in the top right corner. Move it where you want it - the place is remembered when the palette closes.",
        ),
        SettingsMessage::Unusable(_) | SettingsMessage::Note(_) | SettingsMessage::NotSaved(_) => {
            None
        }
    })
}

/// The pattern for a file that is there and cannot be used. `ux-spec.md` 6,
/// section J.
///
/// Every one of them says the same three things on purpose: the defaults are
/// used, changes are NOT saved, and the palette has to be started again after
/// the repair, because the file is read once. The tester needs to hear the
/// second one most: it is why a collapse or a pack chosen now will not be
/// remembered.
fn pattern_settings_unusable(why: &SettingsUnusable) -> &'static str {
    said!(match why {
        SettingsUnusable::Unreadable => {
            "The settings file {file} could not be read, so the default settings are used and changes are not saved. Check that the file can be opened, then start the palette again."
        }
        SettingsUnusable::NotUtf8 => {
            "The settings file {file} is not saved as UTF-8, so the default settings are used and changes are not saved. Save it as UTF-8, or delete the file to go back to the defaults, then start the palette again."
        }
        SettingsUnusable::TooLarge { .. } => {
            "The settings file {file} is larger than {limit} bytes, so it was not read, the default settings are used and changes are not saved. Make it smaller, or delete the file to go back to the defaults, then start the palette again."
        }
        SettingsUnusable::NotToml { .. } => {
            "The settings file {file} has a mistake in line {line} ({detail}), so the default settings are used and changes are not saved. Fix that line, or delete the file to go back to the defaults, then start the palette again."
        }
        SettingsUnusable::SchemaNotDeclared => {
            "The settings file {file} does not say which version of the format it uses, so the default settings are used and changes are not saved. Add the line schema = 1 at the top, or delete the file to go back to the defaults, then start the palette again."
        }
        SettingsUnusable::SchemaTooNew { .. } => {
            "The settings file {file} was written by a newer version of the program, so the default settings are used and changes are not saved. Use the newer version, or delete the file to go back to the defaults, then start the palette again."
        }
    })
}

/// The sentence for a file that is there and cannot be used.
fn file_unusable(why: &SettingsUnusable, file: &str) -> String {
    let pattern = pattern_settings_unusable(why);
    match why {
        SettingsUnusable::Unreadable
        | SettingsUnusable::NotUtf8
        | SettingsUnusable::SchemaNotDeclared
        | SettingsUnusable::SchemaTooNew { .. } => fill(pattern, &[("file", file)]),
        SettingsUnusable::TooLarge { limit_bytes } => fill(
            pattern,
            &[("file", file), ("limit", &limit_bytes.to_string())],
        ),
        SettingsUnusable::NotToml { line, detail } => fill(
            pattern,
            &[
                ("file", file),
                ("line", &line.to_string()),
                ("detail", detail),
            ],
        ),
    }
}

/// The pattern for something in a readable file that was not used.
///
/// Two patterns for `UnknownKeys`, like `ChooseError::Refused`: one names every
/// key, the other names the first few and counts the rest. The count is never
/// 1 - see `unknown_keys` - so "1 more keys" cannot be written.
fn pattern_settings_note(note: &SettingsNote) -> &'static str {
    said!(match note {
        SettingsNote::UnknownKeys { keys } if keys.len() <= UNKNOWN_KEYS_NAMED + 1 => {
            "The settings file {file} holds {keys}, which this version does not know - kept as written, with no effect. Check the spelling if you added them yourself."
        }
        SettingsNote::UnknownKeys { .. } => {
            "The settings file {file} holds {keys} and {more} more keys this version does not know - kept as written, with no effect. Check the spelling if you added them yourself."
        }
        SettingsNote::NotTrueOrFalse { .. } => {
            "In the settings file {file}, {key} should be true or false, so its default is used. Fix the value, or remove the line."
        }
        SettingsNote::NotAPackName { .. } => {
            "In the settings file {file}, {key} should name a pack such as whitespace, so the default pack is used. Fix the value, or remove the line."
        }
        SettingsNote::NotAClearing { .. } => {
            "In the settings file {file}, {key} should be \"line\" or \"none\", so the line is cleared before each value. Fix the value, or remove the line."
        }
        SettingsNote::NotATable { .. } => {
            "In the settings file {file}, {key} should be a table of settings, so every setting in it takes its default. Fix it, or remove the line."
        }
        SettingsNote::NotAShortcut { .. } => {
            "In the settings file {file}, {key} should be a shortcut such as Alt+Shift+N, but {reason}, so its default is used. Fix the value, or remove the line."
        }
        SettingsNote::NotAPosition { .. } => {
            "In the settings file {file}, {key} should name a layout of screens and give the palette's place on it as whole numbers x and y, so it is not used. Fix the line, or remove it."
        }
        SettingsNote::NotARecentList { .. } => {
            "In the settings file {file}, {key} should be a list of values written as pack/value, such as \"whitespace/trailing-space\", so the list of values used lately starts empty. The list is written anew when the palette closes."
        }
        SettingsNote::NotAFolderPath { .. } => {
            "In the settings file {file}, {key} should be the full path of a folder, so no team folder is read. Fix the value, or remove the line."
        }
        SettingsNote::NotALanguage { .. } => {
            "In the settings file {file}, {key} should be the code of a language the program has, such as \"en\", so the language of the system is used. Choose a language in the Settings window, or remove the line."
        }
        SettingsNote::NotATheme { .. } => {
            "In the settings file {file}, {key} should be the name of a theme the program has, such as \"light\", so the usual one is used. Choose a theme in the settings, or remove the line."
        }
        SettingsNote::NotASize { .. } => {
            "In the settings file {file}, {key} should be one of the sizes the settings offer, such as 115, so the usual size is used. Choose a size in the settings, or remove the line."
        }
    })
}

/// The sentence for something in a readable file that was not used.
fn not_used(note: &SettingsNote, file: &str) -> String {
    let pattern = pattern_settings_note(note);
    match note {
        SettingsNote::UnknownKeys { keys } => {
            let (named, more) = unknown_keys(keys);
            fill(
                pattern,
                &[
                    ("file", file),
                    ("keys", &named),
                    ("more", &more.to_string()),
                ],
            )
        }
        SettingsNote::NotAShortcut { key, why } => fill(
            pattern,
            &[
                ("file", file),
                ("key", key),
                ("reason", &shortcut_unreadable(why)),
            ],
        ),
        SettingsNote::NotTrueOrFalse { key }
        | SettingsNote::NotAPackName { key }
        | SettingsNote::NotAClearing { key }
        | SettingsNote::NotATable { key }
        | SettingsNote::NotAPosition { key }
        | SettingsNote::NotARecentList { key }
        | SettingsNote::NotAFolderPath { key }
        | SettingsNote::NotALanguage { key }
        | SettingsNote::NotATheme { key }
        | SettingsNote::NotASize { key } => fill(pattern, &[("file", file), ("key", key)]),
    }
}

/// The keys an `UnknownKeys` sentence names, and how many it only counts.
///
/// All of them up to one past the limit, because naming six costs less than
/// "and 1 more keys". Past that, the first five and the count of the rest,
/// which is then at least two.
fn unknown_keys(keys: &[String]) -> (String, usize) {
    if keys.len() <= UNKNOWN_KEYS_NAMED + 1 {
        (keys.join(", "), 0)
    } else {
        (
            keys[..UNKNOWN_KEYS_NAMED].join(", "),
            keys.len() - UNKNOWN_KEYS_NAMED,
        )
    }
}

/// Why a shortcut in the settings file did not read - the `{reason}` of
/// `SettingsNote::NotAShortcut`, one per way the core's grammar refuses a text.
fn pattern_shortcut_unreadable(why: &ShortcutUnreadable) -> &'static str {
    said!(match why {
        ShortcutUnreadable::NotText => "it is not text in quotes",
        ShortcutUnreadable::Grammar(error) => match error {
            ChordError::Empty => "it is empty",
            ChordError::EmptyPart => "a plus sign has nothing on one side of it",
            ChordError::Unknown(_) => "\"{part}\" is not the name of a key or a modifier",
            ChordError::NoKey => "it names no key after the modifiers",
            ChordError::TwoKeys(_) => "\"{part}\" is a second key",
            ChordError::KeyNotLast(_) => "\"{part}\" comes after the key",
            ChordError::RepeatedModifier(_) => "\"{part}\" repeats a modifier",
        },
    })
}

/// Why a shortcut in the settings file did not read, as part of a sentence.
///
/// Filled before the sentence it stands in: the tester's text goes into `{part}`
/// and never into the sentence's own pattern, so a brace in it stays a brace.
fn shortcut_unreadable(why: &ShortcutUnreadable) -> String {
    let part = match why {
        ShortcutUnreadable::Grammar(
            ChordError::Unknown(part)
            | ChordError::TwoKeys(part)
            | ChordError::KeyNotLast(part)
            | ChordError::RepeatedModifier(part),
        ) => shown_text(part, PART_SHOWN),
        ShortcutUnreadable::NotText
        | ShortcutUnreadable::Grammar(
            ChordError::Empty | ChordError::EmptyPart | ChordError::NoKey,
        ) => String::new(),
    };
    fill(pattern_shortcut_unreadable(why), &[("part", &part)])
}

/// The pattern for a change that was not saved, or nothing.
///
/// ⚠️ `Nowhere` has no sentence: the load already said there is no place, and
/// `KeptSettings` does not even attempt a save after that. A sentence here
/// would be a second telling of one fact.
fn pattern_save_error(error: &SaveError) -> Option<&'static str> {
    said!(match error {
        SaveError::Nowhere => None,
        SaveError::Unusable(_) => Some(
            "The settings file {file} can no longer be read, so it was not saved over and this change will be forgotten when the palette closes. Fix the file, then start the palette again.",
        ),
        SaveError::Unwritable => Some(
            "The settings could not be saved to {file}, so this change will be forgotten when the palette closes. Check that the folder can be written to and the file is not read-only.",
        ),
    })
}

/// Where the person finds out what is wrong with the settings file, when a
/// choice made in a window was not saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileFault<'a> {
    /// In the window, over the sentence: the file cannot be used, and the
    /// window says why (`settings_window.rs`, "One problem has one
    /// description").
    ShownAbove,
    /// In the sentence itself, which names the file.
    Said(Option<&'a Path>),
}

/// Why a choice made in a window was not saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NotSavedReason {
    AtStart,
    Unreadable,
    Unwritable,
    ShownAbove,
}

/// Why a choice made in a window was not saved, as the end of the window's own
/// sentence about it. `None` when it was saved.
///
/// Said each time, unlike [`settings_message`]: the person is looking at the
/// window and has just clicked.
pub(super) fn not_saved_because(saved: &ChangeSaved, fault: FileFault<'_>) -> Option<String> {
    let ChangeSaved::NotSaved(error) = saved else {
        return None;
    };
    let (reason, file) = match (fault, error) {
        (FileFault::ShownAbove, _) => (NotSavedReason::ShownAbove, None),
        (FileFault::Said(file), Some(SaveError::Unusable(_))) => (NotSavedReason::Unreadable, file),
        (FileFault::Said(file), Some(SaveError::Unwritable)) => (NotSavedReason::Unwritable, file),
        (FileFault::Said(_), Some(SaveError::Nowhere) | None) => (NotSavedReason::AtStart, None),
    };
    let file = file.map(shown_path).unwrap_or_default();
    Some(fill(pattern_not_saved(reason), &[("file", &file)]))
}

fn pattern_not_saved(reason: NotSavedReason) -> &'static str {
    said!(match reason {
        NotSavedReason::AtStart => {
            "the settings could not be used when the palette started. Once that is fixed, start the palette again."
        }
        NotSavedReason::Unreadable => "the settings file {file} can no longer be read.",
        NotSavedReason::Unwritable => "the settings file {file} could not be written to.",
        NotSavedReason::ShownAbove => "the settings file has the problem described above.",
    })
}

/// What is wrong with the settings file, for the Settings window, which shows
/// where it is. `None` when the file is read, or not there yet.
#[must_use]
pub fn settings_file_fault(found: &SettingsLoad, file: &str) -> Option<String> {
    match found {
        SettingsLoad::Unusable(why) => Some(file_unusable(why, file)),
        SettingsLoad::Nowhere { missing } => {
            let nowhere = SettingsMessage::Nowhere {
                missing: missing.clone(),
            };
            pattern_settings_message(&nowhere).map(|line| fill(line, &[("variable", missing)]))
        }
        SettingsLoad::Absent | SettingsLoad::Read { .. } => None,
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
pub(super) mod tests {
    use super::*;
    use crate::shortcuts::default_bindings as defaults;
    use nkb_core::hotkeys::HotkeyChord;

    /// The sentence of every settings message that has one, for the rules that
    /// hold for all sentences.
    pub(in crate::i18n) fn every_sentence() -> Vec<String> {
        every_settings_message()
            .iter()
            .filter_map(|message| settings_message(message, "the-settings-file", &defaults()))
            .collect()
    }

    /// One of every settings message that has a sentence.
    ///
    /// The file and the keys carry no full stop on purpose, for the reason the
    /// startup line above gives: the sentence count is about OUR sentence, and
    /// `settings.toml` would add a stop that is not ours.
    fn every_settings_message() -> Vec<SettingsMessage> {
        let mut all = vec![
            SettingsMessage::Nowhere {
                missing: String::from("APPDATA"),
            },
            SettingsMessage::RememberedPackUnavailable {
                remembered: String::from("team-pack"),
                opened: String::from("whitespace"),
            },
            SettingsMessage::NotSaved(SaveError::Unwritable),
            SettingsMessage::NotSaved(SaveError::Unusable(SettingsUnusable::NotUtf8)),
        ];
        for why in [
            SettingsUnusable::Unreadable,
            SettingsUnusable::NotUtf8,
            SettingsUnusable::TooLarge { limit_bytes: 65536 },
            SettingsUnusable::NotToml {
                line: 3,
                detail: String::from("unclosed table, expected `]`"),
            },
            SettingsUnusable::SchemaNotDeclared,
            SettingsUnusable::SchemaTooNew { found: 2 },
        ] {
            all.push(SettingsMessage::Unusable(why));
        }
        for note in [
            SettingsNote::UnknownKeys {
                keys: vec![String::from("compct")],
            },
            SettingsNote::UnknownKeys {
                keys: (1..=9).map(|n| format!("key{n}")).collect(),
            },
            SettingsNote::NotTrueOrFalse {
                key: String::from("compact"),
            },
            SettingsNote::NotAPackName {
                key: String::from("pack"),
            },
            SettingsNote::NotAClearing {
                key: String::from("clearing"),
            },
            SettingsNote::NotATable {
                key: String::from("palette"),
            },
        ] {
            all.push(SettingsMessage::Note(note));
        }
        all
    }

    #[test]
    fn a_settings_sentence_says_where_the_file_is_and_what_went_wrong_in_it() {
        assert_eq!(
            settings_message(
                &SettingsMessage::Unusable(SettingsUnusable::NotToml {
                    line: 3,
                    detail: String::from("unclosed table, expected `]`"),
                }),
                "C:\\Users\\t\\AppData\\Roaming\\Naughty Keyboard\\settings.toml",
                &defaults(),
            )
            .as_deref(),
            Some(
                "The settings file C:\\Users\\t\\AppData\\Roaming\\Naughty Keyboard\\settings.toml has a mistake in line 3 (unclosed table, expected `]`), so the default settings are used and changes are not saved. Fix that line, or delete the file to go back to the defaults, then start the palette again."
            )
        );
        assert_eq!(
            settings_message(
                &SettingsMessage::Unusable(SettingsUnusable::SchemaTooNew { found: 2 }),
                "f",
                &defaults(),
            )
            .as_deref(),
            Some(
                "The settings file f was written by a newer version of the program, so the default settings are used and changes are not saved. Use the newer version, or delete the file to go back to the defaults, then start the palette again."
            )
        );
    }

    #[test]
    fn unknown_keys_are_named_up_to_six_and_counted_past_that() {
        // Six are named rather than five and "1 more keys".
        let six: Vec<String> = (1..=6).map(|n| format!("k{n}")).collect();
        assert_eq!(
            settings_message(
                &SettingsMessage::Note(SettingsNote::UnknownKeys { keys: six }),
                "f",
                &defaults()
            )
            .as_deref(),
            Some(
                "The settings file f holds k1, k2, k3, k4, k5, k6, which this version does not know - kept as written, with no effect. Check the spelling if you added them yourself."
            )
        );
        let seven: Vec<String> = (1..=7).map(|n| format!("k{n}")).collect();
        assert_eq!(
            settings_message(
                &SettingsMessage::Note(SettingsNote::UnknownKeys { keys: seven }),
                "f",
                &defaults()
            )
            .as_deref(),
            Some(
                "The settings file f holds k1, k2, k3, k4, k5 and 2 more keys this version does not know - kept as written, with no effect. Check the spelling if you added them yourself."
            )
        );
    }

    #[test]
    fn no_place_for_settings_is_said_at_the_start_and_not_again_at_each_save() {
        assert!(
            settings_message(
                &SettingsMessage::NotSaved(SaveError::Nowhere),
                "f",
                &defaults()
            )
            .is_none(),
            "the load already said there is no place"
        );
        assert!(
            settings_message(
                &SettingsMessage::Nowhere {
                    missing: String::from("HOME")
                },
                "f",
                &defaults()
            )
            .is_some_and(|line| line.contains("HOME does not name a folder"))
        );
    }

    #[test]
    fn every_sentence_about_a_shortcut_in_the_settings_file_is_whole_and_names_it() {
        let bindings = defaults();
        let chord = |text: &str| HotkeyChord::parse(text).expect("reads");
        let part = String::from;
        let reasons = [
            ShortcutUnreadable::NotText,
            ShortcutUnreadable::Grammar(ChordError::Empty),
            ShortcutUnreadable::Grammar(ChordError::EmptyPart),
            ShortcutUnreadable::Grammar(ChordError::Unknown(part("Shfit"))),
            ShortcutUnreadable::Grammar(ChordError::NoKey),
            ShortcutUnreadable::Grammar(ChordError::TwoKeys(part("P"))),
            ShortcutUnreadable::Grammar(ChordError::KeyNotLast(part("Alt"))),
            ShortcutUnreadable::Grammar(ChordError::RepeatedModifier(part("Option"))),
        ];
        for why in reasons {
            let out = settings_message(
                &SettingsMessage::Note(SettingsNote::NotAShortcut {
                    key: String::from("shortcuts.next-value"),
                    why: why.clone(),
                }),
                "f",
                &bindings,
            )
            .expect("a note is always said");
            assert!(!out.contains('{'), "{why:?} left a placeholder: {out}");
            assert!(
                out.contains("shortcuts.next-value") && out.contains(" f"),
                "{out}"
            );
        }
        let unknown = settings_message(
            &SettingsMessage::Note(SettingsNote::NotAShortcut {
                key: String::from("shortcuts.next-value"),
                why: ShortcutUnreadable::Grammar(ChordError::Unknown(part("Shfit"))),
            }),
            "f",
            &bindings,
        )
        .expect("said");
        assert!(
            unknown.contains("but \"Shfit\" is not the name"),
            "{unknown}"
        );

        // The tester's text is escaped and cut short: no second line, no
        // placeholder filled from inside it, no screen of text.
        let hostile = format!("a\nb\"{{key}}{}", "x".repeat(100));
        let out = settings_message(
            &SettingsMessage::Note(SettingsNote::NotAShortcut {
                key: String::from("shortcuts.next-value"),
                why: ShortcutUnreadable::Grammar(ChordError::Unknown(hostile)),
            }),
            "f",
            &bindings,
        )
        .expect("said");
        assert!(!out.contains('\n'), "{out}");
        assert!(out.contains("a\\nb\\\"{key}"), "{out}");
        assert!(out.contains("...\" is not"), "{out}");
        assert!(out.len() < 300, "{out}");

        let held = settings_message(
            &SettingsMessage::ShortcutNotUsed(Refused {
                action: HotkeyAction::NextValue,
                chord: chord("Shift+M"),
                why: Refusal::SameAs(HotkeyAction::PreviousValue),
            }),
            "f",
            &bindings,
        )
        .expect("said");
        assert!(
            held.contains("\"Type the value shown\" the shortcut Shift+M"),
            "{held}"
        );
        assert!(held.contains("\"Go back one value and type it\""), "{held}");
        assert!(
            held.contains(&chord_text(&bindings, HotkeyAction::NextValue)),
            "the default in use is named: {held}"
        );
    }
}
