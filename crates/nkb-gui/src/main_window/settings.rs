//! The page of the settings on the main window (`D225`): what `settings_page`
//! decided, moved into what the view draws, and what a choice does.
//!
//! # What a choice does
//!
//! A theme and a size are put on the window at the click, because a person
//! watches the window while they choose, and the worker saves them. A language
//! is the worker's to change: it writes the sentences of a press, so one changed
//! between two presses never cuts a sentence in half (`live/settings.rs`). The
//! mark then moves with its answer.
//!
//! # The consent for assistants is read from the file
//!
//! `nkb mcp` reads the settings file and `nkb mcp allow` writes it, so the
//! switch shows what the file says whenever a person turns to it or comes back
//! to the window, and never what this program remembers.
//!
//! # Where the keyboard is
//!
//! In the list, until Enter or the right arrow takes it to the first control of
//! the topic. The left arrow goes back where a control has no use for it.

use std::cell::{RefCell, RefMut};
use std::path::Path;
use std::rc::Rc;

use nkb_adapters::SettingsFile;
use nkb_adapters::i18n;
use nkb_adapters::page::{self, Changed};
use nkb_adapters::settings_page::{
    Chosen, FileView, LookChoice, SettingsPage, Topic, language_lines, language_on,
};
use nkb_adapters::shortcuts_page::ChangedIn;
use nkb_adapters::theme::THEMES;
use nkb_adapters::thing_list::ThingList;
use nkb_app::ports::SettingChange;
use nkb_app::ports::SettingsStore as _;
use slint::{ComponentHandle as _, ModelRc, SharedString, VecModel};

use super::folders::Folders;
use super::pages::row;
use super::shortcuts::Shortcuts;
use super::topics::Topics;
use super::{MAIN, Main, Open};
use crate::about;
use crate::dress::colours;
use crate::live::{Command, SettingsNews};
use crate::look::{
    Choice, Known, MainWindow, Page, SaidKind, Setting, SettingsData, SettingsFile as FileShown,
    ThemeCard, Topic as TopicShown,
};
use crate::spoken::system_language;

/// The letters a card shows in the typeface of its theme.
const SAMPLE: &str = "Aa";

/// The page, and where its choices are kept.
pub struct Settings {
    page: RefCell<SettingsPage>,
    /// Kept by [`Main`], which outlives the window.
    chosen: Rc<RefCell<Chosen>>,
    store: SettingsFile,
    /// Kept the same way.
    folders: Rc<Folders>,
    shortcuts: Shortcuts,
    /// What the last choice came to, as the window says it, until another one
    /// is saved.
    noted: RefCell<String>,
}

impl Settings {
    /// Gives the window what there is to choose from, nothing of it drawn yet.
    #[must_use]
    pub fn on(
        window: &MainWindow,
        chosen: Rc<RefCell<Chosen>>,
        store: SettingsFile,
        folders: Rc<Folders>,
        changed_in: ChangedIn,
    ) -> Self {
        let settings = Self {
            page: RefCell::new(SettingsPage::new(Topic::default())),
            chosen,
            store,
            folders,
            shortcuts: Shortcuts::on(window, changed_in),
            noted: RefCell::default(),
        };
        offer(window);
        settings
    }

    pub(super) const fn shortcuts(&self) -> &Shortcuts {
        &self.shortcuts
    }

    pub(super) fn topic(&self) -> Topic {
        self.page.borrow().topic()
    }

    /// Shows a topic another part of the program leads to.
    pub fn show(&self, topic: Topic) -> Changed {
        self.page.borrow_mut().show(topic)
    }

    /// The windows speak another language now.
    pub(super) fn reword(&self, window: &MainWindow) -> Changed {
        offer(window);
        self.page.borrow_mut().reword()
    }

    /// What stands chosen now.
    pub(super) fn mark_chosen(&self, window: &MainWindow) {
        let chosen = self.chosen.borrow();
        let data = window.global::<SettingsData<'_>>();
        let place = |choice: LookChoice| row(choice.row(&chosen));
        data.set_theme(place(LookChoice::Theme));
        data.set_text_size(place(LookChoice::TextSize));
        data.set_window_size(place(LookChoice::WindowSize));
        data.set_language(row(Some(chosen.language_row())));
        let note = i18n::theme_note(nkb_adapters::appearance::high_contrast());
        data.set_theme_note(note.unwrap_or_default().into());
    }

    /// What the settings file says, for the two topics that show some of it.
    fn read_file(&self, window: &MainWindow) {
        if !matches!(self.page.borrow().topic(), Topic::Assistants | Topic::About) {
            return;
        }
        let found = self.store.load();
        let data = window.global::<SettingsData<'_>>();
        data.set_assistants(found.assistants_allowed());
        let file = FileView::of(&found, self.store.path());
        data.set_file(FileShown {
            path: file.path.into(),
            state: file.state.into(),
            fault: file.fault,
            there: file.there,
        });
    }
}

/// What there is to choose from, in the language of the windows.
fn offer(window: &MainWindow) {
    fn rows<T: Clone + 'static>(rows: impl IntoIterator<Item = T>) -> ModelRc<T> {
        ModelRc::new(rows.into_iter().collect::<VecModel<T>>())
    }
    let words = |choice: LookChoice| choice.options().into_iter().map(SharedString::from);
    let data = window.global::<SettingsData<'_>>();
    data.set_themes(rows(THEMES.iter().zip(words(LookChoice::Theme)).map(
        |(theme, name)| ThemeCard {
            name,
            sample: SAMPLE.into(),
            colors: colours(&theme.roles),
            round: theme.round,
            mono: theme.mono,
        },
    )));
    data.set_text_sizes(rows(words(LookChoice::TextSize)));
    data.set_window_sizes(rows(words(LookChoice::WindowSize)));
    data.set_languages(rows(
        language_lines(system_language().own_name)
            .into_iter()
            .map(|(name, detail)| Choice {
                name: name.into(),
                detail: detail.into(),
            }),
    ));
    data.set_facts(rows(about::facts().into_iter().map(|(name, text)| Known {
        name: name.into(),
        text: text.into(),
    })));
}

const fn topic_shown(topic: Topic) -> TopicShown {
    match topic {
        Topic::Appearance => TopicShown::Appearance,
        Topic::Shortcuts => TopicShown::Shortcuts,
        Topic::Packs => TopicShown::Packs,
        Topic::Language => TopicShown::Language,
        Topic::Assistants => TopicShown::Assistants,
        Topic::About => TopicShown::About,
    }
}

impl Topics for Settings {
    fn list(&self) -> RefMut<'_, ThingList> {
        RefMut::map(self.page.borrow_mut(), SettingsPage::list_mut)
    }

    fn head(&self) -> page::Head {
        self.page.borrow().head()
    }

    fn draw_topic(&self, window: &MainWindow) {
        window
            .global::<SettingsData<'_>>()
            .set_topic(topic_shown(self.topic()));
        self.shortcuts.draw(window);
        self.folders.draw(window);
        self.read_file(window);
        self.mark_chosen(window);
    }

    fn wanted(&self, window: &MainWindow) -> bool {
        window.global::<SettingsData<'_>>().get_wanted()
    }

    fn to_topic(&self, window: &MainWindow) {
        window.global::<SettingsData<'_>>().set_wanted(true);
    }

    /// `nkb mcp allow` may have been run meanwhile, or the file mended.
    fn seen_again(&self, window: &MainWindow) {
        self.read_file(window);
    }
}

impl Open {
    pub(super) fn settings(&self) -> &Settings {
        self.settings.get_or_init(|| {
            Settings::on(
                &self.window,
                Rc::clone(&self.main.chosen),
                self.main.wiring.store.clone(),
                Rc::clone(&self.main.folders),
                self.main.wiring.keys.changed_in(),
            )
        })
    }

    /// Goes to a topic, from wherever the window is.
    pub(super) fn show_topic(&self, topic: Topic) {
        let changed = self.settings().show(topic);
        self.turn_with(Page::Settings, changed);
    }

    /// A row of one of the choices.
    pub(super) fn choose(&self, what: Setting, row: i32) {
        let Ok(row) = usize::try_from(row) else {
            return;
        };
        let look = match what {
            Setting::Theme => LookChoice::Theme,
            Setting::TextSize => LookChoice::TextSize,
            Setting::WindowSize => LookChoice::WindowSize,
            Setting::Language => {
                self.ask_here(language_on(row).map(Command::Language));
                return;
            }
        };
        if let Some(change) = look.on(row) {
            self.main.chosen.borrow_mut().take(&change);
            self.main.dress_again();
            self.settings().mark_chosen(&self.window);
            self.ask_here(Some(Command::Look(change)));
        }
    }

    /// The bar at the left edge with icons alone, or with their names again. It is
    /// chosen on the bar, on every page.
    pub(super) fn collapse(&self) {
        let collapsed = !self.window.get_collapsed();
        self.window.set_collapsed(collapsed);
        let change = SettingChange::SidebarCollapsed(collapsed);
        self.main.chosen.borrow_mut().take(&change);
        self.ask_here(Some(Command::Look(change)));
    }

    /// What a choice came to, when it did not do all it promised. One that did
    /// takes back what the one before it said.
    fn settled(&self, line: Option<String>) {
        let settings = self.settings();
        settings.mark_chosen(&self.window);
        settings.read_file(&self.window);
        let before = settings.noted.replace(line.clone().unwrap_or_default());
        match line {
            Some(line) => self.say(&line, SaidKind::Warn),
            None if !before.is_empty() && self.window.get_said() == before.as_str() => {
                self.say("", SaidKind::Info);
            }
            None => {}
        }
    }
}

/// Hands the worker's answer about a setting to the window, on the main thread.
pub(crate) fn hear(news: SettingsNews) {
    if let Some(main) = MAIN.with(|slot| slot.borrow().upgrade()) {
        main.settled(news);
    }
}

impl Main {
    /// The worker's answer about a setting. The window may be closed by now, so
    /// what there is to say then goes to the small one: that is where the person
    /// looks next.
    pub fn settled(&self, news: SettingsNews) {
        let store = &self.wiring.store;
        let file = store.path();
        let line = match news {
            SettingsNews::Look(saved) => i18n::look_not_saved(&saved, file),
            SettingsNews::Language { chosen, saved } => {
                self.chosen.borrow_mut().language = chosen;
                // The small window has been drawn in the language by now, so
                // every other word of the program follows here.
                (self.wiring.reword)();
                self.reword();
                i18n::language_not_saved(&saved, file)
            }
            SettingsNews::Assistants(saved) => {
                i18n::assistants_not_saved(store.load().assistants_allowed(), &saved, file)
            }
        };
        match (self.window(), line) {
            (Some(open), line) => open.settled(line),
            (None, Some(line)) => (self.wiring.say)(line),
            (None, None) => {}
        }
    }

    /// Shows the folder of the settings file in the file manager, where a person
    /// who has to repair or delete the file finds it.
    pub(super) fn open_settings_file(&self) {
        if let Some(folder) = self.wiring.store.path().and_then(Path::parent) {
            self.show_folder(folder);
        }
    }

    /// Says what went wrong, where the person is.
    pub(super) fn tell(&self, line: &str) {
        match self.window() {
            Some(open) => open.say(line, SaidKind::Bad),
            None => (self.wiring.say)(line.to_owned()),
        }
    }
}
