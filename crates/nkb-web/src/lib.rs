//! The module of the browser extension: what the extension's scripts may ask of
//! Naughty Keyboard, compiled to WebAssembly.
//!
//! # Why the extension runs this and not code of its own
//!
//! The extension and the two programs ship the same catalogue and keep the same
//! rules (`D209`). Written twice, the two would drift, and a tester who saw a
//! value break a form in the browser could not count on the program typing the
//! same thing. So the catalogue, the packs' format and everything that decides
//! what a value is stay here, in the layers the programs use, and this package
//! only hands them to JavaScript.
//!
//! # What a script may call
//!
//! The functions marked `#[wasm_bindgen]` below, and nothing else. A script
//! calls each by its name here, unchanged, so one search finds both the
//! function and every call of it. Each takes and returns plain values -
//! strings, numbers and arrays of numbers, and JSON text where an answer has
//! parts - so the JavaScript side holds no state of this module
//! between two calls.
//!
//! # What this package must never do
//!
//! Ask the system anything. A module built for `wasm32-unknown-unknown` has no
//! system to ask: the clock of the standard library stops the module with a
//! panic there, and so does every other call into a system that is not there.
//! What it needs from the browser - today's date, for a value of type
//! `next-date` - the script passes in as an argument. `extension/build.py`
//! refuses a module that imports anything but the bridge `wasm-bindgen` writes.

#![forbid(unsafe_code)]

use nkb_adapters::{BUILT_IN_PACKS, TomlPackFormat};
use nkb_app::PackFormat;
use nkb_core::boundary::Sizes;
use nkb_core::calendar::Day;
use nkb_core::inspect::items_of_utf16;
use nkb_core::kept::Kept;
use wasm_bindgen::prelude::wasm_bindgen;

/// The identifiers of the packs built into the extension, in the order the
/// program lists them.
///
/// The same packs as the programs of the same version, byte for byte: they are
/// the files `nkb-adapters` builds in (`BUILT_IN_PACKS`).
#[wasm_bindgen]
#[must_use]
pub fn built_in_pack_ids() -> Vec<String> {
    BUILT_IN_PACKS
        .iter()
        .map(|(id, _)| (*id).to_owned())
        .collect()
}

/// The text the value at `index` of a built-in pack types on `today`.
///
/// `index` counts the values in the order the pack file lists them, retired
/// values included, from 0. `today` is the day in UTC, counted from 1970-01-01,
/// as `Math.floor(Date.now() / 86400000)` gives it: a value of type `next-date`
/// is the next matching day after it, and every other value ignores it.
///
/// Nothing - `undefined` in JavaScript - for a pack that is not built in, an
/// index past the last value, and a value too large to build, which no built-in
/// pack holds (`shipped_packs.rs` in `nkb-cli` checks every one).
#[wasm_bindgen]
#[must_use]
pub fn built_in_value_text(pack: &str, index: u32, today: i32) -> Option<String> {
    let (_, text) = BUILT_IN_PACKS.iter().find(|(id, _)| *id == pack)?;
    let parsed = TomlPackFormat.parse(text)?;
    let value = parsed.values.get(usize::try_from(index).ok()?)?;
    let day = Day::from_days_since_1970(i64::from(today));
    value.definition.on(day).materialise().ok()
}

/// What a field holds, `kept`, said of the value typed into it, `sent`: the
/// verdict of [`nkb_core::kept::kept`], as JSON text.
///
/// Both texts come as UTF-16 code units, the numbers `charCodeAt` gives. A
/// field can hold the first unit of a character without the second, and a
/// JavaScript string handed over as text arrives with that unit replaced.
/// `limit` is the field's `maxLength` - nothing, `undefined` in JavaScript,
/// when the field declares none.
///
/// The object always has `verdict`, one of the words `word` below gives. For a
/// cut it also has `kept` and `sent`, each with `graphemes`, `code_points`,
/// `utf16_units` and `bytes`, and `inside_grapheme` and `splits_pair`.
#[wasm_bindgen]
#[must_use]
pub fn field_verdict(sent: &[u16], kept: &[u16], limit: Option<u32>) -> String {
    let limit = limit.and_then(|limit| usize::try_from(limit).ok());
    let found = nkb_core::kept::kept(&items_of_utf16(sent), &items_of_utf16(kept), limit);
    let verdict = word(found);
    match found {
        Kept::CutAtLimit(cut) | Kept::Cut(cut) => format!(
            r#"{{"verdict":"{verdict}","kept":{},"sent":{},"inside_grapheme":{},"splits_pair":{}}}"#,
            sizes_json(cut.kept),
            sizes_json(cut.sent),
            cut.inside_grapheme,
            cut.splits_pair,
        ),
        _ => format!(r#"{{"verdict":"{verdict}"}}"#),
    }
}

/// The word a script reads for a verdict. The rungs the comparer shares with
/// `nkb tool compare` carry its words, so a tester who uses both reads one
/// word for one thing.
const fn word(kept: Kept) -> &'static str {
    match kept {
        Kept::Identical => "identical",
        Kept::CutAtLimit(_) => "cut-at-limit",
        Kept::SameAfterNfc => "same-after-nfc",
        Kept::SameAfterNfkc => "same-after-nfkc",
        Kept::WhiteSpaceAtEnds => "white-space-at-ends",
        Kept::Invisible => "invisible-characters",
        Kept::LineBreaksAsSpaces => "line-breaks-as-spaces",
        Kept::Empty => "empty",
        Kept::Cut(_) => "cut",
        Kept::Different => "different",
    }
}

fn sizes_json(sizes: Sizes) -> String {
    format!(
        r#"{{"graphemes":{},"code_points":{},"utf16_units":{},"bytes":{}}}"#,
        sizes.graphemes, sizes.code_points, sizes.utf16_units, sizes.bytes
    )
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use nkb_core::value::Definition;

    /// A built-in pack, parsed.
    fn built_in(id: &str) -> nkb_core::pack::Pack {
        let (_, text) = BUILT_IN_PACKS
            .iter()
            .find(|(pack, _)| *pack == id)
            .expect("the pack is built in");
        TomlPackFormat.parse(text).expect("a built-in pack parses")
    }

    /// 2026-12-02, the day this was written.
    const A_DAY: i32 = 20_789;

    #[test]
    fn every_built_in_pack_is_listed_once_in_the_programs_order() {
        let ids = built_in_pack_ids();
        let expected: Vec<&str> = BUILT_IN_PACKS.iter().map(|(id, _)| *id).collect();
        assert_eq!(ids, expected);
        assert!(ids.len() >= 22, "only {} packs", ids.len());
    }

    #[test]
    fn a_literal_value_is_the_text_the_file_holds() {
        // `whitespace` opens with `Kowalski` and an escaped space after it: the
        // escape is the format's, the space is what types.
        assert_eq!(
            built_in_value_text("whitespace", 0, A_DAY).as_deref(),
            Some("Kowalski ")
        );
    }

    #[test]
    fn nothing_comes_back_for_a_pack_or_a_value_that_is_not_there() {
        assert_eq!(built_in_value_text("no-such-pack", 0, A_DAY), None);
        assert_eq!(built_in_value_text("whitespace", 9_999, A_DAY), None);
        assert_eq!(built_in_value_text("whitespace", u32::MAX, A_DAY), None);
    }

    #[test]
    fn every_value_of_every_built_in_pack_builds() {
        for (pack, _) in BUILT_IN_PACKS {
            let count = built_in(pack).values.len();
            assert!(count > 0, "{pack} gave no values");
            for index in 0..count {
                let index = u32::try_from(index).expect("a pack holds few values");
                assert!(
                    built_in_value_text(pack, index, A_DAY).is_some(),
                    "{pack} value {index} did not build"
                );
            }
        }
    }

    fn units(text: &str) -> Vec<u16> {
        text.encode_utf16().collect()
    }

    fn verdict_of(sent: &str, kept: &str, limit: Option<u32>) -> String {
        field_verdict(&units(sent), &units(kept), limit)
    }

    #[test]
    fn every_verdict_has_its_own_word() {
        let words: Vec<String> = [
            ("abc", "abc", None),
            ("abcdef", "abc", Some(3)),
            ("cafe\u{301}", "caf\u{E9}", None),
            ("\u{FB01}le", "file", None),
            (" abc", "abc", None),
            ("a\u{200B}b", "ab", None),
            ("one\ntwo", "one two", None),
            ("abc", "", None),
            ("abcdef", "abc", None),
            ("abc", "abd", None),
        ]
        .into_iter()
        .map(|(sent, kept, limit)| verdict_of(sent, kept, limit))
        .map(|json| {
            let start = json.find(r#""verdict":""#).expect("a verdict") + 11;
            json.get(start..)
                .and_then(|rest| rest.split('"').next())
                .expect("a word")
                .to_owned()
        })
        .collect();
        assert_eq!(
            words,
            [
                "identical",
                "cut-at-limit",
                "same-after-nfc",
                "same-after-nfkc",
                "white-space-at-ends",
                "invisible-characters",
                "line-breaks-as-spaces",
                "empty",
                "cut",
                "different",
            ]
        );
    }

    #[test]
    fn a_cut_says_how_much_of_the_value_the_field_kept() {
        assert_eq!(
            verdict_of("Kowalski ", "Kowalski", Some(8)),
            concat!(
                r#"{"verdict":"cut-at-limit","#,
                r#""kept":{"graphemes":8,"code_points":8,"utf16_units":8,"bytes":8},"#,
                r#""sent":{"graphemes":9,"code_points":9,"utf16_units":9,"bytes":9},"#,
                r#""inside_grapheme":false,"splits_pair":false}"#,
            )
        );
        assert_eq!(
            verdict_of("abc", "abc", Some(3)),
            r#"{"verdict":"identical"}"#
        );
    }

    #[test]
    fn the_first_unit_of_a_pair_arrives_as_itself() {
        // What a page's `slice(0, 3)` leaves of "ab" and an emoji.
        let found = field_verdict(&units("ab\u{1F600}"), &[0x61, 0x62, 0xD83D], Some(3));
        assert!(found.contains(r#""splits_pair":true"#), "{found}");
        assert!(found.contains(r#""utf16_units":3"#), "{found}");
    }

    #[test]
    fn a_next_date_value_follows_the_day_it_is_given() {
        let index = built_in("time-zones")
            .values
            .iter()
            .position(|v| matches!(v.definition, Definition::NextDate(_)))
            .expect("time-zones holds a next-date value");
        let index = u32::try_from(index).expect("a pack holds few values");
        let now = built_in_value_text("time-zones", index, A_DAY);
        let next_year = built_in_value_text("time-zones", index, A_DAY + 366);
        assert!(now.is_some());
        assert_ne!(now, next_year, "a date a year later stayed the same");
    }
}
