//! The value the next press sends: naming it before it goes, choosing another one, and
//! starting over.

use nkb_core::pack::{Pack, PackValue, Risk};
use nkb_core::preview::preview_of;
use nkb_core::sequence::{Event, Upcoming};

use super::{AdvanceSequence, UpcomingValue, ValueKey};

impl AdvanceSequence {
    /// Makes value `id` of the pack in use the one the next press sends - the
    /// value window (`UX-GUI-001`). Nothing is sent.
    ///
    /// By identifier rather than by number: the window lists the catalogue as
    /// it read it, and the pack held here is the one every press sends from
    /// (`W5`). A number from there could name another value here, an
    /// identifier names this one or none. `false` when no value has that
    /// identifier, when no pack is chosen, or when the sequence refused (a value
    /// still in flight) - and then nothing moved.
    pub fn choose_next(&mut self, id: &str) -> bool {
        let Some(at) = self
            .loaded
            .as_ref()
            .and_then(|loaded| loaded.pack.values.iter().position(|value| value.id == id))
        else {
            return false;
        };
        let index = at + 1;
        let step = self.sequence.apply(Event::SetNext { index });
        let chosen = matches!(
            step.sequence.upcoming(),
            Some(Upcoming::Value { index: next, .. }) if next == index
        ) && step.effects.is_empty();
        if chosen {
            self.sequence = step.sequence;
        }
        chosen
    }

    /// Makes the first value of the pack in use the next one again, nothing
    /// sent - the start of testing after the welcome window's box, where the
    /// tester may have sent a value or two to try it (the owner's point 1,
    /// `D109`). Without it the first real field would get value 3, and values
    /// 1 and 2 would have gone only into the box.
    ///
    /// And forgets the value sent last, which went into that box too: "Last
    /// sent" and the report block are about the field under test, and nothing
    /// has gone there yet (`UX-GUI-106`, `D214`). `false` with no pack, an
    /// empty one, or while a value is in flight - then nothing moved, and
    /// nothing is forgotten.
    pub fn start_over(&mut self) -> bool {
        let Some(first) = self
            .loaded
            .as_ref()
            .and_then(|loaded| loaded.pack.values.first())
            .map(|value| value.id.clone())
        else {
            return false;
        };
        let moved = self.choose_next(&first);
        if moved {
            self.last = None;
        }
        moved
    }

    /// What the next press of "next value" will do, with what the palette
    /// shows of the value - see [`UpcomingValue`]. `None` where the core says
    /// nothing is upcoming, and where the pack does not hold the value the
    /// core names (a disagreement the send itself refuses too).
    #[must_use]
    pub fn upcoming(&self) -> Option<UpcomingValue> {
        match self.sequence.upcoming()? {
            Upcoming::EndOfPack { total } => Some(UpcomingValue::EndOfPack { total }),
            Upcoming::Value { index, total } => {
                let loaded = self.loaded.as_ref()?;
                let value = loaded.pack.values.get(index.checked_sub(1)?)?;
                let halves = loaded.pack.halves_of(&value.id).map(|(_, half)| half);
                Some(UpcomingValue::Value {
                    index,
                    total,
                    key: ValueKey {
                        pack: loaded.pack.id.clone(),
                        value: value.id.clone(),
                    },
                    name: value.name.clone(),
                    preview: preview_of(&value.definition.on(self.clock.today())),
                    offensive: offensive(&loaded.pack, value),
                    breaks: value.breaks.as_deref().map(Box::from),
                    halves: halves.collect(),
                    within: loaded.within(index),
                })
            }
        }
    }
}

/// Whether a value is offensive: its own risk when it declares one, the pack's
/// otherwise. One rule for the value about to go and the value that went.
pub(super) fn offensive(pack: &Pack, value: &PackValue) -> bool {
    value.risk.unwrap_or(pack.risk) == Risk::Offensive
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use crate::advance_sequence::Message;
    use crate::test_support::*;
    use nkb_core::hotkeys::HotkeyAction;
    use nkb_core::pack::PairHalf;

    #[test]
    fn the_value_shown_as_next_is_the_value_the_next_press_sends() {
        // UX-GUI-001: the palette names the next value before the press, and W5
        // asks the value shown to be the value sent - before the press as well.
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::ready();
        let mut promised = advance.upcoming();
        for _ in 0..3 {
            let Some(UpcomingValue::Value { name, key, .. }) = promised.clone() else {
                panic!(
                    "a three-value pack has a value upcoming before each of three presses: {promised:?}"
                );
            };
            let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
            let sent = outcome.sent.as_ref().expect("a value goes out");
            assert_eq!(sent.facts.reference, format!("{}/{}", key.pack, key.value));
            assert_eq!(sent.facts.name, name);
            // `D98`: the Copy button beside the next value copies the value the
            // press sends, and the one beside the value sent copies that value.
            assert_eq!(sent.key, key);
            // What the outcome carries is what the sequence says AFTER the press.
            assert_eq!(outcome.upcoming, advance.upcoming());
            promised = outcome.upcoming;
        }
        assert_eq!(promised, Some(UpcomingValue::EndOfPack { total: 3 }));
        let warned = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert!(
            warned.sent.is_none(),
            "the end of the pack is said, not sent"
        );
        assert!(matches!(
            warned.upcoming,
            Some(UpcomingValue::Value { index: 1, .. })
        ));
    }

    #[test]
    fn a_value_chosen_in_the_value_window_is_the_next_one_sent() {
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::ready();
        assert!(advance.choose_next("three"));
        assert!(matches!(
            advance.upcoming(),
            Some(UpcomingValue::Value { index: 3, key, .. }) if key.value == "three"
        ));
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert_eq!(
            outcome
                .sent
                .expect("the chosen value goes out")
                .facts
                .reference,
            "sample/three"
        );
        // From the end of the pack, back to its first value.
        assert!(advance.choose_next("one"));
        assert!(matches!(
            advance.upcoming(),
            Some(UpcomingValue::Value { index: 1, .. })
        ));
    }

    /// `D109` and `D214`: after the welcome window's box, testing starts at
    /// value 1 - and with nothing sent yet, because what went into the box did
    /// not go to the field under test.
    #[test]
    fn starting_over_makes_value_one_next_and_forgets_the_value_tried() {
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::ready();
        let _ = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        let _ = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert!(matches!(
            advance.upcoming(),
            Some(UpcomingValue::Value { index: 3, .. })
        ));
        assert!(advance.start_over());
        assert!(matches!(
            advance.upcoming(),
            Some(UpcomingValue::Value { index: 1, .. })
        ));
        let block = advance.on_action(HotkeyAction::CopyReport, &kit.ports());
        assert_eq!(block.messages, vec![Message::NothingToReport]);
        assert!(
            !AdvanceSequence::new(Box::new(StoppedClock::default())).start_over(),
            "no pack, nothing to start over"
        );
    }

    #[test]
    fn an_unknown_value_or_no_pack_moves_nothing() {
        let mut advance = chosen(Risk::Normal);
        let before = advance.sequence();
        assert!(!advance.choose_next("nope"));
        assert_eq!(advance.sequence(), before);
        assert!(!AdvanceSequence::new(Box::new(StoppedClock::default())).choose_next("one"));
    }

    #[test]
    fn an_offensive_value_is_marked_before_it_goes_and_nothing_is_upcoming_without_a_pack() {
        assert!(matches!(
            chosen(Risk::Offensive).upcoming(),
            Some(UpcomingValue::Value {
                index: 1,
                total: 3,
                offensive: true,
                ..
            })
        ));
        assert!(matches!(
            chosen(Risk::Normal).upcoming(),
            Some(UpcomingValue::Value {
                offensive: false,
                ..
            })
        ));
        assert_eq!(
            AdvanceSequence::new(Box::new(StoppedClock::default())).upcoming(),
            None
        );
    }

    #[test]
    fn the_next_value_says_which_half_of_a_pair_it_is_and_a_lone_one_says_nothing() {
        let mut pack = a_pack(
            vec![
                a_value("one", "alpha", None),
                a_value("two", "beta", None),
                a_value("three", "gamma", None),
            ],
            Risk::Normal,
        );
        pack.pairs = vec![nkb_core::pack::PackPair {
            id: "one-and-two".to_owned(),
            name: "One against two".to_owned(),
            relation: "look-alike".to_owned(),
            a: "one".to_owned(),
            b: "two".to_owned(),
            breaks: None,
            expect: None,
            since: Some("1.0".to_owned()),
        }];
        let mut advance = AdvanceSequence::new(Box::new(StoppedClock::default()));
        advance
            .choose_pack(&FakeSource, &FakeFormat::of(pack), "sample")
            .expect("a scripted pack with no errors loads");
        let halves = |advance: &AdvanceSequence| {
            let Some(UpcomingValue::Value { halves, .. }) = advance.upcoming() else {
                panic!("a value is upcoming: {:?}", advance.upcoming());
            };
            halves
        };
        assert_eq!(halves(&advance), [PairHalf::First]);
        assert!(advance.choose_next("two"));
        assert_eq!(halves(&advance), [PairHalf::Second]);
        assert!(advance.choose_next("three"));
        assert!(halves(&advance).is_empty());
    }
}
