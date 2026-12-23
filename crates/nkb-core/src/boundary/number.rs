//! The values of a range of numbers.
//!
//! A specification says "from 1 to 100". The values worth trying are the two
//! bounds with their neighbours, zero, the same number with the sign turned,
//! a number between two steps, and one number of the range written the other
//! ways people and programs write it.
//!
//! # Digits, never a floating-point number
//!
//! 0.1 has no exact binary form, and a neighbour of 999999.99 worked out in
//! binary may come out as 1000000.0000000001. So a number here is a count of
//! its last decimal place ([`Decimal`]), and every step is a whole number.
//!
//! # What one step is
//!
//! The one the field states, counted from the least as HTML counts it. A field
//! that states none is stepped by one unit of the last place its bounds are
//! written with: 0.01 for 999999.99. A guess is not a rule, so a value between
//! such steps is [`Side::Depends`] and not refused.

use super::{Decimal, EMPTY_ID, Separator, Side};

/// Why a range cannot be answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberProblem {
    /// Neither a least nor a most was given.
    NoBound,
    /// The least is above the most.
    MinAboveMax,
    /// The step is zero or less.
    StepNotPositive,
}

/// The range a field states: a least, a most or both, the step between two
/// numbers it takes, and how it writes a decimal number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumberRange {
    min: Option<Decimal>,
    max: Option<Decimal>,
    step: Option<Decimal>,
    separator: Separator,
}

impl NumberRange {
    /// A range that can be answered.
    ///
    /// # Errors
    ///
    /// The [`NumberProblem`] that names what is wrong with the numbers.
    pub fn new(
        min: Option<Decimal>,
        max: Option<Decimal>,
        step: Option<Decimal>,
        separator: Separator,
    ) -> Result<Self, NumberProblem> {
        let range = Self {
            min,
            max,
            step,
            separator,
        };
        if min.is_none() && max.is_none() {
            return Err(NumberProblem::NoBound);
        }
        if step.is_some_and(|step| step.digits <= 0) {
            return Err(NumberProblem::StepNotPositive);
        }
        let places = range.places();
        if let (Some(least), Some(most)) = (min, max)
            && least.counted_in(places) > most.counted_in(places)
        {
            return Err(NumberProblem::MinAboveMax);
        }
        Ok(range)
    }

    #[must_use]
    pub const fn min(self) -> Option<Decimal> {
        self.min
    }

    #[must_use]
    pub const fn max(self) -> Option<Decimal> {
        self.max
    }

    /// The step the field states, when it states one.
    #[must_use]
    pub const fn step(self) -> Option<Decimal> {
        self.step
    }

    #[must_use]
    pub const fn separator(self) -> Separator {
        self.separator
    }

    /// The most decimal places any number of the rule is written with.
    fn places(self) -> u32 {
        [self.min, self.max, self.step]
            .into_iter()
            .flatten()
            .map(|number| number.places)
            .max()
            .unwrap_or(0)
    }

    /// The numbers the field takes, counted in the last place of the rule.
    fn grid(self) -> Grid {
        let places = self.places();
        let counted = |number: Option<Decimal>| number.map(|number| number.counted_in(places));
        Grid {
            places,
            base: counted(self.min).unwrap_or(0),
            step: counted(self.step).unwrap_or(1),
            min: counted(self.min),
            max: counted(self.max),
        }
    }
}

/// The numbers a field takes: `base` and every `step` from it, between the
/// bounds. Everything is a count of one decimal place.
#[derive(Debug, Clone, Copy)]
struct Grid {
    places: u32,
    base: i128,
    step: i128,
    min: Option<i128>,
    max: Option<i128>,
}

impl Grid {
    /// How far `number` is past the last step at or under it.
    const fn past_step(self, number: i128) -> i128 {
        (number - self.base).rem_euclid(self.step)
    }

    /// The nearest step under `number`.
    const fn under(self, number: i128) -> i128 {
        match self.past_step(number) {
            0 => number - self.step,
            past => number - past,
        }
    }

    /// The nearest step over `number`.
    const fn over(self, number: i128) -> i128 {
        number - self.past_step(number) + self.step
    }

    fn in_bounds(self, number: i128) -> bool {
        self.min.is_none_or(|least| number >= least) && self.max.is_none_or(|most| number <= most)
    }

    fn holds(self, number: i128) -> bool {
        self.in_bounds(number) && self.past_step(number) == 0
    }

    /// The largest number the field takes, or the least where there is no
    /// most: the one the other ways of writing are tried on.
    fn sample(self) -> i128 {
        match self.max {
            Some(most) => most - self.past_step(most),
            None => self.base,
        }
    }

    const fn decimal(self, number: i128) -> Decimal {
        Decimal {
            digits: number,
            places: self.places,
        }
    }

    /// A number between two steps, inside the bounds when there is one: one
    /// unit of the last place past a step, or half a unit where the step is
    /// that unit.
    fn between(self) -> Option<Decimal> {
        let step = self.min.unwrap_or_else(|| self.under(self.sample()));
        if self.step > 1 {
            return self.in_bounds(step + 1).then(|| self.decimal(step + 1));
        }
        // Half a unit past a step is inside when the next step is.
        self.in_bounds(step + 1).then_some(Decimal {
            digits: step * 10 + 5,
            places: self.places + 1,
        })
    }
}

/// What a value of a range is there to show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberKind {
    Empty,
    BelowMin,
    Min,
    AboveMin,
    BelowMax,
    Max,
    AboveMax,
    Zero,
    /// A bound with its sign turned.
    Negated,
    /// A number the step of the field skips.
    BetweenSteps,
    /// From here on: one number of the range, written another way.
    LeadingZeros,
    PlusSign,
    Exponent,
    TrailingZero,
    OtherSeparator,
    Grouped,
    GroupedSpace,
}

impl NumberKind {
    /// Every kind, in the order values come out.
    pub const ALL: [Self; 17] = [
        Self::Empty,
        Self::BelowMin,
        Self::Min,
        Self::AboveMin,
        Self::BelowMax,
        Self::Max,
        Self::AboveMax,
        Self::Zero,
        Self::Negated,
        Self::BetweenSteps,
        Self::LeadingZeros,
        Self::PlusSign,
        Self::Exponent,
        Self::TrailingZero,
        Self::OtherSeparator,
        Self::Grouped,
        Self::GroupedSpace,
    ];

    /// The identifier of the value of this kind. A public name.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Empty => EMPTY_ID,
            Self::BelowMin => "below-min",
            Self::Min => "min",
            Self::AboveMin => "above-min",
            Self::BelowMax => "below-max",
            Self::Max => "max",
            Self::AboveMax => "above-max",
            Self::Zero => "zero",
            Self::Negated => "negated",
            Self::BetweenSteps => "between-steps",
            Self::LeadingZeros => "leading-zeros",
            Self::PlusSign => "plus-sign",
            Self::Exponent => "exponent",
            Self::TrailingZero => "trailing-zero",
            Self::OtherSeparator => "other-separator",
            Self::Grouped => "grouped",
            Self::GroupedSpace => "grouped-space",
        }
    }
}

/// One value of the answer to a range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberValue {
    kind: NumberKind,
    number: Option<Decimal>,
    side: Side,
    text: String,
}

impl NumberValue {
    #[must_use]
    pub const fn kind(&self) -> NumberKind {
        self.kind
    }

    /// The number it stands for. `None` for the empty value.
    #[must_use]
    pub const fn number(&self) -> Option<Decimal> {
        self.number
    }

    #[must_use]
    pub const fn side(&self) -> Side {
        self.side
    }

    /// What is typed.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }
}

/// The values of a range as they are gathered: no text twice, and no number
/// twice among those written the field's own way.
struct Gathered {
    range: NumberRange,
    grid: Grid,
    values: Vec<NumberValue>,
}

impl Gathered {
    fn push(&mut self, kind: NumberKind, number: Option<Decimal>, side: Side, text: String) {
        if self.values.iter().all(|value| value.text != text) {
            self.values.push(NumberValue {
                kind,
                number,
                side,
                text,
            });
        }
    }

    /// A number the field's own way, on the side the range puts it.
    fn number(&mut self, kind: NumberKind, number: Decimal) {
        let known = |value: &NumberValue| {
            value
                .number
                .is_some_and(|earlier| earlier.same_number(number))
        };
        if !self.values.iter().any(known) {
            let side = Side::of(self.grid.holds(number.counted_in(self.grid.places)));
            self.push(
                kind,
                Some(number),
                side,
                number.written(self.range.separator),
            );
        }
    }

    /// A bound, as it was typed, between its two neighbours.
    fn bound(&mut self, bound: Decimal, kinds: [NumberKind; 3]) {
        let [under, at, over] = kinds;
        let counted = bound.counted_in(self.grid.places);
        self.number(under, self.grid.decimal(self.grid.under(counted)));
        self.number(at, bound);
        self.number(over, self.grid.decimal(self.grid.over(counted)));
    }

    /// `number` of the range, written the other ways.
    fn other_ways(&mut self, number: Decimal) {
        let own = self.range.separator;
        let sign = if number.is_negative() { "-" } else { "" };
        let (whole, fraction) = number.parts();
        let longer = Decimal {
            digits: number.digits * 10,
            places: number.places + 1,
        };
        let mut ways = vec![(
            NumberKind::LeadingZeros,
            number.signed(&format!("00{whole}"), &fraction, own),
        )];
        if !number.is_negative() {
            ways.push((NumberKind::PlusSign, format!("+{}", number.written(own))));
        }
        if !number.is_zero() {
            ways.push((
                NumberKind::Exponent,
                format!("{sign}{}", exponent(number, own)),
            ));
        }
        ways.push((NumberKind::TrailingZero, longer.written(own)));
        let decimal = if number.places > 0 { number } else { longer };
        ways.push((NumberKind::OtherSeparator, decimal.written(own.other())));
        if whole.len() > 3 {
            for (kind, between) in [
                (NumberKind::Grouped, own.other().character()),
                (NumberKind::GroupedSpace, ' '),
            ] {
                ways.push((
                    kind,
                    number.signed(&grouped(&whole, between), &fraction, own),
                ));
            }
        }
        for (kind, text) in ways {
            self.push(kind, Some(number), Side::Depends, text);
        }
    }
}

/// The digits of `number` with one before the separator and a power of ten:
/// `1e2` for 100, `9.9999999e5` for 999999.99.
fn exponent(number: Decimal, separator: Separator) -> String {
    let digits = number.digits.unsigned_abs().to_string();
    let power = digits.len() as i64 - 1 - i64::from(number.places);
    let short = digits.trim_end_matches('0');
    let (first, rest) = short.split_at(1);
    if rest.is_empty() {
        format!("{first}e{power}")
    } else {
        format!("{first}{}{rest}e{power}", separator.character())
    }
}

/// `digits` in threes from the right, with `between` between the groups.
fn grouped(digits: &str, between: char) -> String {
    let mut grouped = String::with_capacity(digits.len() * 2);
    for (at, digit) in digits.char_indices() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            grouped.push(between);
        }
        grouped.push(digit);
    }
    grouped
}

/// Every value that answers `range`, in the order of [`NumberKind::ALL`].
#[must_use]
pub(super) fn values(range: NumberRange) -> Vec<NumberValue> {
    let grid = range.grid();
    let mut gathered = Gathered {
        range,
        grid,
        values: Vec::with_capacity(NumberKind::ALL.len()),
    };
    gathered.push(NumberKind::Empty, None, Side::Depends, String::new());
    if let Some(least) = range.min {
        gathered.bound(
            least,
            [NumberKind::BelowMin, NumberKind::Min, NumberKind::AboveMin],
        );
    }
    if let Some(most) = range.max {
        gathered.bound(
            most,
            [NumberKind::BelowMax, NumberKind::Max, NumberKind::AboveMax],
        );
    }
    gathered.number(
        NumberKind::Zero,
        Decimal {
            digits: 0,
            places: 0,
        },
    );
    if let Some(bound) = range.max.or(range.min).filter(|bound| !bound.is_zero()) {
        gathered.number(
            NumberKind::Negated,
            Decimal {
                digits: -bound.digits,
                places: bound.places,
            },
        );
    }
    if let Some(between) = grid.between() {
        let side = if range.step.is_some() {
            Side::Refused
        } else {
            Side::Depends
        };
        gathered.push(
            NumberKind::BetweenSteps,
            Some(between),
            side,
            between.written(range.separator),
        );
    }
    // The bound as it was typed where the field takes it, so the other ways
    // of writing differ from the value they are compared with in one thing.
    let sample = grid.decimal(grid.sample());
    let typed = [range.max, range.min]
        .into_iter()
        .flatten()
        .find(|bound| bound.same_number(sample));
    gathered.other_ways(typed.unwrap_or(sample));
    gathered.values
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;

    fn number(text: &str) -> Decimal {
        Decimal::parse(text).unwrap_or_else(|problem| panic!("{text}: {problem:?}"))
    }

    fn range(min: &str, max: &str, step: &str) -> NumberRange {
        let one = |text: &str| (!text.is_empty()).then(|| number(text));
        NumberRange::new(one(min), one(max), one(step), Separator::Dot).expect("a range")
    }

    /// Each value as `id side text`, with the side in one character.
    fn told(range: NumberRange) -> Vec<String> {
        values(range)
            .iter()
            .map(|value| {
                let side = match value.side() {
                    Side::Accepted => '+',
                    Side::Refused => '-',
                    Side::Depends => '?',
                };
                format!("{} {side} {}", value.kind().id(), value.text())
            })
            .collect()
    }

    #[test]
    fn a_range_needs_a_bound_a_least_not_above_the_most_and_a_step_over_zero() {
        let new = |min: Option<&str>, max: Option<&str>, step: Option<&str>| {
            NumberRange::new(
                min.map(number),
                max.map(number),
                step.map(number),
                Separator::Dot,
            )
            .err()
        };
        assert_eq!(new(None, None, Some("1")), Some(NumberProblem::NoBound));
        assert_eq!(
            new(Some("1.01"), Some("1"), None),
            Some(NumberProblem::MinAboveMax)
        );
        assert_eq!(new(Some("1"), Some("1.00"), None), None);
        for step in ["0", "0.0", "-1"] {
            assert_eq!(
                new(Some("1"), None, Some(step)),
                Some(NumberProblem::StepNotPositive),
                "{step}"
            );
        }
    }

    #[test]
    fn one_to_a_hundred_is_the_bounds_the_signs_the_steps_and_the_ways_of_writing() {
        assert_eq!(
            told(range("1", "100", "")),
            [
                "empty ? ",
                "below-min - 0",
                "min + 1",
                "above-min + 2",
                "below-max + 99",
                "max + 100",
                "above-max - 101",
                // Zero is there already, under the least.
                "negated - -100",
                "between-steps ? 1.5",
                "leading-zeros ? 00100",
                "plus-sign ? +100",
                "exponent ? 1e2",
                "trailing-zero ? 100.0",
                "other-separator ? 100,0",
            ]
        );
    }

    #[test]
    fn money_is_stepped_by_its_last_place_and_written_with_its_own_separator() {
        assert_eq!(
            told(range("0.01", "999999.99", "")),
            [
                "empty ? ",
                "below-min - 0.00",
                "min + 0.01",
                "above-min + 0.02",
                "below-max + 999999.98",
                "max + 999999.99",
                "above-max - 1000000.00",
                "negated - -999999.99",
                "between-steps ? 0.015",
                "leading-zeros ? 00999999.99",
                "plus-sign ? +999999.99",
                "exponent ? 9.9999999e5",
                "trailing-zero ? 999999.990",
                "other-separator ? 999999,99",
                "grouped ? 999,999.99",
                "grouped-space ? 999 999.99",
            ]
        );
        let comma = NumberRange::new(None, Some(number("1234.5")), None, Separator::Comma)
            .expect("a range");
        let texts: Vec<String> = values(comma)
            .iter()
            .map(|value| value.text().to_owned())
            .collect();
        for text in [
            "1234,5", "1234,6", "1234.5", "1.234,5", "1 234,5", "1,2345e3",
        ] {
            assert!(texts.iter().any(|one| one == text), "{text}: {texts:?}");
        }
    }

    #[test]
    fn a_stated_step_counts_from_the_least_and_a_bound_off_it_is_refused() {
        // 1, 5, 9: ten is no step from one, so the field that states a most of
        // ten takes nine at most.
        assert_eq!(
            told(range("1", "10", "4"))[1..9],
            [
                "below-min - -3",
                "min + 1",
                "above-min + 5",
                "below-max + 9",
                "max - 10",
                "above-max - 13",
                "zero - 0",
                "negated - -10",
            ]
        );
        assert!(told(range("1", "10", "4")).contains(&"between-steps - 2".to_owned()));
        assert!(told(range("1", "10", "4")).contains(&"leading-zeros ? 009".to_owned()));
        // The step of a number field that states none is one.
        assert!(told(range("0", "10", "1")).contains(&"between-steps - 0.5".to_owned()));
        assert!(told(range("0", "1", "0.25")).contains(&"between-steps - 0.01".to_owned()));
        // With no least, steps are counted from zero.
        assert_eq!(
            told(range("", "10", "4"))[1..4],
            ["below-max + 8", "max - 10", "above-max - 12"]
        );
    }

    #[test]
    fn a_range_of_one_number_and_one_through_zero_give_each_number_once() {
        assert_eq!(
            told(range("5", "5", "")),
            [
                "empty ? ",
                "below-min - 4",
                "min + 5",
                "above-min - 6",
                "zero - 0",
                "negated - -5",
                "leading-zeros ? 005",
                "plus-sign ? +5",
                "exponent ? 5e0",
                "trailing-zero ? 5.0",
                "other-separator ? 5,0",
            ]
        );
        let through = told(range("-10", "10", ""));
        assert!(through.contains(&"min + -10".to_owned()));
        assert!(through.contains(&"zero + 0".to_owned()));
        assert!(!through.iter().any(|told| told.starts_with("negated")));
        // Zero as the only number: its sign cannot be turned and it has no
        // power of ten.
        let zero = told(range("0", "0", ""));
        assert!(zero.contains(&"min + 0".to_owned()));
        for kind in ["negated", "exponent", "between-steps"] {
            assert!(!zero.iter().any(|told| told.starts_with(kind)), "{kind}");
        }
    }

    #[test]
    fn numbers_under_zero_keep_their_minus_in_every_way_of_writing() {
        let below = told(range("", "-1000", ""));
        for expected in [
            "above-max - -999",
            "negated - 1000",
            "leading-zeros ? -001000",
            "exponent ? -1e3",
            "grouped ? -1,000",
            "grouped-space ? -1 000",
        ] {
            assert!(
                below.contains(&expected.to_owned()),
                "{expected}: {below:?}"
            );
        }
        assert!(!below.iter().any(|told| told.starts_with("plus-sign")));
    }

    #[test]
    fn the_largest_numbers_are_worked_out_to_the_last_digit() {
        let most = "99999999999999999999.9999999999";
        let told = told(range(
            "-99999999999999999999.9999999999",
            most,
            "0.0000000003",
        ));
        assert!(told.contains(&format!("leading-zeros ? 00{most}")));
        let whole = told_of("18446744073709551615");
        assert!(whole.contains(&"above-max - 18446744073709551616".to_owned()));
        assert!(whole.contains(&"exponent ? 1.8446744073709551615e19".to_owned()));
    }

    fn told_of(max: &str) -> Vec<String> {
        told(range("", max, ""))
    }

    #[test]
    fn the_kinds_have_the_names_a_document_carries() {
        let ids: Vec<&str> = NumberKind::ALL.map(NumberKind::id).to_vec();
        assert_eq!(
            ids,
            [
                "empty",
                "below-min",
                "min",
                "above-min",
                "below-max",
                "max",
                "above-max",
                "zero",
                "negated",
                "between-steps",
                "leading-zeros",
                "plus-sign",
                "exponent",
                "trailing-zero",
                "other-separator",
                "grouped",
                "grouped-space",
            ]
        );
        for separator in Separator::ALL {
            assert_eq!(Separator::parse(separator.id()), Some(separator));
        }
    }
}
