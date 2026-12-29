//! The help (`D233`): its topics and what each says, as data, with no window.
//!
//! # Short, and here without the internet
//!
//! The website has the whole documentation. This says what a person needs while
//! they test, on the page they are on, and each topic leads to the page of the
//! website that goes further.
//!
//! # A topic is a row of blocks
//!
//! A window draws a [`Block`] of each kind once, a terminal can draw the same
//! ones, and a new topic is a new list of them. None of it is markup, so nothing
//! has to be parsed.
//!
//! # Found by what it says
//!
//! A person with a value that does not arrive looks for "administrator" or
//! "emoji", which stand in no name of a topic. So the search reads the blocks
//! too.

use nkb_app::Tool;
use nkb_core::boundary::Generator;
use nkb_core::hotkeys::{HotkeyAction, HotkeyChord};

use crate::i18n::{
    self, HelpLabel, HelpNote, HelpPoint, SettingsLabel, ValuesLabel, help_label, help_note,
    help_point,
};
use crate::page::{Changed, Head};
use crate::settings_page::Topic;
use crate::side_list::Icon;
use crate::thing_list::{Group, Thing, ThingList};
use crate::web_page::WebPage;

/// What the help is divided into, in the order of the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HelpTopic {
    #[default]
    FirstSteps,
    Shortcuts,
    Values,
    Generators,
    Tools,
    OwnPacks,
    Assistants,
    /// What to check when a value does not arrive.
    NothingTyped,
    /// What the program reads and changes, and what it never does.
    OnThisComputer,
}

impl HelpTopic {
    pub const ALL: [Self; 9] = [
        Self::FirstSteps,
        Self::Shortcuts,
        Self::Values,
        Self::Generators,
        Self::Tools,
        Self::OwnPacks,
        Self::Assistants,
        Self::NothingTyped,
        Self::OnThisComputer,
    ];

    /// The topic at a place of the list.
    fn at(place: usize) -> Self {
        Self::ALL.get(place).copied().unwrap_or_default()
    }

    fn place(self) -> usize {
        Self::ALL
            .iter()
            .position(|topic| *topic == self)
            .unwrap_or_default()
    }

    const fn icon(self) -> Icon {
        match self {
            Self::FirstSteps => Icon::Check,
            Self::Shortcuts => Icon::Keyboard,
            Self::Values => Icon::Values,
            Self::Generators => Icon::Generators,
            Self::Tools => Icon::Tools,
            Self::OwnPacks => Icon::Folder,
            Self::Assistants => Icon::Assistant,
            Self::NothingTyped => Icon::Cursor,
            Self::OnThisComputer => Icon::Shield,
        }
    }

    /// The help on a topic of the settings.
    #[must_use]
    pub const fn on(topic: Topic) -> Self {
        match topic {
            Topic::Shortcuts => Self::Shortcuts,
            Topic::Packs => Self::OwnPacks,
            Topic::Assistants => Self::Assistants,
            Topic::Appearance | Topic::Language | Topic::About => Self::FirstSteps,
        }
    }

    /// Where in the settings a person does what the topic tells of.
    #[must_use]
    pub const fn setting(self) -> Option<Topic> {
        match self {
            Self::Shortcuts | Self::NothingTyped => Some(Topic::Shortcuts),
            Self::OwnPacks => Some(Topic::Packs),
            Self::Assistants => Some(Topic::Assistants),
            Self::OnThisComputer => Some(Topic::About),
            Self::FirstSteps | Self::Values | Self::Generators | Self::Tools => None,
        }
    }

    /// The page of the website that says more.
    #[must_use]
    pub const fn on_the_web(self) -> WebPage {
        match self {
            Self::FirstSteps => WebPage::GettingStarted,
            Self::Shortcuts => WebPage::Shortcuts,
            Self::Values | Self::Generators => WebPage::Palette,
            Self::Tools => WebPage::Tools,
            Self::OwnPacks => WebPage::WriteAPack,
            Self::Assistants => WebPage::Assistants,
            Self::NothingTyped => WebPage::Limits,
            Self::OnThisComputer => WebPage::Privacy,
        }
    }
}

/// One thing a topic says, ready to draw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Text(String),
    /// The name of the part that follows.
    Heading(String),
    /// What to do, in its place in the row of steps.
    Step {
        number: usize,
        name: String,
        about: String,
    },
    Point {
        name: String,
        about: String,
    },
    /// A key and what it does. No keys, where the desktop gave none.
    Keys {
        name: String,
        keys: String,
    },
    /// Something to type into a terminal as it stands.
    Command(String),
}

impl Block {
    /// Every word of it, for the search.
    fn words(&self) -> [&str; 2] {
        match self {
            Self::Text(text) | Self::Heading(text) | Self::Command(text) => [text, ""],
            Self::Step { name, about, .. } | Self::Point { name, about } => [name, about],
            Self::Keys { name, keys } => [name, keys],
        }
    }
}

/// The shortcuts in effect: each action that does something in this build, and
/// its keys where the program can name them.
pub type ShortcutsNamed = Vec<(HotkeyAction, Option<HotkeyChord>)>;

/// The page: its list, and the topic that is shown.
#[derive(Debug, Clone)]
pub struct HelpPage {
    list: ThingList,
    shortcuts: ShortcutsNamed,
}

impl HelpPage {
    #[must_use]
    pub fn new(topic: HelpTopic, shortcuts: ShortcutsNamed) -> Self {
        Self {
            list: ThingList::new(groups(&shortcuts), topic.place()),
            shortcuts,
        }
    }

    #[must_use]
    pub const fn list(&self) -> &ThingList {
        &self.list
    }

    /// The list for a key or a click, which mean here what they mean in every
    /// list of the main window.
    pub const fn list_mut(&mut self) -> &mut ThingList {
        &mut self.list
    }

    #[must_use]
    pub fn topic(&self) -> HelpTopic {
        HelpTopic::at(self.list.chosen())
    }

    /// Shows a topic another part of the program leads to.
    pub fn show(&mut self, topic: HelpTopic) -> Changed {
        self.list.show(topic.place())
    }

    /// The windows speak another language now.
    pub fn reword(&mut self) -> Changed {
        self.list.reword(groups(&self.shortcuts));
        Changed::ALL
    }

    /// The shortcuts are other ones now, or the same.
    pub fn tell(&mut self, shortcuts: ShortcutsNamed) -> Changed {
        if self.shortcuts == shortcuts {
            return Changed::NOTHING;
        }
        self.shortcuts = shortcuts;
        self.reword()
    }

    #[must_use]
    pub fn head(&self) -> Head {
        let (name, about) = i18n::help_topic_words(self.topic());
        Head {
            name: name.to_owned(),
            about: about.to_owned(),
            ..Head::default()
        }
    }

    /// What the topic says.
    #[must_use]
    pub fn blocks(&self) -> Vec<Block> {
        blocks(self.topic(), &self.shortcuts)
    }
}

/// The list as a table: one group without a name, as the settings have.
fn groups(shortcuts: &ShortcutsNamed) -> Vec<Group> {
    vec![Group {
        name: String::new(),
        icon: Icon::None,
        things: HelpTopic::ALL
            .into_iter()
            .map(|topic| {
                let (name, about) = i18n::help_topic_words(topic);
                let says = blocks(topic, shortcuts);
                let words: Vec<&str> = says.iter().flat_map(Block::words).collect();
                Thing {
                    name: name.to_owned(),
                    about: about.to_owned(),
                    icon: topic.icon(),
                    inside: words.join("\n"),
                }
            })
            .collect(),
    }]
}

fn blocks(topic: HelpTopic, shortcuts: &ShortcutsNamed) -> Vec<Block> {
    match topic {
        HelpTopic::FirstSteps => first_steps(shortcuts),
        HelpTopic::Shortcuts => all_shortcuts(shortcuts),
        HelpTopic::Values => values(),
        HelpTopic::Generators => generators(),
        HelpTopic::Tools => tools(),
        HelpTopic::OwnPacks => own_packs(),
        HelpTopic::Assistants => assistants(),
        HelpTopic::NothingTyped => nothing_typed(),
        HelpTopic::OnThisComputer => on_this_computer(),
    }
}

fn keys_of(shortcuts: &ShortcutsNamed, action: HotkeyAction) -> Option<HotkeyChord> {
    let held = shortcuts.iter().find(|(held, _)| *held == action);
    held.and_then(|(_, keys)| *keys)
}

fn text(label: HelpLabel) -> Block {
    Block::Text(help_label(label).to_owned())
}

fn point((name, about): (impl Into<String>, impl Into<String>)) -> Block {
    Block::Point {
        name: name.into(),
        about: about.into(),
    }
}

/// Steps, numbered in the order they come.
fn steps(steps: impl IntoIterator<Item = (String, String)>) -> impl Iterator<Item = Block> {
    (1..).zip(steps).map(|(number, (name, about))| Block::Step {
        number,
        name,
        about,
    })
}

fn step(point: HelpPoint) -> (String, String) {
    let (name, about) = help_point(point);
    (name.to_owned(), about.to_owned())
}

fn first_steps(shortcuts: &ShortcutsNamed) -> Vec<Block> {
    let (press, then) = i18n::help_press(keys_of(shortcuts, HotkeyAction::NextValue));
    let (report, how) = i18n::help_report(keys_of(shortcuts, HotkeyAction::CopyReport));
    steps([
        step(HelpPoint::Click),
        (press, then.to_owned()),
        step(HelpPoint::Look),
        (report.to_owned(), how),
    ])
    .chain([text(HelpLabel::ChooseNext), text(HelpLabel::Allowed)])
    .collect()
}

fn all_shortcuts(shortcuts: &ShortcutsNamed) -> Vec<Block> {
    let heading = |label| Block::Heading(help_label(label).to_owned());
    let key = |label, keys: &str| Block::Keys {
        name: help_label(label).to_owned(),
        keys: keys.to_owned(),
    };
    let pages = i18n::page_keys();
    let mut says = vec![heading(HelpLabel::Everywhere)];
    says.extend(shortcuts.iter().map(|(action, keys)| Block::Keys {
        name: i18n::action_name(*action).to_owned(),
        keys: keys.map(i18n::chord).unwrap_or_default(),
    }));
    says.push(key(HelpLabel::StopTyping, ESCAPE));
    if shortcuts.iter().any(|(_, keys)| keys.is_none()) {
        says.push(text(HelpLabel::ShortcutWithoutKeys));
    }
    says.push(text(HelpLabel::ShortcutTaken));
    says.extend([
        heading(HelpLabel::InThisWindow),
        key(HelpLabel::GoSearch, i18n::search_keys()),
        key(HelpLabel::GoToPage, &format!("{pages}1 ... {pages}5")),
        key(HelpLabel::CollapseBar, i18n::collapse_keys()),
        key(
            HelpLabel::UseChosen,
            i18n::values_label(ValuesLabel::TypeNextKeys),
        ),
        key(HelpLabel::OpenHelp, i18n::help_key()),
        key(HelpLabel::Close, ESCAPE),
    ]);
    says
}

/// A key called the same in every language.
const ESCAPE: &str = "Esc";

fn values() -> Vec<Block> {
    let of_the_page = |label, point| (i18n::values_label(label), help_point(point).1);
    vec![
        text(HelpLabel::PacksHold),
        point(help_point(HelpPoint::SearchValues)),
        point(of_the_page(ValuesLabel::TypeNext, HelpPoint::ChooseThis)),
        point(help_point(HelpPoint::Codes)),
        point(help_point(HelpPoint::Attack)),
    ]
}

fn generators() -> Vec<Block> {
    let mut says = vec![text(HelpLabel::GeneratorsMake)];
    says.extend(Generator::ALL.map(|generator| {
        point((
            i18n::generator_heading(generator),
            i18n::generator_finds(generator),
        ))
    }));
    says.push(text(HelpLabel::RuleSays));
    says
}

fn tools() -> Vec<Block> {
    let of = |tool| point((i18n::tool_words(tool).0, i18n::tool_about(tool)));
    let mut says: Vec<Block> = Tool::ALL.into_iter().map(of).collect();
    says.push(text(HelpLabel::ToolsKeep));
    says
}

fn own_packs() -> Vec<Block> {
    steps([
        step(HelpPoint::OpenFolder),
        step(HelpPoint::PutFile),
        step(HelpPoint::ChoosePack),
    ])
    .chain([text(HelpLabel::TeamToo)])
    .collect()
}

fn assistants() -> Vec<Block> {
    std::iter::once(text(HelpLabel::AssistantsAsk))
        .chain(steps([step(HelpPoint::TurnOn), step(HelpPoint::Connect)]))
        .chain([
            Block::Command(i18n::connect_command().to_owned()),
            Block::Text(i18n::settings_label(SettingsLabel::AssistantsScope).to_owned()),
        ])
        .collect()
}

fn nothing_typed() -> Vec<Block> {
    let mut says = vec![
        point(help_note(HelpNote::NoCursor)),
        point(help_note(HelpNote::KeysTaken)),
    ];
    says.extend(of_this_system().map(|of| point(help_note(of))));
    says.extend([
        point(help_note(HelpNote::Missing)),
        point(i18n::help_kept()),
    ]);
    says
}

/// What only the system the program runs on can have to do with it.
const fn of_this_system() -> Option<HelpNote> {
    if cfg!(windows) {
        Some(HelpNote::Administrator)
    } else if cfg!(target_os = "macos") {
        Some(HelpNote::NotAllowed)
    } else if cfg!(target_os = "linux") {
        Some(HelpNote::Wayland)
    } else {
        None
    }
}

fn on_this_computer() -> Vec<Block> {
    let mut says: Vec<Block> = [
        HelpNote::LikeAKeyboard,
        HelpNote::SendsNothing,
        HelpNote::Clipboard,
        HelpNote::Kept,
    ]
    .into_iter()
    .map(|of| point(help_note(of)))
    .collect();
    says.push(text(HelpLabel::Allowed));
    says
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::query::KeyPress;

    fn named() -> ShortcutsNamed {
        [
            (HotkeyAction::NextValue, "Ctrl+Shift+F9"),
            (HotkeyAction::CopyReport, "Ctrl+Shift+F8"),
        ]
        .into_iter()
        .map(|(action, keys)| (action, HotkeyChord::parse(keys).ok()))
        .collect()
    }

    fn typed(page: &mut HelpPage, text: &str) {
        for letter in text.chars() {
            page.list_mut().press(KeyPress {
                text: letter.encode_utf8(&mut [0; 4]),
                control: false,
                alt: false,
                meta: false,
            });
        }
    }

    #[test]
    fn every_topic_has_a_line_a_picture_and_something_to_say() {
        let mut page = HelpPage::new(HelpTopic::default(), named());
        let lines = page.list().lines(None);
        assert_eq!(lines.len(), HelpTopic::ALL.len());
        for (topic, line) in HelpTopic::ALL.into_iter().zip(lines) {
            assert_ne!(line.icon, Icon::None, "{topic:?}");
            page.show(topic);
            assert_eq!(page.topic(), topic);
            assert_eq!(page.head().name, line.name);
            assert!(!page.head().about.is_empty(), "{topic:?}");
            let blocks = page.blocks();
            assert!(blocks.len() >= 3, "{topic:?} says next to nothing");
            for block in &blocks {
                assert!(!block.words()[0].is_empty(), "{topic:?}: {block:?}");
                assert!(
                    !block.words().concat().contains('{'),
                    "{topic:?}: {block:?}"
                );
            }
        }
    }

    /// Somebody with a problem looks for a word of it, and the names of the
    /// topics have none of these.
    #[test]
    fn a_topic_is_found_by_what_its_page_says() {
        for (word, topic) in [
            ("emoji", HelpTopic::NothingTyped),
            ("paste it", HelpTopic::NothingTyped),
            ("toml", HelpTopic::OwnPacks),
            ("mcp config", HelpTopic::Assistants),
            ("internet", HelpTopic::OnThisComputer),
            ("f9", HelpTopic::FirstSteps),
        ] {
            let mut page = HelpPage::new(HelpTopic::Generators, named());
            typed(&mut page, word);
            assert_eq!(page.topic(), topic, "{word}");
            assert!(page.list().lines(None).len() < HelpTopic::ALL.len());
        }
    }

    /// The help names the shortcuts a person has, not the ones the program came
    /// with - also in the first steps, and at once when they change.
    #[test]
    fn the_shortcuts_are_the_ones_in_effect() {
        let mut page = HelpPage::new(HelpTopic::Shortcuts, named());
        let keys = |page: &HelpPage| -> Vec<String> {
            let blocks = page.blocks().into_iter();
            blocks
                .filter_map(|block| match block {
                    Block::Keys { keys, .. } => Some(keys),
                    _ => None,
                })
                .collect()
        };
        let held = |keys| HotkeyChord::parse(keys).map_or_else(|_| "none".to_owned(), i18n::chord);
        assert_eq!(
            keys(&page)[..2],
            [held("Ctrl+Shift+F9"), held("Ctrl+Shift+F8")]
        );
        assert_eq!(page.tell(named()), Changed::NOTHING);

        let without = vec![(HotkeyAction::NextValue, None)];
        assert_eq!(page.tell(without), Changed::ALL);
        assert_eq!(keys(&page)[0], "");
        assert!(
            page.blocks()
                .contains(&text(HelpLabel::ShortcutWithoutKeys)),
            "a line with no keys is explained"
        );
        page.show(HelpTopic::FirstSteps);
        let steps = page.blocks();
        assert!(matches!(&steps[1], Block::Step { number: 2, name, .. }
            if name == help_label(HelpLabel::PressUnnamed)));
        assert!(matches!(&steps[3], Block::Step { about, .. } if !about.contains('{')));
    }

    /// A button to the settings stands where there is something to do there, and
    /// the topic it opens has its help here.
    #[test]
    fn a_topic_of_the_settings_and_its_help_lead_to_each_other() {
        for topic in [Topic::Shortcuts, Topic::Packs, Topic::Assistants] {
            assert_eq!(HelpTopic::on(topic).setting(), Some(topic));
        }
        for topic in Topic::ALL {
            let _ = HelpTopic::on(topic).place();
        }
    }
}
