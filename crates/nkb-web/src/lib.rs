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
//! parts - and one object, the field of the page a press types into
//! ([`field::PageField`]).
//!
//! # What the extension keeps, it keeps as text of this module
//!
//! The settings and the session (`state.rs`) are texts this module writes and
//! reads. A script stores them where the browser keeps an extension's data and
//! hands them back unread, so the form of what the extension remembers is
//! decided here, in one place.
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

mod field;
mod json;
mod model;
mod press;
mod state;
mod view;

use nkb_adapters::i18n::browser::{field_refusal, said as message_said};
use nkb_adapters::{BUILT_IN_PACKS, TomlPackFormat};
use nkb_app::PackFormat;
use nkb_app::advance_sequence::Message;
use nkb_core::boundary::Sizes;
use nkb_core::calendar::Day;
use nkb_core::hotkeys::HotkeyAction;
use nkb_core::inspect::items_of_utf16;
use nkb_core::kept::Kept;
use wasm_bindgen::prelude::wasm_bindgen;

pub use field::PageField;
use field::{Field, Typed, refusal_of};
use nkb_adapters::i18n::browser::FieldRefusal;
use press::Pressed;
use state::{Session, Settings, Way};
use view::{Folds, Shortcuts};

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

/// A day as a script gives it: counted in UTC from 1970-01-01, as
/// `Math.floor(Date.now() / 86400000)` gives it.
fn day(today: i32) -> Day {
    Day::from_days_since_1970(i64::from(today))
}

/// One press of the extension's shortcut `action` on a page, with the field
/// the script found there: the session the press leaves.
///
/// `settings` and `session` are the texts the extension keeps (`state.rs`),
/// `action` the name of the extension's command, which is the program's name
/// of the action, and `page` the origin and path of the page, as the
/// background read them from the tab. A name this version does not know does
/// nothing: the background sends only names the manifest gives it.
#[wasm_bindgen]
#[must_use]
pub fn press(
    settings: &str,
    session: &str,
    action: &str,
    field: &PageField,
    page: &str,
    today: i32,
) -> String {
    press_with(settings, session, action, field, page, today)
}

/// A press from the panel, with no page behind it: walking the pack, starting
/// it over. One that would type says the panel cannot reach a page.
#[wasm_bindgen]
#[must_use]
pub fn press_in_panel(settings: &str, session: &str, action: &str, today: i32) -> String {
    press_with(settings, session, action, &NoPage, "", today)
}

fn press_with(
    settings: &str,
    session: &str,
    action: &str,
    field: &dyn Field,
    page: &str,
    today: i32,
) -> String {
    let found = Session::read(session);
    let Some(action) = HotkeyAction::from_id(action) else {
        return found.write();
    };
    press::press(
        &Settings::read(settings),
        found,
        &Pressed {
            action,
            field,
            page,
            today: day(today),
        },
    )
    .write()
}

/// The field of the panel, which has none: the panel reaches a page only
/// through the press of a shortcut there.
struct NoPage;

impl Field for NoPage {
    fn focus(&self) -> Result<(), FieldRefusal> {
        Err(FieldRefusal::NotGranted)
    }

    fn type_text(&self, _text: &str, _way: Way) -> Typed {
        Typed::default()
    }
}

/// The report block a press of "copy report block" puts on the clipboard: the
/// block of the value that went out last, as it was when it went out. Nothing
/// before a value went out.
#[wasm_bindgen]
#[must_use]
pub fn report_to_copy(session: &str) -> Option<String> {
    press::report_to_copy(&Session::read(session)).map(str::to_owned)
}

/// The session, saying the browser did not take the report block, in its
/// words.
#[wasm_bindgen]
#[must_use]
pub fn report_failed(session: &str, detail: &str) -> String {
    press::report_failed(Session::read(session), detail).write()
}

/// The session, saying why a press did not reach the page: the word of the
/// background's refusal, and what it carries.
#[wasm_bindgen]
#[must_use]
pub fn refused(session: &str, word: &str, detail: &str) -> String {
    let sentence = field_refusal(&refusal_of(word, detail));
    press::said(Session::read(session), vec![sentence]).write()
}

/// The session, saying the shortcut `action` came while the last press was
/// still going and was dropped, not queued (`W1`).
#[wasm_bindgen]
#[must_use]
pub fn pressed_while_busy(session: &str, action: &str) -> String {
    let found = Session::read(session);
    let Some(action) = HotkeyAction::from_id(action) else {
        return found.write();
    };
    press::said(
        found,
        vec![message_said(&Message::PressedWhileBusy { action })],
    )
    .write()
}

/// The side panel as JSON for its view: `Model` in `panel-view.js`, with the
/// list of shortcuts left to the panel's script.
///
/// `names` and `shortcuts` are the browser's list of the extension's commands,
/// side by side, an empty shortcut for one not set. `open` names the folds the
/// tester has open: `last`, `report`.
#[wasm_bindgen]
#[must_use]
pub fn panel_model(
    settings: &str,
    session: &str,
    names: Vec<String>,
    shortcuts: Vec<String>,
    open: Vec<String>,
    today: i32,
) -> String {
    let is_open = |fold: &str| open.iter().any(|name| name == fold);
    view::model(
        &Settings::read(settings),
        &Session::read(session),
        &Shortcuts::from(&names, &shortcuts),
        Folds {
            last: is_open("last"),
            report: is_open("report"),
        },
        day(today),
    )
    .json()
}

/// The settings with the way each value meets the field changed to `way`, a
/// word of the panel's choice: `replace` or `insert`. Another word changes
/// nothing.
#[wasm_bindgen]
#[must_use]
pub fn settings_with_way(settings: &str, way: &str) -> String {
    let mut settings = Settings::read(settings);
    if let Some(way) = Way::from_word(way) {
        settings.way = way;
    }
    settings.write()
}

/// The text of the value `reference` names, `pack/value`, on `today`: what
/// the Copy button beside the next value copies. Nothing for a value this
/// extension does not carry.
#[wasm_bindgen]
#[must_use]
pub fn value_text(reference: &str, today: i32) -> Option<String> {
    let (pack, value) = reference.split_once('/')?;
    text_of(pack, value, day(today))
}

/// The text of the value that went out last, as it went out: a value of type
/// `next-date` gives the date of that day, not today's.
#[wasm_bindgen]
#[must_use]
pub fn last_value_text(session: &str) -> Option<String> {
    let last = Session::read(session).last?;
    text_of(&last.pack, &last.value, Day::from_days_since_1970(last.day))
}

fn text_of(pack: &str, value: &str, on: Day) -> Option<String> {
    let (_, text) = BUILT_IN_PACKS.iter().find(|(id, _)| *id == pack)?;
    let parsed = TomlPackFormat.parse(text)?;
    let value = parsed
        .values
        .iter()
        .find(|candidate| candidate.id == value)?;
    value.definition.on(on).materialise().ok()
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
