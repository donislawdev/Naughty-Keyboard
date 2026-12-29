//! The page of the settings (`D225`, `D228`): the topics it is divided into, and
//! what can be chosen in each, with no window.
//!
//! # A choice is a row of a table
//!
//! A theme, a size and a language are picked by their place in a list, so a
//! window hands over a number and gets back the change to save. A number past
//! the end is no change.
//!
//! # What was never chosen stays unchosen
//!
//! [`Chosen`] keeps `None` for a setting nobody touched. The windows then follow
//! what the program or the system has for it, also in a later version.

use std::path::Path;

use nkb_app::ports::{SettingChange, Settings, SettingsLoad};

use crate::i18n::{self, SettingsLabel};
use crate::language::LANGUAGES;
use crate::page::{Changed, Head, Step};
use crate::query::KeyPress;
use crate::side_list::{Icon, Line};
use crate::theme::{TEXT_SIZES, THEMES, USUAL_SIZE, WINDOW_SIZES, theme_in_effect};
use crate::thing_list::{Group, Thing, ThingList};

/// What the settings are divided into, in the order of the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Topic {
    /// The theme and the two sizes.
    #[default]
    Appearance,
    Shortcuts,
    /// The folders packs come from besides the program (`D175`).
    Packs,
    Language,
    /// The consent for AI assistants (`D226`).
    Assistants,
    /// What the program is, and where its settings are kept.
    About,
}

impl Topic {
    pub const ALL: [Self; 6] = [
        Self::Appearance,
        Self::Shortcuts,
        Self::Packs,
        Self::Language,
        Self::Assistants,
        Self::About,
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
            Self::Appearance => Icon::Appearance,
            Self::Shortcuts => Icon::Keyboard,
            Self::Packs => Icon::Folder,
            Self::Language => Icon::Language,
            Self::Assistants => Icon::Assistant,
            Self::About => Icon::Info,
        }
    }
}

/// What a person chose of how the windows look and speak, `None` where they
/// never did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Chosen {
    /// By its code.
    pub language: Option<String>,
    pub theme: Option<String>,
    /// In per cent of the usual one.
    pub text_size: Option<u16>,
    pub window_size: Option<u16>,
}

impl Chosen {
    #[must_use]
    pub fn of(settings: &Settings) -> Self {
        Self {
            language: settings.language.clone(),
            theme: settings.theme.clone(),
            text_size: settings.text_size,
            window_size: settings.window_size,
        }
    }

    /// Takes a change of the look. Any other setting is not kept here.
    pub fn take(&mut self, change: &SettingChange) {
        match change {
            SettingChange::Theme(id) => self.theme = Some(id.clone()),
            SettingChange::TextSize(size) => self.text_size = Some(*size),
            SettingChange::WindowSize(size) => self.window_size = Some(*size),
            _ => {}
        }
    }

    /// The row of the language in use: the first is the one of the system, also
    /// for a code this version does not know.
    #[must_use]
    pub fn language_row(&self) -> usize {
        let chosen = self.language.as_deref();
        chosen
            .and_then(|code| LANGUAGES.iter().position(|language| language.code == code))
            .map_or(0, |at| at + 1)
    }
}

/// A choice of how the windows look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LookChoice {
    Theme,
    TextSize,
    WindowSize,
}

impl LookChoice {
    pub const ALL: [Self; 3] = [Self::Theme, Self::TextSize, Self::WindowSize];

    /// What there is to choose from, as a person reads it.
    #[must_use]
    pub fn options(self) -> Vec<String> {
        let sizes = |sizes: &[u16]| sizes.iter().map(|size| format!("{size}%")).collect();
        match self {
            Self::Theme => (0..THEMES.len())
                .map(|at| i18n::theme_name(at).to_owned())
                .collect(),
            Self::TextSize => sizes(&TEXT_SIZES),
            Self::WindowSize => sizes(&WINDOW_SIZES),
        }
    }

    /// The change a row stands for.
    #[must_use]
    pub fn on(self, row: usize) -> Option<SettingChange> {
        match self {
            Self::Theme => THEMES
                .get(row)
                .map(|theme| SettingChange::Theme(theme.id.to_owned())),
            Self::TextSize => TEXT_SIZES.get(row).copied().map(SettingChange::TextSize),
            Self::WindowSize => WINDOW_SIZES
                .get(row)
                .copied()
                .map(SettingChange::WindowSize),
        }
    }

    /// The row in use, or `None` for a size that is no row - one written in the
    /// settings file by hand.
    #[must_use]
    pub fn row(self, chosen: &Chosen) -> Option<usize> {
        let size = |sizes: &[u16], chosen: Option<u16>| {
            let chosen = chosen.unwrap_or(USUAL_SIZE);
            sizes.iter().position(|size| *size == chosen)
        };
        match self {
            Self::Theme => {
                let theme = theme_in_effect(chosen.theme.as_deref(), false);
                THEMES.iter().position(|one| one.id == theme.id)
            }
            Self::TextSize => size(&TEXT_SIZES, chosen.text_size),
            Self::WindowSize => size(&WINDOW_SIZES, chosen.window_size),
        }
    }
}

/// The languages as a window lists them: the one of the system with its name
/// beside it, and then each in its own words, so that a person finds theirs in a
/// program that speaks another one.
#[must_use]
pub fn language_lines(of_the_system: &str) -> Vec<(String, String)> {
    let system = i18n::settings_label(SettingsLabel::SystemLanguage).to_owned();
    std::iter::once((system, of_the_system.to_owned()))
        .chain(
            LANGUAGES
                .iter()
                .map(|language| (language.own_name.to_owned(), String::new())),
        )
        .collect()
}

/// The language on a row: `Some(None)` is the one of the system, and `None` a
/// row there is not.
#[must_use]
pub fn language_on(row: usize) -> Option<Option<String>> {
    match row.checked_sub(1) {
        None => Some(None),
        Some(at) => LANGUAGES
            .get(at)
            .map(|language| Some(language.code.to_owned())),
    }
}

/// Where the settings are kept, as the page about the program says it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileView {
    /// Empty where the system gives the program no place for one.
    pub path: String,
    /// What is in the file, or what is wrong with it.
    pub state: String,
    pub fault: bool,
    /// There is a file, so its folder can be opened.
    pub there: bool,
}

impl FileView {
    #[must_use]
    pub fn of(found: &SettingsLoad, path: Option<&Path>) -> Self {
        let name = path
            .and_then(Path::file_name)
            .map(|name| i18n::shown_path(Path::new(name)))
            .unwrap_or_default();
        let fault = i18n::settings_file_fault(found, &name);
        let there = matches!(found, SettingsLoad::Read { .. } | SettingsLoad::Unusable(_));
        let sound = if there {
            SettingsLabel::FileHolds
        } else {
            SettingsLabel::FileNotYet
        };
        Self {
            path: path.map(i18n::shown_path).unwrap_or_default(),
            fault: fault.is_some(),
            state: fault.unwrap_or_else(|| i18n::settings_label(sound).to_owned()),
            there,
        }
    }
}

/// The page: its list, and the topic that is shown.
#[derive(Debug, Clone)]
pub struct SettingsPage {
    list: ThingList,
}

impl SettingsPage {
    #[must_use]
    pub fn new(topic: Topic) -> Self {
        Self {
            list: ThingList::new(groups(), topic.place()),
        }
    }

    /// A key press for the search. The answer says whether it was one, and what
    /// changed.
    pub fn press(&mut self, press: KeyPress<'_>) -> (bool, Changed) {
        self.list.press(press)
    }

    /// Clears the search. The answer says whether there was one.
    pub fn wipe(&mut self) -> bool {
        self.list.wipe()
    }

    /// A click on a line of the list.
    pub fn pick(&mut self, row: usize) -> Changed {
        self.list.pick(row)
    }

    /// Moves in the list.
    pub fn step(&mut self, step: Step) -> Changed {
        self.list.step(step)
    }

    /// Enter in the list: `None` when it goes to the topic that is shown.
    pub fn enter(&mut self) -> Option<Changed> {
        self.list.enter()
    }

    /// Shows a topic another part of the program leads to.
    pub fn show(&mut self, topic: Topic) -> Changed {
        self.list.show(topic.place())
    }

    /// The windows speak another language now.
    pub fn reword(&mut self) -> Changed {
        self.list.reword(groups());
        Changed::ALL
    }

    #[must_use]
    pub const fn list(&self) -> &ThingList {
        &self.list
    }

    #[must_use]
    pub fn lines(&self) -> Vec<Line> {
        self.list.lines(None)
    }

    #[must_use]
    pub fn topic(&self) -> Topic {
        Topic::at(self.list.chosen())
    }

    #[must_use]
    pub fn head(&self) -> Head {
        let (name, about) = i18n::topic_words(self.topic());
        Head {
            name: name.to_owned(),
            about: about.to_owned(),
            ..Head::default()
        }
    }
}

/// The list as a table: one group without a name, because the topics are few and
/// each has its own picture.
fn groups() -> Vec<Group> {
    vec![Group {
        name: String::new(),
        icon: Icon::None,
        things: Topic::ALL
            .into_iter()
            .map(|topic| {
                let (name, about) = i18n::topic_words(topic);
                Thing {
                    name: name.to_owned(),
                    about: about.to_owned(),
                    icon: topic.icon(),
                }
            })
            .collect(),
    }]
}

#[cfg(test)]
mod tests {
    use nkb_app::ports::SettingsUnusable;
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn every_topic_has_a_line_a_picture_and_a_page_of_its_own() {
        let mut page = SettingsPage::new(Topic::default());
        let lines = page.lines();
        assert_eq!(lines.len(), Topic::ALL.len());
        for (topic, line) in Topic::ALL.into_iter().zip(lines) {
            assert_ne!(line.icon, Icon::None, "{topic:?}");
            page.show(topic);
            assert_eq!(page.topic(), topic);
            let head = page.head();
            assert_eq!(head.name, line.name);
            assert!(!head.about.is_empty(), "{topic:?}");
        }
    }

    /// Somebody looks for a setting by what it does, and the list has only the
    /// names of the topics.
    #[test]
    fn a_setting_is_found_by_what_its_topic_is_about() {
        for (word, topic) in [
            ("theme", Topic::Appearance),
            ("size", Topic::Appearance),
            ("report", Topic::Language),
            ("version", Topic::About),
        ] {
            let mut page = SettingsPage::new(Topic::Assistants);
            for letter in word.chars() {
                page.press(KeyPress {
                    text: letter.encode_utf8(&mut [0; 4]),
                    control: false,
                    alt: false,
                    meta: false,
                });
            }
            assert_eq!(page.topic(), topic, "{word}");
        }
    }

    #[test]
    fn nothing_chosen_is_the_usual_look_and_the_language_of_the_system() {
        let chosen = Chosen::of(&Settings::default());
        assert_eq!(chosen, Chosen::default());
        assert_eq!(LookChoice::Theme.row(&chosen), Some(0));
        for size in [LookChoice::TextSize, LookChoice::WindowSize] {
            let row = size.row(&chosen).map(|row| size.options()[row].clone());
            assert_eq!(row.as_deref(), Some("100%"));
        }
        assert_eq!(chosen.language_row(), 0);
        assert_eq!(language_on(0), Some(None));
    }

    /// The names stand beside the themes by place alone.
    #[test]
    fn each_theme_has_its_own_name() {
        let named: Vec<(&str, String)> = THEMES
            .iter()
            .map(|theme| theme.id)
            .zip(LookChoice::Theme.options())
            .collect();
        let expected = [
            ("dark", "Dark"),
            ("light", "Light"),
            ("green", "Green"),
            ("plum", "Plum"),
            ("sand", "Sand"),
            ("terminal", "Terminal"),
            ("contrast", "High contrast"),
        ];
        assert_eq!(named.len(), expected.len());
        for ((id, name), wanted) in named.iter().zip(expected) {
            assert_eq!((*id, name.as_str()), wanted);
        }
    }

    #[test]
    fn a_language_is_found_again_and_one_nobody_knows_is_the_one_of_the_system() {
        for (row, language) in LANGUAGES.iter().enumerate() {
            let chosen = Chosen {
                language: Some(language.code.to_owned()),
                ..Chosen::default()
            };
            assert_eq!(chosen.language_row(), row + 1);
            assert_eq!(language_on(row + 1), Some(chosen.language));
        }
        let unknown = Chosen {
            language: Some(String::from("xx")),
            ..Chosen::default()
        };
        assert_eq!(unknown.language_row(), 0);
        let lines = language_lines("English");
        assert_eq!(lines.len(), LANGUAGES.len() + 1);
        assert_eq!(lines[0].1, "English");
        assert_eq!(language_on(lines.len()), None);
    }

    #[test]
    fn the_file_is_named_and_what_is_wrong_with_it_said() {
        let path = Path::new("/home/t/settings.toml");
        let none = FileView::of(&SettingsLoad::Absent, Some(path));
        assert_eq!(none.path, "/home/t/settings.toml");
        assert!(!none.fault && !none.there, "nothing to open yet");
        assert!(none.state.contains("will be kept"), "{}", none.state);

        let read = FileView::of(
            &SettingsLoad::Read {
                settings: Settings::default(),
                notes: Vec::new(),
            },
            Some(path),
        );
        assert!(!read.fault && read.there);
        assert_eq!(read.state, "Your choices are kept here.");

        let broken = FileView::of(
            &SettingsLoad::Unusable(SettingsUnusable::NotUtf8),
            Some(path),
        );
        assert!(broken.fault && broken.there);
        assert!(broken.state.contains("settings.toml"));
        assert_ne!(broken.state, read.state);

        let nowhere = FileView::of(
            &SettingsLoad::Nowhere {
                missing: String::from("APPDATA"),
            },
            None,
        );
        assert!(nowhere.fault && !nowhere.there && nowhere.path.is_empty());
        assert!(nowhere.state.contains("APPDATA"));
    }

    proptest! {
        /// Whatever row a window hands over, it is that choice from then on or no
        /// change at all, and no other choice moves.
        #[test]
        fn a_row_is_what_stands_chosen_next(which in 0usize..3, row in 0usize..20) {
            let choice = LookChoice::ALL[which];
            let mut chosen = Chosen::default();
            let before = chosen.clone();
            match choice.on(row) {
                Some(change) => {
                    chosen.take(&change);
                    prop_assert_eq!(choice.row(&chosen), Some(row));
                }
                None => prop_assert!(row >= choice.options().len()),
            }
            for other in LookChoice::ALL.into_iter().filter(|other| *other != choice) {
                prop_assert_eq!(other.row(&chosen), other.row(&before));
            }
        }
    }
}
