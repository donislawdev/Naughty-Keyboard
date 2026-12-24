//! Finding a value or a pack: the list, the query and the selected row, with no
//! window.
//!
//! # Why this is here, and not in a view or in `app`
//!
//! Not in a view: which rows match, which one is selected and what Enter does
//! are decisions, and a view holds layout and bindings only (GUI rules 11 and
//! 15). Here they are tested without a window.
//!
//! Here, beside the words its rows are made of (`i18n`), because two windows
//! draw what it decides: the palette's value window and the side panel of the
//! browser extension (`D209`). Neither can hold it for the other - the palette
//! is built on Slint, the panel's module for WebAssembly - and two pickers
//! would drift apart. Not in `app`: the command line lists packs (`nkb packs`)
//! but never searches them, and a row is worded, which `app` never is.
//!
//! # Where the parts stand
//!
//! This file holds the state, what is typed and which row is selected.
//! `choices.rs` makes the packs into what the list offers, `listed.rs` says
//! which rows stand in it and `haystack.rs` what a query is matched in.
//! `folds.rs` opens and closes, `choosing.rs` says what Enter comes to,
//! `rows.rs` words the rows, `generators.rs` holds the rows of the generators
//! and `stance.rs` the whole place as data. The tests of each stand beside it.

use std::collections::BTreeSet;

use nkb_app::browse_packs::Listing;
use nkb_app::ports::SourceError;
use nkb_core::boundary::FieldRule;
use nkb_core::calendar::Day;
use nkb_core::identity::ValueKey;

use crate::query::{KeyPress, Pressed, Query};

mod choices;
mod choosing;
mod folds;
mod generators;
mod haystack;
mod listed;
mod own_packs;
mod rows;
mod search;
mod stance;
#[cfg(test)]
mod test_support;

pub use choices::PackChoices;
use choices::{Empty, PackChoice};
pub use choosing::Chosen;
pub use folds::Folding;
use generators::GeneratorRows;
use listed::Item;
pub use rows::{Badge, Row, RowKind};
pub use search::{Search, search};
pub use stance::Stance;

/// The list, the query and the selected row.
#[derive(Debug, Clone)]
pub struct PackPicker {
    packs: Vec<PackChoice>,
    in_use: Option<String>,
    /// The identifier of the value the next press sends, in the pack in use.
    next: Option<String>,
    query: Query,
    /// The rows the query lets through, in order.
    visible: Vec<Item>,
    /// Position in `visible` of the selected row. Always a choosable one.
    selected: Option<usize>,
    empty: Option<Empty>,
    /// One line per reason a catalogue source was not read.
    notes: Vec<String>,
    /// The restart shortcut as the hint bar words it, for the restart row.
    restart_key: Option<String>,
    /// The values the tester used last, the most recent first.
    recent: Vec<ValueKey>,
    /// Whether the fold of the values used last is open.
    recent_open: bool,
    /// The packs whose values stand under them, by index.
    open: BTreeSet<usize>,
    /// The rows above the packs that open the generator window.
    generators: GeneratorRows,
}

impl PackPicker {
    /// The picker over what `list_packs` found, every fold closed, opening on
    /// the pack in use - or on the first pack that can be chosen.
    #[must_use]
    pub fn new(
        listing: Result<Listing, SourceError>,
        today: Day,
        in_use: Option<&str>,
        next: Option<&str>,
    ) -> Self {
        Self::over(PackChoices::of(listing, today), in_use, next)
    }

    /// The picker over packs made into choices already - on the thread that
    /// read them (`nkb-gui/src/packs/reading.rs`) - as [`PackPicker::new`] opens.
    #[must_use]
    pub fn over(choices: PackChoices, in_use: Option<&str>, next: Option<&str>) -> Self {
        let PackChoices { packs, empty } = choices;
        let mut picker = Self {
            packs,
            in_use: in_use.map(str::to_owned),
            next: next.map(str::to_owned),
            query: Query::default(),
            visible: Vec::new(),
            selected: None,
            empty,
            // The notes need the folders, which only the window knows
            // (`with_notes`, `D173`).
            notes: Vec::new(),
            restart_key: None,
            recent: Vec::new(),
            recent_open: false,
            open: BTreeSet::new(),
            generators: GeneratorRows::new(None),
        };
        picker.filter();
        picker.select_on_opening();
        picker
    }

    /// The same picker with the values the tester chose last in a fold above
    /// the packs, the most recent first (`UX-GUI-016`). Opening still selects
    /// the pack in use - the recent values are a way back, not where the
    /// tester is.
    #[must_use]
    pub fn with_recent(mut self, recent: &[ValueKey]) -> Self {
        recent.clone_into(&mut self.recent);
        self.filter();
        self.select_on_opening();
        self
    }

    /// The same picker while the palette walks the values made for a rule
    /// (`D178`): no pack is in use then, and the window opens on the row of
    /// the generator that made them, which names the rule.
    #[must_use]
    pub fn with_rule(mut self, made: Option<FieldRule>) -> Self {
        self.generators = GeneratorRows::new(made);
        self.filter();
        self.select_on_opening();
        self
    }

    /// Where the selection stands when the window opens: the pack in use,
    /// where Enter out of habit only closes - never on a value, where it would
    /// move the tester's place. While a rule is in use, the row of its
    /// generator - and otherwise never such a row, nor the one that adds the
    /// tester's own packs, while a pack can be chosen: the window is opened
    /// for a pack far more often than for either.
    fn select_on_opening(&mut self) {
        let in_use = self
            .generators
            .in_use()
            .and_then(|generator| self.position_of(Item::Generator(generator)));
        let first_pack = || {
            (0..self.visible.len()).find(|&at| {
                !matches!(self.visible[at], Item::Generator(_) | Item::OwnPacks)
                    && self.enabled_at(at)
            })
        };
        self.selected = in_use
            .or_else(|| self.position_of_in_use())
            .or_else(first_pack)
            .or_else(|| self.first_enabled());
    }

    /// The same picker, with the notes under its list - made by the window,
    /// which knows the folders the catalogue was read from (`D173`).
    #[must_use]
    pub fn with_notes(mut self, notes: Vec<String>) -> Self {
        self.notes = notes;
        self
    }

    /// The same picker, its restart row ending in `key` - the restart
    /// shortcut of the table in effect, worded as the hint bar words it.
    #[must_use]
    pub fn with_restart_key(mut self, key: Option<String>) -> Self {
        self.restart_key = key;
        self
    }

    /// Applies one key press to the query and filters the list again when the
    /// query changed. The answer says whether the press was the query's.
    pub fn press(&mut self, press: KeyPress<'_>) -> Pressed {
        let pressed = self.query.press(press);
        if pressed == Pressed::Changed {
            self.requery();
        }
        pressed
    }

    /// The same picker with `query` typed already - what the tester typed
    /// while the window was still reading the packs (the urgent report's
    /// point 9). The list and the selection are what one press bringing the
    /// whole query would have made of them.
    #[must_use]
    pub fn with_query(mut self, query: Query) -> Self {
        if query != self.query {
            self.query = query;
            self.requery();
        }
        self
    }

    /// Filters the list again for a query that changed, and selects the row
    /// the change leads to.
    fn requery(&mut self) {
        let kept = self.selected_item();
        self.filter();
        // A number is most likely the limit from a specification: the first
        // generator that reads it is the row Enter takes, whatever else the
        // digits find (`D178`).
        let suggested = generators::suggested(self.query.as_str())
            .and_then(|generator| self.position_of(Item::Generator(generator)));
        self.selected = suggested
            .or_else(|| kept.and_then(|item| self.position_or_parent(item)))
            .or_else(|| self.first_enabled());
    }

    /// Moves the selection down, past rows that cannot be chosen. Stays on the
    /// last one rather than wrapping: a list that jumps to its top at the end
    /// loses a tester who pressed once too often.
    pub fn next(&mut self) {
        let from = self.selected.map_or(0, |at| at + 1);
        if let Some(found) = (from..self.visible.len()).find(|&at| self.enabled_at(at)) {
            self.selected = Some(found);
        }
    }

    /// Moves the selection up, the same way.
    pub fn previous(&mut self) {
        let Some(current) = self.selected else {
            self.selected = self.first_enabled();
            return;
        };
        if let Some(found) = (0..current).rev().find(|&at| self.enabled_at(at)) {
            self.selected = Some(found);
        }
    }

    /// The selected row's position in [`Self::rows`].
    #[must_use]
    pub const fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// The query as typed, for the line to draw.
    #[must_use]
    pub fn query(&self) -> &str {
        self.query.as_str()
    }

    /// What the window says under the list about the catalogue: a folder not
    /// read and why, files not named as packs, where own packs go.
    #[must_use]
    pub fn notes(&self) -> &[String] {
        &self.notes
    }

    /// Where `item` stands now, or - for a value folded away, in the tree -
    /// the row it stands under. A selection that survives the query being
    /// erased lands on the pack of the value it was on, not on the top.
    fn position_or_parent(&self, item: Item) -> Option<usize> {
        self.position_of(item).or_else(|| match item {
            Item::Value { pack, .. } | Item::Restart(pack) => self.position_of(Item::Pack(pack)),
            Item::Recent { .. } => self.position_of(Item::RecentFold),
            Item::Generator(_)
            | Item::OwnPacks
            | Item::Heading(_)
            | Item::RecentFold
            | Item::Pack(_) => None,
        })
    }

    fn position_of(&self, wanted: Item) -> Option<usize> {
        self.visible.iter().position(|&at| at == wanted)
    }

    fn enabled_at(&self, position: usize) -> bool {
        match self.visible[position] {
            Item::Heading(_) => false,
            Item::Pack(at) => self.packs[at].enabled,
            Item::Generator(_)
            | Item::OwnPacks
            | Item::RecentFold
            | Item::Value { .. }
            | Item::Recent { .. }
            | Item::Restart(_) => true,
        }
    }

    fn first_enabled(&self) -> Option<usize> {
        (0..self.visible.len()).find(|&at| self.enabled_at(at))
    }

    fn in_use_index(&self) -> Option<usize> {
        let in_use = self.in_use.as_deref()?;
        self.packs
            .iter()
            .position(|pack| pack.enabled && pack.id == in_use)
    }

    fn position_of_in_use(&self) -> Option<usize> {
        self.position_of(Item::Pack(self.in_use_index()?))
    }

    fn selected_item(&self) -> Option<Item> {
        self.selected.map(|at| self.visible[at])
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::test_support::{
        TODAY, key, listing, mixed, of_kind, selected_row, shipped, type_in, value_id,
    };
    use super::*;

    /// The owner's points 4 and 6: the packs, every one folded, each with what
    /// it is for - and the window on the pack in use, where Enter only closes.
    #[test]
    fn it_opens_on_the_pack_in_use_with_every_pack_folded() {
        let next = value_id("whitespace", 3);
        let picker = PackPicker::new(Ok(listing()), TODAY, Some("whitespace"), Some(&next));
        let rows = picker.rows();
        assert_eq!(rows[0].kind, RowKind::Heading);
        assert_eq!(rows[0].title, "Generators");
        for row in &rows[1..4] {
            assert_eq!(row.kind, RowKind::Generator, "a generator's row is gone");
        }
        assert_eq!(rows[4].kind, RowKind::Heading);
        assert_eq!(rows[4].title, "Packs");
        assert!(
            of_kind(&picker, RowKind::Value).is_empty(),
            "no value is spread out on opening"
        );
        let packs = of_kind(&picker, RowKind::Pack);
        assert_eq!(packs.len(), 30);
        assert!(
            packs
                .iter()
                .all(|row| row.fold == Some(false) && row.tree && !row.child),
            "every pack folds, and every one is closed: {packs:?}"
        );
        let selected = selected_row(&picker);
        assert_eq!(selected.title, "Whitespace");
        assert!(selected.current, "the selected row is the pack in use");
        assert_eq!(picker.chosen(), Chosen::InUse);
        assert_eq!(
            picker.summary(),
            "values: 384, packs: 30",
            "the catalogue's numbers, not the rows' - the values are folded"
        );
        assert_eq!(picker.empty_text(), "");
    }

    #[test]
    fn a_pack_not_in_the_list_starts_on_the_first_that_can_be_chosen() {
        let picker = shipped(Some("no-such-pack"));
        let rows = picker.rows();
        assert_eq!(rows[4].kind, RowKind::Heading, "only the packs section");
        assert_eq!(
            picker.selected(),
            Some(6),
            "the first pack, past its heading and the row that adds packs - not a row of the \
             generators above them"
        );
    }

    /// A value selected in a search lands on its pack when the query is erased
    /// and the value is folded away - not on the top of the list.
    #[test]
    fn erasing_the_query_keeps_the_selection_on_the_pack_of_the_value() {
        let mut picker = shipped(Some("whitespace"));
        type_in(&mut picker, "pesel");
        assert!(matches!(picker.chosen(), Chosen::Value { .. }));
        for _ in 0..5 {
            picker.press(key("\u{8}"));
        }
        assert_eq!(selected_row(&picker).title, "Polish locale");
    }

    #[test]
    fn the_selection_stays_on_its_row_while_the_query_still_shows_it() {
        let mut picker = shipped(Some("unicode-text"));
        type_in(&mut picker, "u");
        assert_eq!(picker.chosen(), Chosen::InUse, "unicode-text still matches");
        type_in(&mut picker, "nicode");
        assert_eq!(picker.chosen(), Chosen::InUse);
    }

    #[test]
    fn a_heading_is_never_selected_nor_clicked() {
        let mut picker = shipped(None);
        assert_eq!(
            picker.selected(),
            Some(6),
            "the first pack, under its heading and the row that adds packs"
        );
        assert_eq!(picker.click(4), Chosen::Nothing);
        assert_eq!(
            picker.selected(),
            Some(6),
            "a click on a heading moves nothing"
        );
        assert_eq!(
            picker.toggle(4),
            Folding::Nothing,
            "a heading does not fold"
        );
        picker.previous();
        assert_eq!(picker.selected(), Some(5), "the row that adds packs");
        picker.previous();
        assert_eq!(
            picker.selected(),
            Some(3),
            "the heading is skipped on the way to the row above it"
        );
        for _ in 0..3 {
            picker.previous();
        }
        assert_eq!(
            picker.selected(),
            Some(1),
            "the heading of the generators is skipped too, and there is no wrap"
        );
        picker.next();
        assert_eq!(picker.selected(), Some(2), "the next generator");
    }

    #[test]
    fn refused_and_unreadable_packs_stay_listed_and_are_skipped() {
        let mut picker = mixed();
        let rows = picker.rows();
        let titles: Vec<&str> = rows.iter().map(|row| row.title.as_str()).collect();
        assert_eq!(
            titles.len(),
            11,
            "the heading and three rows of the generators, a heading, the row that adds packs and five packs, \
             nothing vanished: {titles:?}"
        );
        assert_eq!((titles[7], titles[10]), ("broken", "gone"));
        assert!(!rows[7].enabled && !rows[10].enabled);
        assert_eq!(
            rows[7].fold, None,
            "a pack that does not load does not fold"
        );
        assert_eq!(rows[7].detail, "broken, does not load");
        assert_eq!(
            rows[7].badge,
            Some(Badge {
                text: String::from("problems: 3"),
                risky: true,
                current: false
            })
        );
        assert_eq!(rows[10].detail, "gone, cannot be read");
        assert_eq!(picker.toggle(7), Folding::Nothing);

        assert_eq!(picker.selected(), Some(6));
        picker.next();
        assert_eq!(picker.selected(), Some(8), "the refused row is skipped");
        picker.next();
        picker.next();
        assert_eq!(
            picker.selected(),
            Some(9),
            "the unreadable last row is skipped and the selection stays"
        );
        picker.previous();
        picker.previous();
        assert_eq!(picker.selected(), Some(6), "skipped on the way up too");
        picker.previous();
        assert_eq!(picker.selected(), Some(5), "the row that adds packs");
        for generator in [3, 2, 1, 1] {
            picker.previous();
            assert_eq!(
                picker.selected(),
                Some(generator),
                "the heading is skipped, and the first generator is the top"
            );
        }
    }

    #[test]
    fn the_notes_are_the_ones_the_window_gives_and_none_of_its_own() {
        // The notes need the folders, which only the window knows (`D173`):
        // the picker shows what it is given and makes up nothing.
        assert!(shipped(None).notes().is_empty());
        let given = vec![String::from("Put your own pack files in here.")];
        assert_eq!(shipped(None).with_notes(given.clone()).notes(), given);
    }
}
