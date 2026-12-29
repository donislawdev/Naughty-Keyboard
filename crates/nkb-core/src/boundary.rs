//! Values that answer the rule a field states, rather than a list of odd
//! characters.
//!
//! A specification says one of three things about a field: how long its text
//! may be, which numbers it takes, or which days. This module turns that one
//! sentence into the values worth trying - one under, exactly at and one over
//! each bound, and the ways of writing them that a field most often reads
//! wrong. One file per rule:
//!
//! - [`length`]: at most 50 characters, for any text, an e-mail address or a
//!   web address,
//! - [`number`]: from 1 to 100, in steps of 1,
//! - [`date`]: from 1 January to 31 December 2026.
//!
//! What they share is here: the rule itself ([`FieldRule`]), what a field that
//! keeps to it does with a value ([`Side`]), and the value ([`MadeValue`]),
//! which the command prints, the palette walks and the extension types.
//!
//! # Why a field may answer three ways
//!
//! `1e2` is a number inside 1 to 100, and a field has every right not to take
//! it. Calling that value accepted or refused would make a correct field look
//! broken in somebody's report. So the third answer is [`Side::Depends`], and
//! the sentence that goes with such a value says what may not happen: the
//! field taking it for something else.

mod address;
pub mod date;
pub mod decimal;
pub mod length;
pub mod number;

pub use date::{DateKind, DateNotation, DateProblem, DateRange, DateValue, parse_day};
pub use decimal::{Decimal, DecimalProblem, Separator};
pub use length::{Content, Fill, LengthValue, Limit, LimitProblem, MAX_LIMIT, Recipe, Sizes, Unit};
pub use number::{NumberKind, NumberProblem, NumberRange, NumberValue};

use crate::text::LiteralText;
use crate::value::ValueBody;

/// The identifier of the value with nothing in it, the same for every rule.
const EMPTY_ID: &str = "empty";

/// One sentence of a specification about a field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldRule {
    /// How long the text may be.
    Length(Limit),
    /// Which numbers the field takes.
    Number(NumberRange),
    /// Which days the field takes.
    Date(DateRange),
}

/// One kind of rule, and what makes the values of it: the length limit, the
/// number range and the date range the palette, the command and the extension
/// offer (`D217`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Generator {
    /// How long the text may be.
    Length,
    /// Which numbers a field takes.
    Number,
    /// Which days a field takes.
    Date,
}

impl Generator {
    /// Every generator, in the order they are listed.
    pub const ALL: [Self; 3] = [Self::Length, Self::Number, Self::Date];

    /// The word for it where it is kept as text (`D209`).
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Length => "length",
            Self::Number => "number",
            Self::Date => "date",
        }
    }

    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|one| one.id() == word)
    }

    /// The generator that makes the values of `rule`.
    #[must_use]
    pub const fn of(rule: FieldRule) -> Self {
        match rule {
            FieldRule::Length(_) => Self::Length,
            FieldRule::Number(_) => Self::Number,
            FieldRule::Date(_) => Self::Date,
        }
    }
}

/// What a field that keeps to its rule does with a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// Inside the rule: the field takes it.
    Accepted,
    /// Outside the rule: the field does not take it.
    Refused,
    /// The rule does not say: another way of writing something inside it, or
    /// something a second rule may forbid.
    Depends,
}

impl Side {
    /// The side of a value the rule alone decides.
    #[must_use]
    pub const fn of(within: bool) -> Self {
        if within {
            Self::Accepted
        } else {
            Self::Refused
        }
    }

    /// Whether the value is inside the rule, or `None` where the rule does not
    /// say. What a document carries.
    #[must_use]
    pub const fn within(self) -> Option<bool> {
        match self {
            Self::Accepted => Some(true),
            Self::Refused => Some(false),
            Self::Depends => None,
        }
    }
}

/// One value made for a rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MadeValue {
    Length(LengthValue),
    Number(NumberValue),
    Date(DateValue),
}

impl MadeValue {
    /// The identifier of this value among the values of one rule. A public
    /// name.
    #[must_use]
    pub fn id(&self) -> String {
        match self {
            Self::Length(value) => value.id(),
            Self::Number(value) => value.kind().id().to_owned(),
            Self::Date(value) => value.kind().id().to_owned(),
        }
    }

    /// What a field that keeps to the rule does with it.
    #[must_use]
    pub const fn side(&self) -> Side {
        match self {
            Self::Length(value) => value.side(),
            Self::Number(value) => value.side(),
            Self::Date(value) => value.side(),
        }
    }

    /// How long it is in the four units, without building a long value.
    #[must_use]
    pub fn sizes(&self) -> Sizes {
        match self {
            Self::Length(value) => value.sizes(),
            Self::Number(value) => Sizes::of(value.text()),
            Self::Date(value) => Sizes::of(value.text()),
        }
    }

    /// The value as the body every other value of the tool has.
    #[must_use]
    pub fn body(&self) -> ValueBody {
        match self {
            Self::Length(value) => value.body(),
            Self::Number(value) => ValueBody::Literal(LiteralText::new(value.text())),
            Self::Date(value) => ValueBody::Literal(LiteralText::new(value.text())),
        }
    }

    /// Builds the text, which costs as much as the value is long.
    #[must_use]
    pub fn materialise(&self) -> String {
        self.body().build()
    }
}

/// Every value that answers `rule`, in the order of testing. No two of them
/// are the same text.
#[must_use]
pub fn values(rule: FieldRule) -> Vec<MadeValue> {
    match rule {
        FieldRule::Length(limit) => length::values(limit)
            .into_iter()
            .map(MadeValue::Length)
            .collect(),
        FieldRule::Number(range) => number::values(range)
            .into_iter()
            .map(MadeValue::Number)
            .collect(),
        FieldRule::Date(range) => date::values(range)
            .into_iter()
            .map(MadeValue::Date)
            .collect(),
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use crate::calendar::Day;
    use std::collections::HashSet;

    /// Numbers that look random and are the same on every run: a failure here
    /// is one anybody can have again.
    struct Dice(u64);

    impl Dice {
        fn roll(&mut self, sides: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % sides
        }

        fn one<T: Copy>(&mut self, of: &[T]) -> T {
            of[usize::try_from(self.roll(of.len() as u64)).expect("a small number")]
        }

        fn maybe<T>(&mut self, make: impl FnOnce(&mut Self) -> T) -> Option<T> {
            (self.roll(3) > 0).then(|| make(self))
        }

        /// A number as somebody might type one, of any length a rule takes.
        fn decimal(&mut self) -> Decimal {
            let digits = |dice: &mut Self, most: u64| -> String {
                (0..=dice.roll(most))
                    .map(|_| char::from(b"0123456789"[usize::from(dice.roll(10) as u8)]))
                    .collect()
            };
            let mut text = String::new();
            if self.roll(3) == 0 {
                text.push('-');
            }
            text += &digits(self, 20);
            if self.roll(2) == 0 {
                text.push('.');
                text += &digits(self, 10);
            }
            Decimal::parse(&text).expect("digits, a sign and a point")
        }

        fn rule(&mut self) -> Option<FieldRule> {
            match self.roll(3) {
                0 => {
                    let bound = |dice: &mut Self| 1 + u32::try_from(dice.roll(900)).unwrap_or(0);
                    let (min, max) = (self.maybe(bound), self.maybe(bound));
                    Limit::new(self.one(&Unit::ALL), min, max)
                        .and_then(|limit| limit.of_content(self.one(&Content::ALL)))
                        .ok()
                        .map(FieldRule::Length)
                }
                1 => {
                    let (min, max) = (self.maybe(Self::decimal), self.maybe(Self::decimal));
                    let step = self.maybe(Self::decimal);
                    NumberRange::new(min, max, step, self.one(&Separator::ALL))
                        .ok()
                        .map(FieldRule::Number)
                }
                _ => {
                    let day = |dice: &mut Self| {
                        let days = i64::try_from(dice.roll(4_000_000)).unwrap_or(0);
                        Day::from_days_since_1970(days - 800_000)
                    };
                    let (first, last) = (self.maybe(day), self.maybe(day));
                    DateRange::new(first, last, self.one(&DateNotation::ALL))
                        .ok()
                        .map(FieldRule::Date)
                }
            }
        }
    }

    #[test]
    fn every_rule_gives_values_of_different_names_and_texts_that_measure_what_they_say() {
        let mut dice = Dice(0x9E37_79B9_7F4A_7C15);
        let mut answered = [0; 3];
        for _ in 0..6000 {
            let Some(rule) = dice.rule() else {
                continue;
            };
            answered[match rule {
                FieldRule::Length(_) => 0,
                FieldRule::Number(_) => 1,
                FieldRule::Date(_) => 2,
            }] += 1;
            let made = values(rule);
            assert_eq!(made[0].id(), "empty", "{rule:?}");
            let mut ids = HashSet::new();
            let mut texts = HashSet::new();
            for value in &made {
                let text = value.materialise();
                assert_eq!(value.sizes(), Sizes::of(&text), "{rule:?} {}", value.id());
                assert!(ids.insert(value.id()), "{rule:?} {} twice", value.id());
                assert!(
                    texts.insert(text),
                    "{rule:?} {} says nothing new",
                    value.id()
                );
            }
        }
        assert!(
            answered.iter().all(|&times| times > 500),
            "a kind of rule was hardly tried: {answered:?}"
        );
    }

    #[test]
    fn a_side_says_in_three_words_whether_the_rule_takes_the_value() {
        assert_eq!(Side::of(true).within(), Some(true));
        assert_eq!(Side::of(false).within(), Some(false));
        assert_eq!(Side::Depends.within(), None);
    }
}
