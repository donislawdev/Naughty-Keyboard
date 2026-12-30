//! The words of the main window: its rail, and the page of the packs and their
//! values (`D228`).

use super::fill;
use crate::language::said;

/// The words of the main window that no single page owns, and its rail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainLabel {
    /// The window's title, which the system shows in the task switcher beside
    /// that of the small window - the two are told apart by it.
    Title,
    /// The way back to the small window, and what it does.
    SmallWindow,
    SmallWindowAction,
    /// The pages.
    Values,
    Generators,
    Tools,
    Help,
    Settings,
    /// The two links, and what each does.
    GitHub,
    GitHubAction,
    Donate,
    DonateAction,
    /// The bar at the left edge, with icons alone and with their names.
    Collapse,
    Expand,
    /// On the row that the shortcuts work with, and on the value they type next.
    InUse,
    Next,
    Copy,
    Search,
    ClearSearch,
    CloseMessage,
    /// A search with no answer, and what to do about it.
    NothingFound,
    NothingFoundAbout,
    /// How many things a search found.
    Found,
}

/// The words of the page of the packs and their values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValuesLabel {
    Search,
    /// The way back to the list, where the list and the page take turns.
    AllPacks,
    OwnPacks,
    /// Beside the name of a pack whose values attack, or hurt to read.
    AttackText,
    /// Beside the name of a pack that does not load.
    NotLoaded,
    /// How many packs a group has, and how many values a pack has.
    PackCount,
    ValueCount,
    /// The groups of the list.
    UsedLately,
    People,
    Text,
    Numbers,
    Files,
    Searching,
    Security,
    /// A pack that came with the program after the groups were made.
    Other,
    TeamPacks,
    YourPacks,
    /// Over the packs a search found.
    Packs,
    /// One value: what it can break and what should happen.
    Breaks,
    Expects,
    Characters,
    CodePoints,
    Bytes,
    UnseenAbout,
    Looks,
    /// In place of a value with no character in it.
    EmptyValue,
    /// Under a value too long to show whole.
    LeftOut,
    /// Under a value with characters the font of the window may not have.
    NotDrawn,
    /// The one thing to do with a value.
    TypeNext,
    TypeNextKeys,
    /// In place of the button on the value the shortcut types next, and what to
    /// do then: with the shortcut and without, and where values follow it.
    IsNext,
    NextWithKeys,
    NextWithoutKeys,
    NextFollowed,
    /// Beside the button: what is left to do once it is pressed.
    ThenWithKeys,
    ThenWithoutKeys,
    /// Beside a value that is not the next one: which one is.
    NextNow,
    NextNone,
    /// The same while the shortcuts type values made for a limit.
    NextMade,
    /// The characters a keyboard does not have.
    Signs,
    Sign,
    SignCode,
    SignName,
    Invisible,
    OtherSigns,
    /// Why there is nothing to list.
    Reading,
    NoPacks,
    ListUnavailable,
    /// A pack that does not load, and what to do about it.
    Refused,
    Unreadable,
}

fn pattern_main_label(label: MainLabel) -> &'static str {
    said!(match label {
        MainLabel::Title => "Naughty Keyboard - main window",
        MainLabel::SmallWindow => "Open small window",
        MainLabel::SmallWindowAction =>
            "Close this window and go on with the small one. It stays on top and shows what comes next.",
        MainLabel::Values => "Values",
        MainLabel::Generators => "Generators",
        MainLabel::Tools => "Tools",
        MainLabel::Help => "Help",
        MainLabel::Settings => "Settings",
        MainLabel::GitHub => "GitHub",
        MainLabel::GitHubAction => "Open the project's page on GitHub in your browser",
        MainLabel::Donate => "Donate",
        MainLabel::DonateAction => "Open the page to support the project in your browser",
        MainLabel::Collapse => "Show only the icons",
        MainLabel::Expand => "Show the names beside the icons",
        MainLabel::InUse => "In use",
        MainLabel::Next => "Next",
        MainLabel::Copy => "Copy",
        MainLabel::Search => "Search",
        MainLabel::ClearSearch => "Clear the search",
        MainLabel::CloseMessage => "Close this message",
        MainLabel::NothingFound => "Nothing found",
        MainLabel::NothingFoundAbout => {
            "Nothing here has these letters. Try a shorter word, or clear the search to see everything."
        }
        MainLabel::Found => "Found: {count}",
    })
}

fn pattern_values_label(label: ValuesLabel) -> &'static str {
    said!(match label {
        ValuesLabel::Search => "Search packs and values",
        ValuesLabel::AllPacks => "All packs",
        ValuesLabel::OwnPacks => "Add your own packs",
        ValuesLabel::AttackText => "attack text",
        ValuesLabel::NotLoaded => "does not load",
        ValuesLabel::PackCount => "packs: {count}",
        ValuesLabel::ValueCount => "values: {count}",
        ValuesLabel::UsedLately => "Recently used",
        ValuesLabel::People => "People and accounts",
        ValuesLabel::Text => "Text and characters",
        ValuesLabel::Numbers => "Numbers and dates",
        ValuesLabel::Files => "Files and exports",
        ValuesLabel::Searching => "Search and APIs",
        ValuesLabel::Security => "Security",
        ValuesLabel::Other => "Other packs",
        ValuesLabel::TeamPacks => "Packs of your team",
        ValuesLabel::YourPacks => "Your packs",
        ValuesLabel::Packs => "Packs",
        ValuesLabel::Breaks => "What it can break",
        ValuesLabel::Expects => "What a good field does",
        ValuesLabel::Characters => "Characters",
        ValuesLabel::CodePoints => "Code points",
        ValuesLabel::Bytes => "Bytes in UTF-8",
        ValuesLabel::UnseenAbout => {
            "The coloured codes are invisible characters. The real ones are typed."
        }
        ValuesLabel::Looks => "People will see:",
        ValuesLabel::EmptyValue => "(an empty text)",
        ValuesLabel::LeftOut => {
            "Shown here: the first {kept} and the last {kept} code points of {total}. The whole value is typed."
        }
        ValuesLabel::NotDrawn => {
            "Characters this window may show as a blank or a box: {count}. They are typed correctly."
        }
        ValuesLabel::TypeNext => "Type this next",
        ValuesLabel::TypeNextKeys => "Enter",
        ValuesLabel::IsNext => "Next to type",
        ValuesLabel::NextWithKeys => "Click a field in any app and press {keys}.",
        ValuesLabel::NextWithoutKeys => {
            "Click a field in any app and use the shortcut that types the next value."
        }
        ValuesLabel::NextFollowed => "The values below it follow.",
        ValuesLabel::ThenWithKeys => "Then click a field in any app and press {keys}.",
        ValuesLabel::ThenWithoutKeys => {
            "Then click a field in any app and use the shortcut that types the next value."
        }
        ValuesLabel::NextNow => "Next to type now: {value} ({pack})",
        ValuesLabel::NextNone => "No value is next to type now.",
        ValuesLabel::NextMade => "Next to type now: a value you made with a generator.",
        ValuesLabel::Signs => "Characters a keyboard does not have",
        ValuesLabel::Sign => "Character",
        ValuesLabel::SignCode => "Code",
        ValuesLabel::SignName => "Name",
        ValuesLabel::Invisible => "invisible",
        ValuesLabel::OtherSigns => {
            "Not listed: {count}. Inspect a text, in Tools, shows every character."
        }
        ValuesLabel::Reading => {
            "Reading the packs. A pack folder on a network share can take a few seconds."
        }
        ValuesLabel::NoPacks => {
            "No pack was found, so there is nothing to choose from. The message at the bottom says where the program looked."
        }
        ValuesLabel::ListUnavailable => {
            "The packs could not be read. Close the program and start it again. If it stays like this, install it again."
        }
        ValuesLabel::Refused => {
            "This pack has errors: {count}. Its values cannot be used until they are fixed. To see them, open a terminal and run: nkb lint, with the path of the file {id}.toml"
        }
        ValuesLabel::Unreadable => {
            "The file {id}.toml could not be opened. Check that it is still there and that you may read it."
        }
    })
}

/// A word of the main window or its rail, ready to show.
#[must_use]
pub fn main_label(label: MainLabel) -> &'static str {
    pattern_main_label(label)
}

/// A word of the page of the values that carries nothing, ready to show.
#[must_use]
pub fn values_label(label: ValuesLabel) -> &'static str {
    pattern_values_label(label)
}

/// The keys that start a search, as this system writes them.
#[must_use]
pub const fn search_keys() -> &'static str {
    if cfg!(target_os = "macos") {
        "⌘F"
    } else {
        "Ctrl+F"
    }
}

/// The key held to turn to a page by its number, as this system writes it.
#[must_use]
pub const fn page_keys() -> &'static str {
    if cfg!(target_os = "macos") {
        "\u{2318}"
    } else {
        "Ctrl+"
    }
}

/// The keys that hide the names at the left edge and bring them back, as this
/// system writes them.
#[must_use]
pub const fn collapse_keys() -> &'static str {
    if cfg!(target_os = "macos") {
        "\u{2318}B"
    } else {
        "Ctrl+B"
    }
}

/// How many things a search found.
#[must_use]
pub fn found_count(count: usize) -> String {
    fill(
        pattern_main_label(MainLabel::Found),
        &[("count", &count.to_string())],
    )
}

/// A sentence of the page of the values with one number in it: how many packs a
/// group has, how many values a pack, how many characters are not listed.
#[must_use]
pub fn values_count(label: ValuesLabel, count: usize) -> String {
    fill(
        pattern_values_label(label),
        &[("count", &count.to_string())],
    )
}

/// What the page says under a value too long to show whole.
#[must_use]
pub fn left_out(kept: usize, total: usize) -> String {
    fill(
        pattern_values_label(ValuesLabel::LeftOut),
        &[("kept", &kept.to_string()), ("total", &total.to_string())],
    )
}

/// What to do with the value the shortcut types next, and what comes after it
/// when others are `below` it. Without `keys` - a desktop that chose the
/// shortcuts itself did not say which - the sentence does without.
#[must_use]
pub fn how_next(keys: Option<&str>, below: bool) -> String {
    let how = with_keys(
        keys,
        ValuesLabel::NextWithKeys,
        ValuesLabel::NextWithoutKeys,
    );
    if below {
        [&how, pattern_values_label(ValuesLabel::NextFollowed)].join(" ")
    } else {
        how
    }
}

/// What is left to do once the button makes a value the next one.
#[must_use]
pub fn how_then(keys: Option<&str>) -> String {
    with_keys(
        keys,
        ValuesLabel::ThenWithKeys,
        ValuesLabel::ThenWithoutKeys,
    )
}

fn with_keys(keys: Option<&str>, with: ValuesLabel, without: ValuesLabel) -> String {
    keys.map_or_else(
        || pattern_values_label(without).to_owned(),
        |keys| fill(pattern_values_label(with), &[("keys", keys)]),
    )
}

/// Which value is the next one, beside a value that is not.
#[must_use]
pub fn next_now(value: &str, pack: &str) -> String {
    fill(
        pattern_values_label(ValuesLabel::NextNow),
        &[("value", value), ("pack", pack)],
    )
}

/// A pack that does not load: what is wrong and where to look.
#[must_use]
pub fn pack_not_loaded(id: &str, problems: Option<usize>) -> String {
    problems.map_or_else(
        || fill(pattern_values_label(ValuesLabel::Unreadable), &[("id", id)]),
        |count| {
            fill(
                pattern_values_label(ValuesLabel::Refused),
                &[("count", &count.to_string()), ("id", id)],
            )
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every sentence with a place in it goes through a function that fills it,
    /// so a brace never reaches the window.
    #[test]
    fn every_place_is_filled() {
        for said in [
            found_count(3),
            values_count(ValuesLabel::PackCount, 3),
            values_count(ValuesLabel::ValueCount, 3),
            values_count(ValuesLabel::OtherSigns, 3),
            values_count(ValuesLabel::NotDrawn, 3),
            left_out(50, 1000),
            how_next(Some("Alt+Shift+N"), true),
            how_next(None, false),
            how_then(Some("Alt+Shift+N")),
            how_then(None),
            next_now("Trailing space", "Whitespace"),
            pack_not_loaded("mine", Some(2)),
            pack_not_loaded("mine", None),
        ] {
            assert!(!said.contains(['{', '}']), "{said}");
        }
        // The canary: the same sentence asked for as a word would keep it.
        assert!(values_label(ValuesLabel::PackCount).contains('{'));
    }

    /// The name of a value is a stranger's text: a brace in it stays a brace.
    #[test]
    fn a_name_with_a_brace_in_it_is_copied_as_it_is() {
        assert_eq!(
            next_now("{pack}", "Mine"),
            "Next to type now: {pack} (Mine)"
        );
    }
}
