//! The page of the shortcuts (`D228`): which action answers which shortcut, how
//! one is changed, and what is wrong with it - with no window.
//!
//! # A shortcut is changed where it stands
//!
//! A click on it, then the new keys. While they are waited for the program's own
//! shortcuts are given back to the system, because a registered one reaches no
//! window at all (`D235`). So the page asks first and waits for the answer
//! ([`ShortcutsPage::begin`], [`ShortcutsPage::given_back`]), and everything a
//! person presses until then is nothing yet.
//!
//! The chord is read from the system at the press that finishes it (`D91`): a
//! modifier alone is a person half way through, and says nothing.
//!
//! # What went wrong stands at the shortcut
//!
//! A refusal stays under the shortcut it was for until the next change, and what
//! is wrong with a shortcut in use stays for as long as it is.
//!
//! # Where the shortcuts are changed
//!
//! Not every system lets a program do it ([`ChangedIn`]). The page then only
//! shows them and says where to go (`D145` point 70).

use nkb_app::ShortcutChange;
use nkb_app::ports::{GivenShortcut, ShortcutRegistration};
use nkb_core::hotkeys::{Bindings, HotkeyAction, HotkeyChord};

use crate::i18n::{self, ShortcutsLabel};
use crate::{ChordHeld, PortalShortcuts};

mod rows;

pub use rows::{ShortcutRow, Weight};

/// The shortcuts in effect, and how each fared the last time the program
/// registered them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortcutsNow {
    /// The table in effect.
    pub bindings: Bindings,
    /// Each action with the chord registered for it last time and what the
    /// system said. Empty when nothing could be registered. A chord here that
    /// differs from `bindings` has not been registered since it changed, so
    /// nothing is known about it yet.
    pub registered: Vec<(HotkeyAction, HotkeyChord, ShortcutRegistration)>,
    /// `Some` where a desktop holds the shortcuts and the person chooses them
    /// there: the page shows what it gave and changes nothing.
    pub desktop: Option<DesktopNow>,
}

/// What a desktop that chooses the shortcuts holds for the program now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopNow {
    /// The shortcuts it gave, as it names them.
    pub given: Vec<(HotkeyAction, GivenShortcut)>,
    /// It has been asked and has not answered: a shortcut not given yet is
    /// waited for, not left out.
    pub waiting: bool,
    /// The sentence that stands while the shortcuts are not in hand for a reason
    /// the person can read about: the wait, the offer to make the entry, or why
    /// the desktop gave none.
    pub standing: Option<String>,
}

/// Where a person changes the shortcuts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChangedIn {
    /// On this page.
    #[default]
    Page,
    /// In the settings file: the system does not say which keys are pressed.
    File,
    /// In the settings of the desktop, which gives them out.
    Desktop,
}

impl ChangedIn {
    /// Where it is on this system.
    #[must_use]
    pub fn here() -> Self {
        if PortalShortcuts::is_the_route() {
            Self::Desktop
        } else if cfg!(any(windows, target_os = "macos")) {
            Self::Page
        } else {
            Self::File
        }
    }
}

/// A key press while a new shortcut is waited for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewKey {
    Escape,
    /// A modifier on its own - `Shift`, `Ctrl`, `Alt`, `AltGr`, `Win`.
    Modifier,
    Other,
}

/// What a press came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pressed {
    /// The new shortcut is still waited for, or none was.
    Waits,
    /// It is not waited for any more, and nothing changed.
    Stopped,
    /// This is it: the worker is to be asked for it.
    Chosen {
        action: HotkeyAction,
        chord: HotkeyChord,
    },
}

/// What the page is in the middle of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Doing {
    #[default]
    Nothing,
    /// A shortcut was clicked, and the program's own are being given back.
    Beginning(HotkeyAction),
    /// The next chord is the new shortcut.
    Waiting(HotkeyAction),
    /// The worker was asked for a change: the chord, or `None` for the default.
    Asked(HotkeyAction, Option<HotkeyChord>),
}

/// What a change came to, for the line at the bottom of the window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Told {
    pub said: String,
    /// It did all it promised.
    pub whole: bool,
}

/// The page.
#[derive(Debug, Clone)]
pub struct ShortcutsPage {
    defaults: Bindings,
    changed_in: ChangedIn,
    /// Whether this version does something for an action.
    does: fn(HotkeyAction) -> bool,
    /// Which character a keyboard layout types with a chord - the system's
    /// answer, asked only about a chord that can type ([`Bindings::risk`]).
    types: fn(HotkeyChord) -> Option<char>,
    /// `None` until the worker has said.
    now: Option<ShortcutsNow>,
    doing: Doing,
    /// Why the last change came to nothing, at the shortcut it was for.
    fault: Option<(HotkeyAction, String)>,
}

impl ShortcutsPage {
    #[must_use]
    pub fn new(
        defaults: Bindings,
        changed_in: ChangedIn,
        does: fn(HotkeyAction) -> bool,
        types: fn(HotkeyChord) -> Option<char>,
    ) -> Self {
        Self {
            defaults,
            changed_in,
            does,
            types,
            now: None,
            doing: Doing::Nothing,
            fault: None,
        }
    }

    /// The shortcuts as they stand.
    pub fn stands(&mut self, now: ShortcutsNow) {
        self.now = Some(now);
    }

    /// The desktop's word on what it holds, as it changes while the page is open.
    /// A page of shortcuts of our own takes nothing.
    pub fn given(&mut self, desktop: DesktopNow) {
        if let Some(now) = &mut self.now
            && now.desktop.is_some()
        {
            now.desktop = Some(desktop);
        }
    }

    /// Whether a shortcut is changed on this page.
    #[must_use]
    pub fn can_change(&self) -> bool {
        self.changed_in == ChangedIn::Page && self.desktop().is_none()
    }

    fn desktop(&self) -> Option<&DesktopNow> {
        self.now.as_ref().and_then(|now| now.desktop.as_ref())
    }

    /// The actions in the order a person reads them (`D120`). What this version
    /// does not do is never asked of a desktop, so there is no shortcut to show.
    fn actions(&self) -> impl Iterator<Item = HotkeyAction> + '_ {
        let desktop = self.changed_in == ChangedIn::Desktop || self.desktop().is_some();
        HotkeyAction::READING_ORDER
            .into_iter()
            .filter(move |action| !desktop || (self.does)(*action))
    }

    /// The action on a row.
    #[must_use]
    pub fn on(&self, row: usize) -> Option<HotkeyAction> {
        self.actions().nth(row)
    }

    /// A click on the shortcut on a row. Whether the program's own shortcuts are
    /// to be given back for it: not where nothing is changed here, not before the
    /// shortcuts are known, and not while another change is under way.
    pub fn begin(&mut self, row: usize) -> bool {
        let Some(action) = self.on(row) else {
            return false;
        };
        if !self.can_change() || self.now.is_none() || matches!(self.doing, Doing::Asked(..)) {
            return false;
        }
        self.fault = None;
        self.doing = Doing::Beginning(action);
        true
    }

    /// The program's own shortcuts are given back, so a press reaches the window.
    pub fn given_back(&mut self, now: ShortcutsNow) {
        let desktop = now.desktop.is_some();
        self.now = Some(now);
        if let Doing::Beginning(action) = self.doing {
            self.doing = if desktop {
                Doing::Nothing
            } else {
                Doing::Waiting(action)
            };
        }
    }

    /// Whether a new shortcut is waited for, or about to be.
    #[must_use]
    pub const fn waits(&self) -> bool {
        matches!(self.doing, Doing::Beginning(_) | Doing::Waiting(_))
    }

    /// One key press. `held` asks the system which chord is down.
    pub fn press(&mut self, key: NewKey, held: &dyn Fn() -> ChordHeld) -> Pressed {
        let Doing::Waiting(action) = self.doing else {
            return Pressed::Waits;
        };
        match key {
            NewKey::Escape => {
                self.stop();
                return Pressed::Stopped;
            }
            NewKey::Modifier => return Pressed::Waits,
            NewKey::Other => {}
        }
        let why = match held() {
            ChordHeld::Chord(chord) => {
                self.fault = None;
                self.doing = Doing::Asked(action, Some(chord));
                return Pressed::Chosen { action, chord };
            }
            ChordHeld::NoKey => i18n::shortcuts_label(ShortcutsLabel::NotAKey).to_owned(),
            ChordHeld::SeveralKeys => i18n::shortcut_several_keys(),
            ChordHeld::Unknown => {
                self.stop();
                let why = i18n::shortcuts_label(ShortcutsLabel::IntroFile);
                self.fault = Some((action, why.to_owned()));
                return Pressed::Stopped;
            }
        };
        self.fault = Some((action, why));
        Pressed::Waits
    }

    /// The new shortcut is not waited for any more. A change the worker was asked
    /// for is still coming.
    pub fn stop(&mut self) {
        if self.waits() {
            self.doing = Doing::Nothing;
            self.fault = None;
        }
    }

    /// The default back for the shortcut on a row: the action to ask the worker
    /// about.
    pub fn restore(&mut self, row: usize) -> Option<HotkeyAction> {
        let action = self.on(row)?;
        if !self.can_change() || matches!(self.doing, Doing::Asked(..)) {
            return None;
        }
        self.fault = None;
        self.doing = Doing::Asked(action, None);
        Some(action)
    }

    /// The default back for every shortcut. Whether the worker is to be asked.
    pub fn restore_all(&mut self) -> bool {
        if !self.changed() || matches!(self.doing, Doing::Asked(..)) {
            return false;
        }
        self.doing = Doing::Nothing;
        self.fault = None;
        true
    }

    /// The worker's answer to a change. What came of it is returned to be said,
    /// and why it came to nothing stays at the shortcut.
    pub fn answered(
        &mut self,
        action: HotkeyAction,
        change: &ShortcutChange,
        not_saved: Option<String>,
    ) -> Option<Told> {
        let asked = match std::mem::take(&mut self.doing) {
            Doing::Asked(waited, asked) if waited == action => asked,
            // An answer to what was asked before this: whatever is under way now
            // stays so.
            other => {
                self.doing = other;
                asked_for(self.defaults, action, change)
            }
        };
        let answers = self
            .now
            .as_ref()
            .map_or(self.defaults, |now| now.bindings)
            .chord(action);
        if let (ShortcutChange::Changed { bindings, .. }, Some(now)) = (change, &mut self.now) {
            now.bindings = *bindings;
        }
        let lines = i18n::shortcut_answer(action, asked, change, answers);
        if refused(change) {
            self.fault = Some((action, lines.join(" ")));
            return None;
        }
        let checked = !matches!(
            change,
            ShortcutChange::Changed {
                unchecked: Some(_),
                ..
            }
        );
        let whole = checked && not_saved.is_none();
        let said: Vec<String> = lines.into_iter().chain(not_saved).collect();
        Some(Told {
            said: said.join(" "),
            whole,
        })
    }

    /// Whether some shortcut is not the default.
    #[must_use]
    pub fn changed(&self) -> bool {
        self.can_change()
            && self
                .now
                .as_ref()
                .is_some_and(|now| now.bindings != self.defaults)
    }

    /// How a shortcut is changed.
    #[must_use]
    pub fn intro(&self) -> &'static str {
        i18n::shortcuts_label(match self.changed_in {
            ChangedIn::Page if self.desktop().is_none() => ShortcutsLabel::Intro,
            ChangedIn::File => ShortcutsLabel::IntroFile,
            ChangedIn::Page | ChangedIn::Desktop => ShortcutsLabel::IntroDesktop,
        })
    }

    /// Why the desktop holds none of them, while it does not.
    #[must_use]
    pub fn standing(&self) -> &str {
        self.desktop()
            .and_then(|desktop| desktop.standing.as_deref())
            .unwrap_or_default()
    }
}

const fn refused(change: &ShortcutChange) -> bool {
    match change {
        ShortcutChange::AlreadySo | ShortcutChange::Changed { .. } => false,
        ShortcutChange::Refused(_)
        | ShortcutChange::Taken { .. }
        | ShortcutChange::NotRegistered { .. } => true,
    }
}

/// What was asked for, read from the answer where the question is gone: a change
/// to the default reads as one given back, and any other as a new shortcut.
fn asked_for(
    defaults: Bindings,
    action: HotkeyAction,
    change: &ShortcutChange,
) -> Option<HotkeyChord> {
    let ShortcutChange::Changed { bindings, .. } = change else {
        return None;
    };
    let now = bindings.chord(action);
    (now != defaults.chord(action)).then_some(now)
}

/// That every shortcut is the default one again, and what went wrong with
/// keeping it.
#[must_use]
pub fn all_restored(not_saved: Option<String>) -> Told {
    let whole = not_saved.is_none();
    let all = i18n::shortcuts_label(ShortcutsLabel::RestoredAll).to_owned();
    let said: Vec<String> = std::iter::once(all).chain(not_saved).collect();
    Told {
        said: said.join(" "),
        whole,
    }
}

/// What there is to say of a change whose answer came after the window closed.
/// That nothing had to change is no news by then.
#[must_use]
pub fn told_late(
    defaults: Bindings,
    action: HotkeyAction,
    change: &ShortcutChange,
    not_saved: Option<String>,
) -> Vec<String> {
    if *change == ShortcutChange::AlreadySo {
        return not_saved.into_iter().collect();
    }
    let asked = asked_for(defaults, action, change);
    i18n::shortcut_answer(action, asked, change, defaults.chord(action))
        .into_iter()
        .chain(not_saved)
        .collect()
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use nkb_app::ports::ShortcutsUnavailable;
    use nkb_core::hotkeys::{ChordRisk, Convention, Refusal, Refused};
    use proptest::prelude::*;

    use super::*;

    const DEFAULTS: Bindings = Bindings::defaults(Convention::Windows);

    fn chord(text: &str) -> HotkeyChord {
        HotkeyChord::parse(text).unwrap_or_else(|error| panic!("{text}: {error:?}"))
    }

    fn does(action: HotkeyAction) -> bool {
        !matches!(
            action,
            HotkeyAction::MarkOk | HotkeyAction::MarkProblem | HotkeyAction::MarkSuspect
        )
    }

    fn no_layout(_: HotkeyChord) -> Option<char> {
        None
    }

    fn never() -> ChordHeld {
        panic!("the system was asked while no shortcut was waited for")
    }

    fn now(bindings: Bindings) -> ShortcutsNow {
        ShortcutsNow {
            bindings,
            registered: bindings
                .as_slice()
                .iter()
                .map(|(action, held)| (*action, *held, ShortcutRegistration::Registered))
                .collect(),
            desktop: None,
        }
    }

    fn empty(changed_in: ChangedIn) -> ShortcutsPage {
        ShortcutsPage::new(DEFAULTS, changed_in, does, no_layout)
    }

    fn page_with(now: ShortcutsNow) -> ShortcutsPage {
        let mut page = empty(ChangedIn::Page);
        page.stands(now);
        page
    }

    fn page() -> ShortcutsPage {
        page_with(now(DEFAULTS))
    }

    fn at(page: &ShortcutsPage, action: HotkeyAction) -> usize {
        page.actions()
            .position(|one| one == action)
            .expect("the action has a row")
    }

    fn row_of(page: &ShortcutsPage, action: HotkeyAction) -> ShortcutRow {
        page.rows()[at(page, action)].clone()
    }

    /// A page that waits for the new shortcut of `action`.
    fn waiting(action: HotkeyAction) -> ShortcutsPage {
        let mut page = page();
        assert!(page.begin(at(&page, action)));
        page.given_back(now(DEFAULTS));
        page
    }

    fn changed(bindings: Bindings) -> ShortcutChange {
        ShortcutChange::Changed {
            bindings,
            also: Vec::new(),
            unchecked: None,
            risk: None,
        }
    }

    #[test]
    fn every_action_has_a_row_and_each_part_of_them_begins_once() {
        let page = page();
        let rows = page.rows();
        assert_eq!(rows.len(), HotkeyAction::READING_ORDER.len());
        for (action, row) in HotkeyAction::READING_ORDER.iter().zip(&rows) {
            assert_eq!(row.name, i18n::action_name(*action));
            assert_eq!(row.keys, i18n::chord(DEFAULTS.chord(*action)));
            assert!(row.change.contains(&row.name) && row.change.contains(&row.keys));
            assert!(row.note.is_empty() && row.restore.is_empty(), "{row:?}");
        }
        let parts: Vec<(&str, bool)> = rows
            .iter()
            .filter(|row| !row.group.is_empty())
            .map(|row| (row.group.as_str(), !row.group_about.is_empty()))
            .collect();
        let expected = [
            ("Type", false),
            ("Choose without typing", false),
            ("Report and window", false),
            ("Not available yet", true),
        ];
        assert_eq!(parts, expected);
        assert!(!page.changed());
    }

    /// The page stands before the worker has said which shortcuts there are, and
    /// nothing is promised about them until then.
    #[test]
    fn before_the_shortcuts_are_known_nothing_can_be_changed() {
        let mut page = empty(ChangedIn::Page);
        assert!(page.rows().iter().all(|row| row.keys.is_empty()));
        assert!(!page.begin(0));
        assert!(!page.changed());
    }

    /// The chord is read at the press that finishes it: modifiers alone are a
    /// person half way through.
    #[test]
    fn a_click_and_the_new_keys_are_the_new_shortcut() {
        let action = HotkeyAction::SkipValue;
        let mut page = page();
        assert!(page.begin(at(&page, action)));
        assert!(page.waits() && !row_of(&page, action).waits, "not yet");
        assert_eq!(page.press(NewKey::Other, &never), Pressed::Waits);

        page.given_back(now(DEFAULTS));
        let row = row_of(&page, action);
        assert!(row.waits);
        assert!(row.note.contains(&row.keys) && row.weight == Weight::Plain);
        assert_eq!(page.press(NewKey::Modifier, &never), Pressed::Waits);
        let wanted = chord("Alt+Shift+M");
        assert_eq!(
            page.press(NewKey::Other, &|| ChordHeld::Chord(wanted)),
            Pressed::Chosen {
                action,
                chord: wanted
            }
        );
        // The same keys are still down, and a second answer must not be asked for.
        assert_eq!(page.press(NewKey::Other, &never), Pressed::Waits);
        assert!(!page.begin(0));

        let told = page
            .answered(action, &changed(DEFAULTS.with(&[(action, wanted)]).0), None)
            .expect("it is said");
        assert!(told.whole && told.said.contains(&i18n::chord(wanted)));
        let row = row_of(&page, action);
        assert_eq!(row.keys, i18n::chord(wanted));
        assert!(row.restore.contains(&i18n::chord(DEFAULTS.chord(action))));
        assert!(page.changed());
    }

    #[test]
    fn a_key_that_ends_no_shortcut_and_two_at_once_say_why_and_wait_on() {
        let action = HotkeyAction::NextValue;
        for held in [ChordHeld::NoKey, ChordHeld::SeveralKeys] {
            let mut page = waiting(action);
            assert_eq!(page.press(NewKey::Other, &|| held), Pressed::Waits);
            let row = row_of(&page, action);
            assert!(row.waits && row.weight == Weight::Bad, "{row:?}");
            assert!(!row.note.is_empty() && !row.note.contains('{'));
        }
        // A system that cannot tell is not asked again.
        let mut page = waiting(action);
        let unknown = page.press(NewKey::Other, &|| ChordHeld::Unknown);
        assert_eq!(unknown, Pressed::Stopped);
        let row = row_of(&page, action);
        assert!(!row.waits && row.weight == Weight::Bad, "{row:?}");
    }

    #[test]
    fn esc_and_leaving_keep_the_shortcut_as_it_was() {
        let action = HotkeyAction::NextValue;
        let mut page = waiting(action);
        assert_eq!(page.press(NewKey::Escape, &never), Pressed::Stopped);
        assert!(!page.waits());
        assert_eq!(row_of(&page, action), row_of(&self::page(), action));

        // Left before the shortcuts were given back: the answer begins nothing.
        let mut page = self::page();
        assert!(page.begin(0));
        page.stop();
        page.given_back(now(DEFAULTS));
        assert!(!page.waits());
    }

    /// Why nothing came of it stands at the shortcut, and the next one that is
    /// clicked begins afresh.
    #[test]
    fn a_refusal_stays_at_the_shortcut_it_was_for() {
        let action = HotkeyAction::NextValue;
        let wanted = DEFAULTS.chord(HotkeyAction::PreviousValue);
        let refusals = [
            ShortcutChange::Refused(Refused {
                action,
                chord: wanted,
                why: Refusal::SameAs(HotkeyAction::PreviousValue),
            }),
            ShortcutChange::Taken { chord: wanted },
            ShortcutChange::NotRegistered {
                chord: wanted,
                code: 5,
            },
        ];
        for refusal in refusals {
            let mut page = waiting(action);
            page.press(NewKey::Other, &|| ChordHeld::Chord(wanted));
            assert_eq!(page.answered(action, &refusal, None), None);
            let row = row_of(&page, action);
            assert_eq!(row.keys, i18n::chord(DEFAULTS.chord(action)));
            assert!(row.note.contains(&i18n::chord(wanted)), "{}", row.note);
            assert_eq!(row.weight, Weight::Bad);
            assert!(page.begin(3));
            assert!(row_of(&page, action).note.is_empty());
        }
    }

    #[test]
    fn a_change_that_was_not_saved_or_not_checked_is_not_said_as_a_whole_one() {
        let action = HotkeyAction::NextValue;
        let wanted = chord("Alt+Shift+M");
        let bindings = DEFAULTS.with(&[(action, wanted)]).0;
        let mut page = waiting(action);
        page.press(NewKey::Other, &|| ChordHeld::Chord(wanted));
        let told = page
            .answered(action, &changed(bindings), Some(String::from("Not saved.")))
            .expect("said");
        assert!(!told.whole && told.said.ends_with("Not saved."), "{told:?}");

        let unchecked = ShortcutChange::Changed {
            bindings,
            also: Vec::new(),
            unchecked: Some(ShortcutsUnavailable::CouldNotStart),
            risk: None,
        };
        let told = page.answered(action, &unchecked, None).expect("said");
        assert!(!told.whole);
    }

    /// One goes back by its button, which is there only for one that was changed.
    #[test]
    fn the_default_is_given_back_to_the_one_that_was_asked_for() {
        let action = HotkeyAction::RestartPack;
        let mine = DEFAULTS.with(&[(action, chord("Ctrl+Alt+Win+0"))]).0;
        let mut page = page_with(now(mine));
        let restorable: Vec<bool> = page
            .rows()
            .iter()
            .map(|row| !row.restore.is_empty())
            .collect();
        assert_eq!(restorable.iter().filter(|one| **one).count(), 1);
        assert_eq!(page.restore(at(&page, action)), Some(action));
        assert_eq!(page.restore(0), None, "one change at a time");
        let told = page
            .answered(action, &changed(DEFAULTS), None)
            .expect("said");
        assert!(told.said.contains("again"), "{}", told.said);
        assert!(!page.changed());
    }

    #[test]
    fn every_default_is_given_back_only_where_one_is_not_the_default() {
        assert!(!page().restore_all(), "they are the defaults");
        let other = DEFAULTS
            .with(&[(HotkeyAction::NextValue, chord("Ctrl+Shift+X"))])
            .0;
        let mut page = page_with(now(other));
        assert!(page.begin(0));
        assert!(page.restore_all(), "a new one is waited for");
        assert!(page.rows().iter().all(|row| !row.waits));
        page.stands(now(DEFAULTS));
        assert!(!page.changed());

        let told = all_restored(None);
        assert!(told.whole);
        let not_kept = all_restored(Some(String::from("The disk is full.")));
        assert!(!not_kept.whole);
        assert_eq!(not_kept.said, format!("{} The disk is full.", told.said));
    }

    /// What is wrong with a shortcut in use stands under it - and not under one
    /// changed since it was registered, of which nothing is known.
    #[test]
    fn a_shortcut_that_does_nothing_here_says_so_and_why() {
        let action = HotkeyAction::NextValue;
        let held = DEFAULTS.chord(action);
        let outcome = |chord, outcome| ShortcutsNow {
            bindings: DEFAULTS,
            registered: vec![(action, chord, outcome)],
            desktop: None,
        };
        let failed = ShortcutRegistration::Failed { code: 5 };
        for (said, label) in [
            (ShortcutRegistration::Taken, ShortcutsLabel::Taken),
            (failed, ShortcutsLabel::NotRegistered),
            (
                ShortcutRegistration::NotGiven,
                ShortcutsLabel::NotRegistered,
            ),
        ] {
            let row = row_of(&page_with(outcome(held, said)), action);
            assert_eq!(row.note, i18n::shortcuts_label(label));
            assert_eq!(row.weight, Weight::Bad);
        }
        let since = outcome(chord("Alt+Shift+M"), ShortcutRegistration::Taken);
        assert!(row_of(&page_with(since), action).note.is_empty());
    }

    #[test]
    fn what_a_shortcut_takes_from_every_program_stands_under_it() {
        fn every_key_types(_: HotkeyChord) -> Option<char> {
            Some('x')
        }
        let action = HotkeyAction::NextValue;
        for (keys, types, risk) in [
            (
                "Shift+Z",
                no_layout as fn(_) -> _,
                ChordRisk::NoCommandModifier,
            ),
            (
                "Ctrl+Alt+Q",
                every_key_types,
                ChordRisk::TypesCharacter('x'),
            ),
        ] {
            let bare = chord(keys);
            let mut page = ShortcutsPage::new(DEFAULTS, ChangedIn::Page, does, types);
            page.stands(now(DEFAULTS.with(&[(action, bare)]).0));
            let row = row_of(&page, action);
            assert_eq!(row.note, i18n::shortcut_risk(bare, risk));
            assert_eq!(row.weight, Weight::Warn);
        }
    }

    /// Where a desktop gives the shortcuts out, the page shows what it gave and
    /// begins nothing.
    #[test]
    fn over_a_desktop_the_page_only_shows_what_it_gave() {
        let given = |words: &str, chord| GivenShortcut {
            words: words.to_owned(),
            chord,
        };
        let desktop = |waiting| DesktopNow {
            given: vec![
                (HotkeyAction::NextValue, given("odd words", None)),
                (
                    HotkeyAction::SkipValue,
                    given("", Some(chord("Ctrl+Alt+S"))),
                ),
            ],
            waiting,
            standing: waiting.then(|| String::from("Choose them.")),
        };
        let over = |waiting| ShortcutsNow {
            desktop: Some(desktop(waiting)),
            ..now(DEFAULTS)
        };
        for changed_in in [ChangedIn::Desktop, ChangedIn::Page] {
            let mut page = empty(changed_in);
            page.stands(over(true));
            assert_eq!(page.standing(), "Choose them.");
            assert_eq!(
                page.intro(),
                i18n::shortcuts_label(ShortcutsLabel::IntroDesktop)
            );
            assert!(page.rows().iter().all(|row| row.note.is_empty()));
            page.given(desktop(false));
            assert_eq!(page.standing(), "");
            assert_eq!(row_of(&page, HotkeyAction::NextValue).keys, "odd words");
            assert_eq!(
                row_of(&page, HotkeyAction::SkipValue).keys,
                i18n::chord(chord("Ctrl+Alt+S"))
            );
            let none = row_of(&page, HotkeyAction::RestartPack);
            assert!(none.keys.is_empty() && none.weight == Weight::Bad);
            // What this version does not do was never asked for.
            assert_eq!(
                page.rows().len(),
                HotkeyAction::ALL
                    .into_iter()
                    .filter(|one| does(*one))
                    .count()
            );
            assert!(!page.begin(0) && page.restore(0).is_none() && !page.changed());
        }
    }

    #[test]
    fn where_the_keys_cannot_be_read_the_page_sends_a_person_to_the_file() {
        let mut page = empty(ChangedIn::File);
        page.stands(now(DEFAULTS));
        assert_eq!(
            page.intro(),
            i18n::shortcuts_label(ShortcutsLabel::IntroFile)
        );
        assert!(!page.begin(0));
        assert!(page.rows().iter().all(|row| !row.keys.is_empty()));
    }

    #[test]
    fn an_answer_that_came_too_late_says_only_what_is_news() {
        let action = HotkeyAction::NextValue;
        let late = |change: &ShortcutChange, not_saved: Option<&str>| {
            told_late(DEFAULTS, action, change, not_saved.map(String::from))
        };
        assert!(late(&ShortcutChange::AlreadySo, None).is_empty());
        assert_eq!(late(&ShortcutChange::AlreadySo, Some("No.")), ["No."]);
        let wanted = chord("Alt+Shift+M");
        let new = late(&changed(DEFAULTS.with(&[(action, wanted)]).0), None);
        assert!(new[0].contains("is now"), "{new:?}");
        let back = late(&changed(DEFAULTS), None);
        assert!(back[0].contains("again"), "{back:?}");
        assert_eq!(
            late(&ShortcutChange::Taken { chord: wanted }, None).len(),
            1
        );
    }

    /// What a person and the worker can do to the page, in any order.
    #[derive(Debug, Clone)]
    enum Happens {
        Click(usize),
        GivenBack,
        Press(NewKey, ChordHeld),
        Leave,
        Restore(usize),
        Answer(bool),
    }

    fn happens() -> impl Strategy<Value = Happens> {
        let held = prop_oneof![
            Just(ChordHeld::NoKey),
            Just(ChordHeld::SeveralKeys),
            Just(ChordHeld::Unknown),
            Just(ChordHeld::Chord(DEFAULTS.chord(HotkeyAction::NextPack))),
            Just(ChordHeld::Chord(DEFAULTS.chord(HotkeyAction::NextValue))),
        ];
        let key = prop_oneof![
            Just(NewKey::Escape),
            Just(NewKey::Modifier),
            Just(NewKey::Other)
        ];
        prop_oneof![
            (0_usize..20).prop_map(Happens::Click),
            Just(Happens::GivenBack),
            (key, held).prop_map(|(key, held)| Happens::Press(key, held)),
            Just(Happens::Leave),
            (0_usize..20).prop_map(Happens::Restore),
            any::<bool>().prop_map(Happens::Answer),
        ]
    }

    proptest! {
        /// Whatever happens in whatever order, the page never waits for two
        /// shortcuts, never asks for a change while one is under way, and the
        /// worker is asked exactly once for each it is asked for.
        #[test]
        fn one_shortcut_at_a_time_whatever_a_person_does(
            all in proptest::collection::vec(happens(), 0..60)
        ) {
            let mut page = page();
            let mut under_way: Option<HotkeyAction> = None;
            for one in all {
                match one {
                    Happens::Click(row) => {
                        let begun = page.begin(row);
                        prop_assert!(!(begun && under_way.is_some()));
                    }
                    Happens::GivenBack => page.given_back(now(DEFAULTS)),
                    Happens::Press(key, held) => {
                        if let Pressed::Chosen { action, .. } = page.press(key, &|| held) {
                            prop_assert!(under_way.replace(action).is_none());
                        }
                    }
                    Happens::Leave => page.stop(),
                    Happens::Restore(row) => {
                        if let Some(action) = page.restore(row) {
                            prop_assert!(under_way.replace(action).is_none());
                        }
                    }
                    Happens::Answer(kept) => {
                        if let Some(action) = under_way.take() {
                            let chord = DEFAULTS.chord(action);
                            let answer = if kept {
                                changed(DEFAULTS)
                            } else {
                                ShortcutChange::Taken { chord }
                            };
                            prop_assert_eq!(page.answered(action, &answer, None).is_some(), kept);
                        }
                    }
                }
                let rows = page.rows();
                prop_assert!(rows.iter().filter(|row| row.waits).count() <= 1);
                prop_assert!(!(page.waits() && under_way.is_some()));
            }
        }
    }
}
