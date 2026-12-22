//! Where the list stands - what is typed, which folds are open and which row
//! is selected - as data, so a picker built again over the same packs stands
//! in the same place.
//!
//! The browser extension's panel keeps it between two key presses: its module
//! holds no picker from one call to the next, as it holds no sequence
//! (`D209`). The palette's window holds its picker for as long as it is open
//! and never asks for this.

use super::PackPicker;
use crate::query::Query;

/// Where a [`PackPicker`] stands.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stance {
    /// The query as typed.
    pub query: String,
    /// The packs whose values stand under them, by identifier: a position
    /// would name another pack in a catalogue that changed between two presses.
    pub open: Vec<String>,
    /// Whether the fold of the values used last is open.
    pub recent_open: bool,
    /// The selected row's position in [`PackPicker::rows`]. `None` for a
    /// window not opened yet, which opens where [`PackPicker::new`] does.
    pub selected: Option<usize>,
}

impl PackPicker {
    /// Where this picker stands now.
    #[must_use]
    pub fn stance(&self) -> Stance {
        Stance {
            query: self.query.as_str().to_owned(),
            open: self
                .open
                .iter()
                .map(|&at| self.packs[at].id.clone())
                .collect(),
            recent_open: self.recent_open,
            selected: self.selected,
        }
    }

    /// The same picker standing where `stance` says: its query typed, its folds
    /// open and its row selected. A pack the catalogue no longer holds stays
    /// closed, and a row that is gone or cannot be chosen gives way to the
    /// first that can - a selection the list cannot show would choose nothing.
    #[must_use]
    pub fn at(mut self, stance: &Stance) -> Self {
        self.query = Query::typed(&stance.query);
        self.open = stance
            .open
            .iter()
            .filter_map(|id| self.packs.iter().position(|pack| &pack.id == id))
            .collect();
        self.recent_open = stance.recent_open;
        self.filter();
        match stance.selected {
            Some(at) if at < self.visible.len() && self.enabled_at(at) => {
                self.selected = Some(at);
            }
            Some(_) => self.selected = self.first_enabled(),
            None => self.select_on_opening(),
        }
        self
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
    use crate::picker::test_support::{TODAY, listing, shipped, type_in};

    /// The picker as the panel builds it on every press: anew, then at the
    /// stance the last press left.
    fn again(in_use: Option<&str>, stance: &Stance) -> PackPicker {
        PackPicker::new(Ok(listing()), TODAY, in_use, None).at(stance)
    }

    fn same_place(built: &PackPicker, kept: &PackPicker) {
        assert_eq!(built.rows(), kept.rows());
        assert_eq!(built.selected(), kept.selected());
        assert_eq!(built.query(), kept.query());
        assert_eq!(built.stance(), kept.stance());
    }

    #[test]
    fn a_picker_built_again_at_its_stance_stands_where_it_stood() {
        // In the tree: the pack in use opened and two rows down into it.
        let mut kept = shipped(Some("whitespace"));
        kept.unfold();
        kept.next();
        kept.next();
        same_place(&again(Some("whitespace"), &kept.stance()), &kept);

        // With a query: the list it finds and a row further down.
        let mut kept = shipped(Some("whitespace"));
        type_in(&mut kept, "zero");
        kept.next();
        assert!(!kept.stance().query.is_empty());
        same_place(&again(Some("whitespace"), &kept.stance()), &kept);
    }

    #[test]
    fn a_stance_that_no_longer_fits_the_list_opens_what_it_can() {
        // A window not opened yet opens where a new picker does.
        let fresh = shipped(Some("unicode-text"));
        same_place(&again(Some("unicode-text"), &Stance::default()), &fresh);

        // A pack gone from the catalogue stays closed, and a row past the end
        // gives way to the first that can be chosen.
        let stance = Stance {
            open: vec!["no-such-pack".to_owned()],
            selected: Some(10_000),
            ..Stance::default()
        };
        let built = again(Some("unicode-text"), &stance);
        assert!(built.stance().open.is_empty());
        let at = built.selected().expect("a row is selected");
        assert!(built.rows()[at].enabled);
    }
}
