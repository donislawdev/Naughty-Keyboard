//! The page of the shortcuts on the main window (`D228`): what `shortcuts_page`
//! decided, moved into what the view draws, and what a click and a key press ask
//! the worker for.
//!
//! # The shortcuts are paused only while a new one is waited for
//!
//! A registered shortcut reaches no window at all, this one included, and one
//! pressed here would type a value. So a click first asks the worker to give
//! them back, and the new keys are waited for once it has (`D235`). They are not
//! paused for as long as the page is open: a person who reads it and goes back
//! to the field under test would find that nothing answers.
//!
//! # They are taken again once the keys are up
//!
//! The new shortcut is held down at the moment it is chosen. Registered then, it
//! would fire at the next repeat of the key and type a value nobody asked for.
//! So the window looks until the keys are up, and no longer than [`MOST_LOOKS`]:
//! a release that went to another window is never seen here.
//!
//! Whatever ends the wait - a new shortcut, Esc, another page, another window,
//! the closing of this one - ends in [`Open::take_back`], and the worker computes
//! again what is to be held.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use nkb_adapters::i18n::{self, Environment};
use nkb_adapters::settings_page::Topic;
use nkb_adapters::shortcuts_page::{
    ChangedIn, NewKey, Pressed, ShortcutRow, ShortcutsPage, Told, Weight, all_restored, told_late,
};
use nkb_adapters::{ChordHeld, default_bindings, layout_character};
use slint::platform::Key;
use slint::{ComponentHandle as _, ModelRc, SharedString, Timer, TimerMode, VecModel};

use super::{MAIN, Main, Open};
use crate::callbacks::on;
use crate::focus::window_handle;
use crate::keyboard::MODIFIERS;
use crate::live::{Command, ShortcutsNews, wired};
use crate::look::{MainWindow, Page, SaidKind, SettingsData, ShortcutLine};
use crate::rows::put;
use crate::window_keys::SystemKeys;

/// How often the window looks whether the keys of a new shortcut are up.
const LOOK: Duration = Duration::from_millis(50);

/// How many times it looks: two seconds, longer than anybody holds a shortcut
/// they have just chosen.
const MOST_LOOKS: u32 = 40;

/// The page, and what is under way on it.
pub struct Shortcuts {
    page: RefCell<ShortcutsPage>,
    lines: Rc<VecModel<ShortcutLine>>,
    /// The program's own shortcuts were given back for this page, and have not
    /// been asked for again.
    paused: Cell<bool>,
    /// Looks whether the keys are up.
    release: Timer,
    looks: Cell<u32>,
    /// The menu of the window opens on no key any more (`D91`).
    menu_shut: Cell<bool>,
}

impl Shortcuts {
    /// Gives the window its rows, with nothing known of the shortcuts yet.
    #[must_use]
    pub fn on(window: &MainWindow, changed_in: ChangedIn) -> Self {
        let page = ShortcutsPage::new(default_bindings(), changed_in, wired, layout_character);
        Self::with(window, page)
    }

    /// The same for a page made elsewhere - for the pictures of it.
    #[must_use]
    pub fn with(window: &MainWindow, page: ShortcutsPage) -> Self {
        let lines = Rc::default();
        (window.global::<SettingsData<'_>>()).set_shortcuts(ModelRc::from(Rc::clone(&lines)));
        Self {
            page: RefCell::new(page),
            lines,
            paused: Cell::new(false),
            release: Timer::default(),
            looks: Cell::new(0),
            menu_shut: Cell::new(false),
        }
    }

    pub fn draw(&self, window: &MainWindow) {
        let page = self.page.borrow();
        put(&self.lines, page.rows().into_iter().map(line).collect());
        let data = window.global::<SettingsData<'_>>();
        data.set_shortcuts_intro(page.intro().into());
        data.set_shortcuts_standing(page.standing().into());
        data.set_shortcuts_here(page.can_change());
        data.set_shortcuts_changed(page.changed());
    }
}

fn line(row: ShortcutRow) -> ShortcutLine {
    ShortcutLine {
        group: row.group.into(),
        group_about: row.group_about.into(),
        name: row.name.into(),
        keys: row.keys.into(),
        change: row.change.into(),
        note: row.note.into(),
        kind: match row.weight {
            Weight::Plain => SaidKind::Info,
            Weight::Warn => SaidKind::Warn,
            Weight::Bad => SaidKind::Bad,
        },
        waits: row.waits,
        restore: row.restore.into(),
    }
}

/// What a press is while a new shortcut is waited for. Compared with the
/// toolkit's own names for the keys, so a key it renames does not go quiet.
fn new_key(text: &str) -> NewKey {
    let is = |key: Key| text == SharedString::from(key).as_str();
    if is(Key::Escape) {
        NewKey::Escape
    } else if MODIFIERS.iter().any(|key| is(*key)) {
        NewKey::Modifier
    } else {
        NewKey::Other
    }
}

impl Open {
    fn shortcuts(&self) -> &Shortcuts {
        self.settings().shortcuts()
    }

    fn keys(&self) -> &dyn SystemKeys {
        self.main.wiring.keys.as_ref()
    }

    /// A click on the shortcut of a row: the new keys are waited for once the
    /// worker has given the program's own shortcuts back.
    pub(super) fn change_shortcut(&self, row: i32) {
        let shortcuts = self.shortcuts();
        let begun = usize::try_from(row).is_ok_and(|row| shortcuts.page.borrow_mut().begin(row));
        if !begun {
            return;
        }
        shortcuts.release.stop();
        // What was said of the shortcut before is read by now.
        self.say("", SaidKind::Info);
        // Here, on the main thread, for the change that follows: the worker answers
        // whether the keys type a character from them.
        nkb_adapters::refresh_layouts();
        self.keep_menu_shut();
        shortcuts.paused.set(true);
        self.ask_here(Some(Command::Pause));
        shortcuts.draw(&self.window);
    }

    /// `Alt+Space` is a shortcut like any other here.
    fn keep_menu_shut(&self) {
        if self.shortcuts().menu_shut.replace(true) {
            return;
        }
        let window = window_handle(self.window.window());
        if let Err(reason) = self.keys().keep_menu_shut(window) {
            let line = i18n::environment(Environment::ShortcutsMenuOpen, &reason);
            self.say(&line, SaidKind::Warn);
        }
    }

    /// A key press while a new shortcut is waited for.
    pub(super) fn press_new(self: &Rc<Self>, text: &str) {
        let shortcuts = self.shortcuts();
        let pressed =
            (shortcuts.page.borrow_mut()).press(new_key(text), &|| self.keys().chord_held());
        match pressed {
            Pressed::Waits => {}
            Pressed::Stopped => self.take_back(),
            Pressed::Chosen { action, chord } => {
                self.ask_here(Some(Command::Shortcut {
                    action,
                    chord: Some(chord),
                }));
                self.take_back_once_up();
            }
        }
        shortcuts.draw(&self.window);
    }

    /// The person is somewhere else now, so no new shortcut is waited for. The
    /// answer says whether one was.
    pub(super) fn stop_waiting(&self) -> bool {
        let Some(settings) = self.settings.get() else {
            return false;
        };
        let shortcuts = settings.shortcuts();
        if !shortcuts.page.borrow().waits() {
            return false;
        }
        shortcuts.page.borrow_mut().stop();
        shortcuts.draw(&self.window);
        self.take_back();
        true
    }

    /// Another part of the window is shown now, or another topic: how the
    /// shortcuts stand is asked when it is theirs.
    pub(super) fn ask_for_shortcuts(&self) {
        if self.window.get_page() == Page::Settings && self.settings().topic() == Topic::Shortcuts {
            self.ask_here(Some(Command::Shortcuts));
        } else {
            self.stop_waiting();
        }
    }

    /// The default back for the shortcut of a row.
    pub(super) fn restore_shortcut(&self, row: i32) {
        self.stop_waiting();
        let shortcuts = self.shortcuts();
        let action =
            (usize::try_from(row).ok()).and_then(|row| shortcuts.page.borrow_mut().restore(row));
        self.ask_here(action.map(|action| Command::Shortcut {
            action,
            chord: None,
        }));
        shortcuts.draw(&self.window);
    }

    /// The default back for every shortcut.
    pub(super) fn restore_shortcuts(&self) {
        self.stop_waiting();
        let shortcuts = self.shortcuts();
        let asks = shortcuts.page.borrow_mut().restore_all();
        self.ask_here(asks.then_some(Command::DefaultShortcuts));
        shortcuts.draw(&self.window);
    }

    /// The worker takes the program's shortcuts again, once the keys that are
    /// down now are up.
    fn take_back_once_up(self: &Rc<Self>) {
        let shortcuts = self.shortcuts();
        if !shortcuts.paused.get() {
            return;
        }
        if !self.keys_down() {
            self.take_back();
            return;
        }
        shortcuts.looks.set(0);
        shortcuts.release.start(
            TimerMode::Repeated,
            LOOK,
            on(self, |open| {
                let looks = &open.shortcuts().looks;
                looks.set(looks.get() + 1);
                if looks.get() >= MOST_LOOKS || !open.keys_down() {
                    open.take_back();
                }
            }),
        );
    }

    fn keys_down(&self) -> bool {
        matches!(
            self.keys().chord_held(),
            ChordHeld::Chord(_) | ChordHeld::SeveralKeys
        )
    }

    /// The worker takes the program's shortcuts again now, if they were given
    /// back for this page, and says how each fared.
    pub(super) fn take_back(&self) {
        let Some(settings) = self.settings.get() else {
            return;
        };
        let shortcuts = settings.shortcuts();
        shortcuts.release.stop();
        if shortcuts.paused.replace(false) {
            self.ask_here(Some(Command::Resume));
            self.ask_here(Some(Command::Shortcuts));
        }
    }

    /// One answer of the worker about the shortcuts.
    fn heard_of_shortcuts(&self, news: ShortcutsNews) {
        let shortcuts = self.shortcuts();
        let mut page = shortcuts.page.borrow_mut();
        let changed = matches!(
            news,
            ShortcutsNews::Changed { .. } | ShortcutsNews::Defaults { .. }
        );
        let told = match news {
            ShortcutsNews::GivenBack(now) => {
                page.given_back(now);
                None
            }
            ShortcutsNews::Stand(now) => {
                page.stands(now);
                None
            }
            ShortcutsNews::Desktop(now) => {
                page.given(now);
                None
            }
            ShortcutsNews::Changed {
                action,
                change,
                not_saved,
            } => page.answered(action, &change, not_saved),
            ShortcutsNews::Defaults { not_saved } => Some(all_restored(not_saved)),
        };
        drop(page);
        if let Some(Told { said, whole }) = told {
            let kind = if whole {
                SaidKind::Good
            } else {
                SaidKind::Warn
            };
            self.say(&said, kind);
        }
        // How a changed one fared is known once it is registered. While they are
        // paused, that is asked when they are taken again.
        if changed && !shortcuts.paused.get() {
            self.ask_here(Some(Command::Shortcuts));
        }
        shortcuts.draw(&self.window);
    }
}

/// Hands the worker's answer about the shortcuts to the window, on the main
/// thread.
pub(crate) fn hear(news: ShortcutsNews) {
    if let Some(main) = MAIN.with(|slot| slot.borrow().upgrade()) {
        main.heard_of_shortcuts(news);
    }
}

impl Main {
    /// One answer of the worker about the shortcuts. The page may be gone by now,
    /// and what a change came to is news all the same: the small window says it,
    /// because that is where the person looks next.
    pub fn heard_of_shortcuts(&self, news: ShortcutsNews) {
        if let Some(open) = self.window().filter(|open| open.settings.get().is_some()) {
            open.heard_of_shortcuts(news);
            return;
        }
        let lines = match news {
            ShortcutsNews::Changed {
                action,
                change,
                not_saved,
            } => told_late(default_bindings(), action, &change, not_saved),
            ShortcutsNews::Defaults { not_saved } => vec![all_restored(not_saved).said],
            ShortcutsNews::GivenBack(_) | ShortcutsNews::Stand(_) | ShortcutsNews::Desktop(_) => {
                Vec::new()
            }
        };
        for line in lines {
            (self.wiring.say)(line);
        }
    }
}
