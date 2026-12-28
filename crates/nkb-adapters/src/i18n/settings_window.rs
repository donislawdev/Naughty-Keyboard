//! The words of the Settings window (`ux-spec.md` 6 U, `D225`): the language of
//! the windows, the consent for AI assistants, and where the rest is set.
//!
//! What the palette says about the settings FILE - that it cannot be used, that
//! a line in it was not - is in `settings.rs` beside this one.
//!
//! # A click that worked says nothing
//!
//! The pill moves to the language chosen and the switch to the side chosen, and
//! the whole window speaks the new language. A sentence that says so again would
//! be read for nothing. A click that did not do all it promised always has one
//! (untouchable rule 1).
//!
//! # One problem has one description
//!
//! Where the settings file cannot be used, the window says under "Settings
//! file" what is wrong and how to repair it. A choice that was not saved because
//! of it points there. A second description in other words reads as a second
//! problem, which a person who saw the window for the first time took it for.

use nkb_app::ChangeSaved;

use super::fill::fill;
use super::settings::{FileFault, not_saved_because};
use crate::language::said;

/// The command that shows how to connect an app. A name, so it stands outside
/// the sentences and is the same in every language.
const CONNECT_COMMAND: &str = "nkb mcp config";

/// The words of the window that carry nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsLabel {
    /// The window's title, which the system shows in the task switcher.
    Title,
    /// The heading in the window's header, and the tip of the gear that opens it.
    Heading,
    Language,
    /// The first row of the languages: no choice of one's own.
    SystemLanguage,
    /// What the languages change, and what stays English in all of them.
    LanguageScope,
    Assistants,
    Off,
    On,
    /// What an assistant gets once it is allowed, and what it does not.
    AssistantsScope,
    /// Beside the command that shows how to connect an app.
    Connect,
    /// The heading over the two buttons.
    Elsewhere,
    Shortcuts,
    ShortcutsAction,
    Folders,
    FoldersAction,
    File,
    /// What is in the file, where nothing is wrong with it.
    FileHolds,
    /// The button that shows the file in the file manager.
    OpenFile,
    OpenFileAction,
    Close,
    CloseAction,
}

fn pattern_settings_label(label: SettingsLabel) -> &'static str {
    said!(match label {
        SettingsLabel::Title => "Naughty Keyboard - settings",
        SettingsLabel::Heading => "Settings",
        SettingsLabel::Language => "Language",
        SettingsLabel::SystemLanguage => "Same as the system",
        SettingsLabel::LanguageScope => {
            "The bug report text you copy from the palette is always in English."
        }
        SettingsLabel::Assistants => "AI assistants",
        SettingsLabel::Off => "Off",
        SettingsLabel::On => "On",
        SettingsLabel::AssistantsScope => {
            "When this is on, an AI app you connect can read the built-in packs and make test values from them. It cannot type into other programs, change your files or see packs from your folders. Most AI apps send what they read to the company that makes them."
        }
        SettingsLabel::Connect =>
            "To connect an app, run this in a terminal and follow what it prints:",
        SettingsLabel::Elsewhere => "More settings",
        SettingsLabel::Shortcuts => "Shortcuts",
        SettingsLabel::ShortcutsAction => "Open the shortcuts window",
        SettingsLabel::Folders => "Pack folders",
        SettingsLabel::FoldersAction => "Open the pack folders window",
        SettingsLabel::File => "Settings file",
        SettingsLabel::FileHolds => "Your choices are kept here.",
        SettingsLabel::OpenFile => "Open folder",
        SettingsLabel::OpenFileAction => "Open the folder of the settings file",
        SettingsLabel::Close => "Close",
        SettingsLabel::CloseAction => "Close the Settings window",
    })
}

/// A label of the window, ready to show.
#[must_use]
pub fn settings_label(label: SettingsLabel) -> &'static str {
    pattern_settings_label(label)
}

/// The command that shows how to connect an app, as a person types it.
#[must_use]
pub const fn connect_command() -> &'static str {
    CONNECT_COMMAND
}

/// What the window says of a choice that was not saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsNews {
    LanguageNotSaved,
    AssistantsStillOff,
    AssistantsStillOn,
}

fn pattern_settings_news(news: SettingsNews) -> &'static str {
    said!(match news {
        SettingsNews::LanguageNotSaved => {
            "This language is used until the palette closes, and it was not saved: {reason}"
        }
        SettingsNews::AssistantsStillOff => {
            "AI assistants are still off, because the change was not saved: {reason}"
        }
        SettingsNews::AssistantsStillOn => {
            "AI assistants are still on, because the change was not saved: {reason}"
        }
    })
}

/// What came of choosing a language, when it was not saved.
#[must_use]
pub fn language_not_saved(saved: &ChangeSaved, fault: FileFault<'_>) -> Option<String> {
    not_saved(SettingsNews::LanguageNotSaved, saved, fault)
}

/// What came of turning the assistants on or off, when it was not saved: they
/// are as they were, `still_on` or off, because `nkb` reads the file.
#[must_use]
pub fn assistants_not_saved(
    still_on: bool,
    saved: &ChangeSaved,
    fault: FileFault<'_>,
) -> Option<String> {
    let news = if still_on {
        SettingsNews::AssistantsStillOn
    } else {
        SettingsNews::AssistantsStillOff
    };
    not_saved(news, saved, fault)
}

fn not_saved(news: SettingsNews, saved: &ChangeSaved, fault: FileFault<'_>) -> Option<String> {
    let reason = not_saved_because(saved, fault)?;
    Some(fill(pattern_settings_news(news), &[("reason", &reason)]))
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use std::path::Path;

    use nkb_app::ports::{SaveError, SettingsUnusable};

    use super::*;

    #[test]
    fn a_choice_that_was_saved_has_no_sentence_and_one_that_was_not_says_why() {
        let file = Path::new("/home/t/settings.toml");
        let said = FileFault::Said(Some(file));
        for fault in [said, FileFault::ShownAbove] {
            assert_eq!(language_not_saved(&ChangeSaved::Saved, fault), None);
            assert_eq!(assistants_not_saved(true, &ChangeSaved::Saved, fault), None);
        }
        assert_eq!(
            assistants_not_saved(false, &ChangeSaved::NotSaved(None), FileFault::ShownAbove)
                .as_deref(),
            Some(
                "AI assistants are still off, because the change was not saved: the settings file has the problem described above."
            )
        );
        assert_eq!(
            language_not_saved(&ChangeSaved::NotSaved(Some(SaveError::Unwritable)), said)
                .as_deref(),
            Some(
                "This language is used until the palette closes, and it was not saved: the settings file /home/t/settings.toml could not be written to."
            )
        );
        for (still_on, word) in [(true, "still on"), (false, "still off")] {
            for why in [
                None,
                Some(SaveError::Nowhere),
                Some(SaveError::Unwritable),
                Some(SaveError::Unusable(SettingsUnusable::NotUtf8)),
            ] {
                let line = assistants_not_saved(still_on, &ChangeSaved::NotSaved(why), said)
                    .expect("a change that was not saved is said");
                assert!(line.contains(word), "{line}");
                assert!(!line.contains(['{', '}']), "{line}");
            }
        }
    }

    /// The command is a name: a translator never sees it, so it can never be
    /// translated into one that does not run.
    #[test]
    fn the_command_stands_outside_the_sentences() {
        use SettingsLabel as S;
        for label in [S::Connect, S::AssistantsScope] {
            assert!(!settings_label(label).contains("nkb"), "{label:?}");
        }
        assert_eq!(connect_command(), "nkb mcp config");
    }
}
