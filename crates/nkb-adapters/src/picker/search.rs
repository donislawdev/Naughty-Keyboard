//! What the value window finds for a query, without the window: for a caller that
//! has packs and words and draws no list (`nkb mcp`).

use nkb_core::pack::{Pack, PackValue};

use super::choices::{haystack_of, value_haystack_of};
use super::haystack::words_of;

/// What the words of a query are in.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Search<'a> {
    /// The packs found by a name, description, id or tag of their own.
    pub packs: Vec<&'a Pack>,
    /// The values found, each with its pack, in the order of the packs.
    pub values: Vec<(&'a Pack, &'a PackValue)>,
}

/// Looks for `query` in `packs` by the rules of the value window (`haystack.rs`).
/// A query with no word in it finds nothing.
#[must_use]
pub fn search<'a>(packs: &'a [Pack], query: &str) -> Search<'a> {
    let words = words_of(query);
    if words.is_empty() {
        return Search::default();
    }
    Search {
        packs: packs
            .iter()
            .filter(|pack| haystack_of(pack).matches(&words))
            .collect(),
        values: packs
            .iter()
            .flat_map(|pack| pack.values.iter().map(move |value| (pack, value)))
            .filter(|(pack, value)| value_haystack_of(pack, value).matches(&words))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::picker::RowKind;
    use crate::picker::test_support::{listing, of_kind, shipped, type_in};
    use nkb_app::browse_packs::PackEntry;

    /// The window and an assistant are asked the same words by the same tester, so
    /// they find the same.
    #[test]
    fn it_finds_what_the_window_finds() {
        let packs: Vec<Pack> = listing()
            .entries
            .into_iter()
            .filter_map(|entry| match entry {
                PackEntry::Loaded { pack, .. } => Some(*pack),
                _ => None,
            })
            .collect();
        let mut found_any = 0;
        for query in [
            "pesel",
            "zero width",
            "UNICODE",
            "nfc-vs-nfd",
            "date",
            "kangaroo",
        ] {
            let mut window = shipped(None);
            type_in(&mut window, query);
            let titles = |kind| {
                let rows = of_kind(&window, kind);
                rows.into_iter().map(|row| row.title).collect::<Vec<_>>()
            };
            let found = search(&packs, query);
            let values: Vec<String> = found.values.iter().map(|(_, v)| v.name.clone()).collect();
            let names: Vec<String> = found.packs.iter().map(|pack| pack.name.clone()).collect();
            assert_eq!(values, titles(RowKind::Value), "{query}");
            assert_eq!(names, titles(RowKind::Pack), "{query}");
            found_any += values.len();
        }
        assert!(found_any > 20, "{found_any}");
        assert_eq!(search(&packs, "  "), Search::default());
    }
}
