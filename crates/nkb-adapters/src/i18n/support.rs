//! The words of the window that asks for support, once (`D234`). Its other button
//! says what the one in the main window says.

use nkb_core::support::{ENOUGH_DAYS, ENOUGH_VALUES};

use super::fill;
use crate::language::said;

/// A word of that window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupportLabel {
    Title,
    Why,
    /// How the program knows, and that it does not ask again.
    Counted,
    Close,
}

fn pattern(label: SupportLabel) -> &'static str {
    said!(match label {
        SupportLabel::Title => "You use Naughty Keyboard a lot",
        SupportLabel::Why =>
            "You have typed more than {values} values with it, on at least {days} different days. The program is free, and making it takes its author a great deal of time. If it is useful to you, a donation helps that work go on.",
        SupportLabel::Counted =>
            "The program counted this on your computer and sends it nowhere. You will not see this message again.",
        SupportLabel::Close => "Close",
    })
}

/// A word of that window, ready to show.
#[must_use]
pub fn support_label(label: SupportLabel) -> String {
    fill(
        pattern(label),
        &[
            ("values", &ENOUGH_VALUES.to_string()),
            ("days", &ENOUGH_DAYS.to_string()),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_message_says_the_numbers_it_waits_for() {
        let why = support_label(SupportLabel::Why);
        assert!(
            why.contains("more than 1000 values") && why.contains("at least 10 different days"),
            "{why}"
        );
    }
}
