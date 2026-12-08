//! What a page says of the field a value went into: whether it marks the field
//! invalid (`aria-invalid`), and the text of the elements that hold its error
//! message and describe it (`aria-errormessage`, `aria-describedby`) - the way
//! assistive technology reads a page's answer to the person typing (`D209`,
//! plan 3.1). And the note the panel shows of it.
//!
//! The page answers when its code has the time: at once, after the event,
//! after a pause in the typing, when the focus leaves the field. So the answer
//! carries when it was read, and the extension reads it again later.

use super::{BrowserLabel, page_text, pattern_browser_label};
use crate::i18n::fill;

/// Whether the page marks the field invalid: its `aria-invalid`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Invalid {
    /// No `aria-invalid`, an empty one, or `false`.
    #[default]
    No,
    /// `true`, and every value ARIA does not name, which ARIA says to read as
    /// `true`.
    Yes,
    /// `grammar`: the page found a grammatical error.
    Grammar,
    /// `spelling`: the page found a spelling error.
    Spelling,
}

impl Invalid {
    /// The value of a field's `aria-invalid` as the page wrote it, empty where
    /// it wrote none. ARIA's values are tokens, read without their case.
    #[must_use]
    pub fn from_attribute(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "" | "false" => Self::No,
            "grammar" => Self::Grammar,
            "spelling" => Self::Spelling,
            _ => Self::Yes,
        }
    }

    /// The word the extension's tests read it by.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::No => "no",
            Self::Yes => "yes",
            Self::Grammar => "grammar",
            Self::Spelling => "spelling",
        }
    }
}

/// What the page says of the field, read once.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PageSaid {
    pub invalid: Invalid,
    /// The text of the elements the field's `aria-errormessage` names, empty
    /// where it names none or they hold no text.
    pub error: String,
    /// The text of the elements the field's `aria-describedby` names.
    pub described: String,
    /// When it was read: `None` as the value went in, in the press that typed
    /// it, and otherwise how many milliseconds after.
    pub after: Option<u32>,
}

impl PageSaid {
    /// What the page says, from the field's `aria-invalid` as the page wrote
    /// it, the text of what its `aria-errormessage` names - read only where
    /// that marks the field invalid, as ARIA says to: a page keeps its error
    /// message in place, hidden or out of date, while the field is valid - and
    /// the text of what its `aria-describedby` names.
    #[must_use]
    pub fn read(
        invalid: &str,
        error: impl FnOnce() -> String,
        described: String,
        after: Option<u32>,
    ) -> Self {
        let invalid = Invalid::from_attribute(invalid);
        Self {
            invalid,
            error: if invalid == Invalid::No {
                String::new()
            } else {
                error()
            },
            described,
            after,
        }
    }

    /// The description, where it is not the error message again: a page often
    /// points both attributes at the same element.
    #[must_use]
    pub fn description(&self) -> &str {
        if self.described == self.error {
            ""
        } else {
            &self.described
        }
    }
}

/// A time of up to a few minutes, as a person reads it: tenths of a second
/// below ten seconds, whole seconds below ten minutes, minutes above.
/// `point` is the decimal mark of the language it is written in.
#[must_use]
pub fn in_seconds(milliseconds: u32, point: char) -> String {
    let tenths = milliseconds.saturating_add(50) / 100;
    if tenths < 100 {
        format!("{}{point}{} s", tenths / 10, tenths % 10)
    } else if milliseconds < 600_000 {
        format!("{} s", milliseconds.saturating_add(500) / 1000)
    } else {
        format!("{} min", milliseconds.saturating_add(30_000) / 60_000)
    }
}

/// The note the panel shows of what the page says, with when it was read.
/// `None` where the page says nothing: no note, rather than one a tester could
/// read as "all is well". The block's line says that silence (`report_text`).
#[must_use]
pub fn page_note(said: &PageSaid) -> Option<String> {
    let messages: Vec<String> = [said.error.as_str(), said.description()]
        .into_iter()
        .filter(|text| !text.is_empty())
        .map(|text| format!("\"{}\"", page_text(text)))
        .collect();
    let label = match (said.invalid, messages.is_empty()) {
        (Invalid::No, true) => return None,
        (Invalid::No, false) => BrowserLabel::PageSays,
        (_, true) => BrowserLabel::PageInvalid,
        (_, false) => BrowserLabel::PageInvalidSays,
    };
    let when = said.after.map_or_else(
        || pattern_browser_label(BrowserLabel::PageReadAsTyped).to_owned(),
        |after| {
            fill(
                pattern_browser_label(BrowserLabel::PageReadAfter),
                &[("time", &in_seconds(after, '.'))],
            )
        },
    );
    Some(fill(
        pattern_browser_label(label),
        &[("messages", &messages.join(" · ")), ("when", &when)],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(invalid: Invalid, error: &str, described: &str, after: Option<u32>) -> PageSaid {
        PageSaid {
            invalid,
            error: error.to_owned(),
            described: described.to_owned(),
            after,
        }
    }

    #[test]
    fn aria_invalid_is_read_the_way_aria_says() {
        for (value, invalid) in [
            ("", Invalid::No),
            ("  ", Invalid::No),
            ("false", Invalid::No),
            ("FALSE", Invalid::No),
            ("true", Invalid::Yes),
            (" True ", Invalid::Yes),
            // A value ARIA does not name reads as true.
            ("yes", Invalid::Yes),
            ("grammar", Invalid::Grammar),
            ("Spelling", Invalid::Spelling),
        ] {
            assert_eq!(Invalid::from_attribute(value), invalid, "{value:?}");
        }
    }

    #[test]
    fn the_error_message_is_read_only_where_the_field_is_marked_invalid() {
        let valid = PageSaid::read(
            "false",
            || unreachable!("an error message of a valid field is never read"),
            "Letters only.".to_owned(),
            None,
        );
        assert_eq!(valid, said(Invalid::No, "", "Letters only.", None));
        let marked = PageSaid::read("true", || "Too short.".to_owned(), String::new(), Some(5));
        assert_eq!(marked, said(Invalid::Yes, "Too short.", "", Some(5)));
    }

    #[test]
    fn a_time_is_read_in_tenths_then_seconds_then_minutes() {
        for (milliseconds, text) in [
            (0, "0.0 s"),
            (549, "0.5 s"),
            (550, "0.6 s"),
            (9_949, "9.9 s"),
            (9_950, "10 s"),
            (45_400, "45 s"),
            (599_999, "600 s"),
            (600_000, "10 min"),
            (u32::MAX, "71582 min"),
        ] {
            assert_eq!(in_seconds(milliseconds, '.'), text, "{milliseconds}");
        }
        assert_eq!(in_seconds(549, ','), "0,5 s");
    }

    #[test]
    fn the_panel_notes_what_the_page_says_and_nothing_where_it_says_nothing() {
        assert_eq!(page_note(&said(Invalid::No, "", "", None)), None);
        assert_eq!(
            page_note(&said(Invalid::Yes, "Enter an email.", "", Some(530))).as_deref(),
            Some(
                "The page marks the field invalid: \"Enter an email.\" (read 0.5 s after the value went in)."
            )
        );
        assert_eq!(
            page_note(&said(Invalid::Spelling, "", "", None)).as_deref(),
            Some("The page marks the field invalid, with no message (read as the value went in).")
        );
        // The same element named twice is said once.
        assert_eq!(
            page_note(&said(Invalid::No, "", "Use 8 or more characters", None)).as_deref(),
            Some(
                "The page says of the field, without marking it invalid: \"Use 8 or more characters\" (read as the value went in)."
            )
        );
        assert_eq!(
            page_note(&said(Invalid::Yes, "Too short", "Too short", None)).as_deref(),
            Some("The page marks the field invalid: \"Too short\" (read as the value went in).")
        );
        assert_eq!(
            page_note(&said(Invalid::Yes, "Too short", "8 or more", None)).as_deref(),
            Some(
                "The page marks the field invalid: \"Too short\" · \"8 or more\" (read as the value went in)."
            )
        );
    }

    #[test]
    fn the_page_s_text_cannot_forge_a_line_or_a_placeholder() {
        let note = page_note(&said(Invalid::Yes, "one\ntwo {when}", "", None)).unwrap_or_default();
        assert!(!note.contains('\n'), "{note}");
        assert!(note.contains("{when}"), "{note}");
    }
}
