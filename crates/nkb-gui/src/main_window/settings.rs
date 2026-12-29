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

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use nkb_adapters::SettingsFile;
use nkb_adapters::i18n;
use nkb_adapters::page::{Changed, Step};
use nkb_adapters::query::KeyPress;
use nkb_adapters::settings_page::{
    Chosen, FileView, LookChoice, SettingsPage, Topic, language_lines, language_on,
};
use nkb_adapters::shortcuts_page::ChangedIn;
use nkb_adapters::system_folders::ShowError;
use nkb_adapters::theme::THEMES;
use nkb_app::ports::SettingsStore as _;
use slint::{ComponentHandle as _, ModelRc, SharedString, VecModel};

use super::pages::{Came, Listed, Shown, Side, head, look_at, mark, row};
use super::shortcuts::Shortcuts;
use super::{MAIN, Main, Open};
use crate::about;
use crate::dress::colours;
use crate::live::{Command, InUseNow, SettingsNews};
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
        changed_in: ChangedIn,
    ) -> Self {
        let settings = Self {
            page: RefCell::new(SettingsPage::new(Topic::default())),
            chosen,
            store,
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

/// Puts the keyboard on the first control of the topic.
fn to_first(window: &MainWindow) {
    window.global::<SettingsData<'_>>().set_wanted(true);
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
        Topic::Language => TopicShown::Language,
        Topic::Assistants => TopicShown::Assistants,
        Topic::About => TopicShown::About,
    }
}

impl Shown for Settings {
    fn draw(&self, window: &MainWindow, side: &Side, changed: Changed) {
        let page = self.page.borrow();
        let list = page.list();
        if changed.list {
            side.draw(
                window,
                Listed {
                    lines: &page.lines(),
                    query: list.query(),
                    found: list.found(),
                    nothing: "",
                },
            );
        }
        if changed.page {
            window.set_head(head(page.head()));
            window
                .global::<SettingsData<'_>>()
                .set_topic(topic_shown(page.topic()));
            self.shortcuts.draw(window);
            self.read_file(window);
        }
        if changed.anything() {
            mark(window, list.chosen_row(), list.cursor_row());
            self.mark_chosen(window);
        }
    }

    fn look_there(&self, window: &MainWindow) {
        look_at(window, self.page.borrow().list().at(), None);
    }

    fn in_list(&self, window: &MainWindow) -> bool {
        window.get_keys_free() && !window.global::<SettingsData<'_>>().get_wanted()
    }

    /// The window took the keyboard, and with it the arrows.
    fn to_list(&self) -> Changed {
        Changed::NOTHING
    }

    /// A person looks for a topic first - where they can see the list.
    fn start(&self, window: &MainWindow) {
        if window.get_one_column() {
            to_first(window);
        }
    }

    /// `nkb mcp allow` may have been run meanwhile, or the file mended.
    fn seen_again(&self, window: &MainWindow) {
        self.read_file(window);
    }

    /// None to type in, but a control has the keys, and a letter pressed there
    /// would change a list the person is not looking at.
    fn has_lines(&self) -> bool {
        true
    }

    fn press(&self, press: KeyPress<'_>) -> (bool, Changed) {
        self.page.borrow_mut().press(press)
    }

    fn wipe(&self) -> bool {
        self.page.borrow_mut().wipe()
    }

    fn step(&self, window: &MainWindow, step: Step) -> Changed {
        if !self.in_list(window) {
            if step == Step::Out {
                window.invoke_focus_keys();
            }
            return Changed::NOTHING;
        }
        let mut page = self.page.borrow_mut();
        if step == Step::In && page.list().at().is_some() {
            to_first(window);
            return Changed::NOTHING;
        }
        page.step(step)
    }

    /// Enter in the list goes to the topic. A control took it already.
    fn enter(&self, window: &MainWindow) -> Came {
        if !self.in_list(window) {
            return Came::Stayed(Changed::NOTHING);
        }
        let entered = self.page.borrow_mut().enter();
        Came::Stayed(entered.unwrap_or_else(|| {
            to_first(window);
            Changed::NOTHING
        }))
    }

    fn pick(&self, window: &MainWindow, row: usize) -> Changed {
        let changed = self.page.borrow_mut().pick(row);
        self.start(window);
        changed
    }

    /// The pack in use has nothing to do with a setting.
    fn told(&self, _: &InUseNow) -> Changed {
        Changed::NOTHING
    }
}

impl Open {
    pub(super) fn settings(&self) -> &Settings {
        self.settings.get_or_init(|| {
            Settings::on(
                &self.window,
                Rc::clone(&self.main.chosen),
                self.main.wiring.store.clone(),
                self.main.wiring.keys.changed_in(),
            )
        })
    }

    /// Goes to a topic, from wherever the window is.
    pub(super) fn show_topic(&self, topic: Topic) {
        let changed = self.settings().show(topic);
        if self.window.get_page() == Page::Settings {
            // The control of the topic before, if one had the keyboard, is gone.
            self.window.invoke_focus_keys();
            self.moved(changed);
        } else {
            self.show_page(Page::Settings);
        }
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

/// What the file manager answered for `folder`, from a thread of its own. A
/// folder that opened says nothing.
fn folder_shown(answer: Result<(), ShowError>, folder: PathBuf) {
    let Err(error) = answer else {
        return;
    };
    // Dropped when the event loop is gone, for the reason `live::show` gives.
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(main) = MAIN.with(|slot| slot.borrow().upgrade()) {
            main.tell(i18n::file_manager_failed(&error, &folder));
        }
    });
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
        let Some(folder) = self.wiring.store.path().and_then(Path::parent) else {
            return;
        };
        let named = folder.to_path_buf();
        self.wiring
            .system
            .show(folder, Box::new(move |answer| folder_shown(answer, named)));
    }

    /// Says what went wrong, where the person is.
    fn tell(&self, line: String) {
        match self.window() {
            Some(open) => open.say(&line, SaidKind::Bad),
            None => (self.wiring.say)(line),
        }
    }
}
