//! Remembering the palette's settings between runs, and saying so when it
//! cannot.
//!
//! # Why this is a use case and not three lines in the palette
//!
//! `architektura.md` 6.4 puts the decision here: a machine where nothing can
//! be written is a STATE, the tool says so once and keeps working. Three
//! rules follow, and each is easy to lose in a window's event handler:
//!
//! - after a load that could not be used, nothing is saved - not "tried and
//!   failed", NOT ATTEMPTED - because the file on disk is the tester's and a
//!   save would replace it with a file holding only what this version
//!   understands (document `15` section 10).
//! - a failure is said once per kind, not once per press: a palette that
//!   repeats "could not save" on every collapse teaches the tester to stop
//!   reading its messages.
//! - a change that changes nothing is not written, so the file keeps the
//!   tester's own bytes until the tester actually changes something.
//!
//! # The pack the palette opens on
//!
//! In the order a tester would expect: the pack asked for now, then the one
//! remembered, then the default. Only a pack asked for is remembered (`D84`).
//! A remembered pack that cannot be opened today gives way to the default for
//! THIS run and stays remembered: a team folder that is offline for an hour
//! must not erase the choice the tester made last week.

use std::mem::{Discriminant, discriminant};

use nkb_core::hotkeys::{Bindings, HotkeyAction, HotkeyChord, Refused, Risky};
use nkb_core::identity::ValueKey;
use nkb_core::screens::{Layout, Point};
use nkb_core::support::Support;

use crate::advance_sequence::ChooseError;
use crate::ports::{
    POSITIONS_KEPT, RECENT_KEPT, SaveError, SettingChange, Settings, SettingsLoad, SettingsNote,
    SettingsStore, SettingsUnusable,
};

mod shortcut;
mod support;

pub use shortcut::{Considered, ShortcutChange};

/// Something about the settings worth telling the tester.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsMessage {
    /// There is no place for settings, so nothing will be remembered.
    Nowhere { missing: String },
    /// A file is there and cannot be used: the palette starts from the
    /// defaults and saves nothing over it.
    Unusable(SettingsUnusable),
    /// Something in a readable file was not used.
    Note(SettingsNote),
    /// A change was not saved. Said the first time each kind happens.
    NotSaved(SaveError),
    /// The remembered pack could not be opened, so the palette opened another
    /// one - and the remembered one stays remembered.
    RememberedPackUnavailable { remembered: String, opened: String },
    /// A shortcut the tester wrote reads, and still cannot be used - the
    /// action keeps its default. Why is in the refusal.
    ShortcutNotUsed(Refused),
    /// A shortcut the tester wrote is in use and takes a key or a character
    /// from every application while the palette runs (`D189`). Said at every
    /// start, because the file may be one the tester never saw this said about.
    ShortcutRisky(Risky),
    /// The place remembered for this layout of screens is off every one of
    /// them, so the system placed the palette (UX7).
    PositionOffScreen { at: Point },
}

/// What came of a choice made in a window or by a command, which waits for the
/// answer (`D175`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeSaved {
    /// Written to the settings file, or already so there.
    Saved,
    /// In effect for this run and not written: `None` when nothing is saved in
    /// this run at all - no place for settings, or a file that cannot be used,
    /// which was said at start - and the store's own error otherwise.
    NotSaved(Option<SaveError>),
}

/// What opening a pack had to say, in the order it happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Opening {
    /// This pack was tried and could not be chosen.
    CouldNotChoose { pack: String, error: ChooseError },
    /// Something about the settings.
    Settings(SettingsMessage),
}

/// Which pack the palette opened, and what was said on the way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opened {
    /// The pack tried last. When nothing could be chosen it is still the name
    /// the tester has to hear, because it is the one the messages are about.
    pub pack: String,
    pub notes: Vec<Opening>,
}

/// Whether saves are attempted at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Keeping {
    Saving,
    /// The load already said why nothing is saved - no place, or a file that
    /// cannot be used - so no save is attempted and nothing more is said.
    NotSaving,
}

/// The settings for one run of the palette.
#[derive(Debug, Clone)]
pub struct KeptSettings {
    /// What is in effect now: what was read, with every change of this run on
    /// top, saved or not.
    settings: Settings,
    keeping: Keeping,
    /// The kinds of save failure already said, so each is said once. Emptied
    /// by a save that works, because a failure that comes back after a
    /// recovery is news again.
    said: Vec<Discriminant<SaveError>>,
}

impl KeptSettings {
    /// Reads the settings, and what the tester has to hear about them.
    #[must_use]
    pub fn open(store: &dyn SettingsStore) -> (Self, Vec<SettingsMessage>) {
        let (settings, keeping, messages) = match store.load() {
            SettingsLoad::Absent => (Settings::default(), Keeping::Saving, Vec::new()),
            SettingsLoad::Read { settings, notes } => (
                settings,
                Keeping::Saving,
                notes.into_iter().map(SettingsMessage::Note).collect(),
            ),
            SettingsLoad::Unusable(why) => (
                Settings::default(),
                Keeping::NotSaving,
                vec![SettingsMessage::Unusable(why)],
            ),
            SettingsLoad::Nowhere { missing } => (
                Settings::default(),
                Keeping::NotSaving,
                vec![SettingsMessage::Nowhere { missing }],
            ),
        };
        (
            Self {
                settings,
                keeping,
                said: Vec::new(),
            },
            messages,
        )
    }

    /// What is in effect now.
    #[must_use]
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Whether the program starts on its start page (`ux-spec.md` 5.1): the tester
    /// has not left it before, AND leaving it can be remembered. A file that cannot
    /// be used, or no place for one, belongs to a tester who already has a
    /// settings file or to a machine that keeps nothing - and there the
    /// page would open on every run.
    #[must_use]
    pub fn welcome_due(&self) -> bool {
        self.keeping == Keeping::Saving && self.settings.welcome_done != Some(true)
    }

    /// The shortcuts for this run: `defaults` with the tester's own on top,
    /// a message for each one that could not be used, and one for each one in
    /// use that takes a key or a character from every application (`D189`).
    ///
    /// Asked once, at start: the file is not read again while the palette
    /// runs (`settings-format.md` 8), so the answer holds for the whole run.
    /// `types` is the system's answer to which character a `Ctrl+Alt` chord
    /// types as `AltGr` - see [`Bindings::risk`], which decides when to ask.
    #[must_use]
    pub fn bindings(
        &self,
        defaults: Bindings,
        types: &dyn Fn(HotkeyChord) -> Option<char>,
    ) -> (Bindings, Vec<SettingsMessage>) {
        let (bindings, refused) = defaults.with(&self.settings.shortcuts);
        let messages = bindings
            .risky(types)
            .into_iter()
            .map(SettingsMessage::ShortcutRisky)
            .chain(refused.into_iter().map(SettingsMessage::ShortcutNotUsed))
            .collect();
        (bindings, messages)
    }

    /// Remembers one change - in effect at once, saved when it can be.
    ///
    /// Returns a message only for a failure of a kind not said before.
    pub fn keep(
        &mut self,
        store: &dyn SettingsStore,
        change: SettingChange,
    ) -> Option<SettingsMessage> {
        if self.holds(&change) {
            return None;
        }
        let saved = match self.keeping {
            Keeping::NotSaving => Ok(()),
            Keeping::Saving => store.save(&change),
        };
        // In effect for this run whether or not it reached the disk: the
        // tester collapsed the palette, and it stays collapsed.
        self.apply(change);
        match saved {
            Ok(()) => {
                self.said.clear();
                None
            }
            Err(error) => {
                let kind = discriminant(&error);
                if self.said.contains(&kind) {
                    None
                } else {
                    self.said.push(kind);
                    Some(SettingsMessage::NotSaved(error))
                }
            }
        }
    }

    /// Opens the pack the palette starts on, through `choose`.
    ///
    /// `asked` is the pack named on the command line, if any. It is remembered
    /// when it opens. The remembered pack is tried next, and the default last -
    /// and a default reached only because the remembered pack failed is NOT
    /// remembered (the module comment says why).
    pub fn open_pack(
        &mut self,
        store: &dyn SettingsStore,
        asked: Option<&str>,
        default: &str,
        choose: &mut dyn FnMut(&str) -> Result<(), ChooseError>,
    ) -> Opened {
        let mut notes = Vec::new();
        if let Some(pack) = asked {
            match choose(pack) {
                Ok(()) => {
                    if let Some(message) = self.keep(store, SettingChange::Pack(pack.to_owned())) {
                        notes.push(Opening::Settings(message));
                    }
                }
                Err(error) => notes.push(Opening::CouldNotChoose {
                    pack: pack.to_owned(),
                    error,
                }),
            }
            return Opened {
                pack: pack.to_owned(),
                notes,
            };
        }

        if let Some(remembered) = self.settings.pack.clone() {
            match choose(&remembered) {
                Ok(()) => {
                    return Opened {
                        pack: remembered,
                        notes,
                    };
                }
                Err(error) => notes.push(Opening::CouldNotChoose {
                    pack: remembered.clone(),
                    error,
                }),
            }
            if remembered == default {
                // The default IS what failed. Trying it again would say the
                // same thing twice and change nothing.
                return Opened {
                    pack: remembered,
                    notes,
                };
            }
            match choose(default) {
                Ok(()) => notes.push(Opening::Settings(
                    SettingsMessage::RememberedPackUnavailable {
                        remembered,
                        opened: default.to_owned(),
                    },
                )),
                Err(error) => notes.push(Opening::CouldNotChoose {
                    pack: default.to_owned(),
                    error,
                }),
            }
            return Opened {
                pack: default.to_owned(),
                notes,
            };
        }

        if let Err(error) = choose(default) {
            notes.push(Opening::CouldNotChoose {
                pack: default.to_owned(),
                error,
            });
        }
        Opened {
            pack: default.to_owned(),
            notes,
        }
    }

    /// Remembers a choice the person has just made in a window or by a command,
    /// and says what came of it. In effect for this run whether or not it
    /// reached the disk, as every change is.
    ///
    /// Unlike [`Self::keep`] it answers every time: the person is looking at
    /// the window, and a failure said once before must not read as a save the
    /// second time.
    ///
    /// 🔴 The consent for assistants is the one change that is in effect only
    /// when it was saved: `nkb` reads it from the file, in a process of its own,
    /// so a window that showed it on after a failed save would be wrong - and
    /// one that showed it off would be worse (`D226`).
    pub fn save_now(&mut self, store: &dyn SettingsStore, change: SettingChange) -> ChangeSaved {
        let saved = match self.keeping {
            Keeping::NotSaving => Err(None),
            Keeping::Saving => store.save(&change).map_err(Some),
        };
        if saved.is_ok() || !matches!(change, SettingChange::Assistants(_)) {
            self.apply(change);
        }
        match saved {
            Ok(()) => {
                self.said.clear();
                ChangeSaved::Saved
            }
            Err(why) => ChangeSaved::NotSaved(why),
        }
    }

    /// Whether this change is already in effect, so saving it changes nothing.
    ///
    /// Compared with what is IN EFFECT, not with a default: a setting the file
    /// does not hold is not the same as one set to its default value, and
    /// only the caller knows the default.
    ///
    /// A shortcut is never "already in effect" here. The settings hold only
    /// the shortcuts that READ, so a key the file holds and nobody can read -
    /// the very key a restore is meant to clear - is invisible from here. The
    /// store answers instead: it writes nothing when the key is already so.
    fn holds(&self, change: &SettingChange) -> bool {
        match change {
            SettingChange::Pack(pack) => self.settings.pack.as_deref() == Some(pack.as_str()),
            SettingChange::Compact(compact) => self.settings.compact == Some(*compact),
            SettingChange::Clearing(clearing) => self.settings.clearing == Some(*clearing),
            SettingChange::ShortcutList(open) => self.settings.shortcut_list == Some(*open),
            SettingChange::Shortcut { .. } | SettingChange::DefaultShortcuts => false,
            // The same place, and already the most recent - the store moves a
            // layout to the end when it is used again, so the oldest one is
            // the first to go.
            SettingChange::Position { layout, at } => {
                self.settings.positions.last() == Some(&(layout.clone(), *at))
            }
            SettingChange::WelcomeDone => self.settings.welcome_done == Some(true),
            SettingChange::Recent(recent) => self.settings.recent == *recent,
            SettingChange::Theme(theme) => self.settings.theme.as_deref() == Some(theme.as_str()),
            SettingChange::TextSize(size) => self.settings.text_size == Some(*size),
            SettingChange::WindowSize(size) => self.settings.window_size == Some(*size),
            SettingChange::SidebarCollapsed(collapsed) => {
                self.settings.sidebar_collapsed == Some(*collapsed)
            }
            // Never "already in effect", for the shortcut's reason: a value the
            // file holds and that could not be read is not in the settings, and
            // stopping the team folder is meant to clear it. The store writes
            // nothing when the key is already so. The language and the consent
            // for assistants can be unreadable in the same way.
            SettingChange::TeamFolder(_)
            | SettingChange::Language(_)
            | SettingChange::Assistants(_) => false,
            // Every run is one more, until there is nothing left to count for.
            SettingChange::Used(_) | SettingChange::SupportAsked => {
                self.settings.support == Some(Support::Asked)
            }
        }
    }

    fn apply(&mut self, change: SettingChange) {
        match change {
            SettingChange::Pack(pack) => self.settings.pack = Some(pack),
            SettingChange::Compact(compact) => self.settings.compact = Some(compact),
            SettingChange::Clearing(clearing) => self.settings.clearing = Some(clearing),
            SettingChange::ShortcutList(open) => self.settings.shortcut_list = Some(open),
            SettingChange::Shortcut { action, chord } => {
                wish(&mut self.settings.shortcuts, action, chord);
            }
            SettingChange::DefaultShortcuts => self.settings.shortcuts.clear(),
            SettingChange::Position { layout, at } => {
                let positions = &mut self.settings.positions;
                positions.retain(|(held, _)| *held != layout);
                positions.push((layout, at));
                let over = positions.len().saturating_sub(POSITIONS_KEPT);
                positions.drain(..over);
            }
            SettingChange::WelcomeDone => self.settings.welcome_done = Some(true),
            SettingChange::Recent(recent) => self.settings.recent = recent,
            SettingChange::TeamFolder(folder) => self.settings.team_folder = folder,
            SettingChange::Language(code) => self.settings.language = code,
            SettingChange::Theme(theme) => self.settings.theme = Some(theme),
            SettingChange::TextSize(size) => self.settings.text_size = Some(size),
            SettingChange::WindowSize(size) => self.settings.window_size = Some(size),
            SettingChange::SidebarCollapsed(collapsed) => {
                self.settings.sidebar_collapsed = Some(collapsed);
            }
            SettingChange::Assistants(allowed) => self.settings.assistants = Some(allowed),
            SettingChange::Used(run) => self.count(run),
            SettingChange::SupportAsked => self.settings.support = Some(Support::Asked),
        }
    }

    /// Where the palette opens on `layout` (UX7, `UX-GUI-012`): the place
    /// remembered for it, when a window there stands on one of its screens.
    ///
    /// `(None, None)` - nothing remembered for this layout, or no layout to ask
    /// about: the system places the window, as for any new one. `(None, Some)`
    /// - remembered, and off every screen of this layout, so the window would
    ///   open where nobody can see it. The system places it instead, and the
    ///   tester hears why rather than wondering where the palette went.
    #[must_use]
    pub fn position_on(&self, layout: Option<&Layout>) -> (Option<Point>, Option<SettingsMessage>) {
        let Some(layout) = layout else {
            return (None, None);
        };
        match self
            .settings
            .positions
            .iter()
            .find(|(held, _)| held == layout)
        {
            None => (None, None),
            Some((_, at)) if layout.shows(*at) => (Some(*at), None),
            Some((_, at)) => (None, Some(SettingsMessage::PositionOffScreen { at: *at })),
        }
    }

    /// Remembers where the palette stood when it closed, on the layout of that
    /// moment - unless the place is off every screen of it. A minimised window
    /// reports a place far outside the desktop, and remembering that would
    /// open the next palette where nobody can see it, so it is not remembered
    /// and the place kept before stays.
    pub fn keep_position(
        &mut self,
        store: &dyn SettingsStore,
        layout: &Layout,
        at: Point,
    ) -> Option<SettingsMessage> {
        if !layout.shows(at) {
            return None;
        }
        self.keep(
            store,
            SettingChange::Position {
                layout: layout.clone(),
                at,
            },
        )
    }
}

/// Puts `used` first in a list of recent values (`UX-GUI-016`): moved there
/// when the list holds it already, so a value is in it once, and the oldest
/// dropped past [`RECENT_KEPT`].
///
/// A value sent ten times in a row is one entry, not ten - the list says what
/// the tester went back to, and repetition says nothing new.
pub fn note_used(recent: &mut Vec<ValueKey>, used: ValueKey) {
    recent.retain(|held| *held != used);
    recent.insert(0, used);
    recent.truncate(RECENT_KEPT);
}

/// One action's wish put into a list of the file's wishes the way the store
/// puts it into the file: in the place its key already stands, at the end
/// when it has none, and gone for a restore. One function for the change in
/// effect and for the change considered, so the two cannot drift apart.
fn wish(
    shortcuts: &mut Vec<(HotkeyAction, HotkeyChord)>,
    action: HotkeyAction,
    chord: Option<HotkeyChord>,
) {
    match chord {
        Some(chord) => match shortcuts.iter_mut().find(|(held, _)| *held == action) {
            Some(entry) => entry.1 = chord,
            None => shortcuts.push((action, chord)),
        },
        None => shortcuts.retain(|(held, _)| *held != action),
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    /// A store that answers what a test dictates and keeps every save it was
    /// asked for.
    pub(super) struct FakeStore {
        load: SettingsLoad,
        fail: RefCell<Option<SaveError>>,
        saved: RefCell<Vec<SettingChange>>,
        /// Another program has always written the change before.
        second: bool,
    }

    impl FakeStore {
        pub(super) fn loading(load: SettingsLoad) -> Self {
            Self {
                load,
                fail: RefCell::new(None),
                saved: RefCell::new(Vec::new()),
                second: false,
            }
        }
        pub(super) fn failing_with(self, error: SaveError) -> Self {
            *self.fail.borrow_mut() = Some(error);
            self
        }
        pub(super) fn second(mut self) -> Self {
            self.second = true;
            self
        }
        pub(super) fn saves(&self) -> Vec<SettingChange> {
            self.saved.borrow().clone()
        }
    }

    impl SettingsStore for FakeStore {
        fn load(&self) -> SettingsLoad {
            self.load.clone()
        }
        fn save_first(&self, change: &SettingChange) -> Result<bool, SaveError> {
            self.saved.borrow_mut().push(change.clone());
            match self.fail.borrow().clone() {
                Some(error) => Err(error),
                None => Ok(!self.second),
            }
        }
    }

    fn read(pack: Option<&str>, compact: Option<bool>) -> SettingsLoad {
        SettingsLoad::Read {
            settings: Settings {
                pack: pack.map(ToOwned::to_owned),
                compact,
                clearing: None,
                shortcuts: Vec::new(),
                ..Settings::default()
            },
            notes: Vec::new(),
        }
    }

    /// A `choose` that accepts only the packs it is given, and records every
    /// pack it was asked for.
    fn chooser<'a>(
        exists: &'a [&'a str],
        asked: &'a RefCell<Vec<String>>,
    ) -> impl FnMut(&str) -> Result<(), ChooseError> + 'a {
        move |pack| {
            asked.borrow_mut().push(pack.to_owned());
            if exists.contains(&pack) {
                Ok(())
            } else {
                Err(ChooseError::NotFound)
            }
        }
    }

    /// `D175`: the team folder chosen in the window is in effect at once and
    /// saved, and stopping it is saved too - even when the settings hold none,
    /// because the file may hold one nobody could read.
    #[test]
    fn the_team_folder_is_saved_and_stopping_it_always_reaches_the_store() {
        let store = FakeStore::loading(SettingsLoad::Absent);
        let (mut kept, _) = KeptSettings::open(&store);
        assert_eq!(
            kept.save_now(
                &store,
                SettingChange::TeamFolder(Some(String::from("/srv/packs")))
            ),
            ChangeSaved::Saved
        );
        assert_eq!(kept.settings().team_folder.as_deref(), Some("/srv/packs"));
        assert_eq!(
            kept.save_now(&store, SettingChange::TeamFolder(None)),
            ChangeSaved::Saved
        );
        assert_eq!(kept.settings().team_folder, None);
        assert_eq!(
            kept.save_now(&store, SettingChange::TeamFolder(None)),
            ChangeSaved::Saved
        );
        assert_eq!(
            store.saves(),
            vec![
                SettingChange::TeamFolder(Some(String::from("/srv/packs"))),
                SettingChange::TeamFolder(None),
                SettingChange::TeamFolder(None),
            ],
            "a stop the settings already show is still asked of the store"
        );
    }

    /// The window is told every failure, where the palette is told each kind
    /// once: the tester has just chosen, and silence would read as saved.
    #[test]
    fn a_team_folder_that_cannot_be_saved_says_so_every_time_and_is_used_all_the_same() {
        let store = FakeStore::loading(SettingsLoad::Absent).failing_with(SaveError::Unwritable);
        let (mut kept, _) = KeptSettings::open(&store);
        for _ in 0..2 {
            assert_eq!(
                kept.save_now(
                    &store,
                    SettingChange::TeamFolder(Some(String::from("/srv/packs")))
                ),
                ChangeSaved::NotSaved(Some(SaveError::Unwritable))
            );
        }
        assert_eq!(kept.settings().team_folder.as_deref(), Some("/srv/packs"));
    }

    /// A file that cannot be used is never written over (`D84`): the folder is
    /// used for this run, nothing is asked of the store, and the answer says it.
    #[test]
    fn a_settings_file_that_cannot_be_used_keeps_the_team_folder_for_this_run_only() {
        let store = FakeStore::loading(SettingsLoad::Unusable(SettingsUnusable::NotUtf8));
        let (mut kept, _) = KeptSettings::open(&store);
        assert_eq!(
            kept.save_now(
                &store,
                SettingChange::TeamFolder(Some(String::from("/srv/packs")))
            ),
            ChangeSaved::NotSaved(None)
        );
        assert_eq!(kept.settings().team_folder.as_deref(), Some("/srv/packs"));
        assert!(store.saves().is_empty(), "the file was written over");
    }

    /// `D226`: `nkb` reads the consent from the file, so the window may show it
    /// given, or taken back, only once the file says so.
    #[test]
    fn a_consent_that_was_not_saved_is_not_shown_as_in_effect() {
        for unusable in [true, false] {
            let load = if unusable {
                SettingsLoad::Unusable(SettingsUnusable::NotUtf8)
            } else {
                SettingsLoad::Absent
            };
            let store = FakeStore::loading(load).failing_with(SaveError::Unwritable);
            let (mut kept, _) = KeptSettings::open(&store);
            let saved = kept.save_now(&store, SettingChange::Assistants(true));
            assert!(matches!(saved, ChangeSaved::NotSaved(_)));
            assert_eq!(kept.settings().assistants, None);
            // The language is this program's own, so it changes all the same.
            let german = SettingChange::Language(Some(String::from("de")));
            assert!(matches!(
                kept.save_now(&store, german),
                ChangeSaved::NotSaved(_)
            ));
            assert_eq!(kept.settings().language.as_deref(), Some("de"));
        }
        let store = FakeStore::loading(SettingsLoad::Absent);
        let (mut kept, _) = KeptSettings::open(&store);
        for allowed in [true, false] {
            let change = SettingChange::Assistants(allowed);
            assert_eq!(kept.save_now(&store, change), ChangeSaved::Saved);
            assert_eq!(kept.settings().assistants, Some(allowed));
        }
        assert_eq!(store.saves().len(), 2, "each choice reached the file");
    }

    #[test]
    fn a_first_run_reads_nothing_says_nothing_and_saves_the_first_change() {
        let store = FakeStore::loading(SettingsLoad::Absent);
        let (mut kept, said) = KeptSettings::open(&store);
        assert!(said.is_empty(), "a first run is not news: {said:?}");
        assert_eq!(kept.settings(), &Settings::default());

        assert_eq!(kept.keep(&store, SettingChange::Compact(true)), None);
        assert_eq!(store.saves(), vec![SettingChange::Compact(true)]);
        assert_eq!(kept.settings().compact, Some(true));
    }

    /// `D101`: the way of clearing is kept like any other choice - in effect at
    /// once, saved once, and a second click on the same choice writes nothing.
    #[test]
    fn the_way_of_clearing_is_kept_and_saved_once_per_change() {
        use crate::ports::Clearing;
        let store = FakeStore::loading(SettingsLoad::Absent);
        let (mut kept, _) = KeptSettings::open(&store);
        assert_eq!(kept.settings().clearing, None, "the file says nothing yet");
        assert_eq!(
            kept.keep(&store, SettingChange::Clearing(Clearing::Keep)),
            None
        );
        assert_eq!(kept.settings().clearing, Some(Clearing::Keep));
        assert_eq!(
            kept.keep(&store, SettingChange::Clearing(Clearing::Keep)),
            None
        );
        assert_eq!(
            kept.keep(&store, SettingChange::Clearing(Clearing::Line)),
            None
        );
        assert_eq!(
            store.saves(),
            vec![
                SettingChange::Clearing(Clearing::Keep),
                SettingChange::Clearing(Clearing::Line)
            ],
            "the same choice twice went to disk twice"
        );
    }

    /// `D123`: the fold of the palette's list of shortcuts is kept like any
    /// other choice - each fold and unfold goes to disk once, and a click that
    /// asks for the state in effect writes nothing.
    #[test]
    fn the_fold_of_the_shortcut_list_is_kept_and_saved_once_per_change() {
        let store = FakeStore::loading(SettingsLoad::Absent);
        let (mut kept, _) = KeptSettings::open(&store);
        assert_eq!(
            kept.settings().shortcut_list,
            None,
            "the file says nothing yet"
        );
        assert_eq!(kept.keep(&store, SettingChange::ShortcutList(false)), None);
        assert_eq!(kept.settings().shortcut_list, Some(false));
        assert_eq!(kept.keep(&store, SettingChange::ShortcutList(false)), None);
        assert_eq!(kept.keep(&store, SettingChange::ShortcutList(true)), None);
        assert_eq!(
            store.saves(),
            vec![
                SettingChange::ShortcutList(false),
                SettingChange::ShortcutList(true)
            ],
            "the same fold twice went to disk twice"
        );
    }

    #[test]
    fn a_file_that_cannot_be_used_is_said_once_and_never_saved_over() {
        // 🔴 The rule the whole module exists for: the file is the tester's
        // only copy, and a save would replace it with what this version
        // understands of it.
        let why = SettingsUnusable::NotToml {
            line: 3,
            detail: String::from("unclosed table"),
        };
        let store = FakeStore::loading(SettingsLoad::Unusable(why.clone()));
        let (mut kept, said) = KeptSettings::open(&store);
        assert_eq!(said, vec![SettingsMessage::Unusable(why)]);

        assert_eq!(kept.keep(&store, SettingChange::Compact(true)), None);
        assert_eq!(
            kept.keep(&store, SettingChange::Pack(String::from("x"))),
            None
        );
        assert!(
            store.saves().is_empty(),
            "a save was attempted over a file that could not be read: {:?}",
            store.saves()
        );
        assert_eq!(
            kept.settings().compact,
            Some(true),
            "the change is still in effect for this run"
        );
    }

    #[test]
    fn no_place_for_settings_is_said_once_and_nothing_is_attempted() {
        let store = FakeStore::loading(SettingsLoad::Nowhere {
            missing: String::from("APPDATA"),
        });
        let (mut kept, said) = KeptSettings::open(&store);
        assert_eq!(
            said,
            vec![SettingsMessage::Nowhere {
                missing: String::from("APPDATA")
            }]
        );
        assert_eq!(kept.keep(&store, SettingChange::Compact(true)), None);
        assert!(store.saves().is_empty());
    }

    #[test]
    fn notes_about_a_readable_file_reach_the_tester_and_saving_goes_on() {
        let note = SettingsNote::UnknownKeys {
            keys: vec![String::from("palette.compct")],
        };
        let store = FakeStore::loading(SettingsLoad::Read {
            settings: Settings::default(),
            notes: vec![note.clone()],
        });
        let (mut kept, said) = KeptSettings::open(&store);
        assert_eq!(said, vec![SettingsMessage::Note(note)]);
        let _ = kept.keep(&store, SettingChange::Compact(true));
        assert_eq!(store.saves(), vec![SettingChange::Compact(true)]);
    }

    #[test]
    fn a_failed_save_is_said_once_per_kind_and_again_after_a_recovery() {
        let store = FakeStore::loading(SettingsLoad::Absent).failing_with(SaveError::Unwritable);
        let (mut kept, _) = KeptSettings::open(&store);

        assert_eq!(
            kept.keep(&store, SettingChange::Compact(true)),
            Some(SettingsMessage::NotSaved(SaveError::Unwritable))
        );
        assert_eq!(
            kept.keep(&store, SettingChange::Compact(false)),
            None,
            "the same failure twice is said once"
        );
        assert_eq!(
            store.saves().len(),
            2,
            "every change is still tried - a failure may pass"
        );

        // A different kind is news.
        *store.fail.borrow_mut() = Some(SaveError::Unusable(SettingsUnusable::NotUtf8));
        assert_eq!(
            kept.keep(&store, SettingChange::Compact(true)),
            Some(SettingsMessage::NotSaved(SaveError::Unusable(
                SettingsUnusable::NotUtf8
            )))
        );

        // A save that works forgets what was said, so the next failure is
        // news again.
        *store.fail.borrow_mut() = None;
        assert_eq!(kept.keep(&store, SettingChange::Compact(false)), None);
        *store.fail.borrow_mut() = Some(SaveError::Unwritable);
        assert_eq!(
            kept.keep(&store, SettingChange::Compact(true)),
            Some(SettingsMessage::NotSaved(SaveError::Unwritable))
        );
    }

    #[test]
    fn a_change_that_changes_nothing_is_not_written() {
        let store = FakeStore::loading(read(Some("whitespace"), Some(true)));
        let (mut kept, _) = KeptSettings::open(&store);
        assert_eq!(
            kept.keep(&store, SettingChange::Pack(String::from("whitespace"))),
            None
        );
        assert_eq!(kept.keep(&store, SettingChange::Compact(true)), None);
        assert!(store.saves().is_empty(), "{:?}", store.saves());
    }

    #[test]
    fn a_setting_the_file_does_not_hold_is_written_even_as_its_default() {
        // `None` is "the file does not say", not "false". Only the caller
        // knows the default, so the use case cannot fold the two.
        let store = FakeStore::loading(SettingsLoad::Absent);
        let (mut kept, _) = KeptSettings::open(&store);
        let _ = kept.keep(&store, SettingChange::Compact(false));
        assert_eq!(store.saves(), vec![SettingChange::Compact(false)]);
    }

    #[test]
    fn a_pack_asked_for_opens_and_is_remembered() {
        let store = FakeStore::loading(read(Some("whitespace"), None));
        let (mut kept, _) = KeptSettings::open(&store);
        let asked = RefCell::new(Vec::new());
        let opened = kept.open_pack(
            &store,
            Some("unicode-text"),
            "whitespace",
            &mut chooser(&["unicode-text", "whitespace"], &asked),
        );
        assert_eq!(opened.pack, "unicode-text");
        assert!(opened.notes.is_empty());
        assert_eq!(
            store.saves(),
            vec![SettingChange::Pack(String::from("unicode-text"))]
        );
    }

    #[test]
    fn a_pack_asked_for_that_fails_is_neither_replaced_nor_remembered() {
        // An explicit request is answered as asked: the tester named it, and
        // opening something else in its place would hide the typo.
        let store = FakeStore::loading(read(Some("whitespace"), None));
        let (mut kept, _) = KeptSettings::open(&store);
        let asked = RefCell::new(Vec::new());
        let opened = kept.open_pack(
            &store,
            Some("unicode-txt"),
            "whitespace",
            &mut chooser(&["whitespace"], &asked),
        );
        assert_eq!(opened.pack, "unicode-txt");
        assert_eq!(
            opened.notes,
            vec![Opening::CouldNotChoose {
                pack: String::from("unicode-txt"),
                error: ChooseError::NotFound
            }]
        );
        assert_eq!(*asked.borrow(), vec![String::from("unicode-txt")]);
        assert!(store.saves().is_empty());
    }

    #[test]
    fn with_nothing_asked_the_remembered_pack_opens_and_nothing_is_written() {
        let store = FakeStore::loading(read(Some("unicode-text"), None));
        let (mut kept, _) = KeptSettings::open(&store);
        let asked = RefCell::new(Vec::new());
        let opened = kept.open_pack(
            &store,
            None,
            "whitespace",
            &mut chooser(&["unicode-text", "whitespace"], &asked),
        );
        assert_eq!(opened.pack, "unicode-text");
        assert!(opened.notes.is_empty());
        assert!(store.saves().is_empty());
    }

    #[test]
    fn a_remembered_pack_that_cannot_open_gives_way_to_the_default_and_stays_remembered() {
        // 🔴 A team folder offline for an hour must not erase last week's
        // choice: the default opens for this run, and nothing is written.
        let store = FakeStore::loading(read(Some("team-pack"), None));
        let (mut kept, _) = KeptSettings::open(&store);
        let asked = RefCell::new(Vec::new());
        let opened = kept.open_pack(
            &store,
            None,
            "whitespace",
            &mut chooser(&["whitespace"], &asked),
        );
        assert_eq!(opened.pack, "whitespace");
        assert_eq!(
            opened.notes,
            vec![
                Opening::CouldNotChoose {
                    pack: String::from("team-pack"),
                    error: ChooseError::NotFound
                },
                Opening::Settings(SettingsMessage::RememberedPackUnavailable {
                    remembered: String::from("team-pack"),
                    opened: String::from("whitespace"),
                }),
            ]
        );
        assert!(
            store.saves().is_empty(),
            "the stand-in was saved: {:?}",
            store.saves()
        );
        assert_eq!(kept.settings().pack.as_deref(), Some("team-pack"));
    }

    #[test]
    fn a_remembered_default_that_fails_is_tried_once() {
        let store = FakeStore::loading(read(Some("whitespace"), None));
        let (mut kept, _) = KeptSettings::open(&store);
        let asked = RefCell::new(Vec::new());
        let opened = kept.open_pack(&store, None, "whitespace", &mut chooser(&[], &asked));
        assert_eq!(opened.pack, "whitespace");
        assert_eq!(*asked.borrow(), vec![String::from("whitespace")]);
        assert_eq!(opened.notes.len(), 1);
    }

    #[test]
    fn with_nothing_asked_or_remembered_the_default_opens_and_is_not_written() {
        let store = FakeStore::loading(SettingsLoad::Absent);
        let (mut kept, _) = KeptSettings::open(&store);
        let asked = RefCell::new(Vec::new());
        let opened = kept.open_pack(
            &store,
            None,
            "whitespace",
            &mut chooser(&["whitespace"], &asked),
        );
        assert_eq!(opened.pack, "whitespace");
        assert!(opened.notes.is_empty());
        assert!(store.saves().is_empty());
    }

    #[test]
    fn a_pack_opened_but_not_saved_is_said_like_any_other_failed_save() {
        let store = FakeStore::loading(SettingsLoad::Absent).failing_with(SaveError::Unwritable);
        let (mut kept, _) = KeptSettings::open(&store);
        let asked = RefCell::new(Vec::new());
        let opened = kept.open_pack(
            &store,
            Some("whitespace"),
            "whitespace",
            &mut chooser(&["whitespace"], &asked),
        );
        assert_eq!(
            opened.notes,
            vec![Opening::Settings(SettingsMessage::NotSaved(
                SaveError::Unwritable
            ))]
        );
    }
    #[test]
    fn the_shortcuts_of_a_run_are_the_files_on_top_of_the_defaults_and_a_risk_is_said() {
        use nkb_core::hotkeys::{ChordRisk, Convention, HotkeyAction, HotkeyChord, Refusal, Risky};
        let chord = |text: &str| HotkeyChord::parse(text).unwrap_or_else(|e| panic!("{e:?}"));
        let store = FakeStore::loading(SettingsLoad::Read {
            settings: Settings {
                shortcuts: vec![
                    (HotkeyAction::NextValue, chord("Alt+Shift+M")),
                    (HotkeyAction::RepeatLast, chord("Ctrl+Alt+A")),
                    (HotkeyAction::RestartPack, chord("Alt+Shift+P")),
                ],
                ..Settings::default()
            },
            notes: Vec::new(),
        });
        let (kept, said) = KeptSettings::open(&store);
        assert!(said.is_empty(), "{said:?}");
        let defaults = Bindings::defaults(Convention::Windows);
        // The system's answer goes through untouched: `AltGr+A` types `U+0105`.
        let polish = |wanted: HotkeyChord| (wanted == chord("Ctrl+Alt+A")).then_some('\u{105}');
        let (bindings, messages) = kept.bindings(defaults, &polish);
        assert_eq!(
            bindings.chord(HotkeyAction::NextValue),
            chord("Alt+Shift+M")
        );
        // Used, because the tester asked for it, and said, because it takes a
        // character from every application.
        assert_eq!(
            bindings.chord(HotkeyAction::RepeatLast),
            chord("Ctrl+Alt+A")
        );
        assert_eq!(
            bindings.chord(HotkeyAction::RestartPack),
            defaults.chord(HotkeyAction::RestartPack),
            "Alt+Shift+P is Previous value's"
        );
        assert_eq!(
            messages,
            vec![
                SettingsMessage::ShortcutRisky(Risky {
                    action: HotkeyAction::RepeatLast,
                    chord: chord("Ctrl+Alt+A"),
                    risk: ChordRisk::TypesCharacter('\u{105}'),
                }),
                SettingsMessage::ShortcutNotUsed(Refused {
                    action: HotkeyAction::RestartPack,
                    chord: chord("Alt+Shift+P"),
                    why: Refusal::SameAs(HotkeyAction::PreviousValue),
                }),
            ]
        );
        assert!(store.saves().is_empty(), "reading shortcuts writes nothing");
    }

    fn layout(text: &str) -> Layout {
        Layout::parse(text).expect("a layout")
    }

    fn remembering(positions: Vec<(Layout, Point)>) -> KeptSettings {
        KeptSettings::open(&FakeStore::loading(SettingsLoad::Read {
            settings: Settings {
                positions,
                ..Settings::default()
            },
            notes: Vec::new(),
        }))
        .0
    }

    #[test]
    fn a_place_is_given_only_on_the_layout_it_was_remembered_on() {
        let dock = layout("2560x1440@0,0 1920x1080@2560,0");
        let alone = layout("1920x1080@0,0");
        let at = Point { x: 3000, y: 100 };
        let kept = remembering(vec![(dock.clone(), at)]);

        assert_eq!(kept.position_on(Some(&dock)), (Some(at), None));
        assert_eq!(kept.position_on(Some(&alone)), (None, None));
        assert_eq!(kept.position_on(None), (None, None));
    }

    #[test]
    fn a_remembered_place_off_every_screen_is_not_used_and_is_said() {
        let alone = layout("1920x1080@0,0");
        let at = Point { x: 5000, y: 100 };
        let kept = remembering(vec![(alone.clone(), at)]);

        assert_eq!(
            kept.position_on(Some(&alone)),
            (None, Some(SettingsMessage::PositionOffScreen { at }))
        );
    }

    #[test]
    fn a_place_off_every_screen_is_not_kept_on_closing() {
        // Where Windows reports a minimised window.
        let store = FakeStore::loading(SettingsLoad::Absent);
        let (mut kept, _) = KeptSettings::open(&store);
        let alone = layout("1920x1080@0,0");

        let said = kept.keep_position(
            &store,
            &alone,
            Point {
                x: -32000,
                y: -32000,
            },
        );

        assert_eq!(said, None);
        assert_eq!(store.saves(), Vec::new());
        assert_eq!(kept.settings().positions, Vec::new());
    }

    #[test]
    fn a_place_is_saved_once_and_moves_to_the_end_when_its_layout_is_used_again() {
        let store = FakeStore::loading(SettingsLoad::Absent);
        let (mut kept, _) = KeptSettings::open(&store);
        let dock = layout("2560x1440@0,0 1920x1080@2560,0");
        let alone = layout("1920x1080@0,0");
        let on_dock = Point { x: 3000, y: 100 };
        let on_its_own = Point { x: 40, y: 40 };

        assert_eq!(kept.keep_position(&store, &dock, on_dock), None);
        assert_eq!(kept.keep_position(&store, &dock, on_dock), None);
        assert_eq!(
            store.saves().len(),
            1,
            "the same place again writes nothing"
        );

        let _ = kept.keep_position(&store, &alone, on_its_own);
        let _ = kept.keep_position(&store, &dock, on_dock);
        assert_eq!(
            store.saves().len(),
            3,
            "the same place, no longer the most recent, is written to move it to the end"
        );
        assert_eq!(
            kept.settings().positions,
            vec![(alone, on_its_own), (dock, on_dock)]
        );
    }

    #[test]
    fn the_places_of_the_sixteen_layouts_used_last_are_kept_and_the_oldest_goes() {
        let store = FakeStore::loading(SettingsLoad::Absent);
        let (mut kept, _) = KeptSettings::open(&store);
        let nth = |n: i32| {
            (
                layout(&format!("1000x1000@{},0", n * 1000)),
                Point {
                    x: n * 1000 + 10,
                    y: 10,
                },
            )
        };
        for n in 0..=16 {
            let (layout, at) = nth(n);
            let _ = kept.keep_position(&store, &layout, at);
        }

        let positions = &kept.settings().positions;
        assert_eq!(positions.len(), POSITIONS_KEPT);
        assert_eq!(positions.first(), Some(&nth(1)), "the first one went");
        assert_eq!(positions.last(), Some(&nth(16)));
    }

    #[test]
    fn the_start_page_is_due_until_it_was_left_and_only_where_leaving_it_is_remembered() {
        let due = |load: SettingsLoad| {
            KeptSettings::open(&FakeStore::loading(load))
                .0
                .welcome_due()
        };
        let read = |done| SettingsLoad::Read {
            settings: Settings {
                welcome_done: done,
                ..Settings::default()
            },
            notes: Vec::new(),
        };

        assert!(due(SettingsLoad::Absent));
        assert!(due(read(None)));
        assert!(due(read(Some(false))));
        assert!(!due(read(Some(true))));
        assert!(!due(SettingsLoad::Unusable(SettingsUnusable::NotUtf8)));
        assert!(!due(SettingsLoad::Nowhere {
            missing: String::from("APPDATA")
        }));

        let store = FakeStore::loading(SettingsLoad::Absent);
        let (mut kept, _) = KeptSettings::open(&store);
        assert_eq!(kept.keep(&store, SettingChange::WelcomeDone), None);
        assert!(!kept.welcome_due());
        assert_eq!(kept.keep(&store, SettingChange::WelcomeDone), None);
        assert_eq!(store.saves(), vec![SettingChange::WelcomeDone]);
    }

    fn key(pack: &str, value: &str) -> ValueKey {
        ValueKey {
            pack: pack.to_owned(),
            value: value.to_owned(),
        }
    }

    /// `UX-GUI-016`: the value used last is first, a value is listed once,
    /// and the list stops at the owner's eight.
    #[test]
    fn a_used_value_goes_first_once_and_the_list_keeps_eight() {
        let mut recent = Vec::new();
        note_used(&mut recent, key("whitespace", "a"));
        note_used(&mut recent, key("locale-pl", "b"));
        assert_eq!(recent, vec![key("locale-pl", "b"), key("whitespace", "a")]);

        note_used(&mut recent, key("whitespace", "a"));
        assert_eq!(
            recent,
            vec![key("whitespace", "a"), key("locale-pl", "b")],
            "used again, it moves to the front and is not listed twice"
        );
        note_used(&mut recent, key("whitespace", "a"));
        assert_eq!(recent.len(), 2, "sent ten times in a row is one entry");

        // The same value id in another pack is another value.
        note_used(&mut recent, key("locale-pl", "a"));
        assert_eq!(recent.len(), 3);

        for n in 0..RECENT_KEPT {
            note_used(&mut recent, key("length-bombs", &n.to_string()));
        }
        assert_eq!(recent.len(), RECENT_KEPT);
        assert_eq!(recent.first(), Some(&key("length-bombs", "7")));
        assert_eq!(recent.last(), Some(&key("length-bombs", "0")));
        assert!(
            !recent.contains(&key("whitespace", "a")),
            "the oldest went: {recent:?}"
        );
    }

    #[test]
    fn the_recent_list_is_saved_only_when_it_changed() {
        let first = vec![key("whitespace", "a")];
        let store = FakeStore::loading(SettingsLoad::Read {
            settings: Settings {
                recent: first.clone(),
                ..Settings::default()
            },
            notes: Vec::new(),
        });
        let (mut kept, _) = KeptSettings::open(&store);
        assert_eq!(
            kept.keep(&store, SettingChange::Recent(first.clone())),
            None
        );
        assert_eq!(store.saves(), Vec::new(), "the list read, unchanged");

        let changed = vec![key("locale-pl", "b"), key("whitespace", "a")];
        assert_eq!(
            kept.keep(&store, SettingChange::Recent(changed.clone())),
            None
        );
        assert_eq!(store.saves(), vec![SettingChange::Recent(changed.clone())]);
        assert_eq!(kept.settings().recent, changed);
    }
}
