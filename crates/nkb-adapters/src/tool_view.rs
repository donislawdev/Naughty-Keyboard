//! What the tools say of the texts in their boxes, with no window (`D207`, GUI
//! rule 15): the facts of a text, the rows of its list, and the verdict of a
//! comparison with the rows of its changes - finished words and cells, which
//! a window only hands to its view.
//!
//! The main window and the panel of the browser extension say the same of the
//! same texts, so both take it from here (`D216`), as they take the list of
//! "Find a value" from `picker.rs`.
//!
//! # Only the rows in view
//!
//! A box holds up to 65 536 items, each a row of the inspector with a name
//! from the character database. The view draws the rows in view and asks for
//! more as it scrolls, so [`inspect_rows`] describes only those - counting
//! the clusters before them, which is cheap, to number the first one right.
//! The changes of a comparison are a thousand items at most, so their rows
//! are made whole.

use nkb_core::compare::{Comparison, Verdict, compare};
use nkb_core::inspect::{Described, Item, Row, Summary, rows_in, summary};
use nkb_core::preview::{MARKER, is_invisible};

use crate::character_cells::{self, on_mark_base};
use crate::i18n::{self, ToolsLabel};
use crate::tool_text::BoxId;

/// What a cell holds when there is nothing to put in it.
pub const NO_CELL: &str = "-";

/// One fact beside the boxes: a label and what it says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactLine {
    pub label: &'static str,
    pub value: String,
}

/// One row of the list, as the view draws it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListRow {
    /// The grapheme the row starts, which text it comes from, or nothing.
    pub lead: String,
    /// The grapheme the character is in, counting from 1 in its own text: on
    /// the characters that continue one too, where `lead` holds nothing.
    pub grapheme: Option<usize>,
    pub shown: String,
    /// `shown` is the marker of a character that cannot be seen.
    pub invisible: bool,
    pub code_point: String,
    pub name: String,
    pub category: String,
    pub utf8: String,
    /// A byte that is not UTF-8 or a lone surrogate.
    pub broken: bool,
    /// The head of a change, whose words are in `name`.
    pub heading: bool,
}

/// How long a text is, and what it holds apart from its characters.
fn length(counted: &Summary) -> String {
    let mut parts = vec![i18n::counts(
        counted.graphemes,
        counted.code_points,
        counted.bytes,
        counted.utf16_units,
    )];
    parts.extend(i18n::broken_items(
        counted.bad_bytes,
        counted.lone_surrogates,
    ));
    parts.join(" \u{b7} ")
}

/// What a page with room for it says of one text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Counted {
    /// What a person sees as one character each, as on the page of a value.
    pub characters: usize,
    pub code_points: usize,
    /// In UTF-8.
    pub bytes: usize,
    pub utf16_units: usize,
    /// What an eye misses in it, and what in it is no character at all.
    pub hard_to_see: String,
    pub normalization: String,
}

/// Counts a text. Every item is looked at, so a page keeps the answer until the
/// text changes.
#[must_use]
pub fn counted(items: &[Item]) -> Counted {
    let summary = summary(items);
    let mut missed = i18n::broken_items(summary.bad_bytes, summary.lone_surrogates);
    if missed.is_empty() || !summary.shape.is_empty() {
        missed.push(shape(&summary));
    }
    Counted {
        characters: summary.graphemes,
        code_points: summary.code_points,
        bytes: summary.bytes,
        utf16_units: summary.utf16_units,
        hard_to_see: missed.join(" \u{b7} "),
        normalization: i18n::normalization_line(&summary.normalization),
    }
}

/// What is hard to see in a text, or that nothing is.
fn shape(counted: &Summary) -> String {
    if counted.shape.is_empty() {
        i18n::tools_label(ToolsLabel::NothingHidden).to_owned()
    } else {
        i18n::shape_line(&counted.shape)
    }
}

/// The facts of the inspector's text: how long, what is hard to see in it,
/// and what normalization does to it. Zeros for an empty box - the facts
/// stand from the start, so the first character moves nothing.
#[must_use]
pub fn inspect_facts(items: &[Item]) -> Vec<FactLine> {
    let counted = summary(items);
    vec![
        FactLine {
            label: i18n::tools_label(ToolsLabel::Length),
            value: length(&counted),
        },
        FactLine {
            label: i18n::tools_label(ToolsLabel::Shape),
            value: shape(&counted),
        },
        FactLine {
            label: i18n::tools_label(ToolsLabel::Normalization),
            value: i18n::normalization_line(&counted.normalization),
        },
    ]
}

/// One item of a text as a row, with `lead` in the first column.
fn list_row(row: &Row, lead: String) -> ListRow {
    let cells = character_cells::cells(&row.what);
    let dash = || NO_CELL.to_owned();
    let (shown, invisible) = match &row.what {
        Described::Character {
            character,
            category,
            ..
        } if !is_invisible(*character) => (on_mark_base(*character, *category), false),
        Described::Character { .. } => (MARKER.to_string(), true),
        Described::BadByte(_) | Described::LoneSurrogate(_) => (dash(), false),
    };
    ListRow {
        lead,
        grapheme: row.grapheme,
        shown,
        invisible,
        code_point: cells.code_point.unwrap_or_else(dash),
        name: cells.name,
        category: cells.category.map_or_else(dash, str::to_owned),
        utf8: cells.utf8.unwrap_or_else(dash),
        broken: !matches!(row.what, Described::Character { .. }),
        heading: false,
    }
}

/// The category and the bytes of a row in words, each after its name, for a list
/// too narrow for a column of each. Nothing is said of what a row does not have.
#[must_use]
pub fn kind_and_bytes(row: &ListRow) -> Vec<String> {
    [
        (ToolsLabel::ColumnCategory, &row.category),
        (ToolsLabel::ColumnUtf8, &row.utf8),
    ]
    .into_iter()
    .filter(|(_, cell)| !cell.is_empty() && *cell != NO_CELL)
    .map(|(name, cell)| format!("{} {cell}", i18n::tools_label(name)))
    .collect()
}

/// The rows of the inspector from `first`, counting from 0, `many` at most.
/// A row that starts a grapheme cluster carries its number, the rest of the
/// cluster nothing, and a broken item a dash.
#[must_use]
pub fn inspect_rows(items: &[Item], first: usize, many: usize) -> Vec<ListRow> {
    let first = first.min(items.len());
    let end = first.saturating_add(many).min(items.len());
    // One row more in front, to see whether the first one starts a cluster.
    let from = first.saturating_sub(1);
    let wanted = from..end;
    let Some(rows) = rows_in(items, std::slice::from_ref(&wanted))
        .into_iter()
        .next()
    else {
        return Vec::new();
    };
    let mut before = if from < first {
        rows.first().and_then(|row| row.grapheme)
    } else {
        None
    };
    rows.iter()
        .skip(first - from)
        .map(|row| {
            let lead = match row.grapheme {
                None => NO_CELL.to_owned(),
                Some(cluster) if before == Some(cluster) => String::new(),
                Some(cluster) => cluster.to_string(),
            };
            before = row.grapheme;
            list_row(row, lead)
        })
        .collect()
}

/// What the comparison shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompareView {
    /// The verdict, once both boxes hold a text.
    pub verdict: Option<Verdict>,
    /// The sentence beside the verdict, or what to do while there is none.
    pub sentence: &'static str,
    /// The heads and rows of the changes.
    pub rows: Vec<ListRow>,
    /// What stands where the list is when it has no rows.
    pub empty: String,
}

/// The counts of both texts of a comparison.
#[must_use]
pub fn compare_facts(first: &[Item], second: &[Item]) -> Vec<FactLine> {
    [(BoxId::First, first), (BoxId::Second, second)]
        .into_iter()
        .map(|(of, items)| FactLine {
            label: of.name(),
            value: length(&summary(items)),
        })
        .collect()
}

/// The comparison of the two boxes. The texts are compared only when both
/// hold one: a text compared with nothing is "different", which tells a
/// tester still typing the first text nothing.
#[must_use]
pub fn compare_view(first: &[Item], second: &[Item]) -> CompareView {
    if first.is_empty() || second.is_empty() {
        return CompareView {
            verdict: None,
            sentence: i18n::compare_waiting(first.is_empty(), second.is_empty()),
            rows: Vec::new(),
            empty: String::new(),
        };
    }
    let comparison = compare(first, second);
    let (rows, empty) = change_rows(&comparison);
    CompareView {
        verdict: Some(comparison.verdict),
        sentence: i18n::verdict_sentence(comparison.verdict),
        rows,
        empty,
    }
}

/// The rows of the changes, each under its head, or why there are none.
fn change_rows(comparison: &Comparison) -> (Vec<ListRow>, String) {
    let Some(changes) = &comparison.changes else {
        return (
            Vec::new(),
            i18n::too_many_changes(comparison.same_start + 1),
        );
    };
    let first_side = i18n::tools_label(ToolsLabel::FirstSide);
    let second_side = i18n::tools_label(ToolsLabel::SecondSide);
    let mut rows = Vec::new();
    for change in changes {
        let at = |side: &[Row]| side.first().map(|row| row.position);
        rows.push(ListRow {
            name: i18n::change_heading(at(&change.first), at(&change.second)),
            heading: true,
            ..ListRow::default()
        });
        rows.extend(
            change
                .first
                .iter()
                .map(|row| list_row(row, first_side.to_owned())),
        );
        rows.extend(
            change
                .second
                .iter()
                .map(|row| list_row(row, second_side.to_owned())),
        );
    }
    (rows, String::new())
}

#[cfg(test)]
mod tests {
    use super::*;
    use nkb_core::inspect::items_of_utf8;

    fn items(text: &str) -> Vec<Item> {
        items_of_utf8(text.as_bytes())
    }

    #[test]
    fn an_empty_box_has_its_facts_with_zeros() {
        let facts = inspect_facts(&[]);
        let labels: Vec<&str> = facts.iter().map(|fact| fact.label).collect();
        assert_eq!(labels, ["Length", "Shape", "Normalization"]);
        assert_eq!(
            facts[0].value,
            "graphemes: 0, code points: 0, bytes: 0, UTF-16 units: 0"
        );
        assert_eq!(
            facts[1].value,
            "no invisible characters, no controls, no space at an end"
        );
    }

    #[test]
    fn the_length_names_what_a_text_holds_apart() {
        let mut text = items("a");
        text.push(Item::BadByte(0xFF));
        text.push(Item::LoneSurrogate(0xDC00));
        assert_eq!(
            inspect_facts(&text)[0].value,
            "graphemes: 1, code points: 1, bytes: 1, UTF-16 units: 1 \u{b7} bytes that are not UTF-8: 1 \u{b7} lone surrogates: 1"
        );
    }

    #[test]
    fn the_counts_stand_apart_and_what_is_no_character_is_hard_to_see() {
        let whole = counted(&items("e\u{301} "));
        assert_eq!((whole.characters, whole.code_points), (2, 3));
        assert_eq!((whole.bytes, whole.utf16_units), (4, 3));
        assert_eq!(whole.hard_to_see, "trailing space");
        assert_eq!(
            counted(&items("a")).hard_to_see,
            "no invisible characters, no controls, no space at an end"
        );
        // Of a broken item alone nobody says that nothing is hidden.
        let broken = counted(&[Item::BadByte(0xFF)]);
        assert_eq!(broken.hard_to_see, "bytes that are not UTF-8: 1");
    }

    #[test]
    fn a_row_starting_a_cluster_carries_its_number_and_the_rest_nothing() {
        let text = items("ae\u{301} \u{200B}");
        let rows = inspect_rows(&text, 0, 10);
        let leads: Vec<&str> = rows.iter().map(|row| row.lead.as_str()).collect();
        assert_eq!(leads, ["1", "2", "", "3", "4"]);
        let graphemes: Vec<_> = rows.iter().map(|row| row.grapheme).collect();
        assert_eq!(
            graphemes,
            [Some(1), Some(2), Some(2), Some(3), Some(4)],
            "a mark names the grapheme it is in"
        );
        assert_eq!(rows[2].shown, "\u{25CC}\u{301}", "a mark on its circle");
        assert!(rows[3].invisible && rows[4].invisible);
        assert_eq!(rows[3].shown, "\u{2423}");
        assert_eq!(rows[4].name, "ZERO WIDTH SPACE");
    }

    #[test]
    fn a_slice_numbers_its_first_row_as_the_whole_list_does() {
        let text = items("ae\u{301}b");
        let whole = inspect_rows(&text, 0, 10);
        for first in 0..text.len() {
            assert_eq!(
                inspect_rows(&text, first, 2),
                whole[first..(first + 2).min(whole.len())],
                "from {first}"
            );
        }
        assert!(inspect_rows(&text, 9, 3).is_empty(), "past the end");
    }

    #[test]
    fn a_broken_item_is_a_dash_in_the_risk_colour() {
        let rows = inspect_rows(&[Item::BadByte(0xC3)], 0, 1);
        assert_eq!(rows[0].lead, "-");
        assert_eq!(rows[0].shown, "-");
        assert!(rows[0].broken);
        assert_eq!(rows[0].utf8, "C3");
    }

    #[test]
    fn the_comparison_waits_for_both_texts() {
        let view = compare_view(&items("a"), &[]);
        assert_eq!(view.verdict, None);
        assert_eq!(
            view.sentence,
            "Type or paste the second text to compare the two."
        );
        assert!(view.rows.is_empty());
        let facts = compare_facts(&items("a"), &[]);
        let labels: Vec<&str> = facts.iter().map(|fact| fact.label).collect();
        assert_eq!(labels, ["First text", "Second text"]);
    }

    #[test]
    fn a_change_stands_under_its_head_with_each_side_named() {
        let view = compare_view(&items("Caf\u{E9}"), &items("Cafe\u{301}"));
        assert_eq!(view.verdict, Some(Verdict::SameAfterNfc));
        let drawn: Vec<(&str, &str, bool)> = view
            .rows
            .iter()
            .map(|row| (row.lead.as_str(), row.name.as_str(), row.heading))
            .collect();
        assert_eq!(
            drawn,
            [
                (
                    "",
                    "From character 4 in the first text and 4 in the second",
                    true
                ),
                ("first", "LATIN SMALL LETTER E WITH ACUTE", false),
                ("second", "LATIN SMALL LETTER E", false),
                ("second", "COMBINING ACUTE ACCENT", false),
            ]
        );
        assert_eq!(view.empty, "");
    }

    #[test]
    fn identical_texts_have_no_rows() {
        let view = compare_view(&items("same"), &items("same"));
        assert_eq!(view.verdict, Some(Verdict::Identical));
        assert_eq!(view.sentence, "The texts are identical.");
        assert!(view.rows.is_empty());
    }

    #[test]
    fn texts_too_different_to_list_say_where_they_part() {
        let first: Vec<Item> = items(&format!("ab{}", "x".repeat(1200)));
        let second: Vec<Item> = items(&format!("ab{}", "y".repeat(1200)));
        let view = compare_view(&first, &second);
        assert_eq!(view.verdict, Some(Verdict::Different));
        assert!(view.rows.is_empty());
        assert_eq!(
            view.empty,
            "Too many differences to list. The first is at character 3."
        );
    }
}
