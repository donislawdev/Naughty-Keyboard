//! The number of a rule: the digits a person typed, held so that every sum on
//! them is exact (`number.rs` says why it is no floating-point number), and the
//! sign a field writes between the whole part and the rest.

/// The most digits a number of a rule may have before its decimal separator:
/// enough for the largest number of 64 bits.
pub const MAX_WHOLE_DIGITS: usize = 20;

/// The most digits it may have after it.
pub const MAX_PLACES: u32 = 10;

/// A decimal number, held as a count of its last place: 99.50 is 9950 with two
/// places. How many places it was written with is part of it, so a bound comes
/// out the way it was typed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decimal {
    pub(super) digits: i128,
    pub(super) places: u32,
}

/// Why a text is not a number a rule can hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecimalProblem {
    /// Not digits, with a minus in front and a point between two of them at
    /// most.
    NotANumber,
    /// More digits than [`MAX_WHOLE_DIGITS`] or [`MAX_PLACES`].
    TooLong,
}

impl Decimal {
    /// Reads a number as a program writes one: digits, a minus in front of
    /// them, a point between them. No other sign, no exponent and no
    /// separator of thousands, because a comma read as either would be a guess.
    ///
    /// # Errors
    ///
    /// The [`DecimalProblem`] that says why the text is no such number.
    pub fn parse(text: &str) -> Result<Self, DecimalProblem> {
        let (negative, unsigned) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let (whole, fraction) = match unsigned.split_once('.') {
            Some((whole, fraction)) if !fraction.is_empty() => (whole, fraction),
            Some(_) => return Err(DecimalProblem::NotANumber),
            None => (unsigned, ""),
        };
        let digits_only = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
        if whole.is_empty() || !digits_only(whole) || !digits_only(fraction) {
            return Err(DecimalProblem::NotANumber);
        }
        let whole = whole.trim_start_matches('0');
        let places = u32::try_from(fraction.len()).map_err(|_| DecimalProblem::TooLong)?;
        if whole.len() > MAX_WHOLE_DIGITS || places > MAX_PLACES {
            return Err(DecimalProblem::TooLong);
        }
        // Thirty digits at most by now, and the type holds thirty-eight.
        let digits = whole
            .bytes()
            .chain(fraction.bytes())
            .fold(0_i128, |sum, digit| sum * 10 + i128::from(digit - b'0'));
        Ok(Self {
            digits: if negative { -digits } else { digits },
            places,
        })
    }

    /// The same number counted in a smaller place. `places` is never smaller
    /// than the number's own.
    pub(super) const fn counted_in(self, places: u32) -> i128 {
        self.digits * 10_i128.pow(places.saturating_sub(self.places))
    }

    /// Whether both are the same number, however each is written.
    #[must_use]
    pub fn same_number(self, other: Self) -> bool {
        let places = self.places.max(other.places);
        self.counted_in(places) == other.counted_in(places)
    }

    #[must_use]
    pub const fn is_negative(self) -> bool {
        self.digits < 0
    }

    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.digits == 0
    }

    /// The digits before and after the separator, without the sign.
    pub(super) fn parts(self) -> (String, String) {
        let places = self.places as usize;
        let digits = format!(
            "{:0>width$}",
            self.digits.unsigned_abs(),
            width = places + 1
        );
        let (whole, fraction) = digits.split_at(digits.len() - places);
        (whole.to_owned(), fraction.to_owned())
    }

    /// The number written with `separator`, as a person would type it.
    #[must_use]
    pub fn written(self, separator: Separator) -> String {
        let (whole, fraction) = self.parts();
        self.signed(&whole, &fraction, separator)
    }

    pub(super) fn signed(self, whole: &str, fraction: &str, separator: Separator) -> String {
        let sign = if self.is_negative() { "-" } else { "" };
        if fraction.is_empty() {
            format!("{sign}{whole}")
        } else {
            format!("{sign}{whole}{}{fraction}", separator.character())
        }
    }
}

/// What stands between the whole part of a number and the rest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Separator {
    Dot,
    Comma,
}

impl Separator {
    /// Both, in the order the tool names them everywhere.
    pub const ALL: [Self; 2] = [Self::Dot, Self::Comma];

    /// The word a person types and a document carries. A public name.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Dot => "dot",
            Self::Comma => "comma",
        }
    }

    /// Reads the word a person typed.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|one| one.id() == word)
    }

    #[must_use]
    pub const fn character(self) -> char {
        match self {
            Self::Dot => '.',
            Self::Comma => ',',
        }
    }

    /// The other one, which is what separates thousands where this one
    /// separates decimals.
    #[must_use]
    pub const fn other(self) -> Self {
        match self {
            Self::Dot => Self::Comma,
            Self::Comma => Self::Dot,
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;

    fn number(text: &str) -> Decimal {
        Decimal::parse(text).unwrap_or_else(|problem| panic!("{text}: {problem:?}"))
    }

    #[test]
    fn a_number_is_digits_with_a_minus_and_a_point_and_nothing_else() {
        for (text, back) in [
            ("0", "0"),
            ("007", "7"),
            ("-0", "0"),
            ("-1.50", "-1.50"),
            ("0.01", "0.01"),
            ("00000000000000000000000001", "1"),
            ("18446744073709551615", "18446744073709551615"),
            (
                "99999999999999999999.9999999999",
                "99999999999999999999.9999999999",
            ),
        ] {
            assert_eq!(number(text).written(Separator::Dot), back, "{text}");
        }
        for text in [
            "", "-", ".", "1.", ".5", "+1", "1e2", "1,5", "1 000", "--1", "1.2.3", "0x10",
            "\u{0661}",
        ] {
            assert_eq!(
                Decimal::parse(text),
                Err(DecimalProblem::NotANumber),
                "{text}"
            );
        }
        for text in ["100000000000000000000", "0.12345678901"] {
            assert_eq!(Decimal::parse(text), Err(DecimalProblem::TooLong), "{text}");
        }
        assert!(number("1.50").same_number(number("1.5")));
        assert!(!number("1.50").same_number(number("1.51")));
    }
}
