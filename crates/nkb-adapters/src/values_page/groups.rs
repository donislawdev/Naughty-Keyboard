//! Which group of the list a pack stands in.
//!
//! By what a tester checks, not by the alphabet: with a hundred packs a person
//! opens the group and reads ten names. The table is the program's and not a
//! field of a pack - a pack from a folder stands in a group of its own, because
//! the person who made it looks for it there.
//!
//! A pack that comes with the program and is missing here is still listed, under
//! "Other packs", and the test below fails until it gets a group.

use nkb_app::ports::CatalogueSource;

use super::library::Stored;
use crate::i18n::{ValuesLabel, values_label};
use crate::side_list::{Icon, Shelf};

/// The packs the program carries, in the order of the list.
const GROUPS: [(ValuesLabel, Icon, &[&str]); 6] = [
    (
        ValuesLabel::People,
        Icon::Person,
        &[
            "names-identity",
            "usernames",
            "passwords",
            "emails-urls",
            "scunthorpe",
            "locale-pl",
        ],
    ),
    (
        ValuesLabel::Text,
        Icon::Text,
        &[
            "whitespace",
            "emoji-complex",
            "unicode-text",
            "look-alike-pairs",
            "case-folding",
            "digits-non-latin",
            "length-bombs",
            "pasted-from-word",
            "encoding-mojibake",
            "pseudolocalization",
            "sorting-order",
        ],
    ),
    (
        ValuesLabel::Numbers,
        Icon::Calendar,
        &[
            "numbers-extreme",
            "currency-separators",
            "range-pairs",
            "versions",
            "dates-impossible",
            "time-zones",
        ],
    ),
    (
        ValuesLabel::Files,
        Icon::File,
        &["filenames-paths", "export-breakers"],
    ),
    (
        ValuesLabel::Searching,
        Icon::Search,
        &["search-queries", "json-payloads", "magic-values"],
    ),
    (
        ValuesLabel::Security,
        Icon::Shield,
        &["injections", "log-forging"],
    ),
];

/// The groups over `packs`, after the packs used lately.
pub(super) fn shelves(packs: &[Stored], lately: Vec<usize>) -> Vec<Shelf> {
    let shelf = |label, icon, things| Shelf {
        name: values_label(label).to_owned(),
        icon,
        things,
    };
    let from = |source| {
        let of_source = |(at, pack): (usize, &Stored)| (pack.source == source).then_some(at);
        packs.iter().enumerate().filter_map(of_source).collect()
    };
    let carried = |id: &str| {
        packs
            .iter()
            .position(|pack| pack.id == id && pack.source == CatalogueSource::BuiltIn)
    };
    let mut shelves = vec![
        shelf(ValuesLabel::UsedLately, Icon::Recent, lately),
        shelf(
            ValuesLabel::YourPacks,
            Icon::Folder,
            from(CatalogueSource::Own),
        ),
        shelf(
            ValuesLabel::TeamPacks,
            Icon::Folder,
            from(CatalogueSource::Team),
        ),
    ];
    for (label, icon, ids) in GROUPS {
        shelves.push(shelf(
            label,
            icon,
            ids.iter().filter_map(|id| carried(id)).collect(),
        ));
    }
    let mut other: Vec<usize> = from(CatalogueSource::BuiltIn);
    other.retain(|&at| {
        !GROUPS
            .iter()
            .any(|(_, _, ids)| ids.contains(&packs[at].id.as_str()))
    });
    shelves.push(shelf(ValuesLabel::Other, Icon::Text, other));
    shelves
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::BUILT_IN_PACKS;

    /// A pack in no group would be found by a search and by nobody who looks
    /// through the list, and one in two groups would look like two packs.
    #[test]
    fn every_pack_the_program_carries_has_one_group() {
        let listed: Vec<&str> = GROUPS
            .iter()
            .flat_map(|(_, _, ids)| *ids)
            .copied()
            .collect();
        for (id, _) in BUILT_IN_PACKS {
            let times = listed.iter().filter(|listed| *listed == id).count();
            assert_eq!(times, 1, "{id} stands in {times} groups of the list");
        }
        for id in &listed {
            assert!(
                BUILT_IN_PACKS.iter().any(|(carried, _)| carried == id),
                "{id} has a group and is not a pack the program carries"
            );
        }
        // The canary: a pack nobody put anywhere is counted as none.
        assert!(!listed.contains(&"a-pack-nobody-grouped"));
    }
}
