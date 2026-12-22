//! A translation file: prose for a pack that lies in another file, and nothing
//! that decides what gets inserted.

use nkb_app::{TranslationCheck, TranslationTarget};
use nkb_core::identity::is_pack_id;
use nkb_core::lint::{LintProblem, RuleCode};
use nkb_core::source_text::SourceText;
use std::collections::HashSet;
use toml_edit::{Document, Item, Table, TableLike};

use super::check_root_kinds;
use super::fields::{check_field_kinds, check_keys, span_line};
use super::prose::check_prose;

/// What a translation may carry in `[pack]`, from `pack-format.md` 10.
const TRANSLATION_PACK_KEYS: [&str; 2] = ["name", "description"];

/// What a translation may carry per entry.
///
/// Three, and the shortness is the rule rather than an oversight: a translation
/// changes prose and nothing else. E050 refuses the four fields that decide what
/// gets inserted. This refuses everything else the format did not put here,
/// including fields that are harmless in a source pack.
const TRANSLATION_ENTRY_KEYS: [&str; 3] = ["name", "breaks", "expect"];

/// The fields that decide what the tool sends into somebody else's application.
///
/// A translation file may carry none of them. That is a safety property rather
/// than a tidiness rule: a reviewer reading a translation is reading prose, and
/// nothing in that file can change what a tester inserts somewhere.
///
/// Wider than the specification's wording, which names `value` alone. `unit`,
/// `count` and `type` decide the same thing for a generated value, so a rule
/// covering only the first would state a safety property and leave three doors
/// open. Recorded as a widening rather than made quietly - `decision-log.md` D35.
/// The four parts of a `next-date` rule decide the date that gets typed, so they
/// joined the list with the type itself (`D133`).
const INSERTION_FIELDS: [&str; 8] = [
    "value", "unit", "count", "type", "month", "week", "weekday", "time",
];

/// The pack a file says it translates.
pub(super) fn target_of(text: &str) -> TranslationTarget {
    let Ok(document) = text.parse::<Document<String>>() else {
        // A file that does not parse is reported as E004 and returned alone,
        // and the sentence for E004 already says nothing else in the file
        // could be checked. Recording a skip per rule on top of that would
        // repeat one answer forty times.
        return TranslationTarget::NotATranslation;
    };
    let root = document.as_table();
    let Some(item) = root.get("translates") else {
        return TranslationTarget::NotATranslation;
    };

    // The shape is checked here rather than by the caller, so that no name
    // leaves this port unless it is one the format could have written. The
    // caller joins it to a directory.
    match item.as_str() {
        Some(named) if is_pack_id(named) => TranslationTarget::Pack(named.to_owned()),
        _ => TranslationTarget::Unusable,
    }
}

/// A translation held against the pack it names, both as text.
pub(super) fn compared(text: &str, translated: &str) -> TranslationCheck {
    let Ok(translated_document) = translated.parse::<Document<String>>() else {
        return TranslationCheck::TranslatedPackDidNotParse;
    };
    let Ok(document) = text.parse::<Document<String>>() else {
        // Unreachable in the flow that calls this - the caller has already
        // parsed this file. Written as an answer rather than as a panic
        // because a crash inside a validator is a crash inside somebody
        // else's continuous integration.
        return TranslationCheck::Compared(Vec::new());
    };

    let known = translatable_ids(translated_document.as_table());
    TranslationCheck::Compared(check_translated_ids(
        &SourceText::new(text),
        document.as_table(),
        &known,
    ))
}

/// E050, E051 and the field kinds, over a translation file.
///
/// Walked by shape rather than by searching the whole document for a key name:
/// a value whose identifier happens to be `count` would make a blind search
/// report a rule violation that is not there.
///
/// # Both tables, not only `values`
///
/// A pair carries prose of its own, so a translation may carry a `[pairs]` table
/// too, and E050 has to reach it. Until 2026-09-07 it did not: a `value` beside a
/// translated pair passed in silence, measured. A pair holds no value to insert
/// today, so nothing was reachable through that gap - but the rule is written
/// without a condition, the reviewer's guarantee is that only prose can change,
/// and a format that is not frozen may yet give a pair something to carry.
/// Closing a door while it is still inert is the cheap moment - `D40`.
pub(super) fn check_translation_file(text: &SourceText<'_>, root: &Table) -> Vec<LintProblem> {
    // The root of a translation is the one table nothing walked, so `language`
    // and `translates` were never judged for their kind. E009 has to arrive
    // before the rule that reads a field, or that rule reads a field the format
    // cannot use - `D32`, and the reason this call is first.
    let mut problems = check_root_kinds(text, root);

    problems.extend(check_translates_names_a_pack(text, root));
    // A translation is prose and nothing else, so E035 and E036 reach all of
    // it: the language it names at the root, and every table below (`D174`).
    problems.extend(check_prose(text, root));

    if let Some(pack) = root.get("pack").and_then(Item::as_table_like) {
        problems.extend(
            check_field_kinds(text, pack.iter())
                .into_iter()
                .chain(check_insertion_fields(text, pack.iter()))
                .chain(check_translation_keys(text, pack, &TRANSLATION_PACK_KEYS))
                .chain(check_prose(text, pack))
                .map(|problem| problem.owned_by("pack")),
        );
    }

    for (owner, table) in entries_of(root, "values").chain(entries_of(root, "pairs")) {
        for mut problem in check_field_kinds(text, table.iter())
            .into_iter()
            .chain(check_insertion_fields(text, table.iter()))
            .chain(check_translation_keys(text, table, &TRANSLATION_ENTRY_KEYS))
            .chain(check_prose(text, table))
        {
            problem.owner = Some(owner.clone());
            problems.push(problem);
        }
    }
    problems
}

/// Every entry under `values` or `pairs`, whichever of the two shapes was used.
///
/// # Why both shapes, when the format defines one for each kind of file
///
/// A source pack writes `[[values]]` and a translation writes `[values.<id>]`.
/// Nothing in the format lets a translation use the array shape - but E050 is a
/// safety property, and a safety rule that only looks where the format says a
/// field should be is a rule anybody can step around by putting the field
/// somewhere else. So the walk covers both, and a translation written in the
/// wrong shape is caught rather than skipped in silence.
///
/// The identity rules do the opposite and follow the format exactly, because
/// there the question is what the file means rather than what it could smuggle.
fn entries_of<'a>(
    root: &'a Table,
    table_name: &str,
) -> Box<dyn Iterator<Item = (String, &'a dyn TableLike)> + 'a> {
    let Some(item) = root.get(table_name) else {
        return Box::new(std::iter::empty());
    };

    if let Some(keyed) = item.as_table_like() {
        return Box::new(
            keyed
                .iter()
                .filter_map(|(id, entry)| entry.as_table_like().map(|t| (id.to_owned(), t))),
        );
    }

    if let Some(listed) = item.as_array_of_tables() {
        return Box::new(listed.iter().enumerate().map(|(index, table)| {
            let id = table
                .get("id")
                .and_then(Item::as_str)
                .map_or_else(|| format!("#{}", index + 1), ToOwned::to_owned);
            (id, table as &dyn TableLike)
        }));
    }

    Box::new(std::iter::empty())
}

/// E051, the half that needs no second file: a `translates` naming nothing that
/// could be a pack.
///
/// 🔴 This runs before anything goes looking on a disk, and that ordering is the
/// rule rather than an implementation detail. The content of this field comes
/// from a stranger and is turned into a path by joining it to a directory, so a
/// value like `../../secrets` would read outside the folder the pack lives in.
/// The pack identifier alphabet has no dot and no separator in it, which is what
/// makes the check a refusal rather than a sanitisation.
fn check_translates_names_a_pack(text: &SourceText<'_>, root: &Table) -> Vec<LintProblem> {
    let Some(item) = root.get("translates") else {
        return Vec::new();
    };

    // A field of the wrong kind is E009's to report, and two codes for one
    // mistake help nobody.
    let Some(named) = item.as_str() else {
        return Vec::new();
    };

    if is_pack_id(named) {
        return Vec::new();
    }
    vec![
        LintProblem::new(RuleCode::TranslatesUnknownPack)
            .at(span_line(text, item))
            .about(named),
    ]
}

/// The identifiers a pack file offers a translation to translate.
///
/// Values and pairs together, because the two share one namespace (`D34`): a
/// translation citing a pair cites it exactly the way it cites a value, so a
/// check that knew only about values would report every translated pair as
/// vanished.
/// Read from the shape a **source pack** uses: `[[values]]` and `[[pairs]]`,
/// each carrying its identifier in an `id` field. A translation keys its tables
/// by the identifier instead, and reading one shape as the other would report
/// every translated entry as vanished.
fn translatable_ids(root: &Table) -> HashSet<String> {
    let mut ids = HashSet::new();
    for table_name in ["values", "pairs"] {
        let Some(entries) = root.get(table_name).and_then(Item::as_array_of_tables) else {
            continue;
        };
        ids.extend(
            entries
                .iter()
                .filter_map(|table| table.get("id").and_then(Item::as_str))
                .map(ToOwned::to_owned),
        );
    }
    ids
}

/// W052: a translation describing an identifier the pack no longer has.
///
/// A warning rather than an error, and deliberately so: a translation follows the
/// pack without a version of its own, so a stale entry is stale prose, not a
/// broken pack. It is reported and passed through.
fn check_translated_ids(
    text: &SourceText<'_>,
    root: &Table,
    known: &HashSet<String>,
) -> Vec<LintProblem> {
    let mut problems = Vec::new();
    for table_name in ["values", "pairs"] {
        // The keyed shape only. This is an identity question rather than a safety
        // one: a file written in the other shape declares no identifiers a
        // translation could be following, so there is nothing here to compare.
        let Some(entries) = root.get(table_name).and_then(Item::as_table_like) else {
            continue;
        };
        for (id, item) in entries.iter() {
            if !known.contains(id) {
                problems.push(
                    LintProblem::new(RuleCode::TranslationRefersToMissingId)
                        .at(span_line(text, item))
                        .about(id),
                );
            }
        }
    }
    problems
}

/// E050: a field that decides what gets inserted, in a file that may only carry
/// prose.
fn check_insertion_fields<'a>(
    text: &SourceText<'_>,
    fields: impl Iterator<Item = (&'a str, &'a Item)>,
) -> Vec<LintProblem> {
    fields
        .filter(|(key, _)| INSERTION_FIELDS.contains(key))
        .map(|(key, item)| {
            LintProblem::new(RuleCode::TranslationCarriesValue)
                .at(span_line(text, item))
                .about(key)
        })
        .collect()
}

/// E002 over a translation table, minus the keys E050 already speaks about.
///
/// A `value` in a translation is both "a field that decides what gets inserted"
/// and "a key a translation may not carry", and they are one mistake with one
/// repair: delete the field. Reporting both would hand a contributor two codes
/// and one thing to do, which is the objection that kept E003 from splitting in
/// two (`D30`). E050 keeps it, because it is the one that says why it matters.
fn check_translation_keys(
    text: &SourceText<'_>,
    table: &dyn TableLike,
    allowed: &[&str],
) -> Vec<LintProblem> {
    check_keys(text, table, allowed, "")
        .into_iter()
        .filter(|problem| {
            problem
                .subject
                .as_deref()
                .is_none_or(|key| !INSERTION_FIELDS.contains(&key))
        })
        .collect()
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use crate::toml_pack::TomlPackFormat;
    use crate::toml_pack::check;
    use crate::toml_pack::test_kit::{PACK_ID, codes, one_of};
    use nkb_app::PackFormat;
    use nkb_app::TranslationCheck;
    use nkb_app::TranslationTarget;
    use nkb_core::lint::RuleCode;

    #[test]
    fn a_translation_file_is_not_judged_by_the_rules_of_a_source_pack() {
        // A translation carries no values and only the prose half of the pack
        // table. Applying the source rules to it would report a correct file as
        // broken in five places.
        let text = concat!(
            "format = 1\n",
            "translates = \"unicode-text\"\n",
            "language = \"pl\"\n",
            "\n",
            "[pack]\n",
            "name = \"Unicode i tekst\"\n",
        );
        assert!(codes(text).is_empty(), "{:?}", check(text, PACK_ID));
    }

    #[test]
    fn an_unknown_key_is_refused_in_both_tables_of_a_translation() {
        // A translation carries prose and nothing else, so its vocabulary is the
        // shortest in the format - which makes a stray key there the easiest to
        // miss and the least excusable to allow.
        let pack_level = A_TRANSLATION.replace(
            "description = \"Znaki, ktore zajmuja miejsce.\"\n",
            "description = \"Znaki, ktore zajmuja miejsce.\"\nversion = \"1.0\"\n",
        );
        let found = one_of(&pack_level, RuleCode::UnknownKey);
        assert_eq!(found.subject.as_deref(), Some("version"));
        assert_eq!(found.owner.as_deref(), Some("pack"));

        let entry_level = A_TRANSLATION.replace(
            "name = \"Spacja na koncu\"\n",
            "name = \"Spacja na koncu\"\nsince = \"1.0\"\n",
        );
        let found = one_of(&entry_level, RuleCode::UnknownKey);
        assert_eq!(
            found.subject.as_deref(),
            Some("since"),
            "a field that is ordinary in a source pack is still not prose"
        );
        assert_eq!(found.owner.as_deref(), Some("trailing-space"));
    }

    #[test]
    fn a_translation_carrying_a_part_of_a_date_rule_is_refused() {
        // `D133` widened the list of fields that decide what is inserted: a
        // translation moving a weekday would move the date a tester types.
        for line in [
            "month = 4\n",
            "week = \"first\"\n",
            "weekday = \"monday\"\n",
            "time = \"03:30\"\n",
        ] {
            let text = A_TRANSLATION.to_owned() + line;
            let found = one_of(&text, RuleCode::TranslationCarriesValue);
            let field = line.split(' ').next().expect("a key");
            assert_eq!(found.subject.as_deref(), Some(field));
        }
    }

    const A_TRANSLATION: &str = "format = 1\ntranslates = \"whitespace\"\nlanguage = \"pl\"\n\n[pack]\nname = \"Biale znaki\"\ndescription = \"Znaki, ktore zajmuja miejsce.\"\n\n[values.trailing-space]\nname = \"Spacja na koncu\"\nbreaks = \"Sortowanie stawia rekord na poczatku listy.\"\n";
    const TRANSLATION_OF_A_VALUE_CALLED_COUNT: &str = "format = 1\ntranslates = \"whitespace\"\nlanguage = \"pl\"\n\n[values.count]\nname = \"Licznik\"\nbreaks = \"Opis wartosci o takim wlasnie identyfikatorze.\"\n";

    #[test]
    fn a_translation_is_not_judged_by_the_rules_of_a_source_pack() {
        // It carries no identifier, no licence and no values of its own, and a
        // partial translation is the normal case rather than a broken file.
        assert!(
            codes(A_TRANSLATION).is_empty(),
            "{:?}",
            check(A_TRANSLATION, "whitespace.pl")
        );
    }

    #[test]
    fn a_translation_carrying_a_field_that_decides_what_is_inserted_is_refused() {
        let text = A_TRANSLATION.to_owned() + "value = \"anything\"\n";
        let found = one_of(&text, RuleCode::TranslationCarriesValue);
        assert_eq!(found.subject.as_deref(), Some("value"));
        assert_eq!(found.owner.as_deref(), Some("trailing-space"));
    }

    #[test]
    fn a_translation_carrying_only_a_count_is_refused_just_the_same() {
        // The guard on the widening. The specification names `value` alone, and a
        // rule covering only that would state a safety property while leaving
        // `unit`, `count` and `type` able to change what a tester inserts.
        //
        // The file in the rejected set cannot prove this on its own: it carries
        // both fields, so it reports E050 either way and a narrowing would pass
        // it unnoticed.
        let text = A_TRANSLATION.to_owned()
            + "count = 5
";
        let found = one_of(&text, RuleCode::TranslationCarriesValue);
        assert_eq!(found.subject.as_deref(), Some("count"));
    }

    #[test]
    fn a_translated_value_whose_identifier_is_a_field_name_is_not_a_false_alarm() {
        // The trap the structural walk exists to avoid. Searching the document
        // for a key called `count` would find this value's own identifier and
        // report a rule violation that is not there - on a file that is correct.
        let reported = codes(TRANSLATION_OF_A_VALUE_CALLED_COUNT);
        assert!(reported.is_empty(), "{reported:?}");
    }

    /// A source pack in the shape the format defines: entries in an array of
    /// tables, each carrying its identifier in an `id` field. Deliberately not
    /// the shape a translation uses, because reading one as the other is the
    /// mistake these tests exist to catch.
    const A_PACK_WITH_TWO_ENTRIES: &str = concat!(
        "format = 1\n\n[pack]\nid = \"whitespace\"\nname = \"Whitespace\"\n",
        "description = \"Characters that take up room.\"\nversion = \"1.0\"\n",
        "updated = 2026-09-06\nlicense = \"CC-BY-4.0\"\nauthors = [\"n\"]\n",
        "language = \"en\"\n\n",
        "[[values]]\nid = \"trailing-space\"\nname = \"Trailing space\"\nvalue = \"a \"\n",
        "breaks = \"Sorting puts the record at the top of the list, where nobody looks.\"\n",
        "since = \"1.0\"\n\n",
        "[[pairs]]\nid = \"space-pair\"\nname = \"Space pair\"\nrelation = \"identity\"\n",
        "a = \"trailing-space\"\nb = \"trailing-space\"\n",
        "breaks = \"Two spellings that a person cannot tell apart in any list.\"\nsince = \"1.0\"\n"
    );

    #[test]
    fn the_pack_a_translation_names_is_read_only_when_it_could_be_a_pack() {
        // The name leaves this port or it does not, and nothing in between. What
        // makes this a refusal rather than a cleaning step is that the identifier
        // alphabet has no dot and no separator in it.
        assert_eq!(
            TomlPackFormat.translated_pack(A_TRANSLATION),
            TranslationTarget::Pack("whitespace".to_owned())
        );
        assert_eq!(
            TomlPackFormat.translated_pack(A_PACK_WITH_TWO_ENTRIES),
            TranslationTarget::NotATranslation
        );

        for hostile in [
            "../../../etc/passwd",
            "..",
            "/etc/passwd",
            "whitespace.pl",
            "C:/Windows/win.ini",
            "",
        ] {
            let text = format!("format = 1\ntranslates = \"{hostile}\"\nlanguage = \"pl\"\n");
            assert_eq!(
                TomlPackFormat.translated_pack(&text),
                TranslationTarget::Unusable,
                "{hostile} must never become a path"
            );
        }
    }

    #[test]
    fn a_translates_that_names_no_pack_is_reported_rather_than_passed_along() {
        // E051 has a half that needs no second file, and this is it. Reported here
        // so that the reader is told why nothing was looked for, instead of seeing
        // a rule quietly do nothing.
        let text = "format = 1\ntranslates = \"../secrets\"\nlanguage = \"pl\"\n";
        let found = one_of(text, RuleCode::TranslatesUnknownPack);
        assert_eq!(found.subject.as_deref(), Some("../secrets"));
        assert_eq!(found.line, Some(2), "the line the field is written on");
    }

    #[test]
    fn a_translates_of_the_wrong_kind_is_the_field_kind_rule_and_not_two_rules() {
        // E009 runs before the rules that read a field, so a `translates` that is
        // not text is refused by the rule that owns kinds. Reporting E051 as well
        // would be two codes for one mistake, and the second would be wrong: the
        // file does not name a pack that is missing, it names nothing at all.
        let text = "format = 1\ntranslates = 123\nlanguage = \"pl\"\n";
        let reported = codes(text);
        assert_eq!(reported, vec!["E009"], "{reported:?}");
    }

    #[test]
    fn the_insertion_fields_are_refused_in_a_translated_pair_as_well_as_a_value() {
        // 🔴 The fourth door. Until 2026-09-07 the walk covered `values` and not
        // `pairs`, so both fields below passed in silence - measured, not
        // suspected. Narrowing the walk back to one table has to fail here.
        //
        // The file suite cannot see this: it compares a set of codes, and E050
        // fires from the `values` table of another file either way.
        let text = concat!(
            "format = 1\ntranslates = \"whitespace\"\nlanguage = \"pl\"\n\n",
            "[pairs.space-pair]\nname = \"Para spacji\"\n",
            "breaks = \"Dwa zapisy, ktorych nikt nie odroznia na liscie.\"\n",
            "value = \"podstawiona wartosc\"\ncount = 9\n"
        );
        let reported = codes(text);
        assert_eq!(reported, vec!["E050", "E050"], "{reported:?}");

        let found = one_of(text, RuleCode::TranslationCarriesValue);
        assert_eq!(found.owner.as_deref(), Some("space-pair"));
    }

    #[test]
    fn an_insertion_field_is_refused_in_a_translation_written_in_the_other_shape() {
        // A translation writes `[values.<id>]`, so `[[values]]` is a shape the
        // format does not define for one - which is exactly why the safety rule
        // has to look there too. A rule that only checks where a field is supposed
        // to be is a rule anybody can step around by moving the field.
        let text = concat!(
            "format = 1\ntranslates = \"whitespace\"\nlanguage = \"pl\"\n\n",
            "[[values]]\nid = \"trailing-space\"\nname = \"Spacja\"\n",
            "value = \"podstawiona wartosc\"\n"
        );
        let found = one_of(text, RuleCode::TranslationCarriesValue);
        assert_eq!(found.subject.as_deref(), Some("value"));
        assert_eq!(found.owner.as_deref(), Some("trailing-space"));
    }

    #[test]
    fn a_translation_is_compared_against_the_shape_a_source_pack_actually_uses() {
        // The two files are written differently and the comparison has to know it.
        // Reading the pack in the translation's own shape would find no
        // identifiers at all and report every entry as vanished - a check that is
        // wrong in the direction nobody questions, because it only ever fires.
        let text = concat!(
            "format = 1\ntranslates = \"whitespace\"\nlanguage = \"pl\"\n\n",
            "[values.trailing-space]\nname = \"Spacja na koncu\"\n",
            "breaks = \"Sortowanie stawia rekord na poczatku listy.\"\n\n",
            "[pairs.space-pair]\nname = \"Para spacji\"\n",
            "breaks = \"Dwa zapisy, ktorych nikt nie odroznia.\"\n\n",
            "[values.gone-last-year]\nname = \"Wycofana\"\n",
            "breaks = \"Wpis, ktorego paczka juz nie ma.\"\n"
        );

        let TranslationCheck::Compared(problems) =
            TomlPackFormat.check_translation(text, A_PACK_WITH_TWO_ENTRIES)
        else {
            panic!("the pack parses, so the two must be compared");
        };

        let reported: Vec<&str> = problems
            .iter()
            .map(|p| p.subject.as_deref().unwrap_or(""))
            .collect();
        assert_eq!(
            reported,
            vec!["gone-last-year"],
            "the value and the pair that exist must both be recognised"
        );
        assert_eq!(problems[0].code, RuleCode::TranslationRefersToMissingId);
    }

    #[test]
    fn a_pack_that_does_not_parse_is_an_impossible_comparison_and_not_an_empty_one() {
        // The pair of answers this whole mechanism turns on. An empty list would
        // say the translation was checked and is fine, when nothing was read.
        assert_eq!(
            TomlPackFormat.check_translation(A_TRANSLATION, "format = = 1\n"),
            TranslationCheck::TranslatedPackDidNotParse
        );

        let TranslationCheck::Compared(problems) =
            TomlPackFormat.check_translation(A_TRANSLATION, A_PACK_WITH_TWO_ENTRIES)
        else {
            panic!("a pack that parses is compared");
        };
        assert!(problems.is_empty(), "{problems:?}");
    }
}
