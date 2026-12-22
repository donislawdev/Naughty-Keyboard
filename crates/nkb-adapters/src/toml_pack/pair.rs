//! `[[pairs]]`: two values that already exist, joined by a relation.

use nkb_core::lint::{LintProblem, RuleCode};
use nkb_core::schema::RELATIONS;
use nkb_core::source_text::SourceText;
use std::collections::{HashMap, HashSet};
use toml_edit::{Item, Table};

use super::entry::{check_description, entries};
use super::fields::{check_field_kinds, check_keys};
use super::header::PackContext;
use super::prose::check_prose;

/// Every key the format defines inside a pair, from `pack-format.md` 9.
///
/// Shorter than a value's on purpose: a pair names two values and carries no
/// value of its own, so the fields that describe one are absent rather than
/// optional.
pub(crate) const PAIR_KEYS: [&str; 8] = [
    "id", "name", "relation", "a", "b", "breaks", "expect", "since",
];

/// Fields every pair must declare.
///
/// A pair names two values that already exist, so `a` and `b` are as necessary
/// as the identifier: without them there is no pair, only a description of one.
const REQUIRED_PAIR_FIELDS: [&str; 6] = ["id", "name", "since", "relation", "a", "b"];

/// E040, E041, E042 and W043, and the rules a pair shares with a value.
///
/// A pair is two values that already exist, joined by a relation. It defines no
/// value of its own, so that each half keeps its own description and can be
/// cited on its own - which is why the endpoints are checked against the values
/// this file declares rather than taken on trust.
pub(super) fn check_pairs<'a>(
    text: &SourceText<'_>,
    root: &'a Table,
    pack: &PackContext,
    seen: &mut HashSet<&'a str>,
) -> Vec<LintProblem> {
    let Some(pairs) = root.get("pairs").and_then(Item::as_array_of_tables) else {
        // Pairs are optional. A pack without them is the ordinary case.
        return Vec::new();
    };
    let places = places_of_values(root);

    let mut problems = Vec::new();
    for entry in entries(text, pairs, "pairs") {
        let table = entry.table;
        let mut found = check_field_kinds(text, table.iter());
        found.extend(check_keys(text, table, &PAIR_KEYS, ""));
        found.extend(entry.check_identifier(seen));
        found.extend(entry.missing(&REQUIRED_PAIR_FIELDS));
        found.extend(check_relation(table));
        found.extend(check_halves(table, &places));
        // A pair carries a description for the same reason a value does, and the
        // sentence rule reaches it for the same reason. W033 does not: crediting
        // a source belongs to the values a pair joins, not to the joining.
        found.extend(check_description(text, table, pack, false));
        found.extend(check_prose(text, table));
        problems.extend(entry.claim(found));
    }
    problems
}

/// The values a pair may join, each with its place in the file, the first one
/// where an identifier is used twice (E011).
///
/// The endpoints must name values, not other pairs: a pair joining two pairs
/// is a shape the format does not define and the palette could not present.
fn places_of_values(root: &Table) -> HashMap<&str, usize> {
    let mut places = HashMap::new();
    let tables = root.get("values").and_then(Item::as_array_of_tables);
    for (place, table) in tables.into_iter().flat_map(|t| t.iter()).enumerate() {
        if let Some(id) = table.get("id").and_then(Item::as_str) {
            places.entry(id).or_insert(place);
        }
    }
    places
}

/// E041: a relation the format does not define.
fn check_relation(table: &Table) -> Option<LintProblem> {
    let relation = table.get("relation").and_then(Item::as_str)?;
    (!RELATIONS.contains(&relation))
        .then(|| LintProblem::new(RuleCode::UnknownRelation).about(relation))
}

/// E042, E040 and W043: the two values a pair names, and their order.
fn check_halves(table: &Table, places: &HashMap<&str, usize>) -> Vec<LintProblem> {
    let a = table.get("a").and_then(Item::as_str);
    let b = table.get("b").and_then(Item::as_str);
    let mut problems = Vec::new();

    if let Some(endpoint) = a
        && a == b
    {
        problems.push(LintProblem::new(RuleCode::PairEndpointsIdentical).about(endpoint));
    }

    // One endpoint named twice is looked up once. `a` comes before `b`, because
    // two runs over one file have to say the same thing in the same order.
    for endpoint in [a, b.filter(|_| a != b)].into_iter().flatten() {
        if !places.contains_key(endpoint) {
            problems.push(LintProblem::new(RuleCode::PairEndpointUnknown).about(endpoint));
        }
    }

    // W043: the first press types `a` and the next one `b` only where `b` is
    // written right after `a`. Halves E040 or E042 refuse have no order.
    if let (Some(first), Some(second)) = (a, b)
        && first != second
        && let (Some(&at_a), Some(&at_b)) = (places.get(first), places.get(second))
        && at_b != at_a + 1
    {
        problems.push(LintProblem::new(RuleCode::PairHalvesNotConsecutive).about(second));
    }
    problems
}

#[cfg(test)]
mod tests {
    use crate::toml_pack::check;
    use crate::toml_pack::test_kit::{
        GOOD, LATER_VALUE, PACK_ID, SECOND_VALUE_WITH_SOURCE, codes, one_of,
    };
    use nkb_core::lint::RuleCode;

    const A_PAIR: &str = "\n[[pairs]]\nid = \"the-pair\"\nname = \"The pair\"\nrelation = \"look-alike\"\na = \"trailing-space\"\nb = \"trailing-space\"\nbreaks = \"Nothing on its own - this pair only exists so the file is otherwise complete.\"\nexpect = \"Nothing at all.\"\nsince = \"1.0\"\n";
    const PAIR_TAKING_A_VALUE_ID: &str = "\n[[pairs]]\nid = \"trailing-space\"\nname = \"The pair\"\nrelation = \"look-alike\"\na = \"trailing-space\"\nb = \"trailing-space\"\nbreaks = \"Nothing on its own - this pair only exists so the file is otherwise complete.\"\nexpect = \"Nothing at all.\"\nsince = \"1.0\"\n";
    const PAIR_WITHOUT_AN_ENDPOINT: &str = "\n[[pairs]]\nid = \"half-a-pair\"\nname = \"Half a pair\"\nrelation = \"look-alike\"\nb = \"trailing-space\"\nbreaks = \"Nothing on its own - this pair only exists so the file is otherwise complete.\"\nexpect = \"Nothing at all.\"\nsince = \"1.0\"\n";
    const PAIR_WITHOUT_A_DESCRIPTION: &str = "\n[[pairs]]\nid = \"undescribed-pair\"\nname = \"Undescribed pair\"\nrelation = \"look-alike\"\na = \"trailing-space\"\nb = \"trailing-space\"\nexpect = \"Nothing at all.\"\nsince = \"1.0\"\n";

    #[test]
    fn a_pair_endpoint_must_name_a_value_and_not_another_pair() {
        // The endpoints are looked up among the values on purpose. A pair joining
        // two pairs is a shape the format does not define and the palette could
        // not present, and taking the identifier on trust would let one in.
        let text = GOOD.to_owned()
            + A_PAIR
            + &A_PAIR
                .replace("the-pair", "second-pair")
                .replace("a = \"trailing-space\"", "a = \"the-pair\"");
        let found = one_of(&text, RuleCode::PairEndpointUnknown);
        assert_eq!(found.subject.as_deref(), Some("the-pair"));
        assert_eq!(found.owner.as_deref(), Some("second-pair"));
    }

    /// W043 (`D135`): the format promises that the first press types `a` and
    /// the next one `b`, which holds only where `b` is written right after `a` -
    /// not before it, and not with another value between the two.
    #[test]
    fn a_pair_whose_second_half_is_not_right_after_its_first_is_warned_about() {
        let pair = |a: &str, b: &str| {
            A_PAIR
                .replace("a = \"trailing-space\"", &format!("a = \"{a}\""))
                .replace("b = \"trailing-space\"", &format!("b = \"{b}\""))
        };
        let two = GOOD.to_owned() + LATER_VALUE;
        let in_order = codes(&(two.clone() + &pair("trailing-space", "successor")));
        assert!(!in_order.contains(&"W043"), "{in_order:?}");

        let reversed = two + &pair("successor", "trailing-space");
        let found = one_of(&reversed, RuleCode::PairHalvesNotConsecutive);
        assert_eq!(found.subject.as_deref(), Some("trailing-space"));
        assert_eq!(found.owner.as_deref(), Some("the-pair"));

        let apart = GOOD.to_owned()
            + SECOND_VALUE_WITH_SOURCE
            + LATER_VALUE
            + &pair("trailing-space", "successor");
        let found = one_of(&apart, RuleCode::PairHalvesNotConsecutive);
        assert_eq!(found.subject.as_deref(), Some("successor"));
    }

    #[test]
    fn halves_already_refused_are_not_also_warned_about_for_their_order() {
        // E042 and E040 say what is wrong with the halves. One value twice, or a
        // half that is no value, has no order to get wrong.
        let same = codes(&(GOOD.to_owned() + A_PAIR));
        assert!(same.contains(&"E042"), "{same:?}");
        assert!(!same.contains(&"W043"), "{same:?}");
        let nowhere = A_PAIR.replace("b = \"trailing-space\"", "b = \"nowhere\"");
        let unknown = codes(&(GOOD.to_owned() + LATER_VALUE + &nowhere));
        assert!(unknown.contains(&"E040"), "{unknown:?}");
        assert!(!unknown.contains(&"W043"), "{unknown:?}");
    }

    /// Two runs over one file say the same thing in the same order, which is
    /// what lets a pipeline compare them. Asked many times, because an order
    /// that is left to chance is right half of the time.
    #[test]
    fn two_unknown_halves_are_always_named_a_first_and_then_b() {
        let text = GOOD.to_owned()
            + &A_PAIR
                .replace("a = \"trailing-space\"", "a = \"nowhere\"")
                .replace("b = \"trailing-space\"", "b = \"elsewhere\"");
        for _ in 0..32 {
            let halves: Vec<Option<String>> = check(&text, PACK_ID)
                .into_iter()
                .filter(|problem| problem.code == RuleCode::PairEndpointUnknown)
                .map(|problem| problem.subject)
                .collect();
            assert_eq!(
                halves,
                [Some("nowhere".to_owned()), Some("elsewhere".to_owned())]
            );
        }
    }

    #[test]
    fn a_pair_may_not_take_an_identifier_a_value_already_uses() {
        // One namespace for both, because a pair is cited exactly the way a value
        // is. Two namespaces would give the report block two syntaxes.
        let text = GOOD.to_owned() + PAIR_TAKING_A_VALUE_ID;
        let found = one_of(&text, RuleCode::DuplicateValueId);
        assert_eq!(found.subject.as_deref(), Some("trailing-space"));
    }

    #[test]
    fn a_pair_missing_an_endpoint_is_told_that_and_not_that_the_endpoint_is_unknown() {
        // E040 would say "names something nobody declared" about a field the
        // author never wrote. Two different repairs, so two different rules.
        let text = GOOD.to_owned() + PAIR_WITHOUT_AN_ENDPOINT;
        let reported = codes(&text);
        assert!(reported.contains(&"E003"), "{reported:?}");
        assert!(!reported.contains(&"E040"), "{reported:?}");
    }

    #[test]
    fn the_sentence_rule_reaches_a_pair_as_well_as_a_value() {
        // A pair without a sentence is a curiosity for the same reason a value
        // without one is - and a pair exists only for the sentence that a single
        // value cannot carry.
        let text = GOOD.to_owned() + PAIR_WITHOUT_A_DESCRIPTION;
        let found = one_of(&text, RuleCode::MissingBreaks);
        assert_eq!(found.owner.as_deref(), Some("undescribed-pair"));
    }
}
