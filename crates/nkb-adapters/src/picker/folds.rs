//! Folding: what opens and closes a pack, or the values used last, in the tree.
//!
//! Enter and a click CHOOSE - a pack, a value - as they always did. The mark at
//! a row's left and the arrows FOLD: right opens a closed fold and steps into
//! an open one, left closes an open fold and steps out of a value to its pack.
//! The fold of the values used last has nothing to choose, so Enter and a
//! click on it fold it too. What is open lasts while the window is open: the
//! window builds a fresh picker on every opening, so every opening starts
//! folded.

use super::PackPicker;
use super::listed::Item;

/// What a fold key or a click on a fold mark did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Folding {
    /// Nothing - not a row that folds, or a query is typed.
    Nothing,
    /// The selection moved, the rows stand as they were.
    Moved,
    /// A fold opened or closed: the rows changed.
    Reshaped,
}

impl PackPicker {
    /// A click on the fold mark of row `row`: opens or closes it, and the row
    /// becomes the selected one.
    pub fn toggle(&mut self, row: usize) -> Folding {
        let Some(&item) = self.visible.get(row) else {
            return Folding::Nothing;
        };
        if self.fold_of(item).is_none() {
            return Folding::Nothing;
        }
        self.flip(item);
        Folding::Reshaped
    }

    /// The right arrow: opens the selected fold, or steps into it when it is
    /// open already.
    pub fn unfold(&mut self) -> Folding {
        let Some(item) = self.selected_item() else {
            return Folding::Nothing;
        };
        match self.fold_of(item) {
            Some(false) => {
                self.flip(item);
                Folding::Reshaped
            }
            Some(true) => {
                let before = self.selected;
                self.next();
                if self.selected == before {
                    Folding::Nothing
                } else {
                    Folding::Moved
                }
            }
            None => Folding::Nothing,
        }
    }

    /// The left arrow: closes the selected fold, or steps out of a value to
    /// the row it stands under.
    pub fn fold(&mut self) -> Folding {
        let Some(item) = self.selected_item() else {
            return Folding::Nothing;
        };
        if self.fold_of(item) == Some(true) {
            self.flip(item);
            return Folding::Reshaped;
        }
        if !self.in_tree() {
            return Folding::Nothing;
        }
        let parent = match item {
            Item::Value { pack, .. } | Item::Restart(pack) => Item::Pack(pack),
            Item::Recent { .. } => Item::RecentFold,
            Item::Generator(_)
            | Item::OwnPacks
            | Item::Heading(_)
            | Item::RecentFold
            | Item::Pack(_) => {
                return Folding::Nothing;
            }
        };
        match self.visible.iter().position(|&at| at == parent) {
            Some(at) => {
                self.selected = Some(at);
                Folding::Moved
            }
            None => Folding::Nothing,
        }
    }

    /// Opens or closes `item`'s fold, and keeps it the selected row.
    pub(super) fn flip(&mut self, item: Item) {
        match item {
            Item::RecentFold => self.recent_open = !self.recent_open,
            Item::Pack(at) => {
                if !self.open.remove(&at) {
                    self.open.insert(at);
                }
            }
            Item::Generator(_)
            | Item::OwnPacks
            | Item::Heading(_)
            | Item::Value { .. }
            | Item::Recent { .. }
            | Item::Restart(_) => {
                return;
            }
        }
        self.filter();
        self.selected = self
            .visible
            .iter()
            .position(|&at| at == item)
            .or_else(|| self.first_enabled());
    }

    /// Whether `item` folds, and if so whether it is open. Nothing folds while
    /// a query is typed.
    pub(super) fn fold_of(&self, item: Item) -> Option<bool> {
        if !self.in_tree() {
            return None;
        }
        match item {
            Item::RecentFold => Some(self.recent_open),
            Item::Pack(at) if self.foldable(at) => Some(self.open.contains(&at)),
            _ => None,
        }
    }

    /// A pack folds when it loads and has values to show.
    pub(super) fn foldable(&self, at: usize) -> bool {
        self.packs[at].enabled && !self.packs[at].values.is_empty()
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use crate::picker::RowKind;
    use crate::picker::test_support::{of_kind, selected_row, shipped};

    /// Point 4 and 5: opened, a pack lists its values under it, each saying
    /// what it types in the palette's own preview - and folds back.
    #[test]
    fn an_opened_pack_lists_its_values_with_what_each_types_and_folds_back() {
        let mut picker = shipped(Some("whitespace"));
        let whitespace = picker.selected().expect("the pack in use is selected");
        assert_eq!(picker.unfold(), Folding::Reshaped);
        let rows = picker.rows();
        assert_eq!(rows[whitespace].fold, Some(true));
        assert_eq!(
            picker.selected(),
            Some(whitespace),
            "the pack stays selected"
        );
        let values = of_kind(&picker, RowKind::Value);
        assert_eq!(values.len(), 12);
        assert!(
            values
                .iter()
                .all(|row| row.child && row.tree && row.aside.is_none())
        );
        let zero_width = values
            .iter()
            .find(|row| row.title == "Three zero-width spaces")
            .expect("a shipped value");
        assert_eq!(
            zero_width.detail, "ab\u{2423}\u{2423}\u{2423}cd",
            "the invisible characters as the palette's marker"
        );

        // The right arrow again steps into the open fold.
        assert_eq!(picker.unfold(), Folding::Moved);
        assert_eq!(
            selected_row(&picker).kind,
            RowKind::Restart,
            "the pack in use opens with the way back to its start"
        );
        // Left from inside goes back to the pack, and left again folds it.
        assert_eq!(picker.fold(), Folding::Moved);
        assert_eq!(picker.selected(), Some(whitespace));
        assert_eq!(picker.fold(), Folding::Reshaped);
        assert!(of_kind(&picker, RowKind::Value).is_empty());
        assert_eq!(
            picker.fold(),
            Folding::Nothing,
            "a closed pack folds no further"
        );

        // A generated value says its recipe, never a hundred letters (D67).
        let mut picker = shipped(None);
        let at = picker
            .rows()
            .iter()
            .position(|row| row.title == "Length bombs")
            .expect("a shipped pack");
        assert_eq!(picker.toggle(at), Folding::Reshaped);
        let len_255 = of_kind(&picker, RowKind::Value)
            .into_iter()
            .find(|row| row.title == "255 characters")
            .expect("a shipped value");
        assert_eq!(len_255.detail, "255 \u{D7} \"a\"");
        assert_eq!(
            picker.selected(),
            Some(at),
            "the clicked mark selects its pack"
        );
    }
}
