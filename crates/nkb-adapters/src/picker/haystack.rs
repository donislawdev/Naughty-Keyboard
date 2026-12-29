//! What a query is matched in, and the query as words.
//!
//! Words, all of which must appear, case not minded. A pack matches in its
//! name, description, id or tags. A value matches in its OWN name, id, tags and
//! fields, and in the name and id of each pair it is a half of - the name of a
//! pair is the test its two values make together - and not in the name of its
//! pack: "unicode-text" finds the pack, not every one of its values (document
//! 15 section 1, start narrower). No folding of diacritics: the catalogue's
//! prose is English (`D23`, untouchable rule 8), and a wider match is easier to
//! add than a narrower one is to take back.
//!
//! A row found by a part it does not show says which (`UX-GUI-008`): a value's
//! id, tags or fields, a pack's id or tags - "in its tags". Without it a row
//! found there looked found at random: the audit's example was the pack
//! Whitespace, listed for "unicode" by a tag. A word a shown part holds is
//! explained by the row and named nowhere.

use crate::i18n::MatchPlace;

/// What a query is matched in, lower-cased once: the parts a row shows, and
/// the parts it does not, each under its place (`UX-GUI-008`).
///
/// One structure answers both questions - does the row match, and where - so
/// the two cannot drift: a row is listed exactly when every word is in some
/// part, and it names a place exactly for a word no shown part holds.
#[derive(Debug, Clone, Default)]
pub(crate) struct Haystack {
    /// The shown parts, one per line - a word never spans two, because a word
    /// holds no line break.
    shown: String,
    /// The parts the row does not show, in the order of [`MatchPlace`], so the
    /// first that holds a word is the place the row names.
    hidden: Vec<(MatchPlace, String)>,
}

impl Haystack {
    pub(crate) fn new<'a>(
        shown: &[&str],
        hidden: impl IntoIterator<Item = (MatchPlace, &'a str)>,
    ) -> Self {
        let mut hidden: Vec<(MatchPlace, String)> = hidden
            .into_iter()
            .map(|(place, part)| (place, part.to_lowercase()))
            .collect();
        // Stable, so the parts of one place keep their order.
        hidden.sort_by_key(|(place, _)| *place);
        Self {
            shown: shown.join("\n").to_lowercase(),
            hidden,
        }
    }

    /// The same with one more part the row shows.
    pub(crate) fn also_shown(mut self, part: &str) -> Self {
        self.shown.push('\n');
        self.shown.push_str(&part.to_lowercase());
        self
    }

    fn holds(&self, word: &str) -> bool {
        self.shown.contains(word) || self.hidden.iter().any(|(_, part)| part.contains(word))
    }

    /// Whether every word is somewhere in it.
    pub(crate) fn matches(&self, words: &[String]) -> bool {
        words.iter().all(|word| self.holds(word))
    }

    /// The places a row names: for every word no shown part holds, the first
    /// hidden part that does. Empty when the row shows every word. One per
    /// such word, in the query's order - the words of `i18n` name each place
    /// once and in one order, so that is done in one place.
    pub(crate) fn places(&self, words: &[String]) -> Vec<MatchPlace> {
        words
            .iter()
            .filter(|word| !self.shown.contains(word.as_str()))
            .filter_map(|word| {
                self.hidden
                    .iter()
                    .find(|(_, part)| part.contains(word.as_str()))
                    .map(|(place, _)| *place)
            })
            .collect()
    }
}

/// The query as words, lower-cased - all of which must match.
pub(crate) fn words_of(query: &str) -> Vec<String> {
    query
        .to_lowercase()
        .split_whitespace()
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use nkb_app::browse_packs::{Listing, PackEntry};
    use nkb_app::ports::{CatalogueCoverage, CatalogueSource};

    use crate::picker::test_support::{TODAY, listing, of_kind, shipped, type_in};
    use crate::picker::{Chosen, PackPicker, RowKind};

    #[test]
    fn a_pack_id_finds_the_pack_and_not_its_values() {
        let mut picker = shipped(Some("whitespace"));
        type_in(&mut picker, "unicode-text");
        assert!(
            of_kind(&picker, RowKind::Value).is_empty(),
            "values do not match on their pack"
        );
        let packs = of_kind(&picker, RowKind::Pack);
        assert_eq!(packs.len(), 1);
        assert_eq!(
            packs[0].aside.as_deref(),
            Some("in its id"),
            "the row no longer shows the id, so it says it was found there"
        );
        assert_eq!(picker.chosen(), Chosen::Pack(String::from("unicode-text")));
    }

    /// Whitespace alone, its first value given tags and fields of its own -
    /// the shipped values have none, and a team pack's may.
    fn tagged() -> PackPicker {
        let entries = listing()
            .entries
            .into_iter()
            .filter_map(|entry| match entry {
                PackEntry::Loaded {
                    mut pack,
                    warnings,
                    origin,
                } if pack.id == "whitespace" => {
                    pack.values[0].tags = vec![String::from("needle-tag")];
                    pack.values[0].fields = vec![String::from("needle-field")];
                    Some(PackEntry::Loaded {
                        pack,
                        warnings,
                        origin,
                    })
                }
                _ => None,
            })
            .collect();
        PackPicker::new(
            Ok(Listing {
                entries,
                coverage: CatalogueCoverage {
                    consulted: vec![CatalogueSource::BuiltIn],
                    skipped: Vec::new(),
                    misnamed: Vec::new(),
                },
            }),
            TODAY,
            None,
            None,
        )
    }

    /// `UX-GUI-008`: a value found by its id says so, and one found by what
    /// its row shows says nothing more.
    #[test]
    fn a_value_found_by_its_id_says_so() {
        for (query, aside) in [
            ("nbsp", "Whitespace - in its id"),
            ("words nbsp", "Whitespace - in its id"),
            ("between words", "Whitespace"),
        ] {
            let mut picker = shipped(Some("whitespace"));
            type_in(&mut picker, query);
            let values = of_kind(&picker, RowKind::Value);
            let row = values
                .iter()
                .find(|row| row.title == "Non-breaking space between words")
                .unwrap_or_else(|| panic!("{query:?} finds the value: {values:?}"));
            assert_eq!(row.aside.as_deref(), Some(aside), "{query:?}");
        }
    }

    /// A word a shown part holds is named nowhere, and every other word gets
    /// the FIRST hidden part that holds it - each place once, in one order.
    #[test]
    fn the_row_names_each_hidden_place_a_word_needed_once_and_in_order() {
        for (query, aside) in [
            ("needle", "Whitespace - in its tags"),
            ("needle-tag needle", "Whitespace - in its tags"),
            ("needle-field", "Whitespace - in its fields"),
            (
                "needle-field needle-tag",
                "Whitespace - in its tags and fields",
            ),
            ("trailing needle-field", "Whitespace - in its fields"),
            (
                "trailing-space needle-field needle-tag",
                "Whitespace - in its id, tags and fields",
            ),
            // "space" is in the id too, and the name shows it first.
            ("trailing space", "Whitespace"),
        ] {
            let mut picker = tagged();
            type_in(&mut picker, query);
            let values = of_kind(&picker, RowKind::Value);
            let row = values
                .iter()
                .find(|row| row.title == "Trailing space")
                .unwrap_or_else(|| panic!("{query:?} finds the value: {values:?}"));
            assert_eq!(row.aside.as_deref(), Some(aside), "{query:?}");
        }
    }

    /// The audit's case: Whitespace listed for "unicode" with no reason in
    /// sight - a tag. Said beside the name, apart from the description.
    #[test]
    fn a_pack_found_by_a_tag_says_so_beside_its_name() {
        let mut picker = shipped(None);
        type_in(&mut picker, "unicode");
        let packs = of_kind(&picker, RowKind::Pack);
        let row = |title: &str| {
            packs
                .iter()
                .find(|row| row.title == title)
                .unwrap_or_else(|| panic!("{title} is listed: {packs:?}"))
                .clone()
        };
        assert_eq!(row("Whitespace").aside.as_deref(), Some("in its tags"));
        assert_eq!(
            row("Whitespace").detail,
            "Characters that take up space, or claim to, and are impossible to see in a form."
        );
        assert_eq!(
            row("Unicode and text").aside,
            None,
            "found by its name, which the row shows"
        );
    }

    #[test]
    fn the_id_and_the_tags_of_a_pack_are_searched_too() {
        let mut picker = shipped(None);
        type_in(&mut picker, "locale-pl");
        assert_eq!(of_kind(&picker, RowKind::Pack).len(), 1);
        assert_eq!(picker.chosen(), Chosen::Pack(String::from("locale-pl")));
    }
}
