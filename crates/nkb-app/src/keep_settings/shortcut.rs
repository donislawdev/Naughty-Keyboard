//! Changing one shortcut on the settings page: what the change would come to,
//! whether the system gives the chord, and only then the save (K5). And all of
//! them back to their defaults.

use nkb_core::hotkeys::{Bindings, ChordRisk, HotkeyAction, HotkeyChord, Refusal, Refused};

use super::{KeptSettings, SettingsMessage, wish};
use crate::ports::{
    DesktopRefusal, HotkeyRegistrar, SettingChange, SettingsStore, ShortcutRegistration,
    ShortcutsUnavailable,
};

impl KeptSettings {
    /// What giving `action` the shortcut `chord` - or its default back, for
    /// `None` - would come to, before anything is saved (K5).
    ///
    /// The table the page shows after the change is the table the
    /// next start computes from the file the change leaves behind - the same
    /// rule, [`Bindings::with`] over the file's wishes. What may be refused is
    /// decided BEFORE that, against the table in use NOW:
    ///
    /// - a chord another action answers to now - recorded, or the default a
    ///   restore asks for - refused, naming that action, rather than taken from
    ///   it. The tester gives the other action something else first.
    ///
    /// A chord that takes a key or a character from every application is
    /// given: the caller says what it takes ([`Bindings::risk`], `D189`).
    ///
    /// 🔴 Not left to [`Bindings::with`], and measured why: it sends back the
    /// later of two wishes in the order of [`HotkeyAction::ALL`], not the
    /// order of the file, so a recording that clashed with a swap two actions
    /// had made unravelled the swap and named an action that no longer held
    /// the chord (the exhaustive test below found it).
    ///
    /// Once the chord is free the change can only GIVE: the chord the action
    /// leaves may let another action's wish in the file come true. That is
    /// the file's own wish and it happens, but it is named in `also`, because
    /// a row that changes without being touched looks like a fault.
    ///
    /// ⚠️ `AlreadySo` for a RESTORE does not prove the file holds no key for
    /// the action: a value that did not read as a shortcut is not in the
    /// settings at all. The caller may save the restore anyway - the store
    /// writes nothing when the key is not there.
    #[must_use]
    pub fn consider(
        &self,
        defaults: Bindings,
        action: HotkeyAction,
        chord: Option<HotkeyChord>,
    ) -> Considered {
        let refuse = |chord, why| Considered::Refused(Refused { action, chord, why });
        let (now, _) = defaults.with(&self.settings.shortcuts);
        let default = defaults.chord(action);
        let wanted = chord.unwrap_or(default);
        if let Some(holder) = HotkeyAction::ALL
            .iter()
            .copied()
            .find(|other| *other != action && now.chord(*other) == wanted)
        {
            return refuse(wanted, Refusal::SameAs(holder));
        }
        let mut after = self.settings.shortcuts.clone();
        wish(&mut after, action, chord);
        let (next, _) = defaults.with(&after);
        let in_file = self
            .settings
            .shortcuts
            .iter()
            .find_map(|(wished, held)| (*wished == action).then_some(*held));
        // A default the file does not name needs no key saying it.
        let file_says_it = in_file == chord || (in_file.is_none() && chord == Some(default));
        if next == now && file_says_it {
            return Considered::AlreadySo;
        }
        Considered::Gives {
            bindings: next,
            also: HotkeyAction::ALL
                .iter()
                .copied()
                .filter(|other| *other != action && next.chord(*other) != now.chord(*other))
                .collect(),
        }
    }

    /// Gives `action` the shortcut `chord` - or its default back, for `None` -
    /// when it can be had, and remembers it (K5).
    ///
    /// Three steps, in an order that is the point:
    ///
    /// 1. [`KeptSettings::consider`] - a chord refused there is refused here,
    ///    and nothing is asked of the system.
    /// 2. The system is asked whether the chord can be registered, by
    ///    registering it alone and releasing it at once. A chord another
    ///    program holds is refused BEFORE anything is saved, so the file never
    ///    names a shortcut that will not respond. A chord of the program's own
    ///    is never asked about, so the answer is about other programs: one that
    ///    another action has was refused above, and for the one this action
    ///    has already our own registration would answer `Taken`.
    /// 3. The change is kept: in effect at once, saved when it can be.
    ///
    /// 🔴 The trial registration is released before this returns. A handle
    /// kept past it would hold the chord against the palette's own
    /// registration that follows.
    ///
    /// A restore that changes nothing is still saved (`D89`): the key it is
    /// meant to clear may be one that did not read as a shortcut, which the
    /// settings cannot see and the store removes.
    ///
    /// The second value is a failure to save, of a kind not said before.
    pub fn change_shortcut(
        &mut self,
        store: &dyn SettingsStore,
        registrar: &dyn HotkeyRegistrar,
        defaults: Bindings,
        types: &dyn Fn(HotkeyChord) -> Option<char>,
        action: HotkeyAction,
        chord: Option<HotkeyChord>,
    ) -> (ShortcutChange, Option<SettingsMessage>) {
        let change = SettingChange::Shortcut { action, chord };
        let (bindings, also) = match self.consider(defaults, action, chord) {
            Considered::Refused(refused) => return (ShortcutChange::Refused(refused), None),
            Considered::AlreadySo => {
                let said = chord.is_none().then(|| self.keep(store, change)).flatten();
                return (ShortcutChange::AlreadySo, said);
            }
            Considered::Gives { bindings, also } => (bindings, also),
        };
        let wanted = bindings.chord(action);
        let (now, _) = defaults.with(&self.settings.shortcuts);
        let unchecked = if wanted == now.chord(action) {
            None
        } else {
            match trial(registrar, action, wanted) {
                Trial::Free => None,
                Trial::Taken => return (ShortcutChange::Taken { chord: wanted }, None),
                Trial::Failed { code } => {
                    return (
                        ShortcutChange::NotRegistered {
                            chord: wanted,
                            code,
                        },
                        None,
                    );
                }
                Trial::Unchecked(why) => Some(why),
            }
        };
        let said = self.keep(store, change);
        (
            ShortcutChange::Changed {
                bindings,
                also,
                unchecked,
                risk: defaults.risk(wanted, types),
            },
            said,
        )
    }

    /// Gives every action its default shortcut back.
    ///
    /// Not one after another through [`Self::change_shortcut`]: of two actions
    /// that swapped their shortcuts neither could be the first, because the
    /// other one holds its default. No default is tried with the system either.
    /// One that another program holds is still the default, as it is in a new
    /// installation, and the registration that follows says who has it.
    ///
    /// The answer is a failure to save, of a kind not said before.
    pub fn default_shortcuts(&mut self, store: &dyn SettingsStore) -> Option<SettingsMessage> {
        self.keep(store, SettingChange::DefaultShortcuts)
    }
}

/// What the system said about one chord registered on trial.
enum Trial {
    Free,
    Taken,
    Failed {
        code: u32,
    },
    /// Nothing could be registered at all, so nobody knows.
    Unchecked(ShortcutsUnavailable),
}

/// Registers `chord` alone for `action` and releases it before answering.
///
/// A set with no outcome for its one binding is a registrar that broke its
/// promise (one outcome per binding). It answers `Unchecked` rather than
/// `Free`, so the change goes through saying it was not checked instead of
/// claiming a check that never happened.
fn trial(registrar: &dyn HotkeyRegistrar, action: HotkeyAction, chord: HotkeyChord) -> Trial {
    let live = match registrar.register(&[(action, chord)]) {
        Ok(live) => live,
        Err(why) => return Trial::Unchecked(why),
    };
    let outcome = live.outcomes().first().map(|(_, outcome)| *outcome);
    // Released HERE, before anything else happens - the doc comment of
    // `change_shortcut` says why.
    drop(live);
    match outcome {
        Some(ShortcutRegistration::Registered) => Trial::Free,
        Some(ShortcutRegistration::Taken) => Trial::Taken,
        Some(ShortcutRegistration::Failed { code }) => Trial::Failed { code },
        // A desktop that chooses the chords never says one is taken, and a
        // chord it did not give is no answer about the chord: it is not checked.
        Some(ShortcutRegistration::NotGiven) => {
            Trial::Unchecked(ShortcutsUnavailable::Desktop(DesktopRefusal::NothingGiven))
        }
        None => Trial::Unchecked(ShortcutsUnavailable::CouldNotStart),
    }
}

/// What came of changing one shortcut - [`KeptSettings::change_shortcut`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShortcutChange {
    /// Nothing to change. A restore was still handed to the store (`D89`).
    AlreadySo,
    /// Refused before the system was asked - the same refusals the palette
    /// says about the settings file. Nothing saved.
    Refused(Refused),
    /// Another program holds the chord. Nothing saved.
    Taken { chord: HotkeyChord },
    /// The system refused the chord for another reason, with its raw code.
    /// Nothing saved.
    NotRegistered { chord: HotkeyChord, code: u32 },
    /// In effect now, and saved unless the second value of
    /// [`KeptSettings::change_shortcut`] says otherwise. `bindings` is the
    /// table the palette registers from now on, `also`
    /// every other action whose chord moves with it. `unchecked` names why the
    /// system could not be asked whether the chord is free - `None` when it
    /// was asked, or when the action already answered to the chord. `risk`
    /// is what the action's new chord takes from every application, if
    /// anything - said in the colour of a risk (`D189`).
    Changed {
        bindings: Bindings,
        also: Vec<HotkeyAction>,
        unchecked: Option<ShortcutsUnavailable>,
        risk: Option<ChordRisk>,
    },
}

/// What changing one shortcut would come to - [`KeptSettings::consider`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Considered {
    /// The action already answers to it and the file already says so -
    /// nothing to register and nothing to save.
    AlreadySo,
    /// The table the change gives, and every OTHER action whose shortcut
    /// moves with it.
    Gives {
        bindings: Bindings,
        also: Vec<HotkeyAction>,
    },
    /// Not possible, and why - the same refusals the palette says about the
    /// settings file.
    Refused(Refused),
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use std::cell::RefCell;

    use super::super::tests::FakeStore;
    use super::*;
    use crate::ports::{SaveError, Settings, SettingsLoad};

    // ---- changing one shortcut (K5) ------------------------------------------

    fn chord(text: &str) -> HotkeyChord {
        HotkeyChord::parse(text).unwrap_or_else(|error| panic!("{text}: {error:?}"))
    }

    const DEFAULTS: Bindings = Bindings::defaults(nkb_core::hotkeys::Convention::Windows);

    fn no_layout(_: HotkeyChord) -> Option<char> {
        None
    }

    fn wishing(shortcuts: Vec<(HotkeyAction, HotkeyChord)>) -> KeptSettings {
        KeptSettings::open(&FakeStore::loading(SettingsLoad::Read {
            settings: Settings {
                shortcuts,
                ..Settings::default()
            },
            notes: Vec::new(),
        }))
        .0
    }

    #[test]
    fn a_free_chord_is_given_saved_and_then_already_so() {
        let store = FakeStore::loading(SettingsLoad::Absent);
        let (mut kept, _) = KeptSettings::open(&store);
        let wanted = chord("Alt+Shift+M");
        let Considered::Gives { bindings, also } =
            kept.consider(DEFAULTS, HotkeyAction::NextValue, Some(wanted))
        else {
            panic!("a free chord was not given");
        };
        assert_eq!(bindings.chord(HotkeyAction::NextValue), wanted);
        assert!(also.is_empty(), "{also:?}");

        let change = SettingChange::Shortcut {
            action: HotkeyAction::NextValue,
            chord: Some(wanted),
        };
        assert_eq!(kept.keep(&store, change.clone()), None);
        assert_eq!(store.saves(), vec![change]);
        assert_eq!(kept.bindings(DEFAULTS, &no_layout).0, bindings);
        assert_eq!(
            kept.consider(DEFAULTS, HotkeyAction::NextValue, Some(wanted)),
            Considered::AlreadySo
        );
    }

    /// Two that swapped cannot go back one at a time, and together they can.
    #[test]
    fn all_of_them_go_back_to_their_defaults_together_and_in_one_save() {
        let default = |action| DEFAULTS.chord(action);
        let (next, previous) = (HotkeyAction::NextValue, HotkeyAction::PreviousValue);
        let mut kept = wishing(vec![
            (next, default(previous)),
            (previous, default(next)),
            (HotkeyAction::RestartPack, chord("Ctrl+Alt+Win+0")),
        ]);
        assert!(matches!(
            kept.consider(DEFAULTS, next, None),
            Considered::Refused(_)
        ));
        let store = FakeStore::loading(SettingsLoad::Absent);
        assert_eq!(kept.default_shortcuts(&store), None);
        assert_eq!(kept.bindings(DEFAULTS, &no_layout).0, DEFAULTS);
        assert_eq!(store.saves(), vec![SettingChange::DefaultShortcuts]);
    }

    #[test]
    fn a_chord_another_action_holds_is_refused_and_the_holder_named() {
        // Held by default, and held by a wish in the file - the recording is
        // wished last, so it never takes the chord, wherever its own key
        // stands in the file.
        let kept = wishing(vec![
            (HotkeyAction::NextValue, chord("Ctrl+Alt+Win+N")),
            (HotkeyAction::PreviousValue, chord("Alt+Shift+M")),
        ]);
        for (wanted, holder) in [
            ("Alt+Shift+R", HotkeyAction::RepeatLast),
            ("Alt+Shift+M", HotkeyAction::PreviousValue),
        ] {
            assert_eq!(
                kept.consider(DEFAULTS, HotkeyAction::NextValue, Some(chord(wanted))),
                Considered::Refused(Refused {
                    action: HotkeyAction::NextValue,
                    chord: chord(wanted),
                    why: Refusal::SameAs(holder),
                }),
                "{wanted}"
            );
        }
    }

    #[test]
    fn a_chord_that_takes_a_key_or_a_character_is_given_and_says_what_it_takes() {
        let polish = |wanted: HotkeyChord| (wanted == chord("Ctrl+Alt+A")).then_some('\u{105}');
        for (wanted, risk) in [
            ("Shift+Q", ChordRisk::NoCommandModifier),
            ("Ctrl+Alt+A", ChordRisk::TypesCharacter('\u{105}')),
        ] {
            let registrar = FakeRegistrar::answering(Ok(ShortcutRegistration::Registered));
            let store = FakeStore::loading(SettingsLoad::Absent);
            let (mut kept, _) = KeptSettings::open(&store);
            let (change, said) = kept.change_shortcut(
                &store,
                &registrar,
                DEFAULTS,
                &polish,
                HotkeyAction::MarkOk,
                Some(chord(wanted)),
            );
            let ShortcutChange::Changed {
                bindings,
                risk: named,
                ..
            } = change
            else {
                panic!("{wanted} was not given: {change:?}");
            };
            assert_eq!(bindings.chord(HotkeyAction::MarkOk), chord(wanted));
            assert_eq!(named, Some(risk), "{wanted}");
            assert_eq!(said, None);
            assert_eq!(store.saves().len(), 1, "{wanted} is kept like any other");
        }
    }

    #[test]
    fn a_default_another_action_now_holds_is_not_taken_back_without_a_word() {
        // Next value moved away, so Previous value could take its default.
        let kept = wishing(vec![
            (HotkeyAction::NextValue, chord("Ctrl+Alt+Win+N")),
            (HotkeyAction::PreviousValue, chord("Alt+Shift+N")),
        ]);
        assert_eq!(
            kept.consider(DEFAULTS, HotkeyAction::NextValue, None),
            Considered::Refused(Refused {
                action: HotkeyAction::NextValue,
                chord: chord("Alt+Shift+N"),
                why: Refusal::SameAs(HotkeyAction::PreviousValue),
            })
        );
    }

    #[test]
    fn a_wish_in_the_file_that_a_change_lets_come_true_is_named() {
        // Previous value wants Next value's default - refused at start. Next
        // value records another chord, and the file's wish comes true.
        let kept = wishing(vec![(HotkeyAction::PreviousValue, chord("Alt+Shift+N"))]);
        let Considered::Gives { bindings, also } = kept.consider(
            DEFAULTS,
            HotkeyAction::NextValue,
            Some(chord("Alt+Shift+M")),
        ) else {
            panic!("the change was not given");
        };
        assert_eq!(also, vec![HotkeyAction::PreviousValue]);
        assert_eq!(
            bindings.chord(HotkeyAction::PreviousValue),
            chord("Alt+Shift+N")
        );
    }

    #[test]
    fn what_the_file_already_says_is_already_so_and_a_stale_wish_is_not() {
        let kept = wishing(Vec::new());
        assert_eq!(
            kept.consider(DEFAULTS, HotkeyAction::RepeatLast, None),
            Considered::AlreadySo
        );
        assert_eq!(
            kept.consider(
                DEFAULTS,
                HotkeyAction::RepeatLast,
                Some(chord("Alt+Shift+R"))
            ),
            Considered::AlreadySo,
            "recording the default the file does not name changes nothing"
        );
        // A refused wish stands in the file: recording the default replaces
        // it, so the next start stops saying it cannot be used.
        let stale = wishing(vec![(HotkeyAction::RepeatLast, chord("Alt+Shift+N"))]);
        assert!(matches!(
            stale.consider(
                DEFAULTS,
                HotkeyAction::RepeatLast,
                Some(chord("Alt+Shift+R"))
            ),
            Considered::Gives { .. }
        ));
    }

    /// Every file that wishes one of `choices` for each of `actions`.
    fn every_file(
        actions: [HotkeyAction; 3],
        choices: &[Option<HotkeyChord>],
    ) -> Vec<Vec<(HotkeyAction, HotkeyChord)>> {
        let mut files = vec![Vec::new()];
        for action in actions {
            files = files
                .iter()
                .flat_map(|file: &Vec<(HotkeyAction, HotkeyChord)>| {
                    choices.iter().map(move |wish| {
                        let mut file = file.clone();
                        file.extend(wish.map(|wish| (action, wish)));
                        file
                    })
                })
                .collect();
        }
        files
    }

    /// One change over one file. What the window shows must be what the file it
    /// saves gives the next start, and the change may move another action only
    /// onto its own wish.
    fn a_change_keeps_its_word(
        file: &[(HotkeyAction, HotkeyChord)],
        action: HotkeyAction,
        request: Option<HotkeyChord>,
    ) {
        let case = format!("{file:?} {action:?} {request:?}");
        let kept = wishing(file.to_vec());
        let now = kept.bindings(DEFAULTS, &no_layout).0;
        let mut after = kept.clone();
        after.apply(SettingChange::Shortcut {
            action,
            chord: request,
        });
        let next_start = after.bindings(DEFAULTS, &no_layout).0;
        match kept.consider(DEFAULTS, action, request) {
            Considered::AlreadySo => assert_eq!(next_start, now, "{case}"),
            Considered::Gives { bindings, also } => {
                assert_eq!(bindings, next_start, "{case}");
                let wanted = request.unwrap_or_else(|| DEFAULTS.chord(action));
                assert_eq!(bindings.chord(action), wanted, "{case}");
                for other in HotkeyAction::ALL.into_iter().filter(|it| *it != action) {
                    let moved = bindings.chord(other) != now.chord(other);
                    let wish = file
                        .iter()
                        .find_map(|(held, wish)| (*held == other).then_some(*wish));
                    assert_eq!(also.contains(&other), moved, "{other:?}: {case}");
                    assert!(
                        !moved || wish == Some(bindings.chord(other)),
                        "{other:?} moved off its own wish: {case}"
                    );
                }
            }
            Considered::Refused(refused) => {
                assert_eq!(refused.action, action);
                let Refusal::SameAs(holder) = refused.why;
                assert_ne!(holder, action);
                assert_eq!(now.chord(holder), refused.chord, "{case} {refused:?}");
            }
        }
    }

    #[test]
    fn whatever_the_file_wishes_a_change_shows_what_the_next_start_will_use() {
        // Three actions, six chords - their three defaults, two free ones and
        // one that is no global shortcut - over every file and every change.
        let actions = [
            HotkeyAction::NextValue,
            HotkeyAction::PreviousValue,
            HotkeyAction::RepeatLast,
        ];
        let pool = [
            chord("Alt+Shift+N"),
            chord("Alt+Shift+P"),
            chord("Alt+Shift+R"),
            chord("Ctrl+Alt+Win+X"),
            chord("Ctrl+Alt+Win+Y"),
            chord("Shift+Q"),
        ];
        let choices: Vec<Option<HotkeyChord>> = std::iter::once(None)
            .chain(pool.into_iter().map(Some))
            .collect();
        let mut cases = 0;
        for file in every_file(actions, &choices) {
            for action in actions {
                for request in &choices {
                    cases += 1;
                    a_change_keeps_its_word(&file, action, *request);
                }
            }
        }
        assert_eq!(cases, 7 * 7 * 7 * 3 * 7);
    }

    // ---- changing one shortcut for real: the trial registration (K5.3) ------

    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use crate::ports::{LiveShortcuts, Wait};

    /// A registrar that answers what a test dictates, keeps every set it was
    /// asked to register and counts the handles still alive - the trial must
    /// leave none behind.
    struct FakeRegistrar {
        answer: Result<ShortcutRegistration, ShortcutsUnavailable>,
        asked: RefCell<Vec<Vec<(HotkeyAction, HotkeyChord)>>>,
        alive: Arc<AtomicUsize>,
    }

    impl FakeRegistrar {
        fn answering(answer: Result<ShortcutRegistration, ShortcutsUnavailable>) -> Self {
            Self {
                answer,
                asked: RefCell::new(Vec::new()),
                alive: Arc::new(AtomicUsize::new(0)),
            }
        }
    }

    struct FakeLive {
        outcomes: Vec<(HotkeyAction, ShortcutRegistration)>,
        alive: Arc<AtomicUsize>,
    }

    impl Drop for FakeLive {
        fn drop(&mut self) {
            self.alive.fetch_sub(1, Ordering::SeqCst);
        }
    }

    impl LiveShortcuts for FakeLive {
        fn outcomes(&self) -> &[(HotkeyAction, ShortcutRegistration)] {
            &self.outcomes
        }
        fn next(&self, _: Duration) -> Wait {
            Wait::Nothing
        }
    }

    impl HotkeyRegistrar for FakeRegistrar {
        fn register(
            &self,
            bindings: &[(HotkeyAction, HotkeyChord)],
        ) -> Result<Box<dyn LiveShortcuts + Send>, ShortcutsUnavailable> {
            self.asked.borrow_mut().push(bindings.to_vec());
            let outcome = self.answer.clone()?;
            self.alive.fetch_add(1, Ordering::SeqCst);
            Ok(Box::new(FakeLive {
                outcomes: bindings
                    .iter()
                    .map(|(action, _)| (*action, outcome))
                    .collect(),
                alive: Arc::clone(&self.alive),
            }))
        }
    }

    /// A store that notes how many trial handles were alive at each save.
    struct Watching<'a> {
        inner: FakeStore,
        alive: &'a AtomicUsize,
        at_save: RefCell<Vec<usize>>,
    }

    impl SettingsStore for Watching<'_> {
        fn load(&self) -> SettingsLoad {
            self.inner.load()
        }
        fn save_first(&self, change: &SettingChange) -> Result<bool, SaveError> {
            self.at_save
                .borrow_mut()
                .push(self.alive.load(Ordering::SeqCst));
            self.inner.save_first(change)
        }
    }

    #[test]
    fn a_free_chord_is_tried_alone_released_and_only_then_saved() {
        let registrar = FakeRegistrar::answering(Ok(ShortcutRegistration::Registered));
        let store = Watching {
            inner: FakeStore::loading(SettingsLoad::Absent),
            alive: &registrar.alive,
            at_save: RefCell::new(Vec::new()),
        };
        let (mut kept, _) = KeptSettings::open(&store);
        let wanted = chord("Alt+Shift+M");

        let (change, said) = kept.change_shortcut(
            &store,
            &registrar,
            DEFAULTS,
            &no_layout,
            HotkeyAction::NextValue,
            Some(wanted),
        );

        let ShortcutChange::Changed {
            bindings,
            also,
            unchecked,
            risk,
        } = change
        else {
            panic!("a free chord was not given: {change:?}");
        };
        assert_eq!(bindings.chord(HotkeyAction::NextValue), wanted);
        assert!(also.is_empty());
        assert_eq!(unchecked, None, "the system was asked");
        assert_eq!(risk, None, "an Alt+Shift chord takes nothing");
        assert_eq!(said, None);
        assert_eq!(
            *registrar.asked.borrow(),
            vec![vec![(HotkeyAction::NextValue, wanted)]],
            "the chord is tried alone, for its own action"
        );
        assert_eq!(
            *store.at_save.borrow(),
            vec![0],
            "the trial still held the chord when the change was saved"
        );
        assert_eq!(registrar.alive.load(Ordering::SeqCst), 0);
        assert_eq!(
            store.inner.saves(),
            vec![SettingChange::Shortcut {
                action: HotkeyAction::NextValue,
                chord: Some(wanted),
            }]
        );
        assert_eq!(kept.bindings(DEFAULTS, &no_layout).0, bindings);
    }

    #[test]
    fn a_chord_the_system_will_not_give_is_refused_and_nothing_is_saved() {
        for (answer, expected) in [
            (
                ShortcutRegistration::Taken,
                ShortcutChange::Taken {
                    chord: chord("Alt+Shift+M"),
                },
            ),
            (
                ShortcutRegistration::Failed { code: 1400 },
                ShortcutChange::NotRegistered {
                    chord: chord("Alt+Shift+M"),
                    code: 1400,
                },
            ),
        ] {
            let registrar = FakeRegistrar::answering(Ok(answer));
            let store = FakeStore::loading(SettingsLoad::Absent);
            let (mut kept, _) = KeptSettings::open(&store);
            let before = kept.bindings(DEFAULTS, &no_layout).0;

            let (change, said) = kept.change_shortcut(
                &store,
                &registrar,
                DEFAULTS,
                &no_layout,
                HotkeyAction::NextValue,
                Some(chord("Alt+Shift+M")),
            );

            assert_eq!(change, expected);
            assert_eq!(said, None);
            assert!(store.saves().is_empty(), "{answer:?} was saved");
            assert_eq!(
                kept.bindings(DEFAULTS, &no_layout).0,
                before,
                "{answer:?} changed the table in effect"
            );
            assert_eq!(registrar.alive.load(Ordering::SeqCst), 0);
        }
    }

    #[test]
    fn a_refusal_never_reaches_the_system() {
        let registrar = FakeRegistrar::answering(Ok(ShortcutRegistration::Registered));
        let store = FakeStore::loading(SettingsLoad::Absent);
        let (mut kept, _) = KeptSettings::open(&store);

        let (change, _) = kept.change_shortcut(
            &store,
            &registrar,
            DEFAULTS,
            &no_layout,
            HotkeyAction::NextValue,
            Some(chord("Alt+Shift+R")),
        );

        assert_eq!(
            change,
            ShortcutChange::Refused(Refused {
                action: HotkeyAction::NextValue,
                chord: chord("Alt+Shift+R"),
                why: Refusal::SameAs(HotkeyAction::RepeatLast),
            })
        );
        assert!(registrar.asked.borrow().is_empty());
        assert!(store.saves().is_empty());
    }

    #[test]
    fn a_restore_that_changes_nothing_is_still_saved_and_a_recording_is_not() {
        // `D89`: the key a restore is meant to clear may not have read as a
        // shortcut, so the settings cannot see it - the store removes it.
        let registrar = FakeRegistrar::answering(Ok(ShortcutRegistration::Registered));
        let store = FakeStore::loading(SettingsLoad::Absent);
        let (mut kept, _) = KeptSettings::open(&store);

        let restored = kept.change_shortcut(
            &store,
            &registrar,
            DEFAULTS,
            &no_layout,
            HotkeyAction::RepeatLast,
            None,
        );
        assert_eq!(restored, (ShortcutChange::AlreadySo, None));
        assert_eq!(
            store.saves(),
            vec![SettingChange::Shortcut {
                action: HotkeyAction::RepeatLast,
                chord: None,
            }]
        );

        let recorded = kept.change_shortcut(
            &store,
            &registrar,
            DEFAULTS,
            &no_layout,
            HotkeyAction::RepeatLast,
            Some(chord("Alt+Shift+R")),
        );
        assert_eq!(recorded, (ShortcutChange::AlreadySo, None));
        assert_eq!(store.saves().len(), 1, "recording what is so was saved");
        assert!(
            registrar.asked.borrow().is_empty(),
            "nothing to change, nothing to ask"
        );
    }

    #[test]
    fn a_chord_the_action_already_answers_to_is_not_tried() {
        // Repeat last wants Next value's default and is refused at start, so it
        // answers to its own default. Recording that default replaces the stale
        // wish - a change - but the chord is the one it answers to: while held,
        // our own registration would call it Taken.
        let registrar = FakeRegistrar::answering(Ok(ShortcutRegistration::Taken));
        let store = FakeStore::loading(SettingsLoad::Absent);
        let mut kept = wishing(vec![(HotkeyAction::RepeatLast, chord("Alt+Shift+N"))]);

        let (change, _) = kept.change_shortcut(
            &store,
            &registrar,
            DEFAULTS,
            &no_layout,
            HotkeyAction::RepeatLast,
            Some(chord("Alt+Shift+R")),
        );

        assert!(
            matches!(
                change,
                ShortcutChange::Changed {
                    unchecked: None,
                    ..
                }
            ),
            "{change:?}"
        );
        assert!(registrar.asked.borrow().is_empty());
        assert_eq!(store.saves().len(), 1);
    }

    #[test]
    fn with_no_way_to_ask_the_change_goes_through_and_says_it_was_not_checked() {
        let why = ShortcutsUnavailable::Unsupported {
            system: String::from("macOS"),
        };
        let registrar = FakeRegistrar::answering(Err(why.clone()));
        let store = FakeStore::loading(SettingsLoad::Absent).failing_with(SaveError::Unwritable);
        let (mut kept, _) = KeptSettings::open(&store);

        let (change, said) = kept.change_shortcut(
            &store,
            &registrar,
            DEFAULTS,
            &no_layout,
            HotkeyAction::NextValue,
            Some(chord("Alt+Shift+M")),
        );

        assert!(
            matches!(&change, ShortcutChange::Changed { unchecked: Some(named), .. } if *named == why),
            "{change:?}"
        );
        assert_eq!(
            said,
            Some(SettingsMessage::NotSaved(SaveError::Unwritable)),
            "a save that failed is said, beside the change in effect"
        );
        assert_eq!(
            kept.bindings(DEFAULTS, &no_layout)
                .0
                .chord(HotkeyAction::NextValue),
            chord("Alt+Shift+M")
        );
    }

    /// A desktop that chooses the chords never says that one is held by somebody
    /// else, so a chord it did not give on trial is a chord nobody could check:
    /// the change goes through saying so, and is not refused as taken.
    #[test]
    fn a_chord_the_desktop_did_not_give_on_trial_goes_through_unchecked() {
        let registrar = FakeRegistrar::answering(Ok(ShortcutRegistration::NotGiven));
        let store = FakeStore::loading(SettingsLoad::Absent);
        let (mut kept, _) = KeptSettings::open(&store);

        let (change, _) = kept.change_shortcut(
            &store,
            &registrar,
            DEFAULTS,
            &no_layout,
            HotkeyAction::NextValue,
            Some(chord("Alt+Shift+M")),
        );

        let nothing = ShortcutsUnavailable::Desktop(DesktopRefusal::NothingGiven);
        assert!(
            matches!(&change, ShortcutChange::Changed { unchecked: Some(why), .. } if *why == nothing),
            "{change:?}"
        );
        assert_eq!(store.saves().len(), 1);
        assert_eq!(registrar.alive.load(Ordering::SeqCst), 0);
    }
}
