//! What one value inserts, read from the file: the kind, the rules each kind
//! answers to, and the key two values are compared by (E016).
//!
//! Out of `toml_pack.rs` so that a new kind of value grows this file and its
//! own, not the file every rule of the format lives in (`D113`). The rules
//! themselves are unchanged by the move.

use nkb_core::lint::{LintProblem, RuleCode};
use nkb_core::source_text::SourceText;
use nkb_core::text::LiteralText;
use nkb_core::value::ValueBody;
use nkb_core::written_form;
use toml_edit::{Item, Table};

use super::fields::{raw_slice, span_line};

/// The kinds of value this build understands.
///
/// Six more names are reserved by the format and deliberately unsupported, so
/// that nobody claims them for something else before they are designed. A file
/// using one is refused with the same code as a typo, because to this build the
/// two are the same thing: a kind it cannot produce.
const SUPPORTED_TYPES: [&str; 3] = ["literal", "repeat", "next-date"];

/// The rules about what one value is and how it is written.
///
/// E023 comes first and stops the rest: for a kind this build does not know,
/// there is no telling which fields belong to it, so every further rule would be
/// guessing about a shape nobody has defined.
pub(super) fn check_body(text: &SourceText<'_>, table: &Table) -> Vec<LintProblem> {
    let declared = table.get("type").and_then(Item::as_str);

    if let Some(kind) = declared
        && !SUPPORTED_TYPES.contains(&kind)
    {
        return vec![LintProblem::new(RuleCode::UnknownValueType).about(kind)];
    }

    if declared == Some("repeat") {
        return check_repeat(text, table);
    }
    if declared == Some("next-date") {
        return super::next_date::check(text, table);
    }
    check_literal(text, table)
}

/// What a value inserts, in a form two values can be compared by.
///
/// Three parts rather than one string, so that no separator has to be invented
/// and no value can be built that collides with another by containing it: the
/// kind, the text, and the repeat count (zero for a literal, which is not a
/// legal count and so cannot be confused with one).
pub(super) type BodyKey = (&'static str, String, i64);

/// The key for one value, or nothing when the body is not usable.
///
/// # Why this compares the recipe and not the text it produces
///
/// A value is a recipe, not a piece of text - a repeat can describe a million
/// characters from one line, and building it in order to compare it would defeat
/// the promise that the tool measures a length bomb without setting it off
/// (`architektura.md` 6.1). So two values are the same when they are *written*
/// the same, after parsing. A newline written as a four digit escape and the
/// same newline written as the one letter escape are one value spelled two
/// ways, and do compare equal. A literal `aaa` and a repeat of `a` three times
/// produce the same text and do not: comparing those would mean building them.
/// The rule says what it checks rather than claiming the wider thing and doing
/// the narrower one.
///
/// Nothing is returned for a body some other rule already refuses. A value with
/// no `value` is E003's, a bad `count` is E024's, an unknown `type` is E023's -
/// and a rule that also spoke there would give one mistake two codes.
pub(super) fn body_key(table: &Table) -> Option<BodyKey> {
    let declared = table.get("type").and_then(Item::as_str);
    if let Some(kind) = declared
        && !SUPPORTED_TYPES.contains(&kind)
    {
        return None;
    }

    if declared == Some("repeat") {
        let unit = table.get("unit").and_then(Item::as_str)?;
        let count = table.get("count").and_then(Item::as_integer)?;
        return Some(("repeat", unit.to_owned(), count));
    }

    if declared == Some("next-date") {
        let (words, month) = super::next_date::key(table)?;
        return Some(("next-date", words, month));
    }

    let value = table.get("value").and_then(Item::as_str)?;
    Some(("literal", value.to_owned(), 0))
}

/// A value written out in the file: how it is spelled, and how long it is.
fn check_literal(text: &SourceText<'_>, table: &Table) -> Vec<LintProblem> {
    let Some(item) = table.get("value") else {
        // Its absence is already reported as a missing required field. Saying so
        // twice would give one mistake two codes.
        return Vec::new();
    };
    let Some(expanded) = item.as_str() else {
        return Vec::new();
    };

    // On the line of `value`, so an editor jumps to the character rather than
    // to the top of the value.
    let line = span_line(text, item);
    let mut problems = written_form::check(raw_slice(text, item), expanded);
    problems.extend(written_form::check_length(expanded));
    problems
        .into_iter()
        .map(|problem| problem.at(line))
        .collect()
}

/// A value described by a recipe: the recipe's parts, its size, and the spelling
/// of the unit it repeats.
fn check_repeat(text: &SourceText<'_>, table: &Table) -> Vec<LintProblem> {
    let mut problems = Vec::new();

    if table.contains_key("value") {
        // A recipe that also carries text has two answers to the same question,
        // and nothing says which one the tool would send.
        problems.push(LintProblem::new(RuleCode::ValuePresentForNonLiteralType).about("value"));
    }

    let unit = table.get("unit").and_then(Item::as_str);
    let count = table
        .get("count")
        .and_then(|item| item.as_value()?.as_integer());

    let (Some(unit), Some(count)) = (unit, count) else {
        // Either part missing leaves a recipe that describes nothing. A part that
        // is present but of the wrong kind is E009's finding, and reporting it
        // here as well would tell the reader to add a field they can see.
        let absent = if unit.is_none() { "unit" } else { "count" };
        if !table.contains_key(absent) {
            problems.push(LintProblem::new(RuleCode::RepeatCountOutOfRange).about(absent));
        }
        return problems;
    };

    // A count outside the machine word is out of range like any other, and saying
    // so beats a silent conversion that turns a negative number into a large
    // positive one - the kind of quiet wrap this catalogue exists to find.
    let Ok(count) = u32::try_from(count) else {
        problems.push(LintProblem::new(RuleCode::RepeatCountOutOfRange).about(count.to_string()));
        return problems;
    };

    let body = ValueBody::Repeat {
        unit: LiteralText::new(unit),
        count,
    };
    if let Err(problem) = body.check_size() {
        // The code travels from where the fault was found rather than being
        // guessed back here, so E024 and E026 keep meaning what they mean.
        problems.push(LintProblem::from(problem).about(count.to_string()));
    }

    if let Some(item) = table.get("unit") {
        let line = span_line(text, item);
        problems.extend(
            written_form::check(raw_slice(text, item), unit)
                .into_iter()
                .map(|problem| problem.at(line)),
        );
    }
    problems
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use crate::toml_pack::check;
    use crate::toml_pack::test_kit::{PACK_ID, codes, line_of, with_value};
    use nkb_core::lint::RuleCode;
    use nkb_core::schema::VALUE_TYPES;

    #[test]
    fn a_reserved_type_is_refused_with_the_same_code_as_a_typo() {
        // To this build a reserved name and a typo are the same thing: a kind it
        // cannot produce.
        let text = with_value("type   = \"random\"\n");
        let problems = check(&text, PACK_ID);
        let found = problems
            .iter()
            .find(|p| p.code == RuleCode::UnknownValueType)
            .expect("E023 must be reported");
        assert_eq!(found.subject.as_deref(), Some("random"));
        assert_eq!(found.owner.as_deref(), Some("trailing-space"));
    }

    #[test]
    fn an_unknown_type_stops_the_other_body_rules() {
        // For a kind nobody has defined there is no telling which fields belong
        // to it, so every further rule would be guessing about a shape that does
        // not exist. One clear problem beats five speculative ones.
        let text = with_value("type   = \"random\"\nvalue  = \"a\"\ncount  = 0\n");
        assert_eq!(codes(&text), vec!["E023"], "{:?}", check(&text, PACK_ID));
    }

    #[test]
    fn a_recipe_missing_half_of_itself_is_out_of_range() {
        let text = with_value("type   = \"repeat\"\nunit   = \"a\"\n");
        let problems = check(&text, PACK_ID);
        let found = problems
            .iter()
            .find(|p| p.code == RuleCode::RepeatCountOutOfRange)
            .expect("E024 must be reported");
        assert_eq!(found.subject.as_deref(), Some("count"));
    }

    #[test]
    fn a_negative_count_is_out_of_range_rather_than_a_silent_wrap() {
        // A conversion turning this into a large positive number is the exact
        // class of quiet wrap this catalogue exists to find in other software.
        let text = with_value("type   = \"repeat\"\nunit   = \"a\"\ncount  = -5\n");
        assert!(
            codes(&text).contains(&"E024"),
            "{:?}",
            check(&text, PACK_ID)
        );

        let huge = with_value("type   = \"repeat\"\nunit   = \"a\"\ncount  = 5000000000\n");
        assert!(
            codes(&huge).contains(&"E024"),
            "{:?}",
            check(&huge, PACK_ID)
        );
    }

    #[test]
    fn a_zero_count_is_out_of_range() {
        let text = with_value("type   = \"repeat\"\nunit   = \"a\"\ncount  = 0\n");
        assert!(codes(&text).contains(&"E024"));
    }

    #[test]
    fn a_recipe_that_also_carries_text_has_two_answers_to_one_question() {
        let text = with_value("type   = \"repeat\"\nunit   = \"a\"\ncount  = 5\nvalue  = \"b\"\n");
        assert!(
            codes(&text).contains(&"E025"),
            "{:?}",
            check(&text, PACK_ID)
        );
    }

    #[test]
    fn the_two_billion_character_bomb_is_caught_by_the_product_rule() {
        // The count alone is inside the range E024 allows. Only the product rule
        // sees this, and the code travels from the core rather than being guessed
        // back here.
        let unit = "a".repeat(2000);
        let text = with_value(&format!(
            "type   = \"repeat\"\nunit   = \"{unit}\"\ncount  = 1000000\n"
        ));
        assert!(
            codes(&text).contains(&"E026"),
            "{:?}",
            check(&text, PACK_ID)
        );
    }

    #[test]
    fn the_largest_recipe_in_the_shipped_catalogue_still_passes() {
        // `len-100000`, ten times below the ceiling. If this ever fails, a size
        // rule broke the catalogue it was written to protect.
        let text = with_value("type   = \"repeat\"\nunit   = \"a\"\ncount  = 100000\n");
        assert!(codes(&text).is_empty(), "{:?}", check(&text, PACK_ID));
    }

    #[test]
    fn a_character_written_out_is_reported_on_the_line_that_holds_it() {
        // The value starts four lines higher. A line number that sends an
        // editor to `[[values]]` leaves the reader hunting for a space nobody
        // can see, which is the one thing this rule is about.
        let text = with_value("value = \"Kowalski \"\n");
        let found = check(&text, PACK_ID)
            .into_iter()
            .find(|p| p.code == RuleCode::UnescapedCharacter)
            .expect("E020 must be reported");
        assert_eq!(found.line, Some(line_of(&text, "value = ")));

        let text = with_value("type = \"repeat\"\nunit = \"a \"\ncount = 2\n");
        let found = check(&text, PACK_ID)
            .into_iter()
            .find(|p| p.code == RuleCode::UnescapedCharacter)
            .expect("E020 must be reported for a unit");
        assert_eq!(found.line, Some(line_of(&text, "unit = ")));
    }

    #[test]
    fn every_type_the_core_names_is_one_this_build_produces() {
        // `VALUE_TYPES` is the list `nkb lint` and the website name. A name in it
        // that the body rules did not produce would be a promise the validator
        // breaks, so each one is written into a value here and must pass.
        for kind in VALUE_TYPES {
            let body = match kind {
                "literal" => "type   = \"literal\"\nvalue  = \"a\"\n",
                "repeat" => "type   = \"repeat\"\nunit   = \"a\"\ncount  = 2\n",
                "next-date" => concat!(
                    "type    = \"next-date\"\n",
                    "month   = 3\n",
                    "week    = \"last\"\n",
                    "weekday = \"sunday\"\n",
                ),
                other => panic!("`{other}` is new - write a value of it into this test"),
            };
            let text = with_value(body);
            assert!(
                codes(&text).is_empty(),
                "{kind}: {:?}",
                check(&text, PACK_ID)
            );
        }
    }

    #[test]
    fn an_escape_outside_the_common_subset_is_caught_where_the_parser_accepts_it() {
        // Measured: this parser reads TOML 1.1.0 and takes this escape without a
        // word. Nothing but this rule stands between it and a pack that fails to
        // parse in somebody else's continuous integration.
        //
        // The doubled backslash below is deliberate. A single one would be an
        // escape of this source file, and the pack would then hold the letter A
        // rather than the sequence the rule is about - which is how this very
        // test passed for the wrong reason once already.
        let text = with_value("value  = \"A\\x41\"\n");
        let problems = check(&text, PACK_ID);
        let found = problems
            .iter()
            .find(|p| p.code == RuleCode::EscapeOutsideCommonSubset)
            .expect("E029 must be reported");
        assert_eq!(found.subject.as_deref(), Some("\\x"));
        assert_eq!(found.owner.as_deref(), Some("trailing-space"));
    }

    #[test]
    fn an_invisible_character_written_out_is_caught_and_attributed_to_its_value() {
        let text = with_value("value  = \"ab\u{200B}cd\"\n");
        let problems = check(&text, PACK_ID);
        let found = problems
            .iter()
            .find(|p| p.code == RuleCode::UnescapedCharacter)
            .expect("E020 must be reported");
        assert_eq!(found.subject.as_deref(), Some("\\u200B"));
        assert_eq!(found.owner.as_deref(), Some("trailing-space"));
        assert!(found.line.is_some(), "a problem must say where it is");
    }

    #[test]
    fn the_same_character_inside_single_quotes_is_e022_instead() {
        let text = with_value("value  = 'ab\u{200B}cd'\n");
        assert!(
            codes(&text).contains(&"E022"),
            "{:?}",
            check(&text, PACK_ID)
        );
        assert!(!codes(&text).contains(&"E020"), "one fault, one code");
    }

    #[test]
    fn a_long_written_out_value_is_a_warning_and_does_not_block_the_pack() {
        let long = "a".repeat(2001);
        let text = with_value(&format!("value  = \"{long}\"\n"));
        assert_eq!(codes(&text), vec!["W026"], "{:?}", check(&text, PACK_ID));
    }

    #[test]
    fn the_unit_of_a_recipe_is_spelled_by_the_same_rules_as_a_value() {
        // A recipe repeating an invisible character has to escape it too.
        // Checking only the `value` field would leave every generated value
        // unspelled.
        let text = with_value("type   = \"repeat\"\nunit   = \"\u{200B}\"\ncount  = 5\n");
        assert!(
            codes(&text).contains(&"E020"),
            "{:?}",
            check(&text, PACK_ID)
        );
    }

    #[test]
    fn the_escaped_unit_in_the_shipped_catalogue_passes() {
        // `len-100000-spaces` repeats an escaped plain space. Written this way it
        // is correct, and a rule that could not tell would break the catalogue.
        let text = with_value("type   = \"repeat\"\nunit   = \"\\u0020\"\ncount  = 100000\n");
        assert!(codes(&text).is_empty(), "{:?}", check(&text, PACK_ID));
    }

    const RECIPE_WITH_TEXT_COUNT: &str = "type   = \"repeat\"\nunit   = \"a\"\ncount  = \"5\"\n";
    const RECIPE_WITHOUT_COUNT: &str = "type   = \"repeat\"\nunit   = \"a\"\n";

    #[test]
    fn a_recipe_count_written_as_text_is_one_finding_and_not_two() {
        // E024 would say "declares no count" about a count the author can see on
        // the screen. E009 says the true thing, and E024 stays out of it.
        let text = with_value(RECIPE_WITH_TEXT_COUNT);
        let reported = codes(&text);
        assert!(reported.contains(&"E009"), "{reported:?}");
        assert!(!reported.contains(&"E024"), "{reported:?}");
    }

    #[test]
    fn a_recipe_that_really_is_missing_a_part_still_says_so() {
        // The other side of the precedence above. Suppressing E024 for a part
        // that is absent rather than mistyped would trade one silence for another.
        let text = with_value(RECIPE_WITHOUT_COUNT);
        assert!(
            codes(&text).contains(&"E024"),
            "{:?}",
            check(&text, PACK_ID)
        );
    }
}
