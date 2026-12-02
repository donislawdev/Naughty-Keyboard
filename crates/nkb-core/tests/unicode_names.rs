//! The names and categories of `src/character`, made from the files they come
//! from and checked against them for every code point.
//!
//! # The question this closes
//!
//! `src/character/names.bin` is a third of a megabyte of word numbers and
//! `src/character/table.rs` thousands of ranges. Nobody will read either, and a
//! table nobody can check drifts the first time somebody touches it. So this
//! file IS their generator: every run builds both from the vendored
//! `UnicodeData.txt`, `DerivedGeneralCategory.txt` and `Jamo.txt`, writes them
//! to `target/tmp/unicode/`, and fails while the committed files differ by a
//! single byte. Upgrading the standard is copying the two files it wrote.
//!
//! Then it asks the crate, through the public functions a caller uses, for the
//! name and category of all 1 114 112 code points and compares each answer
//! with the files. That checks the reader of `names.bin` as well as the data,
//! which a comparison of bytes alone would not.
//!
//! # Why two files for the category
//!
//! `UnicodeData.txt` states no version - it has no header. The category is in
//! it and in `DerivedGeneralCategory.txt`, which does state one, so the two
//! are compared for every code point: a `UnicodeData.txt` of another version
//! assigns other code points and fails here by name.

// A failed expectation in a test is a failed test. The workspace denies both in
// shipped code, which is the setting that matters.
#![allow(clippy::panic, clippy::expect_used)]

use nkb_core::character::{self, Category};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The last code point in the standard.
const MAX_CODE_POINT: u32 = 0x10_FFFF;

/// The most bytes `names.bin` may take. Measured 387 865 on Unicode 17.0.0
/// (2026-11-30), so a change to the encoding that loses the dictionary's gain
/// fails here rather than in somebody's download. A new version of the
/// standard adds names, and moves this number in the same change.
const NAMES_CEILING: usize = 388_000;

/// A checkpoint every this many names - the reader's constant, written twice
/// on purpose: the reader and the writer of one layout, compared by the
/// round trip below.
const CHECKPOINT_EVERY: usize = 32;

/// The widest line `rustfmt` leaves alone, which the rendered source keeps to
/// so that `cargo fmt` never rewrites a generated file.
const MAX_WIDTH: usize = 100;

fn unicode_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("unicode")
}

fn read(name: &str) -> String {
    let path = unicode_dir().join(name);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("the vendored file must be readable at {path:?}: {e}"))
}

fn index(code: u32) -> usize {
    usize::try_from(code).unwrap_or_else(|e| panic!("{e}"))
}

fn hex(field: &str) -> u32 {
    u32::from_str_radix(field, 16)
        .unwrap_or_else(|e| panic!("not a hexadecimal code point: {field:?}: {e}"))
}

fn category_named(abbreviation: &str) -> Category {
    Category::ALL
        .into_iter()
        .find(|category| category.abbreviation() == abbreviation)
        .unwrap_or_else(|| {
            panic!(
                "a general category this crate has no variant for: {abbreviation}. A new \
                 category is a change of the standard, not a typo"
            )
        })
}

/// What `UnicodeData.txt` says, sorted the way `src/character` keeps it.
struct Database {
    /// The names written out, by code point.
    written: BTreeMap<u32, String>,
    /// Names made of a prefix and the code point: inclusive ranges, one prefix
    /// each, in code point order.
    derived: Vec<(u32, u32, String)>,
    /// The Hangul syllables, named by rule NR1.
    hangul: Option<(u32, u32)>,
    /// The Unicode 1.0 names of the controls that have one.
    controls: BTreeMap<u32, String>,
    /// The category of every code point.
    category: Vec<Category>,
}

/// The prefix of a range of `UnicodeData.txt` named by rule, from the range's
/// own label. `None` for a range that has no names at all.
fn range_prefix(label: &str) -> Option<&'static str> {
    if label.starts_with("<CJK Ideograph") {
        Some("CJK UNIFIED IDEOGRAPH-")
    } else if label.starts_with("<Tangut Ideograph") {
        Some("TANGUT IDEOGRAPH-")
    } else if label.contains("Surrogate") || label.contains("Private Use") {
        None
    } else {
        panic!(
            "UnicodeData.txt has a range this generator does not know: {label}. Section 4.8 \
             of the standard says how its names are made, and this file has to learn it"
        )
    }
}

/// The prefix of a name that is its prefix and its own code point, the way
/// rule NR2 writes it: `EGYPTIAN HIEROGLYPH-13460` at `U+13460`.
fn own_number_prefix(code: u32, name: &str) -> Option<&str> {
    let (prefix, number) = name.rsplit_once('-')?;
    (number == format!("{code:04X}")).then_some(&name[..=prefix.len()])
}

fn read_database() -> Database {
    let text = read("UnicodeData.txt");
    let mut database = Database {
        written: BTreeMap::new(),
        derived: Vec::new(),
        hangul: None,
        controls: BTreeMap::new(),
        category: vec![Category::Cn; index(MAX_CODE_POINT) + 1],
    };
    let mut derived: BTreeMap<u32, (u32, String)> = BTreeMap::new();
    let mut opened: Option<(u32, String)> = None;
    for line in text.lines() {
        let fields: Vec<&str> = line.split(';').collect();
        let [code, name, category, ..] = fields.as_slice() else {
            panic!("a line of UnicodeData.txt with too few fields: {line}");
        };
        let code = hex(code);
        let category = category_named(category);
        if name.ends_with(", First>") {
            opened = Some((code, (*name).to_owned()));
            continue;
        }
        let start = match opened.take() {
            Some((start, label)) if name.ends_with(", Last>") => {
                if label.starts_with("<Hangul Syllable") {
                    database.hangul = Some((start, code));
                } else if let Some(prefix) = range_prefix(&label) {
                    derived.insert(start, (code, prefix.to_owned()));
                }
                start
            }
            Some((_, label)) => panic!("{label} is not closed by the line after it: {line}"),
            None => {
                record(&mut database, &mut derived, code, name, fields.get(10));
                code
            }
        };
        for at in start..=code {
            database.category[index(at)] = category;
        }
    }
    database.derived = merged(derived);
    database
}

/// Puts one named line where it belongs.
fn record(
    database: &mut Database,
    derived: &mut BTreeMap<u32, (u32, String)>,
    code: u32,
    name: &str,
    old_name: Option<&&str>,
) {
    if name == "<control>" {
        if let Some(old_name) = old_name.filter(|old| !old.is_empty()) {
            database.controls.insert(code, (*old_name).to_owned());
        }
    } else if name.starts_with('<') {
        panic!("UnicodeData.txt has a label this generator does not know: {name}");
    } else if let Some(prefix) = own_number_prefix(code, name) {
        derived.insert(code, (code, prefix.to_owned()));
    } else {
        database.written.insert(code, name.to_owned());
    }
}

/// Ranges that touch and share a prefix, joined.
fn merged(ranges: BTreeMap<u32, (u32, String)>) -> Vec<(u32, u32, String)> {
    let mut out: Vec<(u32, u32, String)> = Vec::new();
    for (start, (end, prefix)) in ranges {
        match out.last_mut() {
            Some((_, last_end, last_prefix))
                if *last_end + 1 == start && *last_prefix == prefix =>
            {
                *last_end = end;
            }
            _ => out.push((start, end, prefix)),
        }
    }
    out
}

/// `DerivedGeneralCategory.txt`, every code point. Unlisted is `Cn`, by the
/// file's own `@missing` line.
fn derived_categories() -> Vec<Category> {
    let text = read("DerivedGeneralCategory.txt");
    let mut categories = vec![Category::Cn; index(MAX_CODE_POINT) + 1];
    let mut lines = 0usize;
    for line in text.lines() {
        let body = line.split('#').next().unwrap_or("").trim();
        if body.is_empty() {
            continue;
        }
        let (range, category) = body
            .split_once(';')
            .unwrap_or_else(|| panic!("a line with no category: {line}"));
        let (low, high) = range
            .trim()
            .split_once("..")
            .unwrap_or((range.trim(), range.trim()));
        let category = category_named(category.trim());
        for code in hex(low)..=hex(high) {
            categories[index(code)] = category;
        }
        lines += 1;
    }
    assert!(
        lines > 3000,
        "only {lines} lines of DerivedGeneralCategory.txt were read - the parser stopped \
         matching the file, which would make every comparison pass for the wrong reason"
    );
    categories
}

/// The short names of the Hangul parts in `Jamo.txt`, in the three groups
/// rule NR1 reads them in: leading consonants, vowels, trailing consonants.
fn jamo() -> [Vec<String>; 3] {
    let mut groups: [Vec<String>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    for line in read("Jamo.txt").lines() {
        let body = line.split('#').next().unwrap_or("").trim();
        let Some((code, short)) = body.split_once(';') else {
            continue;
        };
        let group = match hex(code.trim()) {
            0x1100..=0x1112 => 0,
            0x1161..=0x1175 => 1,
            0x11A8..=0x11C2 => 2,
            other => panic!("Jamo.txt names U+{other:04X}, outside the three groups of NR1"),
        };
        groups[group].push(short.trim().to_owned());
    }
    // The trailing group starts with "no consonant", which the file does not list.
    groups[2].insert(0, String::new());
    let counts: Vec<usize> = groups.iter().map(Vec::len).collect();
    assert_eq!(
        counts,
        [19, 21, 28],
        "NR1 is defined on 19, 21 and 28 parts"
    );
    groups
}

/// The name rule NR1 gives a Hangul syllable, spelled here from `Jamo.txt`
/// independently of the crate.
fn hangul_name(code: u32, start: u32, parts: &[Vec<String>; 3]) -> String {
    let at = index(code - start);
    let [leading, vowels, trailing] = parts;
    format!(
        "HANGUL SYLLABLE {}{}{}",
        leading[at / (21 * 28)],
        vowels[(at % (21 * 28)) / 28],
        trailing[at % 28]
    )
}

// ---------------------------------------------------------------------------
// Writing `names.bin`
// ---------------------------------------------------------------------------

fn push_u32(out: &mut Vec<u8>, value: usize) {
    let value = u32::try_from(value).unwrap_or_else(|e| panic!("does not fit the layout: {e}"));
    out.extend_from_slice(&value.to_le_bytes());
}

/// The words of every written name, most used first, ties in alphabetical
/// order so that two runs write the same bytes.
fn dictionary(written: &BTreeMap<u32, String>) -> Vec<String> {
    let mut uses: BTreeMap<&str, usize> = BTreeMap::new();
    for name in written.values() {
        for word in name.split(' ') {
            *uses.entry(word).or_default() += 1;
        }
    }
    let mut words: Vec<(&str, usize)> = uses.into_iter().collect();
    words.sort_by(|(a, a_uses), (b, b_uses)| b_uses.cmp(a_uses).then(a.cmp(b)));
    assert!(
        words.len() < 0x7F00,
        "{} words do not fit two bytes without ever starting with the end byte",
        words.len()
    );
    words.into_iter().map(|(word, _)| word.to_owned()).collect()
}

/// The code points in a row that have written names, as start and count.
fn runs(written: &BTreeMap<u32, String>) -> Vec<(u32, usize)> {
    let mut runs: Vec<(u32, usize)> = Vec::new();
    for &code in written.keys() {
        match runs.last_mut() {
            Some((start, count)) if *start + u32::try_from(*count).unwrap_or(0) == code => {
                *count += 1;
            }
            _ => runs.push((code, 1)),
        }
    }
    runs
}

/// The bytes of `names.bin`, in the layout `src/character/names.rs` reads.
fn render_names(written: &BTreeMap<u32, String>) -> Vec<u8> {
    let words = dictionary(written);
    let number: BTreeMap<&str, usize> = words
        .iter()
        .enumerate()
        .map(|(at, word)| (word.as_str(), at))
        .collect();
    let runs = runs(written);

    let mut name_text: Vec<u8> = Vec::new();
    let mut checkpoints: Vec<usize> = Vec::new();
    for (at, name) in written.values().enumerate() {
        if at % CHECKPOINT_EVERY == 0 {
            checkpoints.push(name_text.len());
        }
        for word in name.split(' ') {
            let n = number[word];
            if n < 0x80 {
                name_text.push(u8::try_from(n).unwrap_or(0));
            } else {
                name_text.push(0x80 | u8::try_from(n >> 8).unwrap_or(0));
                name_text.push(u8::try_from(n & 0xFF).unwrap_or(0));
            }
        }
        name_text.push(0xFF);
    }

    let mut out = b"NKBN".to_vec();
    push_u32(&mut out, words.len());
    push_u32(&mut out, written.len());
    push_u32(&mut out, runs.len());
    let mut start = 0;
    for word in &words {
        push_u32(&mut out, start);
        start += word.len();
    }
    push_u32(&mut out, start);
    let mut first = 0;
    for &(code, count) in &runs {
        push_u32(&mut out, index(code));
        push_u32(&mut out, count);
        push_u32(&mut out, first);
        first += count;
    }
    for checkpoint in checkpoints {
        push_u32(&mut out, checkpoint);
    }
    for word in &words {
        out.extend_from_slice(word.as_bytes());
    }
    out.extend_from_slice(&name_text);
    out
}

// ---------------------------------------------------------------------------
// Writing `table.rs`
// ---------------------------------------------------------------------------

/// The category of every code point as inclusive ranges, `Cn` left out.
fn category_ranges(categories: &[Category]) -> Vec<(u32, u32, Category)> {
    let mut ranges: Vec<(u32, u32, Category)> = Vec::new();
    for (at, &category) in categories.iter().enumerate() {
        if category == Category::Cn {
            continue;
        }
        let code = u32::try_from(at).unwrap_or_else(|e| panic!("{e}"));
        match ranges.last_mut() {
            Some((_, end, same)) if *end + 1 == code && *same == category => *end = code,
            _ => ranges.push((code, code, category)),
        }
    }
    ranges
}

/// A `&str` static the way `rustfmt` writes it: on one line when it fits.
fn string_static(name: &str, value: &str) -> String {
    let head = format!("pub(super) static {name}: &str =");
    let line = format!("{head} \"{value}\";\n");
    if line.len() - 1 <= MAX_WIDTH {
        line
    } else {
        format!("{head}\n    \"{value}\";\n")
    }
}

const TABLE_HEADER: &str = "//! Generated from the Unicode Character Database. Do not edit by hand.
//!
//! Source files, their exact bytes and the reason they are vendored:
//! `crates/nkb-core/unicode/README.md`. Unicode {version}.
//!
//! `tests/unicode_names.rs` builds this file and `names.bin` beside it from
//! `UnicodeData.txt`, `DerivedGeneralCategory.txt` and `Jamo.txt` on every run,
//! writes both to `target/tmp/unicode/` and fails while they differ from the
//! committed ones. Upgrading the standard is copying those two files here.

use super::Category as C;

/// `General_Category` as inclusive ranges, from `DerivedGeneralCategory.txt`. A
/// code point in no range is `Cn`, unassigned, which is most of them.
";

fn render_table(database: &Database, parts: &[Vec<String>; 3]) -> String {
    let (major, minor, patch) = nkb_core::UNICODE_VERSION;
    let mut out = TABLE_HEADER.replace("{version}", &format!("{major}.{minor}.{patch}"));
    let categories = category_ranges(&database.category);
    out.push_str(&format!(
        "pub(super) static CATEGORY: [(u32, u32, C); {}] = [\n",
        categories.len()
    ));
    for (low, high, category) in &categories {
        out.push_str(&format!(
            "    (0x{low:04X}, 0x{high:04X}, C::{category:?}),\n"
        ));
    }
    out.push_str(&format!(
        "];

/// Names made of a prefix and the code point in hexadecimal, rule NR2 of
/// section 4.8: the ideograph ranges and every written name of that shape.
pub(super) static DERIVED: [(u32, u32, &str); {}] = [
",
        database.derived.len()
    ));
    for (low, high, prefix) in &database.derived {
        out.push_str(&format!("    (0x{low:04X}, 0x{high:04X}, \"{prefix}\"),\n"));
    }
    out.push_str(&format!(
        "];

/// The Unicode 1.0 names of the controls, field 10 of `UnicodeData.txt`.
pub(super) static CONTROL_NAMES: [(u32, &str); {}] = [
",
        database.controls.len()
    ));
    for (code, name) in &database.controls {
        out.push_str(&format!("    (0x{code:04X}, \"{name}\"),\n"));
    }
    out.push_str(
        "];

// The short names of the Hangul parts from `Jamo.txt`, comma separated, in the
// order rule NR1 numbers them. The first trailing one is empty: no consonant.
",
    );
    out.push_str(&string_static("JAMO_LEADING", &parts[0].join(",")));
    out.push_str(&string_static("JAMO_VOWEL", &parts[1].join(",")));
    out.push_str(&string_static("JAMO_TRAILING", &parts[2].join(",")));
    out
}

// ---------------------------------------------------------------------------
// The checks
// ---------------------------------------------------------------------------

fn character_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("character")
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
fn the_generated_files_are_byte_for_byte_what_the_vendored_files_make() {
    let database = read_database();
    let table = render_table(&database, &jamo());
    let names = render_names(&database.written);

    // Written every time, before the comparison, so the generator's output is
    // there to copy even when the committed files are missing or damaged.
    let dir = written_dir();
    std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(dir.join("character_table.rs"), &table))
        .and_then(|()| std::fs::write(dir.join("character_names.bin"), &names))
        .unwrap_or_else(|e| panic!("the implied files must be writable in {dir:?}: {e}"));

    let committed_table = std::fs::read_to_string(character_dir().join("table.rs"))
        .unwrap_or_default()
        .replace("\r\n", "\n");
    let committed_names = std::fs::read(character_dir().join("names.bin")).unwrap_or_default();
    assert!(
        committed_table == table,
        "src/character/table.rs is not what the vendored files make. The file they make is \
         {:?}, ready to replace it.",
        dir.join("character_table.rs")
    );
    assert!(
        committed_names == names,
        "src/character/names.bin ({} bytes) is not what the vendored files make ({} bytes). \
         The file they make is {:?}, ready to replace it.",
        committed_names.len(),
        names.len(),
        dir.join("character_names.bin")
    );
}

#[test]
fn every_code_point_is_named_and_sorted_as_the_vendored_files_say() {
    let database = read_database();
    let parts = jamo();
    let derived_categories = derived_categories();
    let mut wrong: Vec<String> = Vec::new();
    let mut named = 0usize;
    for code in 0..=MAX_CODE_POINT {
        let listed = database.category[index(code)];
        let derived = derived_categories[index(code)];
        let answered = character::category_of(code);
        if listed != derived || answered != listed {
            wrong.push(format!(
                "  U+{code:04X}: UnicodeData.txt says {listed:?}, \
                 DerivedGeneralCategory.txt {derived:?}, the crate {answered:?}"
            ));
        }
        let Some(c) = char::from_u32(code) else {
            continue;
        };
        let expected = expected_name(&database, &parts, code);
        let answer = character::name(c);
        named += usize::from(answer.is_some());
        if answer != expected {
            wrong.push(format!(
                "  U+{code:04X}: the files say {expected:?}, the crate {answer:?}"
            ));
        }
        let old = character::unicode_1_name(c).map(str::to_owned);
        if old != database.controls.get(&code).cloned() {
            wrong.push(format!(
                "  U+{code:04X}: the crate gives the old name {old:?}"
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} disagreements between the vendored files and the crate (first twenty shown):\n{}",
        wrong.len(),
        wrong
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
    // A crate that named nothing would agree with a parser that read nothing.
    // 159 801 on Unicode 17.0.0.
    assert!(named > 150_000, "only {named} code points have a name");
}

/// The name a code point has by the files, worked out here without the crate.
fn expected_name(database: &Database, parts: &[Vec<String>; 3], code: u32) -> Option<String> {
    if let Some(name) = database.written.get(&code) {
        return Some(name.clone());
    }
    if let Some((start, end)) = database.hangul
        && (start..=end).contains(&code)
    {
        return Some(hangul_name(code, start, parts));
    }
    database
        .derived
        .iter()
        .find(|(low, high, _)| (*low..=*high).contains(&code))
        .map(|(_, _, prefix)| format!("{prefix}{code:04X}"))
}

#[test]
fn the_unnamed_code_points_are_sorted_into_the_five_kinds_of_label() {
    let database = read_database();
    let mut wrong: Vec<String> = Vec::new();
    for code in 0..=MAX_CODE_POINT {
        let kind = character::Unnamed::of(code);
        let has_name = char::from_u32(code).is_some_and(|c| character::name(c).is_some());
        let surrogate = (0xD800..=0xDFFF).contains(&code);
        if kind.is_some() == (has_name && !surrogate) {
            wrong.push(format!("  U+{code:04X}: {kind:?}, named: {has_name}"));
        }
        let category = database.category[index(code)];
        if kind == Some(character::Unnamed::Noncharacter) && category != Category::Cn {
            wrong.push(format!("  U+{code:04X}: a noncharacter in {category:?}"));
        }
    }
    let noncharacters = (0..=MAX_CODE_POINT)
        .filter(|&code| character::is_noncharacter(code))
        .count();
    assert_eq!(noncharacters, 66, "the standard has 66 noncharacters");
    assert!(
        wrong.is_empty(),
        "{} code points with a name and a label, or neither (first twenty):\n{}",
        wrong.len(),
        wrong
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn the_files_of_the_names_are_the_version_the_code_claims() {
    // UnicodeData.txt has no header, and is pinned by the category comparison
    // above. The other two announce themselves on their first line.
    let (major, minor, patch) = nkb_core::UNICODE_VERSION;
    let stamp = format!("{major}.{minor}.{patch}");
    for file in ["DerivedGeneralCategory.txt", "Jamo.txt", "PropList.txt"] {
        let text = read(file);
        let first = text.lines().next().unwrap_or_default();
        assert!(
            first.contains(&stamp),
            "{file} announces itself as {first:?}, which is not Unicode {stamp}"
        );
    }
}

#[test]
fn white_space_is_what_the_property_list_says_for_every_code_point() {
    let text = read("PropList.txt");
    let mut listed = vec![false; index(MAX_CODE_POINT) + 1];
    let mut lines = 0usize;
    for line in text.lines() {
        let body = line.split('#').next().unwrap_or("");
        let fields: Vec<&str> = body.split(';').map(str::trim).collect();
        let [range, "White_Space"] = fields.as_slice() else {
            continue;
        };
        lines += 1;
        let (low, high) = range.split_once("..").unwrap_or((range, range));
        for code in hex(low)..=hex(high) {
            listed[index(code)] = true;
        }
    }
    assert!(
        lines >= 10,
        "only {lines} lines of White_Space were read - the parser stopped matching the file"
    );
    let wrong: Vec<String> = (0..=MAX_CODE_POINT)
        .filter_map(|code| Some((code, char::from_u32(code)?)))
        .filter(|&(code, character)| character::is_white_space(character) != listed[index(code)])
        .map(|(code, _)| format!("U+{code:04X}"))
        .collect();
    assert!(
        wrong.is_empty(),
        "is_white_space disagrees with PropList.txt at {wrong:?}"
    );
    // The canary: the file must list some characters, or the comparison
    // above would pass for a function that answers false everywhere.
    assert_eq!(listed.iter().filter(|&&on| on).count(), 25);
}

#[test]
fn the_names_take_no_more_room_than_measured() {
    let names = render_names(&read_database().written);
    assert!(
        names.len() <= NAMES_CEILING,
        "names.bin would take {} bytes, above the {NAMES_CEILING} measured. Every byte of it \
         ships in both programs",
        names.len()
    );
}
