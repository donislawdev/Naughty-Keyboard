//! Taking the shortcuts, and naming them once the desktop or the system has answered:
//! the methods of the worker that register the table in effect, say what came of it, and
//! put the words that name the shortcuts on the palette. Giving them back for the
//! shortcuts window belongs here too, as do changing one of them there and telling that
//! window what a desktop holds.

use nkb_adapters::i18n;
use nkb_app::{Ended, ShortcutChange};
use nkb_core::hotkeys::{Bindings, HotkeyAction, HotkeyChord};

use super::command::{ShortcutsNow, Told};
use super::view::{Legend, ValueBand, View, legend_of};
use super::worker::{Carried, Worker};

impl Worker<'_> {
    /// The shortcuts window is opening: the shortcuts are given back, and the window is
    /// told the table it edits.
    ///
    /// Where a desktop holds them nothing is given back - see the module - so the palette
    /// is not redrawn and the answer says what the desktop gave instead.
    pub(super) fn pause(&mut self) -> Carried {
        let desktop = self.hold.desktop_now();
        let given_back = desktop.is_none();
        if given_back {
            self.hold.pause();
        }
        Carried {
            view: given_back.then(|| self.view(Vec::new(), ValueBand::Keep, None)),
            told: Some(Told::Paused(ShortcutsNow {
                bindings: self.in_effect().0,
                registered: self.hold.registered.clone(),
                desktop,
            })),
            ..Carried::default()
        }
    }

    /// One whole change of a shortcut, carried out here because the settings of
    /// the run live here (`D84`) and a save may take seconds: consider, a trial
    /// registration, save.
    pub(super) fn change_shortcut(
        &mut self,
        action: HotkeyAction,
        chord: Option<HotkeyChord>,
    ) -> Carried {
        let (change, said) = self.memory.kept.borrow_mut().change_shortcut(
            self.memory.store,
            self.hold.registrar,
            self.defaults,
            self.types,
            action,
            chord,
        );
        let not_saved = said.and_then(|message| {
            i18n::settings_message(&message, &self.memory.file, &self.memory.bindings.get())
        });
        // The window pauses before it changes anything, so this is never
        // reached in the product. If it ever were, what is held would no
        // longer be the table in effect - so it is taken again at once rather
        // than left to disagree.
        let view = (matches!(change, ShortcutChange::Changed { .. }) && self.hold.live().is_some())
            .then(|| self.resume());
        Carried {
            view,
            told: Some(Told::Shortcut {
                action,
                change,
                not_saved,
            }),
            ..Carried::default()
        }
    }

    /// What the shortcuts window is told when the desktop's hold changed, and `None`
    /// where no desktop holds the shortcuts.
    pub(super) fn given_news(&self) -> Option<Told> {
        self.hold.desktop_now().map(Told::Given)
    }

    /// The thread behind the shortcuts has ended, and the palette's view of it.
    ///
    /// `ShortcutsGone` always has a sentence, and the window is up: the stop flag
    /// was not set, or the loop would have stopped. Every view says it from now on,
    /// as it says any reason nothing is held, until a resume holds them again.
    pub(super) fn listener_gone(&mut self) -> View {
        let why = i18n::ended(Ended::ShortcutsGone).into_iter().collect();
        self.hold.lose(why);
        // No shortcut works from now on, so a minimized palette comes back to
        // say it (`UX-GUI-101`).
        self.view(Vec::new(), ValueBand::Keep, None).comes_back()
    }

    /// Takes the shortcuts the settings give now, and the palette's view of
    /// it - with the words naming them, which may have changed.
    ///
    /// What the file wishes and cannot have is said again: it is still true,
    /// and the tester may just have looked at it in the window.
    pub(super) fn resume(&mut self) -> View {
        self.resume_after(Vec::new())
    }

    /// [`Worker::resume`], with `lines` said before what it has to say.
    pub(super) fn resume_after(&mut self, mut lines: Vec<String>) -> View {
        let (bindings, refused) = self.in_effect();
        lines.extend(
            refused.iter().filter_map(|message| {
                i18n::settings_message(message, &self.memory.file, &bindings)
            }),
        );
        lines.extend(self.take(bindings));
        let legend = self.naming(bindings);
        self.view(lines, ValueBand::Keep, Some(legend))
    }

    /// The words that name the shortcuts, with what the desktop gave where it
    /// chose the chords. The table they follow is the one every sentence of the
    /// palette reads from now on, and it is never saved or registered.
    pub(super) fn naming(&mut self, asked: Bindings) -> Legend {
        let (shown, apart) = self.hold.as_given(asked);
        self.memory.bindings.set(shown);
        Legend {
            links: self.hold.links(),
            ..legend_of(&shown, &apart)
        }
    }

    /// Registers `bindings` in place of whatever is held, and what is worth
    /// saying about it - with the route asked for at start, the first time
    /// the shortcuts are held.
    pub(super) fn take(&mut self, bindings: Bindings) -> Vec<String> {
        let lines = self.hold.take(&bindings);
        self.with_the_route(lines, bindings)
    }

    /// What the palette draws when the desktop has answered the shortcuts it was
    /// asked for: the legend of the table, as after a resume.
    pub(super) fn answered(&mut self, lines: Vec<String>) -> View {
        let asked = self.in_effect().0;
        let legend = self.naming(asked);
        let lines = self.with_the_route(lines, self.memory.bindings.get());
        self.view(lines, ValueBand::Keep, Some(legend))
    }

    /// `lines`, and what the route asked for at start adds once the shortcuts are
    /// held.
    fn with_the_route(&mut self, mut lines: Vec<String>, bindings: Bindings) -> Vec<String> {
        if self.hold.live().is_some()
            && let Some(route) = self.route.take()
        {
            // A system with no direct route starts in clipboard mode here,
            // rather than failing the first press.
            lines.extend(
                self.sequence
                    .choose_route(route, self.ports)
                    .iter()
                    .map(|message| i18n::message(message, &bindings)),
            );
        }
        lines
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use crate::live::command::Command;
    use crate::live::test_kit::{Registrar, a_store, chord, with_worker};
    use crate::live::view::legend;
    use nkb_app::ports::{SettingChange, ShortcutRegistration};

    /// 🔴 The whole change: tried alone and released, saved, told to the
    /// window - and registered, with the words naming it, when the window
    /// closes.
    #[test]
    fn a_change_while_paused_is_tried_saved_told_and_taken_on_resume() {
        let store = a_store(false);
        let registrar = Registrar::default();
        with_worker(&store, &registrar, true, |worker, memory| {
            worker.carry_out(Command::Pause);
            let wanted = chord("Alt+Shift+M");

            let carried = worker.carry_out(Command::Shortcut {
                action: HotkeyAction::NextValue,
                chord: Some(wanted),
            });

            assert!(
                carried.view.is_none(),
                "the palette stays as it was until the resume"
            );
            let Some(Told::Shortcut {
                action,
                change: ShortcutChange::Changed { bindings, .. },
                not_saved: None,
            }) = carried.told
            else {
                panic!("the change was not told: {:?}", carried.told);
            };
            assert_eq!(action, HotkeyAction::NextValue);
            assert_eq!(bindings.chord(HotkeyAction::NextValue), wanted);
            assert_eq!(
                registrar.last_asked(),
                vec![(HotkeyAction::NextValue, wanted)],
                "the chord was tried alone"
            );
            assert_eq!(registrar.alive(), 0, "the trial kept the chord");
            assert_eq!(
                *store.saved.borrow(),
                vec![SettingChange::Shortcut {
                    action: HotkeyAction::NextValue,
                    chord: Some(wanted),
                }]
            );

            let resumed = worker
                .carry_out(Command::Resume)
                .view
                .expect("the palette is drawn again");
            assert_eq!(registrar.last_asked(), bindings.as_slice());
            assert_eq!(registrar.alive(), 1);
            assert_eq!(
                memory.bindings.get(),
                bindings,
                "sentences would name the old table"
            );
            assert_eq!(
                resumed.legend,
                Some(legend(&bindings)),
                "the hint bar and the empty value band would name the old shortcut"
            );
            assert!(
                resumed
                    .legend
                    .as_ref()
                    .is_some_and(|words| words.no_value.contains(&i18n::chord(wanted))),
                "{:?}",
                resumed.legend
            );
        });
    }

    /// A chord another program holds is refused, nothing is saved, and the
    /// palette takes back the table it had.
    #[test]
    fn a_chord_another_program_holds_is_refused_and_the_table_stays() {
        let store = a_store(false);
        let registrar = Registrar::default();
        registrar.taken.borrow_mut().push(chord("Alt+Shift+M"));
        with_worker(&store, &registrar, true, |worker, _| {
            worker.carry_out(Command::Pause);

            let told = worker
                .carry_out(Command::Shortcut {
                    action: HotkeyAction::NextValue,
                    chord: Some(chord("Alt+Shift+M")),
                })
                .told;

            assert_eq!(
                told,
                Some(Told::Shortcut {
                    action: HotkeyAction::NextValue,
                    change: ShortcutChange::Taken {
                        chord: chord("Alt+Shift+M")
                    },
                    not_saved: None,
                })
            );
            assert!(store.saved.borrow().is_empty());
            worker.carry_out(Command::Resume);
            assert_eq!(
                registrar.last_asked(),
                nkb_adapters::default_bindings().as_slice()
            );
        });
    }

    /// A resume says what the system would not give, chord by chord - and
    /// remembers it for the next time the window opens.
    #[test]
    fn a_resume_says_what_is_taken_and_the_next_pause_tells_the_window() {
        let store = a_store(false);
        let registrar = Registrar::default();
        let previous = nkb_adapters::default_bindings().chord(HotkeyAction::PreviousValue);
        with_worker(&store, &registrar, true, |worker, _| {
            worker.carry_out(Command::Pause);
            registrar.taken.borrow_mut().push(previous);

            let resumed = worker.carry_out(Command::Resume).view.expect("drawn");
            assert_eq!(
                resumed.messages,
                vec![
                    i18n::registration(
                        &ShortcutRegistration::Taken,
                        HotkeyAction::PreviousValue,
                        previous
                    )
                    .expect("a taken shortcut is said")
                ]
            );

            let Some(Told::Paused(now)) = worker.carry_out(Command::Pause).told else {
                panic!("a pause tells the window the table");
            };
            assert!(now.registered.contains(&(
                HotkeyAction::PreviousValue,
                previous,
                ShortcutRegistration::Taken
            )));
        });
    }

    /// The window pauses before it changes anything. If a change ever came
    /// while held, what is held would stop being the table in effect - so it
    /// is taken again at once, the old set released first.
    #[test]
    fn a_change_while_held_is_taken_at_once_releasing_the_old_set_first() {
        let store = a_store(false);
        let registrar = Registrar::default();
        with_worker(&store, &registrar, true, |worker, _| {
            let carried = worker.carry_out(Command::Shortcut {
                action: HotkeyAction::NextValue,
                chord: Some(chord("Alt+Shift+M")),
            });
            let view = carried.view.expect("the palette follows the new table");
            assert!(view.legend.is_some());
            assert_eq!(
                registrar
                    .last_asked()
                    .iter()
                    .find(|(action, _)| *action == HotkeyAction::NextValue)
                    .map(|(_, chord)| *chord),
                Some(chord("Alt+Shift+M"))
            );
            assert_eq!(
                registrar.alive_when_asked.borrow().last(),
                Some(&0),
                "the old set still held its chords when the new one was asked for"
            );
            assert_eq!(registrar.alive(), 1);
        });
    }
}
