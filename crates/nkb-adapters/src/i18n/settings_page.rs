//! The words of the page of the settings (`ux-spec.md` 6 U, `D225`, `D228`): the
//! topics, how the windows look, the consent for AI assistants, and where the
//! settings are kept.
//!
//! What the small window says about the settings FILE - that it cannot be used,
//! that a line in it was not - is in `settings.rs` beside this one.
//!
//! # A click that worked says nothing
//!
//! The mark moves to what was chosen, and the whole window looks or speaks that
//! way. A sentence that says so again would be read for nothing. A click that did
//! not do all it promised always has one (untouchable rule 1).

use std::path::Path;

use nkb_app::ChangeSaved;

use super::fill::fill;
use super::settings::not_saved_because;
use crate::language::said;
use crate::settings_page::Topic;

/// The command that shows how to connect an app. A name, so it stands outside
/// the sentences and is the same in every language.
const CONNECT_COMMAND: &str = "nkb mcp config";

/// The words of the page that carry nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsLabel {
    Search,
    /// The way back to the list, where the list and the page take turns.
    AllSettings,
    Theme,
    /// Said of the themes where the system can turn high contrast on.
    ThemeAbout,
    /// Said there while it has.
    ThemeOfTheSystem,
    TextSize,
    TextSizeAbout,
    WindowSize,
    WindowSizeAbout,
    /// The first row of the languages: no choice of one's own.
    SystemLanguage,
    /// The switch, and the two states of it.
    AllowAssistants,
    Off,
    On,
    /// What an assistant never gets, and where what it reads may go.
    AssistantsScope,
    /// Over the command that shows how to connect an app.
    Connect,
    File,
    /// What is in the file, where nothing is wrong with it, and what to say
    /// while there is none.
    FileHolds,
    FileNotYet,
    /// The button that shows the file in the file manager.
    OpenFile,
    OpenFileAction,
}

fn pattern_settings_label(label: SettingsLabel) -> &'static str {
    said!(match label {
        SettingsLabel::Search => "Search settings",
        SettingsLabel::AllSettings => "All settings",
        SettingsLabel::Theme => "Theme",
        SettingsLabel::ThemeAbout => {
            "High contrast turns on by itself when your system uses it."
        }
        SettingsLabel::ThemeOfTheSystem => {
            "Your system uses high contrast now, so the program does too. The theme you choose here is used once you turn it off in the system."
        }
        SettingsLabel::TextSize => "Text size",
        SettingsLabel::TextSizeAbout => "Only the letters. Icons and gaps stay as they are.",
        SettingsLabel::WindowSize => "Size of everything",
        SettingsLabel::WindowSizeAbout => {
            "Letters, icons, buttons and gaps together, on top of the scale of your system."
        }
        SettingsLabel::SystemLanguage => "Same as the system",
        SettingsLabel::AllowAssistants => "Let AI apps use the packs",
        SettingsLabel::Off => "Off",
        SettingsLabel::On => "On",
        SettingsLabel::AssistantsScope => {
            "They cannot type into other programs, change your files or see packs from your folders. Most of them send what they read to the company that makes them."
        }
        SettingsLabel::Connect =>
            "Once it is on, run this in a terminal and follow what it prints. nkb is the command-line version of this program.",
        SettingsLabel::File => "Settings file",
        SettingsLabel::FileHolds => "Your choices are kept here.",
        SettingsLabel::FileNotYet => {
            "Your choices will be kept here. The file is made with the first one."
        }
        SettingsLabel::OpenFile => "Open folder",
        SettingsLabel::OpenFileAction => "Open the folder of the settings file",
    })
}

/// What a topic is called, and what it is about.
fn pattern_topic(topic: Topic) -> (&'static str, &'static str) {
    said!(match topic {
        Topic::Appearance => (
            "Appearance",
            "The theme of the program, and the size of the text and of everything else.",
        ),
        Topic::Shortcuts => (
            "Shortcuts",
            "They work in every app while Naughty Keyboard runs.",
        ),
        Topic::Packs => (
            "Your packs",
            "A pack is a file with test values. Yours come from a folder on this computer, or from one you share with your team.",
        ),
        Topic::Language => (
            "Language",
            "The language of the program. The report you copy is always in English.",
        ),
        Topic::Assistants => (
            "AI assistants",
            "When this is on, an AI app you connect can read the built-in packs and make test values from them.",
        ),
        Topic::About => (
            "About",
            "What this program is, its version, and where your settings are kept.",
        ),
    })
}

/// What a theme is called, by its place in `theme::THEMES`.
fn pattern_theme(at: usize) -> &'static str {
    said!(match at {
        0 => "Dark",
        1 => "Light",
        2 => "Green",
        3 => "Plum",
        4 => "Sand",
        5 => "Terminal",
        _ => "High contrast",
    })
}

/// A label of the page, ready to show.
#[must_use]
pub fn settings_label(label: SettingsLabel) -> &'static str {
    pattern_settings_label(label)
}

/// A topic's name and what it is about, ready to show.
#[must_use]
pub fn topic_words(topic: Topic) -> (&'static str, &'static str) {
    pattern_topic(topic)
}

/// The name of the theme at a place of `theme::THEMES`.
#[must_use]
pub fn theme_name(at: usize) -> &'static str {
    pattern_theme(at)
}

/// What to know of the themes: that the system may choose one, where it can, and
/// that it has. Nothing where it never does.
#[must_use]
pub fn theme_note(high_contrast: bool) -> Option<&'static str> {
    if high_contrast {
        Some(pattern_settings_label(SettingsLabel::ThemeOfTheSystem))
    } else {
        cfg!(windows).then(|| pattern_settings_label(SettingsLabel::ThemeAbout))
    }
}

/// The command that shows how to connect an app, as a person types it.
#[must_use]
pub const fn connect_command() -> &'static str {
    CONNECT_COMMAND
}

/// What the page says of a choice that was not saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsNews {
    LookNotSaved,
    LanguageNotSaved,
    AssistantsStillOff,
    AssistantsStillOn,
}

fn pattern_settings_news(news: SettingsNews) -> &'static str {
    said!(match news {
        SettingsNews::LookNotSaved => {
            "The program looks like this until you close it, and the change was not saved: {reason}"
        }
        SettingsNews::LanguageNotSaved => {
            "This language is used until you close the program, and it was not saved: {reason}"
        }
        SettingsNews::AssistantsStillOff => {
            "AI assistants are still off, because the change was not saved: {reason}"
        }
        SettingsNews::AssistantsStillOn => {
            "AI assistants are still on, because the change was not saved: {reason}"
        }
    })
}

/// What came of choosing a theme or a size, when it was not saved. `file` is the
/// settings file.
#[must_use]
pub fn look_not_saved(saved: &ChangeSaved, file: Option<&Path>) -> Option<String> {
    not_saved(SettingsNews::LookNotSaved, saved, file)
}

/// What came of choosing a language, when it was not saved.
#[must_use]
pub fn language_not_saved(saved: &ChangeSaved, file: Option<&Path>) -> Option<String> {
    not_saved(SettingsNews::LanguageNotSaved, saved, file)
}

/// What came of turning the assistants on or off, when it was not saved: they
/// are as they were, `still_on` or off, because `nkb` reads the file.
#[must_use]
pub fn assistants_not_saved(
    still_on: bool,
    saved: &ChangeSaved,
    file: Option<&Path>,
) -> Option<String> {
    let news = if still_on {
        SettingsNews::AssistantsStillOn
    } else {
        SettingsNews::AssistantsStillOff
    };
    not_saved(news, saved, file)
}

fn not_saved(news: SettingsNews, saved: &ChangeSaved, file: Option<&Path>) -> Option<String> {
    let reason = not_saved_because(saved, file)?;
    Some(fill(pattern_settings_news(news), &[("reason", &reason)]))
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use nkb_app::ports::{SaveError, SettingsUnusable};

    use super::*;

    #[test]
    fn a_choice_that_was_saved_has_no_sentence_and_one_that_was_not_says_why() {
        let file = Some(Path::new("/home/t/settings.toml"));
        let saved = ChangeSaved::Saved;
        assert_eq!(look_not_saved(&saved, file), None);
        assert_eq!(language_not_saved(&saved, file), None);
        assert_eq!(assistants_not_saved(true, &saved, file), None);
        assert_eq!(
            language_not_saved(&ChangeSaved::NotSaved(Some(SaveError::Unwritable)), file)
                .as_deref(),
            Some(
                "This language is used until you close the program, and it was not saved: the settings file /home/t/settings.toml could not be written to."
            )
        );
        for why in [
            None,
            Some(SaveError::Nowhere),
            Some(SaveError::Unwritable),
            Some(SaveError::Unusable(SettingsUnusable::NotUtf8)),
        ] {
            let not = ChangeSaved::NotSaved(why);
            for (line, word) in [
                (assistants_not_saved(true, &not, file), "still on"),
                (assistants_not_saved(false, &not, file), "still off"),
                (look_not_saved(&not, file), "looks like this"),
            ] {
                let line = line.expect("a change that was not saved is said");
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
            assert!(
                !settings_label(label).contains(connect_command()),
                "{label:?}"
            );
        }
        assert_eq!(connect_command(), "nkb mcp config");
    }

    /// Only Windows tells the program of a high contrast of its own, so nowhere
    /// else is it promised.
    #[test]
    fn the_system_is_named_only_where_it_can_choose_the_theme() {
        assert_eq!(theme_note(false).is_some(), cfg!(windows));
        assert!(theme_note(true).is_some_and(|note| note.contains("now")));
    }
}
