//! Putting the sequence back where it stood between two presses, for a caller
//! that does not outlive a press: the browser extension, whose script ends with
//! the page it runs in (`D209`). The program holds one sequence for as long as
//! it runs and never needs this. Apart from the loop in `advance_sequence.rs`,
//! which stands at the edge of the ceiling of `D113`.

use super::AdvanceSequence;
use nkb_core::sequence::Position;

impl AdvanceSequence {
    /// Where the sequence stands now: what a caller keeps to [`Self::resume`]
    /// from - after a step that sent nothing, such as a value chosen in the
    /// value window.
    #[must_use]
    pub const fn position(&self) -> Position {
        self.sequence.position
    }

    /// The version of the chosen pack, if a pack is chosen: with
    /// [`Self::pack_id`], the identity a kept place belongs to.
    #[must_use]
    pub fn pack_version(&self) -> Option<&str> {
        self.loaded
            .as_ref()
            .map(|loaded| loaded.pack.version.as_str())
    }

    /// Puts the pack in use back at `position`, and says whether it did.
    ///
    /// Only a place a press leaves the sequence at is taken, and only for a
    /// pack of the size the place was counted in: ready, running with fewer
    /// values done than the pack holds, or at its end, warned or not. Anything
    /// else leaves the sequence where [`Self::choose_pack`] put it, at the start: a
    /// value in flight cannot outlive the press that sent it, and a place in a
    /// pack of another size would name somebody else's value.
    ///
    /// The place alone is the whole of what a press reads: which value comes
    /// next, whether the end of the pack was said already, which value a
    /// repeat types. What went out last is not put back - the report block of
    /// it is kept by the caller as the text it was when it went out.
    ///
    /// The caller keeps the identity of the pack the place belongs to - its
    /// identifier and version - since a pack of the same size may hold other
    /// values.
    pub fn resume(&mut self, position: Position) -> bool {
        let Some(total) = self.loaded.as_ref().map(|loaded| loaded.pack.values.len()) else {
            return false;
        };
        let fits = match position {
            Position::Ready { total: held } | Position::Exhausted { total: held, .. } => {
                held == total
            }
            Position::Running { done, total: held } => held == total && done < total,
            Position::NoPack | Position::Inserting { .. } => false,
        };
        if fits {
            self.sequence.position = position;
        }
        fits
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
    use crate::advance_sequence::{Message, UpcomingValue};
    use crate::test_support::*;
    use nkb_core::hotkeys::HotkeyAction;
    use nkb_core::pack::Risk;
    use nkb_core::sequence::Before;

    /// The texts the press handed to the field, in order.
    fn typed(advance: &mut AdvanceSequence, action: HotkeyAction) -> (Vec<String>, Vec<Message>) {
        let kit = Kit::ready();
        let outcome = advance.on_action(action, &kit.ports());
        let handed = kit.direct.handed.borrow().clone();
        (handed, outcome.messages)
    }

    fn next_index(advance: &AdvanceSequence) -> Option<usize> {
        match advance.upcoming() {
            Some(UpcomingValue::Value { index, .. }) => Some(index),
            _ => None,
        }
    }

    #[test]
    fn a_running_place_comes_back_and_the_next_press_types_the_value_after_it() {
        let mut advance = chosen(Risk::Normal);
        assert!(advance.resume(Position::Running { done: 1, total: 3 }));
        assert_eq!(next_index(&advance), Some(2));
        assert_eq!(typed(&mut advance, HotkeyAction::NextValue).0, ["beta"]);
        // A repeat types the value the place says was last, as it would have
        // in a sequence that never stopped.
        let mut again = chosen(Risk::Normal);
        assert!(again.resume(Position::Running { done: 2, total: 3 }));
        assert_eq!(typed(&mut again, HotkeyAction::RepeatLast).0, ["beta"]);
    }

    #[test]
    fn the_end_of_a_pack_comes_back_with_whether_it_was_said() {
        // Not yet said: the press says it and types nothing.
        let mut advance = chosen(Risk::Normal);
        assert!(advance.resume(Position::Exhausted {
            total: 3,
            warned: false
        }));
        let (handed, messages) = typed(&mut advance, HotkeyAction::NextValue);
        assert!(handed.is_empty());
        assert_eq!(messages, [Message::EndOfPack { total: 3 }]);
        // Said already: the press starts the pack over.
        let mut said = chosen(Risk::Normal);
        assert!(said.resume(Position::Exhausted {
            total: 3,
            warned: true
        }));
        assert_eq!(typed(&mut said, HotkeyAction::NextValue).0, ["alpha"]);
    }

    #[test]
    fn a_place_no_press_leaves_or_one_counted_in_another_pack_is_refused() {
        for position in [
            Position::NoPack,
            Position::Ready { total: 4 },
            Position::Running { done: 3, total: 3 },
            Position::Running { done: 1, total: 2 },
            Position::Exhausted {
                total: 2,
                warned: true,
            },
            Position::Inserting {
                sending: 2,
                total: 3,
                before: Before::Running { done: 1 },
            },
        ] {
            let mut advance = chosen(Risk::Normal);
            assert!(!advance.resume(position), "{position:?}");
            assert_eq!(
                advance.sequence().position,
                Position::Ready { total: 3 },
                "{position:?}"
            );
            assert_eq!(next_index(&advance), Some(1), "{position:?}");
        }
    }

    #[test]
    fn without_a_pack_nothing_comes_back() {
        let mut advance = AdvanceSequence::new(Box::new(StoppedClock::default()));
        assert!(!advance.resume(Position::Ready { total: 0 }));
        assert_eq!(advance.sequence().position, Position::NoPack);
    }
}
