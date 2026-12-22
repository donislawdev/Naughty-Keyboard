//! One entry of a list of the file, `[[values]]` or `[[pairs]]`: what every
//! problem found in it says about where it is, and the rules a value and a pair
//! share because both are cited by an identifier and explained by a sentence.

use nkb_core::description::{self, BreaksFault};
use nkb_core::identity::is_value_id;
use nkb_core::lint::{LintProblem, RuleCode};
use nkb_core::source_text::SourceText;
use std::collections::HashSet;
use toml_edit::{ArrayOfTables, Item, Table};

use super::fields::span_line;
use super::header::PackContext;

/// One entry, with the line it starts on and the name its problems go by.
pub(super) struct Entry<'a> {
    pub(super) table: &'a Table,
    /// The identifier, or the place in the list where there is none.
    pub(super) identity: String,
    id: Option<&'a str>,
    line: u32,
}

/// Every entry of one list, in the order of the file. `name` is the list's, for
/// the entries that have no identifier of their own.
pub(super) fn entries<'a>(
    text: &SourceText<'_>,
    list: &'a ArrayOfTables,
    name: &str,
) -> impl Iterator<Item = Entry<'a>> {
    list.iter().enumerate().map(move |(index, table)| {
        let id = table.get("id").and_then(Item::as_str);
        Entry {
            table,
            // An entry with no identifier is named by its place in the file.
            // Counting problems here instead of entries, as this once did,
            // produces a number that looks like a position and is not one.
            identity: id.map_or_else(|| format!("{name}[{index}]"), ToOwned::to_owned),
            id,
            line: table.span().map_or(1, |span| text.line(span.start)),
        }
    })
}

impl<'a> Entry<'a> {
    /// E011 and E012: an identifier already taken in this file, and one outside
    /// the alphabet. An entry with no identifier is E003's finding.
    pub(super) fn check_identifier(&self, seen: &mut HashSet<&'a str>) -> Vec<LintProblem> {
        let mut problems = Vec::new();
        if let Some(id) = self.id {
            if !seen.insert(id) {
                problems.push(LintProblem::new(RuleCode::DuplicateValueId).about(id));
            }
            if !is_value_id(id) {
                problems.push(LintProblem::new(RuleCode::ValueIdMalformed).about(id));
            }
        }
        problems
    }

    /// E003, for each of the `required` fields this entry does not have.
    pub(super) fn missing(&self, required: &[&str]) -> Vec<LintProblem> {
        required
            .iter()
            .filter(|field| !self.table.contains_key(field))
            .map(|field| LintProblem::new(RuleCode::MissingRequiredField).about(*field))
            .collect()
    }

    /// The problems found in this entry, each with its name, and with its line
    /// where the rule had no line of its own to give.
    pub(super) fn claim(&self, found: Vec<LintProblem>) -> impl Iterator<Item = LintProblem> {
        found.into_iter().map(|mut problem| {
            problem.line = problem.line.or(Some(self.line));
            problem.owner = Some(self.identity.clone());
            problem
        })
    }
}

/// E030, E031, W032, W033 and W034: the half of a value that explains it.
///
/// 🔴 E031 is the sentence rule from `product-spec.md`, and it is the reason this
/// module exists at all. Everywhere else that rule is editorial policy, which is
/// another way of saying it holds while somebody remembers it.
pub(super) fn check_description(
    text: &SourceText<'_>,
    table: &Table,
    pack: &PackContext,
    values_are_attributed_one_by_one: bool,
) -> Vec<LintProblem> {
    let mut problems = Vec::new();

    if let Some(item) = table.get("breaks") {
        // A `breaks` that is present but is not text goes unjudged here. No rule
        // in the set covers a field of the wrong type, for any field, and
        // inventing a code for this one would be inventing a rule.
        if let Some(breaks) = item.as_str() {
            // On the line of the sentence, which is what the reader rewrites.
            let line = span_line(text, item);
            let name = table.get("name").and_then(Item::as_str);
            match description::check_breaks(breaks, name) {
                Some(BreaksFault::TooShort { code_points }) => problems.push(
                    LintProblem::new(RuleCode::BreaksTooShortOrEchoesName)
                        .at(line)
                        .about(code_points.to_string()),
                ),
                Some(BreaksFault::EchoesName) => problems.push(
                    LintProblem::new(RuleCode::BreaksTooShortOrEchoesName)
                        .at(line)
                        .about("name"),
                ),
                None => {}
            }

            // A file that declares another language has already said its
            // descriptions are not English. Warning there would be arguing with
            // the author about something the author already told us.
            if pack.language.is_none_or(|language| language == "en")
                && !description::looks_english(breaks)
            {
                problems.push(
                    LintProblem::new(RuleCode::BreaksProbablyNotEnglish)
                        .at(line)
                        .about("breaks"),
                );
            }
        }
    } else {
        problems.push(LintProblem::new(RuleCode::MissingBreaks).about("breaks"));
    }

    if !table.contains_key("expect") {
        problems.push(LintProblem::new(RuleCode::MissingExpect).about("expect"));
    }

    // W033 asks about attribution that has gone patchy. A pack naming one source
    // for everything is already attributed, and the format says so: an absent
    // `source` on a value inherits the pack's. Warning on every value of such a
    // pack would argue with that default. Warning is worth it once the pack has
    // started attributing values one by one, because from that point inheritance
    // credits somebody's work for values that may not have come from them.
    if pack.declares_source && values_are_attributed_one_by_one && !table.contains_key("source") {
        problems.push(LintProblem::new(RuleCode::ValueWithoutSourceInSourcedPack).about("source"));
    }

    problems
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use crate::toml_pack::check;
    use crate::toml_pack::test_kit::{
        GOOD, PACK_ID, QQ, SECOND_VALUE_WITH_SOURCE, codes, line_of, one_of,
    };
    use nkb_core::lint::RuleCode;

    #[test]
    fn a_value_without_an_id_is_still_reported_rather_than_skipped() {
        // The identity used for reporting comes from the value itself, so a value
        // missing exactly that field is the case where a naive implementation
        // reports nothing at all.
        let text = GOOD.replace("id = \"trailing-space\"\n", "");
        let problems = check(&text, PACK_ID);
        assert!(
            problems.iter().any(|p| p.subject.as_deref() == Some("id")),
            "{problems:?}"
        );
    }

    #[test]
    fn a_short_breaks_is_reported_on_the_line_of_the_sentence() {
        let text = GOOD.replace(
            "breaks = \"Sorting puts the record at the top of every list, and an exact match against the trimmed name finds nothing.\"\n",
            "breaks = \"Breaks the login.\"\n",
        );
        assert_ne!(text, GOOD, "the breaks line of the good file moved");
        let found = check(&text, PACK_ID)
            .into_iter()
            .find(|p| p.code == RuleCode::BreaksTooShortOrEchoesName)
            .expect("E031 must be reported");
        assert_eq!(found.line, Some(line_of(&text, "breaks = ")));
    }

    const QLANG: &str = "language = \"";
    const LANG_LINE: &str = "language = \"en\"\n";
    const BREAKS_LINE: &str = "breaks = \"Sorting puts the record at the top of every list, and an exact match against the trimmed name finds nothing.\"\n";
    const SHORT_BREAKS: &str = "breaks = \"It breaks the export.\"\n";
    const POLISH_BREAKS: &str = "breaks = \"Parsery czytaja niecytowane no jako wartosc logiczna falsz, przez co lista krajow zamienia Norwegie.\"\n";
    const NUMERIC_BREAKS: &str = "breaks = 42\n";
    const PACK_SOURCE: &str = "source = \"https://example.invalid/collection\"\n";
    const SECOND_VALUE: &str = "\n[[values]]\nid = \"trailing-space\"\nname = \"Again\"\nvalue = \"again\"\nbreaks = \"Nothing on its own - this value only exists so the file is otherwise complete.\"\nexpect = \"Nothing at all.\"\nsince = \"1.0\"\n";

    #[test]
    fn the_second_value_to_take_an_identifier_is_the_one_reported() {
        // The first use is not the mistake. Reporting it would send the reader to
        // rename the value that was there first.
        let text = GOOD.to_owned() + SECOND_VALUE;
        let found = one_of(&text, RuleCode::DuplicateValueId);
        assert_eq!(found.subject.as_deref(), Some("trailing-space"));
        assert!(found.line.is_some_and(|line| line > 15), "{found:?}");
    }

    #[test]
    fn a_description_too_short_names_the_value_and_the_length_it_found() {
        let text = GOOD.replace(BREAKS_LINE, SHORT_BREAKS);
        let found = one_of(&text, RuleCode::BreaksTooShortOrEchoesName);
        assert_eq!(found.owner.as_deref(), Some("trailing-space"));
        assert_eq!(found.subject.as_deref(), Some("21"));
    }

    #[test]
    fn a_description_is_only_judged_for_english_where_the_pack_claims_english() {
        // A file declaring another language has already said its descriptions are
        // not English. Warning there argues with the author about something the
        // author already told us.
        let text = GOOD.replace(BREAKS_LINE, POLISH_BREAKS);
        assert!(
            codes(&text).contains(&"W034"),
            "{:?}",
            check(&text, PACK_ID)
        );

        let declared = text.replace(&format!("{QLANG}en{QQ}"), &format!("{QLANG}pl{QQ}"));
        assert!(
            !codes(&declared).contains(&"W034"),
            "{:?}",
            check(&declared, PACK_ID)
        );
    }

    #[test]
    fn a_pack_naming_one_source_for_everything_is_not_warned_about() {
        // The format says an absent `source` on a value inherits the pack's.
        // Warning on every value of such a pack would argue with that default.
        let text = GOOD.replace(LANG_LINE, &format!("{LANG_LINE}{PACK_SOURCE}"));
        assert!(
            !codes(&text).contains(&"W033"),
            "{:?}",
            check(&text, PACK_ID)
        );

        // Once one value is credited on its own, inheritance starts crediting
        // somebody for work that may not be theirs, and the warning earns itself.
        let patchy = text.clone() + SECOND_VALUE_WITH_SOURCE;
        assert!(
            codes(&patchy).contains(&"W033"),
            "{:?}",
            check(&patchy, PACK_ID)
        );
    }

    #[test]
    fn a_description_that_is_not_text_is_reported_instead_of_passed_over() {
        // This test used to record a silence: `breaks = 42` produced nothing at
        // all. A field written down and unreadable is worse than a field left
        // out, because it looks filled in.
        let text = GOOD.replace(BREAKS_LINE, NUMERIC_BREAKS);
        let found = one_of(&text, RuleCode::FieldOfUnusableType);
        assert_eq!(found.subject.as_deref(), Some("breaks"));
        assert_eq!(found.owner.as_deref(), Some("trailing-space"));

        // And the rule that reads the field stays quiet, because as far as it
        // can tell the field is not there. One mistake, one code.
        assert!(
            !codes(&text).contains(&"E030"),
            "{:?}",
            check(&text, PACK_ID)
        );
    }
}
