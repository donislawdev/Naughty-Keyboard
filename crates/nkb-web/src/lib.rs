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
//! parts - and three objects: the field of the page a press types into, which a
//! script hands in ([`field::PageField`]), and two a script makes and asks, the
//! Tools window ([`ToolsWindow`]) and a check of a form ([`FormCheck`]).
//!
//! # What the extension keeps, it keeps as text of this module
//!
//! The settings and the session (`state.rs`), and the copy of a folder of the
//! tester's own packs (`imported.rs`), are texts this module writes and reads.
//! A script stores them where the browser keeps an extension's data and hands
//! them back unread, so the form of what the extension remembers is decided
//! here, in one place. Where a function takes `packs`, it is that copy - an
//! empty text for none - and the packs it offers are the built-in packs and
//! the copy's, as the program offers its own and a folder's.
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

mod about;
mod answer;
#[cfg(test)]
mod fake_field;
mod field;
mod find;
pub mod firefox_keys;
mod folder;
mod form;
#[cfg(test)]
mod gallery;
mod generator;
mod imported;
mod model;
mod packs;
mod press;
mod rule;
mod state;
mod tools;
mod unanswered;
mod view;

use nkb_adapters::TomlPackFormat;
use nkb_adapters::boundary_text::EnglishBoundary;
use nkb_adapters::i18n::browser::{field_refusal, said as message_said};
use nkb_adapters::json;
use nkb_adapters::report_text::with_line_ends;
use nkb_app::advance_sequence::{MADE_SET_ID, Message};
use nkb_app::{MadeSet, PackCatalogue, PackFormat};
use nkb_core::boundary::FieldRule;
use nkb_core::calendar::Day;
use nkb_core::hotkeys::HotkeyAction;
use wasm_bindgen::prelude::wasm_bindgen;

pub use answer::PageAnswer;
pub use field::PageField;
use field::{Field, Typed, refusal_of};
use firefox_keys::Browser;
pub use form::FormCheck;
use imported::Packs;
use nkb_adapters::i18n::browser::FieldRefusal;
use press::Pressed;
use state::{Kept, Session, Settings, Way};
pub use tools::ToolsWindow;
use view::{PanelState, Shortcuts};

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

/// The three texts the extension keeps, as its scripts hand them to every
/// function here that reads all three: one array, `[settings, packs,
/// session]` - the settings, the copy of the tester's folder and the session.
/// A text the array does not hold reads as one not kept yet.
fn texts(kept: &[String]) -> (&str, &str, &str) {
    let part = |place: usize| kept.get(place).map_or("", String::as_str);
    (part(0), part(1), part(2))
}

/// The three texts the extension keeps, read, from the array [`texts`] takes.
fn kept_of(kept: &[String]) -> Kept {
    let (settings, packs, session) = texts(kept);
    Kept::read(settings, packs, session)
}

/// One press of the extension's shortcut `action` on a page, with the field
/// the script found there: the session the press leaves.
///
/// `kept` is the three texts the extension keeps, as `texts` reads them,
/// `action` the name of the extension's command, which is the program's name
/// of the action, and `at` the page and the browser, for the report block:
/// the origin and path of the page, as the background read them from the
/// tab, and the browser and its major version as the background read them
/// (`Firefox 161`). A name this version does not know does nothing: the
/// background sends only names the manifest gives it.
#[wasm_bindgen]
#[must_use]
pub fn press(
    kept: Vec<String>,
    action: &str,
    field: &PageField,
    at: Vec<String>,
    today: i32,
) -> String {
    let part = |place: usize| at.get(place).map_or("", String::as_str);
    press_with(texts(&kept), action, field, (part(0), part(1)), today)
}

/// The press `press` runs, as the background keeps it when the page gave no
/// answer to it: the value went to the page and nothing more is known
/// (`unanswered.rs`). It takes what [`press`] takes, without the field.
#[wasm_bindgen]
#[must_use]
pub fn press_unanswered(kept: Vec<String>, action: &str, at: Vec<String>, today: i32) -> String {
    let part = |place: usize| at.get(place).map_or("", String::as_str);
    let at = (part(0), part(1));
    press_with(texts(&kept), action, &unanswered::SilentPage, at, today)
}

/// The session `session` once the page answered after all: `left` is what
/// [`press_unanswered`] left, and `answer` what the press on the page left.
/// Nothing where another value went out since.
#[wasm_bindgen]
#[must_use]
pub fn late_answer_kept(session: &str, left: &str, answer: &str) -> Option<String> {
    unanswered::late(
        Session::read(session),
        &Session::read(left),
        Session::read(answer),
    )
    .map(|kept| kept.write())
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

/// A press of "next pack" or "previous pack" over the texts `kept`: the
/// settings and the session it leaves, as JSON text holding the two texts as
/// `settings` and `session`.
/// The pack one step along the program's list opens from its first value and
/// is remembered (`D120`). Another action leaves both as they were.
#[wasm_bindgen]
#[must_use]
pub fn step_pack(kept: Vec<String>, action: &str, today: i32) -> String {
    let (settings, packs, session) = texts(&kept);
    let (settings, session) = (Settings::read(settings), Session::read(session));
    let (settings, session) = match HotkeyAction::from_id(action).and_then(packs::direction) {
        Some(direction) => packs::step(
            settings,
            &Packs::read(packs),
            session,
            direction,
            day(today),
        ),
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
pub fn press_in_panel(kept: Vec<String>, action: &str, today: i32) -> String {
    press_with(texts(&kept), action, &NoPage, ("", ""), today)
}

/// `kept` is the settings, the packs and the session, and `at` the page and
/// the browser, as [`press`] takes them.
fn press_with(
    kept: (&str, &str, &str),
    action: &str,
    field: &dyn Field,
    at: (&str, &str),
    today: i32,
) -> String {
    let (settings, packs, session) = kept;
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
            packs: &Packs::read(packs),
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

/// The session, saying a Copy button of the panel found no text for its
/// value, which left the packs since the panel drew it.
#[wasm_bindgen]
#[must_use]
pub fn copy_gone(session: &str) -> String {
    press::copy_gone(Session::read(session)).write()
}

/// The page the panel's link named `link` opens in a tab, or nothing for a
/// name of no page. The one way an address reaches a script (`about.rs`).
#[wasm_bindgen]
#[must_use]
pub fn page_of(link: &str) -> Option<String> {
    about::page_of(link).map(str::to_owned)
}

/// The session, saying the browser did not open the page of the panel's
/// link `link`, named so the tester can type it.
#[wasm_bindgen]
#[must_use]
pub fn page_failed(session: &str, link: &str) -> String {
    about::page_failed(Session::read(session), link).write()
}

/// The About window as JSON for its view, drawn over the panel.
#[wasm_bindgen]
#[must_use]
pub fn about_model() -> String {
    about::window()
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
/// side by side, an empty shortcut for one not set. `on` is the browser: its
/// kind, `firefox` or another word, its system as the browser names it and the
/// language of its own texts. `open` names what the panel holds open: the folds the tester opened, `last` and `report`, and
/// the Copy button that copied a moment ago, by what it does.
#[wasm_bindgen]
#[must_use]
pub fn panel_model(
    kept: Vec<String>,
    names: Vec<String>,
    shortcuts: Vec<String>,
    on: Vec<String>,
    open: Vec<String>,
    today: i32,
) -> String {
    let is_open = |fold: &str| open.iter().any(|name| name == fold);
    let kept = kept_of(&kept);
    view::model(
        &kept.settings,
        &kept.packs,
        &kept.session,
        &Shortcuts::on(&Browser::read(&on), &names, &shortcuts),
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
/// just opened. `names`, `shortcuts` and `on` as [`panel_model`] takes them:
/// the row that starts the pack over ends in its shortcut.
#[wasm_bindgen]
#[must_use]
pub fn find_model(
    kept: Vec<String>,
    finding: &str,
    names: Vec<String>,
    shortcuts: Vec<String>,
    on: Vec<String>,
    today: i32,
) -> String {
    find::model(
        &kept_of(&kept),
        &find::read(finding),
        &Shortcuts::on(&Browser::read(&on), &names, &shortcuts),
        day(today),
    )
}

/// The extension's shortcuts to change now that it was installed or updated,
/// because a menu of Firefox takes them in the browser's language: JSON text,
/// a list of `name` and `shortcut` for `commands.update`, empty in every other
/// browser. `names`, `shortcuts` and `on` as [`panel_model`] takes them.
#[wasm_bindgen]
#[must_use]
pub fn shortcuts_to_move(names: Vec<String>, shortcuts: Vec<String>, on: Vec<String>) -> String {
    firefox_keys::moves(&names, &shortcuts, &Browser::read(&on))
}

/// A key pressed in "Find a value": `key` as the browser names it, and
/// `modifiers` the ones held of `control`, `alt` and `meta`. JSON text:
/// `finding`, the text to keep, `choose`, the pack and the value to hand to
/// [`choose_value`] or null, `close`, and `taken` - whether the key was the
/// window's, so the browser does nothing else with it.
#[wasm_bindgen]
#[must_use]
pub fn find_key(
    kept: Vec<String>,
    finding: &str,
    key: &str,
    modifiers: Vec<String>,
    today: i32,
) -> String {
    find::key(
        &kept_of(&kept),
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
pub fn find_click(kept: Vec<String>, finding: &str, row: u32, today: i32) -> String {
    find::click(
        &kept_of(&kept),
        &find::read(finding),
        usize::try_from(row).unwrap_or(usize::MAX),
        day(today),
    )
    .json()
}

/// A click on the fold mark of row `row` of "Find a value": the text to keep.
#[wasm_bindgen]
#[must_use]
pub fn find_toggle(kept: Vec<String>, finding: &str, row: u32, today: i32) -> String {
    find::write(&find::toggle(
        &kept_of(&kept),
        &find::read(finding),
        usize::try_from(row).unwrap_or(usize::MAX),
        day(today),
    ))
}

/// The text of "Find a value" its shortcut opens it with, pressed in the page
/// whose field with the focus `field` is: a window just opened, one of whose
/// generators offers the rule that field declares, if it declares one
/// (`field::declared_rule`). Nothing of what the field holds is read.
#[wasm_bindgen]
#[must_use]
pub fn find_opened_on(field: &PageField) -> String {
    find::write(&find::Finding {
        field: field::declared_rule(field),
        ..find::Finding::default()
    })
}

/// What the page says now of the field the last value on this page went into,
/// read by the field adapter (`answer`) `after` milliseconds after it went in:
/// the session `left` - the one the press that typed the value left, which the
/// script in the page keeps beside the field - with that answer in its panel's
/// note and its report block's line `Page said:`. Nothing where `left` holds no
/// value that went out (`answer.rs`).
#[wasm_bindgen]
#[must_use]
pub fn page_answered(left: &str, after: u32, answer: &PageAnswer) -> Option<String> {
    answer::answered(Session::read(left), &answer::read(answer, Some(after)))
        .map(|answered| answered.write())
}

/// The session `session` with the page's answer in `answered`
/// ([`page_answered`]) kept, where the value that went out last is still the
/// one the page answered about. Nothing where another value went out since:
/// the answer is not about it.
#[wasm_bindgen]
#[must_use]
pub fn answer_kept(session: &str, answered: &str) -> Option<String> {
    answer::kept(Session::read(session), &Session::read(answered)).map(|kept| kept.write())
}

/// "Find a value" as it stands in `finding`, pressed open again in a page
/// whose field gave `opening` ([`find_opened_on`]): where it stands stays, and
/// the rule it offers is that field's now.
#[wasm_bindgen]
#[must_use]
pub fn find_reopened(finding: &str, opening: &str) -> String {
    find::write(&find::Finding {
        field: find::read(opening).field,
        ..find::read(finding)
    })
}

/// What the panel draws of the generator window the text `generating` keeps,
/// as JSON text. The text comes from the choice of a generator's row in "Find
/// a value" (`generating` in what [`find_key`] gives), and from the window's
/// own keys and clicks after.
#[wasm_bindgen]
#[must_use]
pub fn generator_model(generating: &str) -> String {
    generator::Window::read(generating).model()
}

/// A key pressed in the generator window, as [`find_key`] takes it, with the
/// choice that has the keyboard, counted from 0, or nothing while a line has
/// it. JSON text: `generating`, the text to keep, `use` - hand that text to
/// [`choose_made`] - `close` and `taken`.
#[wasm_bindgen]
#[must_use]
pub fn generator_key(
    generating: &str,
    key: &str,
    modifiers: Vec<String>,
    choice: Option<u32>,
) -> String {
    generator::Window::read(generating)
        .key(key, &modifiers, choice.map(place))
        .json()
}

/// A click on `part` of the generator window - `line`, `option`, `row`, `use`
/// or `close` - with `at` the place of the line, the choice or the row, and
/// `option` the place of the option in its choice, counted from 0 as the model
/// lists them: JSON text as [`generator_key`] gives.
#[wasm_bindgen]
#[must_use]
pub fn generator_click(generating: &str, part: &str, at: u32, option: u32) -> String {
    generator::Window::read(generating)
        .click(part, place(at), place(option))
        .json()
}

/// The values of the generator window `generating` keeps put in use: the
/// session that walks them from the value chosen to start from. The settings
/// stay as they were: the program remembers no rule either (`D178`).
#[wasm_bindgen]
#[must_use]
pub fn choose_made(session: &str, generating: &str, today: i32) -> String {
    generator::choose(Session::read(session), generating, day(today)).write()
}

/// A place in a list, as the scripts count it.
fn place(at: u32) -> usize {
    usize::try_from(at).unwrap_or(usize::MAX)
}

/// A choice in "Find a value": the settings and the session it leaves, as
/// JSON text holding the two texts as `settings` and `session`. `pack` opens
/// when it is not the one in use, and `value`, unless it is empty, becomes the
/// one the next press types - as a choice in the program's window does.
#[wasm_bindgen]
#[must_use]
pub fn choose_value(kept: Vec<String>, pack: &str, value: &str, today: i32) -> String {
    let Kept {
        settings,
        packs,
        session,
    } = kept_of(&kept);
    let (settings, session) = find::choose(
        settings,
        &packs,
        session,
        pack,
        Some(value).filter(|value| !value.is_empty()),
        day(today),
    );
    json::Object::new()
        .text("settings", &settings.write())
        .text("session", &session.write())
        .close()
}

/// The pack folder window as JSON for its view: where the copy `packs` comes
/// from, and what `nkb lint` says of each of its packs that has something to
/// say.
#[wasm_bindgen]
#[must_use]
pub fn folder_model(packs: &str) -> String {
    folder::model(&Packs::read(packs))
}

/// The files of the folder the tester picked to read: `paths` is each file's
/// place inside the folder, the folder's name first, as the browser gives it
/// (`webkitRelativePath`), and `sizes` their sizes in bytes. JSON text: `read`,
/// the places among `paths` of the files to read, in that order - or `said`
/// and `fault`, why the folder is not imported at all.
#[wasm_bindgen]
#[must_use]
pub fn import_plan(paths: Vec<String>, sizes: Vec<f64>) -> String {
    folder::planned(&paths, &sizes)
}

/// The copy of the folder [`import_plan`] read, from the bytes of the files
/// it named: `bytes` holds them one after another, each as long as `lengths`
/// says, and a file the browser would not read has the length 4294967295 and
/// no bytes. JSON text: `packs`, the text to keep, and `folder` - or `said`
/// and `fault`.
#[wasm_bindgen]
#[must_use]
pub fn import_copy(
    paths: Vec<String>,
    sizes: Vec<f64>,
    bytes: Vec<u8>,
    lengths: Vec<u32>,
    today: i32,
) -> String {
    folder::copied(&paths, &sizes, &bytes, &lengths, day(today))
}

/// What the pack folder window says of a change of the copy, by its word -
/// `imported`, `forgotten`, or `not-kept` and `not-forgotten` with the
/// browser's `reason` - as JSON text with `said` and `fault`.
#[wasm_bindgen]
#[must_use]
pub fn folder_news(word: &str, folder: &str, reason: &str) -> String {
    folder::news(word, folder, reason)
}

/// The session the change of the copy from the one `kept` holds to `after`
/// leaves - the text `after` is empty where the copy is forgotten. It starts
/// over where the pack in use, or the one the last value came from, reads
/// otherwise.
#[wasm_bindgen]
#[must_use]
pub fn session_after_import(kept: Vec<String>, after: &str, today: i32) -> String {
    let Kept {
        settings,
        packs,
        session,
    } = kept_of(&kept);
    folder::session_after(&settings, session, &packs, &Packs::read(after), day(today)).write()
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
/// the Copy button beside the next value copies. A value of the set made for
/// the rule `session` walks is made from that rule. Nothing for a value the
/// packs do not hold.
#[wasm_bindgen]
#[must_use]
pub fn value_text(packs: &str, session: &str, reference: &str, today: i32) -> Option<String> {
    let (pack, value) = reference.split_once('/')?;
    let made = Session::read(session).place.and_then(|place| place.made);
    text_of(&Packs::read(packs), (pack, None, value), made, day(today))
}

/// The text of the value that went out last, as it went out: a value of type
/// `next-date` gives the date of that day, not today's. Nothing where the
/// pack it came from is not at the version it went out of any more.
#[wasm_bindgen]
#[must_use]
pub fn last_value_text(packs: &str, session: &str) -> Option<String> {
    let last = Session::read(session).last?;
    text_of(
        &Packs::read(packs),
        (&last.pack, Some(&last.version), &last.value),
        last.made,
        Day::from_days_since_1970(last.day),
    )
}

/// The text on the day `on` of the value `named` names: its pack, the
/// version that pack must be at, if it must, and the value. Of the set made
/// for `made` where that is the pack named, else of the pack of `packs`.
fn text_of(
    packs: &Packs,
    named: (&str, Option<&str>, &str),
    made: Option<FieldRule>,
    on: Day,
) -> Option<String> {
    let (pack, version, value) = named;
    let parsed = match made {
        Some(rule) if pack == MADE_SET_ID => MadeSet::new(rule, &EnglishBoundary).pack().clone(),
        _ => TomlPackFormat.parse(&packs.catalogue().find(pack)?.text.ok()?)?,
    };
    if version.is_some_and(|version| version != parsed.version) {
        return None;
    }
    let value = parsed
        .values
        .iter()
        .find(|candidate| candidate.id == value)?;
    value.definition.on(on).materialise().ok()
}

/// The window "Check the form" as JSON for its view, on the check `form`: the
/// text a [`FormCheck`] or one of the functions below gave last, empty for
/// none yet. `names`, `shortcuts` and `on` as [`panel_model`] takes them, and
/// `doing` what the window waits for or what came of the last click in it:
/// `starting` and `putting-back` until the page answers, `copied` for a moment
/// after a Copy, `not-copied` with the browser's words after it, and
/// `unanswered` where the background was ended before it answered.
#[wasm_bindgen]
#[must_use]
pub fn form_model(
    form: &str,
    names: Vec<String>,
    shortcuts: Vec<String>,
    on: Vec<String>,
    doing: Vec<String>,
) -> String {
    form::model(
        &form::Check::read(form),
        &Shortcuts::on(&Browser::read(&on), &names, &shortcuts),
        &form::Doing::read(&doing),
    )
}

/// The check `form`, stopped before its last field: `silent` where the page
/// gave no answer after a value, `left` where the page went away, and another
/// word where the browser ended the extension's background. A check that is
/// not running stays as it is.
#[wasm_bindgen]
#[must_use]
pub fn form_stopped(form: &str, why: &str) -> String {
    form::stopped(form, why)
}

/// The check `form`, saying why the next one did not start, or why nothing was
/// put back: the word of the background's refusal, and what it carries.
#[wasm_bindgen]
#[must_use]
pub fn form_refused(form: &str, word: &str, detail: &str) -> String {
    form::refused(form, word, detail)
}

/// The check `form`, saying what putting back came to: how many fields hold
/// what they held before it, how many something else, and how many are gone.
#[wasm_bindgen]
#[must_use]
pub fn form_put_back(form: &str, back: u32, changed: u32, gone: u32) -> String {
    let count = |fields| usize::try_from(fields).unwrap_or(usize::MAX);
    form::put_back(
        form,
        form::Back {
            back: count(back),
            changed: count(changed),
            gone: count(gone),
        },
    )
}

/// What each field of the check `form` kept, as text for a ticket, with the
/// line ends of the browser's `system` as [`report_to_copy`] has them. Nothing
/// where no value went to a field.
#[wasm_bindgen]
#[must_use]
pub fn form_ticket(form: &str, system: &str) -> Option<String> {
    form::ticket(form, system == WINDOWS)
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use nkb_adapters::BUILT_IN_PACKS;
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

    /// The reference `value_text` takes for the value at `index` of a
    /// built-in pack.
    fn reference(pack: &str, index: usize) -> String {
        format!("{pack}/{}", built_in(pack).values[index].id)
    }

    #[test]
    fn a_literal_value_is_the_text_the_file_holds() {
        // `whitespace` opens with `Kowalski` and an escaped space after it: the
        // escape is the format's, the space is what types.
        assert_eq!(
            value_text("", "", &reference("whitespace", 0), A_DAY).as_deref(),
            Some("Kowalski ")
        );
    }

    #[test]
    fn nothing_comes_back_for_a_pack_or_a_value_that_is_not_there() {
        let real = reference("whitespace", 0);
        let (_, value) = real.split_once('/').expect("a reference has a slash");
        assert_eq!(
            value_text("", "", &format!("no-such-pack/{value}"), A_DAY),
            None
        );
        assert_eq!(value_text("", "", "whitespace/no-such-value", A_DAY), None);
        assert_eq!(value_text("", "", "whitespace", A_DAY), None);
        assert!(value_text("", "", &real, A_DAY).is_some());
    }

    #[test]
    fn every_value_of_every_built_in_pack_builds() {
        assert!(
            BUILT_IN_PACKS.len() >= 22,
            "only {} packs",
            BUILT_IN_PACKS.len()
        );
        for (pack, _) in BUILT_IN_PACKS {
            let values = built_in(pack).values;
            assert!(!values.is_empty(), "{pack} gave no values");
            for value in &values {
                assert!(
                    value_text("", "", &format!("{pack}/{}", value.id), A_DAY).is_some(),
                    "{pack}/{} did not build",
                    value.id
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
        let stepped = step_pack(Vec::new(), "next-pack", A_DAY);
        assert_eq!(
            stepped,
            json::Object::new()
                .text("settings", &second.write())
                .text("session", &Session::default().write())
                .close()
        );
        let unchanged = step_pack(Vec::new(), "next-value", A_DAY);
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
        let value = reference("time-zones", index);
        let now = value_text("", "", &value, A_DAY);
        let next_year = value_text("", "", &value, A_DAY + 366);
        assert!(now.is_some());
        assert_ne!(now, next_year, "a date a year later stayed the same");
    }
}
