//! The Settings window on the main thread (`D225`): the language of the windows,
//! whether AI assistants may use the packs, and the way to what is set
//! elsewhere. Opened by the gear in the palette's header.
//!
//! # It stays open when the tester goes elsewhere
//!
//! It shows a command to type in a terminal, so it stays like the pack folders
//! window, and on top, so the command can be read while it is typed. It
//! remembers that the tester went elsewhere: closing it then hands the keyboard
//! to nobody.
//!
//! # What is decided where
//!
//! The words are `nkb-adapters::i18n`'s. Both choices are saved by the worker,
//! which owns the settings (`W4`: one writer), and the worker is where the
//! language changes (`live/settings.rs`). Whether assistants are allowed is read
//! from the FILE, at every opening, when the tester comes back and after every
//! answer: `nkb mcp allow` writes it as well, in a process of its own, and a
//! window that remembered its own answer would show a no while `nkb` says yes.
//!
//! # Another window from here
//!
//! The two buttons close this window first, and then open the other - as if it
//! had been opened from the palette. The keyboard goes back to the field under
//! test in between, so the other window remembers the field and not this one.
//! On macOS it could not hand the keyboard back otherwise: there the front
//! belongs to a program, not to a window.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};
use std::sync::mpsc::Sender;

use nkb_adapters::SettingsFile;
use nkb_adapters::i18n::{self, Environment, FileFault, PacksLabel, SettingsLabel, Startup};
use nkb_adapters::language::LANGUAGES;
use nkb_adapters::query::KeyPress;
use nkb_adapters::system_folders::ShowError;
use nkb_app::ports::{SettingsLoad, SettingsStore};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::callbacks::{on, on_frame_close, on_press, on_value};
use crate::focus::{window_handle, with_handle};
use crate::keyboard::{Keyboard, SystemKeyboard, build_before_the_loop, forget_held_modifiers};
use crate::live::{Command, SettingsNews};
use crate::on_request::{self, Later, Ready, Requested};
use crate::pack_folders::{FolderSystem, SystemFolders};
use crate::shortcut_list::{Key, key_of};
use crate::spoken::system_language;
use crate::{PickRow, SettingsWindow, rows};

thread_local! {
    /// The window of THIS thread - the main one - for the worker's answers to
    /// find, for the reason the pack folders window gives.
    static WINDOW: RefCell<Weak<SettingsView>> = const { RefCell::new(Weak::new()) };
}

/// Hands one answer of the worker to the window, on the main thread.
pub(crate) fn hear(news: SettingsNews) {
    if let Some(view) = WINDOW.with(|slot| slot.borrow().upgrade()) {
        view.heard(news);
    }
}

/// Runs `then` with the window on the main thread, from any thread. Dropped
/// when the event loop is gone, for the reason `live::show` gives.
fn on_the_window(then: impl FnOnce(&Rc<SettingsView>) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(view) = WINDOW.with(|slot| slot.borrow().upgrade()) {
            then(&view);
        }
    });
}

/// What the file manager answered for `folder`. It answers from a thread of its
/// own, and a folder that opened says nothing.
fn folder_shown(answer: Result<(), ShowError>, folder: PathBuf) {
    let Err(error) = answer else {
        return;
    };
    on_the_window(move |view| view.tell(Some(i18n::file_manager_failed(&error, &folder))));
}

/// What this window needs from the rest of the palette.
pub struct Wiring {
    pub commands: Sender<Command>,
    /// The settings file: where it is, and what it says of AI assistants.
    pub store: SettingsFile,
    /// The language the settings named at start, by its code - `None` for the
    /// one of the system.
    pub chosen: Option<String>,
    /// Says every word of the palette and of its other windows again.
    pub reword: Box<dyn Fn()>,
    pub open_shortcuts: Box<dyn Fn()>,
    pub open_folders: Box<dyn Fn()>,
}

/// The Settings window and what it shows while it is open.
pub struct SettingsView {
    window: SettingsWindow,
    open: Cell<bool>,
    /// The tester went to another window while this one stood open.
    away: Cell<bool>,
    /// The language in use, by its code, or `None` for the one of the system.
    chosen: RefCell<Option<String>>,
    /// The row of the languages the arrows stand on.
    selected: Cell<usize>,
    keyboard: Box<dyn Keyboard>,
    system: Box<dyn FolderSystem>,
    wiring: Wiring,
    /// What the last choice came to, when it did not do all it promised.
    note: RefCell<Option<String>>,
    /// Puts a line in the palette's message band.
    say: Box<dyn Fn(String)>,
}

impl SettingsView {
    /// The window, labelled and wired, not yet shown - and registered as the
    /// one the worker's answers find.
    #[must_use]
    pub fn new(
        window: SettingsWindow,
        keyboard: Box<dyn Keyboard>,
        system: Box<dyn FolderSystem>,
        wiring: Wiring,
        say: Box<dyn Fn(String)>,
    ) -> Rc<Self> {
        label(&window);
        let view = Rc::new(Self {
            window,
            open: Cell::new(false),
            away: Cell::new(false),
            chosen: RefCell::new(wiring.chosen.clone()),
            selected: Cell::new(0),
            keyboard,
            system,
            wiring,
            note: RefCell::new(None),
            say,
        });
        view.show();
        // After the rows, which are part of what the layout measures.
        build_before_the_loop(view.window.window());
        WINDOW.with(|slot| *slot.borrow_mut() = Rc::downgrade(&view));
        wire(&view);
        view
    }

    /// The window as the palette has it: made at its first opening, with the
    /// system's keyboard and file manager, and kept from then on.
    #[must_use]
    pub fn later(wiring: Wiring, say: Box<dyn Fn(String)>) -> Rc<Later<Self>> {
        Later::wired("the Settings window", wiring, say, |wiring, say| {
            Ok(Self::new(
                SettingsWindow::new()?,
                Box::new(SystemKeyboard::default()),
                Box::new(SystemFolders),
                wiring,
                say,
            ))
        })
    }

    /// Whether the window is open.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.open.get()
    }

    /// The window, for a test that reads what it shows.
    #[must_use]
    pub fn window(&self) -> &SettingsWindow {
        &self.window
    }

    /// Opens the window with the keyboard on the language in use, or brings it
    /// back as it stood.
    pub fn open(self: &Rc<Self>) {
        if !self.is_open() {
            // Before the window shows: afterwards the answer is the window.
            self.keyboard.remember();
            *self.note.borrow_mut() = None;
            self.away.set(false);
            self.selected.set(row_of(self.chosen.borrow().as_deref()));
        }
        self.show();
        // Never taller than the screen the palette stands on has room for
        // (`D190`).
        self.window
            .set_room(on_request::room_beside(self.window.window()));
        if let Err(error) = on_request::bring_up(self.window.window()) {
            self.open.set(false);
            (self.say)(i18n::startup_failure(
                Startup::WindowFailed,
                &error.to_string(),
            ));
            return;
        }
        self.open.set(true);
        self.window.invoke_focus_keys();
        with_handle(
            self,
            |view| view.window.window(),
            Self::is_open,
            Self::take_with,
        );
    }

    /// Hands the keyboard back - only when it is still here - and hides the
    /// window, in that order, for the reason `main_window` gives.
    pub fn close(&self) {
        if self.open.replace(false)
            && !self.away.get()
            && let Err(reason) = self.keyboard.give_back(window_handle(self.window.window()))
        {
            (self.say)(i18n::environment(Environment::FocusNotReturned, &reason));
        }
        let _ = self.window.hide();
    }

    /// Takes the keyboard for `handle`, and says so when the system keeps it
    /// elsewhere. Public so a test with no window handle to wait for reaches
    /// the same code.
    pub fn take_with(&self, handle: Option<u64>) {
        if let Err(reason) = self.keyboard.take(handle) {
            (self.say)(i18n::environment(
                Environment::SettingsFocusNotTaken,
                &reason,
            ));
        }
    }

    /// Draws the languages, the switch, the settings file as it is on the disk
    /// now, and the note.
    fn show(&self) {
        let found = self.wiring.store.load();
        let languages = language_rows(self.chosen.borrow().as_deref());
        if let Some(made) = rows::kept(&self.window.get_languages(), languages) {
            self.window.set_languages(made);
        }
        self.window
            .set_language_selected(i32::try_from(self.selected.get()).unwrap_or_default());
        self.window
            .set_assistants_selected(i32::from(found.assistants_allowed()));
        self.show_file(&found);
        let notes: Vec<SharedString> = self.note.borrow().iter().map(SharedString::from).collect();
        self.window.set_notes(ModelRc::new(VecModel::from(notes)));
    }

    /// Where the settings file is, what is wrong with it, and the button that
    /// shows it - once there is a file.
    fn show_file(&self, found: &SettingsLoad) {
        let path = self.wiring.store.path().map(i18n::shown_path);
        let fault = file_fault(&self.wiring.store, found);
        self.window.set_file_path(path.unwrap_or_default().into());
        self.window.set_file_fault(fault.is_some());
        self.window.set_file_state(fault.map_or_else(
            || i18n::settings_label(SettingsLabel::FileHolds).into(),
            SharedString::from,
        ));
        self.window.set_file_there(matches!(
            found,
            SettingsLoad::Read { .. } | SettingsLoad::Unusable(_)
        ));
    }

    /// Shows the folder of the settings file in the file manager, where a
    /// person who has to repair or delete the file finds it.
    fn open_file(&self) {
        let Some(folder) = self.wiring.store.path().and_then(Path::parent) else {
            return;
        };
        let named = folder.to_path_buf();
        self.system
            .show(folder, Box::new(move |answer| folder_shown(answer, named)));
    }

    /// Puts the sentence of the last click under the footer, in place of the
    /// one there, or takes that one away. A window closed before the answer came
    /// shows nothing, so the palette says it: that is where the tester looks
    /// next.
    fn tell(&self, line: Option<String>) {
        let shown = if self.is_open() {
            line
        } else {
            if let Some(line) = line {
                (self.say)(line);
            }
            None
        };
        *self.note.borrow_mut() = shown;
        self.show();
    }

    /// The worker's answer. The palette has been drawn in the language by now,
    /// so every other word of the program follows here.
    pub fn heard(&self, news: SettingsNews) {
        let store = &self.wiring.store;
        let found = store.load();
        let file = if !self.is_open() {
            // Said in the palette, which shows no path of its own.
            FileFault::Said(store.path())
        } else if file_fault(store, &found).is_some() {
            FileFault::ShownAbove
        } else {
            FileFault::Said(file_name(store))
        };
        let note = match news {
            SettingsNews::Language { chosen, saved } => {
                *self.chosen.borrow_mut() = chosen;
                label(&self.window);
                (self.wiring.reword)();
                i18n::language_not_saved(&saved, file)
            }
            SettingsNews::Assistants(saved) => {
                i18n::assistants_not_saved(found.assistants_allowed(), &saved, file)
            }
        };
        self.tell(note);
    }

    /// Asks the worker for the language on `row`.
    fn choose(&self, row: usize) {
        let Some(chosen) = language_on(row) else {
            return;
        };
        self.selected.set(row);
        self.show();
        self.ask(Command::Language(chosen));
    }

    /// A worker that is gone is a palette already closing - nobody is left to
    /// ask.
    fn ask(&self, command: Command) {
        let _ = self.wiring.commands.send(command);
    }

    /// One row up or down, and no further than the ends.
    fn move_by(&self, step: isize) {
        let last = LANGUAGES.len();
        self.selected
            .set(self.selected.get().saturating_add_signed(step).min(last));
        self.show();
    }

    /// Esc closes. The arrows and Enter are for the languages, unless the
    /// keyboard is on the switch, which answers the keys it knows itself.
    fn press(&self, press: &KeyPress<'_>) -> bool {
        const SPACE: &str = " ";
        let key = key_of(press.text);
        if key == Key::Escape {
            self.close();
            return true;
        }
        if self.window.get_switch_has_focus() {
            return self.press_on_the_switch(press.text);
        }
        match key {
            Key::Up => self.move_by(-1),
            Key::Down => self.move_by(1),
            Key::Enter => self.choose(self.selected.get()),
            Key::Other if press.text == SPACE => self.choose(self.selected.get()),
            _ => return false,
        }
        true
    }

    /// Left and Right move between Off and On.
    fn press_on_the_switch(&self, text: &str) -> bool {
        use slint::platform::Key as Named;
        let is = |key: Named| text == SharedString::from(key).as_str();
        let allowed = if is(Named::LeftArrow) {
            false
        } else if is(Named::RightArrow) {
            true
        } else {
            return false;
        };
        if self.window.get_assistants_selected() != i32::from(allowed) {
            self.ask(Command::Assistants(allowed));
        }
        true
    }

    /// Closes this window and opens another (the module header).
    fn go_to(&self, open: &dyn Fn()) {
        self.close();
        open();
    }
}

/// The callbacks of the window.
fn wire(view: &Rc<SettingsView>) {
    // On Linux its frame comes after its first showing (`on_request`).
    #[cfg(target_os = "linux")]
    on_request::keep_room_beside(
        view.window.window(),
        on_value(view, |view, room| view.window.set_room(room)),
    );
    let window = &view.window;
    window.on_pressed(on_press(view, |view, press| view.press(&press)));
    window.on_language_clicked(on_value(view, |view, row| {
        if let Ok(row) = usize::try_from(row) {
            view.choose(row);
        }
    }));
    window.on_assistants_chosen(on_value(view, |view, way| {
        view.ask(Command::Assistants(way == 1));
    }));
    window.on_shortcuts_clicked(on(view, |view| view.go_to(&view.wiring.open_shortcuts)));
    window.on_folders_clicked(on(view, |view| view.go_to(&view.wiring.open_folders)));
    window.on_open_file_clicked(on(view, |view| view.open_file()));
    window.on_close_clicked(on(view, |view| view.close()));
    window.on_deactivated(on(view, |view| view.away.set(true)));
    window.on_activated(on(view, |view| {
        view.away.set(false);
        forget_held_modifiers(view.window.window());
        // The tester may have run `nkb mcp allow` meanwhile.
        view.show();
    }));
    window
        .window()
        .on_close_requested(on_frame_close(view, |view| view.close()));
}

/// The language on a row: the first is no choice, the others the languages in
/// the order they are listed. `None` for a row there is not.
fn language_on(row: usize) -> Option<Option<String>> {
    match row.checked_sub(1) {
        None => Some(None),
        Some(at) => LANGUAGES
            .get(at)
            .map(|language| Some(language.code.to_owned())),
    }
}

/// The row of the language `chosen`.
fn row_of(chosen: Option<&str>) -> usize {
    chosen
        .and_then(|code| LANGUAGES.iter().position(|language| language.code == code))
        .map_or(0, |at| at + 1)
}

/// The languages as the window lists them: the one of the system, named at the
/// end of its row, and then each in its own words, so a person finds theirs in
/// a program that speaks another one.
fn language_rows(chosen: Option<&str>) -> Vec<PickRow> {
    let in_use = row_of(chosen);
    let system = PickRow {
        title: i18n::settings_label(SettingsLabel::SystemLanguage).into(),
        detail: system_language().own_name.into(),
        ..PickRow::default()
    };
    let own = LANGUAGES.iter().map(|language| PickRow {
        title: language.own_name.into(),
        single_line: true,
        ..PickRow::default()
    });
    std::iter::once(system)
        .chain(own)
        .enumerate()
        .map(|(row, drawn)| PickRow {
            enabled: true,
            current: row == in_use,
            ..drawn
        })
        .collect()
}

/// The settings file by its name alone, for a sentence: the window shows the
/// whole path in its own line, and a path twice in one window hides the reason
/// that stands after it.
fn file_name(store: &SettingsFile) -> Option<&Path> {
    store.path().and_then(Path::file_name).map(Path::new)
}

/// What is wrong with the settings file, or nothing.
fn file_fault(store: &SettingsFile, found: &SettingsLoad) -> Option<String> {
    let name = file_name(store).map(i18n::shown_path).unwrap_or_default();
    i18n::settings_file_fault(found, &name)
}

/// Every word that changes only with the language.
fn label(window: &SettingsWindow) {
    let words = |label| SharedString::from(i18n::settings_label(label));
    window.set_window_title(words(SettingsLabel::Title));
    window.set_heading(words(SettingsLabel::Heading));
    window.set_language_heading(words(SettingsLabel::Language));
    window.set_current_label(i18n::packs_label(PacksLabel::InUse).into());
    window.set_language_scope(words(SettingsLabel::LanguageScope));
    window.set_assistants_heading(words(SettingsLabel::Assistants));
    window.set_assistants_ways(ModelRc::new(VecModel::from(vec![
        words(SettingsLabel::Off),
        words(SettingsLabel::On),
    ])));
    window.set_assistants_scope(words(SettingsLabel::AssistantsScope));
    window.set_connect_label(words(SettingsLabel::Connect));
    window.set_connect_command(i18n::connect_command().into());
    window.set_elsewhere_heading(words(SettingsLabel::Elsewhere));
    window.set_shortcuts_label(words(SettingsLabel::Shortcuts));
    window.set_shortcuts_action(words(SettingsLabel::ShortcutsAction));
    window.set_folders_label(words(SettingsLabel::Folders));
    window.set_folders_action(words(SettingsLabel::FoldersAction));
    window.set_file_heading(words(SettingsLabel::File));
    window.set_open_file_label(words(SettingsLabel::OpenFile));
    window.set_open_file_action(words(SettingsLabel::OpenFileAction));
    window.set_close_label(words(SettingsLabel::Close));
    window.set_close_action(words(SettingsLabel::CloseAction));
}

impl on_request::InTheWay for SettingsView {
    /// It stays when the tester goes elsewhere (the module header): it holds
    /// the keyboard only while they are still here.
    fn at_a_send(&self) -> on_request::AtASend {
        if !self.open.get() {
            on_request::AtASend::Closed
        } else if self.away.get() {
            on_request::AtASend::Away
        } else {
            on_request::AtASend::Holds
        }
    }
    fn stand_aside(&self) -> bool {
        Self::close(self);
        self.keyboard.remembers_a_field()
    }
}

impl Requested for SettingsView {
    fn open(self: &Rc<Self>) {
        Self::open(self);
    }
    fn close(&self) {
        Self::close(self);
    }
    fn reword(&self) {
        label(&self.window);
        self.show();
    }
    fn when_ready(self: &Rc<Self>, then: Ready) {
        on_request::when_backed(self, |view| view.window.window(), then);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_row_is_one_language_and_each_language_one_row() {
        assert_eq!(language_on(0), Some(None));
        assert_eq!(row_of(None), 0);
        for (at, language) in LANGUAGES.iter().enumerate() {
            let code = Some(language.code.to_owned());
            assert_eq!(language_on(at + 1), Some(code));
            assert_eq!(row_of(Some(language.code)), at + 1);
        }
        assert_eq!(language_on(LANGUAGES.len() + 1), None);
        // A language of a newer version, in a file it wrote.
        assert_eq!(row_of(Some("xx")), 0);
    }

    #[test]
    fn the_list_marks_the_one_in_use_and_names_the_language_of_the_system() {
        for chosen in [None, Some("en"), Some("pl")] {
            let rows = language_rows(chosen);
            assert_eq!(rows.len(), LANGUAGES.len() + 1);
            let in_use: Vec<usize> = (0..rows.len()).filter(|row| rows[*row].current).collect();
            assert_eq!(in_use, [row_of(chosen)], "{chosen:?}");
            assert_eq!(rows[0].detail, system_language().own_name);
            assert!(rows.iter().all(|row| row.enabled));
        }
    }
}
