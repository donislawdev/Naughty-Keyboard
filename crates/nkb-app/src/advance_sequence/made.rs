//! A set of values made for a rule of a field, held where a pack is held
//! (`D178`, `D217`).
//!
//! A specification says "at most 50 characters", and the tester wants the
//! values that test that sentence under the same shortcut that walks a pack.
//! So the set is built in memory as a pack ([`MadeSet`], the one `nkb send`
//! types from too) and handed to the sequence the way a chosen pack is: the
//! walk, the value shown before it goes, the Copy buttons, clipboard mode and
//! the report block are the code they already were, and none of them learns a
//! second kind of thing to hold.
//!
//! # What tells a made set from a pack
//!
//! A flag beside the pack held, never its identifier: a pack in a folder may
//! be called `boundary` too. The flag carries what a file cannot say - the
//! rule, and for each value what a field that keeps to it does - and the report
//! block takes the rule from it, so a ticket gives the command that makes the
//! same values rather than a pack version nobody can look up.

use nkb_core::boundary::{FieldRule, Generator, Side};
use nkb_core::sequence::Event;

use super::{AdvanceSequence, Loaded, RuleSide, ValueSource};
use crate::made_set::MadeSet;
use crate::ports::{BoundaryText, PackOrigin};

/// What a set was made for, beside the pack that holds its values.
#[derive(Debug)]
pub(super) struct Made {
    pub(super) rule: FieldRule,
    /// What a field that keeps to the rule does with each value, in the order
    /// of the values.
    sides: Vec<Side>,
}

impl Loaded {
    /// The side of the rule the set was made for that value `index`, counted
    /// from one, is on. `None` for a pack of the catalogue.
    pub(super) fn side(&self, index: usize) -> Option<RuleSide> {
        let made = self.made.as_ref()?;
        let side = *made.sides.get(index.checked_sub(1)?)?;
        Some(RuleSide {
            generator: Generator::of(made.rule),
            side,
        })
    }

    /// Where the values come from, for a sentence that names the command
    /// printing one of them: a made set has no pack to name, and `nkb emit
    /// boundary` would send the tester to a pack that does not exist.
    pub(super) fn source(&self) -> ValueSource {
        self.made.as_ref().map_or_else(
            || ValueSource::Pack(self.pack.id.clone()),
            |made| ValueSource::Rule(made.rule),
        )
    }
}

impl AdvanceSequence {
    /// The rule the values in use were made for, when the tool made them.
    #[must_use]
    pub fn made_for(&self) -> Option<FieldRule> {
        self.loaded.as_ref()?.made.as_ref().map(|made| made.rule)
    }

    /// Makes the values that answer `rule` and chooses them, moving the
    /// sequence to `ready` as a chosen pack does.
    ///
    /// Cannot fail: a [`FieldRule`] is checked where it is made, and the values
    /// come from the core, not from a file. Like a chosen pack it starts at
    /// the first value and keeps the value sent last.
    ///
    /// ⚠️ Called only between actions, as [`Self::choose_pack`] is.
    pub fn choose_rule(&mut self, rule: FieldRule, text: &dyn BoundaryText) {
        let (rule, pack, sides) = MadeSet::new(rule, text).into_parts();
        let total = pack.values.len();
        self.loaded = Some(Loaded {
            pack,
            warnings: 0,
            // The tool carries it, as it carries a built-in pack, and it
            // overrides nothing.
            origin: PackOrigin::built_in(),
            made: Some(Made { rule, sides }),
        });
        self.sequence = self.sequence.apply(Event::PackChosen { total }).sequence;
    }

    /// Says the names and sentences of a made set again, from `text`, and moves
    /// nothing: the windows speak another language now (`D224`), and the set
    /// holds the words it was made with. The values are the same ones - they
    /// come from the rule, never from the words. With a pack in use, which the
    /// tool did not word, there is nothing to say again.
    pub fn reword_made(&mut self, text: &dyn BoundaryText) {
        if let Some(loaded) = &mut self.loaded
            && let Some(made) = &loaded.made
        {
            loaded.pack = MadeSet::new(made.rule, text).into_parts().1;
        }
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
    use crate::advance_sequence::{CopyFrom, Message, UpcomingValue};
    use crate::made_set::MADE_SET_ID;
    use crate::ports::DeliveryError;
    use crate::test_support::*;
    use nkb_core::boundary;
    use nkb_core::hotkeys::HotkeyAction;

    /// `side` of the limit every test here makes its values for.
    fn of_the_limit(side: Side) -> Option<RuleSide> {
        Some(RuleSide {
            generator: Generator::Length,
            side,
        })
    }

    fn made() -> AdvanceSequence {
        let mut advance = AdvanceSequence::new(Box::new(StoppedClock::default()));
        advance.choose_rule(at_most_fifty_bytes(), &FakeBoundaryText);
        advance
    }

    #[test]
    fn a_limit_is_chosen_as_a_pack_is_and_stands_at_its_first_value() {
        let advance = made();
        let values = boundary::values(at_most_fifty_bytes());
        assert_eq!(advance.counter(), Some((0, values.len())));
        assert_eq!(advance.pack_id(), Some(MADE_SET_ID));
        assert_eq!(advance.pack_name(), Some("set for a length"));
        assert_eq!(advance.made_for(), Some(at_most_fifty_bytes()));
        let Some(UpcomingValue::Value {
            index,
            name,
            key,
            side,
            ..
        }) = advance.upcoming()
        else {
            panic!("the first value is upcoming");
        };
        assert_eq!(index, 1);
        assert_eq!(name, "name of empty");
        assert_eq!(
            (key.pack.as_str(), key.value.as_str()),
            ("boundary", "empty")
        );
        assert_eq!(side, of_the_limit(Side::Accepted));
    }

    #[test]
    fn every_press_types_the_text_the_core_makes_and_says_which_side_of_the_limit_it_is() {
        // What `nkb boundary` prints and what the palette types are one text:
        // both come from the body of the value.
        let mut advance = made();
        let kit = Kit::ready();
        for value in boundary::values(at_most_fifty_bytes()) {
            let Some(UpcomingValue::Value { side, .. }) = advance.upcoming() else {
                panic!("{} is upcoming", value.id());
            };
            assert_eq!(
                side,
                of_the_limit(value.side()),
                "{} before it goes",
                value.id()
            );
            let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
            let sent = outcome.sent.expect("a ready route takes every value");
            assert_eq!(sent.side, of_the_limit(value.side()), "{} sent", value.id());
            assert_eq!(sent.key.value, value.id());
            assert_eq!(
                kit.direct.handed.borrow().last().map(String::as_str),
                Some(value.materialise().as_str()),
                "{}",
                value.id()
            );
        }
        assert!(matches!(
            advance.upcoming(),
            Some(UpcomingValue::EndOfPack { .. })
        ));
    }

    #[test]
    fn the_block_of_a_made_value_carries_the_limit_and_the_words_it_was_given() {
        let mut advance = made();
        let kit = Kit::ready();
        let _ = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        let _ = advance.on_action(HotkeyAction::CopyReport, &kit.ports());
        let blocks = kit.text.blocks.borrow();
        let block = blocks.last().expect("a block of the value sent");
        assert_eq!(block.made_for, Some(at_most_fifty_bytes()));
        assert_eq!(block.folder, None);
        assert_eq!(block.reference, "boundary/empty");
        assert_eq!(block.breaks.as_deref(), Some("breaks of empty"));
        assert_eq!(block.expected.as_deref(), Some("expected of empty"));
    }

    #[test]
    fn a_pack_chosen_after_a_made_set_is_a_pack_again() {
        let mut advance = made();
        let _ = advance.on_action(HotkeyAction::NextValue, &Kit::ready().ports());
        let pack = a_pack(
            vec![a_value("one", "alpha", None)],
            nkb_core::pack::Risk::Normal,
        );
        advance
            .choose_pack(&FakeSource, &FakeFormat::of(pack), "sample")
            .expect("a scripted pack with no errors loads");
        assert_eq!(advance.made_for(), None);
        let Some(UpcomingValue::Value { side, .. }) = advance.upcoming() else {
            panic!("the pack's first value is upcoming");
        };
        assert_eq!(side, None);
        let kit = Kit::ready();
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert_eq!(outcome.sent.expect("sent").side, None);
        let _ = advance.on_action(HotkeyAction::CopyReport, &kit.ports());
        assert_eq!(kit.text.blocks.borrow()[0].made_for, None);
    }

    /// A failed copy names the command that makes the value again, also once a
    /// pack is in use: `nkb emit boundary` would name a pack that does not
    /// exist.
    #[test]
    fn a_failed_copy_of_a_made_value_names_its_limit_and_not_a_pack() {
        let mut advance = made();
        let _ = advance.on_action(HotkeyAction::NextValue, &Kit::ready().ports());
        open_another(&mut advance);
        let refused = Kit::with_by_clipboard(FakeDelivery::failing(DeliveryError::Refused {
            detail: "no display".to_owned(),
        }));
        assert_eq!(
            advance.copy_value(MADE_SET_ID, "empty", CopyFrom::LastSent, &refused.ports()),
            Message::CopyFailed {
                detail: "no display".to_owned(),
                source: ValueSource::Rule(at_most_fifty_bytes()),
            }
        );
    }
}
