//! Which rows stand in the list, and in what order: the tree of packs with
//! nothing typed, what a query finds otherwise.
//!
//! # What the list is made of - a tree of packs (the owner's points 4 to 6)
//!
//! With nothing typed the list is a TREE: every pack, with its name and the
//! whole of what it is for, and every one FOLDED - its values stand under it
//! only once the tester opens it. Above the packs, a fold of the values the
//! tester sent or chose last in other packs (`UX-GUI-016`), folded as well.
//! Until 2026-10-07 the window opened with the values of the pack in use
//! spread out and the next one selected (UX2), and the packs - what the window
//! is opened for most - stood a dozen rows down with their descriptions cut
//! off. The owner asked for the values folded "by design" and for the
//! descriptions to be readable. So the window opens on the pack in use, where
//! Enter only closes, and a pack row carries no id and no count: the name, and
//! the description in full.
//!
//! Each value row says what the value types, in the palette's own preview
//! (`i18n::preview_line`, one function for both) - `Kowalski␣`, `255 × "a"` -
//! where until then it said which pack and which position (the owner's point
//! 5: "what does it do, like the main window shows what goes in"). A value
//! listed away from its pack - used last, or found - names its pack beside it.
//! Under its pack, a value that is a half of a pair says which beside its
//! name, in the palette's words (`pair 1 of 2`, `D134`).
//!
//! With a query, the values that match come first, from every pack, then the
//! packs that match: a flat list, where folds do not apply - a search that
//! hid what it found inside a closed pack would be no search.
//!
//! The pack in use, opened, starts with `Start the pack again`, under the action's own
//! name and with its shortcut at the end (`UX-GUI-007`): it makes the first
//! value the next one, as the shortcut does (`Sequence::restart` and
//! `set_next(1)` reach one position).
//!
//! First under the heading of the packs stands the row that adds the
//! tester's own (`own_packs.rs`).
//!
//! Every entry `list_packs` returns is a pack row, including a pack that is
//! present and refused, and one whose file would not open. Those two stay in
//! the list, faded, not choosable and not foldable: a pack that vanished from a
//! list cannot be asked about (untouchable rule 1). A heading is never chosen
//! either. A pack counts as offensive when the pack says so OR any one of its
//! values does, because a tester choosing a pack is about to send every value
//! in it.

use crate::i18n::{self, PacksLabel};
use nkb_core::boundary::Generator;

use super::PackPicker;
use super::choices::Empty;
use super::generators::Place;
use super::haystack::words_of;
use super::own_packs;

/// What a row of the list is, by index into the packs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Item {
    /// The row that opens the window of a generator (`D178`), above the packs.
    Generator(Generator),
    /// The row that opens the window the tester's own packs are added in,
    /// first among the packs.
    OwnPacks,
    Heading(Section),
    /// The fold of the values chosen last.
    RecentFold,
    Pack(usize),
    /// A value under its open pack, or found by a query.
    Value {
        pack: usize,
        value: usize,
    },
    /// A value under the open fold of the values chosen last - the same value
    /// may stand under its own open pack too, so it is a row of its own kind.
    Recent {
        pack: usize,
        value: usize,
    },
    /// Start this pack - the one in use - from its first value.
    Restart(usize),
}

/// Which section a heading opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Section {
    /// The rows that make values rather than read them from a pack (the
    /// owner's point 4, 2026-11-16): set apart from the packs by a heading of
    /// their own, wherever they stand.
    Generators,
    /// The values a query found.
    Found,
    /// The packs.
    Packs,
}

impl PackPicker {
    /// Lists again what the query lets through: the tree of packs while nothing
    /// is typed, what the words find otherwise - and the rows of the generators
    /// before or after either.
    pub(super) fn filter(&mut self) {
        let words = words_of(self.query.as_str());
        // Not over a catalogue that could not be read or holds nothing: the
        // list then says so in place of its rows, and one row would hide it.
        let standing = |wanted: Place| {
            let items = Generator::ALL
                .into_iter()
                .filter(|&generator| {
                    self.empty.is_none()
                        && self
                            .generators
                            .place(generator, self.query.as_str(), &words)
                            == Some(wanted)
                })
                .map(Item::Generator)
                .collect();
            under(Section::Generators, items)
        };
        let mut visible = standing(Place::First);
        visible.extend(if words.is_empty() {
            self.tree()
        } else {
            self.found(&words)
        });
        visible.extend(standing(Place::Last));
        self.visible = visible;
    }

    /// The tree: the fold of the values used last, then every pack, each open
    /// fold with what stands under it.
    fn tree(&self) -> Vec<Item> {
        let mut listed = Vec::new();
        let recent = self.recent_items();
        if !recent.is_empty() {
            listed.push(Item::RecentFold);
            if self.recent_open {
                listed.extend(recent);
            }
        }
        if !self.packs.is_empty() {
            listed.push(Item::Heading(Section::Packs));
            listed.push(Item::OwnPacks);
        }
        let in_use = self.in_use_index();
        for (at, pack) in self.packs.iter().enumerate() {
            listed.push(Item::Pack(at));
            if self.open.contains(&at) && self.foldable(at) {
                if in_use == Some(at) {
                    listed.push(Item::Restart(at));
                }
                listed.extend((0..pack.values.len()).map(|value| Item::Value { pack: at, value }));
            }
        }
        listed
    }

    /// What the words find: the values from every pack, then the packs, then
    /// the row that adds the tester's own.
    fn found(&self, words: &[String]) -> Vec<Item> {
        let mut values = Vec::new();
        let mut packs = Vec::new();
        for (at, pack) in self.packs.iter().enumerate() {
            for (value, choice) in pack.values.iter().enumerate() {
                if choice.haystack.matches(words) {
                    values.push(Item::Value { pack: at, value });
                }
            }
            if pack.haystack.matches(words) {
                packs.push(Item::Pack(at));
            }
        }
        if self.empty.is_none() && own_packs::found_by(words) {
            packs.push(Item::OwnPacks);
        }
        let mut listed = under(Section::Found, values);
        listed.extend(under(Section::Packs, packs));
        listed
    }

    /// The recent values as rows: each that the catalogue still has, in a pack
    /// that loads, in the order chosen. The pack in use is no exception
    /// (`D106`): a value of it stands here and under its open pack, two rows
    /// that choose the same value.
    pub(super) fn recent_items(&self) -> Vec<Item> {
        self.recent
            .iter()
            .filter_map(|key| {
                let pack = self
                    .packs
                    .iter()
                    .position(|pack| pack.enabled && pack.id == key.pack)?;
                let value = self.packs[pack]
                    .values
                    .iter()
                    .position(|value| value.id == key.value)?;
                Some(Item::Recent { pack, value })
            })
            .collect()
    }

    /// Whether the list is the tree - nothing typed.
    pub(super) fn in_tree(&self) -> bool {
        self.query.as_str().trim().is_empty()
    }

    /// How many values and packs the catalogue holds - and, while a query
    /// hides some, how many of them it shows. With nothing typed the values
    /// are folded, so the count is the catalogue's, not the rows'.
    #[must_use]
    pub fn summary(&self) -> String {
        let all_values = self.packs.iter().map(|pack| pack.values.len()).sum();
        if self.in_tree() {
            return i18n::packs_summary(all_values, self.packs.len());
        }
        let values = self
            .visible
            .iter()
            .filter(|item| matches!(item, Item::Value { .. }))
            .count();
        let packs = self
            .visible
            .iter()
            .filter(|item| matches!(item, Item::Pack(_)))
            .count();
        i18n::packs_summary_filtered(values, all_values, packs, self.packs.len())
    }

    /// What the list says when it has no rows. Empty while it has some.
    #[must_use]
    pub fn empty_text(&self) -> String {
        match self.empty {
            Some(Empty::Unavailable) => i18n::packs_label(PacksLabel::ListUnavailable).to_owned(),
            Some(Empty::NoPacks) => i18n::packs_label(PacksLabel::NoPacks).to_owned(),
            None if self.visible.is_empty() => i18n::no_match(self.query.as_str()),
            None => String::new(),
        }
    }
}

/// `items` under their heading, and no heading over nothing.
fn under(section: Section, mut items: Vec<Item>) -> Vec<Item> {
    if !items.is_empty() {
        items.insert(0, Item::Heading(section));
    }
    items
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use crate::picker::test_support::{
        TODAY, key, listing, mixed, of_kind, recent_key, selected_row, shipped, type_in, value_id,
    };
    use crate::picker::{Badge, Chosen, Folding, RowKind};
    use nkb_app::ports::SourceError;

    #[test]
    fn a_value_is_found_by_its_own_name_in_any_pack() {
        // The owner's case: PESEL is a value of `locale-pl`, whose name, tags
        // and description never say "pesel".
        let mut picker = shipped(Some("whitespace"));
        type_in(&mut picker, "pesel");
        let rows = picker.rows();
        assert_eq!(rows[0].title, "Values");
        assert!(
            rows.iter()
                .all(|row| !row.tree && !row.child && row.fold.is_none())
        );
        let values = of_kind(&picker, RowKind::Value);
        assert!(!values.is_empty(), "PESEL is found");
        assert!(
            values.iter().all(|row| row.title.contains("PESEL")),
            "{values:?}"
        );
        assert!(
            values
                .iter()
                .all(|row| row.aside.as_deref() == Some("Polish locale")),
            "the row says which pack: {values:?}"
        );
        assert!(of_kind(&picker, RowKind::Pack).is_empty());
        let Chosen::Value { pack, value } = picker.chosen() else {
            panic!("the first value found is selected: {:?}", picker.chosen());
        };
        assert_eq!(pack, "locale-pl");
        assert!(value.starts_with("pesel"), "{value}");
        // Folding keys do nothing in a search.
        assert_eq!(picker.unfold(), Folding::Nothing);
        assert_eq!(picker.fold(), Folding::Nothing);
    }

    /// `D134`: a value is found by the name or the id of a pair it is a half
    /// of, and its row says so - the names of the pairs of `look-alike-pairs`
    /// say "against", and no value of theirs does.
    #[test]
    fn a_value_is_found_by_its_pair_and_says_so() {
        for query in ["composed against", "nfc-vs-nfd"] {
            let mut picker = shipped(None);
            type_in(&mut picker, query);
            let values = of_kind(&picker, RowKind::Value);
            let titles: Vec<&str> = values.iter().map(|row| row.title.as_str()).collect();
            assert_eq!(
                titles,
                ["Accented word, composed", "Accented word, decomposed"],
                "{query}"
            );
            assert!(
                values
                    .iter()
                    .all(|row| row.aside.as_deref() == Some("Look-alike pairs - in its pair")),
                "{query}: {values:?}"
            );
        }
    }

    #[test]
    fn words_must_all_match_and_case_is_not_minded() {
        let mut picker = shipped(Some("whitespace"));
        type_in(&mut picker, "UNICODE");
        assert!(
            picker
                .rows()
                .iter()
                .any(|row| row.title.contains("Unicode"))
        );
        let narrowed = picker.rows().len();
        type_in(&mut picker, " zzz");
        assert!(picker.rows().is_empty(), "every word must match");
        assert_eq!(picker.summary(), "values: 0 of 384, packs: 0 of 30");
        assert_eq!(
            picker.empty_text(),
            "Nothing matches \"UNICODE zzz\". Press Backspace to widen the search."
        );
        assert_eq!(picker.chosen(), Chosen::Nothing);
        for _ in 0..4 {
            picker.press(key("\u{8}"));
        }
        assert_eq!(picker.rows().len(), narrowed, "Backspace widens again");
    }

    /// `UX-GUI-016` and the owner's choices of 2026-10-07 and 2026-10-10: the
    /// values chosen last stand in a fold above the packs, closed, with how
    /// many it holds - from every pack, the one in use too. Enter or a click
    /// opens it, and each value there names its pack.
    #[test]
    fn the_values_chosen_last_stand_in_a_closed_fold_on_top() {
        let next = value_id("whitespace", 3);
        let mut picker = PackPicker::new(Ok(listing()), TODAY, Some("whitespace"), Some(&next))
            .with_recent(&[
                recent_key("locale-pl", "pesel-valid"),
                recent_key("whitespace", "trailing-space"),
                recent_key("unicode-text", &value_id("unicode-text", 2)),
            ]);
        let rows = picker.rows();
        assert_eq!(rows[4].kind, RowKind::Fold);
        assert_eq!(
            rows[4].title, "Recent (3)",
            "a value of the pack in use is here too"
        );
        assert_eq!(rows[4].fold, Some(false));
        assert_eq!(
            rows[5].title, "Packs",
            "closed: nothing between it and the packs"
        );
        assert_eq!(
            selected_row(&picker).title,
            "Whitespace",
            "the window still opens on the pack in use"
        );

        assert_eq!(
            picker.click(4),
            Chosen::Folded,
            "a click on the fold opens it"
        );
        let rows = picker.rows();
        assert_eq!(rows[4].fold, Some(true));
        assert_eq!(rows[5].title, "PESEL with a valid checksum");
        assert_eq!(rows[5].aside.as_deref(), Some("Polish locale"));
        assert!(rows[5].child);
        assert_eq!(rows[6].title, "Trailing space");
        assert_eq!(rows[6].aside.as_deref(), Some("Whitespace"));
        assert_eq!(rows[6].badge, None, "value one, and value three is next");
        assert_eq!(rows[7].aside.as_deref(), Some("Unicode and text"));
        assert_eq!(
            picker.click(5),
            Chosen::Value {
                pack: String::from("locale-pl"),
                value: String::from("pesel-valid")
            },
            "a recent value is chosen like any other"
        );
        // Left from a recent value steps out to its fold, Enter folds it.
        assert_eq!(picker.fold(), Folding::Moved);
        assert_eq!(picker.selected(), Some(4));
        assert_eq!(picker.enter(), Chosen::Folded);
        assert_eq!(picker.rows()[5].title, "Packs");

        // A recent value that is the next one wears the pill, as it does
        // under its own pack.
        let first = value_id("whitespace", 1);
        let mut on_first = PackPicker::new(Ok(listing()), TODAY, Some("whitespace"), Some(&first))
            .with_recent(&[recent_key("whitespace", &first)]);
        on_first.click(4);
        assert_eq!(
            on_first.rows()[5].badge,
            Some(Badge {
                text: String::from("next"),
                risky: false,
                current: true
            })
        );

        // The same value may stand under its own opened pack too - two rows,
        // each choosing it.
        let mut both =
            shipped(Some("whitespace")).with_recent(&[recent_key("locale-pl", "pesel-valid")]);
        both.click(4);
        let locale = both
            .rows()
            .iter()
            .position(|row| row.title == "Polish locale")
            .expect("a shipped pack");
        both.toggle(locale);
        let pesel: Vec<usize> = both
            .rows()
            .iter()
            .enumerate()
            .filter(|(_, row)| row.title == "PESEL with a valid checksum")
            .map(|(at, _)| at)
            .collect();
        assert_eq!(pesel.len(), 2);
        for at in pesel {
            assert_eq!(
                both.click(at),
                Chosen::Value {
                    pack: String::from("locale-pl"),
                    value: String::from("pesel-valid")
                }
            );
        }
    }

    /// A remembered value the catalogue no longer has, or whose pack does not
    /// load, is not listed - and with nothing to list there is no fold.
    #[test]
    fn a_recent_value_that_cannot_be_chosen_is_not_listed() {
        let gone = [
            recent_key("whitespace", "no-such-value"),
            recent_key("no-such-pack", "a"),
            recent_key("broken", "a"),
            recent_key("whitespace", "trailing-space"),
        ];
        let picker = mixed().with_recent(&gone);
        assert_eq!(
            picker.rows()[4].title,
            "Recent (1)",
            "the one value the catalogue still has"
        );

        let picker = mixed().with_recent(&gone[..3]);
        assert_eq!(picker.rows()[4].title, "Packs", "no fold over nothing");
    }

    /// A query searches the whole catalogue, so the fold is gone while one is
    /// typed, and back when it is erased - as it was left.
    #[test]
    fn a_query_hides_the_recent_values_and_erasing_it_brings_the_tree_back() {
        let mut picker =
            shipped(Some("whitespace")).with_recent(&[recent_key("locale-pl", "pesel-valid")]);
        picker.click(4);
        type_in(&mut picker, "p");
        assert!(picker.rows().iter().all(|row| row.kind != RowKind::Fold));
        picker.press(key("\u{8}"));
        assert_eq!(
            picker.rows()[4].fold,
            Some(true),
            "the fold as the tester left it"
        );
    }

    #[test]
    fn a_catalogue_that_cannot_be_read_says_so_and_offers_nothing() {
        let mut picker = PackPicker::new(
            Err(SourceError::Unreadable),
            TODAY,
            Some("whitespace"),
            None,
        );
        assert!(picker.rows().is_empty());
        assert_eq!(picker.selected(), None);
        assert_eq!(picker.chosen(), Chosen::Nothing);
        assert_eq!(picker.enter(), Chosen::Nothing);
        assert_eq!(picker.unfold(), Folding::Nothing);
        assert_eq!(picker.fold(), Folding::Nothing);
        assert!(
            picker
                .empty_text()
                .starts_with("The pack list could not be read")
        );
    }
}
