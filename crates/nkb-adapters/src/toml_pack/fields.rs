//! The rules any table of a pack file answers to, whichever table it is: the
//! kind of each field, the keys the format defines there, and the two closed
//! vocabularies, `risk` and `fields`.
//!
//! In one file so that the pack table, a value, a pair and an entry of a
//! translation cannot come to read one rule in two ways.

use nkb_core::lint::{LintProblem, RuleCode};
use nkb_core::schema::{FIELD_KINDS, FieldKind, RISK_LEVELS, kind_of};
use nkb_core::source_text::SourceText;
use toml_edit::{Item, TableLike};

/// E009: fields whose value is of a kind the format cannot use.
///
/// Takes an iterator rather than a table so that the top level can be filtered
/// down to the keys that belong there. A stray top level key is E002's finding,
/// and judging its kind as well would put two codes on one typo.
pub(super) fn check_field_kinds<'a>(
    text: &SourceText<'_>,
    fields: impl Iterator<Item = (&'a str, &'a Item)>,
) -> Vec<LintProblem> {
    fields
        .filter(|(key, item)| kind_of(key).is_some_and(|kind| !holds(item, kind)))
        .map(|(key, item)| {
            LintProblem::new(RuleCode::FieldOfUnusableType)
                .at(span_line(text, item))
                .about(key)
        })
        .collect()
}

/// Whether an item is of the kind the format gives that field.
///
/// A field holding a table rather than a value fails every kind, which is the
/// answer wanted: `id = { }` is not an identifier by any reading.
fn holds(item: &Item, kind: FieldKind) -> bool {
    let Some(value) = item.as_value() else {
        return false;
    };
    match kind {
        FieldKind::Text => value.as_str().is_some(),
        FieldKind::WholeNumber => value.as_integer().is_some(),
        FieldKind::Date => value.as_datetime().is_some(),
        FieldKind::List => value.as_array().is_some(),
        FieldKind::TrueOrFalse => value.as_bool().is_some(),
    }
}

/// E002: a key the format does not define, inside a table.
///
/// Reported against the table it sits in rather than the file, so that `owner` in
/// the machine readable output says where - the same shape E003 uses for its two
/// levels, and the reason neither of them needed a second code (`D30`).
pub(super) fn check_keys(
    text: &SourceText<'_>,
    table: &dyn TableLike,
    allowed: &[&str],
    owner: &str,
) -> Vec<LintProblem> {
    table
        .iter()
        .filter(|(key, _)| !allowed.contains(key))
        .map(|(key, item)| {
            LintProblem::new(RuleCode::UnknownKey)
                .at(span_line(text, item))
                .about(key)
                .owned_by(owner)
        })
        .collect()
}

/// E017: `risk` outside the two levels the format defines.
///
/// Anything unrecognised is read as `normal`, which is the quiet answer: a pack
/// that meant to warn about its values ships them unmarked, and nothing on screen
/// says so.
pub(super) fn check_risk(text: &SourceText<'_>, table: &dyn TableLike) -> Vec<LintProblem> {
    let Some(item) = table.get("risk") else {
        return Vec::new();
    };
    // A `risk` of the wrong kind is E009's, and two codes for one mistake help
    // nobody.
    let Some(level) = item.as_str() else {
        return Vec::new();
    };
    if RISK_LEVELS.contains(&level) {
        return Vec::new();
    }
    vec![
        LintProblem::new(RuleCode::RiskOutsideVocabulary)
            .at(span_line(text, item))
            .about(level),
    ]
}

/// E028: field kinds outside the closed vocabulary, over anything that carries a
/// `fields` array.
///
/// Written against the shared trait rather than the concrete table so that the
/// pack table and a value table cannot drift into two readings of one rule - the
/// drift that let the pack table go unchecked in the first place.
///
/// The line is the one `fields` stands on, so an editor jumps to the word
/// rather than to the top of the value - or, in the pack table, to nowhere.
pub(super) fn check_fields(text: &SourceText<'_>, table: &dyn TableLike) -> Vec<LintProblem> {
    let Some(item) = table.get("fields") else {
        return Vec::new();
    };
    let Some(fields) = item.as_array() else {
        return Vec::new();
    };
    let line = span_line(text, item);
    fields
        .iter()
        .filter_map(|entry| entry.as_str())
        .filter(|kind| !FIELD_KINDS.contains(kind))
        .map(|kind| {
            LintProblem::new(RuleCode::FieldOutsideVocabulary)
                .at(line)
                .about(kind)
        })
        .collect()
}

/// The slice of the file an item occupies, quotes and all.
///
/// Empty when the parser kept no span, which loses the spelling rules for that
/// one value rather than reporting a fault that is not there.
pub(super) fn raw_slice<'a>(text: &SourceText<'a>, item: &Item) -> &'a str {
    item.span().map_or("", |span| text.slice(span))
}

/// The line an item starts on, or the first line when the parser kept no span.
pub(super) fn span_line(text: &SourceText<'_>, item: &Item) -> u32 {
    item.span().map_or(1, |span| text.line(span.start))
}
