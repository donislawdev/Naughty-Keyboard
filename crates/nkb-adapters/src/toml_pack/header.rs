//! The `[pack]` table: what it must carry, what it may carry, the identifier it
//! gives the pack, and the style rules that need the pack as a whole.

use nkb_core::identity::is_pack_id;
use nkb_core::lint::{LintProblem, MAX_VALUES_PER_PACK, RuleCode};
use nkb_core::source_text::SourceText;
use toml_edit::{Item, Table};

use super::entry::entries;
use super::fields::{check_field_kinds, check_fields, check_keys, check_risk, span_line};
use super::prose::check_prose;

/// Every key the format defines inside `[pack]`, from the data model in
/// `pack-format.md` 4.
///
/// # Why these lists exist at all
///
/// E002 used to ask its question only at the top of the file, and a misspelling
/// is more likely the deeper it sits: `verison` in a pack header and `tgas`
/// beside a value are the same mistake, and neither was reported. Measured
/// 2026-09-07 across all six key spaces the format has - five were silent.
///
/// 🔴 The lists are taken from the specification's tables, not from what the code
/// happens to read. A list short by one field turns a correct pack into a refused
/// one, which is a worse failure than the silence it replaces.
pub(crate) const PACK_KEYS: [&str; 12] = [
    "id",
    "name",
    "description",
    "version",
    "updated",
    "license",
    "authors",
    "language",
    "tags",
    "fields",
    "risk",
    "source",
];

/// The risk level that marks a value in the palette before a tester sends it.
///
/// Named rather than spelled out at each use: W063 and `RISK_LEVELS` in the core
/// have to mean the same word, and two literals eventually stop doing that.
const OFFENSIVE: &str = "offensive";

/// Fields a source pack must declare. Absent means the pack cannot be cited,
/// versioned, or redistributed by whoever receives it.
const REQUIRED_PACK_FIELDS: [&str; 8] = [
    "id",
    "name",
    "description",
    "version",
    "updated",
    "license",
    "authors",
    "language",
];

/// Every rule over the pack table: what is missing, what is of the wrong kind or
/// unknown, the prose, the identifier, and the style of the pack as a whole.
pub(super) fn check_header(
    text: &SourceText<'_>,
    root: &Table,
    expected_id: &str,
) -> Vec<LintProblem> {
    let mut problems = check_pack_table(text, root);
    problems.extend(check_pack_kinds(text, root));
    if let Some(pack) = root.get("pack").and_then(Item::as_table_like) {
        problems.extend(
            check_prose(text, pack)
                .into_iter()
                .map(|problem| problem.owned_by("pack")),
        );
    }
    problems.extend(check_pack_id(text, root, expected_id));
    problems.extend(check_style(text, root));
    problems
}

/// E003, pack half: the table itself, and the fields it must carry.
fn check_pack_table(text: &SourceText<'_>, root: &Table) -> Vec<LintProblem> {
    let Some(pack) = root.get("pack").and_then(Item::as_table_like) else {
        return vec![LintProblem::new(RuleCode::MissingRequiredField).about("pack")];
    };

    let line = root.get("pack").map_or(1, |item| span_line(text, item));

    REQUIRED_PACK_FIELDS
        .iter()
        .filter(|field| !pack.contains_key(field))
        .map(|field| {
            LintProblem::new(RuleCode::MissingRequiredField)
                .at(line)
                .about(*field)
                .owned_by("pack")
        })
        .collect()
}

/// E009 and E028 over the pack table, which needs an owner the value tables get
/// from the walk that visits them.
///
/// # Why E028 belongs here as well as in the value walk
///
/// `fields` is declared in both places, and the pack table is where the
/// catalogue actually uses it - twenty packs out of twenty, measured 2026-09-07.
/// The value level is the exception, written only where one value differs from
/// the pack's default.
///
/// So a rule that walked only the values was blind at the wider of the two
/// scopes: a misspelling in the pack table mislabels every value in the pack at
/// once. The whole argument for a closed vocabulary is that `email`, `e-mail`
/// and `mail` must not all become field kinds, and a rule that does not look
/// where the vocabulary is used does not close it. Found by writing the first
/// real pack - `D41`.
fn check_pack_kinds(text: &SourceText<'_>, root: &Table) -> Vec<LintProblem> {
    let Some(pack) = root.get("pack").and_then(Item::as_table_like) else {
        return Vec::new();
    };
    let mut problems = check_keys(text, pack, &PACK_KEYS, "pack");
    problems.extend(
        check_field_kinds(text, pack.iter())
            .into_iter()
            .chain(check_fields(text, pack))
            .chain(check_risk(text, pack))
            .map(|problem| problem.owned_by("pack")),
    );
    problems
}

/// E010: the pack identifier, against its own pattern and against the file name.
///
/// Silent when there is no `[pack]` table and when it declares no `id`. Both are
/// already E003's finding, and one mistake wearing two codes sends a contributor
/// hunting for a second problem that is not there.
fn check_pack_id(text: &SourceText<'_>, root: &Table, expected_id: &str) -> Vec<LintProblem> {
    let Some(item) = root
        .get("pack")
        .and_then(Item::as_table_like)
        .and_then(|pack| pack.get("id"))
    else {
        return Vec::new();
    };
    let Some(declared) = item.as_str() else {
        return Vec::new();
    };

    // One problem for both halves of the rule. An identifier outside the alphabet
    // cannot match a file name either, so reporting them separately would put the
    // same repair on the screen twice. Which half failed is decided again where
    // the sentence is written, by the same function that decided it here.
    if is_pack_id(declared) && declared == expected_id {
        return Vec::new();
    }
    vec![
        LintProblem::new(RuleCode::PackIdMismatch)
            .at(span_line(text, item))
            .about(declared),
    ]
}

/// W061, W062 and W063: the style rules that need the pack as a whole.
///
/// # Why W063 asks about the pack and not about the prose
///
/// The specification worded it as "marked offensive with no mention of it in
/// `breaks`", and that rule cannot be written. Measured on 2026-09-07 across the
/// catalogue's 242 descriptions: a word list narrow enough to raise no false
/// alarm matched **none** of the twelve offensive values, and the widest list
/// tried still missed a third of them while flagging three ordinary ones. The
/// cause is not a poor list. The catalogue's own editorial rule says a
/// description states what should happen to a value and not what can be done
/// with it, so the rule was asking for the sentence the catalogue forbids.
///
/// What is left is the case that actually costs something and is decidable
/// without reading prose: a value marked offensive inside a pack that is not.
/// There the pack around it says nothing about danger, so the mark arrives in
/// the palette with no explanation anywhere near it. Same shape as W033, which
/// warns about attribution that has become inconsistent rather than about
/// inheritance - `decision-log.md` D27.
fn check_style(text: &SourceText<'_>, root: &Table) -> Vec<LintProblem> {
    let Some(pack) = root.get("pack").and_then(Item::as_table_like) else {
        // No pack table at all is E003's finding. Style questions about a table
        // that is not there would be noise on top of it.
        return Vec::new();
    };
    let pack_line = root.get("pack").map_or(1, |item| span_line(text, item));
    let mut problems = Vec::new();

    // W061. Asks whether the pack declares tags, not whether they are usable: a
    // `tags` of the wrong kind is E009's finding, and two codes for one mistake
    // send a contributor to fix it twice.
    if !pack.contains_key("tags") {
        problems.push(LintProblem::new(RuleCode::PackWithoutTags).at(pack_line));
    }

    let values = root.get("values").and_then(Item::as_array_of_tables);

    let Some(values) = values else {
        // No values array at all is E008's finding. The two style rules below
        // are both about the values, so there is nothing left to say.
        return problems;
    };

    // W062.
    if values.len() > MAX_VALUES_PER_PACK {
        problems.push(
            LintProblem::new(RuleCode::PackTooLarge)
                .at(pack_line)
                .about(values.len().to_string()),
        );
    }

    // W063. Silent when the pack itself is already offensive: a pack that
    // declares it has said so in the one place a reader looks first.
    if pack.get("risk").and_then(Item::as_str) == Some(OFFENSIVE) {
        return problems;
    }

    for value in entries(text, values, "values") {
        if value.table.get("risk").and_then(Item::as_str) == Some(OFFENSIVE) {
            let problem = LintProblem::new(RuleCode::OffensiveValueInOrdinaryPack);
            problems.extend(value.claim(vec![problem]));
        }
    }

    problems
}

/// What the pack table says that its values are judged against.
///
/// Gathered once rather than per value: these are properties of the file, and
/// reading them thirty four times invites two readings of one file to disagree.
pub(super) struct PackContext<'a> {
    /// Whether `[pack]` names where its values came from. Only a pack that does
    /// can raise W033 at all.
    pub(super) declares_source: bool,
    /// The language the descriptions in this file claim to be written in.
    pub(super) language: Option<&'a str>,
}

pub(super) fn pack_context(root: &Table) -> PackContext<'_> {
    let pack = root.get("pack").and_then(Item::as_table_like);
    PackContext {
        declares_source: pack.is_some_and(|pack| pack.contains_key("source")),
        language: pack
            .and_then(|pack| pack.get("language"))
            .and_then(Item::as_str),
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use crate::toml_pack::check;
    use crate::toml_pack::test_kit::{GOOD, PACK_ID, QQ, codes, line_of, one_of, with_pack_field};
    use nkb_core::lint::RuleCode;

    #[test]
    fn a_missing_pack_field_names_the_field_and_its_owner() {
        let text = GOOD.replace("license = \"CC-BY-4.0\"\n", "");
        let problems = check(&text, PACK_ID);
        let found = problems
            .iter()
            .find(|p| p.subject.as_deref() == Some("license"))
            .expect("the missing licence must be reported");
        assert_eq!(found.code.as_str(), "E003");
        assert_eq!(found.owner.as_deref(), Some("pack"));
    }

    #[test]
    fn a_missing_pack_table_is_one_problem_not_eight() {
        // Reporting every field of a table that is not there would bury the one
        // fact that matters behind seven repetitions of it.
        let text = "format = 1\n";
        let missing: Vec<_> = check(text, PACK_ID)
            .into_iter()
            .filter(|p| p.code == RuleCode::MissingRequiredField)
            .collect();
        assert_eq!(missing.len(), 1);
        assert_eq!(missing[0].subject.as_deref(), Some("pack"));
    }

    #[test]
    fn a_field_kind_outside_the_closed_list_is_refused_in_the_pack_table_too() {
        // 🔴 Found by writing the first real pack, 2026-09-07. The rule walked
        // the values and not the pack table - and the pack table is where the
        // catalogue actually declares this: twenty packs out of twenty, measured.
        // A typo there mislabels every value in the pack at once, which is the
        // wider mistake of the two, not the narrower one.
        //
        // The whole argument for a closed vocabulary is that `email`, `e-mail`
        // and `mail` must not all become field kinds. A rule blind to the place
        // the vocabulary is used is not a closed vocabulary.
        let text = with_pack_field("fields = [\"e-mail\"]\n");
        let problems = check(&text, PACK_ID);
        let found = problems
            .iter()
            .find(|p| p.code == RuleCode::FieldOutsideVocabulary)
            .expect("E028 must be reported for the pack table");
        assert_eq!(found.subject.as_deref(), Some("e-mail"));
        assert_eq!(
            found.owner.as_deref(),
            Some("pack"),
            "the reader has to be told which of the two places carries it"
        );
        assert_eq!(found.line, Some(line_of(&text, "fields = ")));
    }

    #[test]
    fn a_field_kind_inside_the_list_passes_in_the_pack_table_too() {
        let text = with_pack_field("fields = [\"any\"]\n");
        assert!(codes(&text).is_empty(), "{:?}", check(&text, PACK_ID));
    }

    /// Fragments of a pack file, kept here so that each test below reads as
    /// the one thing it changes rather than as a wall of quoting.
    const QID: &str = "id = \"";

    const NL: &str = "\n";
    const UPDATED_LINE: &str = "updated = 2026-09-06\n";
    const UPDATED_AS_TEXT: &str = "updated = \"2026-09-06\"\n";
    const TAGS_AS_TEXT: &str = "tags = \"yaml\"\n";

    /// The tags line the good file carries, so a test can swap it rather than
    /// add a second one.
    const GOOD_TAGS: &str = "tags = [\"probe\"]\n";

    #[test]
    fn a_pack_identifier_that_is_not_the_file_name_is_reported_where_it_stands() {
        let text = GOOD.replace(
            &format!("{QID}whitespace{QQ}"),
            &format!("{QID}elsewhere{QQ}"),
        );
        let found = one_of(&text, RuleCode::PackIdMismatch);
        assert_eq!(found.subject.as_deref(), Some("elsewhere"));
        assert_eq!(found.line, Some(4), "the line of the id, not of the table");
    }

    #[test]
    fn a_pack_identifier_outside_the_alphabet_is_one_problem_and_not_two() {
        // It fails the pattern and fails to match the file name at once. Two
        // lines would send a contributor looking for a second mistake.
        let text = GOOD.replace(
            &format!("{QID}whitespace{QQ}"),
            &format!("{QID}Whitespace{QQ}"),
        );
        assert_eq!(codes(&text), vec!["E010"], "{:?}", check(&text, PACK_ID));
    }

    #[test]
    fn a_pack_with_no_identifier_is_reported_once_by_the_rule_about_missing_fields() {
        // E003 already says the field is absent. E010 saying it again would give
        // one mistake two codes and two different repairs.
        let text = GOOD.replace(&format!("{QID}whitespace{QQ}{NL}"), "");
        assert_eq!(codes(&text), vec!["E003"], "{:?}", check(&text, PACK_ID));
    }

    #[test]
    fn a_pack_field_of_the_wrong_kind_is_named_against_the_pack() {
        // Same code, two owners. Without the owner a reader cannot tell which
        // half of the file to open.
        let text = GOOD.replace(UPDATED_LINE, UPDATED_AS_TEXT);
        let found = one_of(&text, RuleCode::FieldOfUnusableType);
        assert_eq!(found.subject.as_deref(), Some("updated"));
        assert_eq!(found.owner.as_deref(), Some("pack"));
    }

    #[test]
    fn a_list_written_as_a_single_word_is_refused() {
        // The quietest of them all: `tags = "yaml"` reads as a tag list of one
        // in no parser, so the tags simply vanish.
        // Replaces the good file's tags rather than adding a second line: two
        // `tags` keys in one table is a duplicate key, which the parser refuses
        // before any rule about kinds gets a look at it.
        let text = GOOD.replace(GOOD_TAGS, TAGS_AS_TEXT);
        assert_ne!(text, GOOD, "the tags line of GOOD moved");
        let found = one_of(&text, RuleCode::FieldOfUnusableType);
        assert_eq!(found.subject.as_deref(), Some("tags"));
    }
}
