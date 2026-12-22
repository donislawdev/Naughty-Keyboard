//! Reading a pack file, and the rules that only a parsed file can answer.
//!
//! # Why this parses into the immutable document and not the editable one
//!
//! Measured against toml_edit 0.25.13, not recalled: the editable document
//! reports no source position at all, while the immutable one reports a byte
//! range for every item. A validator whose output has no line numbers sends a
//! contributor to find the problem by eye, so the choice between the two types
//! is the difference between a usable report and a shrug.
//!
//! The editable document is the right one for writing a pack back out. It is the
//! wrong one for reading a pack in, and the two jobs live in different places.
//!
//! # Why some rules are checked against the raw file rather than the parsed value
//!
//! Also measured: rendering a parsed value back out rewrites it. A value written
//! with single quotes comes back with double ones, and an escape sequence comes
//! back as the character it stood for. Both are correct behaviour for an editor
//! and useless for a validator, because the escaping rules of this format are
//! rules about how a value is *written*. Those rules therefore read the raw slice
//! of the file that a span points at - which was measured to be faithful.
//!
//! # Where each rule stands
//!
//! This file reads the document, asks every rule in a fixed order and answers
//! the port. The rules stand by the table they are about: `header` for `[pack]`,
//! `value` and `pair` for the two lists, `translation` for a file that carries
//! prose alone. What several of them share is in `entry` (one item of a list) and
//! `fields` (any table at all), and what a value inserts is in `body`.

mod body;
mod entry;
mod fields;
mod header;
mod next_date;
mod pair;
mod prose;
#[cfg(test)]
mod test_kit;
mod translation;
mod value;

#[cfg(test)]
pub(crate) use header::PACK_KEYS;
pub(crate) use next_date::rule_of;
#[cfg(test)]
pub(crate) use pair::PAIR_KEYS;
#[cfg(test)]
pub(crate) use value::VALUE_KEYS;

use nkb_app::{Date, PackFormat, TranslationCheck, TranslationTarget};
use nkb_core::lint::{LintProblem, RuleCode};
use nkb_core::source_text::SourceText;
use std::collections::HashSet;
use toml_edit::{Document, Table};

use crate::canonical;
use fields::{check_field_kinds, span_line};
use header::{check_header, pack_context};
use pair::check_pairs;
use translation::check_translation_file;
use value::check_values;

/// The file format version this build understands.
///
/// A file declaring a newer one is refused rather than read hopefully. That is
/// the entire purpose of the field, and it costs one line to honour.
pub const SUPPORTED_FORMAT: i64 = 1;

/// Keys allowed at the top level of any pack file.
///
/// A source pack uses the first three. A translation file uses `translates` and
/// `language` instead of `pack` and `values`, so both shapes appear here, and
/// the rules of `translation` tell the two apart.
const TOP_LEVEL_KEYS: [&str; 6] = [
    "format",
    "pack",
    "values",
    "pairs",
    "translates",
    "language",
];

/// Checks everything that needs the file parsed.
///
/// Returns every problem it finds rather than the first, because a contributor
/// who gets one problem per run turns five minutes of fixing into five rounds of
/// it. The single exception is a file that does not parse: there is nothing to
/// look inside, so that one problem is returned alone.
#[must_use]
pub fn check(file: &str, expected_id: &str) -> Vec<LintProblem> {
    // The index is built once, here, and everything below is handed it. Counting
    // newlines per question made the validator quadratic - OBS-98.
    let text = &SourceText::new(file);

    let document: Document<String> = match file.parse() {
        Ok(document) => document,
        Err(error) => {
            let line = error.span().map_or(1, |span| text.line(span.start));
            return vec![
                LintProblem::new(RuleCode::NotValidToml)
                    .at(line)
                    .about(error.message().replace('\n', " ")),
            ];
        }
    };

    let root = document.as_table();
    let mut problems = check_format(text, root);
    problems.extend(check_top_level_keys(text, root));

    // W064 asks about the file rather than about the pack inside it, so it is
    // answered before the shapes part company: a translation is written by the
    // same people, reviewed in the same pull request, and formatted by the same
    // command.
    problems.extend(check_canonical(text));

    // A translation file has a different shape on purpose: it carries no values
    // and only the prose half of the pack table. Applying the source pack rules
    // to it would report a correct file as broken - a partial translation is
    // normal, and a missing description falls back to English in silence.
    if root.contains_key("translates") {
        problems.extend(check_translation_file(text, root));
        return problems;
    }

    // The kinds first, and the reason is the ordering rather than the rule. A
    // field of a kind the format cannot read is invisible to every check after
    // this one, so without E009 those checks would either stay silent or report
    // the field as missing - and a field written down is not a field forgotten.
    problems.extend(check_root_kinds(text, root));
    problems.extend(check_header(text, root, expected_id));

    let context = pack_context(root);
    // One namespace for both, gathered before either walk. A pair is cited the
    // same way a value is, so an identifier taken by one may not be taken by the
    // other - and a pair may be written above the values it joins.
    let mut seen: HashSet<&str> = HashSet::new();
    problems.extend(check_values(text, root, &context, &mut seen));
    problems.extend(check_pairs(text, root, &context, &mut seen));
    problems
}

/// E001: the file format version, missing or newer than this build.
fn check_format(text: &SourceText<'_>, root: &Table) -> Vec<LintProblem> {
    let Some(item) = root.get("format") else {
        // No position to point at - the key is missing from the whole file - so
        // this problem names the file rather than a line inside it.
        return vec![LintProblem::new(RuleCode::MissingOrUnsupportedFormat)];
    };

    let line = span_line(text, item);
    let declared = item.as_value().and_then(toml_edit::Value::as_integer);

    match declared {
        Some(SUPPORTED_FORMAT) => Vec::new(),
        Some(other) => vec![
            LintProblem::new(RuleCode::MissingOrUnsupportedFormat)
                .at(line)
                .about(other.to_string()),
        ],
        None => vec![LintProblem::new(RuleCode::MissingOrUnsupportedFormat).at(line)],
    }
}

/// E002: a top level key that is not part of the format.
///
/// Almost always a typo in a key that is part of it, which is why silence here is
/// worse than noise: the field the author meant to set was never set, and the
/// pack ships with a default nobody chose.
fn check_top_level_keys(text: &SourceText<'_>, root: &Table) -> Vec<LintProblem> {
    root.iter()
        .filter(|(key, _)| !TOP_LEVEL_KEYS.contains(key))
        .map(|(key, item)| {
            LintProblem::new(RuleCode::UnknownKey)
                .at(span_line(text, item))
                .about(key)
        })
        .collect()
}

/// E009 over the root of a file, a pack or a translation.
///
/// Only the keys that belong there. A stray top level key is E002's finding, and
/// judging its kind as well would put two codes on one typo.
fn check_root_kinds(text: &SourceText<'_>, root: &Table) -> Vec<LintProblem> {
    check_field_kinds(
        text,
        root.iter().filter(|(key, _)| TOP_LEVEL_KEYS.contains(key)),
    )
}

/// W064: the file is not written the way `nkb fmt` writes it.
///
/// The point is what it buys a reviewer, not tidiness: with it, a difference in
/// a pull request is always a difference of content. Without it, half the
/// comments on a contribution are about where an equals sign sits.
///
/// Reported against the first line that differs rather than against the file, so
/// a build log stays jumpable - and because "somewhere in this file" is the kind
/// of message people learn to skip.
fn check_canonical(text: &SourceText<'_>) -> Vec<LintProblem> {
    let Some(canonical) = canonical::render(text.as_str()) else {
        // Not TOML at all. E004 has already said so, and calling a file nobody
        // could read badly formatted would invent a second finding out of the
        // first one.
        return Vec::new();
    };
    if canonical == text.as_str() {
        return Vec::new();
    }

    // Counting from one, like every other line number in this validator. A file
    // that only differs past its last common line points at that line: the
    // difference is there, in what does or does not follow it.
    let line = text
        .as_str()
        .lines()
        .zip(canonical.lines())
        .position(|(had, wanted)| had != wanted)
        .unwrap_or_else(|| text.as_str().lines().count().saturating_sub(1));

    vec![LintProblem::new(RuleCode::FileNotCanonical).at(u32::try_from(line + 1).unwrap_or(1))]
}

/// The pack format as this build reads it, satisfying the port the layer above
/// declares.
///
/// A unit struct because there is nothing to configure: which parser, which
/// version of the specification and which subset of it are properties of this
/// build rather than of a run.
#[derive(Debug, Clone, Copy, Default)]
pub struct TomlPackFormat;

impl PackFormat for TomlPackFormat {
    /// The pack this file describes. Lives in `read_pack.rs`, because reading a
    /// file to obey it and reading a file to fault it are two different habits
    /// and mixing them in one module makes both harder to trust.
    fn parse(&self, text: &str) -> Option<nkb_core::pack::Pack> {
        crate::read_pack::parse(text)
    }

    fn check(&self, text: &str, expected_id: &str) -> Vec<LintProblem> {
        check(text, expected_id)
    }

    fn translated_pack(&self, text: &str) -> TranslationTarget {
        translation::target_of(text)
    }

    fn canonical(&self, text: &str) -> Option<String> {
        canonical::render(text)
    }

    fn same_insertions(&self, before: &str, after: &str) -> bool {
        canonical::same_insertions(before, after)
    }

    fn skeleton(&self, id: &str, today: Date) -> String {
        crate::skeleton::for_pack(id, today)
    }

    fn check_translation(&self, text: &str, translated: &str) -> TranslationCheck {
        translation::compared(text, translated)
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use crate::toml_pack::check;
    use crate::toml_pack::test_kit::{GOOD, PACK_ID, codes, one_of, with_pack_field};
    use nkb_core::lint::RuleCode;

    /// Every rule, W064 included. Used by the tests that are about the shape.
    fn all_codes(text: &str) -> Vec<&'static str> {
        check(text, PACK_ID)
            .iter()
            .map(|p| p.code.as_str())
            .collect()
    }

    #[test]
    fn the_filter_above_hides_a_rule_that_is_still_alive() {
        // 🔴 The guard on the helper. A filter in a test helper is exactly how a
        // rule quietly stops working, so the rule it filters is asserted here
        // through the path that does not filter.
        //
        // GOOD is written with one space before each equals sign rather than
        // lined up, so it is not canonical - which is what makes it usable as a
        // fixture for everything else and what makes it the right witness here.
        assert!(
            all_codes(GOOD).contains(&"W064"),
            "GOOD stopped being a witness for W064: {:?}",
            all_codes(GOOD)
        );
        assert!(
            !codes(GOOD).contains(&"W064"),
            "the filter stopped filtering"
        );
    }

    #[test]
    fn a_complete_file_produces_nothing() {
        assert!(codes(GOOD).is_empty(), "{:?}", check(GOOD, PACK_ID));
    }

    #[test]
    fn a_file_that_does_not_parse_reports_that_alone_and_says_where() {
        // The one rule that stops the run: there is nothing to look inside.
        let text = "format = 1\n\n[[values]]\nvalue = no\n";
        let problems = check(text, PACK_ID);
        assert_eq!(problems.len(), 1);
        assert_eq!(problems[0].code.as_str(), "E004");
        assert_eq!(problems[0].line, Some(4));
        assert!(problems[0].subject.is_some(), "the parser message is kept");
    }

    #[test]
    fn a_missing_format_key_is_reported_against_the_file_not_a_line() {
        let text = GOOD.replace("format = 1\n", "");
        let problems = check(&text, PACK_ID);
        let format_problem = problems
            .iter()
            .find(|p| p.code == RuleCode::MissingOrUnsupportedFormat)
            .expect("E001 must be reported");
        assert_eq!(format_problem.line, None);
    }

    #[test]
    fn a_newer_format_is_refused_and_the_number_is_kept() {
        let text = GOOD.replace("format = 1", "format = 2");
        let problems = check(&text, PACK_ID);
        let found = problems
            .iter()
            .find(|p| p.code == RuleCode::MissingOrUnsupportedFormat)
            .expect("E001 must be reported");
        assert_eq!(found.subject.as_deref(), Some("2"));
        assert_eq!(found.line, Some(1));
    }

    #[test]
    fn a_format_that_is_not_a_number_is_refused_too() {
        // Quoting the version turns it into text, which no comparison against a
        // supported version can answer. Accepting it would mean reading a file of
        // unknown shape as if it were ours.
        let text = GOOD.replace("format = 1", "format = \"1\"");
        assert!(codes(&text).contains(&"E001"));
    }

    #[test]
    fn an_unknown_top_level_key_is_named() {
        let text = GOOD.replace("format = 1\n", "format = 1\npacks = \"typo\"\n");
        let problems = check(&text, PACK_ID);
        let found = problems
            .iter()
            .find(|p| p.code == RuleCode::UnknownKey)
            .expect("E002 must be reported");
        assert_eq!(found.subject.as_deref(), Some("packs"));
        assert_eq!(found.line, Some(2));
    }

    #[test]
    fn every_problem_it_can_find_comes_out_of_one_run() {
        // Five minutes of fixing rather than five rounds of it.
        let text = concat!(
            "stray = 1\n",
            "[pack]\n",
            "id = \"a\"\n",
            "[[values]]\n",
            "id = \"b\"\n",
        );
        let mut found = codes(text);
        found.sort_unstable();
        found.dedup();
        // Seven rules from five different families, out of one file, in one run.
        assert_eq!(
            found,
            vec!["E001", "E002", "E003", "E010", "E030", "W032", "W061"]
        );
    }

    #[test]
    fn an_unknown_key_is_refused_in_every_table_the_format_defines() {
        // 🔴 One test per level, and the reason is the blind spot rather than
        // thoroughness. The file suite compares a set of codes, and E002 already
        // fires from the value level in another file - so narrowing this rule back
        // to one table would pass the whole suite unnoticed. Measured by mutation:
        // three of the four levels survived until this test existed.
        //
        // The vocabularies come from the specification's own tables. A list short
        // by one field turns a correct pack into a refused one, which is the worse
        // of the two failures.
        let pack_level = with_pack_field("verison = \"1.0\"\n");
        let found = one_of(&pack_level, RuleCode::UnknownKey);
        assert_eq!(found.subject.as_deref(), Some("verison"));
        assert_eq!(found.owner.as_deref(), Some("pack"));

        let value_level = GOOD.replace("since = \"1.0\"\n", "tgas = [\"yaml\"]\nsince = \"1.0\"\n");
        let found = one_of(&value_level, RuleCode::UnknownKey);
        assert_eq!(found.subject.as_deref(), Some("tgas"));
        assert_eq!(found.owner.as_deref(), Some("trailing-space"));

        let pair_level = format!(
            "{GOOD}\n[[pairs]]\nid = \"the-pair\"\nname = \"The pair\"\nrelation = \"identity\"\n\
             a = \"trailing-space\"\nb = \"trailing-space\"\nsince = \"1.0\"\nnotes = \"x\"\n\
             breaks = \"Two spellings that nobody can tell apart anywhere in the interface.\"\n\
             expect = \"Refused, or kept apart consistently.\"\n"
        );
        let found = one_of(&pair_level, RuleCode::UnknownKey);
        assert_eq!(found.subject.as_deref(), Some("notes"));
        assert_eq!(found.owner.as_deref(), Some("the-pair"));
    }
}
