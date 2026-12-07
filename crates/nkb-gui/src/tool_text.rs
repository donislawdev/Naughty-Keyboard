//! A box of the Tools window, with no window (`D207`, GUI rule 15): the text a
//! tester types or pastes, and what a key press means in the window.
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
//! and pastes on its own. A focus scope hands each key press here, and text
//! goes in at the END only - typed, or pasted with the paste key and the
//! Paste button, which read the clipboard through the one door that does
//! (`tools/paste.rs`). What that costs is the pack search's cost: no caret, no
//! selection, no input method. Backspace takes the last thing a person sees -
//! a grapheme cluster, or one broken item.
//!
//! # As much as a box takes
//!
//! [`BOX_LIMIT`] items. A key or a paste that would go past it adds nothing,
//! and the window says why: a text cut at the limit would be inspected as a
//! text it is not.

use nkb_core::graphemes::last_cluster_start;
use nkb_core::inspect::Item;
use nkb_core::preview::{PREVIEW_LIMIT, shown};

use nkb_adapters::query::{KeyPress, is_shortcut, is_typed_text};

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

/// Which way the list moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scroll {
    Up,
    Down,
    PageUp,
    PageDown,
    Top,
    Bottom,
}

/// What a key press means in the Tools window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Meaning<'a> {
    /// Text to add at the end of the box.
    Type(&'a str),
    /// Backspace: the last thing the box holds goes.
    EraseLast,
    /// The paste key: the clipboard's text goes at the end of the box.
    Paste,
    /// Esc: the window closes.
    Close,
    NextTool,
    PreviousTool,
    /// Tab: the keyboard goes to the other box, where there is one.
    OtherBox,
    Scroll(Scroll),
    /// Not the window's: the press travels on.
    NotOurs,
}

/// What a key press means. The paste key is the system's - `Ctrl+V`, and
/// `Cmd+V` on a Mac, which the toolkit reports as control - with nothing
/// else held. Enter types a line feed, U+000A: a box holds lines too.
#[must_use]
pub fn meaning(press: KeyPress<'_>) -> Meaning<'_> {
    use slint::platform::Key as Named;
    let is = |key: Named| press.text == slint::SharedString::from(key).as_str();
    let tool_key = press.control || press.meta;
    if is(Named::Escape) {
        Meaning::Close
    } else if is(Named::Tab) || is(Named::Backtab) {
        match (tool_key, is(Named::Tab)) {
            (true, true) => Meaning::NextTool,
            (true, false) => Meaning::PreviousTool,
            (false, _) => Meaning::OtherBox,
        }
    } else if is(Named::Backspace) {
        Meaning::EraseLast
    } else if is(Named::Return) {
        Meaning::Type("\n")
    } else if let Some(scroll) = scroll_of(&is) {
        Meaning::Scroll(scroll)
    } else if press.control && !press.alt && !press.meta && press.text.eq_ignore_ascii_case("v") {
        Meaning::Paste
    } else if is_shortcut(press) || !is_typed_text(press.text) {
        Meaning::NotOurs
    } else {
        Meaning::Type(press.text)
    }
}

fn scroll_of(is: &impl Fn(slint::platform::Key) -> bool) -> Option<Scroll> {
    use slint::platform::Key as Named;
    [
        (Named::UpArrow, Scroll::Up),
        (Named::DownArrow, Scroll::Down),
        (Named::PageUp, Scroll::PageUp),
        (Named::PageDown, Scroll::PageDown),
        (Named::Home, Scroll::Top),
        (Named::End, Scroll::Bottom),
    ]
    .into_iter()
    .find_map(|(key, scroll)| is(key).then_some(scroll))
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
        let as_char = |item: &Item| match item {
            Item::Scalar(character) => *character,
            Item::BadByte(_) | Item::LoneSurrogate(_) => BROKEN,
        };
        let total = self.items.len();
        if total <= PREVIEW_LIMIT {
            let text: String = self.items.iter().map(as_char).collect();
            return (shown(&text), None);
        }
        let end = PREVIEW_LIMIT / 2;
        let text: String = self.items[..end]
            .iter()
            .chain(&self.items[total - end..])
            .map(as_char)
            .collect();
        (shown(&text), Some(total))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(text: &str) -> KeyPress<'_> {
        KeyPress {
            text,
            control: false,
            alt: false,
            meta: false,
        }
    }

    fn named(key_name: slint::platform::Key) -> String {
        slint::SharedString::from(key_name).to_string()
    }

    #[test]
    fn letters_type_and_the_paste_key_pastes_on_every_system() {
        assert_eq!(meaning(key("a")), Meaning::Type("a"));
        assert_eq!(meaning(key("\u{105}")), Meaning::Type("\u{105}"));
        for letter in ["v", "V"] {
            let press = KeyPress {
                control: true,
                ..key(letter)
            };
            assert_eq!(meaning(press), Meaning::Paste, "{letter}");
        }
        // Ctrl on a Mac is meta to the toolkit, and Ctrl+Alt+V is AltGr's.
        let mac_ctrl = KeyPress {
            meta: true,
            ..key("v")
        };
        let both = KeyPress {
            control: true,
            alt: true,
            ..key("v")
        };
        assert_eq!(meaning(mac_ctrl), Meaning::NotOurs);
        assert_ne!(meaning(both), Meaning::Paste);
        let copy = KeyPress {
            control: true,
            ..key("c")
        };
        assert_eq!(meaning(copy), Meaning::NotOurs, "nothing copies (D85)");
    }

    #[test]
    fn the_window_keys_mean_what_the_footer_says() {
        let tab = named(slint::platform::Key::Tab);
        let backtab = named(slint::platform::Key::Backtab);
        fn with(text: &str, control: bool, meta: bool) -> Meaning<'_> {
            meaning(KeyPress {
                text,
                control,
                alt: false,
                meta,
            })
        }
        assert_eq!(with(&tab, false, false), Meaning::OtherBox);
        assert_eq!(with(&backtab, false, false), Meaning::OtherBox);
        assert_eq!(with(&tab, true, false), Meaning::NextTool);
        assert_eq!(
            with(&tab, false, true),
            Meaning::NextTool,
            "Control on a Mac"
        );
        assert_eq!(with(&backtab, true, false), Meaning::PreviousTool);
        let escape = named(slint::platform::Key::Escape);
        assert_eq!(with(&escape, false, false), Meaning::Close);
        let backspace = named(slint::platform::Key::Backspace);
        assert_eq!(with(&backspace, false, false), Meaning::EraseLast);
        let enter = named(slint::platform::Key::Return);
        assert_eq!(with(&enter, false, false), Meaning::Type("\n"));
        let keys = [
            (slint::platform::Key::UpArrow, Scroll::Up),
            (slint::platform::Key::DownArrow, Scroll::Down),
            (slint::platform::Key::PageUp, Scroll::PageUp),
            (slint::platform::Key::PageDown, Scroll::PageDown),
            (slint::platform::Key::Home, Scroll::Top),
            (slint::platform::Key::End, Scroll::Bottom),
        ];
        for (name, scroll) in keys {
            assert_eq!(with(&named(name), false, false), Meaning::Scroll(scroll));
        }
        let delete = named(slint::platform::Key::Delete);
        assert_eq!(with(&delete, false, false), Meaning::NotOurs);
    }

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
