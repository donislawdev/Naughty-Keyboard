//! The choices of the settings (`D225`), carried out between presses: how the
//! windows look, the language they speak, and whether AI assistants may use the
//! catalogue.
//!
//! # Why the worker changes the language
//!
//! A press writes its sentences here, so a language changed between two presses
//! never cuts a sentence in half, and a value on its way into the field is not
//! held up by a file being read. The palette is drawn again from what the worker
//! holds - the value sent last too - and then the window is told, on the thread
//! that owns the windows, which says every other word again there.

use nkb_adapters::boundary_text::BoundaryWords;
use nkb_app::keep_settings::ChangeSaved;
use nkb_app::ports::SettingChange;

use super::command::Told;
use super::view::{ValueBand, value_band};
use super::worker::{Carried, Worker};
use crate::spoken::speak_chosen;

/// What came of one choice in the settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsNews {
    /// A theme or a size, which the windows have whether or not it was saved.
    Look(ChangeSaved),
    /// The windows speak the language chosen - by its code, `None` for the one
    /// of the system - whether or not that was saved.
    Language {
        chosen: Option<String>,
        saved: ChangeSaved,
    },
    /// Assistants were allowed or refused. In effect only when it was saved,
    /// because `nkb` reads the file, so the page reads it too.
    Assistants(ChangeSaved),
}

impl Worker<'_> {
    /// Speaks the language with the code `chosen`, or the one of the system,
    /// and draws the palette in it.
    pub(super) fn speak(&mut self, chosen: Option<String>) -> Carried {
        let saved = self.save_now(SettingChange::Language(chosen.clone()));
        speak_chosen(chosen.as_deref());
        // A set made for a rule carries its words from when it was made.
        self.sequence.reword_made(&BoundaryWords);
        let asked = self.in_effect().0;
        let legend = self.naming(asked);
        let value = self.last_sent.as_ref().map_or(ValueBand::Keep, value_band);
        Carried {
            told: Some(Told::Settings(SettingsNews::Language { chosen, saved })),
            ..Carried::drawn(self.view(Vec::new(), value, Some(legend)))
        }
    }

    /// Remembers how the windows look. The small one is drawn by the thread that
    /// owns it, so there is nothing to draw here.
    pub(super) fn keep_look(&self, change: SettingChange) -> Carried {
        let saved = self.save_now(change);
        Carried::told(Told::Settings(SettingsNews::Look(saved)))
    }

    /// Allows assistants, or no longer.
    pub(super) fn allow_assistants(&self, allowed: bool) -> Carried {
        let saved = self.save_now(SettingChange::Assistants(allowed));
        Carried::told(Told::Settings(SettingsNews::Assistants(saved)))
    }

    fn save_now(&self, change: SettingChange) -> ChangeSaved {
        self.memory
            .kept
            .borrow_mut()
            .save_now(self.memory.store, change)
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use nkb_app::ports::SaveError;
    use nkb_core::boundary::{FieldRule, Limit, Unit};

    use super::*;
    use crate::live::command::Command;
    use crate::live::test_kit::{Registrar, a_sent, a_store, with_worker};

    fn news(carried: &Carried) -> SettingsNews {
        match &carried.told {
            Some(Told::Settings(news)) => news.clone(),
            _ => panic!("the settings were not told"),
        }
    }

    /// English, so the tests beside this one, which share the language of the
    /// process, read what they expect.
    fn english() -> Command {
        Command::Language(Some(String::from("en")))
    }

    #[test]
    fn a_language_is_saved_and_the_palette_is_drawn_whole_in_it() {
        let store = a_store(false);
        with_worker(&store, &Registrar::default(), true, |worker, _| {
            worker.last_sent = Some(a_sent());
            let rule = FieldRule::Length(Limit::new(Unit::Utf16, None, Some(50)).expect("a limit"));
            let _ = worker.use_made(rule, Some("one-over"));
            let stood = worker.sequence.counter();

            let carried = worker.carry_out(english());

            assert_eq!(
                news(&carried),
                SettingsNews::Language {
                    chosen: Some(String::from("en")),
                    saved: ChangeSaved::Saved
                }
            );
            let view = carried.view.expect("the palette is drawn again");
            assert!(view.legend.is_some(), "the shortcuts kept their old words");
            assert!(
                matches!(view.value, ValueBand::Show(_)),
                "the value sent last kept its old words"
            );
            assert_eq!(worker.sequence.counter(), stood, "the walk moved");
            assert_eq!(worker.sequence.made_for(), Some(rule), "the set is gone");
        });
        assert_eq!(
            *store.saved.borrow(),
            [SettingChange::Language(Some(String::from("en")))]
        );
    }

    /// With nothing sent there is nothing to say again, and the band keeps the
    /// sentence it opened with, which comes with the legend.
    #[test]
    fn before_anything_is_sent_the_value_band_is_left_as_it_is() {
        let store = a_store(false);
        with_worker(&store, &Registrar::default(), true, |worker, _| {
            let view = worker.carry_out(english()).view.expect("drawn again");
            assert!(matches!(view.value, ValueBand::Keep));
        });
    }

    #[test]
    fn a_look_is_saved_and_nothing_is_drawn_for_it() {
        let store = a_store(false);
        let look = SettingChange::Theme(String::from("light"));
        with_worker(&store, &Registrar::default(), true, |worker, _| {
            let carried = worker.carry_out(Command::Look(look.clone()));
            assert_eq!(news(&carried), SettingsNews::Look(ChangeSaved::Saved));
            assert!(carried.view.is_none());
        });
        assert_eq!(*store.saved.borrow(), [look]);
    }

    #[test]
    fn a_choice_that_was_not_saved_says_so_each_time() {
        let store = a_store(true);
        with_worker(&store, &Registrar::default(), true, |worker, memory| {
            let not_saved = ChangeSaved::NotSaved(Some(SaveError::Unwritable));
            for _ in 0..2 {
                let language = news(&worker.carry_out(english()));
                assert_eq!(
                    language,
                    SettingsNews::Language {
                        chosen: Some(String::from("en")),
                        saved: not_saved.clone()
                    }
                );
                let assistants = worker.carry_out(Command::Assistants(true));
                assert!(assistants.view.is_none(), "the palette was drawn again");
                assert_eq!(
                    news(&assistants),
                    SettingsNews::Assistants(not_saved.clone())
                );
            }
            assert_eq!(
                memory.kept.borrow().settings().assistants,
                None,
                "assistants were allowed without a word of it in the file"
            );
        });
    }
}
