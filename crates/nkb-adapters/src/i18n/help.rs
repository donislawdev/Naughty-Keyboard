//! The words of the help (`ux-spec.md` 6 V, `D233`): its topics, and what each
//! says.
//!
//! # Written for somebody who has never seen the program
//!
//! A topic says what a person sees and does, never how the program works inside.
//! What stands on a button or a label elsewhere is quoted from there
//! ([`help_kept`]), so the help cannot name a button that is called something else
//! by now.
//!
//! # Every system has its own
//!
//! What keeps a value from arriving differs between the systems, and a person is
//! told only of theirs (`help_page`). The sentences for all three stand here,
//! because a translation is made once.

use nkb_core::hotkeys::HotkeyChord;

use super::{PaletteLabel, chord, fill, label};
use crate::help_page::HelpTopic;
use crate::language::said;

/// The words around a topic, and the sentences of one that stand alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpLabel {
    Search,
    /// The way back to the list, where the list and the page take turns.
    AllTopics,
    /// The two buttons under a topic, and what each does.
    OpenSettings,
    OpenSettingsAction,
    ReadMore,
    ReadMoreAction,
    /// On the topic of the packs in the settings: the way to the help on them.
    HowToWrite,
    /// First steps, where no shortcut can be named.
    PressUnnamed,
    ChooseNext,
    Allowed,
    /// The parts of the list of shortcuts.
    Everywhere,
    InThisWindow,
    StopTyping,
    GoSearch,
    GoToPage,
    CollapseBar,
    UseChosen,
    OpenHelp,
    Close,
    /// Under them: why one may do nothing, and why one may have no keys.
    ShortcutTaken,
    ShortcutWithoutKeys,
    /// What a pack is.
    PacksHold,
    GeneratorsMake,
    RuleSays,
    ToolsKeep,
    TeamToo,
    AssistantsAsk,
}

/// One thing the help says, with a name of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpPoint {
    // First steps.
    Click,
    Press,
    Look,
    Report,
    ReportUnnamed,
    // Values.
    SearchValues,
    ChooseThis,
    Codes,
    Attack,
    // Packs of one's own.
    OpenFolder,
    PutFile,
    ChoosePack,
    // AI assistants.
    TurnOn,
    Connect,
}

/// The same, where there is nothing to do in order: what to know when something
/// goes wrong, and of the program itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpNote {
    // When nothing is typed.
    NoCursor,
    KeysTaken,
    /// Windows.
    Administrator,
    /// macOS.
    NotAllowed,
    /// Linux.
    Wayland,
    Missing,
    Replaced,
    // What it does on the computer.
    LikeAKeyboard,
    SendsNothing,
    Clipboard,
    Kept,
}

fn pattern_help_topic(topic: HelpTopic) -> (&'static str, &'static str) {
    said!(match topic {
        HelpTopic::FirstSteps => ("First steps", "From a field in your app to a bug report."),
        HelpTopic::Shortcuts => (
            "Shortcuts",
            "What each one does, with the keys set on this computer.",
        ),
        HelpTopic::Values => ("Values", "How to find a value, and what its page says."),
        HelpTopic::Generators => ("Generators", "Values made for the limits of your field."),
        HelpTopic::Tools => ("Tools", "For a closer look at a text."),
        HelpTopic::OwnPacks => (
            "Packs of your own",
            "How to add test values that you or your team wrote.",
        ),
        HelpTopic::Assistants => (
            "AI assistants",
            "How to let an AI app look up test values for you.",
        ),
        HelpTopic::NothingTyped => (
            "When nothing is typed",
            "What to check when a value does not arrive, or not all of it.",
        ),
        HelpTopic::OnThisComputer => (
            "What it does on your computer",
            "What the program reads and changes, and what it never does.",
        ),
    })
}

fn pattern_help_label(label: HelpLabel) -> &'static str {
    said!(match label {
        HelpLabel::Search => "Search the help",
        HelpLabel::AllTopics => "All help topics",
        HelpLabel::OpenSettings => "Open in Settings",
        HelpLabel::OpenSettingsAction => "Open \"{topic}\" in Settings",
        HelpLabel::ReadMore => "Read more on the website",
        HelpLabel::ReadMoreAction => "Open the page about this on the website, in your browser",
        HelpLabel::HowToWrite => "How to write a pack",
        HelpLabel::PressUnnamed => "Use the shortcut that types the next value",
        HelpLabel::ChooseNext => "To choose which value comes next, open Values at the left.",
        HelpLabel::Allowed => "Use it only on systems you are allowed to test.",
        HelpLabel::Everywhere => "In every app",
        HelpLabel::InThisWindow => "In this window",
        HelpLabel::StopTyping => "Stop a value while it is being typed",
        HelpLabel::GoSearch => "Search",
        HelpLabel::GoToPage => "Go to a page",
        HelpLabel::CollapseBar => "Show or hide the names at the left edge",
        HelpLabel::UseChosen => "Type the chosen value next",
        HelpLabel::OpenHelp => "Help for the page you are on",
        HelpLabel::Close => "Clear the search, or close this window",
        HelpLabel::ShortcutTaken => {
            "If one of them does nothing, another app may hold the same keys. Settings says which one, and you can choose other keys there."
        }
        HelpLabel::ShortcutWithoutKeys => {
            "Your desktop gives out the shortcuts. One that has no keys here was not given any, or not yet."
        }
        HelpLabel::PacksHold => {
            "Values come in packs. A pack is for one kind of problem, such as invisible characters or impossible dates, and its values are typed one after another."
        }
        HelpLabel::GeneratorsMake => {
            "Tell a generator what your field should accept, for example 10 to 20 characters. It makes the values at the edges of that rule, because that is where fields go wrong: the shortest, the longest, and the ones just outside."
        }
        HelpLabel::RuleSays => {
            "Beside each value stands what your rule says of it, so you know whether a good field takes it or refuses it."
        }
        HelpLabel::ToolsKeep => {
            "The texts you put there stay on this computer. They are saved nowhere, and they are gone once you close the program."
        }
        HelpLabel::TeamToo => {
            "To share packs with your team, choose a folder all of you can open as the team folder, in the same place."
        }
        HelpLabel::AssistantsAsk => {
            "An AI app, such as a coding assistant, can read the built-in packs and answer questions like: what should I try in a phone number field?"
        }
    })
}

fn pattern_help_point(point: HelpPoint) -> (&'static str, &'static str) {
    said!(match point {
        HelpPoint::Click => (
            "Click into a field",
            "In a browser, in a desktop app, anywhere you can type.",
        ),
        HelpPoint::Press => (
            "Press {keys}",
            "The next awkward value goes in and replaces the text in that line. Press again for the one after it.",
        ),
        HelpPoint::Look => (
            "See what the app did",
            "The small window names the value and says what it can break.",
        ),
        HelpPoint::Report => (
            "Found a bug? Copy the report",
            "Press {keys}. The report has the exact value, written so that anyone can type it again.",
        ),
        HelpPoint::ReportUnnamed => (
            "Found a bug? Copy the report",
            "The small window has a button for it. The report has the exact value, written so that anyone can type it again.",
        ),
        HelpPoint::SearchValues => (
            "Search",
            "Just start to type. It finds packs and values by their name, by what they are about and by the field they are for, such as email.",
        ),
        HelpPoint::ChooseThis => (
            "Type this next",
            "Makes the value you look at the one your shortcut types next. The values below it follow.",
        ),
        HelpPoint::Codes => (
            "Coloured codes",
            "They stand for characters nobody can see, such as a space at the end. The real characters are typed, not the codes.",
        ),
        HelpPoint::Attack => (
            "Attack text",
            "A pack with this mark has values that look like an attack or may offend. A good app keeps them as plain text and does nothing else with them.",
        ),
        HelpPoint::OpenFolder => (
            "Open your folder",
            "It is in Settings, under Your packs. The button makes the folder when there is none.",
        ),
        HelpPoint::PutFile => (
            "Put a pack in it",
            "A pack is one text file whose name ends with .toml. The website has templates to start from.",
        ),
        HelpPoint::ChoosePack => (
            "Choose it in Values",
            "It stands under Your own packs. If the file has a mistake, the list says so.",
        ),
        HelpPoint::TurnOn => (
            "Turn it on",
            "In Settings, under AI assistants. It is off until you do.",
        ),
        HelpPoint::Connect => (
            "Connect your AI app",
            "Open a terminal, run this command and follow what it prints.",
        ),
    })
}

fn pattern_help_note(note: HelpNote) -> (&'static str, &'static str) {
    said!(match note {
        HelpNote::NoCursor => (
            "The cursor is not in a field",
            "Click into the field first. A value goes where your keyboard types.",
        ),
        HelpNote::KeysTaken => (
            "The shortcut does nothing",
            "Another app may hold the same keys. Shortcuts, in Settings, says which ones do not work, and you can choose other keys there.",
        ),
        HelpNote::Administrator => (
            "The app runs as administrator",
            "Windows lets no ordinary program type into it. The value is put on your clipboard instead, so paste it.",
        ),
        HelpNote::NotAllowed => (
            "macOS has not allowed it yet",
            "Turn Naughty Keyboard on in System Settings, Privacy and Security, Accessibility. Until then values go to your clipboard, for you to paste.",
        ),
        HelpNote::Wayland => (
            "Your desktop uses Wayland",
            "There a value is typed through IBus, the part of Linux for typing other languages, so IBus has to be running. Your desktop also asks you once to allow the shortcuts.",
        ),
        HelpNote::Missing => (
            "Some characters are missing",
            "A few apps lose emoji and other rare characters while they are typed. Copy the value and paste it instead.",
        ),
        HelpNote::Replaced => (
            "The text that was there is gone",
            "Each value replaces the line your cursor is in. To keep that text, choose \"{keep}\" in the small window.",
        ),
        HelpNote::LikeAKeyboard => (
            "It types like a keyboard",
            "A value goes into the window in front. The program does not read what that window shows, only the name of its app and the kind of control you type into.",
        ),
        HelpNote::SendsNothing => (
            "It sends nothing",
            "The program makes no internet connection. A link opens in your browser, and only when you click it.",
        ),
        HelpNote::Clipboard => (
            "It leaves your clipboard alone",
            "It writes there when you copy something, or when a value can only be pasted. It reads it only when you paste into a tool.",
        ),
        HelpNote::Kept => (
            "It remembers little",
            "One settings file on this computer holds your choices and the values you chose last. Until the program has asked once if you want to support it, the file also counts how many values you typed and on how many days. Settings shows where the file is, under About.",
        ),
    })
}

/// The key that opens the help on the page a person is on. A name, called the
/// same in every language.
#[must_use]
pub const fn help_key() -> &'static str {
    "F1"
}

/// A topic's name and what it is about, ready to show.
#[must_use]
pub fn help_topic_words(topic: HelpTopic) -> (&'static str, &'static str) {
    pattern_help_topic(topic)
}

/// A word of the help that carries nothing, ready to show.
#[must_use]
pub fn help_label(label: HelpLabel) -> &'static str {
    pattern_help_label(label)
}

/// A point that carries nothing, its name and what there is to say.
#[must_use]
pub fn help_point(point: HelpPoint) -> (&'static str, &'static str) {
    pattern_help_point(point)
}

/// A note that carries nothing, the same way.
#[must_use]
pub fn help_note(note: HelpNote) -> (&'static str, &'static str) {
    pattern_help_note(note)
}

/// What the button that opens a topic of the settings does, naming the topic.
#[must_use]
pub fn help_opens_settings(topic: &str) -> String {
    fill(
        pattern_help_label(HelpLabel::OpenSettingsAction),
        &[("topic", topic)],
    )
}

/// The step of a press, with the shortcut in effect where it can be named.
#[must_use]
pub fn help_press(keys: Option<HotkeyChord>) -> (String, &'static str) {
    let (name, about) = pattern_help_point(HelpPoint::Press);
    let name = keys.map_or_else(
        || pattern_help_label(HelpLabel::PressUnnamed).to_owned(),
        |keys| fill(name, &[("keys", &chord(keys))]),
    );
    (name, about)
}

/// The step of the report, the same way.
#[must_use]
pub fn help_report(keys: Option<HotkeyChord>) -> (&'static str, String) {
    match keys {
        Some(keys) => {
            let (name, about) = pattern_help_point(HelpPoint::Report);
            (name, fill(about, &[("keys", &chord(keys))]))
        }
        None => {
            let (name, about) = pattern_help_point(HelpPoint::ReportUnnamed);
            (name, about.to_owned())
        }
    }
}

/// How to keep what stands in the line, naming the choice of the small window in
/// its own word.
#[must_use]
pub fn help_kept() -> (&'static str, String) {
    let (name, about) = pattern_help_note(HelpNote::Replaced);
    (
        name,
        fill(about, &[("keep", label(PaletteLabel::InsertAtCursor))]),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys() -> Option<HotkeyChord> {
        HotkeyChord::parse("Ctrl+B").ok()
    }

    /// A sentence with a place in it goes through a function that fills it, and
    /// no place is left standing.
    #[test]
    fn every_place_in_a_sentence_is_filled() {
        for keys in [keys(), None] {
            assert!(!help_press(keys).0.contains('{'));
            assert!(!help_report(keys).1.contains('{'));
        }
        let held = keys().map(|keys| format!("Press {}", chord(keys)));
        assert_eq!(Some(help_press(keys()).0), held);
        assert_eq!(
            help_kept().1,
            "Each value replaces the line your cursor is in. To keep that text, choose \"Insert at cursor\" in the small window."
        );
        assert_eq!(
            help_opens_settings("Your packs"),
            "Open \"Your packs\" in Settings"
        );
    }
}
