//! The row of the value window that opens the window the tester's own packs
//! are added in - a folder of theirs or their team's.
//!
//! # Why a row, beside the button in the window's header
//!
//! That button names the window it opens, "Pack folders", in the quiet corner
//! of the header, and testers did not notice it: nothing in the list they look
//! at said that packs of their own can stand there. The row says so among the
//! packs, first under their heading, in the words of what a tester wants. It
//! also takes the arrow keys and Enter, which the button does not, and is
//! found by its words like the row of the length limit. The button stays,
//! because it is there when the list is not - while the packs are being read,
//! and when they could not be.

use crate::i18n::{self, FoldersLabel};

use super::haystack::Haystack;
use super::{Row, RowKind};

/// The row as drawn: what it is for, over where such packs come from.
pub(super) fn row() -> Row {
    Row {
        kind: RowKind::OwnPacks,
        title: i18n::folders_label(FoldersLabel::Row).to_owned(),
        detail: i18n::folders_label(FoldersLabel::RowDetail).to_owned(),
        enabled: true,
        ..Row::default()
    }
}

/// Whether the words of a query find the row - by its own words.
pub(super) fn found_by(words: &[String]) -> bool {
    Haystack::new(
        &[
            i18n::folders_label(FoldersLabel::Row),
            i18n::folders_label(FoldersLabel::RowDetail),
        ],
        [],
    )
    .matches(words)
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use nkb_app::ports::SourceError;

    use super::*;
    use crate::picker::test_support::{TODAY, of_kind, selected_row, shipped, type_in};
    use crate::picker::{Chosen, Folding, PackPicker};

    #[test]
    fn the_row_stands_first_among_the_packs_and_opens_its_window() {
        let mut picker = shipped(Some("whitespace"));
        let rows = picker.rows();
        assert_eq!(rows[2].title, "Packs");
        assert_eq!(rows[3].kind, RowKind::OwnPacks);
        assert_eq!(rows[3].title, "Add your own packs");
        assert_eq!(rows[4].kind, RowKind::Pack);
        assert!(rows[3].enabled && rows[3].tree && !rows[3].current);
        assert_eq!(
            selected_row(&picker).title,
            "Whitespace",
            "the window still opens on the pack in use"
        );
        picker.previous();
        assert_eq!(picker.enter(), Chosen::OwnPacks, "one step up, and Enter");
        assert_eq!(picker.click(3), Chosen::OwnPacks);
        assert_eq!(picker.toggle(3), Folding::Nothing);
        assert_eq!(picker.fold(), Folding::Nothing);
        assert_eq!(picker.unfold(), Folding::Nothing);
    }

    /// With no pack in use the window opens on the first pack, never on the
    /// row: Enter out of habit must not leave for another window.
    #[test]
    fn the_window_never_opens_on_the_row() {
        assert_eq!(selected_row(&shipped(None)).kind, RowKind::Pack);
    }

    #[test]
    fn a_query_finds_the_row_by_its_own_words_after_the_packs() {
        let mut picker = shipped(Some("whitespace"));
        type_in(&mut picker, "TEAM folder");
        assert_eq!(selected_row(&picker).kind, RowKind::OwnPacks);
        assert_eq!(picker.enter(), Chosen::OwnPacks);

        // Packs found by the same letters come first.
        let mut shared = shipped(Some("whitespace"));
        type_in(&mut shared, "te");
        let kinds: Vec<RowKind> = shared.rows().iter().map(|row| row.kind).collect();
        let last_pack = kinds.iter().rposition(|kind| *kind == RowKind::Pack);
        let row = kinds.iter().position(|kind| *kind == RowKind::OwnPacks);
        assert!(last_pack.is_some() && last_pack < row, "{kinds:?}");
        assert_ne!(selected_row(&shared).kind, RowKind::OwnPacks);

        let mut other = shipped(Some("whitespace"));
        type_in(&mut other, "pesel");
        assert!(of_kind(&other, RowKind::OwnPacks).is_empty());
    }

    /// A catalogue that could not be read says so in place of its rows, and one
    /// row above the sentence would hide it - whatever is typed.
    #[test]
    fn the_row_does_not_stand_over_a_catalogue_that_could_not_be_read() {
        let mut picker = PackPicker::new(Err(SourceError::Unreadable), TODAY, None, None);
        assert!(picker.rows().is_empty());
        type_in(&mut picker, "folder");
        assert!(picker.rows().is_empty());
    }
}
