//! How the shortcuts read: a row for each, the part of the list it belongs to and
//! what is wrong with it.

use nkb_app::ports::ShortcutRegistration;
use nkb_core::hotkeys::HotkeyAction;

use super::{DesktopNow, Doing, ShortcutsNow, ShortcutsPage};
use crate::i18n::{self, ShortcutsLabel};

/// What a note under a shortcut is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Weight {
    #[default]
    Plain,
    /// It works, and takes something away.
    Warn,
    /// It does not work, or was not kept.
    Bad,
}

/// One shortcut as the page shows it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShortcutRow {
    /// The name of the part that begins here, and what to know of it.
    pub group: String,
    pub group_about: String,
    pub name: String,
    /// The shortcut, empty until it is known and where the desktop gave none.
    pub keys: String,
    /// What a click on it does, for a screen reader.
    pub change: String,
    pub note: String,
    pub weight: Weight,
    /// The new one is waited for.
    pub waits: bool,
    /// What gives the default back. Empty where it is the default.
    pub restore: String,
}

impl ShortcutsPage {
    #[must_use]
    pub fn rows(&self) -> Vec<ShortcutRow> {
        let mut before = None;
        self.actions()
            .map(|action| {
                let part = self.part(action);
                let begins = before.replace(part) != Some(part);
                let label = |wanted: bool, label| {
                    let said = wanted.then(|| i18n::shortcuts_label(label));
                    said.unwrap_or_default().to_owned()
                };
                let later = begins && part == ShortcutsLabel::GroupLater;
                ShortcutRow {
                    group: label(begins, part),
                    group_about: label(later, ShortcutsLabel::LaterAbout),
                    ..self.row(action)
                }
            })
            .collect()
    }

    fn part(&self, action: HotkeyAction) -> ShortcutsLabel {
        if !(self.does)(action) {
            return ShortcutsLabel::GroupLater;
        }
        match action {
            HotkeyAction::NextValue | HotkeyAction::PreviousValue | HotkeyAction::RepeatLast => {
                ShortcutsLabel::GroupType
            }
            HotkeyAction::SkipValue
            | HotkeyAction::BackOneValue
            | HotkeyAction::RestartPack
            | HotkeyAction::NextPack
            | HotkeyAction::PreviousPack
            | HotkeyAction::OpenPacks => ShortcutsLabel::GroupChoose,
            HotkeyAction::CopyReport
            | HotkeyAction::ToggleVisibility
            | HotkeyAction::MarkOk
            | HotkeyAction::MarkProblem
            | HotkeyAction::MarkSuspect => ShortcutsLabel::GroupReport,
        }
    }

    fn row(&self, action: HotkeyAction) -> ShortcutRow {
        let name = i18n::action_name(action).to_owned();
        let Some(now) = &self.now else {
            return ShortcutRow {
                name,
                ..ShortcutRow::default()
            };
        };
        if let Some(desktop) = &now.desktop {
            return given_row(name, action, desktop);
        }
        let chord = now.bindings.chord(action);
        let default = self.defaults.chord(action);
        let waits = self.doing == Doing::Waiting(action);
        let (note, weight) = self.note(action, now, waits);
        let restorable = chord != default && self.can_change() && !waits;
        ShortcutRow {
            name,
            keys: i18n::chord(chord),
            change: i18n::shortcut_change(action, chord),
            note,
            weight,
            waits,
            restore: if restorable {
                i18n::shortcut_restore(default)
            } else {
                String::new()
            },
            ..ShortcutRow::default()
        }
    }

    /// What to know of a shortcut: why the last change came to nothing first, then
    /// how to leave it as it is, then that it does nothing here, then what it
    /// takes from every other program (`D189`).
    fn note(&self, action: HotkeyAction, now: &ShortcutsNow, waits: bool) -> (String, Weight) {
        if let Some((held, why)) = &self.fault
            && *held == action
        {
            return (why.clone(), Weight::Bad);
        }
        let chord = now.bindings.chord(action);
        if waits {
            return (i18n::shortcut_keep(chord), Weight::Plain);
        }
        let registered = now
            .registered
            .iter()
            .find(|(held, was, _)| *held == action && *was == chord)
            .map(|(_, _, outcome)| *outcome);
        let nothing = match registered {
            Some(ShortcutRegistration::Taken) => Some(ShortcutsLabel::Taken),
            Some(ShortcutRegistration::Failed { .. } | ShortcutRegistration::NotGiven) => {
                Some(ShortcutsLabel::NotRegistered)
            }
            Some(ShortcutRegistration::Registered) | None => None,
        };
        if let Some(label) = nothing {
            return (i18n::shortcuts_label(label).to_owned(), Weight::Bad);
        }
        self.defaults
            .risk(chord, &self.types)
            .map_or_else(Default::default, |takes| {
                (i18n::shortcut_risk(chord, takes), Weight::Warn)
            })
    }
}

/// The row of an action over what a desktop gave: the shortcut it holds, in its
/// own words when they are no chord of ours, and that it holds none - unless it
/// has not answered yet, when a shortcut is waited for and not missing.
fn given_row(name: String, action: HotkeyAction, desktop: &DesktopNow) -> ShortcutRow {
    let given = desktop
        .given
        .iter()
        .find(|(held, _)| *held == action)
        .map(|(_, one)| one);
    let keys = given.map(|one| one.chord.map_or_else(|| one.words.clone(), i18n::chord));
    let (note, weight) = if keys.is_none() && !desktop.waiting {
        let none = i18n::shortcuts_label(ShortcutsLabel::NotGiven);
        (none.to_owned(), Weight::Bad)
    } else {
        Default::default()
    };
    ShortcutRow {
        name,
        keys: keys.unwrap_or_default(),
        note,
        weight,
        ..ShortcutRow::default()
    }
}
