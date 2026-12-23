//! One line of the form, typed a key press at a time: the digits of a length,
//! a decimal number or a day.
//!
//! # What the program types for the tester
//!
//! The hyphens of a day: eight digits are a whole one, and a hyphen, a dot or
//! a slash typed where one stands already is taken without a second. After a
//! month of one digit it puts the zero in front, so `2026-1-05` is typed the
//! way it is read. A decimal sign, whichever of the two is typed: the line
//! shows the one the field writes, so a tester with a Polish keyboard and an
//! English form does not have to hunt for the other key. And a zero in front
//! of a decimal sign typed first.
//!
//! # Nothing typed can fail to be read
//!
//! Every line holds only what one press more or less can finish. A press that
//! does not fit - a seventh digit of a length, a second minus - is the line's
//! all the same and changes nothing: handed on, it could mean something else.

use nkb_core::boundary::date::parse_day;
use nkb_core::boundary::decimal::{MAX_PLACES, MAX_WHOLE_DIGITS};
use nkb_core::boundary::{DateNotation, Decimal, MAX_LIMIT, Separator};
use nkb_core::calendar::Day;

use crate::query::{BACKSPACE, KeyPress, Pressed, is_shortcut};

/// How many digits a length may have: as many as the largest limit. A seventh
/// could only make a number that is refused, and one that no longer fits the
/// type it is read into is a failure nobody needs to be able to type.
const MAX_LENGTH_DIGITS: usize = MAX_LIMIT.ilog10() as usize + 1;

/// How many digits a whole day has: the year, the month and the day.
const DAY_DIGITS: usize = 8;

/// Where the hyphens of a day stand, counted in digits before them.
const HYPHENS_AFTER: [usize; 2] = [4, 6];

/// What a line takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Takes {
    /// A length: a whole number from nothing up.
    Length,
    /// A decimal number, with a minus or without.
    Number,
    /// The step between two numbers, which has no minus.
    Step,
    Day,
}

/// What a line holds, read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Typed<T> {
    Nothing,
    /// A part of one: a minus alone, a day without its last digits.
    Unfinished,
    /// Whole, and there is no such thing: 31 February.
    NoSuchThing,
    Is(T),
}

/// One line, as what was typed into it: digits, with a minus and a dot in a
/// number and without hyphens in a day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Line {
    takes: Takes,
    text: String,
}

impl Line {
    /// The line with `text` typed into it, as a tester would type it. What a
    /// press would not take is not in it, whatever the text holds.
    pub(super) fn with(takes: Takes, text: &str) -> Self {
        let mut line = Self {
            takes,
            text: String::new(),
        };
        for character in text.chars() {
            line.take(character);
        }
        line
    }

    pub(super) const fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// What was typed, for a window that keeps it as text (`D209`).
    pub(super) fn text(&self) -> &str {
        &self.text
    }

    /// The line as it is drawn: a number with the decimal sign the field
    /// writes, a day with its hyphens as soon as they are due.
    pub(super) fn shown(&self, separator: Separator) -> String {
        match self.takes {
            Takes::Length => self.text.clone(),
            Takes::Number | Takes::Step => self.text.replace(
                Separator::Dot.character(),
                separator.character().encode_utf8(&mut [0; 4]),
            ),
            Takes::Day => hyphenated(&self.text),
        }
    }

    /// Applies one key press. The answer says whether it was the line's.
    pub(super) fn press(&mut self, press: KeyPress<'_>) -> Pressed {
        if press.text == BACKSPACE {
            return if self.text.pop().is_some() {
                Pressed::Changed
            } else {
                Pressed::Unchanged
            };
        }
        let mut typed = press.text.chars();
        match (typed.next(), typed.next()) {
            (Some(character), None) if !is_shortcut(press) => self.take(character),
            _ => Pressed::NotOurs,
        }
    }

    fn take(&mut self, character: char) -> Pressed {
        match (self.takes, character) {
            (_, '0'..='9') => self.digit(character),
            (Takes::Number, '-') => self.minus(),
            (Takes::Number | Takes::Step, '.' | ',') => self.decimal_sign(),
            (Takes::Day, '-' | '.' | '/') => self.hyphen(),
            _ => Pressed::NotOurs,
        }
    }

    fn digit(&mut self, digit: char) -> Pressed {
        if !self.has_room() {
            return Pressed::Unchanged;
        }
        // A lone zero gives way to the digit typed after it, so a number
        // never starts with one. A day keeps every digit.
        if self.takes != Takes::Day && matches!(self.text.as_str(), "0" | "-0") {
            self.text.pop();
        }
        self.text.push(digit);
        Pressed::Changed
    }

    fn has_room(&self) -> bool {
        match self.takes {
            Takes::Length => self.text.len() < MAX_LENGTH_DIGITS,
            Takes::Day => self.text.len() < DAY_DIGITS,
            Takes::Number | Takes::Step => match self.text.split_once('.') {
                Some((_, places)) => u32::try_from(places.len()).is_ok_and(|len| len < MAX_PLACES),
                None => self.text.trim_start_matches('-').len() < MAX_WHOLE_DIGITS,
            },
        }
    }

    fn minus(&mut self) -> Pressed {
        if !self.text.is_empty() {
            return Pressed::Unchanged;
        }
        self.text.push('-');
        Pressed::Changed
    }

    fn decimal_sign(&mut self) -> Pressed {
        if self.text.contains('.') {
            return Pressed::Unchanged;
        }
        if !self.text.ends_with(|last: char| last.is_ascii_digit()) {
            self.text.push('0');
        }
        self.text.push('.');
        Pressed::Changed
    }

    fn hyphen(&mut self) -> Pressed {
        // A month typed as one digit: the one place where no hyphen is due
        // yet and what stands before it still reads one way only.
        if self.text.len() != HYPHENS_AFTER[0] + 1 {
            return Pressed::Unchanged;
        }
        self.text.insert(HYPHENS_AFTER[0], '0');
        Pressed::Changed
    }

    /// The length typed, or `None` while nothing is. Every line of a length is
    /// a number, so nothing typed can fail to be one.
    pub(super) fn length(&self) -> Option<u32> {
        self.text.parse().ok()
    }

    pub(super) fn number(&self) -> Typed<Decimal> {
        // A decimal sign with no place after it yet: the number so far.
        let whole = self.text.strip_suffix('.').unwrap_or(&self.text);
        match Decimal::parse(whole) {
            Ok(number) => Typed::Is(number),
            Err(_) if self.is_empty() => Typed::Nothing,
            Err(_) => Typed::Unfinished,
        }
    }

    pub(super) fn day(&self) -> Typed<Day> {
        match self.text.len() {
            0 => Typed::Nothing,
            DAY_DIGITS => parse_day(&hyphenated(&self.text)).map_or(Typed::NoSuchThing, Typed::Is),
            _ => Typed::Unfinished,
        }
    }
}

/// What the line of a number starts with.
pub(super) fn number_text(number: Decimal) -> String {
    number.written(Separator::Dot)
}

/// What the line of a day starts with.
pub(super) fn day_text(day: Day) -> String {
    DateNotation::Iso.written(day)
}

fn hyphenated(digits: &str) -> String {
    let mut out = String::with_capacity(DAY_DIGITS + HYPHENS_AFTER.len());
    for (at, digit) in digits.chars().enumerate() {
        out.push(digit);
        if HYPHENS_AFTER.contains(&(at + 1)) {
            out.push('-');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(takes: Takes, text: &str) -> Line {
        Line::with(takes, text)
    }

    #[test]
    fn a_length_holds_six_digits_and_never_starts_with_a_zero() {
        assert_eq!(MAX_LENGTH_DIGITS, 6);
        assert_eq!(typed(Takes::Length, "0").text(), "0");
        assert_eq!(typed(Takes::Length, "007").text(), "7");
        assert_eq!(typed(Takes::Length, "1000000").text(), "100000");
        assert_eq!(typed(Takes::Length, "-1,5").text(), "15");
        assert_eq!(typed(Takes::Length, "").length(), None);
        assert_eq!(typed(Takes::Length, "50").length(), Some(50));
    }

    #[test]
    fn a_number_takes_either_decimal_sign_and_shows_the_one_of_the_field() {
        for sign in ["1.5", "1,5"] {
            let line = typed(Takes::Number, sign);
            assert_eq!(line.text(), "1.5");
            assert_eq!(line.shown(Separator::Dot), "1.5");
            assert_eq!(line.shown(Separator::Comma), "1,5");
        }
        assert_eq!(typed(Takes::Number, ".5").text(), "0.5");
        assert_eq!(typed(Takes::Number, "-.5").text(), "-0.5");
        assert_eq!(typed(Takes::Number, "-05").text(), "-5");
        assert_eq!(typed(Takes::Number, "1.2.3-").text(), "1.23");
        assert_eq!(typed(Takes::Step, "-5").text(), "5", "a step has no minus");
        assert_eq!(
            typed(Takes::Number, "0.12345678901").text(),
            "0.1234567890",
            "ten places at most"
        );
        assert_eq!(
            typed(Takes::Number, &"9".repeat(25)).text().len(),
            MAX_WHOLE_DIGITS
        );
    }

    #[test]
    fn a_number_half_typed_is_read_or_said_to_be_unfinished() {
        let one = Decimal::parse("1").ok();
        for whole in ["1", "1."] {
            assert_eq!(
                typed(Takes::Number, whole).number(),
                one.map_or(Typed::Nothing, Typed::Is)
            );
        }
        assert_eq!(typed(Takes::Number, "").number(), Typed::Nothing);
        assert_eq!(typed(Takes::Number, "-").number(), Typed::Unfinished);
    }

    #[test]
    fn a_day_gets_its_hyphens_as_soon_as_they_are_due() {
        for (digits, shown) in [
            ("202", "202"),
            ("2026", "2026-"),
            ("20261", "2026-1"),
            ("202612", "2026-12-"),
            ("20261231", "2026-12-31"),
            ("2026-12-31", "2026-12-31"),
            ("2026.12.31", "2026-12-31"),
            ("2026/1/05", "2026-01-05"),
            ("202612319", "2026-12-31"),
            ("-2026", "2026-"),
        ] {
            assert_eq!(
                typed(Takes::Day, digits).shown(Separator::Dot),
                shown,
                "{digits}"
            );
        }
    }

    #[test]
    fn a_day_is_read_whole_and_only_when_there_is_one() {
        assert_eq!(typed(Takes::Day, "").day(), Typed::Nothing);
        assert_eq!(typed(Takes::Day, "2026-12").day(), Typed::Unfinished);
        assert_eq!(typed(Takes::Day, "20260230").day(), Typed::NoSuchThing);
        assert_eq!(typed(Takes::Day, "20261331").day(), Typed::NoSuchThing);
        assert_eq!(
            typed(Takes::Day, "20240229").day(),
            parse_day("2024-02-29").map_or(Typed::Nothing, Typed::Is)
        );
    }

    /// Whatever is typed or handed back, a line holds what it can read: no
    /// text of any characters makes one that panics or refuses its own text.
    #[test]
    fn a_line_made_from_its_own_text_is_the_same_line() {
        let alphabet: Vec<char> = "0123456789-.,/ aE\u{0665}\u{1F600}".chars().collect();
        let mut state = 0x2545_F491_4F6C_DD1D_u64;
        for _ in 0..20_000 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let mut rest = state;
            let mut text = String::new();
            for _ in 0..(state % 17) {
                let at = usize::try_from(rest % 19).unwrap_or(0) % alphabet.len();
                text.push(alphabet[at]);
                rest = rest.rotate_right(5);
            }
            for takes in [Takes::Length, Takes::Number, Takes::Step, Takes::Day] {
                let line = typed(takes, &text);
                assert_eq!(typed(takes, line.text()), line, "{takes:?} {text:?}");
                let _ = (line.length(), line.number(), line.day());
            }
        }
    }
}
