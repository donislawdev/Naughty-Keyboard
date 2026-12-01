//! What `nkb tool compare` writes: a few lines a person reads, or a JSON
//! document for a script, whose shape is a public contract with a `schema` of
//! its own (`ux-spec.md` 10.5).
//!
//! The changes are a thousand items at most (`nkb_core::compare`), so both
//! are built whole and written in one piece.

use crate::english::{listed, plural};
use crate::json::Json;
use crate::sent_notes::text_counts;
use crate::tool::rows::{Cells, cells, row_json, unicode};
use nkb_core::compare::{Change, Comparison, MOST_EDITS, Verdict};
use nkb_core::inspect::{Item, Row, Summary, summary};

/// The schema of the JSON document. Its own axis: it says nothing about the
/// schema of any other command.
const SCHEMA: i64 = 1;

/// The two texts and how they compare.
pub(super) struct Texts<'a> {
    pub(super) first: &'a [Item],
    pub(super) second: &'a [Item],
    pub(super) comparison: &'a Comparison,
}

/// The verdict in one sentence, for a person who has never heard of
/// normalization: what is the same, and what a system would do with it.
const fn verdict_line(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Identical => "The texts are identical.",
        Verdict::SameAfterNfc => {
            "The texts differ, but are the same after NFC: the same characters, written with \
             different code points. A system that normalizes to NFC or NFD stores them as one text."
        }
        Verdict::SameAfterNfkc => {
            "The texts differ, and are the same only after NFKC: one has compatibility \
             characters, such as fullwidth letters, ligatures or superscripts, where the other has \
             plain ones."
        }
        Verdict::WhiteSpaceAtEnds => {
            "The texts differ only in white space at the start or the end."
        }
        Verdict::Invisible => "The texts differ only in characters that cannot be seen.",
        Verdict::Different => "The texts are different.",
    }
}

/// The verdict as a JSON document names it.
const fn verdict_name(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Identical => "identical",
        Verdict::SameAfterNfc => "same-after-nfc",
        Verdict::SameAfterNfkc => "same-after-nfkc",
        Verdict::WhiteSpaceAtEnds => "white-space-at-ends",
        Verdict::Invisible => "invisible-characters",
        Verdict::Different => "different",
    }
}

/// The counts of one text, and what it holds apart from them.
fn counts_lines(which: &str, counted: &Summary) -> Vec<String> {
    let mut lines = vec![format!(
        "The {which} text: {}",
        text_counts(
            counted.graphemes,
            counted.code_points,
            counted.bytes,
            counted.utf16_units,
        )
    )];
    let mut apart = Vec::new();
    if counted.bad_bytes > 0 {
        let verb = if counted.bad_bytes == 1 { "is" } else { "are" };
        apart.push(format!(
            "{} that {verb} not UTF-8",
            plural(counted.bad_bytes, "byte")
        ));
    }
    if counted.lone_surrogates > 0 {
        apart.push(plural(counted.lone_surrogates, "lone surrogate"));
    }
    if !apart.is_empty() {
        lines.push(format!("The {which} text also holds {}.", listed(&apart)));
    }
    lines
}

/// One line of the list of changes. The name goes last because it is the
/// only cell of unbounded width.
fn columns(text: &str, position: &str, cells: &Cells) -> String {
    format!(
        "{text:<6}  {position:<8}  {:<10}  {:<10}  {:<11}  {}",
        cells.shown, cells.code_point, cells.utf8, cells.name
    )
    .trim_end()
    .to_owned()
}

fn header() -> String {
    columns(
        "text",
        "position",
        &Cells {
            grapheme: String::new(),
            shown: "shown".to_owned(),
            code_point: "code point".to_owned(),
            category: String::new(),
            utf8: "UTF-8".to_owned(),
            utf16: String::new(),
            name: "name".to_owned(),
        },
    )
}

/// The lines of one change: what the first text has there, then the second.
fn change_lines(change: &Change) -> Vec<String> {
    let side = |text: &str, rows: &[Row]| -> Vec<String> {
        rows.iter()
            .map(|row| columns(text, &row.position.to_string(), &cells(row)))
            .collect()
    };
    let mut lines = side("first", &change.first);
    lines.extend(side("second", &change.second));
    lines
}

/// Every line a person reads.
fn text_lines(texts: &Texts<'_>) -> Vec<String> {
    let comparison = texts.comparison;
    let mut lines = vec![format!(
        "Names and normalization from Unicode {}.",
        unicode()
    )];
    lines.extend(counts_lines("first", &summary(texts.first)));
    lines.extend(counts_lines("second", &summary(texts.second)));
    lines.push(verdict_line(comparison.verdict).to_owned());
    match &comparison.changes {
        Some(changes) if changes.is_empty() => {}
        Some(changes) => {
            lines.push(String::new());
            lines.push("Where they differ:".to_owned());
            lines.push(header());
            for (at, change) in changes.iter().enumerate() {
                if at > 0 {
                    lines.push(String::new());
                }
                lines.extend(change_lines(change));
            }
        }
        None => {
            lines.push(format!(
                "They differ in too many places to list: more than {MOST_EDITS} characters would \
                 be taken out or put in."
            ));
            lines.push(match comparison.same_start {
                0 => "They differ from the first position on.".to_owned(),
                same => format!(
                    "The first {} of both texts are the same.",
                    plural(same, "position")
                ),
            });
        }
    }
    lines
}

/// The lines, through `put`.
pub(super) fn write_text(texts: &Texts<'_>, mut put: impl FnMut(&str) -> bool) {
    for line in text_lines(texts) {
        if !put(&format!("{line}\n")) {
            return;
        }
    }
}

/// The counts of one text, as the inspector's document names them.
fn counts_json(items: &[Item]) -> Json {
    let counted = summary(items);
    Json::Object(vec![
        ("graphemes".to_owned(), Json::count(counted.graphemes)),
        ("code_points".to_owned(), Json::count(counted.code_points)),
        ("utf16_units".to_owned(), Json::count(counted.utf16_units)),
        ("bytes".to_owned(), Json::count(counted.bytes)),
        ("bad_bytes".to_owned(), Json::count(counted.bad_bytes)),
        (
            "lone_surrogates".to_owned(),
            Json::count(counted.lone_surrogates),
        ),
    ])
}

fn change_json(change: &Change) -> Json {
    Json::Object(vec![
        (
            "first".to_owned(),
            Json::Array(change.first.iter().map(row_json).collect()),
        ),
        (
            "second".to_owned(),
            Json::Array(change.second.iter().map(row_json).collect()),
        ),
    ])
}

/// The document, through `put`. `changes` is `null` when the texts differ
/// too much to list, and an empty array when they are identical.
pub(super) fn write_json(texts: &Texts<'_>, mut put: impl FnMut(&str) -> bool) {
    let comparison = texts.comparison;
    let changes = comparison.changes.as_ref().map_or(Json::Null, |changes| {
        Json::Array(changes.iter().map(change_json).collect())
    });
    let document = Json::Object(vec![
        ("schema".to_owned(), Json::Number(SCHEMA)),
        ("unicode".to_owned(), Json::text(unicode())),
        (
            "verdict".to_owned(),
            Json::text(verdict_name(comparison.verdict)),
        ),
        ("first".to_owned(), counts_json(texts.first)),
        ("second".to_owned(), counts_json(texts.second)),
        ("same_start".to_owned(), Json::count(comparison.same_start)),
        ("changes".to_owned(), changes),
    ]);
    put(&document.render());
}

#[cfg(test)]
mod tests {
    use super::*;
    use nkb_core::compare::compare;

    fn items(text: &str) -> Vec<Item> {
        text.chars().map(Item::Scalar).collect()
    }

    fn written(first: &[Item], second: &[Item], json: bool) -> String {
        let comparison = compare(first, second);
        let texts = Texts {
            first,
            second,
            comparison: &comparison,
        };
        let mut out = String::new();
        let put = |piece: &str| {
            out.push_str(piece);
            true
        };
        if json {
            write_json(&texts, put);
        } else {
            write_text(&texts, put);
        }
        out
    }

    #[test]
    fn the_verdict_comes_after_the_counts_and_the_changes_after_it() {
        let text = written(&items("caf\u{E9}"), &items("cafe\u{301}"), false);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(
            lines,
            [
                "Names and normalization from Unicode 17.0.0.",
                "The first text: 4 graphemes, 4 code points, 5 bytes, 4 UTF-16 units",
                "The second text: 4 graphemes, 5 code points, 6 bytes, 5 UTF-16 units",
                "The texts differ, but are the same after NFC: the same characters, written with \
                 different code points. A system that normalizes to NFC or NFD stores them as one \
                 text.",
                "",
                "Where they differ:",
                "text    position  shown       code point  UTF-8        name",
                "first   4         \u{E9}           U+00E9      C3 A9        LATIN SMALL LETTER E WITH ACUTE",
                "second  4         e           U+0065      65           LATIN SMALL LETTER E",
                "second  5         \u{25CC}\u{301}          U+0301      CC 81        COMBINING ACUTE ACCENT",
            ]
        );
    }

    #[test]
    fn identical_texts_say_so_and_list_nothing() {
        assert_eq!(
            written(&items("a"), &items("a"), false),
            "Names and normalization from Unicode 17.0.0.\n\
             The first text: 1 grapheme, 1 code point, 1 byte, 1 UTF-16 unit\n\
             The second text: 1 grapheme, 1 code point, 1 byte, 1 UTF-16 unit\n\
             The texts are identical.\n"
        );
    }

    #[test]
    fn texts_too_different_to_list_say_how_far_they_agree() {
        let first: Vec<Item> = "ab"
            .chars()
            .chain((0..1200).map(|_| 'x'))
            .map(Item::Scalar)
            .collect();
        let second: Vec<Item> = "ab"
            .chars()
            .chain((0..1200).map(|_| 'y'))
            .map(Item::Scalar)
            .collect();
        let text = written(&first, &second, false);
        assert!(
            text.ends_with(
                "The texts are different.\nThey differ in too many places to list: more than 1000 \
                 characters would be taken out or put in.\nThe first 2 positions of both texts are \
                 the same.\n"
            ),
            "{text}"
        );
        let document = written(&first, &second, true);
        assert!(document.contains("\"changes\": null"), "{document}");
        assert!(document.contains("\"same_start\": 2"), "{document}");
    }

    #[test]
    fn broken_items_are_counted_apart_for_each_text() {
        let text = written(
            &[Item::BadByte(0xFF)],
            &[Item::LoneSurrogate(0xD800)],
            false,
        );
        assert!(
            text.contains("The first text also holds 1 byte that is not UTF-8.\n"),
            "{text}"
        );
        assert!(
            text.contains("The second text also holds 1 lone surrogate.\n"),
            "{text}"
        );
        assert!(text.contains("first   1         -           -           FF           (a byte that is not UTF-8)\n"), "{text}");
    }

    #[test]
    fn the_document_names_the_verdict_and_describes_each_item_as_the_inspector_does() {
        let document = written(&items("abc"), &items("abc "), true);
        assert!(
            document.starts_with(
                "{\n  \"schema\": 1,\n  \"unicode\": \"17.0.0\",\n  \
                 \"verdict\": \"white-space-at-ends\",\n  \"first\": {\n    \"graphemes\": 3,"
            ),
            "{document}"
        );
        assert!(document.contains("\"same_start\": 3"), "{document}");
        assert!(
            document.contains(
                "\"first\": [],\n      \"second\": [\n        {\n          \"position\": 4,"
            ),
            "{document}"
        );
        for member in [
            "kind",
            "grapheme",
            "code_point",
            "escaped",
            "label",
            "utf16",
        ] {
            assert!(
                document.contains(&format!("\"{member}\":")),
                "{member}: {document}"
            );
        }
    }
}
