//! What a text is made of, character by character: the text inspector of
//! `nkb tool inspect` (`D207`).
//!
//! # A text is a sequence of items, not a `String`
//!
//! Text from outside is not always text. A file or a pipe may hold bytes that
//! are not UTF-8, and Windows hands over its command line and its clipboard in
//! UTF-16, where a surrogate can stand without its partner. Those are exactly
//! the things an inspector has to show, and a `String` cannot hold either - so
//! the input is a sequence of [`Item`]s, each a character, a byte that is not
//! UTF-8, or a lone surrogate, in the order they arrived.
//!
//! Nothing is taken away on the way in. A byte order mark is a character like
//! any other, and a carriage return before a line feed is two characters.
//!
//! # What is counted, and what is not
//!
//! The counts of [`Summary`] are counts of characters, in the four units
//! `nkb boundary` uses. A bad byte and a lone surrogate are counted on their
//! own and belong to no grapheme: each ends the cluster before it, the way
//! UAX #29 treats a control, and starts nothing.
//!
//! # Rows one at a time
//!
//! [`rows`] is an iterator rather than a list. A megabyte of text is a million
//! rows, each with a name, and a caller that writes them out as it goes never
//! holds more than one.

use crate::character::{self, Category, Unnamed};
use crate::graphemes::Tally;
use crate::preview::{ShapeFact, shape};

/// One unit of a text, as it arrived.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    /// A Unicode scalar value: a character.
    Scalar(char),
    /// A byte that is part of no UTF-8 sequence.
    BadByte(u8),
    /// A UTF-16 surrogate without its partner.
    LoneSurrogate(u16),
}

/// The items of bytes read as UTF-8. Every byte of a sequence that is not
/// UTF-8 is an item of its own, so a person sees the bytes that are there.
#[must_use]
pub fn items_of_utf8(mut bytes: &[u8]) -> Vec<Item> {
    let mut items = Vec::with_capacity(bytes.len());
    loop {
        match std::str::from_utf8(bytes) {
            Ok(text) => {
                items.extend(text.chars().map(Item::Scalar));
                return items;
            }
            Err(error) => {
                let Some((valid, rest)) = bytes.split_at_checked(error.valid_up_to()) else {
                    return items;
                };
                // UTF-8 up to there, by the error's own word.
                if let Ok(text) = std::str::from_utf8(valid) {
                    items.extend(text.chars().map(Item::Scalar));
                }
                // No length is a sequence cut short by the end of the input.
                let bad = error.error_len().unwrap_or(rest.len());
                let Some((broken, after)) = rest.split_at_checked(bad) else {
                    return items;
                };
                items.extend(broken.iter().copied().map(Item::BadByte));
                bytes = after;
            }
        }
    }
}

/// The items of UTF-16 code units.
#[must_use]
pub fn items_of_utf16(units: &[u16]) -> Vec<Item> {
    char::decode_utf16(units.iter().copied())
        .map(|unit| match unit {
            Ok(character) => Item::Scalar(character),
            Err(error) => Item::LoneSurrogate(error.unpaired_surrogate()),
        })
        .collect()
}

/// What the whole text comes to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    /// Grapheme clusters made of characters: what a person calls characters.
    pub graphemes: usize,
    /// Characters, which are Unicode scalar values.
    pub code_points: usize,
    /// The characters in UTF-16 code units.
    pub utf16_units: usize,
    /// The characters in UTF-8 bytes.
    pub bytes: usize,
    /// Bytes that are part of no UTF-8 sequence.
    pub bad_bytes: usize,
    /// UTF-16 surrogates without a partner.
    pub lone_surrogates: usize,
    /// What the characters are made of, worst first, as the palette says it
    /// of a value ([`crate::preview::shape`]). A space at an end counts only
    /// when it really is the first or last item.
    pub shape: Vec<ShapeFact>,
}

/// Counts the text and says what it is made of.
#[must_use]
pub fn summary(items: &[Item]) -> Summary {
    let mut summary = Summary {
        graphemes: 0,
        code_points: 0,
        utf16_units: 0,
        bytes: 0,
        bad_bytes: 0,
        lone_surrogates: 0,
        shape: Vec::new(),
    };
    let mut characters = String::new();
    let mut tally = Tally::default();
    for item in items {
        match *item {
            Item::Scalar(character) => {
                summary.graphemes += usize::from(tally.push(character));
                summary.code_points += 1;
                summary.utf16_units += character.len_utf16();
                summary.bytes += character.len_utf8();
                characters.push(character);
            }
            Item::BadByte(_) => {
                summary.bad_bytes += 1;
                tally = Tally::default();
            }
            Item::LoneSurrogate(_) => {
                summary.lone_surrogates += 1;
                tally = Tally::default();
            }
        }
    }
    let space = Item::Scalar(' ');
    summary.shape = shape(&characters)
        .into_iter()
        .filter(|fact| match fact {
            ShapeFact::LeadingSpace => items.first() == Some(&space),
            ShapeFact::TrailingSpace => items.last() == Some(&space),
            _ => true,
        })
        .collect();
    summary
}

/// One item of the text, with what the standard says about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// Where the item stands in the text, counting from 1 - the way a person
    /// counts, and the way `nkb send --index` does.
    pub position: usize,
    /// The grapheme cluster the item belongs to, counting from 1. `None` for a
    /// bad byte and a lone surrogate, which belong to none.
    pub grapheme: Option<usize>,
    /// What the item is.
    pub what: Described,
}

/// An item, described.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Described {
    /// A character.
    Character {
        character: char,
        category: Category,
        /// Its name, `None` when the standard gives it none.
        name: Option<String>,
        /// Why it has no name: the word of its code point label.
        unnamed: Option<Unnamed>,
        /// The name a control had in Unicode 1.0.
        unicode_1_name: Option<&'static str>,
    },
    /// A byte that is part of no UTF-8 sequence.
    BadByte(u8),
    /// A UTF-16 surrogate without its partner.
    LoneSurrogate(u16),
}

/// Describes one character.
#[must_use]
pub fn describe(character: char) -> Described {
    Described::Character {
        character,
        category: character::category(character),
        name: character::name(character),
        unnamed: Unnamed::of(u32::from(character)),
        unicode_1_name: character::unicode_1_name(character),
    }
}

/// The rows of the text, one per item, worked out as they are asked for.
pub struct Rows<'a> {
    items: std::iter::Enumerate<std::slice::Iter<'a, Item>>,
    tally: Tally,
    graphemes: usize,
}

/// Every item of the text, described, in order.
#[must_use]
pub fn rows(items: &[Item]) -> Rows<'_> {
    Rows {
        items: items.iter().enumerate(),
        tally: Tally::default(),
        graphemes: 0,
    }
}

impl Iterator for Rows<'_> {
    type Item = Row;

    fn next(&mut self) -> Option<Row> {
        let (at, item) = self.items.next()?;
        let (grapheme, what) = match *item {
            Item::Scalar(character) => {
                self.graphemes += usize::from(self.tally.push(character));
                (Some(self.graphemes), describe(character))
            }
            Item::BadByte(byte) => {
                self.tally = Tally::default();
                (None, Described::BadByte(byte))
            }
            Item::LoneSurrogate(unit) => {
                self.tally = Tally::default();
                (None, Described::LoneSurrogate(unit))
            }
        };
        Some(Row {
            position: at + 1,
            grapheme,
            what,
        })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.items.size_hint()
    }
}

#[cfg(test)]
#[allow(
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;

    fn items_of_text(text: &str) -> Vec<Item> {
        text.chars().map(Item::Scalar).collect()
    }

    fn graphemes_of(items: &[Item]) -> Vec<Option<usize>> {
        rows(items).map(|row| row.grapheme).collect()
    }

    #[test]
    fn bytes_that_are_not_utf8_are_kept_one_by_one_between_the_characters() {
        // `a`, a lone continuation byte, `é` in two bytes, a sequence cut short
        // by a bad byte, and the start of a sequence cut short by the end.
        let items = items_of_utf8(b"a\x80\xC3\xA9\xE2\x82x\xF0");
        assert_eq!(
            items,
            [
                Item::Scalar('a'),
                Item::BadByte(0x80),
                Item::Scalar('\u{E9}'),
                Item::BadByte(0xE2),
                Item::BadByte(0x82),
                Item::Scalar('x'),
                Item::BadByte(0xF0),
            ]
        );
        assert!(items_of_utf8(b"").is_empty());
    }

    #[test]
    fn a_surrogate_without_its_partner_is_kept_and_a_pair_is_one_character() {
        let items = items_of_utf16(&[0x0061, 0xD83D, 0xDE00, 0xDC00, 0xD800]);
        assert_eq!(
            items,
            [
                Item::Scalar('a'),
                Item::Scalar('\u{1F600}'),
                Item::LoneSurrogate(0xDC00),
                Item::LoneSurrogate(0xD800),
            ]
        );
    }

    #[test]
    fn nothing_is_taken_away_on_the_way_in() {
        let items = items_of_text("\u{FEFF}a\r\n");
        assert_eq!(
            items.len(),
            4,
            "the mark and both line ending characters stay"
        );
    }

    #[test]
    fn the_counts_are_the_four_units_and_the_broken_items_apart() {
        // The family emoji: one grapheme, five code points, eighteen bytes.
        let mut items = items_of_text("\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}");
        items.push(Item::BadByte(0xFF));
        items.push(Item::LoneSurrogate(0xD800));
        let counted = summary(&items);
        assert_eq!(
            (
                counted.graphemes,
                counted.code_points,
                counted.utf16_units,
                counted.bytes
            ),
            (1, 5, 8, 18)
        );
        assert_eq!((counted.bad_bytes, counted.lone_surrogates), (1, 1));
        assert_eq!(counted.shape, [ShapeFact::ZeroWidth(2)]);
    }

    #[test]
    fn a_broken_item_ends_the_cluster_before_it_and_belongs_to_none() {
        // `e` and a combining acute are one cluster. A bad byte between them
        // splits them, as a control would, and the mark starts a cluster alone.
        assert_eq!(
            graphemes_of(&items_of_text("e\u{301}x")),
            [Some(1), Some(1), Some(2)]
        );
        let split = [
            Item::Scalar('e'),
            Item::BadByte(0xFF),
            Item::Scalar('\u{301}'),
        ];
        assert_eq!(graphemes_of(&split), [Some(1), None, Some(2)]);
        assert_eq!(summary(&split).graphemes, 2);
    }

    #[test]
    fn a_space_at_an_end_counts_only_when_nothing_stands_beyond_it() {
        let trailing = summary(&items_of_text("a "));
        assert!(trailing.shape.contains(&ShapeFact::TrailingSpace));
        let hidden = summary(&[Item::Scalar(' '), Item::Scalar('a'), Item::BadByte(0x80)]);
        assert!(hidden.shape.contains(&ShapeFact::LeadingSpace));
        assert!(
            !hidden.shape.contains(&ShapeFact::TrailingSpace),
            "the text ends with a bad byte, not a space"
        );
        let behind = summary(&[Item::LoneSurrogate(0xD800), Item::Scalar(' ')]);
        assert!(!behind.shape.contains(&ShapeFact::LeadingSpace));
        assert!(behind.shape.contains(&ShapeFact::TrailingSpace));
    }

    #[test]
    fn a_row_says_where_it_stands_and_what_the_standard_calls_it() {
        let found: Vec<Row> = rows(&items_of_text("\u{3000}\n")).collect();
        let [space, line_feed] = found.as_slice() else {
            panic!("two rows: {found:?}");
        };
        assert_eq!((space.position, space.grapheme), (1, Some(1)));
        assert_eq!(
            space.what,
            Described::Character {
                character: '\u{3000}',
                category: Category::Zs,
                name: Some("IDEOGRAPHIC SPACE".to_owned()),
                unnamed: None,
                unicode_1_name: None,
            }
        );
        assert_eq!(
            line_feed.what,
            Described::Character {
                character: '\n',
                category: Category::Cc,
                name: None,
                unnamed: Some(Unnamed::Control),
                unicode_1_name: Some("LINE FEED (LF)"),
            }
        );
        assert_eq!(line_feed.grapheme, Some(2));
    }

    #[test]
    fn an_empty_text_has_no_rows_and_counts_nothing() {
        assert_eq!(rows(&[]).count(), 0);
        let empty = summary(&[]);
        assert_eq!((empty.graphemes, empty.code_points, empty.bytes), (0, 0, 0));
        assert!(empty.shape.is_empty());
    }
}
