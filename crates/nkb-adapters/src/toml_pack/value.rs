//! `[[values]]`: the rules one value answers to beside those every table and
//! every entry shares. What the value inserts is judged in `body`.

use nkb_core::lint::{LintProblem, RuleCode};
use nkb_core::source_text::SourceText;
use std::collections::{HashMap, HashSet};
use toml_edit::{Item, Table};

use super::body::{BodyKey, body_key, check_body};
use super::entry::{Entry, check_description, entries};
use super::fields::{check_field_kinds, check_fields, check_keys, check_risk};
use super::header::PackContext;
use super::prose::check_prose;

/// Every key the format defines inside a value: the data model in
/// `pack-format.md` 5, plus the seven that describe a generated value from 6 -
/// three for `repeat`, four for `next-date` - and `source` from the inheritance
/// rule in 5.
pub(crate) const VALUE_KEYS: [&str; 20] = [
    "id",
    "name",
    "value",
    "breaks",
    "expect",
    "fields",
    "tags",
    "risk",
    "since",
    "shape",
    "deprecated",
    "replaced_by",
    "source",
    "type",
    "unit",
    "count",
    "month",
    "week",
    "weekday",
    "time",
];

/// Fields every value must declare, whatever its type.
///
/// `breaks` is deliberately absent from this list: the format gives it a rule of
/// its own, E030, and reporting it here as well would give one mistake two codes.
const REQUIRED_VALUE_FIELDS: [&str; 3] = ["id", "name", "since"];

/// E008 and E003, value half.
///
/// The format lists five required fields for a value and the rule set names only
/// one of them. Until that gap is settled the other four are reported under the
/// rule that already means "a required field is missing", which is recorded as an
/// observation rather than decided here.
pub(super) fn check_values<'a>(
    text: &SourceText<'_>,
    root: &'a Table,
    pack: &PackContext,
    seen: &mut HashSet<&'a str>,
) -> Vec<LintProblem> {
    let values = root.get("values").and_then(Item::as_array_of_tables);

    let Some(values) = values.filter(|values| !values.is_empty()) else {
        // A pack with no values loads, appears in the palette and inserts
        // nothing. The counter would read 0/0 and say nothing about why.
        return vec![LintProblem::new(RuleCode::PackWithoutValues)];
    };

    // Every identifier in the file, gathered before the walk. A retired value may
    // point at a successor written below it, and a check that only looked
    // backwards would report a correct file as broken.
    let known: HashSet<&str> = values
        .iter()
        .filter_map(|table| table.get("id").and_then(Item::as_str))
        .collect();

    // Whether this pack has begun crediting its values one at a time - the
    // condition W033 turns on. See the reasoning where that rule is applied.
    let attributed_one_by_one = values.iter().any(|table| table.contains_key("source"));

    // What each value inserts, against the first value that inserted it. Filled
    // as the walk goes, so the value reported is always the later of the two -
    // the one somebody added, rather than the one that was already right.
    let mut bodies: HashMap<BodyKey, String> = HashMap::new();

    let mut problems = Vec::new();
    for entry in entries(text, values, "values") {
        let table = entry.table;
        let mut found = entry.missing(&REQUIRED_VALUE_FIELDS);
        found.extend(check_text_is_there(table));
        found.extend(check_field_kinds(text, table.iter()));
        found.extend(entry.check_identifier(seen));
        found.extend(check_successor(table, &known));
        found.extend(check_repeated_body(&entry, &mut bodies));
        found.extend(check_body(text, table));
        found.extend(check_fields(text, table));
        found.extend(check_keys(text, table, &VALUE_KEYS, ""));
        found.extend(check_risk(text, table));
        found.extend(check_description(text, table, pack, attributed_one_by_one));
        found.extend(check_prose(text, table));
        problems.extend(entry.claim(found));
    }
    problems
}

/// E003 for the text itself.
///
/// A value written out in the file must carry the text. A generated value
/// carries a recipe instead, and the rules covering that live elsewhere in
/// the register - so this asks only about the default kind.
fn check_text_is_there(table: &Table) -> Option<LintProblem> {
    let is_literal = table
        .get("type")
        .and_then(Item::as_str)
        .is_none_or(|declared| declared == "literal");
    (is_literal && !table.contains_key("value"))
        .then(|| LintProblem::new(RuleCode::MissingRequiredField).about("value"))
}

/// E015: a retired value whose successor is not in this pack.
///
/// The successor of a retired value is named by a bare identifier from this
/// same pack. The format defines succession nowhere else, so a reference
/// carrying a pack name is an unknown identifier here rather than a
/// reference this build silently declines to follow.
fn check_successor(table: &Table, known: &HashSet<&str>) -> Option<LintProblem> {
    let target = table.get("replaced_by").and_then(Item::as_str)?;
    (!known.contains(target)).then(|| LintProblem::new(RuleCode::ReplacedByUnknownId).about(target))
}

/// E016: this value inserts exactly what an earlier one inserts.
fn check_repeated_body(
    entry: &Entry<'_>,
    bodies: &mut HashMap<BodyKey, String>,
) -> Option<LintProblem> {
    let earlier = bodies.insert(body_key(entry.table)?, entry.identity.clone())?;
    Some(LintProblem::new(RuleCode::DuplicateValueBody).about(earlier))
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use crate::toml_pack::check;
    use crate::toml_pack::test_kit::{
        GOOD, LATER_VALUE, PACK_ID, codes, line_of, one_of, with_second_value,
    };
    use nkb_core::lint::RuleCode;

    #[test]
    fn a_pack_with_no_values_is_reported() {
        let text = GOOD.replace("[[values]]", "[[unused]]");
        assert!(codes(&text).contains(&"E008"));
    }

    #[test]
    fn an_empty_values_array_counts_as_no_values() {
        // The degenerate but legal shape: the key exists and holds nothing. A
        // check written as "is the key present" would pass this and load a pack
        // that inserts nothing.
        //
        // Written out rather than patched from GOOD on purpose. Replacing the
        // table header there moves every following key into the pack table, which
        // produces a duplicate key and a parse error - so the test would have
        // passed or failed for a reason that has nothing to do with this rule.
        let text = concat!(
            "format = 1\n",
            "values = []\n",
            "\n",
            "[pack]\n",
            "id = \"whitespace\"\n",
            "name = \"Whitespace\"\n",
            "description = \"Characters that occupy space, or claim to.\"\n",
            "version = \"1.0\"\n",
            "updated = 2026-09-06\n",
            "license = \"CC-BY-4.0\"\n",
            "authors = [\"Naughty Keyboard\"]\n",
            "language = \"en\"\n",
            "tags = [\"probe\"]\n",
        );
        assert_eq!(codes(text), vec!["E008"], "{:?}", check(text, PACK_ID));
    }

    #[test]
    fn a_value_missing_a_required_field_is_reported_against_its_id() {
        let text = GOOD.replace("name = \"Trailing space\"\n", "");
        let problems = check(&text, PACK_ID);
        let found = problems
            .iter()
            .find(|p| p.owner.as_deref() == Some("trailing-space"))
            .expect("the value's missing name must be reported");
        assert_eq!(found.code.as_str(), "E003");
        assert_eq!(found.subject.as_deref(), Some("name"));
    }

    #[test]
    fn a_literal_value_without_the_value_field_is_reported() {
        let text = GOOD.replace("value = \"Kowalski\\u0020\"\n", "");
        let problems = check(&text, PACK_ID);
        assert!(
            problems
                .iter()
                .any(|p| p.subject.as_deref() == Some("value")),
            "{problems:?}"
        );
    }

    #[test]
    fn an_empty_string_is_a_value_and_not_a_missing_field() {
        // The boundary between "left blank" and "filled in" is one of the most
        // confused things in validation, which makes the empty string a real test
        // case. A validator written by reflex rejects it.
        let text = GOOD.replace("value = \"Kowalski\\u0020\"", "value = \"\"");
        assert!(codes(&text).is_empty(), "{:?}", check(&text, PACK_ID));
    }

    #[test]
    fn a_generated_value_is_not_asked_for_a_value_field() {
        // A repeat value carries a recipe instead of text, and demanding the text
        // would make every length bomb in the catalogue unwritable.
        let text = GOOD.replace(
            "value = \"Kowalski\\u0020\"\n",
            "type = \"repeat\"\nunit = \"a\"\ncount = 100000\n",
        );
        assert!(codes(&text).is_empty(), "{:?}", check(&text, PACK_ID));
    }

    #[test]
    fn a_field_kind_outside_the_closed_list_is_refused() {
        let text = GOOD.replace(
            "since = \"1.0\"\n",
            "fields = [\"e-mail\"]\nsince = \"1.0\"\n",
        );
        let problems = check(&text, PACK_ID);
        let found = problems
            .iter()
            .find(|p| p.code == RuleCode::FieldOutsideVocabulary)
            .expect("E028 must be reported");
        assert_eq!(found.subject.as_deref(), Some("e-mail"));
        assert_eq!(
            found.line,
            Some(line_of(&text, "fields = ")),
            "an editor jumps to the word, not to the top of the value"
        );
    }

    #[test]
    fn two_values_that_insert_the_same_thing_are_refused_and_the_later_one_is_named() {
        // 🔴 Found by accident rather than by review: writing the first real pack,
        // one value lost an escape and became byte-identical to the value above
        // it. The validator said nothing, and a pack claiming twelve test values
        // carried eleven. E011 is about identifiers. This is about what they
        // stand for.
        let text = with_second_value("value = \"Kowalski\\u0020\"\n");
        let problems = check(&text, PACK_ID);
        let found = problems
            .iter()
            .find(|p| p.code == RuleCode::DuplicateValueBody)
            .expect("E016 must be reported");
        assert_eq!(
            found.owner.as_deref(),
            Some("second"),
            "the later value is the one somebody added, so it is the one to fix"
        );
        assert_eq!(found.subject.as_deref(), Some("trailing-space"));
    }

    #[test]
    fn the_same_value_written_two_ways_is_still_the_same_value() {
        // The decision this test exists for: the comparison happens after
        // parsing. What reaches somebody else's field is what decides, not how it
        // was typed - so the four digit escape for a newline and the one letter
        // escape for the same newline are one value spelled twice.
        //
        // Both spellings are escapes, so nothing else fires and the E016 below is
        // the only reason this file is refused.
        let text = with_second_value("value = \"a\\nb\"\n")
            .replace("value = \"Kowalski\\u0020\"\n", "value = \"a\\u000Ab\"\n");
        assert_eq!(codes(&text), vec!["E016"], "{:?}", check(&text, PACK_ID));
    }

    #[test]
    fn two_generated_values_are_compared_by_their_recipe() {
        let same = with_second_value("type = \"repeat\"\nunit = \"a\"\ncount = 5\n").replace(
            "value = \"Kowalski\\u0020\"\n",
            "type = \"repeat\"\nunit = \"a\"\ncount = 5\n",
        );
        assert!(
            codes(&same).contains(&"E016"),
            "{:?}",
            check(&same, PACK_ID)
        );

        let different = with_second_value("type = \"repeat\"\nunit = \"a\"\ncount = 6\n").replace(
            "value = \"Kowalski\\u0020\"\n",
            "type = \"repeat\"\nunit = \"a\"\ncount = 5\n",
        );
        assert!(
            !codes(&different).contains(&"E016"),
            "{:?}",
            check(&different, PACK_ID)
        );
    }

    #[test]
    fn a_literal_and_a_generator_producing_the_same_text_are_not_compared() {
        // The limit of the rule, stated as a test rather than left to be
        // discovered. Comparing these would mean building the text, and a
        // generator describes up to a million characters from one line - the tool
        // measures a length bomb without setting it off, and this rule does not
        // get to be the exception.
        let text = with_second_value("type = \"repeat\"\nunit = \"a\"\ncount = 3\n")
            .replace("value = \"Kowalski\\u0020\"\n", "value = \"aaa\"\n");
        assert!(
            !codes(&text).contains(&"E016"),
            "{:?}",
            check(&text, PACK_ID)
        );
    }

    #[test]
    fn two_values_with_no_body_are_two_missing_fields_and_not_a_duplicate() {
        // Both of them, not one. A single bodiless value has nothing to collide
        // with, so a test written that way passes even when the rule treats an
        // absent value as an empty one - measured by mutation, which survived it.
        //
        // The distinction matters because the repairs are opposite: E003 says
        // fill this in, E016 says delete one of the two. A reader sent to delete
        // a value that only needed writing loses the value.
        let text = with_second_value("")
            + "\n[[values]]\nid = \"third\"\nname = \"Third\"\n\
             breaks = \"A third entry with nothing to insert, so that two of them are missing it.\"\n\
             expect = \"Reported as a missing field, once for each.\"\nsince = \"1.0\"\n";
        let reported = codes(&text);
        assert!(reported.contains(&"E003"), "{reported:?}");
        assert!(!reported.contains(&"E016"), "{reported:?}");
    }

    #[test]
    fn two_deliberately_empty_values_are_a_duplicate() {
        // The other side of the same line. An empty value is a real test case -
        // the boundary between "field empty" and "field filled" is one of the
        // most often confused things in validation, and the format says so - and
        // two of them are as redundant as any other pair.
        let text = with_second_value("value = \"\"\n")
            .replace("value = \"Kowalski\\u0020\"\n", "value = \"\"\n");
        assert!(
            codes(&text).contains(&"E016"),
            "{:?}",
            check(&text, PACK_ID)
        );
    }

    #[test]
    fn a_field_kind_inside_the_list_passes() {
        let text = GOOD.replace(
            "since = \"1.0\"\n",
            "fields = [\"email\", \"any\"]\nsince = \"1.0\"\n",
        );
        assert!(codes(&text).is_empty(), "{:?}", check(&text, PACK_ID));
    }

    const SINCE: &str = "since = \"1.0\"\n";
    const REPLACED_BY_LATER: &str = "replaced_by = \"successor\"\n";
    const REPLACED_BY_OTHER_PACK: &str = "replaced_by = \"other-pack/successor\"\n";

    #[test]
    fn a_successor_declared_further_down_the_file_resolves() {
        // The reason the identifiers are gathered before the walk. A check that
        // only looked backwards would report a correct file as broken.
        let text = GOOD.replace(SINCE, &format!("{SINCE}{REPLACED_BY_LATER}")) + LATER_VALUE;
        assert!(
            !codes(&text).contains(&"E015"),
            "{:?}",
            check(&text, PACK_ID)
        );
    }

    #[test]
    fn a_successor_named_with_another_pack_is_an_unknown_identifier_here() {
        // The format defines succession within a pack and nowhere else. Letting
        // this form through would make the rule unenforceable in silence, which
        // is the failure this tool exists to find in other people's software.
        let text = GOOD.replace(SINCE, &format!("{SINCE}{REPLACED_BY_OTHER_PACK}"));
        let found = one_of(&text, RuleCode::ReplacedByUnknownId);
        assert_eq!(found.subject.as_deref(), Some("other-pack/successor"));
    }
}
