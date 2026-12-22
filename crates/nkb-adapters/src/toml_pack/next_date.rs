//! The validator's side of `type = "next-date"` (`pack-format.md` 6, `D133`).
//!
//! Its own file because it is a recipe of its own: the four fields, what makes
//! them name a day, and how two of them are compared. The reader in
//! `read_pack` takes the rule from [`rule_of`] here as well, so that the day the
//! program types is the day the validator judged.

use nkb_core::calendar::Weekday;
use nkb_core::lint::{LintProblem, RuleCode};
use nkb_core::next_date::{NextDate, TimeOfDay, Week};
use nkb_core::source_text::SourceText;
use nkb_core::text::LiteralText;
use toml_edit::{Item, Table};

use super::fields::span_line;

/// A value whose date is worked out on the day it is inserted: E018 for a rule
/// that names no day, E025 for text written beside it.
///
/// A part of the wrong TOML kind - `month = "3"` - is E009's finding, the way a
/// count written as text is for a repeat, and is not reported here a second
/// time. A part that is absent, or present and outside its vocabulary, is this
/// rule's: the subject is the field's name when it is missing and the field as
/// written when it is wrong, so the sentence can say which.
pub(super) fn check(text: &SourceText<'_>, table: &Table) -> Vec<LintProblem> {
    let mut problems = Vec::new();
    if table.contains_key("value") {
        problems.push(LintProblem::new(RuleCode::ValuePresentForNonLiteralType).about("value"));
    }

    for field in ["month", "week", "weekday"] {
        if !table.contains_key(field) {
            problems.push(LintProblem::new(RuleCode::NextDateRuleIncomplete).about(field));
        }
    }

    let wrong = |field: &str, shown: String, item: &Item| {
        LintProblem::new(RuleCode::NextDateRuleIncomplete)
            .at(span_line(text, item))
            .about(format!("{field} = {shown}"))
    };
    if let Some(item) = table.get("month")
        && let Some(month) = item.as_integer()
        && !(1..=12).contains(&month)
    {
        problems.push(wrong("month", month.to_string(), item));
    }
    for field in ["week", "weekday", "time"] {
        if let Some(item) = table.get(field)
            && let Some(word) = item.as_str()
            && !in_vocabulary(field, word)
        {
            // Escaped, so that a word carrying an invisible character shows
            // the reader why `sunday` was not read as Sunday.
            let shown = format!("\"{}\"", LiteralText::new(word).escape().as_str());
            problems.push(wrong(field, shown, item));
        }
    }
    problems
}

/// Whether `word` is one the format allows for `field`: the week and weekday
/// vocabularies, and a time written `HH:MM`.
fn in_vocabulary(field: &str, word: &str) -> bool {
    match field {
        "week" => Week::from_name(word).is_some(),
        "weekday" => Weekday::from_name(word).is_some(),
        _ => TimeOfDay::parse(word).is_some(),
    }
}

/// The rule a `next-date` value names, or nothing when it names no day.
///
/// The one reading of the four fields, shared by E016 here and by the reader in
/// `read_pack`, so that the validator and the program cannot disagree about
/// which day a file means.
pub(crate) fn rule_of(table: &Table) -> Option<NextDate> {
    let month = table.get("month").and_then(Item::as_integer)?;
    let week = Week::from_name(table.get("week").and_then(Item::as_str)?)?;
    let weekday = Weekday::from_name(table.get("weekday").and_then(Item::as_str)?)?;
    let time = match table.get("time") {
        None => None,
        Some(item) => Some(TimeOfDay::parse(item.as_str()?)?),
    };
    NextDate::new(u32::try_from(month).ok()?, week, weekday, time)
}

/// What E016 compares for a `next-date` value: the words as written, and the
/// month as the number. Two rules naming the same day are one value, and a rule
/// that names no day is E018's, so it has no key.
pub(super) fn key(table: &Table) -> Option<(String, i64)> {
    let rule = rule_of(table)?;
    let time = rule.time().map(TimeOfDay::written).unwrap_or_default();
    let words = format!("{} {} {time}", rule.week().name(), rule.weekday().name());
    Some((words, i64::from(rule.month())))
}

#[cfg(test)]
mod tests {
    use crate::toml_pack::check;
    use crate::toml_pack::test_kit::{GOOD, PACK_ID, codes, one_of, with_second_value, with_value};
    use nkb_core::lint::RuleCode;

    /// The spring clock change, as `time-zones` writes it.
    const SPRING: &str = "type    = \"next-date\"\nmonth   = 3\nweek    = \"last\"\nweekday = \"sunday\"\ntime    = \"02:30\"\n";

    /// SPRING with the line for `field` replaced by `line`, or removed when
    /// `line` is empty - and a refusal to hand back a text it did not change.
    fn spring_with(field: &str, line: &str) -> String {
        let changed: String = SPRING
            .lines()
            .map(|written| {
                if written.split_whitespace().next() == Some(field) {
                    line.to_owned()
                } else {
                    format!("{written}\n")
                }
            })
            .collect();
        assert_ne!(changed, SPRING, "SPRING has no line for {field}");
        with_value(&changed)
    }

    #[test]
    fn a_complete_next_date_rule_is_accepted() {
        let text = with_value(SPRING);
        assert_eq!(
            codes(&text),
            Vec::<&str>::new(),
            "{:?}",
            check(&text, PACK_ID)
        );
        // The time is optional: without it the value is a date alone.
        let dated = spring_with("time", "");
        assert_eq!(
            codes(&dated),
            Vec::<&str>::new(),
            "{:?}",
            check(&dated, PACK_ID)
        );
    }

    #[test]
    fn a_next_date_rule_missing_a_part_names_the_part_and_nothing_else() {
        for missing in ["month", "week", "weekday"] {
            let text = spring_with(missing, "");
            assert_eq!(
                codes(&text),
                vec!["E018"],
                "{missing}: {:?}",
                check(&text, PACK_ID)
            );
            let found = one_of(&text, RuleCode::NextDateRuleIncomplete);
            assert_eq!(found.subject.as_deref(), Some(missing));
            assert_eq!(found.owner.as_deref(), Some("trailing-space"));
        }
    }

    #[test]
    fn a_next_date_part_outside_its_vocabulary_is_shown_as_written() {
        // Escaped as the format escapes a value, so that an invisible character
        // in a weekday is something the reader can see.
        let zero_width = format!("{}u200B", '\\');
        for (field, line, subject) in [
            ("month", "month = 13\n".to_owned(), "month = 13".to_owned()),
            ("month", "month = 0\n".to_owned(), "month = 0".to_owned()),
            (
                "week",
                "week = \"fifth\"\n".to_owned(),
                "week = \"fifth\"".to_owned(),
            ),
            (
                "weekday",
                "weekday = \"Sunday\"\n".to_owned(),
                "weekday = \"Sunday\"".to_owned(),
            ),
            (
                "weekday",
                format!("weekday = \"sunday{zero_width}\"\n"),
                format!("weekday = \"sunday{zero_width}\""),
            ),
            (
                "time",
                "time = \"2:30\"\n".to_owned(),
                "time = \"2:30\"".to_owned(),
            ),
            (
                "time",
                "time = \"24:00\"\n".to_owned(),
                "time = \"24:00\"".to_owned(),
            ),
        ] {
            let text = spring_with(field, &line);
            assert_eq!(
                codes(&text),
                vec!["E018"],
                "{line}: {:?}",
                check(&text, PACK_ID)
            );
            let found = one_of(&text, RuleCode::NextDateRuleIncomplete);
            assert_eq!(found.subject.as_deref(), Some(subject.as_str()));
            assert!(
                found.line.is_some(),
                "{line}: the problem points at the field"
            );
        }
    }

    #[test]
    fn a_next_date_part_of_the_wrong_kind_is_one_finding_and_not_two() {
        // `month = "3"` is E009's, the way a count written as text is.
        let text = spring_with("month", "month = \"3\"\n");
        let reported = codes(&text);
        assert!(reported.contains(&"E009"), "{reported:?}");
        assert!(!reported.contains(&"E018"), "{reported:?}");
    }

    #[test]
    fn a_next_date_rule_carrying_text_as_well_has_two_answers() {
        let text = with_value(&format!("{SPRING}value   = \"2027-03-28 02:30\"\n"));
        assert_eq!(codes(&text), vec!["E025"], "{:?}", check(&text, PACK_ID));
    }

    #[test]
    fn two_next_date_values_naming_the_same_day_are_one_value() {
        let both = with_second_value(SPRING).replacen(GOOD, &with_value(SPRING), 1);
        let found = one_of(&both, RuleCode::DuplicateValueBody);
        assert_eq!(found.owner.as_deref(), Some("second"));

        // A different hour on the same day is a different value.
        let other_hour = SPRING.replace("02:30", "02:45");
        let apart = with_second_value(&other_hour).replacen(GOOD, &with_value(SPRING), 1);
        assert!(
            !codes(&apart).contains(&"E016"),
            "{:?}",
            check(&apart, PACK_ID)
        );
    }
}
