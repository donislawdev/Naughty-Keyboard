//! What the tests of the pack rules share: one good file, the ways to break a
//! single thing in it, and the ways to read what was found.
#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]

use nkb_core::lint::{LintProblem, RuleCode};

use super::check;

/// The name the good file below is read under. Every test here reads a file
/// whose pack identifier is this one, so the identity rules stay silent and
/// each test breaks the single thing it is about.
pub(super) const PACK_ID: &str = "whitespace";

/// A file that passes every rule this module checks, used as the base for
/// tests that break exactly one thing.
pub(super) const GOOD: &str = concat!(
    "format = 1\n",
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
    "\n",
    "[[values]]\n",
    "id = \"trailing-space\"\n",
    "name = \"Trailing space\"\n",
    "value = \"Kowalski\\u0020\"\n",
    "breaks = \"Sorting puts the record at the top of every list, and an exact match against the trimmed name finds nothing.\"\n",
    "expect = \"Trimmed on save, or preserved and found by a search for the trimmed name.\"\n",
    "since = \"1.0\"\n",
);

/// Every rule the file breaks, apart from the one about its shape.
///
/// # Why W064 is dropped here and nowhere else
///
/// The fixtures in this module are snippets: one good file and a substitution
/// that breaks a single thing. Their **shape** is not the subject, and
/// requiring each of them to be lined up would make every test about a rule
/// carry a second claim it was never written to make.
///
/// This is a filter, so it is the kind of thing that hides a dead rule. It
/// does not, and the reason is that W064 is covered where it belongs: the
/// `canonical` module tests it directly, the format suite carries a file
/// written for it, and two more files there declare it because their bytes
/// can never be canonical. The test below keeps this honest by asserting the
/// rule still fires through the unfiltered path.
pub(super) fn codes(text: &str) -> Vec<&'static str> {
    check(text, PACK_ID)
        .iter()
        .map(|p| p.code.as_str())
        .filter(|code| *code != "W064")
        .collect()
}

/// Replaces the value line of GOOD with whatever a test needs.
pub(super) fn with_value(replacement: &str) -> String {
    GOOD.replace("value = \"Kowalski\\u0020\"\n", replacement)
}

/// Adds one line to the `[pack]` table, and refuses to hand back a string it
/// did not actually change.
///
/// A `replace` that matches nothing is silent, and a test built on one passes
/// or fails for a reason that has nothing to do with the rule it names. That
/// happened here: the anchor carried padding the constant does not, so the
/// test ran against a file with no `fields` at all.
pub(super) fn with_pack_field(line: &str) -> String {
    const ANCHOR: &str = "language = \"en\"\n";
    assert!(
        GOOD.contains(ANCHOR),
        "the pack table anchor moved - fix this helper rather than the tests using it"
    );
    GOOD.replace(ANCHOR, &format!("{ANCHOR}{line}"))
}

/// The line, counted from one, that starts with `start`.
pub(super) fn line_of(text: &str, start: &str) -> u32 {
    let index = text
        .lines()
        .position(|line| line.starts_with(start))
        .expect("the line is in the text");
    u32::try_from(index + 1).expect("a test file is short")
}

/// Appends a second value to the good pack, so two bodies can be compared.
pub(super) fn with_second_value(body: &str) -> String {
    format!(
        "{GOOD}\n[[values]]\nid = \"second\"\nname = \"Second\"\n{body}\
         breaks = \"A second entry, present so that two bodies exist to compare with each other.\"\n\
         expect = \"Whatever the rule under test says about it.\"\n\
         since = \"1.0\"\n"
    )
}

pub(super) const QQ: &str = "\"";

pub(super) const SECOND_VALUE_WITH_SOURCE: &str = "\n[[values]]\nid = \"credited\"\nname = \"Credited\"\nvalue = \"credited\"\nbreaks = \"Nothing on its own - this value only exists so the file is otherwise complete.\"\nexpect = \"Nothing at all.\"\nsince = \"1.0\"\nsource = \"https://example.invalid/other\"\n";

pub(super) const LATER_VALUE: &str = "\n[[values]]\nid = \"successor\"\nname = \"Successor\"\nvalue = \"successor\"\nbreaks = \"Nothing on its own - this value only exists so the file is otherwise complete.\"\nexpect = \"Nothing at all.\"\nsince = \"1.0\"\n";

/// The one problem of a given code, or a failure naming what was found.
pub(super) fn one_of(text: &str, code: RuleCode) -> LintProblem {
    let problems = check(text, PACK_ID);
    problems
        .into_iter()
        .find(|problem| problem.code == code)
        .unwrap_or_else(|| {
            panic!(
                "{} must be reported, found {:?}",
                code.as_str(),
                check(text, PACK_ID)
            )
        })
}
