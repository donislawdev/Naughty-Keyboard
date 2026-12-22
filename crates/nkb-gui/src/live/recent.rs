//! The recent values of the value window (`D106`): what a press leaves them
//! (nothing), what a choice in the window notes, how they come back as the
//! palette starts, and their save as it closes.

use nkb_app::ports::SettingChange;
use nkb_app::{Outcome, ValueKey, note_used};

use super::command::Command;
use super::in_use::{InUse, in_use_now, next_id, publish_next};
use super::memory::Memory;
use super::worker::{Carried, Worker};

/// What a press changes in the slot: the next value moves. The value that
/// went out does not become recent - the list holds what the tester chose
/// in the value window (`D106`), and a list that turned over at every
/// press would be gone before the tester came back to it.
pub(super) fn after_press(in_use: &InUse, outcome: &Outcome) {
    publish_next(in_use, outcome.upcoming.as_ref());
}

/// Carries out `command`, and notes a value chosen in the value window as
/// recent once it IS the next one - a pack that would not open, or a value
/// it no longer holds, left the sequence where it was and was not chosen.
/// The restart row is no choice of a value, so it is not noted.
pub(super) fn carry_out_noting(
    worker: &mut Worker<'_>,
    in_use: &InUse,
    command: Command,
) -> Carried {
    let chosen = match &command {
        Command::ChooseValue { pack, value } => Some(ValueKey {
            pack: pack.clone(),
            value: value.clone(),
        }),
        _ => None,
    };
    let carried = worker.carry_out(command);
    if let Some(chosen) = chosen {
        let sequence = &worker.sequence;
        let is_next = sequence.pack_id() == Some(chosen.pack.as_str())
            && next_id(sequence.upcoming().as_ref()).as_deref() == Some(chosen.value.as_str());
        if let (true, Ok(mut held)) = (is_next, in_use.lock()) {
            note_used(&mut held.recent, chosen);
        }
    }
    carried
}

/// Puts the recent values the settings remember in the slot, as the palette
/// starts.
pub(super) fn recall_recent(memory: &Memory, in_use: &InUse) {
    if let Ok(mut held) = in_use.lock() {
        held.recent
            .clone_from(&memory.kept.borrow().settings().recent);
    }
}

/// Saves the recent values, once, as the palette closes - not after every
/// press, where a write between two presses could cost the next one (`W1`)
/// and the file would be rewritten all day (`settings-format.md` 4). A
/// process that is killed keeps the list it started with, as it keeps the
/// palette's place.
pub(super) fn keep_recent(memory: &Memory, in_use: &InUse) {
    // The palette is closing: a line about a failed save has nowhere to go.
    let _ = memory.keep(SettingChange::Recent(in_use_now(in_use).recent));
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use crate::live::in_use::{in_use, publish};
    use crate::live::test_kit::{
        Registrar, a_sent, a_store, an_outcome, an_upcoming, memory_over, on, value_key,
        with_worker,
    };

    /// `D106`: a value that went out is not recent - a press moves the next
    /// value and leaves the list as the window left it - and a publish after
    /// a command keeps the list, which only the worker's notes change.
    #[test]
    fn a_value_that_went_out_is_not_recent_and_a_publish_keeps_the_list() {
        let slot = in_use();
        let chosen = value_key("locale-pl", "pesel-valid");
        slot.lock()
            .expect("the slot is not poisoned")
            .recent
            .push(chosen.clone());

        after_press(&slot, &an_outcome(Some(a_sent()), Vec::new()));
        let now = in_use_now(&slot);
        assert_eq!(
            now.recent,
            vec![chosen.clone()],
            "a press made the value it sent recent"
        );
        assert_eq!(
            now.next,
            next_id(Some(&an_upcoming())),
            "the press also moved the next value"
        );
        assert!(now.next.is_some());

        publish(&slot, &on("whitespace"), &nkb_adapters::default_bindings());
        assert_eq!(in_use_now(&slot).recent, vec![chosen]);
    }

    /// A value chosen in the window is recent once it is the next one, and a
    /// choice that did not happen is not - nor the restart row, which puts
    /// the first value next without the tester choosing it.
    #[test]
    fn a_value_chosen_in_the_window_is_recent_only_when_it_became_the_next() {
        let store = a_store(false);
        let registrar = Registrar::default();
        with_worker(&store, &registrar, false, |worker, _| {
            let slot = in_use();
            let choose = |worker: &mut Worker<'_>, pack: &str, value: &str| {
                let _ = carry_out_noting(
                    worker,
                    &slot,
                    Command::ChooseValue {
                        pack: pack.to_owned(),
                        value: value.to_owned(),
                    },
                );
            };
            choose(worker, "whitespace", "no-such-value");
            choose(worker, "no-such-pack", "trailing-space");
            assert!(in_use_now(&slot).recent.is_empty());

            choose(worker, "whitespace", "leading-space");
            choose(worker, "locale-pl", "pesel-valid");
            let _ = carry_out_noting(worker, &slot, Command::ToggleCompact);
            let _ = carry_out_noting(
                worker,
                &slot,
                Command::Restart {
                    pack: String::from("whitespace"),
                    value: String::from("trailing-space"),
                },
            );
            assert_eq!(
                next_id(worker.sequence.upcoming().as_ref()).as_deref(),
                Some("trailing-space"),
                "the restart row put the first value next"
            );
            assert_eq!(
                in_use_now(&slot).recent,
                vec![
                    value_key("locale-pl", "pesel-valid"),
                    value_key("whitespace", "leading-space"),
                ]
            );
        });
    }

    /// The list goes to the settings once, as the palette closes - and not
    /// at all when it is the one the palette started with.
    #[test]
    fn the_recent_values_are_saved_once_when_the_palette_closes() {
        let store = a_store(false);
        let memory = memory_over(&store);
        let slot = in_use();
        keep_recent(&memory, &slot);
        assert_eq!(
            *store.saved.borrow(),
            Vec::new(),
            "the list it started with"
        );

        let chosen = value_key("locale-pl", "pesel-valid");
        slot.lock()
            .expect("the slot is not poisoned")
            .recent
            .push(chosen.clone());
        keep_recent(&memory, &slot);
        assert_eq!(
            *store.saved.borrow(),
            vec![SettingChange::Recent(vec![chosen])]
        );
    }
}
