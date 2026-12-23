//! The values made for a rule of a field, held as a pack (`D178`, `D217`).
//!
//! A specification says "at most 50 characters" or "from 1 to 100", and the
//! tester wants the values that test that sentence the way a pack is tested: walked under the
//! palette's shortcut, or one of them typed by `nkb send`. So the set is built
//! in memory as a [`Pack`], and both take it from here - the palette and the
//! command cannot type two texts for one value or call it two names.
//!
//! # Nothing is built here
//!
//! Every value stays the recipe [`nkb_core::boundary`] gave it. The largest
//! limit describes values of more than a megabyte, and they become text when
//! one is typed and not before (`architektura.md` 6.1).

use nkb_core::boundary::{self, FieldRule, MadeValue, Side};
use nkb_core::pack::{Pack, PackValue, Risk};

use crate::ports::BoundaryText;

/// The identifier a made set has where a pack has its own: the first half of
/// `boundary/two-byte-51`, the name of the command that makes the same values.
pub const MADE_SET_ID: &str = "boundary";

/// The values that answer one rule, in the order `nkb boundary` prints them,
/// with the words that go with each.
///
/// Made only by [`MadeSet::new`], so the pack inside is always the one the
/// core gives for the rule it carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MadeSet {
    rule: FieldRule,
    pack: Pack,
    /// What a field that keeps to the rule does with each value, in the order
    /// of the values.
    sides: Vec<Side>,
}

impl MadeSet {
    /// Makes the values that answer `rule`, named and described by `text`.
    ///
    /// Cannot fail: a [`FieldRule`] is checked where it is made, and the values
    /// come from the core, not from a file.
    #[must_use]
    pub fn new(rule: FieldRule, text: &dyn BoundaryText) -> Self {
        let values = boundary::values(rule);
        let sides = values.iter().map(MadeValue::side).collect();
        let pack = Pack {
            id: MADE_SET_ID.to_owned(),
            name: text.set_name(rule),
            description: String::new(),
            // The version of the tool that made the values: what "the same
            // values" depends on, where a pack has a version of its own.
            version: env!("CARGO_PKG_VERSION").to_owned(),
            updated: String::new(),
            license: String::new(),
            authors: Vec::new(),
            language: "en".to_owned(),
            risk: Risk::Normal,
            tags: Vec::new(),
            fields: Vec::new(),
            source: None,
            values: values
                .iter()
                .map(|value| PackValue {
                    id: value.id(),
                    name: text.value_name(value),
                    definition: value.body().into(),
                    breaks: Some(text.breaks(value)),
                    expect: Some(text.expected(rule, value)),
                    risk: None,
                    fields: Vec::new(),
                    tags: Vec::new(),
                    source: None,
                    since: None,
                    shape: None,
                    deprecated: false,
                    replaced_by: None,
                })
                .collect(),
            pairs: Vec::new(),
        };
        Self { rule, pack, sides }
    }

    /// The values as a pack holds them: identifier, names, the two sentences
    /// of each, and its body.
    #[must_use]
    pub const fn pack(&self) -> &Pack {
        &self.pack
    }

    /// The rule, the pack and the side of the rule each value is on, for a
    /// holder that keeps them apart.
    pub(crate) fn into_parts(self) -> (FieldRule, Pack, Vec<Side>) {
        (self.rule, self.pack, self.sides)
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
    use crate::test_support::FakeBoundaryText;
    use nkb_core::boundary::{Limit, Unit};

    #[test]
    fn every_value_of_the_core_is_held_in_its_order_with_its_words_and_its_side_of_the_rule() {
        let rule = FieldRule::Length(Limit::new(Unit::Utf16, Some(3), Some(5)).expect("in range"));
        let set = MadeSet::new(rule, &FakeBoundaryText);
        let values = boundary::values(rule);
        let pack = set.pack();
        assert_eq!(pack.id, MADE_SET_ID);
        assert_eq!(pack.name, "set for a length");
        assert_eq!(pack.values.len(), values.len());
        for (held, value) in pack.values.iter().zip(&values) {
            assert_eq!(held.id, value.id());
            assert_eq!(held.name, format!("name of {}", value.id()));
            assert_eq!(held.breaks, Some(format!("breaks of {}", value.id())));
            assert_eq!(held.expect, Some(format!("expected of {}", value.id())));
            assert_eq!(held.definition, value.body().into());
        }
        let (kept, _, sides) = set.into_parts();
        assert_eq!(kept, rule);
        assert_eq!(
            sides,
            values.iter().map(MadeValue::side).collect::<Vec<_>>()
        );
        assert!(sides.contains(&Side::Accepted) && sides.contains(&Side::Refused));
    }
}
