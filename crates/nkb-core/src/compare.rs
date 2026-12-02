//! Two texts side by side: the comparer of `nkb tool compare` (`D207`, tool
//! A2).
//!
//! # A verdict first
//!
//! [`compare`] answers the question a tester asks first, whether the two are
//! the same, with one rung of a ladder. Each rung is checked on the two texts
//! as they are, and the first that holds is the verdict:
//!
//! 1. identical: the same items in the same order.
//! 2. the same after NFC: different code points for the same characters, which
//!    every system that normalizes to NFC or NFD stores as one text.
//! 3. the same after NFKC: they differ in compatibility characters - a
//!    fullwidth letter, a ligature, a superscript - which only a system that
//!    normalizes to NFKC or NFKD folds together.
//! 4. white space at the ends: the same once every `White_Space` character is
//!    taken off both ends of both.
//! 5. characters that cannot be seen: the same once every character a reader
//!    cannot see is taken out of both - the one list of the pack format and
//!    the preview ([`crate::text::is_format_character`], `D79`).
//! 6. different.
//!
//! The rungs do not add up. Two texts that differ by a trailing space AND by
//! an accent written two ways are different, and the list of changes shows
//! both - a verdict naming one cause would hide the other.
//!
//! # Then where they differ
//!
//! The changes are the shortest edit between the two sequences of items, by
//! Myers' algorithm (`diff.rs`): runs taken out of the first text, each with
//! the run of the second put in its place. Every item is a row of the
//! inspector, numbered in its own text.
//!
//! The search stops past [`MOST_EDITS`] items taken out and put in, and past
//! a bound on its steps, and the texts are then too different to list. The
//! verdict and the length of the common start hold all the same. A list longer
//! than that is not one a person reads, and the bounds keep two megabytes of
//! unrelated text to well under a second.

mod diff;

use crate::character::is_white_space;
use crate::inspect::{Item, Row, normalized, rows_in};
use crate::normalization::Form;
use crate::text::is_format_character;
use std::ops::Range;

/// The most items the changes may take out and put in together.
pub const MOST_EDITS: usize = 1000;

/// The most comparisons the search for the changes may make. Unrelated texts
/// meet the edit bound first - with nothing in common, a round costs one
/// comparison a diagonal - so this one is for texts whose long runs in common
/// make every round walk far.
const MOST_STEPS: usize = 50_000_000;

/// How two texts compare, the first rung of the ladder that holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Identical,
    SameAfterNfc,
    SameAfterNfkc,
    WhiteSpaceAtEnds,
    Invisible,
    Different,
}

/// Two texts compared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comparison {
    pub verdict: Verdict,
    /// How many items both texts start with.
    pub same_start: usize,
    /// Where they differ, in order. Empty for identical texts, `None` when
    /// they differ too much to list.
    pub changes: Option<Vec<Change>>,
}

/// One place where the texts differ: the rows taken out of the first text and
/// the rows of the second put in their place. One of the two may be empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub first: Vec<Row>,
    pub second: Vec<Row>,
}

/// Compares two texts.
#[must_use]
pub fn compare(first: &[Item], second: &[Item]) -> Comparison {
    let same_start = first.iter().zip(second).take_while(|(a, b)| a == b).count();
    let changes = diff::changes(first, second, MOST_EDITS, MOST_STEPS).map(|ranges| {
        let (taken, put): (Vec<Range<usize>>, Vec<Range<usize>>) = ranges.into_iter().unzip();
        rows_in(first, &taken)
            .into_iter()
            .zip(rows_in(second, &put))
            .map(|(first, second)| Change { first, second })
            .collect()
    });
    Comparison {
        verdict: verdict(first, second),
        same_start,
        changes,
    }
}

/// The verdict alone, without the changes: for a caller that does not show
/// where two texts differ, such as the verdict on what a field kept
/// ([`crate::kept`]), which would otherwise pay for a search it throws away.
#[must_use]
pub fn verdict(first: &[Item], second: &[Item]) -> Verdict {
    if first == second {
        return Verdict::Identical;
    }
    let same_in = |form| normalized(first, form) == normalized(second, form);
    if same_in(Form::Nfc) {
        Verdict::SameAfterNfc
    } else if same_in(Form::Nfkc) {
        Verdict::SameAfterNfkc
    } else if trimmed(first) == trimmed(second) {
        Verdict::WhiteSpaceAtEnds
    } else if seen(first) == seen(second) {
        Verdict::Invisible
    } else {
        Verdict::Different
    }
}

fn is_space(item: &Item) -> bool {
    matches!(item, Item::Scalar(character) if is_white_space(*character))
}

/// The items without the white space at either end.
fn trimmed(items: &[Item]) -> &[Item] {
    let start = items.iter().take_while(|item| is_space(item)).count();
    let rest = items.get(start..).unwrap_or_default();
    let end = rest.iter().rev().take_while(|item| is_space(item)).count();
    rest.get(..rest.len() - end).unwrap_or_default()
}

/// The items a reader can see.
fn seen(items: &[Item]) -> Vec<Item> {
    items
        .iter()
        .copied()
        .filter(|item| !matches!(item, Item::Scalar(character) if is_format_character(*character)))
        .collect()
}

#[cfg(test)]
#[allow(
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use crate::inspect::Described;

    fn items(text: &str) -> Vec<Item> {
        text.chars().map(Item::Scalar).collect()
    }

    fn verdict_of(first: &str, second: &str) -> Verdict {
        compare(&items(first), &items(second)).verdict
    }

    #[test]
    fn each_rung_of_the_ladder_has_a_pair_that_stops_on_it() {
        assert_eq!(verdict_of("caf\u{E9}", "caf\u{E9}"), Verdict::Identical);
        assert_eq!(
            verdict_of("caf\u{E9}", "cafe\u{301}"),
            Verdict::SameAfterNfc
        );
        assert_eq!(verdict_of("\u{FB01}le", "file"), Verdict::SameAfterNfkc);
        assert_eq!(verdict_of("abc", " abc\t\n"), Verdict::WhiteSpaceAtEnds);
        assert_eq!(verdict_of("abc", "abc\u{3000}"), Verdict::WhiteSpaceAtEnds);
        assert_eq!(verdict_of("abc", "a\u{200B}bc"), Verdict::Invisible);
        assert_eq!(verdict_of("abc", "abd"), Verdict::Different);
    }

    #[test]
    fn the_rungs_do_not_add_up() {
        // A trailing space and an accent written two ways: neither rung alone
        // makes them one, so they are different.
        assert_eq!(verdict_of("caf\u{E9}", "cafe\u{301} "), Verdict::Different);
        // A space inside is not at an end.
        assert_eq!(verdict_of("ab", "a b"), Verdict::Different);
    }

    #[test]
    fn a_broken_item_is_compared_as_itself() {
        let first = [Item::Scalar('a'), Item::BadByte(0xFF)];
        let second = [Item::Scalar('a'), Item::BadByte(0xFE)];
        assert_eq!(compare(&first, &first).verdict, Verdict::Identical);
        assert_eq!(compare(&first, &second).verdict, Verdict::Different);
    }

    #[test]
    fn a_change_lists_the_rows_on_both_sides_where_they_stand() {
        let compared = compare(&items("caf\u{E9}!"), &items("cafe\u{301}!"));
        assert_eq!(compared.same_start, 3);
        let Some([change]) = compared.changes.as_deref() else {
            panic!("one change: {compared:?}");
        };
        let shown = |rows: &[Row]| -> Vec<(usize, Option<usize>, char)> {
            rows.iter()
                .map(|row| match row.what {
                    Described::Character { character, .. } => {
                        (row.position, row.grapheme, character)
                    }
                    _ => panic!("a character: {row:?}"),
                })
                .collect()
        };
        assert_eq!(shown(&change.first), [(4, Some(4), '\u{E9}')]);
        assert_eq!(
            shown(&change.second),
            [(4, Some(4), 'e'), (5, Some(4), '\u{301}')],
            "the mark belongs to the grapheme of the e"
        );
    }

    #[test]
    fn identical_texts_have_no_changes_and_unrelated_ones_too_many_to_list() {
        let same = compare(&items("abc"), &items("abc"));
        assert_eq!((same.same_start, same.changes), (3, Some(vec![])));

        let first: Vec<Item> = (0..2000).map(|_| Item::Scalar('a')).collect();
        let second: Vec<Item> = (0..2000).map(|_| Item::Scalar('b')).collect();
        let far = compare(&first, &second);
        assert_eq!(far.verdict, Verdict::Different);
        assert_eq!((far.same_start, far.changes), (0, None));
    }
}
