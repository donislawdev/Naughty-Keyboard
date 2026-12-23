//! The rows of the list as the window draws them: finished strings and facts.

use crate::i18n::{self, PacksLabel};
use nkb_core::hotkeys::HotkeyAction;

use super::PackPicker;
use super::choices::{PackChoice, ValueChoice};
use super::haystack::words_of;
use super::listed::{Item, Section};
use super::own_packs;

/// The pill at the end of a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Badge {
    pub text: String,
    /// A fact, not a colour: which colour a risk wears is the dictionary's
    /// business (document 13 section 2.1).
    pub risky: bool,
    /// It names where the tester stands - the value the next press sends.
    pub current: bool,
}

/// What a row is, for the window to draw it the right way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RowKind {
    #[default]
    Heading,
    /// The fold of the values used last - a heading that opens and closes.
    Fold,
    Pack,
    Value,
    /// The row that starts the pack in use again.
    Restart,
    /// The row that opens the window of a generator: one line, with what it
    /// is for at the end where a value has what it types.
    Generator,
    /// The row that opens the window the tester's own packs are added in.
    OwnPacks,
}

/// A row as the window draws it: finished strings and facts, no toolkit type.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Row {
    pub kind: RowKind,
    pub title: String,
    /// The second line: what a pack is for, or what a value types.
    pub detail: String,
    /// Beside the row, in the muted role: the pack of a value listed away
    /// from it, and where a query found a row in a part it does not show.
    pub aside: Option<String>,
    pub badge: Option<Badge>,
    /// The pack the palette holds now.
    pub current: bool,
    pub enabled: bool,
    /// The key combination at the end of the row - the restart row's own
    /// shortcut. `None` for every other row.
    pub key: Option<String>,
    /// `Some(open)` for a row that folds what stands under it.
    pub fold: Option<bool>,
    /// The row stands in the tree - nothing is typed - so it keeps the column
    /// of the fold marks, mark or not.
    pub tree: bool,
    /// The row stands under another one in the tree.
    pub child: bool,
}

impl PackPicker {
    /// The rows the query lets through.
    #[must_use]
    pub fn rows(&self) -> Vec<Row> {
        let words = words_of(self.query.as_str());
        self.visible
            .iter()
            .map(|&item| self.row_of(item, &words))
            .collect()
    }

    /// Row `item` as drawn, `words` being the query's.
    fn row_of(&self, item: Item, words: &[String]) -> Row {
        let tree = words.is_empty();
        let row = match item {
            Item::Generator(generator) => self.generators.row(generator, self.query.as_str()),
            Item::OwnPacks => own_packs::row(),
            Item::Heading(section) => heading_row(section),
            Item::RecentFold => self.recent_fold_row(),
            Item::Pack(at) => self.pack_row(at, words),
            Item::Value { pack, value } => {
                let owner = &self.packs[pack];
                let choice = &owner.values[value];
                // Under its own pack in the tree the pack goes without
                // saying, and which half of a pair it is does not
                // (`D134`). Found, the pack is named, with where the
                // query hit.
                let aside = if tree {
                    i18n::pair_halves(&choice.halves)
                } else {
                    Some(i18n::value_aside(
                        &owner.title,
                        &choice.haystack.places(words),
                    ))
                };
                self.value_row(owner, choice, aside, tree)
            }
            Item::Recent { pack, value } => {
                let owner = &self.packs[pack];
                let aside = Some(i18n::value_aside(&owner.title, &[]));
                self.value_row(owner, &owner.values[value], aside, true)
            }
            Item::Restart(_) => self.restart_row(),
        };
        Row { tree, ..row }
    }

    fn recent_fold_row(&self) -> Row {
        Row {
            kind: RowKind::Fold,
            title: i18n::recent_heading(self.recent_items().len()),
            enabled: true,
            fold: Some(self.recent_open),
            ..Row::default()
        }
    }

    fn pack_row(&self, at: usize, words: &[String]) -> Row {
        let choice = &self.packs[at];
        Row {
            kind: RowKind::Pack,
            title: choice.title.clone(),
            detail: choice.detail.clone(),
            aside: if choice.enabled {
                i18n::found_in(&choice.haystack.places(words))
            } else {
                None
            },
            badge: choice.badge.clone(),
            current: self.in_use.as_deref() == Some(choice.id.as_str()),
            enabled: choice.enabled,
            fold: self.fold_of(Item::Pack(at)),
            ..Row::default()
        }
    }

    /// Value `choice` of `owner`, wherever it is listed. The pill that says
    /// "next" stands on a recent value too: the pack in use has its values
    /// there as well (`D106`).
    fn value_row(
        &self,
        owner: &PackChoice,
        choice: &ValueChoice,
        aside: Option<String>,
        child: bool,
    ) -> Row {
        Row {
            kind: RowKind::Value,
            title: choice.name.clone(),
            detail: choice.preview.clone(),
            aside,
            badge: value_badge(choice, self.is_next(owner, choice)),
            enabled: true,
            child,
            ..Row::default()
        }
    }

    /// The action's own name and its shortcut, the words the hint bar gives
    /// them, so the row and the bar teach one thing.
    fn restart_row(&self) -> Row {
        Row {
            kind: RowKind::Restart,
            title: i18n::action_name(HotkeyAction::RestartPack).to_owned(),
            enabled: true,
            key: self.restart_key.clone(),
            child: true,
            ..Row::default()
        }
    }

    /// Whether `choice` of `owner` is the value the next press sends.
    fn is_next(&self, owner: &PackChoice, choice: &ValueChoice) -> bool {
        self.in_use.as_deref() == Some(owner.id.as_str())
            && self.next.as_deref() == Some(choice.id.as_str())
    }
}

fn heading_row(section: Section) -> Row {
    Row {
        kind: RowKind::Heading,
        title: i18n::packs_label(match section {
            Section::Generators => PacksLabel::Generators,
            Section::Found => PacksLabel::FoundValues,
            Section::Packs => PacksLabel::PacksSection,
        })
        .to_owned(),
        ..Row::default()
    }
}

/// The one pill of a value row: "next" over "offensive" - the palette's next
/// band already marks the risk of the next value.
fn value_badge(choice: &ValueChoice, is_next: bool) -> Option<Badge> {
    if is_next {
        Some(Badge {
            text: i18n::packs_label(PacksLabel::Next).to_owned(),
            risky: false,
            current: true,
        })
    } else if choice.offensive {
        Some(Badge {
            text: i18n::packs_label(PacksLabel::Offensive).to_owned(),
            risky: true,
            current: false,
        })
    } else {
        None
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
    use crate::i18n::preview_line;
    use crate::picker::Folding;
    use crate::picker::test_support::{TODAY, listing, of_kind, shipped, value_id};
    use nkb_app::browse_packs::PackEntry;
    use nkb_core::pack::Risk;
    use nkb_core::preview::preview_of;

    /// Point 6: a pack row is its name and the whole of what it is for -
    /// no id and no count before the description to push it out of sight.
    #[test]
    fn a_pack_row_says_what_the_pack_is_for_and_nothing_before_it() {
        let picker = shipped(None);
        let listing = listing();
        for (entry, row) in listing.entries.iter().zip(of_kind(&picker, RowKind::Pack)) {
            let PackEntry::Loaded { pack, .. } = entry else {
                continue;
            };
            assert_eq!(row.title, pack.name);
            assert_eq!(row.detail, pack.description);
            assert_eq!(row.aside, None, "{}", pack.id);
        }
    }

    /// The previews are the palette's own - one function for both, so the
    /// window and the palette cannot tell two stories about one value.
    #[test]
    fn every_value_previews_as_the_palette_previews_it() {
        let mut picker = shipped(None);
        let packs: Vec<usize> = picker
            .rows()
            .iter()
            .enumerate()
            .filter(|(_, row)| row.fold.is_some())
            .map(|(at, _)| at)
            .collect();
        // Opened from the last up, so the positions above stay where they are.
        for at in packs.into_iter().rev() {
            picker.toggle(at);
        }
        let shown: Vec<String> = of_kind(&picker, RowKind::Value)
            .into_iter()
            .map(|row| row.detail)
            .collect();
        let expected: Vec<String> = listing()
            .entries
            .iter()
            .filter_map(|entry| match entry {
                PackEntry::Loaded { pack, .. } => Some(pack.values.clone()),
                _ => None,
            })
            .flatten()
            .map(|value| preview_line(&preview_of(&value.definition.on(TODAY))).0)
            .collect();
        assert_eq!(shown.len(), 384);
        assert_eq!(shown, expected);
    }

    /// `D134`: under its pack a value that is a half of a pair says which, in
    /// the palette's words, and a value in no pair says nothing.
    #[test]
    fn a_value_under_its_pack_says_which_half_of_a_pair_it_is() {
        let mut picker = shipped(None);
        let at = picker
            .rows()
            .iter()
            .position(|row| row.title == "Look-alike pairs")
            .expect("a shipped pack");
        assert_eq!(picker.toggle(at), Folding::Reshaped);
        let values = of_kind(&picker, RowKind::Value);
        let aside = |title: &str| {
            values
                .iter()
                .find(|row| row.title == title)
                .unwrap_or_else(|| panic!("a shipped value: {title}"))
                .aside
                .clone()
        };
        assert_eq!(aside("Word with a Latin o").as_deref(), Some("pair 1 of 2"));
        assert_eq!(
            aside("Word with a Greek omicron").as_deref(),
            Some("pair 2 of 2")
        );
        assert_eq!(aside("Letter O and digit zero"), None, "in no pair");
        assert_eq!(
            values.iter().filter(|row| row.aside.is_some()).count(),
            10,
            "five pairs, two halves each: {values:?}"
        );
    }

    #[test]
    fn a_pack_is_offensive_when_any_of_its_values_is() {
        let picker = shipped(None);
        let listing = listing();
        for (entry, row) in listing.entries.iter().zip(of_kind(&picker, RowKind::Pack)) {
            let PackEntry::Loaded { pack, .. } = entry else {
                continue;
            };
            let any = pack.risk == Risk::Offensive
                || pack
                    .values
                    .iter()
                    .any(|v| pack.risk_of(v) == Risk::Offensive);
            assert_eq!(row.badge.is_some(), any, "{}", pack.id);
        }
    }

    #[test]
    fn an_offensive_value_says_so_unless_it_is_the_next_one() {
        // The test marks one pack offensive itself, so it does not depend on
        // which shipped packs are offensive.
        let offensive_whitespace = || {
            let mut catalogue = listing();
            for entry in &mut catalogue.entries {
                if let PackEntry::Loaded { pack, .. } = entry
                    && pack.id == "whitespace"
                {
                    pack.risk = Risk::Offensive;
                }
            }
            catalogue
        };
        let pack = String::from("whitespace");
        let value = value_id("whitespace", 2);
        let mut picker = PackPicker::new(Ok(offensive_whitespace()), TODAY, Some(&pack), None);
        picker.unfold();
        let marked = of_kind(&picker, RowKind::Value)
            .into_iter()
            .filter(|row| row.badge.as_ref().is_some_and(|badge| badge.risky))
            .count();
        assert_eq!(
            marked, 12,
            "every value of an offensive pack in use is marked"
        );
        let mut picker =
            PackPicker::new(Ok(offensive_whitespace()), TODAY, Some(&pack), Some(&value));
        picker.unfold();
        let badge = of_kind(&picker, RowKind::Value)
            .into_iter()
            .find(|row| row.title == "Leading space")
            .and_then(|row| row.badge)
            .expect("the next value has a pill");
        assert!(
            badge.current && !badge.risky,
            "the next pill wins: {badge:?}"
        );
    }
}
