//! The browser's own checks of a field (`ValidityState`) and the note the
//! panel shows when some of them fail on what the field holds.

use super::{BrowserLabel, browser_label, page_text, pattern_browser_label};
use crate::i18n::fill;

/// One of the browser's own checks of a field, by the name the browser gives
/// it (`ValidityState`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Check {
    ValueMissing,
    TypeMismatch,
    PatternMismatch,
    TooLong,
    TooShort,
    RangeUnderflow,
    RangeOverflow,
    StepMismatch,
    BadInput,
    CustomError,
}

impl Check {
    /// Every check, in the order the browser lists them.
    pub const ALL: [Self; 10] = [
        Self::ValueMissing,
        Self::TypeMismatch,
        Self::PatternMismatch,
        Self::TooLong,
        Self::TooShort,
        Self::RangeUnderflow,
        Self::RangeOverflow,
        Self::StepMismatch,
        Self::BadInput,
        Self::CustomError,
    ];

    /// The check the browser names `name`, as the extension's script hands it
    /// on: the name of the flag of `ValidityState`.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|check| check.name() == name)
    }

    /// The browser's name of the check.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::ValueMissing => "valueMissing",
            Self::TypeMismatch => "typeMismatch",
            Self::PatternMismatch => "patternMismatch",
            Self::TooLong => "tooLong",
            Self::TooShort => "tooShort",
            Self::RangeUnderflow => "rangeUnderflow",
            Self::RangeOverflow => "rangeOverflow",
            Self::StepMismatch => "stepMismatch",
            Self::BadInput => "badInput",
            Self::CustomError => "customError",
        }
    }

    const fn label(self) -> BrowserLabel {
        match self {
            Self::ValueMissing => BrowserLabel::CheckValueMissing,
            Self::TypeMismatch => BrowserLabel::CheckTypeMismatch,
            Self::PatternMismatch => BrowserLabel::CheckPatternMismatch,
            Self::TooLong => BrowserLabel::CheckTooLong,
            Self::TooShort => BrowserLabel::CheckTooShort,
            Self::RangeUnderflow => BrowserLabel::CheckRangeUnderflow,
            Self::RangeOverflow => BrowserLabel::CheckRangeOverflow,
            Self::StepMismatch => BrowserLabel::CheckStepMismatch,
            Self::BadInput => BrowserLabel::CheckBadInput,
            Self::CustomError => BrowserLabel::CheckCustomError,
        }
    }
}

/// The browser's own checks that fail on what the field holds, as one note,
/// with what the browser says of them when it says something. `None` when no
/// check fails.
#[must_use]
pub fn fails(checks: &[Check], message: &str) -> Option<String> {
    if checks.is_empty() {
        return None;
    }
    let checks = checks
        .iter()
        .map(|check| browser_label(check.label()))
        .collect::<Vec<_>>()
        .join(", ");
    Some(if message.is_empty() {
        fill(
            pattern_browser_label(BrowserLabel::Fails),
            &[("checks", &checks)],
        )
    } else {
        fill(
            pattern_browser_label(BrowserLabel::FailsSaying),
            &[("checks", &checks), ("message", &page_text(message))],
        )
    })
}
