//! Turning a verdict of `nkb lint` into the lines a person reads.
//!
//! # Why the sentences live here and not next to the rules
//!
//! A rule carries a code, a severity and a status. It carries no words, because
//! words belong to a surface and the same rule is reported by two of them. This
//! module is the words of `nkb lint`: the command line prints them, and the
//! browser extension shows them beside a pack it imported (`D209`), because a
//! tester who imports a folder there may have no `nkb` to run.
//!
//! Every sentence below is reached through a key with exactly one value, and it
//! will never get a second one: `nkb lint` speaks English only, while the
//! graphical interface is the part that gets translated. The extension shows
//! the lines as `nkb lint` prints them, so a line found in one can be looked up
//! in the other. The mechanism is shared, the key space is not.
//!
//! # What the shape of a line is for
//!
//! `file:line  CODE  sentence` is the shape editors and build logs already know
//! how to jump to. Getting that right costs nothing and saves a contributor from
//! searching a file by eye.
//!
//! # Somebody else's text is escaped before it is printed
//!
//! The file name, the keys and identifiers a problem names, and the parser's own
//! message all come from a file a stranger wrote (untouchable rule 24). They go
//! out through `escaped_prose`, the rule the report block uses, so a name holding
//! `ESC` cannot recolour the terminal and one holding a direction override cannot
//! reorder the line (R25). The JSON document keeps them as data: the `message`
//! there is this module's sentence, so it is escaped too.

use nkb_app::PACK_FILE_LIMIT;
use nkb_core::description::MIN_BREAKS_CODE_POINTS;
use nkb_core::identity::is_pack_id;
use nkb_core::lint::{
    LintProblem, LintReport, LintRule, MAX_VALUES_PER_PACK, RULES, RuleCode, RuleCoverage,
    RuleStatus, Severity, SkipReason, SkippedRule,
};
use nkb_core::prose;
use nkb_core::schema::{FIELD_KINDS, RELATIONS, RISK_LEVELS, VALUE_TYPES};
use nkb_core::text::escaped_prose;

use crate::english::{listed, plural};

/// A field a problem names, as it may be printed (R25): absent is empty.
fn shown(field: Option<&str>) -> String {
    escaped_prose(field.unwrap_or(""))
}

/// The subject and the owner of a problem, as they may be printed.
fn named(problem: &LintProblem) -> (String, String) {
    (
        shown(problem.subject.as_deref()),
        shown(problem.owner.as_deref()),
    )
}

/// The most a pack file may hold, as the sentences say it (R06).
#[must_use]
pub fn pack_file_limit() -> String {
    format!("{} MiB", PACK_FILE_LIMIT / (1024 * 1024))
}
use nkb_core::schema::kind_of;

/// The format version this build reads, quoted in the message about newer ones.
const SUPPORTED_FORMAT: &str = "1";

/// One line per problem, in the shape a build log can be jumped through.
#[must_use]
pub fn lines(report: &LintReport, file: &str) -> Vec<String> {
    let file = escaped_prose(file);
    report
        .problems
        .iter()
        .map(|problem| {
            let place = problem
                .line
                .map_or_else(|| file.clone(), |line| format!("{file}:{line}"));
            format!("{place}  {}  {}", problem.code.as_str(), sentence(problem))
        })
        .collect()
}

/// The closing lines: what was found, and what was not even looked for.
///
/// The second half is the point. A validator that runs eight rules and reports a
/// clean file invites the reader to conclude the pack is fine, and "nobody
/// looked" is a different answer from "somebody looked and found nothing".
#[must_use]
pub fn summary(report: &LintReport) -> Vec<String> {
    let coverage = RuleCoverage::measure();
    let mut lines = vec![
        format!(
            "{}, {}.",
            plural(report.errors(), "error"),
            plural(report.warnings(), "warning")
        ),
        format!(
            "Checked {} of {} rules{}. {} not checked - run `nkb lint --explain` to see which and why.",
            coverage.checked,
            coverage.total,
            if coverage.partly == 0 {
                String::new()
            } else {
                format!(", {} of them only in part", coverage.partly)
            },
            coverage.unchecked()
        ),
    ];

    // The line above counts what this build does with the rules, which is the
    // same number for every file. It stops being the whole truth the moment a
    // rule this build runs could not be run over the file in hand, and the
    // difference is invisible unless it is said here, next to the claim it
    // qualifies.
    if !report.skipped.is_empty() {
        lines.push(format!(
            "{} could not be checked for this file:",
            plural(report.skipped.len(), "more rule")
        ));
        lines.extend(
            report
                .skipped
                .iter()
                .map(|skipped| format!("  {}  {}", skipped.code.as_str(), skip_sentence(skipped))),
        );
    }

    // Required by the format specification, which asks the tool to say this out
    // loud rather than let silence read as stability.
    lines
        .push("The pack format is not frozen yet: a later release may still change it.".to_owned());
    lines
}

/// Why one rule could not be run over the file in hand.
///
/// Each reason names a different repair, which is the whole argument for keeping
/// them apart: a reader told only "not checked" learns that something is wrong
/// and nothing about what to do next.
#[must_use]
pub fn skip_sentence(skipped: &SkippedRule) -> String {
    let subject = shown(skipped.subject.as_deref());
    match skipped.reason {
        SkipReason::TranslatedPackNotNamed => {
            "`translates` names no pack, so there was nothing to compare against.".to_owned()
        }
        SkipReason::TranslatedPackNotFound => format!(
            "the pack this file translates, `{subject}`, is not beside it, so its identifiers could not be read."
        ),
        SkipReason::TranslatedPackUnreadable => format!(
            "`{subject}.toml` is there and would not open. Check its permissions - this is about that file, not this one."
        ),
        SkipReason::TranslatedPackNotUtf8 => format!(
            "`{subject}.toml` is not UTF-8, so it holds no identifiers to compare against. Fix that file, then run this one again."
        ),
        SkipReason::TranslatedPackTooLarge => format!(
            "`{subject}.toml` is larger than {}, the most a pack file may be, so it was not read. This is about that file, not this one.",
            pack_file_limit()
        ),
        SkipReason::TranslatedPackDidNotParse => format!(
            "`{subject}.toml` is not valid TOML, so nothing could be read out of it. Lint that file first."
        ),
        SkipReason::TranslatedPackIsATranslation => format!(
            "`{subject}` is a translation and not a pack, so it names no entries of its own to compare against. Point `translates` at the pack itself."
        ),
    }
}

/// Every rule, its code, and whether this build runs it.
#[must_use]
pub fn explanation() -> Vec<String> {
    let mut lines = vec![
        "Every rule the pack format defines, and what this build does with it.".to_owned(),
        String::new(),
    ];
    lines.extend(RULES.iter().map(|rule| {
        format!(
            "{}  {:<8}  {}",
            rule.code.as_str(),
            match rule.severity {
                Severity::Error => "blocking",
                Severity::Warning => "warning",
            },
            explanation_for(*rule)
        )
    }));
    lines
}

/// What this build does with one rule, in a phrase.
///
/// Pulled out of the loop above so a test can ask it about a status the register
/// currently has no member of. A status with nothing behind it today is still a
/// name in the published contract, and a rule written next month will carry it.
fn explanation_for(rule: LintRule) -> &'static str {
    match rule.status {
        RuleStatus::Checked => "checked",
        RuleStatus::PartlyChecked => {
            "checked in part - one half of the rule waits on an unsettled question"
        }
        RuleStatus::NotImplemented => "not checked - not implemented yet",
        RuleStatus::AwaitingDecision => {
            "not checked - waiting on an unsettled question in the format"
        }
        RuleStatus::RequiresPublishedVersion => {
            "not checked here - needs the published pack to compare against"
        }
        RuleStatus::PreemptedByEarlierRule => {
            "not checked here - a parser following the specification refuses the file first, so E004 arrives instead"
        }
    }
}

/// What a field should have held, in words rather than in parser vocabulary.
///
/// Looked up in the core rather than repeated here, so that the message and the
/// check cannot disagree about what the format says.
fn expected(field: &str) -> &'static str {
    kind_of(field).map_or("a value of another kind", |kind| kind.as_str())
}

/// A closed list of the format in a sentence, each word as it is written in
/// a pack file.
fn quoted_list(words: &[&str]) -> String {
    let quoted: Vec<String> = words.iter().map(|word| format!("`{word}`")).collect();
    listed(&quoted)
}

/// The sentences about a word outside one of the format's closed lists: `risk`
/// (E017) and a field kind (E028), each for the pack or for one value. The
/// list in the sentence is the one the validator checks against.
fn vocabulary_sentence(code: RuleCode, owner: &str, subject: &str) -> String {
    let whose = if owner == "pack" {
        "the pack".to_owned()
    } else {
        format!("value `{owner}`")
    };
    match code {
        RuleCode::RiskOutsideVocabulary if owner == "pack" => format!(
            "{whose} sets `risk` to `{subject}`. The format has {}, and anything else is read as normal - so a pack meaning to warn about its values would ship them unmarked.",
            listed(&RISK_LEVELS)
        ),
        RuleCode::RiskOutsideVocabulary => format!(
            "{whose} sets `risk` to `{subject}`. The format has {}, and anything else is read as normal - so a value meaning to warn would be inserted with no warning shown.",
            listed(&RISK_LEVELS)
        ),
        _ => format!(
            "{whose} names field kind `{subject}`, which is not in the format's closed list: {}. Pick the nearest one rather than coining one.",
            listed(&FIELD_KINDS)
        ),
    }
}

/// The sentences about which kind a value is: a kind this build does not
/// produce (E023), and a `next-date` rule that names no day (E018). The subject
/// of E018 is the field's name when it is missing and the field as written when
/// it is wrong (`toml_pack/next_date.rs`).
fn kind_sentence(code: RuleCode, owner: &str, subject: &str) -> String {
    match code {
        RuleCode::NextDateRuleIncomplete if subject.contains(" = ") => format!(
            "value `{owner}` is a `next-date` with {subject}, which names no day. Write the month as 1 to 12, the week as first, second, third, fourth or last, the weekday in lower case English and the time as HH:MM."
        ),
        RuleCode::NextDateRuleIncomplete => format!(
            "value `{owner}` is a `next-date` and declares no `{subject}`. A rule needs a month, a week and a weekday to name a day."
        ),
        _ => format!(
            "value `{owner}` declares type `{subject}`. This build produces {} - the other names are reserved and not yet defined.",
            quoted_list(&VALUE_TYPES)
        ),
    }
}

/// The sentences about a pair (E040, E041, E042 and W043). The subject is the
/// half, or the relation, the sentence is about.
fn pair_sentence(code: RuleCode, owner: &str, subject: &str) -> String {
    match code {
        RuleCode::PairEndpointUnknown => format!(
            "pair `{owner}` names `{subject}` as one of its two halves, and no value in this pack has that id. A pair joins values that already exist, so that each half keeps its own description and can be cited on its own."
        ),
        RuleCode::UnknownRelation => format!(
            "pair `{owner}` declares relation `{subject}`. The format has {} - a relation nothing recognises is a pair the palette cannot present.",
            listed(&RELATIONS)
        ),
        RuleCode::PairEndpointsIdentical => format!(
            "pair `{owner}` names `{subject}` on both sides. A pair is two values put next to each other, and one value twice compares nothing with nothing."
        ),
        _ => format!(
            "pair `{owner}` has `{subject}` as its half b, and it is not the value written right after its half a. A tester presses once for a and once more for b, and that second press types whatever follows a - move `{subject}` to stand right after it."
        ),
    }
}

/// The sentences about the half of a value that explains it (E030, E031, W032,
/// W033 and W034). The owner is the value, and the subject of E031 is the length
/// of `breaks` in code points, or `name` when it only says the name again.
fn description_sentence(code: RuleCode, owner: &str, subject: &str) -> String {
    match code {
        RuleCode::MissingBreaks => format!(
            "value `{owner}` declares no `breaks`. It is the field this catalogue exists for: say what this value usually breaks and why, or the value is a curiosity rather than a test case."
        ),
        RuleCode::BreaksTooShortOrEchoesName if subject == "name" => format!(
            "value `{owner}` has a `breaks` that only says its name again. The name is already on the screen beside it, so this value arrives with no explanation at all."
        ),
        RuleCode::BreaksTooShortOrEchoesName => format!(
            "value `{owner}` has a `breaks` of {}, where the format asks for {MIN_BREAKS_CODE_POINTS}. Say what this value usually breaks and why - the sentence is the work this catalogue is made of.",
            subject.parse().map_or_else(
                |_| format!("{subject} characters"),
                |n| plural(n, "character")
            )
        ),
        RuleCode::MissingExpect => format!(
            "value `{owner}` declares no `expect`. Without it a tester sees what happened and has nothing to compare it against, so a bug and correct behaviour look the same."
        ),
        RuleCode::ValueWithoutSourceInSourcedPack => format!(
            "value `{owner}` names no `source`, in a pack whose other values name theirs. It inherits the pack's, which credits somebody with work that may not be theirs."
        ),
        _ => format!(
            "value `{owner}` has a `breaks` carrying no English word. A source pack is written in English and translated in a file of its own - if this one is English after all, this line is the whole cost."
        ),
    }
}

/// The sentences about the prose of a pack (E035 and E036). The subject is the
/// field, a colon and what was found in it (`toml_pack/prose.rs`): the
/// characters in escaped notation, or the length in code points. The owner is
/// `pack`, a value or pair, an entry of a translation, or nothing for the root
/// of a translation.
fn prose_sentence(code: RuleCode, owner: &str, subject: &str) -> String {
    let (field, found) = subject.split_once(": ").unwrap_or((subject, ""));
    let whose = match owner {
        "" => format!("this file's `{field}`"),
        "pack" => format!("the pack's `{field}`"),
        _ => format!("`{field}` of `{owner}`"),
    };
    if code == RuleCode::UnseenCharacterInProse {
        return format!(
            "{whose} holds {found}, which a reader cannot see or a terminal acts on. Prose is shown to people, so write it with visible characters only - an escape in the file reads back as the same character."
        );
    }
    let limit = prose::limit_of(field).unwrap_or(prose::OTHER_TEXT_LIMIT);
    format!(
        "{whose} has {found} characters, where the format allows {limit}. Prose this long goes unread - say it in fewer words."
    )
}

/// The sentence for one problem. Says what happened and what to do next - a
/// message with only the first half is unfinished.
pub fn sentence(problem: &LintProblem) -> String {
    let (subject, owner) = named(problem);
    let (subject, owner) = (subject.as_str(), owner.as_str());

    match problem.code {
        RuleCode::MissingOrUnsupportedFormat if subject.is_empty() => {
            "no `format` key. Add `format = 1` as the first line, so a later version can refuse this file instead of misreading it.".to_owned()
        }
        RuleCode::MissingOrUnsupportedFormat => format!(
            "format {subject} is newer than this build reads ({SUPPORTED_FORMAT}). Update Naughty Keyboard, or write the pack in format {SUPPORTED_FORMAT}."
        ),
        RuleCode::UnknownKey if owner.is_empty() => format!(
            "unknown top level key `{subject}`. The format has format, pack, values and pairs - check for a typo, because a key nobody reads is a setting nobody applied."
        ),
        RuleCode::UnknownKey if owner == "pack" => format!(
            "the pack declares `{subject}`, which the format does not define. A key nobody reads is a setting nobody applied - check for a typo."
        ),
        RuleCode::UnknownKey => format!(
            "`{owner}` declares `{subject}`, which the format does not define. A key nobody reads is a setting nobody applied - check for a typo."
        ),
        RuleCode::RiskOutsideVocabulary | RuleCode::FieldOutsideVocabulary => {
            vocabulary_sentence(problem.code, owner, subject)
        }
        RuleCode::TranslatesNonPack => format!(
            "`translates` names `{subject}`, which is itself a translation rather than a source pack. A translation follows a pack, and a chain of them has no pack at the end to follow."
        ),
        RuleCode::MissingRequiredField if owner.is_empty() => format!(
            "no `[{subject}]` table. A pack declares its identity, version and licence there."
        ),
        RuleCode::MissingRequiredField if owner == "pack" => format!(
            "the pack declares no `{subject}`. The format requires it of every pack."
        ),
        RuleCode::MissingRequiredField => format!(
            "value `{owner}` declares no `{subject}`. The format requires it of every value."
        ),
        RuleCode::NotValidToml => format!(
            "not valid TOML: {subject}. Nothing else in this file could be checked."
        ),
        RuleCode::NotUtf8OrByteOrderMark => {
            "the file is not UTF-8, or starts with a byte order mark. Save it as UTF-8 with no mark - the mark is a value in this catalogue, not punctuation.".to_owned()
        }
        RuleCode::LineEndingNotNewline => {
            "a line ending other than a single newline. Save the file with newline endings - the two-character ending is a test value here, not a file style.".to_owned()
        }
        RuleCode::TabUsedForIndentation => {
            "a tab is used to indent. Indent with spaces - the tab character is a value in this catalogue and must not also be its punctuation.".to_owned()
        }
        RuleCode::FieldOfUnusableType if owner == "pack" => format!(
            "the pack gives `{subject}` a value the format cannot read as {}. A field of the wrong kind is read as absent everywhere after this, so the setting written here is one nobody applied.",
            expected(subject)
        ),
        RuleCode::FieldOfUnusableType => format!(
            "value `{owner}` gives `{subject}` a value the format cannot read as {}. A field of the wrong kind is read as absent everywhere after this, so what was written here is silently missing.",
            expected(subject)
        ),
        RuleCode::PackWithoutValues => {
            "the pack declares no values. It would load, appear in the palette and insert nothing.".to_owned()
        }
        RuleCode::UnescapedCharacter => format!(
            "value `{owner}` writes {subject} out instead of escaping it. A reviewer cannot see it and an editor can drop it - write it as {subject}."
        ),
        RuleCode::LiteralStringForEscapableValue => format!(
            "value `{owner}` needs {subject} escaped, but is written in single quotes where nothing is an escape. Use double quotes and write {subject}."
        ),
        RuleCode::UnknownValueType | RuleCode::NextDateRuleIncomplete => {
            kind_sentence(problem.code, owner, subject)
        }
        RuleCode::RepeatCountOutOfRange if subject.parse::<i64>().is_err() => format!(
            "value `{owner}` repeats and declares no `{subject}`. A recipe needs both a unit and a count to describe anything."
        ),
        RuleCode::RepeatCountOutOfRange => format!(
            "value `{owner}` repeats {subject} times, outside the range 1 to 1000000. Above that, inserting takes longer than a tester will wait."
        ),
        RuleCode::ValuePresentForNonLiteralType => format!(
            "value `{owner}` carries a recipe and a `{subject}` at once. Remove one - nothing says which of the two the tool would send."
        ),
        RuleCode::RepeatProductTooLarge => format!(
            "value `{owner}` describes more than 1000000 code points. The count alone is in range - it is the unit multiplied by the count that is not."
        ),
        RuleCode::EscapeOutsideCommonSubset => format!(
            "value `{owner}` uses the escape `{subject}`, which is valid in TOML 1.1.0 and an error in 1.0.0. Write the character itself, so the pack parses for everyone who receives it."
        ),
        RuleCode::LiteralValueVeryLong => format!(
            "value `{owner}` writes out {subject} characters that are one piece repeated. Write it as `type = \"repeat\"` - a recipe stays reviewable where a wall of text does not."
        ),
        // E010 carries one code for two faults, and they send the reader to do
        // different things. Which one it is comes from the same function that
        // decided it in the adapter, so the two cannot drift apart.
        RuleCode::PackIdMismatch if !is_pack_id(subject) => format!(
            "the pack declares id `{subject}`, which is not the shape of a pack identifier. Use lower case letters, digits and hyphens, two to forty characters, starting with a letter."
        ),
        RuleCode::PackIdMismatch => format!(
            "the pack declares id `{subject}`, which is not this file's name. A pack is addressed by its file name, so rename one of the two to match the other."
        ),
        RuleCode::DuplicateValueId => format!(
            "value `{owner}` takes an id a value above it already uses. Ids are unique within a pack and are never reused, or a report citing `{subject}` resolves to two different values."
        ),
        RuleCode::ValueIdMalformed => format!(
            "value `{owner}` has an id outside the format's alphabet. Use lower case letters, digits and hyphens, up to forty eight characters, starting with a letter or a digit."
        ),
        RuleCode::ReplacedByUnknownId => format!(
            "value `{owner}` names `{subject}` as its successor and no value in this pack has that id. A retired value is still cited by reports written years ago, so its successor has to resolve."
        ),
        RuleCode::MissingBreaks
        | RuleCode::BreaksTooShortOrEchoesName
        | RuleCode::MissingExpect
        | RuleCode::ValueWithoutSourceInSourcedPack
        | RuleCode::BreaksProbablyNotEnglish => description_sentence(problem.code, owner, subject),
        RuleCode::PairEndpointUnknown
        | RuleCode::UnknownRelation
        | RuleCode::PairEndpointsIdentical
        | RuleCode::PairHalvesNotConsecutive => pair_sentence(problem.code, owner, subject),
        RuleCode::TranslationCarriesValue if owner.is_empty() => format!(
            "this translation carries `{subject}`, which decides what gets inserted into somebody else's application. A translation may change prose and nothing else - that is a safety property of the format, not a matter of tidiness."
        ),
        RuleCode::TranslationCarriesValue => format!(
            "the translation of `{owner}` carries `{subject}`, which decides what gets inserted into somebody else's application. A translation may change prose and nothing else - that is a safety property of the format, not a matter of tidiness."
        ),
        RuleCode::DuplicateValueBody => format!(
            "value `{owner}` is written exactly like `{subject}` earlier in this pack, so pressing the shortcut twice inserts the same thing twice. Usually an escape was lost: check that this value still says what its description claims."
        ),
        RuleCode::TranslatesUnknownPack if is_pack_id(subject) => format!(
            "this file translates `{subject}`, and there is no `{subject}.toml` beside it. A translation follows its pack and cannot be read on its own."
        ),
        RuleCode::TranslatesUnknownPack => format!(
            "`translates` is set to `{subject}`, which is not the shape a pack identifier has: lower case letters, digits and hyphens, starting with a letter. Nothing was looked for on disk under that name."
        ),
        RuleCode::PackWithoutTags => {
            "the pack declares no `tags`. Search in the palette reads them, so without any the pack is reachable only by somebody who already knows its name - which is nobody, the first time.".to_owned()
        }
        RuleCode::PackTooLarge => format!(
            "the pack holds {subject} values, where the format suggests at most {MAX_VALUES_PER_PACK}. A tester meets them in the order they are written, so a pack this long has a tail nobody reaches - split it by what the values are for."
        ),
        RuleCode::OffensiveValueInOrdinaryPack => format!(
            "value `{owner}` marks itself offensive inside a pack that does not. The palette flags it before a tester sends it, and nothing around it explains why - mark the pack, or move this value to one that is already marked."
        ),
        // Names no particular cause. Field order and the gap before an equals
        // sign are the usual two, and this rule also catches a file whose bytes
        // are wrong in a way the formatter would settle - so a sentence that
        // listed the usual two would be wrong exactly where it was most specific.
        RuleCode::FileNotCanonical => {
            "this file is not in the shape `nkb fmt` writes. Run `nkb fmt` on it, and a difference in a pull request stays a difference of content rather than of style.".to_owned()
        }
        RuleCode::TranslationRefersToMissingId => format!(
            "this translation describes `{subject}`, which the pack it translates does not have. Translations carry no version of their own, so an entry outlives whatever it described - delete it, or point it at the identifier that replaced it."
        ),
        RuleCode::UnseenCharacterInProse | RuleCode::ProseTooLong => {
            prose_sentence(problem.code, owner, subject)
        }
        // Every other rule is registered and not yet run, so no problem carrying
        // its code can reach this point. Answering with the code rather than with
        // a crash keeps a validator from taking somebody's build down with it.
        other => format!("{} reported with no message written yet.", other.as_str()),
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use nkb_core::lint::LintProblem;

    #[test]
    fn a_hostile_file_name_key_or_identifier_is_printed_escaped() {
        // R25: what a stranger chose goes out escaped. ESC in the file name would
        // recolour the terminal, and the override in the key would reorder the line.
        let mut report = LintReport::default();
        report.push(
            LintProblem::new(RuleCode::UnknownKey)
                .about("risk\u{202E}")
                .owned_by("bad\u{1B}[2J"),
        );
        let printed = lines(&report, "evil\u{1B}[31m.toml").join("\n");
        assert!(printed.starts_with(r"evil\u001B[31m.toml  "), "{printed}");
        assert!(printed.contains(r"`bad\u001B[2J`"), "{printed}");
        assert!(printed.contains(r"`risk\u202E`"), "{printed}");
        assert!(!printed.contains('\u{1B}') && !printed.contains('\u{202E}'));
    }

    fn one(problem: LintProblem) -> String {
        let mut report = LintReport::default();
        report.push(problem);
        lines(&report, "whitespace.toml")
            .first()
            .cloned()
            .unwrap_or_default()
    }

    #[test]
    fn a_field_kind_outside_the_list_names_its_owner_and_every_kind_allowed() {
        // Somebody writing a first pack cannot pick "the nearest listed kind"
        // from a list nobody showed them, and the pack table is not a value.
        let pack = one(LintProblem::new(RuleCode::FieldOutsideVocabulary)
            .at(12)
            .about("e-mail")
            .owned_by("pack"));
        assert!(
            pack.contains("  E028  the pack names field kind `e-mail`"),
            "{pack}"
        );
        let value = one(LintProblem::new(RuleCode::FieldOutsideVocabulary)
            .at(30)
            .about("e-mail")
            .owned_by("login"));
        assert!(value.contains("  E028  value `login` names"), "{value}");
        for line in [&pack, &value] {
            for kind in FIELD_KINDS {
                assert!(line.contains(kind), "{kind} is missing from: {line}");
            }
        }
    }

    #[test]
    fn a_short_breaks_of_one_character_is_counted_in_the_singular() {
        let line = one(LintProblem::new(RuleCode::BreaksTooShortOrEchoesName)
            .at(19)
            .about("1")
            .owned_by("emoji"));
        assert!(line.contains("a `breaks` of 1 character,"), "{line}");
        let line = one(LintProblem::new(RuleCode::BreaksTooShortOrEchoesName)
            .at(19)
            .about("12")
            .owned_by("emoji"));
        assert!(line.contains("a `breaks` of 12 characters,"), "{line}");
    }

    #[test]
    fn a_line_carries_the_file_the_place_and_the_code() {
        let line = one(LintProblem::new(RuleCode::PackWithoutValues).at(12));
        assert!(line.starts_with("whitespace.toml:12  E008  "), "{line}");
    }

    #[test]
    fn a_problem_about_the_whole_file_names_the_file_without_a_line() {
        // A colon with nothing after it would send an editor to line zero, which
        // exists in no file.
        let line = one(LintProblem::new(RuleCode::MissingOrUnsupportedFormat));
        assert!(line.starts_with("whitespace.toml  E001  "), "{line}");
    }

    #[test]
    fn a_missing_field_names_the_value_it_belongs_to() {
        let line = one(LintProblem::new(RuleCode::MissingRequiredField)
            .at(20)
            .about("since")
            .owned_by("trailing-space"));
        assert!(
            line.contains("value `trailing-space` declares no `since`"),
            "{line}"
        );
    }

    #[test]
    fn a_missing_pack_field_is_worded_differently_from_a_missing_value_field() {
        // Same code, two owners, two repairs. One sentence for both would make
        // the reader open the file to find out which half is wrong.
        let pack = one(LintProblem::new(RuleCode::MissingRequiredField)
            .at(3)
            .about("license")
            .owned_by("pack"));
        let value = one(LintProblem::new(RuleCode::MissingRequiredField)
            .at(9)
            .about("license")
            .owned_by("bool-no"));
        assert_ne!(pack, value);
        assert!(pack.contains("the pack declares no `license`"), "{pack}");
    }

    #[test]
    fn a_newer_format_says_which_version_was_found_and_which_is_read() {
        let line = one(LintProblem::new(RuleCode::MissingOrUnsupportedFormat)
            .at(1)
            .about("2"));
        assert!(line.contains("format 2 is newer"), "{line}");
        assert!(line.contains('1'), "{line}");
    }

    #[test]
    fn the_parser_message_survives_into_the_line() {
        let line = one(LintProblem::new(RuleCode::NotValidToml)
            .at(4)
            .about("invalid float, expected `nan`"));
        assert!(line.contains("invalid float"), "{line}");
    }

    #[test]
    fn the_summary_says_how_much_was_not_even_looked_at() {
        // The half that keeps a clean verdict honest.
        //
        // Checked against the register rather than against a number written here.
        // A remembered number turns every new rule into a red test for the wrong
        // reason, and worse, it can stay green while the sentence and the
        // register disagree - which is the one failure this line exists to stop.
        let coverage = RuleCoverage::measure();
        let text = summary(&LintReport::default()).join("\n");

        assert!(text.contains("0 errors, 0 warnings."), "{text}");
        assert!(
            text.contains(&format!(
                "Checked {} of {} rules",
                coverage.checked, coverage.total
            )),
            "{text}"
        );
        assert!(
            text.contains(&format!("{} not checked", coverage.unchecked())),
            "{text}"
        );
        assert!(
            text.contains(&format!("{} of them only in part", coverage.partly)),
            "a rule that runs in part must be visible in the summary: {text}"
        );
    }

    #[test]
    fn the_summary_says_the_format_is_still_changeable() {
        // Required by the format specification: silence reads as stability, and
        // this format is not stable yet, releases included.
        let text = summary(&LintReport::default()).join("\n");
        assert!(text.contains("not frozen yet"), "{text}");
    }

    #[test]
    fn one_problem_is_singular_and_two_are_plural() {
        let mut report = LintReport::default();
        report.push(LintProblem::new(RuleCode::PackWithoutValues));
        assert!(summary(&report).join("\n").contains("1 error,"));

        report.push(LintProblem::new(RuleCode::UnknownKey));
        assert!(summary(&report).join("\n").contains("2 errors,"));
    }

    #[test]
    fn the_explanation_lists_every_rule_and_distinguishes_the_reasons() {
        let text = explanation().join("\n");
        for rule in &RULES {
            assert!(
                text.contains(rule.code.as_str()),
                "missing {}",
                rule.code.as_str()
            );
        }
        // Every reason a rule is not run must read differently, or the register
        // collapses back into one undifferentiated silence.
        //
        // Asked of the rendering rather than of the register. Written the other
        // way it asserted that "not implemented yet" appears in the output, and
        // that stopped being true the day the last unwritten rule was written -
        // failing for the one reason that is good news.
        let phrases = [
            RuleStatus::Checked,
            RuleStatus::PartlyChecked,
            RuleStatus::NotImplemented,
            RuleStatus::AwaitingDecision,
            RuleStatus::RequiresPublishedVersion,
            RuleStatus::PreemptedByEarlierRule,
        ]
        .map(|status| {
            explanation_for(LintRule {
                code: RuleCode::PackWithoutTags,
                severity: Severity::Warning,
                status,
            })
        });
        for (index, phrase) in phrases.iter().enumerate() {
            assert!(!phrase.is_empty());
            assert!(
                !phrases[index + 1..].contains(phrase),
                "two statuses read the same: {phrase}"
            );
        }

        // And the reasons that a rule in today's register actually carries have
        // to reach the page a person reads.
        for rule in RULES.iter().filter(|r| r.status != RuleStatus::Checked) {
            assert!(
                text.contains(explanation_for(*rule)),
                "{} is not fully checked and says nothing about why: {text}",
                rule.code.as_str()
            );
        }
    }

    #[test]
    fn every_reason_a_rule_can_be_skipped_for_says_something_different() {
        // The same guard as the one below, for the other half of the mechanism.
        // A reason added later with no sentence would print an empty line where
        // the explanation belongs, and a reason that reused an existing sentence
        // would send the reader to the wrong repair - which is the only thing
        // these reasons exist to get right.
        let reasons = [
            SkipReason::TranslatedPackNotNamed,
            SkipReason::TranslatedPackNotFound,
            SkipReason::TranslatedPackUnreadable,
            SkipReason::TranslatedPackNotUtf8,
            SkipReason::TranslatedPackTooLarge,
            SkipReason::TranslatedPackDidNotParse,
            SkipReason::TranslatedPackIsATranslation,
        ];
        let mut written = std::collections::HashSet::new();
        for reason in reasons {
            let text = skip_sentence(
                &SkippedRule::new(RuleCode::TranslationRefersToMissingId, reason)
                    .about("unicode-text"),
            );
            assert!(
                text.len() > 20,
                "{} has no sentence worth reading",
                reason.as_str()
            );
            assert!(
                written.insert(text.clone()),
                "{} repeats a sentence another reason already uses: {text}",
                reason.as_str()
            );
        }
    }

    #[test]
    fn the_summary_qualifies_its_own_count_when_a_rule_could_not_be_run_here() {
        // The count above it is a property of the build and is the same in every
        // report. Left alone beside a skipped rule it overstates what happened to
        // the file in hand, which is the one place the overstatement is invisible.
        let mut report = LintReport::default();
        report.skip(
            SkippedRule::new(
                RuleCode::TranslationRefersToMissingId,
                SkipReason::TranslatedPackNotFound,
            )
            .about("unicode-text"),
        );
        let text = summary(&report).join("\n");
        assert!(text.contains("Checked 43 of 49 rules"), "{text}");
        assert!(
            text.contains("1 more rule could not be checked for this file"),
            "{text}"
        );
        assert!(text.contains("W052"), "{text}");

        // And an ordinary report says none of that, or every run would carry a
        // line about nothing.
        let quiet = summary(&LintReport::default()).join("\n");
        assert!(
            !quiet.contains("could not be checked for this file"),
            "{quiet}"
        );
    }

    #[test]
    fn a_date_rule_says_whether_a_part_is_missing_or_names_no_day() {
        // The subject tells the two apart: a field's name when it is absent, the
        // field as written when it is wrong (`toml_pack/next_date.rs`).
        let missing = sentence(
            &LintProblem::new(RuleCode::NextDateRuleIncomplete)
                .about("weekday")
                .owned_by("spring"),
        );
        assert!(missing.contains("declares no `weekday`"), "{missing}");
        let wrong = sentence(
            &LintProblem::new(RuleCode::NextDateRuleIncomplete)
                .about("week = \"fifth\"")
                .owned_by("spring"),
        );
        assert!(
            wrong.contains("with week = \"fifth\", which names no day"),
            "{wrong}"
        );
        let kind = sentence(
            &LintProblem::new(RuleCode::UnknownValueType)
                .about("date-offset")
                .owned_by("spring"),
        );
        assert!(kind.contains("declares type `date-offset`"), "{kind}");
    }

    #[test]
    fn prose_findings_name_the_field_its_owner_and_what_was_found() {
        let unseen = one(LintProblem::new(RuleCode::UnseenCharacterInProse)
            .at(9)
            .about(r"breaks: \u202E \u000A")
            .owned_by("rli-in-file-name"));
        assert!(
            unseen.contains(r"`breaks` of `rli-in-file-name` holds \u202E \u000A, which"),
            "{unseen}"
        );

        let pack = sentence(
            &LintProblem::new(RuleCode::ProseTooLong)
                .about("description: 3200000")
                .owned_by("pack"),
        );
        assert!(
            pack.contains(
                "the pack's `description` has 3200000 characters, where the format allows 300."
            ),
            "{pack}"
        );

        // The root of a translation names its language and has no owner.
        let root = sentence(&LintProblem::new(RuleCode::ProseTooLong).about("language: 301"));
        assert!(root.starts_with("this file's `language` has 301"), "{root}");

        // Each field is told its own limit.
        let breaks = sentence(
            &LintProblem::new(RuleCode::ProseTooLong)
                .about("breaks: 1001")
                .owned_by("a-value"),
        );
        assert!(breaks.contains("where the format allows 1000."), "{breaks}");
    }

    #[test]
    fn every_rule_that_can_report_has_a_sentence_written_for_it() {
        // The guard that keeps the fallback from becoming a hiding place: a rule
        // this build runs must be able to say what it found.
        //
        // A rule running only in part belongs here too, and did not at first.
        // It reports findings like any other, so leaving it out let a whole
        // status slip past the check that exists to catch exactly this.
        for rule in RULES
            .iter()
            .filter(|r| matches!(r.status, RuleStatus::Checked | RuleStatus::PartlyChecked))
        {
            let text = sentence(&LintProblem::new(rule.code));
            assert!(
                !text.contains("no message written yet"),
                "{} has no sentence",
                rule.code.as_str()
            );
        }
    }
}
