//! What changes with the language of the windows, and what must not (`D224`).
//!
//! The language is made up here, out of the source: every sentence of the
//! program with a mark in front of it. So a text that took one word from the
//! tables of the windows shows the mark, whichever word it was.
//!
//! One test, because the language belongs to the whole program: a second one
//! beside it would hear this one's words.

// A failed expectation in a test is a failed test.
#![allow(clippy::panic, clippy::expect_used)]

#[allow(dead_code)]
#[path = "../../nkb-core/tests/repo_text/mod.rs"]
mod repo_text;
#[path = "languages/sentences.rs"]
mod sentences;
#[allow(dead_code)]
#[path = "../../nkb-core/tests/test_files/mod.rs"]
mod test_files;

use std::fmt::Write as _;

use nkb_adapters::i18n::browser::{Check, Invalid, PageSaid, fails};
use nkb_adapters::i18n::{AboutLabel, about_label, shape_line, substitution_names};
use nkb_adapters::language::{Words, in_english, section_of, speak};
use nkb_adapters::report_text::{
    FormReport, InBrowser, PageElement, Put, form_field_text, form_text, report_text,
    report_text_in_browser,
};
use nkb_adapters::{BUILT_IN_PACKS, BoundaryWords, TomlPackFormat, boundary_text};
use nkb_app::MadeSet;
use nkb_app::ports::PackFormat;
use nkb_core::boundary::{
    DateNotation, DateRange, Decimal, FieldRule, Limit, NumberRange, Separator, Unit,
};
use nkb_core::calendar::Day;
use nkb_core::kept::Kept;
use nkb_core::report::{Arrival, ControlKind, ReportBlock, Target};
use nkb_core::substitutions::Substitutions;

/// In front of every sentence of the made-up language.
const MARK: char = '\u{25c6}';

/// 2026-10-15.
const SENT_ON: Day = Day::from_days_since_1970(20_741);

/// Every sentence of the program with the mark in front of it.
fn made_up() -> &'static Words {
    let mut file = String::new();
    for module in sentences::modules() {
        writeln!(file, "[{}]", section_of(&module.path)).expect("a text takes text");
        for english in &module.sentences {
            let english = english.replace('\\', "\\\\").replace('"', "\\\"");
            writeln!(file, "\"{english}\" = \"{MARK}{english}\"").expect("a text takes text");
        }
    }
    Box::leak(Box::new(Words::read(&file).expect("the file is TOML")))
}

fn rules() -> [FieldRule; 3] {
    let number = |text: &str| Some(Decimal::parse(text).expect("a number"));
    let day = |day| Day::from_civil(2026, 2, day);
    [
        FieldRule::Length(Limit::new(Unit::Bytes, Some(8), Some(50)).expect("a limit")),
        FieldRule::Number(
            NumberRange::new(number("1"), number("100"), number("0.5"), Separator::Comma)
                .expect("a range"),
        ),
        FieldRule::Date(DateRange::new(day(2), day(20), DateNotation::Iso).expect("a range")),
    ]
}

/// A block for every value of a pack, with everything in it that is written
/// with words: a warning about what the system may have changed, and a target.
fn blocks(pack: &nkb_core::pack::Pack, made_for: Option<FieldRule>) -> Vec<ReportBlock> {
    pack.values
        .iter()
        .map(|value| ReportBlock {
            made_for,
            may_alter: Substitutions {
                capitalization: true,
                period: true,
                quotes: true,
            },
            target: Some(Target {
                program: Some(String::from("notepad.exe")),
                field: ControlKind::Terminal,
            }),
            ..ReportBlock::describe(pack, value, SENT_ON, Arrival::Whole).expect("a value")
        })
        .collect()
}

/// What the extension knows of a field in which everything went wrong.
fn in_page() -> InBrowser {
    InBrowser {
        browser: String::from("Firefox 161"),
        page: String::from("http://shop.test/checkout"),
        element: PageElement {
            tag: String::from("input"),
            label: String::from("Email"),
            ..PageElement::default()
        },
        put: Put::AtCursor,
        heard: false,
        kept: Some(Kept::SameAfterNfkc),
        failed: Check::ALL.to_vec(),
        transform: String::from("uppercase"),
        said: PageSaid {
            invalid: Invalid::Spelling,
            error: String::from("Too long"),
            described: String::from("At most 50"),
            after: Some(1_500),
        },
        no_answer: false,
    }
}

/// Every ticket text the program and the extension can copy. The made sets are
/// made here, so their own words are in the language spoken at the time.
fn tickets() -> Vec<String> {
    let mut out = Vec::new();
    let mut fields = Vec::new();
    let mut write = |block: &ReportBlock| {
        out.push(report_text(block));
        out.push(report_text_in_browser(block, &in_page()));
        fields.push(form_field_text(block, &in_page()));
    };
    for (_, text) in BUILT_IN_PACKS {
        let pack = TomlPackFormat.parse(text).expect("a shipped pack");
        blocks(&pack, None).iter().for_each(&mut write);
    }
    for rule in rules() {
        let made = MadeSet::new(rule, &BoundaryWords);
        blocks(made.pack(), Some(rule)).iter().for_each(&mut write);
    }
    let head = FormReport {
        page: "",
        browser: "Firefox 161",
        round: 2,
        typed: 3,
        gone: 1,
        not_reached: 1,
        left: 4,
    };
    out.push(form_text(&head, fields.iter().map(String::as_str)));
    out
}

#[test]
fn a_ticket_and_a_command_are_english_whatever_the_windows_speak() {
    let commands = || rules().map(boundary_text::command);
    let english = (tickets(), commands());
    let close = about_label(AboutLabel::Close);

    speak(Some(made_up()));

    // The windows do speak it, or everything below would hold for nothing.
    assert_eq!(about_label(AboutLabel::Close), format!("{MARK}{close}"));
    assert!(fails(&[Check::TooLong], "").is_some_and(|note| note.matches(MARK).count() == 2));
    let services = Substitutions {
        capitalization: true,
        period: true,
        quotes: false,
    };
    assert_eq!(substitution_names(services).matches(MARK).count(), 3);
    for rule in rules() {
        let made = MadeSet::new(rule, &BoundaryWords);
        let named = made.pack().values.iter().map(|value| value.name.as_str());
        assert!(
            named
                .chain([made.pack().name.as_str()])
                .all(|name| name.contains(MARK)),
            "{rule:?}"
        );
    }

    let spoken = (tickets(), commands());
    assert!(english.0.len() > 700, "only {} tickets", english.0.len());
    for (english, spoken) in english.0.iter().zip(&spoken.0) {
        assert_eq!(english, spoken);
    }
    assert_eq!(english, spoken);

    // Another thread speaks it too, and English ends where it was asked for.
    let elsewhere = std::thread::spawn(|| about_label(AboutLabel::Close));
    assert!(elsewhere.join().expect("the thread").starts_with(MARK));
    assert_eq!(
        in_english(|| {
            let caught = std::panic::catch_unwind(|| in_english(|| panic!("planned")));
            assert!(caught.is_err());
            about_label(AboutLabel::Close)
        }),
        close
    );
    assert!(about_label(AboutLabel::Close).starts_with(MARK));
    assert!(shape_line(&[nkb_core::preview::ShapeFact::ZeroWidth(3)]).starts_with(MARK));

    speak(None);
    assert_eq!(about_label(AboutLabel::Close), close);
}
