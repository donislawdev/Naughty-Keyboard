//! The four normalization forms, made from the files they come from and judged
//! by the conformance suite of the standard.
//!
//! # Two questions, two halves
//!
//! Is the data right? `src/normalization/mappings.rs` holds the decomposition
//! mappings of `UnicodeData.txt` and the pairs that compose again. This file
//! IS its generator: every run writes the file the vendored data makes to
//! `target/tmp/unicode/normalization_mappings.rs`, and fails while the
//! committed one differs by a byte. Upgrading the standard is copying it.
//!
//! Are the rules right? `NormalizationTest.txt` is the standard's own suite:
//! some twenty thousand texts with their four forms. Every one is run, and
//! then every code point the suite does not list, which the suite's own header
//! says each form must leave as it is.

// A failed expectation in a test is a failed test. The workspace denies both in
// shipped code, which is the setting that matters.
#![allow(clippy::panic, clippy::expect_used)]

use nkb_core::normalization::{Form, normalize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

fn unicode_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("unicode")
}

fn read(name: &str) -> String {
    let path = unicode_dir().join(name);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("the vendored file must be readable at {path:?}: {e}"))
}

fn hex(field: &str) -> u32 {
    u32::from_str_radix(field, 16)
        .unwrap_or_else(|e| panic!("not a hexadecimal code point: {field:?}: {e}"))
}

/// One decomposition mapping, as field 5 of `UnicodeData.txt` writes it.
struct Mapping {
    compatibility: bool,
    parts: Vec<u32>,
}

/// Every mapping of `UnicodeData.txt`, by code point. The file lists Hangul
/// syllables as one range without a mapping, so they are not here.
fn mappings() -> BTreeMap<u32, Mapping> {
    let text = read("UnicodeData.txt");
    let mut mappings = BTreeMap::new();
    for line in text.lines() {
        let fields: Vec<&str> = line.split(';').collect();
        let (Some(code), Some(field)) = (fields.first(), fields.get(5)) else {
            panic!("a line of UnicodeData.txt without fifteen fields: {line:?}");
        };
        if field.is_empty() {
            continue;
        }
        let (compatibility, rest) = match field.strip_prefix('<') {
            Some(tagged) => {
                let (_, rest) = tagged
                    .split_once("> ")
                    .unwrap_or_else(|| panic!("a tag without its end: {line:?}"));
                (true, rest)
            }
            None => (false, *field),
        };
        let parts: Vec<u32> = rest.split(' ').map(hex).collect();
        mappings.insert(
            hex(code),
            Mapping {
                compatibility,
                parts,
            },
        );
    }
    assert!(
        mappings.len() > 5000,
        "only {} mappings were read - the parser stopped matching the file",
        mappings.len()
    );
    mappings
}

/// The code points `Full_Composition_Exclusion` names.
fn excluded() -> BTreeSet<u32> {
    let text = read("DerivedNormalizationProps.txt");
    let mut excluded = BTreeSet::new();
    for line in text.lines() {
        let body = line.split('#').next().unwrap_or("");
        let fields: Vec<&str> = body.split(';').map(str::trim).collect();
        let [range, "Full_Composition_Exclusion"] = fields.as_slice() else {
            continue;
        };
        let (low, high) = range.split_once("..").unwrap_or((range, range));
        excluded.extend(hex(low)..=hex(high));
    }
    assert!(
        excluded.len() > 1000,
        "only {} excluded code points were read - the parser stopped matching the file",
        excluded.len()
    );
    excluded
}

fn char_literal(code: u32) -> String {
    format!("'\\u{{{code:04X}}}'")
}

/// The source of `src/normalization/mappings.rs`, exactly as it should read.
fn render_mappings() -> String {
    let (major, minor, patch) = nkb_core::UNICODE_VERSION;
    let mappings = mappings();
    let excluded = excluded();

    let mut entries = String::new();
    let mut expansions = String::new();
    let mut count = 0usize;
    for (code, mapping) in &mappings {
        let start = u16::try_from(count).expect("the expansions outgrew a u16 index");
        let length = u8::try_from(mapping.parts.len()).expect("a mapping longer than a u8");
        entries.push_str(&format!(
            "    (0x{code:04X}, {}, {start}, {length}),\n",
            mapping.compatibility
        ));
        let line: Vec<String> = mapping
            .parts
            .iter()
            .map(|&part| char_literal(part))
            .collect();
        expansions.push_str(&format!("    {},\n", line.join(", ")));
        count += mapping.parts.len();
    }

    let mut pairs: Vec<(u32, u32, u32)> = mappings
        .iter()
        .filter(|(code, mapping)| !mapping.compatibility && !excluded.contains(code))
        .map(|(&code, mapping)| match mapping.parts.as_slice() {
            &[first, second] => (first, second, code),
            other => {
                panic!("U+{code:04X} maps to {other:X?}, which is not a pair, and is not excluded")
            }
        })
        .collect();
    pairs.sort_unstable();
    let distinct: BTreeSet<(u32, u32)> = pairs.iter().map(|&(a, b, _)| (a, b)).collect();
    assert_eq!(distinct.len(), pairs.len(), "two composites of one pair");
    assert!(
        pairs.len() > 900,
        "only {} pairs compose - the exclusions were misread",
        pairs.len()
    );
    let mut compositions = String::new();
    for (first, second, made) in &pairs {
        compositions.push_str(&format!(
            "    ({}, {}, {}),\n",
            char_literal(*first),
            char_literal(*second),
            char_literal(*made)
        ));
    }

    format!(
        "//! Generated from the Unicode Character Database. Do not edit by hand.
//!
//! Source files, their exact bytes and the reason they are vendored:
//! `crates/nkb-core/unicode/README.md`. Unicode {major}.{minor}.{patch}.
//!
//! The decomposition mappings of `UnicodeData.txt`, field 5, one level deep
//! and in code point order, and the pairs that compose again. Hangul
//! syllables are in neither: they come apart and together by arithmetic
//! (`hangul.rs`).
//!
//! `tests/normalization_conformance.rs` writes this file from those files to
//! `target/tmp/unicode/normalization_mappings.rs` on every run, and fails
//! while the two differ by a byte.

/// Every code point with a decomposition mapping: the code point, whether the
/// mapping is a compatibility one, and where its characters stand in
/// `EXPANSIONS` - the first of them and how many.
pub(super) static DECOMPOSITIONS: [(u32, bool, u16, u8); {}] = [
{entries}];

/// The characters of every mapping, a mapping to a line, in the order of
/// `DECOMPOSITIONS`. Left as written, so a line stays one mapping.
#[rustfmt::skip]
pub(super) static EXPANSIONS: [char; {count}] = [
{expansions}];

/// Every primary composite: the two characters of a canonical mapping that
/// `Full_Composition_Exclusion` in `DerivedNormalizationProps.txt` does not
/// exclude, and the character they make, sorted by the pair.
pub(super) static COMPOSITIONS: [(char, char, char); {}] = [
{compositions}];
",
        mappings.len(),
        pairs.len()
    )
}

fn written_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("target")
        .join("tmp")
        .join("unicode")
}

#[test]
fn the_generated_mappings_are_byte_for_byte_what_the_vendored_files_make() {
    let rendered = render_mappings();
    // Written every time, before the comparison, so the generator's output is
    // there to copy even when the committed file is missing or damaged.
    let dir = written_dir();
    let path = dir.join("normalization_mappings.rs");
    std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(&path, &rendered))
        .unwrap_or_else(|e| panic!("the implied file must be writable at {path:?}: {e}"));

    let committed = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("normalization")
        .join("mappings.rs");
    let committed = std::fs::read_to_string(committed)
        .unwrap_or_default()
        .replace("\r\n", "\n");
    assert!(
        committed == rendered,
        "src/normalization/mappings.rs is not what the vendored files make. The file they \
         make is {path:?}, ready to replace it."
    );
}

/// One line of the suite: where it stands in the file, and its five columns.
struct Case {
    line: usize,
    columns: [String; 5],
}

/// Every case of the suite, and the code points its part 1 lists - the ones
/// the suite tests one by one, which every other code point is measured
/// against.
fn suite() -> (Vec<Case>, BTreeSet<u32>) {
    let text = read("NormalizationTest.txt");
    let mut cases = Vec::new();
    let mut listed = BTreeSet::new();
    let mut in_part_one = false;
    for (at, line) in text.lines().enumerate() {
        if let Some(part) = line.strip_prefix("@Part") {
            in_part_one = part.starts_with('1');
            continue;
        }
        let body = line.split('#').next().unwrap_or("").trim();
        if body.is_empty() {
            continue;
        }
        let columns: Vec<String> = body
            .split(';')
            .take(5)
            .map(|column| {
                column
                    .split(' ')
                    .filter(|word| !word.is_empty())
                    .map(|word| char::from_u32(hex(word)).expect("a scalar value"))
                    .collect()
            })
            .collect();
        let Ok(columns) = <[String; 5]>::try_from(columns) else {
            panic!("line {} has fewer than five columns: {line:?}", at + 1);
        };
        if in_part_one {
            listed.extend(columns[0].chars().map(u32::from));
        }
        cases.push(Case {
            line: at + 1,
            columns,
        });
    }
    assert!(
        cases.len() > 19_000 && listed.len() > 10_000,
        "only {} cases and {} code points of part 1 were read - the parser stopped \
         matching the file",
        cases.len(),
        listed.len()
    );
    (cases, listed)
}

fn code_points(text: &str) -> String {
    let codes: Vec<String> = text
        .chars()
        .map(|c| format!("{:04X}", u32::from(c)))
        .collect();
    format!("[{}]", codes.join(" "))
}

/// What a normalizer got wrong on one case, by the invariants in the header
/// of the suite: NFC maps columns 1-3 to 2 and 4-5 to 4, NFD maps 1-3 to 3 and
/// 4-5 to 5, NFKC maps all five to 4 and NFKD all five to 5.
fn wrong_forms(case: &Case, normalize: &dyn Fn(&str, Form) -> String) -> Vec<String> {
    let [c1, c2, c3, c4, c5] = &case.columns;
    let checks: [(Form, &String, Vec<&String>); 6] = [
        (Form::Nfc, c2, vec![c1, c2, c3]),
        (Form::Nfc, c4, vec![c4, c5]),
        (Form::Nfd, c3, vec![c1, c2, c3]),
        (Form::Nfd, c5, vec![c4, c5]),
        (Form::Nfkc, c4, vec![c1, c2, c3, c4, c5]),
        (Form::Nfkd, c5, vec![c1, c2, c3, c4, c5]),
    ];
    let mut wrong = Vec::new();
    for (form, expected, sources) in checks {
        for source in sources {
            let got = normalize(source, form);
            if got != *expected {
                wrong.push(format!(
                    "  line {}: {} of {} is {}, the suite says {}",
                    case.line,
                    form.name(),
                    code_points(source),
                    code_points(&got),
                    code_points(expected)
                ));
            }
        }
    }
    wrong
}

fn report(wrong: &[String]) -> String {
    let shown: Vec<&str> = wrong.iter().take(20).map(String::as_str).collect();
    format!(
        "{} failures (first twenty):\n{}",
        wrong.len(),
        shown.join("\n")
    )
}

#[test]
fn every_case_of_the_suite_comes_out_as_the_standard_says() {
    let (cases, _) = suite();
    let wrong: Vec<String> = cases
        .iter()
        .flat_map(|case| wrong_forms(case, &normalize))
        .collect();
    assert!(wrong.is_empty(), "{}", report(&wrong));
}

#[test]
fn the_suite_is_the_version_the_code_claims() {
    let (major, minor, patch) = nkb_core::UNICODE_VERSION;
    let stamp = format!("NormalizationTest-{major}.{minor}.{patch}.txt");
    let text = read("NormalizationTest.txt");
    let first = text.lines().next().unwrap_or_default();
    assert!(
        first.contains(&stamp),
        "NormalizationTest.txt announces itself as {first:?}, not {stamp}"
    );
}

#[test]
fn the_suite_fails_a_normalizer_that_does_nothing() {
    // The canary of the test above: a normalizer that hands the text back
    // unchanged must fail, or the invariants are checking nothing.
    let (cases, _) = suite();
    let failing = cases
        .iter()
        .filter(|case| !wrong_forms(case, &|text, _| text.to_owned()).is_empty())
        .count();
    assert!(
        failing > 10_000,
        "only {failing} cases failed a normalizer that does nothing"
    );
}

#[test]
fn every_code_point_the_suite_leaves_out_is_left_alone_by_every_form() {
    // The header of the suite: a code point that part 1 does not list must
    // come out of every form as it went in.
    let (_, listed) = suite();
    let mut wrong = Vec::new();
    let mut checked = 0usize;
    for code in 0..=0x10_FFFF_u32 {
        let Some(character) = char::from_u32(code) else {
            continue;
        };
        if listed.contains(&code) {
            continue;
        }
        checked += 1;
        let text = character.to_string();
        for form in Form::ALL {
            let got = normalize(&text, form);
            if got != text {
                wrong.push(format!(
                    "  U+{code:04X}: {} gives {}",
                    form.name(),
                    code_points(&got)
                ));
            }
        }
    }
    assert!(
        checked > 1_000_000,
        "only {checked} code points were checked"
    );
    assert!(wrong.is_empty(), "{}", report(&wrong));
}
