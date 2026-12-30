//! A box of the tools, with no window (`D207`, GUI rule 15): the text a tester
//! types or pastes.
//!
//! The main window and the panel of the browser extension hold their texts in
//! it (`D216`). What a key press means is not here: each toolkit
//! names its keys its own way.
//!
//! # Items, not a `String`
//!
//! What the box holds is what the inspector shows, so it is kept the way
//! `nkb_core::inspect` reads a text: characters, and - pasted from the
//! clipboard of Windows - surrogates without their partner, each an item.
//!
//! # No text field (`D85`)
//!
//! For the reason the pack search has none: a text field of the toolkit copies
//! and pastes on its own, and a browser's turns CR LF into LF, which the
//! inspector would then show as the text. A key press is handed here, and text
//! goes in at the END only - typed, or pasted. What that costs is the pack
//! search's cost: no caret, no selection, no input method. Backspace takes the
//! last thing a person sees - a grapheme cluster, or one broken item.
//!
//! # As much as a box takes
//!
//! [`BOX_LIMIT`] items. A key or a paste that would go past it adds nothing,
//! and the window says why: a text cut at the limit would be inspected as a
//! text it is not.

use nkb_app::Tool;
use nkb_core::graphemes::last_cluster_start;
use nkb_core::inspect::Item;
use nkb_core::preview::{KEPT_PER_END, PREVIEW_LIMIT, shown};

use crate::coded::{both_ends, with_codes};
use crate::i18n::{self, ToolsLabel};

/// The most items a box holds: 65 536, as much as a field of 64 Ki
/// characters takes.
///
/// Every key counts the text again, on the window's thread. Measured
/// 2026-12-01 on Windows, release build, boxes this full: the facts of a text
/// about 15 ms, the comparison of two texts at most about 28 ms on top of the
/// facts of both, the rows at the end of the list about 1 ms - a key of the
/// comparison about 60 ms at worst, with the bounds of `nkb_core::compare` as
/// they are.
pub const BOX_LIMIT: usize = 65_536;

/// What the text a box shows stands in for a byte that is not UTF-8 and a
/// lone surrogate: U+FFFD REPLACEMENT CHARACTER, as a text viewer shows them.
/// The list below names each.
const BROKEN: char = '\u{FFFD}';

/// One box of the tools.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoxId {
    /// The inspector's.
    Inspect,
    /// The comparison's two.
    First,
    Second,
}

impl BoxId {
    pub const ALL: [Self; 3] = [Self::Inspect, Self::First, Self::Second];

    /// Where the box stands in [`Self::ALL`].
    #[must_use]
    pub const fn place(self) -> usize {
        self as usize
    }

    /// The boxes `tool` shows, in order.
    #[must_use]
    pub const fn of(tool: Tool) -> &'static [Self] {
        match tool {
            Tool::Inspect => &[Self::Inspect],
            Tool::Compare => &[Self::First, Self::Second],
        }
    }

    /// What the box is called.
    #[must_use]
    pub fn name(self) -> &'static str {
        i18n::tools_label(match self {
            Self::Inspect => ToolsLabel::TextBox,
            Self::First => ToolsLabel::FirstBox,
            Self::Second => ToolsLabel::SecondBox,
        })
    }
}

/// The box would hold more than [`BOX_LIMIT`] items: nothing was added.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Full;

/// The text of one box.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ToolText {
    items: Vec<Item>,
}

impl ToolText {
    /// What the box holds.
    #[must_use]
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// How many more items the box takes.
    #[must_use]
    pub fn room(&self) -> usize {
        BOX_LIMIT.saturating_sub(self.items.len())
    }

    /// Adds typed text at the end - all of it, or nothing when it would not
    /// fit.
    ///
    /// # Errors
    ///
    /// [`Full`] when the box would hold more than [`BOX_LIMIT`] items.
    pub fn type_text(&mut self, text: &str) -> Result<(), Full> {
        self.append(text.chars().map(Item::Scalar).collect())
    }

    /// Adds pasted items at the end - all of them, or nothing when they
    /// would not fit.
    ///
    /// # Errors
    ///
    /// [`Full`] when the box would hold more than [`BOX_LIMIT`] items.
    pub fn append(&mut self, items: Vec<Item>) -> Result<(), Full> {
        if items.len() > self.room() {
            return Err(Full);
        }
        self.items.extend(items);
        Ok(())
    }

    /// Takes away the last thing a person sees: the last grapheme cluster,
    /// or one byte that is not UTF-8 or one lone surrogate. `false` when the
    /// box is empty.
    pub fn erase_last(&mut self) -> bool {
        let Some(last) = self.items.last() else {
            return false;
        };
        if !matches!(last, Item::Scalar(_)) {
            self.items.pop();
            return true;
        }
        // A cluster never reaches across a broken item, so the characters
        // after the last one are all the scan needs.
        let run_start = self
            .items
            .iter()
            .rposition(|item| !matches!(item, Item::Scalar(_)))
            .map_or(0, |at| at + 1);
        let run: String = self.items[run_start..]
            .iter()
            .filter_map(|item| match item {
                Item::Scalar(character) => Some(*character),
                Item::BadByte(_) | Item::LoneSurrogate(_) => None,
            })
            .collect();
        let kept = run[..last_cluster_start(&run)].chars().count();
        self.items.truncate(run_start + kept);
        true
    }

    /// Empties the box. `false` when it was empty.
    pub fn clear(&mut self) -> bool {
        let had = !self.items.is_empty();
        self.items.clear();
        had
    }

    /// The text as the box draws it, the way the palette shows a value:
    /// markers for what cannot be seen, and of a long text both ends with
    /// how many items there are - said by the window, never implied.
    #[must_use]
    pub fn shown(&self) -> (String, Option<usize>) {
        let (text, total) = self.in_sight();
        (shown(&text), total)
    }

    /// The same with a code for what cannot be seen, marked the way `coded`
    /// marks one, and with a mark where the middle is left out.
    #[must_use]
    pub fn coded(&self) -> (String, Option<usize>) {
        let (text, total) = self.in_sight();
        let coded = match total {
            None => with_codes(&text),
            Some(_) => both_ends(&text),
        };
        (coded, total)
    }

    /// The text, or both ends of a long one with how much it is.
    fn in_sight(&self) -> (String, Option<usize>) {
        let as_char = |item: &Item| match item {
            Item::Scalar(character) => *character,
            Item::BadByte(_) | Item::LoneSurrogate(_) => BROKEN,
        };
        let total = self.items.len();
        if total <= PREVIEW_LIMIT {
            return (self.items.iter().map(as_char).collect(), None);
        }
        let text = self.items[..KEPT_PER_END]
            .iter()
            .chain(&self.items[total - KEPT_PER_END..])
            .map(as_char)
            .collect();
        (text, Some(total))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_and_pasted_text_goes_in_at_the_end() {
        let mut text = ToolText::default();
        assert_eq!(text.type_text("ab"), Ok(()));
        assert_eq!(
            text.append(vec![Item::LoneSurrogate(0xD800), Item::Scalar('c')]),
            Ok(())
        );
        assert_eq!(
            text.items(),
            [
                Item::Scalar('a'),
                Item::Scalar('b'),
                Item::LoneSurrogate(0xD800),
                Item::Scalar('c')
            ]
        );
    }

    #[test]
    fn backspace_takes_a_whole_cluster_or_one_broken_item() {
        let mut text = ToolText::default();
        let _ = text.type_text("e\u{301}");
        let _ = text.append(vec![Item::BadByte(0xFF)]);
        let _ = text.type_text("\u{1F468}\u{200D}\u{1F469}");
        assert!(text.erase_last(), "the family goes in one press");
        assert_eq!(text.items().len(), 3);
        assert!(text.erase_last(), "the bad byte alone");
        assert_eq!(text.items(), [Item::Scalar('e'), Item::Scalar('\u{301}')]);
        assert!(text.erase_last());
        assert!(text.is_empty());
        assert!(!text.erase_last(), "nothing left to take");
    }

    #[test]
    fn a_box_never_holds_more_than_its_limit_and_refuses_whole() {
        let mut text = ToolText::default();
        assert_eq!(text.append(vec![Item::Scalar('a'); BOX_LIMIT - 1]), Ok(()));
        assert_eq!(text.type_text("bc"), Err(Full), "two do not fit");
        assert_eq!(text.items().len(), BOX_LIMIT - 1, "and none went in");
        assert_eq!(text.type_text("b"), Ok(()));
        assert_eq!(text.room(), 0);
        assert_eq!(text.append(vec![Item::BadByte(1)]), Err(Full));
        assert!(text.clear());
        assert!(!text.clear());
    }

    #[test]
    fn the_box_shows_markers_and_both_ends_of_a_long_text() {
        let mut text = ToolText::default();
        let _ = text.type_text("a b");
        let _ = text.append(vec![Item::BadByte(0x80)]);
        assert_eq!(text.shown(), ("a\u{2423}b\u{FFFD}".to_owned(), None));

        let mut long = ToolText::default();
        let _ = long.type_text(&"x".repeat(200));
        let _ = long.type_text(" ");
        let (drawn, total) = long.shown();
        assert_eq!(total, Some(201));
        assert_eq!(drawn.chars().count(), PREVIEW_LIMIT);
        assert!(drawn.ends_with('\u{2423}'), "the space at the end is shown");
    }
}
