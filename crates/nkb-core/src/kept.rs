//! What a field kept of a value typed into it: the verdict the browser
//! extension gives once a value has gone in (`D209`).
//!
//! # A cut is not a rung of the comparer's ladder
//!
//! A field with a limit on its length keeps the start of a longer value, and
//! that is the first thing a tester wants told. The comparer of `nkb tool
//! compare` has no word for it: its ladder names what makes two texts the same
//! ([`crate::compare`]), and a rung added there would change the output of a
//! command whose output is a public contract (`D207`). So a cut is found here,
//! by [`cut`], and [`kept`] puts it and the ladder in one order:
//!
//! 1. identical.
//! 2. cut at the field's limit: the field holds the start of the value, and the
//!    limit on length the field declares is where the value stopped fitting.
//!    Before the ladder, because a value that ends in a space, typed into a
//!    field whose limit is one short of it, was cut by the limit, not trimmed.
//! 3. the rungs of the ladder between identical and different: the same after
//!    NFC, after NFKC, but for white space at the ends, but for characters a
//!    reader cannot see.
//! 4. one line: the value as a field of one line keeps it ([`one_line`]).
//! 5. empty: the field holds nothing of a value that had something.
//! 6. cut: the field holds the start of the value, and no limit it declares
//!    says why - code of the page cut it.
//! 7. different.
//!
//! Like the rungs of the ladder, these do not add up: a value of two lines cut
//! by the limit of a field of one line is different, and says so.
//!
//! # Where a limit cuts
//!
//! A browser counts `maxlength` in UTF-16 code units, but need not cut at
//! exactly that many: it may keep the two units of a character together, or a
//! whole grapheme cluster, and stop short of the limit. So a limit explains a
//! cut when the field kept no more units than the limit, and keeping the rest
//! of the cluster the cut falls in - the whole next cluster, when the cut falls
//! between two - would have gone past it ([`Cut::explained_by`]).
//!
//! # Units the browser hands over
//!
//! A browser holds text in UTF-16, and code of a page that cuts a value with
//! `slice` can leave the first unit of a character without the second. A cut
//! that ends that way is still a cut, and says so ([`Cut::splits_pair`]).

use crate::boundary::Sizes;
use crate::compare::{self, Verdict};
use crate::graphemes::Tally;
use crate::inspect::Item;

/// What a field holds, compared with the value typed into it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kept {
    /// The field holds the value.
    Identical,
    /// The field holds the start of the value, and the limit on length it
    /// declares is where the value stopped fitting.
    CutAtLimit(Cut),
    /// The same characters, written with other code points: the same after
    /// NFC.
    SameAfterNfc,
    /// The same after NFKC: compatibility characters were folded.
    SameAfterNfkc,
    /// The same but for white space at the ends.
    WhiteSpaceAtEnds,
    /// The same but for characters a reader cannot see.
    Invisible,
    /// The value as a field of one line keeps it: the line breaks became
    /// spaces, and those at the end went.
    LineBreaksAsSpaces,
    /// The field holds nothing, and the value was not empty.
    Empty,
    /// The field holds the start of the value, and no limit it declares says
    /// why.
    Cut(Cut),
    /// The field holds something else.
    Different,
}

/// A field that kept only the start of a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cut {
    /// How long the start the field kept is.
    pub kept: Sizes,
    /// How long the value is.
    pub sent: Sizes,
    /// Whether the cut falls inside a grapheme cluster of the value: a
    /// character a person sees as one, broken in two.
    pub inside_grapheme: bool,
    /// Whether the field kept the first UTF-16 unit of a character without
    /// the second.
    pub splits_pair: bool,
    /// UTF-16 units from the cut to the end of the cluster it falls in, or of
    /// the next cluster when it falls between two.
    to_whole: usize,
}

impl Cut {
    /// Whether a limit of `limit` UTF-16 code units explains where the field
    /// stopped: it kept no more than the limit, and the rest of the cluster
    /// would not have fitted.
    #[must_use]
    pub const fn explained_by(&self, limit: usize) -> bool {
        self.kept.utf16_units <= limit && limit < self.kept.utf16_units + self.to_whole
    }
}

/// What a field holds, `kept`, compared with the value typed into it, `sent`.
/// `limit` is the limit on length the field declares, in UTF-16 code units.
#[must_use]
pub fn kept(sent: &[Item], kept: &[Item], limit: Option<usize>) -> Kept {
    if sent == kept {
        return Kept::Identical;
    }
    let cut = cut(sent, kept);
    if let Some(cut) = cut.filter(|cut| limit.is_some_and(|limit| cut.explained_by(limit))) {
        return Kept::CutAtLimit(cut);
    }
    match compare::verdict(sent, kept) {
        Verdict::Identical => return Kept::Identical,
        Verdict::SameAfterNfc => return Kept::SameAfterNfc,
        Verdict::SameAfterNfkc => return Kept::SameAfterNfkc,
        Verdict::WhiteSpaceAtEnds => return Kept::WhiteSpaceAtEnds,
        Verdict::Invisible => return Kept::Invisible,
        Verdict::Different => {}
    }
    if one_line(sent) == kept {
        Kept::LineBreaksAsSpaces
    } else if kept.is_empty() {
        Kept::Empty
    } else {
        cut.map_or(Kept::Different, Kept::Cut)
    }
}

/// The text as a field of one line keeps it: every line break - CR LF, CR or
/// LF - one space, and the line breaks at the very end left out. Measured in
/// Chrome 158 and Firefox 161 on 2026-12-02, the same in both, for an edit
/// such as a paste. Other line separators, U+2028 among them, stay.
#[must_use]
pub fn one_line(text: &[Item]) -> Vec<Item> {
    let mut line = Vec::with_capacity(text.len());
    let mut breaks = 0;
    let mut after_return = false;
    for &item in text {
        match item {
            Item::Scalar('\r') => breaks += 1,
            Item::Scalar('\n') if !after_return => breaks += 1,
            Item::Scalar('\n') => {}
            _ => {
                line.extend(std::iter::repeat_n(Item::Scalar(' '), breaks));
                breaks = 0;
                line.push(item);
            }
        }
        after_return = item == Item::Scalar('\r');
    }
    line
}

/// How `kept` is a start of `sent` shorter than all of it, or `None` when it
/// is not one. An empty `kept` is the start of any value that has something.
#[must_use]
pub fn cut(sent: &[Item], kept: &[Item]) -> Option<Cut> {
    let (whole, half) = start_in(sent, kept)?;
    let starts = cluster_starts(sent);
    let next = starts
        .iter()
        .enumerate()
        .skip(whole + 1)
        .find_map(|(at, starts)| starts.then_some(at))
        .unwrap_or(sent.len());
    let rest: usize = sent
        .get(whole..next)
        .unwrap_or_default()
        .iter()
        .map(utf16_units)
        .sum();
    Some(Cut {
        kept: sizes(kept),
        sent: sizes(sent),
        inside_grapheme: half || starts.get(whole).is_some_and(|starts| !starts),
        splits_pair: half,
        to_whole: rest.saturating_sub(usize::from(half)),
    })
}

/// How many items of `sent` the field kept whole, and whether it also kept
/// the first unit of the next character.
fn start_in(sent: &[Item], kept: &[Item]) -> Option<(usize, bool)> {
    if kept.len() < sent.len() && sent.get(..kept.len()) == Some(kept) {
        return Some((kept.len(), false));
    }
    let (&last, whole) = kept.split_last()?;
    let (Item::LoneSurrogate(unit), Some(&Item::Scalar(next))) = (last, sent.get(whole.len()))
    else {
        return None;
    };
    let mut pair = [0; 2];
    let first = next.encode_utf16(&mut pair).first().copied();
    (next.len_utf16() == 2 && first == Some(unit) && sent.get(..whole.len()) == Some(whole))
        .then_some((whole.len(), true))
}

/// For each item, whether a grapheme cluster starts at it. A lone surrogate
/// and a bad byte stand alone, as the inspector counts them.
fn cluster_starts(items: &[Item]) -> Vec<bool> {
    let mut tally = Tally::default();
    items
        .iter()
        .map(|item| match *item {
            Item::Scalar(character) => tally.push(character),
            Item::BadByte(_) | Item::LoneSurrogate(_) => {
                tally = Tally::default();
                true
            }
        })
        .collect()
}

const fn utf16_units(item: &Item) -> usize {
    match *item {
        Item::Scalar(character) => character.len_utf16(),
        Item::LoneSurrogate(_) => 1,
        Item::BadByte(_) => 0,
    }
}

/// How long the items are. A lone surrogate is one UTF-16 unit and nothing
/// else - no character, no byte, part of no cluster - and a bad byte is one
/// byte and nothing else.
fn sizes(items: &[Item]) -> Sizes {
    let mut sizes = Sizes {
        graphemes: 0,
        code_points: 0,
        utf16_units: 0,
        bytes: 0,
    };
    for (item, starts) in items.iter().zip(cluster_starts(items)) {
        sizes.utf16_units += utf16_units(item);
        match *item {
            Item::Scalar(character) => {
                sizes.graphemes += usize::from(starts);
                sizes.code_points += 1;
                sizes.bytes += character.len_utf8();
            }
            Item::BadByte(_) => sizes.bytes += 1,
            Item::LoneSurrogate(_) => {}
        }
    }
    sizes
}

#[cfg(test)]
#[allow(
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;

    fn items(text: &str) -> Vec<Item> {
        text.chars().map(Item::Scalar).collect()
    }

    fn verdict(sent: &str, kept_text: &str, limit: Option<usize>) -> Kept {
        kept(&items(sent), &items(kept_text), limit)
    }

    fn cut_of(found: Kept) -> Cut {
        match found {
            Kept::CutAtLimit(cut) | Kept::Cut(cut) => cut,
            other => panic!("a cut: {other:?}"),
        }
    }

    const fn sized(
        graphemes: usize,
        code_points: usize,
        utf16_units: usize,
        bytes: usize,
    ) -> Sizes {
        Sizes {
            graphemes,
            code_points,
            utf16_units,
            bytes,
        }
    }

    #[test]
    fn each_step_of_the_order_has_a_pair_that_stops_on_it() {
        assert_eq!(verdict("abc", "abc", Some(3)), Kept::Identical);
        assert!(matches!(
            verdict("abcdef", "abc", Some(3)),
            Kept::CutAtLimit(_)
        ));
        assert_eq!(
            verdict("cafe\u{301}", "caf\u{E9}", None),
            Kept::SameAfterNfc
        );
        assert_eq!(verdict("\u{FB01}le", "file", None), Kept::SameAfterNfkc);
        assert_eq!(verdict(" abc", "abc", None), Kept::WhiteSpaceAtEnds);
        assert_eq!(verdict("a\u{200B}b", "ab", None), Kept::Invisible);
        assert_eq!(
            verdict("one\ntwo", "one two", None),
            Kept::LineBreaksAsSpaces
        );
        assert_eq!(verdict("abc", "", None), Kept::Empty);
        assert!(matches!(verdict("abcdef", "abc", None), Kept::Cut(_)));
        assert_eq!(verdict("abc", "abd", None), Kept::Different);
    }

    #[test]
    fn one_line_is_what_the_two_browsers_keep_of_line_breaks() {
        let line = |text: &str| -> String {
            one_line(&items(text))
                .into_iter()
                .map(|item| match item {
                    Item::Scalar(character) => character,
                    other => panic!("a character: {other:?}"),
                })
                .collect()
        };
        // Each pair as Chrome 158 and Firefox 161 kept it in a text input.
        assert_eq!(line("one\ntwo"), "one two");
        assert_eq!(line("one\r\ntwo\r\n"), "one two");
        assert_eq!(line("\none\n\ntwo\n\n"), " one  two");
        assert_eq!(line("one\rtwo\u{2028}three"), "one two\u{2028}three");
        assert_eq!(line(" one\n "), " one  ");
        assert_eq!(line("one\r\n\ntwo"), "one  two");
        // A value of two lines cut as well is not one rung.
        assert_eq!(verdict("one\ntwo", "one t", Some(5)), Kept::Different);
    }

    #[test]
    fn a_limit_one_short_of_a_trailing_space_cut_the_value() {
        assert!(matches!(
            verdict("Kowalski ", "Kowalski", Some(8)),
            Kept::CutAtLimit(_)
        ));
        // Without the limit, or with one the value fits, the space was
        // trimmed.
        assert_eq!(
            verdict("Kowalski ", "Kowalski", None),
            Kept::WhiteSpaceAtEnds
        );
        assert_eq!(
            verdict("Kowalski ", "Kowalski", Some(50)),
            Kept::WhiteSpaceAtEnds
        );
    }

    #[test]
    fn a_limit_far_from_the_cut_does_not_explain_it() {
        let cut = cut_of(verdict("abcdefghij", "abc", Some(8)));
        assert_eq!(
            (cut.kept, cut.sent),
            (sized(3, 3, 3, 3), sized(10, 10, 10, 10))
        );
        assert!(matches!(
            verdict("abcdefghij", "abc", Some(100)),
            Kept::Cut(_)
        ));
        assert!(matches!(
            verdict("abcdefghij", "abc", Some(2)),
            Kept::Cut(_)
        ));
    }

    #[test]
    fn a_limit_that_kept_a_pair_or_a_cluster_whole_explains_the_cut() {
        // U+1F600 is two UTF-16 units: a limit of 3 keeps "ab" when the pair
        // is not split.
        let pair = cut_of(verdict("ab\u{1F600}c", "ab", Some(3)));
        assert!(!pair.inside_grapheme && !pair.splits_pair);
        assert!(matches!(
            verdict("ab\u{1F600}c", "ab", Some(3)),
            Kept::CutAtLimit(_)
        ));
        // A thumb with a skin tone is one cluster of four units.
        let thumb = "ab\u{1F44D}\u{1F3FD}";
        assert!(matches!(verdict(thumb, "ab", Some(4)), Kept::CutAtLimit(_)));
        let broken = cut_of(verdict(thumb, "ab\u{1F44D}", Some(4)));
        assert!(broken.inside_grapheme && !broken.splits_pair);
        assert_eq!(broken.kept, sized(3, 3, 4, 6));
    }

    #[test]
    fn a_cut_that_splits_a_pair_is_still_a_cut() {
        let sent = items("ab\u{1F600}c");
        let kept_items = [
            Item::Scalar('a'),
            Item::Scalar('b'),
            Item::LoneSurrogate(0xD83D),
        ];
        let found = kept(&sent, &kept_items, Some(3));
        let Kept::CutAtLimit(cut) = found else {
            panic!("cut at the limit: {found:?}");
        };
        assert!(cut.splits_pair && cut.inside_grapheme);
        assert_eq!(cut.kept, sized(2, 2, 3, 2));
        // The second unit of the pair, or another character's first, is no
        // start of the value.
        let wrong = [
            Item::Scalar('a'),
            Item::Scalar('b'),
            Item::LoneSurrogate(0xD800),
        ];
        assert_eq!(kept(&sent, &wrong, Some(3)), Kept::Different);
    }

    #[test]
    fn nothing_kept_is_empty_unless_a_rung_or_a_limit_says_more() {
        assert_eq!(verdict("abc", "", None), Kept::Empty);
        assert!(matches!(verdict("abc", "", Some(0)), Kept::CutAtLimit(_)));
        assert_eq!(verdict("   ", "", None), Kept::WhiteSpaceAtEnds);
        assert_eq!(verdict("\u{200B}", "", None), Kept::Invisible);
    }

    #[test]
    fn more_than_the_value_is_no_cut() {
        assert_eq!(verdict("abc", "abcd", Some(3)), Kept::Different);
        assert_eq!(cut(&items("abc"), &items("abc")), None);
        assert_eq!(cut(&items(""), &items("")), None);
    }
}
