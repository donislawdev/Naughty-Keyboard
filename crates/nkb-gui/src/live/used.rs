//! Counts the values this run types, and adds them to the settings as the program
//! closes, for the one time it asks for support (`D234`).

use std::cell::Cell;

use nkb_app::Outcome;
use nkb_app::ports::{Clock, SettingChange};
use nkb_core::report::Arrival;
use nkb_core::support::UseOfRun;

use super::memory::Memory;

/// The values typed so far, none before the first.
pub(super) type Used = Cell<Option<UseOfRun>>;

/// Counts the value a press typed, when all of it went.
pub(super) fn count_typed(used: &Used, outcome: &Outcome, clock: &dyn Clock) {
    if (outcome.sent.as_ref()).is_some_and(|sent| went_whole(sent.arrival)) {
        let today = clock.today();
        let run = used
            .get()
            .map_or_else(|| UseOfRun::first(today), |run| run.and_one(today));
        used.set(Some(run));
    }
}

/// Whether a value was typed, and to its end. One on the clipboard waits for a
/// paste that may never come.
const fn went_whole(arrival: Arrival) -> bool {
    match arrival {
        Arrival::Whole
        | Arrival::TakenBySystem
        | Arrival::HandedOver
        | Arrival::NotepadSpellCheck => true,
        Arrival::Interrupted { .. } | Arrival::InFlight { .. } | Arrival::OnClipboard => false,
    }
}

/// Adds the run to the settings, once, as the program closes and not after a press,
/// for the reasons `keep_recent` gives. A program that is ended by the system does
/// not count its run.
pub(super) fn keep_used(memory: &Memory, used: &Used) {
    if let Some(run) = used.take() {
        // The program is closing: a line about a failed save has nowhere to go.
        let _ = memory.keep(SettingChange::Used(run));
    }
}

#[cfg(test)]
mod tests {
    use nkb_adapters::SystemClock;

    use super::*;
    use crate::live::test_kit::{a_sent, a_store, an_outcome, memory_over};

    #[test]
    fn a_value_that_went_whole_is_counted_and_saved_once_at_the_close() {
        let store = a_store(false);
        let memory = memory_over(&store);
        let used = Used::default();
        keep_used(&memory, &used);
        assert!(store.saved.borrow().is_empty(), "nothing was typed");

        let with = |arrival| {
            let mut sent = a_sent();
            sent.arrival = arrival;
            an_outcome(Some(sent), Vec::new())
        };
        let part = Arrival::Interrupted {
            units_sent: 2,
            units_expected: 7,
        };
        for arrival in [Arrival::Whole, part, Arrival::OnClipboard, Arrival::Whole] {
            count_typed(&used, &with(arrival), &SystemClock);
        }
        count_typed(&used, &an_outcome(None, Vec::new()), &SystemClock);

        let today = SystemClock.today();
        let run = UseOfRun::first(today).and_one(today);
        keep_used(&memory, &used);
        keep_used(&memory, &used);
        assert_eq!(*store.saved.borrow(), [SettingChange::Used(run)]);
    }
}
