//! The numbers on the two arrows of the band of the next value: the value
//! each step makes the next one. Apart from the machine in `sequence.rs`,
//! which stands at the edge of the ceiling of `D113`, and asked by the
//! palette and by the browser extension's panel alike.

use super::{Sequence, Upcoming};

impl Sequence {
    /// The values the two arrows of the band of the next value step to - see
    /// [`arrow_targets`].
    #[must_use]
    pub const fn arrow_targets(&self) -> (Option<usize>, Option<usize>) {
        match self.upcoming() {
            Some(Upcoming::Value { index, total }) => {
                arrow_targets(Some(index), total, self.steps_back())
            }
            Some(Upcoming::EndOfPack { total }) => arrow_targets(None, total, self.steps_back()),
            None => (None, None),
        }
    }
}

/// The values the two arrows step to (the owner's point 1, 2026-10-14), or
/// `None` where an arrow moves nothing or reaches the end of the pack - the
/// arrow then carries no number. `index` is the value the next press types,
/// `None` at the end of a pack, and `can_go_back` what
/// [`Sequence::steps_back`] says. The walk is the one [`super::Event::Back`] and
/// [`super::Event::Skip`] take: back from the end goes to the last value, forward
/// from the last to the end, forward from the end to the first (`D120`). The
/// palette and the browser extension's panel both number their arrows here.
#[must_use]
pub const fn arrow_targets(
    index: Option<usize>,
    total: usize,
    can_go_back: bool,
) -> (Option<usize>, Option<usize>) {
    match index {
        Some(index) => (
            if can_go_back && index > 1 {
                Some(index - 1)
            } else {
                None
            },
            if index < total { Some(index + 1) } else { None },
        ),
        None => (
            if can_go_back && total > 0 {
                Some(total)
            } else {
                None
            },
            if total > 0 { Some(1) } else { None },
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sequence::{Delivery, Event, Position};

    /// The number on each arrow is the value its step makes the next one,
    /// and an arrow with no number either moves nothing or reaches the end.
    #[test]
    fn each_arrow_names_the_value_its_step_makes_next() {
        let next_after = |sequence: Sequence, event| match sequence.apply(event).sequence.upcoming()
        {
            Some(Upcoming::Value { index, .. }) => Some(index),
            _ => None,
        };
        for position in [
            Position::Ready { total: 3 },
            Position::Running { done: 1, total: 3 },
            Position::Running { done: 2, total: 3 },
            Position::Exhausted {
                total: 3,
                warned: false,
            },
            Position::Exhausted {
                total: 3,
                warned: true,
            },
        ] {
            let sequence = Sequence {
                position,
                delivery: Delivery::Direct,
            };
            let (back, skip) = sequence.arrow_targets();
            assert_eq!(next_after(sequence, Event::Skip), skip, "{position:?}");
            if back.is_some() {
                assert_eq!(next_after(sequence, Event::Back), back, "{position:?}");
            } else {
                assert!(!sequence.steps_back(), "{position:?}");
            }
        }
        assert_eq!(Sequence::default().arrow_targets(), (None, None));
    }
}
