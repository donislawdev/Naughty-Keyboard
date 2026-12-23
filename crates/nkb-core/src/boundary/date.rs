//! The values of a range of days.
//!
//! A specification says "from 1 January to 31 December 2026". The values worth
//! trying are the first and the last day with their neighbours, 29 February
//! when the range has one, a day that is in no calendar, and one day of the
//! range written the other ways people write it.
//!
//! # Why the day written other ways is not the last one
//!
//! 31/12/2026 cannot be read wrong: there is no month 31. The day that shows a
//! field reading the month as the day is one where both numbers are twelve or
//! less, so the other ways of writing are tried on such a day of the range
//! ([`DateRange::sample`]), the latest there is.

use super::{EMPTY_ID, Side};
use crate::calendar::{Day, days_in_month, is_leap_year};

/// The first year a bound may have. A field that takes dates knows no year
/// zero.
const FIRST_YEAR: i32 = 1;

/// The last one: every way of writing here has four digits for the year.
const LAST_YEAR: i32 = 9999;

/// How a field writes a day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateNotation {
    /// 2026-12-31, the ISO 8601 way.
    Iso,
    /// 31.12.2026.
    Dotted,
    /// 31/12/2026.
    DayFirst,
    /// 12/31/2026.
    MonthFirst,
}

impl DateNotation {
    /// Every notation, in the order the tool names them everywhere.
    pub const ALL: [Self; 4] = [Self::Iso, Self::Dotted, Self::DayFirst, Self::MonthFirst];

    /// The word a person types and a document carries. A public name.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Iso => "iso",
            Self::Dotted => "dotted",
            Self::DayFirst => "day-first",
            Self::MonthFirst => "month-first",
        }
    }

    /// Reads the word a person typed.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|one| one.id() == word)
    }

    /// The three parts in the order of this notation, each already text.
    fn arranged(self, year: &str, month: &str, day: &str) -> String {
        match self {
            Self::Iso => format!("{year}-{month}-{day}"),
            Self::Dotted => format!("{day}.{month}.{year}"),
            Self::DayFirst => format!("{day}/{month}/{year}"),
            Self::MonthFirst => format!("{month}/{day}/{year}"),
        }
    }

    /// `day` written this way.
    #[must_use]
    pub fn written(self, day: Day) -> String {
        let (year, month, day) = day.civil();
        self.parts(year, month, day)
    }

    /// The parts written this way, whether or not there is such a day.
    fn parts(self, year: i32, month: u32, day: u32) -> String {
        self.arranged(
            &format!("{year:04}"),
            &format!("{month:02}"),
            &format!("{day:02}"),
        )
    }
}

/// Why a range cannot be answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateProblem {
    /// Neither a first nor a last day was given.
    NoBound,
    /// The first day is after the last.
    FirstAfterLast,
}

/// Reads a day a person typed as 2026-12-31: four digits, two and two, and a
/// day there is.
#[must_use]
pub fn parse_day(text: &str) -> Option<Day> {
    let parts: Vec<&str> = text.split('-').collect();
    let [year, month, day] = parts.as_slice() else {
        return None;
    };
    let number = |part: &str, width: usize| {
        (part.len() == width && part.bytes().all(|byte| byte.is_ascii_digit()))
            .then(|| part.parse::<u32>().ok())
            .flatten()
    };
    let year = i32::try_from(number(year, 4)?).ok()?;
    if year < FIRST_YEAR {
        return None;
    }
    Day::from_civil(year, number(month, 2)?, number(day, 2)?)
}

/// The range a field states: a first day, a last day or both, and how it
/// writes a day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateRange {
    first: Option<Day>,
    last: Option<Day>,
    notation: DateNotation,
}

impl DateRange {
    /// A range that can be answered. A day outside the years 1 to 9999 is
    /// brought to the nearest of them, because no way of writing here has room
    /// for it.
    ///
    /// # Errors
    ///
    /// The [`DateProblem`] that names what is wrong with the two days.
    pub fn new(
        first: Option<Day>,
        last: Option<Day>,
        notation: DateNotation,
    ) -> Result<Self, DateProblem> {
        if first.is_none() && last.is_none() {
            return Err(DateProblem::NoBound);
        }
        if let (Some(first), Some(last)) = (first, last)
            && first > last
        {
            return Err(DateProblem::FirstAfterLast);
        }
        Ok(Self {
            first: first.map(written_day),
            last: last.map(written_day),
            notation,
        })
    }

    #[must_use]
    pub const fn first(self) -> Option<Day> {
        self.first
    }

    #[must_use]
    pub const fn last(self) -> Option<Day> {
        self.last
    }

    #[must_use]
    pub const fn notation(self) -> DateNotation {
        self.notation
    }

    fn holds(self, day: Day) -> bool {
        self.first.is_none_or(|first| day >= first) && self.last.is_none_or(|last| day <= last)
    }

    /// The days of the range from the end that is known, nearest first: back
    /// from the last day, or forward from the first where there is no last.
    /// Eight years of them at most, which holds a 29 February wherever the
    /// range starts, except across a year like 1900.
    fn days_from_the_last(self) -> impl Iterator<Item = Day> {
        const EIGHT_YEARS: i64 = 366 * 8;
        let (start, way) = match (self.last, self.first) {
            (Some(last), _) => (last, -1),
            (None, Some(first)) => (first, 1),
            // A range has a bound (`DateRange::new`).
            (None, None) => (Day::UNIX_EPOCH, 1),
        };
        (0..=EIGHT_YEARS)
            .map(move |steps| start.after(steps * way))
            .take_while(move |&day| self.holds(day))
    }

    /// The day of the range the other ways of writing are tried on: the
    /// nearest to the end whose day and month are both a single digit and not
    /// the same one, so that a swap and a dropped zero both show. In a range
    /// without one, a day whose two numbers can be swapped, and in a range
    /// without that either, the end itself.
    #[must_use]
    pub fn sample(self) -> Day {
        let nearest = |most: u32| {
            self.days_from_the_last().find(|day| {
                let (_, month, day) = day.civil();
                month <= most && day <= most && month != day
            })
        };
        nearest(9)
            .or_else(|| nearest(12))
            .or(self.last)
            .or(self.first)
            .unwrap_or(Day::UNIX_EPOCH)
    }

    /// A day no calendar has, whose neighbours are both inside the range, so
    /// that nothing but its not existing can be why the field refuses it. A
    /// 29 February where there is one, the day after the last of another
    /// month where there is not.
    fn no_such_day(self) -> Option<(i32, u32, u32)> {
        let mut fallback = None;
        for day in self.days_from_the_last() {
            let (year, month, last) = day.civil();
            let ends_month = last == days_in_month(year, month);
            if !ends_month || last == 31 || !self.holds(day.after(1)) {
                continue;
            }
            let missing = (year, month, last + 1);
            if month == 2 && !is_leap_year(year) {
                return Some(missing);
            }
            fallback = fallback.or(Some(missing));
        }
        fallback
    }
}

/// `day`, or the nearest one with a year of four digits.
fn written_day(day: Day) -> Day {
    let first = Day::from_civil(FIRST_YEAR, 1, 1).unwrap_or(day);
    let last = Day::from_civil(LAST_YEAR, 12, 31).unwrap_or(day);
    day.clamp(first, last)
}

/// What a value of a range is there to show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateKind {
    Empty,
    BeforeFirst,
    First,
    AfterFirst,
    BeforeLast,
    Last,
    AfterLast,
    /// A 29 February inside the range.
    LeapDay,
    /// A day in no calendar.
    NoSuchDay,
    /// From here on: one day of the range, written another way.
    Iso,
    Dotted,
    DayFirst,
    MonthFirst,
    ShortYear,
    NoLeadingZeros,
    /// The last day with the last second of it.
    EndOfDay,
}

impl DateKind {
    /// Every kind, in the order values come out.
    pub const ALL: [Self; 16] = [
        Self::Empty,
        Self::BeforeFirst,
        Self::First,
        Self::AfterFirst,
        Self::BeforeLast,
        Self::Last,
        Self::AfterLast,
        Self::LeapDay,
        Self::NoSuchDay,
        Self::Iso,
        Self::Dotted,
        Self::DayFirst,
        Self::MonthFirst,
        Self::ShortYear,
        Self::NoLeadingZeros,
        Self::EndOfDay,
    ];

    /// The identifier of the value of this kind. A public name.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Empty => EMPTY_ID,
            Self::BeforeFirst => "before-first",
            Self::First => "first",
            Self::AfterFirst => "after-first",
            Self::BeforeLast => "before-last",
            Self::Last => "last",
            Self::AfterLast => "after-last",
            Self::LeapDay => "leap-day",
            Self::NoSuchDay => "no-such-day",
            Self::Iso => DateNotation::Iso.id(),
            Self::Dotted => DateNotation::Dotted.id(),
            Self::DayFirst => DateNotation::DayFirst.id(),
            Self::MonthFirst => DateNotation::MonthFirst.id(),
            Self::ShortYear => "short-year",
            Self::NoLeadingZeros => "no-leading-zeros",
            Self::EndOfDay => "end-of-day",
        }
    }

    const fn of(notation: DateNotation) -> Self {
        match notation {
            DateNotation::Iso => Self::Iso,
            DateNotation::Dotted => Self::Dotted,
            DateNotation::DayFirst => Self::DayFirst,
            DateNotation::MonthFirst => Self::MonthFirst,
        }
    }
}

/// One value of the answer to a range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateValue {
    kind: DateKind,
    day: Option<Day>,
    side: Side,
    text: String,
}

impl DateValue {
    #[must_use]
    pub const fn kind(&self) -> DateKind {
        self.kind
    }

    /// The day it stands for. `None` for the empty value and for the day no
    /// calendar has.
    #[must_use]
    pub const fn day(&self) -> Option<Day> {
        self.day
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

/// The values of a range as they are gathered, no text twice.
struct Gathered {
    range: DateRange,
    values: Vec<DateValue>,
}

impl Gathered {
    fn push(&mut self, kind: DateKind, day: Option<Day>, side: Side, text: String) {
        if self.values.iter().all(|value| value.text != text) {
            self.values.push(DateValue {
                kind,
                day,
                side,
                text,
            });
        }
    }

    /// A day the field's own way, on the side the range puts it.
    fn day(&mut self, kind: DateKind, day: Day) {
        self.push(
            kind,
            Some(day),
            Side::of(self.range.holds(day)),
            self.range.notation.written(day),
        );
    }

    /// A bound between its two neighbours.
    fn bound(&mut self, bound: Day, kinds: [DateKind; 3]) {
        for (kind, away) in kinds.into_iter().zip([-1, 0, 1]) {
            self.day(kind, bound.after(away));
        }
    }

    /// One day of the range, written the other ways, and the end of it with a
    /// time.
    fn other_ways(&mut self) {
        let own = self.range.notation;
        let sample = self.range.sample();
        for notation in DateNotation::ALL.into_iter().filter(|&one| one != own) {
            self.push(
                DateKind::of(notation),
                Some(sample),
                Side::Depends,
                notation.written(sample),
            );
        }
        let (year, month, day) = sample.civil();
        self.push(
            DateKind::ShortYear,
            Some(sample),
            Side::Depends,
            own.arranged(
                &format!("{:02}", year.rem_euclid(100)),
                &format!("{month:02}"),
                &format!("{day:02}"),
            ),
        );
        // Where both have two digits there is no zero to drop, and the text is
        // the day itself.
        if month < 10 || day < 10 {
            self.push(
                DateKind::NoLeadingZeros,
                Some(sample),
                Side::Depends,
                own.arranged(&format!("{year:04}"), &month.to_string(), &day.to_string()),
            );
        }
        if let Some(end) = self.range.last.or(self.range.first) {
            let between = if own == DateNotation::Iso { 'T' } else { ' ' };
            self.push(
                DateKind::EndOfDay,
                Some(end),
                Side::Depends,
                format!("{}{between}23:59:59", own.written(end)),
            );
        }
    }
}

/// Every value that answers `range`, in the order of [`DateKind::ALL`].
#[must_use]
pub(super) fn values(range: DateRange) -> Vec<DateValue> {
    let mut gathered = Gathered {
        range,
        values: Vec::with_capacity(DateKind::ALL.len()),
    };
    gathered.push(DateKind::Empty, None, Side::Depends, String::new());
    if let Some(first) = range.first {
        gathered.bound(
            first,
            [DateKind::BeforeFirst, DateKind::First, DateKind::AfterFirst],
        );
    }
    if let Some(last) = range.last {
        gathered.bound(
            last,
            [DateKind::BeforeLast, DateKind::Last, DateKind::AfterLast],
        );
    }
    let leap = range
        .days_from_the_last()
        .find(|day| matches!(day.civil(), (_, 2, 29)));
    if let Some(leap) = leap {
        gathered.day(DateKind::LeapDay, leap);
    }
    if let Some((year, month, day)) = range.no_such_day() {
        gathered.push(
            DateKind::NoSuchDay,
            None,
            Side::Refused,
            range.notation.parts(year, month, day),
        );
    }
    gathered.other_ways();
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

    fn day(text: &str) -> Day {
        parse_day(text).unwrap_or_else(|| panic!("{text} is a day"))
    }

    fn range(first: &str, last: &str, notation: DateNotation) -> DateRange {
        let one = |text: &str| (!text.is_empty()).then(|| day(text));
        DateRange::new(one(first), one(last), notation).expect("a range")
    }

    fn told(range: DateRange) -> Vec<String> {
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
    fn a_day_is_read_only_the_iso_way_and_only_when_there_is_one() {
        assert_eq!(day("2026-12-31").civil(), (2026, 12, 31));
        assert_eq!(day("0001-01-01").civil(), (1, 1, 1));
        for text in [
            "",
            "2026-2-3",
            "2026-02-29",
            "2026-13-01",
            "2026-00-10",
            "0000-01-01",
            "26-01-01",
            "31.12.2026",
            "2026-12-31 ",
            "2026-12-31-1",
            "-2026-12-31",
            "\u{0662}026-12-31",
        ] {
            assert_eq!(parse_day(text), None, "{text}");
        }
    }

    #[test]
    fn a_year_gives_its_bounds_a_day_that_is_not_and_an_ambiguous_day_other_ways() {
        assert_eq!(
            told(range("2026-01-01", "2026-12-31", DateNotation::Iso)),
            [
                "empty ? ",
                "before-first - 2025-12-31",
                "first + 2026-01-01",
                "after-first + 2026-01-02",
                "before-last + 2026-12-30",
                "last + 2026-12-31",
                "after-last - 2027-01-01",
                "no-such-day - 2026-02-29",
                "dotted ? 08.09.2026",
                "day-first ? 08/09/2026",
                "month-first ? 09/08/2026",
                "short-year ? 26-09-08",
                "no-leading-zeros ? 2026-9-8",
                "end-of-day ? 2026-12-31T23:59:59",
            ]
        );
    }

    #[test]
    fn a_leap_day_inside_the_range_is_tried_and_the_field_writes_days_its_own_way() {
        let told = told(range("2026-03-01", "2028-03-31", DateNotation::Dotted));
        for expected in [
            "before-first - 28.02.2026",
            "last + 31.03.2028",
            "after-last - 01.04.2028",
            "leap-day + 29.02.2028",
            "no-such-day - 29.02.2027",
            "iso ? 2028-03-09",
            "short-year ? 09.03.28",
            "no-leading-zeros ? 9.3.2028",
            "end-of-day ? 31.03.2028 23:59:59",
        ] {
            assert!(told.contains(&expected.to_owned()), "{expected}: {told:?}");
        }
        assert!(!told.iter().any(|told| told.starts_with("dotted")));
    }

    #[test]
    fn a_short_range_leaves_out_what_it_cannot_show() {
        // One day: its neighbours are outside, and there is no missing day
        // between two days of the range.
        let one = told(range("2026-06-15", "2026-06-15", DateNotation::MonthFirst));
        assert_eq!(
            one[..4],
            [
                "empty ? ",
                "before-first - 06/14/2026",
                "first + 06/15/2026",
                "after-first - 06/16/2026",
            ]
        );
        assert!(!one.iter().any(|told| told.starts_with("no-such-day")));
        assert!(!one.iter().any(|told| told.starts_with("leap-day")));
        // Two months without February: the 31 June.
        let summer = told(range("2026-06-01", "2026-07-15", DateNotation::Iso));
        assert!(summer.contains(&"no-such-day - 2026-06-31".to_owned()));
        // A range of late autumn has no day with two single digits.
        let late = told(range("2026-10-15", "2026-12-31", DateNotation::Iso));
        assert!(
            late.contains(&"day-first ? 11/12/2026".to_owned()),
            "{late:?}"
        );
        assert!(!late.iter().any(|told| told.starts_with("no-leading-zeros")));
    }

    #[test]
    fn one_bound_is_enough_and_the_ends_of_the_calendar_hold() {
        let from = told(range("2026-12-23", "", DateNotation::Iso));
        assert!(from.contains(&"before-first - 2026-12-22".to_owned()));
        assert!(from.contains(&"leap-day + 2028-02-29".to_owned()));
        assert!(from.contains(&"no-such-day - 2027-02-29".to_owned()));
        assert!(from.contains(&"day-first ? 02/01/2027".to_owned()));
        assert!(!from.iter().any(|told| told.contains("last")));

        let ends = told(range("0001-01-01", "9999-12-31", DateNotation::Iso));
        assert!(ends.contains(&"before-first - 0000-12-31".to_owned()));
        assert!(ends.contains(&"after-last - 10000-01-01".to_owned()));
    }

    #[test]
    fn a_range_needs_a_bound_and_a_first_day_not_after_the_last() {
        let new = |first: Option<&str>, last: Option<&str>| {
            DateRange::new(first.map(day), last.map(day), DateNotation::Iso).err()
        };
        assert_eq!(new(None, None), Some(DateProblem::NoBound));
        assert_eq!(
            new(Some("2026-01-02"), Some("2026-01-01")),
            Some(DateProblem::FirstAfterLast)
        );
        assert_eq!(new(Some("2026-01-01"), Some("2026-01-01")), None);
        // A day no notation has room for is brought to the nearest one.
        let far = DateRange::new(
            None,
            Some(Day::from_days_since_1970(i64::MAX)),
            DateNotation::Iso,
        )
        .expect("a range");
        assert_eq!(far.last(), Some(day("9999-12-31")));
    }

    #[test]
    fn the_kinds_have_the_names_a_document_carries() {
        let ids: Vec<&str> = DateKind::ALL.map(DateKind::id).to_vec();
        assert_eq!(
            ids,
            [
                "empty",
                "before-first",
                "first",
                "after-first",
                "before-last",
                "last",
                "after-last",
                "leap-day",
                "no-such-day",
                "iso",
                "dotted",
                "day-first",
                "month-first",
                "short-year",
                "no-leading-zeros",
                "end-of-day",
            ]
        );
        for notation in DateNotation::ALL {
            assert_eq!(DateNotation::parse(notation.id()), Some(notation));
        }
    }
}
