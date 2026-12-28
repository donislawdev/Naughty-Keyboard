//! The words of the value window, where the tester finds a pack or a value
//! (`ux-spec.md` 5.2 and 6 K).

use nkb_core::pack::PairHalf;

use super::fill;
use super::palette::pair_half;
use crate::language::said;

/// The words of the pack window (`ux-spec.md` 5.2 and 6 K).
///
/// Its own enum rather than more `PaletteLabel` variants: the pack window is a
/// second window with its own words, and a label is found by the window it
/// stands in. Like `PaletteLabel`, it lives here and not in `app`, because only
/// a window needs to know that a pack is listed on two lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacksLabel {
    /// The window's title, which the system shows in the task switcher.
    Title,
    /// The heading above the list.
    Heading,
    /// How many values and packs the list shows, with nothing typed.
    Summary,
    /// The same, while a query hides some of them - so a short list is never
    /// mistaken for a small catalogue.
    SummaryFiltered,
    /// The label above the query line, saying what it searches.
    Search,
    /// The pill on the pack the palette holds now.
    InUse,
    /// The pill on the value the next press sends (`UX-GUI-001`).
    Next,
    /// Beside a pack a query found in a part its row does not show - its id or
    /// its tags (`UX-GUI-008`). Since the owner's points 5 and 6 of 2026-10-07
    /// the row shows the name and the whole description and nothing else, so
    /// this stands apart from the description, at the end of the name's line.
    FoundIn,
    /// Beside a value listed away from its pack - found by a query, or used
    /// last: the pack it is in, and the parts of it the query was found in
    /// that its row does not show (`UX-GUI-008`). Without the places a value
    /// found by its id looked found at random. With none, the pack's name
    /// alone stands there, and it needs no pattern.
    ValueFound,
    /// The parts the two above name, one word each.
    PlaceId,
    PlaceTags,
    PlaceFields,
    PlacePair,
    /// Two places, three and four, as one phrase - whole shapes, so a
    /// translation is never built from an English joining rule.
    PlacesTwo,
    PlacesThree,
    PlacesFour,
    /// Beside a value under its pack in the tree: which half of a pair it is,
    /// in the palette's words (`D134`). A value that is a half in two pairs -
    /// `b` of one and `a` of the next - names both, joined two at a time.
    Halves,
    /// The section heading over the values a query found, in every pack.
    FoundValues,
    /// The heading that folds the values the tester sent or chose last, in
    /// packs other than the one in use (`UX-GUI-016`), with how many - folded
    /// at every opening (the owner's choice, 2026-10-07), so the number says
    /// what the fold holds.
    Recent,
    /// The section heading over the packs.
    PacksSection,
    /// The section heading over the rows that make values rather than read
    /// them from a pack - the length limit today (the owner's point 4,
    /// 2026-11-16), and every one that comes after it.
    Generators,
    /// Said in the palette when the value chosen in the window is not in the
    /// pack the palette holds - the window read the catalogue on its own.
    ValueGone,
    /// The pill on a pack with any offensive value (`product-spec.md` 10.2).
    Offensive,
    /// The second line of a pack that is present and refused.
    Refused,
    /// The pill on it: how many problems block it.
    Problems,
    /// The second line of a pack whose file would not open.
    Unreadable,
    /// The list is empty because nothing matches the query.
    NoMatch,
    /// The catalogue holds no pack at all.
    NoPacks,
    /// The catalogue itself could not be read.
    ListUnavailable,
    /// The packs are still being read: the window shows before its list when
    /// that takes longer than a moment - a pack folder on a share that answers
    /// slowly (the urgent report's point 9).
    Reading,
    /// The footer: each key, and what it does here.
    KeyEnter,
    UseSelected,
    KeyEscape,
    Close,
    KeyArrows,
    Move,
    /// The keys that open and fold a pack's values (the owner's point 4).
    KeyFold,
    Fold,
}

pub(super) fn pattern_packs_label(label: PacksLabel) -> &'static str {
    said!(match label {
        PacksLabel::Title => "Naughty Keyboard - find a value",
        PacksLabel::Heading => "Find a value",
        PacksLabel::Summary => "values: {values}, packs: {packs}",
        PacksLabel::SummaryFiltered => {
            "values: {values} of {all_values}, packs: {packs} of {all_packs}"
        }
        PacksLabel::Search => "Search values and packs by name, tag or id",
        PacksLabel::InUse => "in use",
        PacksLabel::Next => "next",
        PacksLabel::FoundIn => "in its {places}",
        PacksLabel::ValueFound => "{pack} - in its {places}",
        PacksLabel::PlaceId => "id",
        PacksLabel::PlaceTags => "tags",
        PacksLabel::PlaceFields => "fields",
        PacksLabel::PlacePair => "pair",
        PacksLabel::PlacesTwo => "{first} and {second}",
        PacksLabel::PlacesThree => "{first}, {second} and {third}",
        PacksLabel::PlacesFour => "{first}, {second}, {third} and {fourth}",
        PacksLabel::Halves => "{first}, {second}",
        PacksLabel::FoundValues => "Values",
        PacksLabel::Recent => "Recent ({count})",
        PacksLabel::PacksSection => "Packs",
        PacksLabel::Generators => "Generators",
        PacksLabel::ValueGone => {
            "Value \"{value}\" is not in {pack} any more, so the next value did not change."
        }
        PacksLabel::Offensive => "offensive",
        PacksLabel::Refused => "{id}, does not load",
        PacksLabel::Problems => "problems: {count}",
        PacksLabel::Unreadable => "{id}, cannot be read",
        PacksLabel::NoMatch => "Nothing matches \"{query}\". Press Backspace to widen the search.",
        PacksLabel::NoPacks => {
            "No pack was found, so there is nothing to choose from. The note below says which sources were read."
        }
        PacksLabel::ListUnavailable => {
            "The pack list could not be read, so there is nothing to choose from. Close this window and start the palette with a pack name."
        }
        PacksLabel::Reading => {
            "Reading the packs. A pack folder on a network share can take a few seconds."
        }
        PacksLabel::KeyEnter => "Enter",
        PacksLabel::UseSelected => "Use the selected value or pack",
        PacksLabel::KeyEscape => "Esc",
        PacksLabel::Close => "Close",
        PacksLabel::KeyArrows => "↑ ↓",
        PacksLabel::Move => "Move through the list",
        PacksLabel::KeyFold => "← →",
        PacksLabel::Fold => "Show or hide values",
    })
}

/// A pack window label that carries nothing, ready to show.
///
/// The same division as [`label`](super::label): a pattern with a placeholder
/// has a typed function below, and the test at the bottom refuses one reached
/// from here.
#[must_use]
pub fn packs_label(label: PacksLabel) -> &'static str {
    pattern_packs_label(label)
}

/// How many values and packs the list shows.
#[must_use]
pub fn packs_summary(values: usize, packs: usize) -> String {
    fill(
        pattern_packs_label(PacksLabel::Summary),
        &[
            ("values", &values.to_string()),
            ("packs", &packs.to_string()),
        ],
    )
}

/// The same while a query hides some: of how many in the whole catalogue.
#[must_use]
pub fn packs_summary_filtered(
    values: usize,
    all_values: usize,
    packs: usize,
    all_packs: usize,
) -> String {
    fill(
        pattern_packs_label(PacksLabel::SummaryFiltered),
        &[
            ("values", &values.to_string()),
            ("all_values", &all_values.to_string()),
            ("packs", &packs.to_string()),
            ("all_packs", &all_packs.to_string()),
        ],
    )
}

/// Where a query word was found, among the parts of a pack or a value that its
/// row does not show (`UX-GUI-008`), in the order a row names them.
///
/// Here and not in the window's code, for the reason `PacksLabel` gives: only
/// a window needs to know which parts of a row are on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MatchPlace {
    /// A value's id, or a pack's - since 2026-10-07 the pack row shows its
    /// name and description only (the owner's point 6).
    Id,
    Tags,
    /// The field kinds a value narrows its pack's list to.
    Fields,
    /// The name or the id of a pair the value is a half of (`D134`): the
    /// pair's name is the test the two values make together.
    Pair,
}

/// The places as one phrase: `id`, `id and tags`, `id, tags and fields`. In
/// the order of [`MatchPlace`] and each once, however the caller listed them.
fn places(found: &[MatchPlace]) -> String {
    let mut found = found.to_vec();
    found.sort_unstable();
    found.dedup();
    let word = |place: &MatchPlace| {
        pattern_packs_label(match place {
            MatchPlace::Id => PacksLabel::PlaceId,
            MatchPlace::Tags => PacksLabel::PlaceTags,
            MatchPlace::Fields => PacksLabel::PlaceFields,
            MatchPlace::Pair => PacksLabel::PlacePair,
        })
    };
    match found.as_slice() {
        [] => String::new(),
        [one] => word(one).to_owned(),
        [first, second] => fill(
            pattern_packs_label(PacksLabel::PlacesTwo),
            &[("first", word(first)), ("second", word(second))],
        ),
        [first, second, third] => fill(
            pattern_packs_label(PacksLabel::PlacesThree),
            &[
                ("first", word(first)),
                ("second", word(second)),
                ("third", word(third)),
            ],
        ),
        // Four at most: `MatchPlace` has four, each kept once.
        [first, second, third, fourth, ..] => fill(
            pattern_packs_label(PacksLabel::PlacesFour),
            &[
                ("first", word(first)),
                ("second", word(second)),
                ("third", word(third)),
                ("fourth", word(fourth)),
            ],
        ),
    }
}

/// Beside a pack a query found in a part its row does not show: `in its tags`.
/// `None` when the row shows every word of the query.
#[must_use]
pub fn found_in(found: &[MatchPlace]) -> Option<String> {
    (!found.is_empty()).then(|| {
        fill(
            pattern_packs_label(PacksLabel::FoundIn),
            &[("places", &places(found))],
        )
    })
}

/// Beside a value listed away from its pack: the pack's name, and with
/// `found` the parts of the value a query was found in that its row does not
/// show - `Whitespace - in its id`.
#[must_use]
pub fn value_aside(pack: &str, found: &[MatchPlace]) -> String {
    if found.is_empty() {
        return pack.to_owned();
    }
    fill(
        pattern_packs_label(PacksLabel::ValueFound),
        &[("pack", pack), ("places", &places(found))],
    )
}

/// Beside a value under its pack in the tree: which half of a pair it is, in
/// the words the palette writes beside the next value (`D134`) - `pair 1 of
/// 2`. One per pair it stands in, in the order of the pairs in the file, and
/// `None` for a value in no pair.
#[must_use]
pub fn pair_halves(halves: &[PairHalf]) -> Option<String> {
    let mut words = halves.iter().map(|half| pair_half(*half).to_owned());
    let first = words.next()?;
    Some(words.fold(first, |joined, next| {
        fill(
            pattern_packs_label(PacksLabel::Halves),
            &[("first", &joined), ("second", &next)],
        )
    }))
}

/// The heading that folds the values used last, with how many it holds.
#[must_use]
pub fn recent_heading(count: usize) -> String {
    fill(
        pattern_packs_label(PacksLabel::Recent),
        &[("count", &count.to_string())],
    )
}

/// Said when the value chosen in the window is not in the pack in use.
#[must_use]
pub fn value_gone(value: &str, pack: &str) -> String {
    fill(
        pattern_packs_label(PacksLabel::ValueGone),
        &[("value", value), ("pack", pack)],
    )
}

/// The second line of a pack that is present and refused.
#[must_use]
pub fn pack_refused(id: &str) -> String {
    fill(pattern_packs_label(PacksLabel::Refused), &[("id", id)])
}

/// The pill on a refused pack.
#[must_use]
pub fn pack_problems(count: usize) -> String {
    fill(
        pattern_packs_label(PacksLabel::Problems),
        &[("count", &count.to_string())],
    )
}

/// The second line of a pack whose file would not open.
#[must_use]
pub fn pack_unreadable(id: &str) -> String {
    fill(pattern_packs_label(PacksLabel::Unreadable), &[("id", id)])
}

/// What the list says when nothing matches the query.
///
/// The query is copied as typed and never substituted again - a query holding
/// braces is text, not a pattern.
#[must_use]
pub fn no_match(query: &str) -> String {
    fill(
        pattern_packs_label(PacksLabel::NoMatch),
        &[("query", query)],
    )
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// The sentences of the window, for the rules that hold for all of them.
    pub(in crate::i18n) fn every_sentence() -> Vec<String> {
        vec![
            no_match("zzz"),
            packs_label(PacksLabel::NoPacks).to_owned(),
            packs_label(PacksLabel::ListUnavailable).to_owned(),
            packs_label(PacksLabel::Reading).to_owned(),
        ]
    }

    /// The pack window's labels divide the same way as the palette's.
    ///
    /// Exhaustive on the takes-a-value side, so a new variant must be placed
    /// before this compiles. The array can still miss one, and the contract
    /// bridge (`sprawdz-kontrakt.py`) is the second net, as for the palette.
    #[test]
    fn a_pack_window_label_carrying_a_value_has_a_typed_function() {
        for label in [
            PacksLabel::Title,
            PacksLabel::Heading,
            PacksLabel::Summary,
            PacksLabel::SummaryFiltered,
            PacksLabel::Search,
            PacksLabel::InUse,
            PacksLabel::Next,
            PacksLabel::FoundIn,
            PacksLabel::ValueFound,
            PacksLabel::PlaceId,
            PacksLabel::PlaceTags,
            PacksLabel::PlaceFields,
            PacksLabel::PlacePair,
            PacksLabel::PlacesTwo,
            PacksLabel::PlacesThree,
            PacksLabel::PlacesFour,
            PacksLabel::Halves,
            PacksLabel::FoundValues,
            PacksLabel::Recent,
            PacksLabel::PacksSection,
            PacksLabel::Generators,
            PacksLabel::ValueGone,
            PacksLabel::Offensive,
            PacksLabel::Refused,
            PacksLabel::Problems,
            PacksLabel::Unreadable,
            PacksLabel::NoMatch,
            PacksLabel::NoPacks,
            PacksLabel::ListUnavailable,
            PacksLabel::Reading,
            PacksLabel::KeyEnter,
            PacksLabel::UseSelected,
            PacksLabel::KeyEscape,
            PacksLabel::Close,
            PacksLabel::KeyArrows,
            PacksLabel::Move,
            PacksLabel::KeyFold,
            PacksLabel::Fold,
        ] {
            let takes_values = match label {
                PacksLabel::Summary
                | PacksLabel::SummaryFiltered
                | PacksLabel::FoundIn
                | PacksLabel::ValueFound
                | PacksLabel::Recent
                | PacksLabel::PlacesTwo
                | PacksLabel::PlacesThree
                | PacksLabel::PlacesFour
                | PacksLabel::Halves
                | PacksLabel::ValueGone
                | PacksLabel::Refused
                | PacksLabel::Problems
                | PacksLabel::Unreadable
                | PacksLabel::NoMatch => true,
                PacksLabel::Title
                | PacksLabel::Heading
                | PacksLabel::Search
                | PacksLabel::InUse
                | PacksLabel::Next
                | PacksLabel::FoundValues
                | PacksLabel::PlaceId
                | PacksLabel::PlaceTags
                | PacksLabel::PlaceFields
                | PacksLabel::PlacePair
                | PacksLabel::PacksSection
                | PacksLabel::Generators
                | PacksLabel::Offensive
                | PacksLabel::NoPacks
                | PacksLabel::ListUnavailable
                | PacksLabel::Reading
                | PacksLabel::KeyEnter
                | PacksLabel::UseSelected
                | PacksLabel::KeyEscape
                | PacksLabel::Close
                | PacksLabel::KeyArrows
                | PacksLabel::Move
                | PacksLabel::KeyFold
                | PacksLabel::Fold => false,
            };
            let pattern = pattern_packs_label(label);
            assert_eq!(
                pattern.contains('{'),
                takes_values,
                "{label:?}: pattern was {pattern:?}"
            );
            assert!(!pattern.is_empty(), "{label:?} produced nothing");
        }
    }

    #[test]
    fn the_pack_window_says_how_many_and_of_how_many_while_filtered() {
        assert_eq!(packs_summary(34, 9), "values: 34, packs: 9");
        assert_eq!(
            packs_summary_filtered(2, 102, 0, 9),
            "values: 2 of 102, packs: 0 of 9"
        );
        assert_eq!(
            found_in(&[]),
            None,
            "a row that shows every word says nothing more"
        );
        assert_eq!(value_aside("Polish locale", &[]), "Polish locale");
        assert_eq!(recent_heading(3), "Recent (3)");
        // A value id with braces is text, like a query (`fill` does not substitute twice).
        assert_eq!(
            value_gone("{pack}", "Whitespace"),
            "Value \"{pack}\" is not in Whitespace any more, so the next value did not change."
        );
        assert_eq!(pack_problems(3), "problems: 3");
        assert_eq!(pack_refused("broken"), "broken, does not load");
        assert_eq!(pack_unreadable("gone"), "gone, cannot be read");
    }

    /// `UX-GUI-008`: a row names the parts a query was found in that it does
    /// not show - each once, in one order.
    #[test]
    fn a_row_says_where_a_query_was_found_when_it_does_not_show_it() {
        assert_eq!(
            value_aside("Whitespace", &[MatchPlace::Id]),
            "Whitespace - in its id"
        );
        assert_eq!(
            value_aside("Whitespace", &[MatchPlace::Tags, MatchPlace::Id]),
            "Whitespace - in its id and tags",
            "in the order of the places, not of the caller"
        );
        assert_eq!(
            value_aside(
                "Whitespace",
                &[
                    MatchPlace::Fields,
                    MatchPlace::Tags,
                    MatchPlace::Fields,
                    MatchPlace::Id
                ]
            ),
            "Whitespace - in its id, tags and fields",
            "each place once"
        );
        assert_eq!(
            value_aside("Whitespace", &[MatchPlace::Tags, MatchPlace::Tags]),
            "Whitespace - in its tags",
            "two words in tags are one place"
        );
        assert_eq!(
            value_aside(
                "Look-alike pairs",
                &[
                    MatchPlace::Pair,
                    MatchPlace::Fields,
                    MatchPlace::Tags,
                    MatchPlace::Id
                ]
            ),
            "Look-alike pairs - in its id, tags, fields and pair",
            "all four places, the pair last"
        );
        assert_eq!(
            found_in(&[MatchPlace::Pair]).as_deref(),
            Some("in its pair")
        );
        assert_eq!(
            found_in(&[MatchPlace::Tags]).as_deref(),
            Some("in its tags")
        );
        // A pack name with braces stays text after the places went in.
        assert_eq!(
            value_aside("{places}", &[MatchPlace::Tags]),
            "{places} - in its tags"
        );
    }

    /// `D134`: beside a value under its pack, the half of each pair it stands
    /// in, in the palette's words and the order of the pairs.
    #[test]
    fn a_value_says_which_half_of_each_of_its_pairs_it_is() {
        assert_eq!(pair_halves(&[]), None, "a value in no pair says nothing");
        assert_eq!(
            pair_halves(&[PairHalf::First]).as_deref(),
            Some("pair 1 of 2")
        );
        assert_eq!(
            pair_halves(&[PairHalf::Second, PairHalf::First]).as_deref(),
            Some("pair 2 of 2, pair 1 of 2"),
            "b of one pair and a of the next, in the order of the pairs"
        );
        assert_eq!(
            pair_halves(&[PairHalf::First, PairHalf::First, PairHalf::Second]).as_deref(),
            Some("pair 1 of 2, pair 1 of 2, pair 2 of 2")
        );
    }

    /// A query with braces in it is copied into the sentence, not substituted.
    #[test]
    fn a_query_with_braces_is_copied_not_substituted() {
        assert_eq!(
            no_match("{id}"),
            "Nothing matches \"{id}\". Press Backspace to widen the search."
        );
    }
}
