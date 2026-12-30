//! A value written so that every character of it can be seen: one with no
//! glyph of its own stands as its code, and a space nobody would count - at an
//! end, or one of several in a row - as a sign for a space.
//!
//! # Codes, where the preview of `nkb-core` has one marker
//!
//! The marker says that something is there. The code says what it is, and it is
//! what a tester writes into a report. A code is drawn in a colour of its own, so
//! that nobody takes it for letters that get typed - which is why the text
//! carries marks around it. The marks are two control characters, and a control
//! character in a value always stands as its code, so a value cannot forge one.
//!
//! No toolkit here: the windows draw the marks as a colour, and a terminal can
//! draw them as another.

use std::fmt::Write as _;

use nkb_core::character;
use nkb_core::preview::{
    KEPT_PER_END, PREVIEW_LIMIT, ValuePreview, is_invisible, preview_as_is, shown_as_is,
};
use nkb_core::value::ValueBody;

use crate::i18n::{padded_recipe, recipe};

/// Where something to be drawn apart begins, and where it ends: a code, or the
/// letters a search found.
pub const MARK: char = '\u{2}';
pub const MARK_END: char = '\u{3}';

/// What stands for a space the eye would miss.
const SPACE: char = '\u{2423}';

/// Between the two ends of a value too long to show, and marked as a code is:
/// it is not in the value.
const LEFT_OUT: char = '\u{2026}';

/// One line of a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coded {
    /// With the marks around every code.
    pub marked: String,
    /// How many code points the value has, when the line shows both ends of it
    /// and not the whole.
    pub total: Option<usize>,
}

/// The line that shows what `body` types: the text itself, or what a made value
/// is made of.
#[must_use]
pub fn coded(body: &ValueBody) -> Coded {
    match preview_as_is(body) {
        ValuePreview::Text(text) => Coded {
            marked: match text.elided_total {
                None => with_codes(&text.shown),
                Some(_) => both_ends(&text.shown),
            },
            total: text.elided_total,
        },
        ValuePreview::Recipe(made) => Coded {
            marked: recipe(made.count, &with_codes(&made.unit)),
            total: None,
        },
        ValuePreview::Padded { padding, rest } => Coded {
            marked: padded_recipe(
                &recipe(padding.count, &with_codes(&padding.unit)),
                &recipe(rest.count, &with_codes(&rest.unit)),
            ),
            total: None,
        },
    }
}

/// The line that shows a text as it is typed. Drawn again at every key, so no more
/// of a long text is read than the line shows (R11).
#[must_use]
pub fn coded_line(text: &str) -> String {
    let shown = shown_as_is(text);
    if text.chars().nth(PREVIEW_LIMIT).is_none() {
        with_codes(&shown)
    } else {
        both_ends(&shown)
    }
}

/// The two ends of a long value with a mark where the middle is left out.
pub(crate) fn both_ends(shown: &str) -> String {
    let at = shown
        .char_indices()
        .nth(KEPT_PER_END)
        .map_or(shown.len(), |(at, _)| at);
    let (head, tail) = shown.split_at(at);
    format!(
        "{}{MARK}{LEFT_OUT}{MARK_END}{}",
        with_codes(head),
        with_codes(tail)
    )
}

/// `text` with a code for every character that has no glyph of its own.
#[must_use]
pub fn with_codes(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut before: Option<char> = None;
    let mut rest = text.chars().peekable();
    while let Some(c) = rest.next() {
        // A mark that joins the letter before it would join the brace of a code.
        let alone =
            character::category(c).is_mark() && before.is_none_or(|b| b == ' ' || is_invisible(b));
        if c == ' ' {
            let missed = before.is_none_or(|b| b == ' ') || rest.peek().is_none_or(|n| *n == ' ');
            out.push(if missed { SPACE } else { ' ' });
        } else if is_invisible(c) || alone {
            // Writing into a string cannot fail.
            let _ = write!(out, "{MARK}\\u{{{:04X}}}{MARK_END}", u32::from(c));
        } else {
            out.push(c);
        }
        before = Some(c);
    }
    out
}

/// The same line with no marks, for a face that has one colour.
#[must_use]
pub fn unmarked(marked: &str) -> String {
    marked.replace([MARK, MARK_END], "")
}

/// Whether anything in the line is marked.
#[must_use]
pub fn has_marks(marked: &str) -> bool {
    marked.contains(MARK)
}

/// `text` with marks around the first place each of `words` stands in it,
/// whatever its letters' case. Empty when none of them does.
///
/// The words are lower case already, as a search makes them.
#[must_use]
pub fn found(text: &str, words: &[String]) -> String {
    let mut places: Vec<(usize, usize)> = words
        .iter()
        .filter_map(|word| place_of(text, word))
        .collect();
    if places.is_empty() {
        return String::new();
    }
    places.sort_unstable();
    let mut out = String::with_capacity(text.len() + 2 * places.len());
    let mut done = 0;
    for (from, to) in places {
        // Two words may stand in one place, or one over the end of the other.
        let from = from.max(done);
        if to <= from {
            continue;
        }
        out.push_str(&text[done..from]);
        out.push(MARK);
        out.push_str(&text[from..to]);
        out.push(MARK_END);
        done = to;
    }
    out.push_str(&text[done..]);
    out
}

/// Where `word` first stands in `text`, in bytes of `text` - whose lower case
/// may be longer or shorter, so the two are walked together.
fn place_of(text: &str, word: &str) -> Option<(usize, usize)> {
    if word.is_empty() {
        return None;
    }
    text.char_indices()
        .find_map(|(from, _)| Some((from, from + length_at(&text[from..], word)?)))
}

/// How many bytes at the start of `text` read as `word`, when they do.
fn length_at(text: &str, word: &str) -> Option<usize> {
    let mut left = word;
    for (at, c) in text.char_indices() {
        for lower in c.to_lowercase() {
            left = left.strip_prefix(lower)?;
        }
        if left.is_empty() {
            return Some(at + c.len_utf8());
        }
    }
    None
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use nkb_core::text::LiteralText;
    use proptest::prelude::*;

    use super::*;

    fn line(text: &str) -> String {
        coded(&ValueBody::Literal(LiteralText::new(text))).marked
    }

    /// The code as the line writes it, marks and all.
    fn code(number: &str) -> String {
        format!("{MARK}\\u{{{number}}}{MARK_END}")
    }

    /// A text on its way in is shown the way the whole value is.
    #[test]
    fn a_line_being_typed_shows_what_the_value_would() {
        for text in [
            String::new(),
            String::from(" a\u{200B} "),
            "x".repeat(PREVIEW_LIMIT),
            format!("a{}\u{A0}", "x".repeat(PREVIEW_LIMIT)),
        ] {
            assert_eq!(coded_line(&text), line(&text), "{text:?}");
        }
    }

    #[test]
    fn a_character_nobody_can_see_stands_as_its_code() {
        assert_eq!(
            line("first\u{200B}last"),
            format!("first{}last", code("200B"))
        );
        assert_eq!(line("a\u{202E}b"), format!("a{}b", code("202E")));
        assert_eq!(line("a\tb"), format!("a{}b", code("0009")));
        // Outside the basic plane the code is longer, never cut.
        assert_eq!(line("a\u{E0041}"), format!("a{}", code("E0041")));
    }

    #[test]
    fn a_space_the_eye_would_miss_stands_as_a_sign() {
        assert_eq!(line("admin "), format!("admin{SPACE}"));
        assert_eq!(line(" a b "), format!("{SPACE}a b{SPACE}"));
        assert_eq!(line("a  b"), format!("a{SPACE}{SPACE}b"));
        assert_eq!(line("two words"), "two words");
        assert_eq!(line(""), "");
    }

    /// A mark on its own would sit on the brace of the code before it, and the
    /// line would show a code with an accent nobody typed.
    #[test]
    fn a_mark_with_no_letter_before_it_stands_as_its_code() {
        assert_eq!(line("e\u{0301}"), "e\u{0301}");
        assert_eq!(line("\u{0301}"), code("0301"));
        assert_eq!(
            line("\u{200B}\u{0301}"),
            format!("{}{}", code("200B"), code("0301"))
        );
    }

    #[test]
    fn a_made_value_says_what_it_is_made_of() {
        let made = |unit: &str| {
            coded(&ValueBody::Repeat {
                unit: LiteralText::new(unit),
                count: 255,
            })
        };
        assert_eq!(made("a").marked, "255 × \"a\"");
        assert_eq!(
            made("\u{200B}").marked,
            format!("255 × \"{}\"", code("200B"))
        );
        assert_eq!(made("a").total, None);
    }

    #[test]
    fn a_value_too_long_to_show_has_both_its_ends_and_a_mark_between() {
        let text = format!("{}{}{}", "a".repeat(60), "b".repeat(60), "c".repeat(60));
        let shown = coded(&ValueBody::Literal(LiteralText::new(text)));
        assert_eq!(shown.total, Some(180));
        assert_eq!(
            unmarked(&shown.marked),
            format!("{}{LEFT_OUT}{}", "a".repeat(50), "c".repeat(50))
        );
        assert!(has_marks(&shown.marked));
    }

    fn words(query: &str) -> Vec<String> {
        query
            .to_lowercase()
            .split_whitespace()
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn a_search_marks_what_it_found_in_any_case() {
        let marked = |text: &str, query: &str| {
            found(text, &words(query))
                .replace(MARK, "[")
                .replace(MARK_END, "]")
        };
        assert_eq!(marked("Zero Width Space", "width"), "Zero [Width] Space");
        assert_eq!(
            marked("Zero Width Space", "sp zero"),
            "[Zero] Width [Sp]ace"
        );
        assert_eq!(marked("Zero Width Space", "kangaroo"), "");
        assert_eq!(
            marked("abcabc", "abcab bca"),
            "[abcab]c",
            "one over another"
        );
        // The lower case of this letter is two characters.
        assert_eq!(marked("\u{130}stanbul", "i\u{307}st"), "[\u{130}st]anbul");
        assert_eq!(marked("anything", ""), "");
    }

    proptest! {
        /// Whatever a pack holds, the line shows no character that is not seen,
        /// and its marks are only ever this module's own.
        #[test]
        fn a_line_never_holds_what_nobody_can_see(text in prop::collection::vec(any::<char>(), 0..200)) {
            let text: String = text.into_iter().collect();
            let line = line(&text);
            let mut open = false;
            for c in line.chars() {
                match c {
                    MARK => prop_assert!(!std::mem::replace(&mut open, true)),
                    MARK_END => prop_assert!(std::mem::replace(&mut open, false)),
                    ' ' => {}
                    c => prop_assert!(!is_invisible(c), "{:?} in {line:?}", c),
                }
            }
            prop_assert!(!open);
        }

        #[test]
        fn marking_what_was_found_changes_no_letter(
            text in "[a-dA-D \u{130}\u{DF}\u{17B}]{1,40}",
            query in "[a-d\u{DF}\u{17C} ]{0,4}",
        ) {
            let marked = found(&text, &words(&query));
            if !marked.is_empty() {
                prop_assert_eq!(unmarked(&marked), text);
            }
        }
    }

    /// The canary: the text itself, not coded, is what the first property is
    /// there to refuse.
    #[test]
    fn a_raw_value_would_not_pass() {
        assert!("first\u{200B}last".chars().any(is_invisible));
    }
}
