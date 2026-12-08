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

#[cfg(test)]
mod fake_field;
mod field;
mod find;
#[cfg(test)]
mod gallery;
mod json;
mod model;
mod packs;
mod press;
mod state;
mod view;

use nkb_adapters::i18n::browser::{field_refusal, said as message_said};
use nkb_adapters::report_text::with_line_ends;
use nkb_adapters::{BUILT_IN_PACKS, TomlPackFormat};
use nkb_app::PackFormat;
use nkb_app::advance_sequence::Message;
use nkb_core::calendar::Day;
use nkb_core::hotkeys::HotkeyAction;
use wasm_bindgen::prelude::wasm_bindgen;

pub use field::PageField;
use field::{Field, Typed, refusal_of};
use nkb_adapters::i18n::browser::FieldRefusal;
use press::Pressed;
use state::{Session, Settings, Way};
use view::{PanelState, Shortcuts};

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

/// One typing into the page's field `field`, the way a press types, and what
/// came of it as JSON text: the field adapter run as a press runs it, without
/// the pack, for the tests on pages (`extension/tests/fields.py`).
///
/// `way` is `replace` or `insert`, as the panel's choice names it, and
/// another word replaces. The object is `refused` with its `detail` where nothing
/// takes typing, and otherwise the field's `kind`, `set`, `heard`, `declared`
/// (each declaration by its name in HTML), `failed`, `message`, `about` - what
/// names the field: its `tag`, `label`, `id`, `name` and `transform` - and `judged`:
/// a `verdict` word - `unread` for a field that is never read - and for a cut
/// its `kept` and `sent` sizes, `inside_grapheme` and `splits_pair`.
#[wasm_bindgen]
#[must_use]
pub fn type_into(field: &PageField, text: &str, way: &str) -> String {
    field::tried(field, text, Way::from_word(way).unwrap_or(Way::Replace))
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
/// of the action, `page` the origin and path of the page, as the background
/// read them from the tab, and `browser` the browser and its major version as
/// the background read them (`Firefox 161`), for the report block. A name this
/// version does not know does nothing: the background sends only names the
/// manifest gives it.
#[wasm_bindgen]
#[must_use]
pub fn press(
    settings: &str,
    session: &str,
    action: &str,
    field: &PageField,
    page: &str,
    browser: &str,
    today: i32,
) -> String {
    press_with(settings, session, action, field, (page, browser), today)
}

/// Whether the extension's shortcut `action` types a value into the page's
/// field: the press of one that does runs in the page, beside the field, and
/// every other press where the extension keeps its state.
#[wasm_bindgen]
#[must_use]
pub fn types_a_value(action: &str) -> bool {
    HotkeyAction::from_id(action).is_some_and(HotkeyAction::types_a_value)
}

/// Whether the extension's shortcut `action` steps to another pack - "next
/// pack" and "previous pack" - which changes the settings as well as the
/// session: its press is [`step_pack`].
#[wasm_bindgen]
#[must_use]
pub fn steps_pack(action: &str) -> bool {
    HotkeyAction::from_id(action).is_some_and(|action| packs::direction(action).is_some())
}

/// A press of "next pack" or "previous pack": the settings and the session it
/// leaves, as JSON text holding the two texts as `settings` and `session`.
/// The pack one step along the program's list opens from its first value and
/// is remembered (`D120`). Another action leaves both as they were.
#[wasm_bindgen]
#[must_use]
pub fn step_pack(settings: &str, session: &str, action: &str, today: i32) -> String {
    let (settings, session) = (Settings::read(settings), Session::read(session));
    let (settings, session) = match HotkeyAction::from_id(action).and_then(packs::direction) {
        Some(direction) => packs::step(settings, session, direction, day(today)),
        None => (settings, session),
    };
    json::Object::new()
        .text("settings", &settings.write())
        .text("session", &session.write())
        .close()
}

/// A press from the panel, with no page behind it: walking the pack, starting
/// it over. One that would type says the panel cannot reach a page.
#[wasm_bindgen]
#[must_use]
pub fn press_in_panel(settings: &str, session: &str, action: &str, today: i32) -> String {
    press_with(settings, session, action, &NoPage, ("", ""), today)
}

/// `at` is the page and the browser, as [`press`] takes them.
fn press_with(
    settings: &str,
    session: &str,
    action: &str,
    field: &dyn Field,
    at: (&str, &str),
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
            page: at.0,
            browser: at.1,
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

/// The browser's word for Windows in what it says of its system
/// (`runtime.getPlatformInfo`): the one system whose lines end CR LF.
const WINDOWS: &str = "win";

/// The report block a press of "copy report block" puts on the clipboard: the
/// block of the value that went out last, as it was when it went out, with the
/// line ends of the system the browser runs on - `system` being the browser's
/// word for it - as the program's block has them (`D68`). Nothing before a
/// value went out.
#[wasm_bindgen]
#[must_use]
pub fn report_to_copy(session: &str, system: &str) -> Option<String> {
    press::report_to_copy(&Session::read(session))
        .map(|block| with_line_ends(block, system == WINDOWS))
}

/// The session, saying the browser did not take the report block, in its
/// words.
#[wasm_bindgen]
#[must_use]
pub fn report_failed(session: &str, detail: &str) -> String {
    press::report_failed(Session::read(session), detail).write()
}

/// The session, saying the browser did not take the value a Copy button of
/// the panel copies, in its words.
#[wasm_bindgen]
#[must_use]
pub fn copy_failed(session: &str, detail: &str) -> String {
    press::copy_failed(Session::read(session), detail).write()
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
/// side by side, an empty shortcut for one not set. `open` names what the
/// panel holds open: the folds the tester opened, `last` and `report`, and
/// the Copy button that copied a moment ago, by what it does.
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
        PanelState {
            last: is_open("last"),
            report: is_open("report"),
            copied: ["copy-next", "copy-last", "copy-report"]
                .into_iter()
                .find(|does| is_open(does)),
        },
        day(today),
    )
    .json()
}

/// The panel's "Find a value" as JSON for its view, standing where `finding`
/// says - the text the last key press or click there gave, empty for a window
/// just opened. `names` and `shortcuts` as [`panel_model`] takes them: the
/// row that starts the pack over ends in its shortcut.
#[wasm_bindgen]
#[must_use]
pub fn find_model(
    settings: &str,
    session: &str,
    finding: &str,
    names: Vec<String>,
    shortcuts: Vec<String>,
    today: i32,
) -> String {
    find::model(
        &Settings::read(settings),
        &Session::read(session),
        &find::read(finding),
        &Shortcuts::from(&names, &shortcuts),
        day(today),
    )
}

/// A key pressed in "Find a value": `key` as the browser names it, and
/// `modifiers` the ones held of `control`, `alt` and `meta`. JSON text:
/// `finding`, the text to keep, `choose`, the pack and the value to hand to
/// [`choose_value`] or null, `close`, and `taken` - whether the key was the
/// window's, so the browser does nothing else with it.
#[wasm_bindgen]
#[must_use]
pub fn find_key(
    settings: &str,
    session: &str,
    finding: &str,
    key: &str,
    modifiers: Vec<String>,
    today: i32,
) -> String {
    find::key(
        &Settings::read(settings),
        &Session::read(session),
        &find::read(finding),
        key,
        &modifiers,
        day(today),
    )
    .json()
}

/// A click on row `row` of "Find a value", counted from 0 as the model lists
/// them: JSON text as [`find_key`] gives it.
#[wasm_bindgen]
#[must_use]
pub fn find_click(settings: &str, session: &str, finding: &str, row: u32, today: i32) -> String {
    find::click(
        &Settings::read(settings),
        &Session::read(session),
        &find::read(finding),
        usize::try_from(row).unwrap_or(usize::MAX),
        day(today),
    )
    .json()
}

/// A click on the fold mark of row `row` of "Find a value": the text to keep.
#[wasm_bindgen]
#[must_use]
pub fn find_toggle(settings: &str, session: &str, finding: &str, row: u32, today: i32) -> String {
    find::write(&find::toggle(
        &Settings::read(settings),
        &Session::read(session),
        &find::read(finding),
        usize::try_from(row).unwrap_or(usize::MAX),
        day(today),
    ))
}

/// A choice in "Find a value": the settings and the session it leaves, as
/// JSON text holding the two texts as `settings` and `session`. `pack` opens
/// when it is not the one in use, and `value`, unless it is empty, becomes the
/// one the next press types - as a choice in the program's window does.
#[wasm_bindgen]
#[must_use]
pub fn choose_value(settings: &str, session: &str, pack: &str, value: &str, today: i32) -> String {
    let (settings, session) = find::choose(
        Settings::read(settings),
        Session::read(session),
        pack,
        Some(value).filter(|value| !value.is_empty()),
        day(today),
    );
    json::Object::new()
        .text("settings", &settings.write())
        .text("session", &session.write())
        .close()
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

    #[test]
    fn a_step_answers_with_both_texts_and_another_action_changes_neither() {
        assert!(steps_pack("next-pack") && steps_pack("previous-pack"));
        assert!(!steps_pack("next-value") && !steps_pack("no-such-action"));
        let second = Settings {
            pack: Some(BUILT_IN_PACKS[1].0.to_owned()),
            ..Settings::read("")
        };
        let stepped = step_pack("", "", "next-pack", A_DAY);
        assert_eq!(
            stepped,
            json::Object::new()
                .text("settings", &second.write())
                .text("session", &Session::default().write())
                .close()
        );
        let unchanged = step_pack("", "", "next-value", A_DAY);
        assert_eq!(
            unchanged,
            json::Object::new()
                .text("settings", &Settings::read("").write())
                .text("session", &Session::default().write())
                .close()
        );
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
