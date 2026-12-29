//! When the program asks for support, which it does once (`D234`).
//!
//! It asks a person who uses it a lot: [`ENOUGH_VALUES`] values typed, on at least
//! [`ENOUGH_DAYS`] different days. Both, because one long evening is not use, and
//! ten starts of a program that typed nothing are not either.
//!
//! Numbers and one date are all there is to know for that. Which values they were,
//! into what and at what hour is not here and not kept anywhere, and once the
//! program has asked there is nothing left to count.

use crate::calendar::Day;

/// Values typed whole, at the least.
pub const ENOUGH_VALUES: u32 = 1000;

/// Different days with a value typed, at the least.
pub const ENOUGH_DAYS: u32 = 10;

/// How far it has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Support {
    /// The program has not asked yet, and this is the use it knows of.
    Counting(UseSoFar),
    /// It has asked, and never does again.
    Asked,
}

/// The use of the program over all its runs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UseSoFar {
    pub values: u32,
    pub days: u32,
    /// The last of those days, so that two runs on one day are one day.
    pub last_day: Option<Day>,
}

impl UseSoFar {
    /// This use with a run after it. A run may last for days: the small window
    /// stays open for as long as a person likes.
    #[must_use]
    pub fn and(self, run: UseOfRun) -> Self {
        let counted_before = u32::from(self.last_day == Some(run.first_day));
        Self {
            values: self.values.saturating_add(run.values),
            days: (self.days).saturating_add(run.days.saturating_sub(counted_before)),
            last_day: Some(run.last_day),
        }
    }

    #[must_use]
    pub const fn is_enough(self) -> bool {
        self.values >= ENOUGH_VALUES && self.days >= ENOUGH_DAYS
    }
}

/// The use in one run, which has typed at least one value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UseOfRun {
    values: u32,
    days: u32,
    first_day: Day,
    last_day: Day,
}

impl UseOfRun {
    /// The first value of a run.
    #[must_use]
    pub const fn first(today: Day) -> Self {
        Self {
            values: 1,
            days: 1,
            first_day: today,
            last_day: today,
        }
    }

    /// The run with one more value.
    #[must_use]
    pub fn and_one(self, today: Day) -> Self {
        Self {
            values: self.values.saturating_add(1),
            days: (self.days).saturating_add(u32::from(self.last_day != today)),
            first_day: self.first_day,
            last_day: today,
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    const fn day(number: i64) -> Day {
        Day::from_days_since_1970(number)
    }

    /// The use of a run that typed one value on each of these days, in order.
    fn run_on(days: &[i64]) -> UseOfRun {
        let (first, rest) = days.split_first().expect("a run typed something");
        rest.iter().fold(UseOfRun::first(day(*first)), |run, on| {
            run.and_one(day(*on))
        })
    }

    #[test]
    fn both_numbers_are_needed_and_the_edge_is_enough() {
        let so_far = |values, days| UseSoFar {
            values,
            days,
            last_day: None,
        };
        assert!(so_far(ENOUGH_VALUES, ENOUGH_DAYS).is_enough());
        assert!(!so_far(ENOUGH_VALUES - 1, ENOUGH_DAYS).is_enough());
        assert!(!so_far(ENOUGH_VALUES, ENOUGH_DAYS - 1).is_enough());
        assert!(!so_far(u32::MAX, 1).is_enough(), "one long evening");
    }

    #[test]
    fn two_runs_on_one_day_are_one_day_and_a_run_over_midnight_is_two() {
        let monday = UseSoFar::default().and(run_on(&[5, 5]));
        assert_eq!((monday.values, monday.days), (2, 1));
        let again = monday.and(run_on(&[5, 6]));
        assert_eq!((again.values, again.days), (4, 2));
        assert_eq!(again.last_day, Some(day(6)));
        assert_eq!(again.and(run_on(&[9])).days, 3);
    }

    #[test]
    fn numbers_at_their_end_stay_there() {
        let full = UseSoFar {
            values: u32::MAX,
            days: u32::MAX,
            last_day: None,
        };
        let more = full.and(run_on(&[1, 2]));
        assert_eq!((more.values, more.days), (u32::MAX, u32::MAX));
    }

    proptest! {
        /// However the values are cut into runs, the count is the one of a person
        /// who writes down each value and each day.
        #[test]
        fn the_cuts_between_runs_change_nothing(
            steps in prop::collection::vec((0_i64..3, any::<bool>()), 1..200),
        ) {
            let mut on = 0;
            let mut runs: Vec<Vec<i64>> = vec![Vec::new()];
            let mut days = std::collections::BTreeSet::new();
            for (later, new_run) in &steps {
                on += later;
                days.insert(on);
                if *new_run && runs.last().is_some_and(|run| !run.is_empty()) {
                    runs.push(Vec::new());
                }
                if let Some(run) = runs.last_mut() {
                    run.push(on);
                }
            }
            let so_far = runs
                .iter()
                .fold(UseSoFar::default(), |so_far, run| so_far.and(run_on(run)));
            prop_assert_eq!(so_far.values as usize, steps.len());
            prop_assert_eq!(so_far.days as usize, days.len());
            prop_assert_eq!(so_far.last_day, Some(day(on)));
        }

        /// A clock that was wrong for a while costs a day more or less, and never
        /// keeps the days from adding up afterwards.
        #[test]
        fn a_clock_set_back_does_not_stop_the_count(wrong in -5000_i64..5000) {
            let before = UseSoFar::default().and(run_on(&[wrong]));
            let after = (1..=20).fold(before, |so_far, on| so_far.and(run_on(&[20_000 + on])));
            prop_assert_eq!(after.days, 21);
        }
    }
}
