//! The words of the browser extension's panel, where the browser is not the
//! desktop: a field of a page in place of a window, the browser's own shortcuts
//! in place of the program's, what the page declares about the field and what
//! the field kept (`D209`). A part of the `i18n` module, kept in a file of its
//! own so that the extension's words are found in one place.
//!
//! The palette's words stand where they fit, and the panel takes them from
//! there: the counter, the headings of the band of the next value, the arrows,
//! Copy, the folds, the pills a pack gives a value. Only what the program has no
//! word for, or a word that would be false in a browser, is here.
//!
//! # Why the key enums live here
//!
//! What a page's field is, and why the extension could not type into one, are
//! facts of the browser's page, which no layer below models - the same reason
//! `Startup` is declared in the module above. The extension's module reads the
//! browser's answer into these keys, and the compiler holds every key to a
//! pattern.
//!
//! # A shortcut is the browser's text
//!
//! The browser chooses how a shortcut is written (`Alt+Shift+N` in one,
//! symbols on a Mac in another) and gives it as text, so the functions here
//! take it as text and put it into the palette's patterns as it came. An action
//! without a shortcut gets a sentence that names no key.

use super::{action_name, fill};
use crate::language::said;
use nkb_app::advance_sequence::Message;
use nkb_core::hotkeys::{Bindings, Convention};
use nkb_core::kept::{Cut, Kept};

mod checks;
mod folder;
mod form;
mod page;
mod shortcut;

pub use checks::{Check, fails};
pub use folder::{
    ImportLabel, ImportNews, PackNote, folder_from, import_label, import_news, more_lines,
    pack_note,
};
pub use form::{
    FormCount, FormLabel, FormRefusal, LeftAlone, form_count, form_done, form_label, form_left,
    form_progress, form_put_back, form_refusal, form_sent,
};
pub use page::{Invalid, PageSaid, in_seconds, page_note};
pub use shortcut::{
    menus_taken, next_end_heading, next_heading, no_value_yet, previous_line, repeat_line,
};

/// A word or a sentence of the panel that the program does not have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserLabel {
    /// The way of the choice "Each value" that types a value in place of what
    /// the field holds. The program clears the line first, the extension
    /// selects all the field holds and types over it, so the word is its own.
    ReplaceField,
    /// The pill of a value typed that way: the program's "cleared first" says
    /// two steps, and the browser takes one.
    Replaced,
    ReplaceFieldAction,
    InsertAtCursorAction,
    /// The pills of what the field kept: one for each verdict of
    /// `nkb_core::kept`, and one for a field that is never read.
    KeptIdentical,
    KeptCutAtLimit,
    KeptSameAfterNfc,
    KeptSameAfterNfkc,
    KeptWhiteSpaceAtEnds,
    KeptInvisible,
    KeptLineBreaksAsSpaces,
    KeptEmpty,
    KeptCut,
    KeptDifferent,
    Unread,
    UnreadSentence,
    /// A value that went to a page which gave no answer after it: what a page
    /// that hangs on the value looks like from outside.
    NoAnswer,
    NoAnswerSentence,
    /// The notes under the verdict of a cut value.
    CutInsideCharacter,
    CutSplitsPair,
    /// A page that heard no input event from the edit.
    NotHeard,
    /// A page whose style shows the field's letters otherwise than it holds
    /// them.
    Transformed,
    /// A field of a kind the browser does not type into.
    SetNotTyped,
    /// What the page declares about the field, and the browser's own check.
    Declares,
    Fails,
    FailsSaying,
    CheckValueMissing,
    CheckTypeMismatch,
    CheckPatternMismatch,
    CheckTooLong,
    CheckTooShort,
    CheckRangeUnderflow,
    CheckRangeOverflow,
    CheckStepMismatch,
    CheckBadInput,
    CheckCustomError,
    /// Where the value went: the field's kind, and the page.
    TypedInto,
    TypedIntoNoPage,
    KindText,
    KindSearch,
    KindEmail,
    KindUrl,
    KindTel,
    KindPassword,
    KindNumber,
    KindTextarea,
    KindEditable,
    KindDate,
    KindTime,
    KindDateTimeLocal,
    KindMonth,
    KindWeek,
    KindColor,
    KindRange,
    /// A kind of field no word above names: the page's own word for it.
    KindOther,
    /// A field nothing is known of: the page gave no answer.
    KindUnknown,
    /// A field and the label the page gives it.
    KindLabelled,
    /// What the page says of the field after the value went in, and when
    /// that was read (`page.rs`).
    PageInvalidSays,
    PageInvalid,
    PageSays,
    PageReadAsTyped,
    PageReadAfter,
    /// The band of the value that went out before the first value, when no
    /// shortcut is set for typing one.
    NoValueYetUnset,
    /// What follows it where the program's shortcut is one of the browser's
    /// own until the tester gives it to the extension: in Chrome a press opens
    /// a tab, and the tester should not take that for the extension's doing.
    BrowsersOwnUntilSet,
    /// The shortcuts of the extension a menu of the browser takes first.
    MenuTakes,
    MenusTake,
    /// The program's sentences that name a shortcut of the program, or a
    /// remedy only the program has, said the browser's way.
    Unhandled,
    NoPack,
    CounterKept,
    ReportFailed,
    CopyFailed,
    /// The pack the panel remembers is not offered any more: not in this
    /// version of the extension, nor in the folder imported now.
    PackGone,
    /// The pack the panel remembers is in the imported folder and does not
    /// load there.
    PackBroken,
    /// The empty query line of "Find a value" while the keyboard is
    /// elsewhere: Firefox opens its sidebar on the window and leaves the
    /// keyboard in the page, and one click on the window brings it over.
    ClickToType,
}

pub(super) fn pattern_browser_label(label: BrowserLabel) -> &'static str {
    said!(match label {
        BrowserLabel::ReplaceField => "Replace the field",
        BrowserLabel::Replaced => "field replaced",
        BrowserLabel::ReplaceFieldAction => {
            "Type each value in place of everything the field holds"
        }
        BrowserLabel::InsertAtCursorAction => {
            "Type each value where the cursor is, keeping what the field holds"
        }
        BrowserLabel::KeptIdentical => "kept whole",
        BrowserLabel::KeptCutAtLimit => "cut at its limit",
        BrowserLabel::KeptSameAfterNfc => "normalized to NFC",
        BrowserLabel::KeptSameAfterNfkc => "folded by NFKC",
        BrowserLabel::KeptWhiteSpaceAtEnds => "trimmed",
        BrowserLabel::KeptInvisible => "invisible characters removed",
        BrowserLabel::KeptLineBreaksAsSpaces => "line breaks as spaces",
        BrowserLabel::KeptEmpty => "emptied",
        BrowserLabel::KeptCut => "cut",
        BrowserLabel::KeptDifferent => "changed",
        BrowserLabel::Unread => "not read",
        BrowserLabel::UnreadSentence => {
            "A password field is never read, so what it kept is not known."
        }
        BrowserLabel::NoAnswer => "no answer",
        BrowserLabel::NoAnswerSentence => {
            "The page gave no answer after this value was sent, so what the field kept is not known. The page may be busy with the value, be showing a message of its own, or be closed."
        }
        BrowserLabel::CutInsideCharacter => {
            "The cut falls inside a character: only part of it is in the field."
        }
        BrowserLabel::CutSplitsPair => {
            "The field holds the first half of a character's UTF-16 pair without the second."
        }
        BrowserLabel::Transformed => {
            "The page's style shows this field with text-transform: {transform}, so the letters on screen may differ from what it holds."
        }
        BrowserLabel::NotHeard => {
            "The page heard no input event, so its own code may not know the field changed."
        }
        BrowserLabel::SetNotTyped => {
            "A field of this kind takes no typing, so the value was set the way a page's own code sets it."
        }
        BrowserLabel::Declares => "The page declares: {list}",
        BrowserLabel::Fails => "The browser's own check fails: {checks}.",
        BrowserLabel::FailsSaying => {
            "The browser's own check fails: {checks}. It says: \"{message}\""
        }
        BrowserLabel::CheckValueMissing => "empty but required",
        BrowserLabel::CheckTypeMismatch => "not of the field's type",
        BrowserLabel::CheckPatternMismatch => "not matching the pattern",
        BrowserLabel::CheckTooLong => "too long",
        BrowserLabel::CheckTooShort => "too short",
        BrowserLabel::CheckRangeUnderflow => "below the minimum",
        BrowserLabel::CheckRangeOverflow => "above the maximum",
        BrowserLabel::CheckStepMismatch => "between two steps",
        BrowserLabel::CheckBadInput => "not readable as the field's kind",
        BrowserLabel::CheckCustomError => "refused by the page's own check",
        BrowserLabel::TypedInto => "into {field} on {page}",
        BrowserLabel::TypedIntoNoPage => "into {field}",
        BrowserLabel::KindText => "a text field",
        BrowserLabel::KindSearch => "a search field",
        BrowserLabel::KindEmail => "an email field",
        BrowserLabel::KindUrl => "a URL field",
        BrowserLabel::KindTel => "a phone number field",
        BrowserLabel::KindPassword => "a password field",
        BrowserLabel::KindNumber => "a number field",
        BrowserLabel::KindTextarea => "a text area",
        BrowserLabel::KindEditable => "an editable area",
        BrowserLabel::KindDate => "a date field",
        BrowserLabel::KindTime => "a time field",
        BrowserLabel::KindDateTimeLocal => "a date and time field",
        BrowserLabel::KindMonth => "a month field",
        BrowserLabel::KindWeek => "a week field",
        BrowserLabel::KindColor => "a color field",
        BrowserLabel::KindRange => "a slider",
        BrowserLabel::KindOther => "a field of type \"{kind}\"",
        BrowserLabel::KindUnknown => "a field",
        BrowserLabel::KindLabelled => "{field} \"{label}\"",
        BrowserLabel::PageInvalidSays => "The page marks the field invalid: {messages} ({when}).",
        BrowserLabel::PageInvalid => "The page marks the field invalid, with no message ({when}).",
        BrowserLabel::PageSays => {
            "The page says of the field, without marking it invalid: {messages} ({when})."
        }
        BrowserLabel::PageReadAsTyped => "read as the value went in",
        BrowserLabel::PageReadAfter => "read {time} after the value went in",
        BrowserLabel::NoValueYetUnset => {
            "Nothing sent yet. Set a shortcut for \"{action}\" on the browser's page of shortcuts, then put the cursor in any field and press it."
        }
        BrowserLabel::BrowsersOwnUntilSet => {
            "Until you do, {shortcut} is a shortcut of the browser itself and may open a new tab."
        }
        BrowserLabel::MenuTakes => {
            "{shortcuts} opens a menu of the browser, so it does nothing here. Set another shortcut in its place."
        }
        BrowserLabel::MenusTake => {
            "{shortcuts} open menus of the browser, so they do nothing here. Set other shortcuts in their place."
        }
        BrowserLabel::Unhandled => "\"{action}\" does nothing in the extension yet.",
        BrowserLabel::NoPack => "No pack is chosen, so there is nothing to type.",
        BrowserLabel::CounterKept => "New field - the counter is still at {done}/{total}.",
        BrowserLabel::ReportFailed => "The report block was not copied: {detail}.",
        BrowserLabel::CopyFailed => "The value was not copied: {detail}.",
        BrowserLabel::PackGone => {
            "The pack \"{id}\" is not offered any more, so the first pack is in use."
        }
        BrowserLabel::PackBroken => {
            "Your pack \"{id}\" does not load, so another pack is in use. The pack folder window of \"Find a value\" says why."
        }
        BrowserLabel::ClickToType => "Click here to type",
    })
}

/// A word of the panel that carries no value, ready to show.
///
/// Like the palette's [`super::label`], a caller can ask for one that HAS
/// placeholders, and the test at the bottom of this file refuses exactly
/// that: a pattern with a brace has a typed function below.
#[must_use]
pub fn browser_label(label: BrowserLabel) -> &'static str {
    pattern_browser_label(label)
}

/// Why nothing was typed: what the extension found where the tester pressed.
/// Read from the words of the extension's scripts, which find the field and
/// run the press.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldRefusal {
    /// Nothing that takes typing holds the focus of the page.
    NoField,
    /// The focus is on a field that takes no typed text: a checkbox, a button,
    /// a list. `kind` is the page's own word for it.
    NotText {
        kind: String,
    },
    Disabled,
    ReadOnly,
    /// The field is in a frame of another origin, which a press does not let
    /// the extension into. `origin` is the frame's origin, never its address.
    OtherOriginFrame {
        origin: String,
    },
    /// The browser keeps every extension out of the page: its own pages, the
    /// store of extensions.
    NoAccess,
    /// A click in the panel on a page where no shortcut of the extension was
    /// pressed, which gives the extension no way in (measured 2026-12-02).
    NotGranted,
    /// The extension's module did not start on the page, in the browser's
    /// words.
    Module {
        detail: String,
    },
    /// The browser named no tab for the shortcut.
    NoTab,
    /// The page gave no answer before anything was typed: it is busy, or it
    /// shows a message that holds it.
    PageSilent,
}

fn pattern_field_refusal(refusal: &FieldRefusal) -> &'static str {
    said!(match refusal {
        FieldRefusal::NoField => {
            "Nothing that takes typing has the focus on this page, so nothing was typed. Click into a field and press the shortcut again."
        }
        FieldRefusal::NotText { .. } => {
            "The focus is on a field of type \"{kind}\", which takes no typing, so nothing was typed."
        }
        FieldRefusal::Disabled => "The field is disabled, so nothing was typed.",
        FieldRefusal::ReadOnly => "The field is read-only, so nothing was typed.",
        FieldRefusal::OtherOriginFrame { .. } => {
            "The field is in a frame from {origin}, which the extension may not enter, so nothing was typed."
        }
        FieldRefusal::NoAccess => {
            "The browser keeps extensions out of this page, so nothing was typed."
        }
        FieldRefusal::NotGranted => {
            "The panel can type only on a page where you pressed one of the extension's shortcuts first."
        }
        FieldRefusal::Module { .. } => {
            "The extension could not start its module on this page: {detail}. Nothing was typed."
        }
        FieldRefusal::NoTab => "The browser named no tab for the shortcut, so nothing was typed.",
        FieldRefusal::PageSilent => {
            "The page is not answering, so nothing was typed. It may still be loading, be busy with the last value, or be showing a message of its own. Press the shortcut again once the page responds."
        }
    })
}

/// How much of a page's text a sentence repeats: a kind, an origin, the
/// browser's error. Longer than any met, and short enough that a page cannot
/// push the panel's line off the screen with one.
const PAGE_TEXT_SHOWN: usize = 120;

/// Why nothing was typed, ready to show.
#[must_use]
pub fn field_refusal(refusal: &FieldRefusal) -> String {
    let pattern = pattern_field_refusal(refusal);
    match refusal {
        FieldRefusal::NotText { kind } => fill(pattern, &[("kind", &page_text(kind))]),
        FieldRefusal::OtherOriginFrame { origin } => {
            fill(pattern, &[("origin", &page_text(origin))])
        }
        FieldRefusal::Module { detail } => fill(pattern, &[("detail", &page_text(detail))]),
        FieldRefusal::NoField
        | FieldRefusal::Disabled
        | FieldRefusal::ReadOnly
        | FieldRefusal::NoAccess
        | FieldRefusal::NotGranted
        | FieldRefusal::NoTab
        | FieldRefusal::PageSilent => pattern.to_owned(),
    }
}

/// A text the page or the browser wrote, as the panel repeats it: escaped and
/// cut like the prose of a pack, because it is somebody else's text too.
#[must_use]
pub fn page_text(text: &str) -> String {
    nkb_core::text::shown_prose(text, PAGE_TEXT_SHOWN)
}

fn pattern_kept(kept: &Kept) -> &'static str {
    said!(match kept {
        Kept::Identical => "The field holds the value as it was typed.",
        Kept::CutAtLimit(_) => {
            "The field kept {kept} of {sent} UTF-16 units: its limit cut the value."
        }
        Kept::SameAfterNfc => {
            "The field holds the value in another Unicode form: the same characters after NFC, written with other code points."
        }
        Kept::SameAfterNfkc => {
            "The field holds a folded form of the value: the same only after NFKC, with plain characters in place of compatibility ones."
        }
        Kept::WhiteSpaceAtEnds => {
            "The field holds the value without some of the white space at its start or end."
        }
        Kept::Invisible => {
            "The field holds the value without some of the characters that cannot be seen."
        }
        Kept::LineBreaksAsSpaces => {
            "The field holds the value on one line: its line breaks became spaces."
        }
        Kept::Empty => "The field holds nothing: the value did not stay in it.",
        Kept::Cut(_) => {
            "The field kept {kept} of {sent} UTF-16 units, and no limit the page declares says why."
        }
        Kept::Different => "The field holds something other than the value.",
    })
}

/// What the field kept, in one sentence.
#[must_use]
pub fn kept_sentence(kept: &Kept) -> String {
    let pattern = pattern_kept(kept);
    match kept {
        Kept::CutAtLimit(cut) | Kept::Cut(cut) => fill(
            pattern,
            &[
                ("kept", &cut.kept.utf16_units.to_string()),
                ("sent", &cut.sent.utf16_units.to_string()),
            ],
        ),
        _ => pattern.to_owned(),
    }
}

/// The pill of what the field kept, and whether it is a risk. Only a value
/// kept whole is not.
#[must_use]
pub fn kept_pill(kept: &Kept) -> (&'static str, bool) {
    let label = match kept {
        Kept::Identical => return (browser_label(BrowserLabel::KeptIdentical), false),
        Kept::CutAtLimit(_) => BrowserLabel::KeptCutAtLimit,
        Kept::SameAfterNfc => BrowserLabel::KeptSameAfterNfc,
        Kept::SameAfterNfkc => BrowserLabel::KeptSameAfterNfkc,
        Kept::WhiteSpaceAtEnds => BrowserLabel::KeptWhiteSpaceAtEnds,
        Kept::Invisible => BrowserLabel::KeptInvisible,
        Kept::LineBreaksAsSpaces => BrowserLabel::KeptLineBreaksAsSpaces,
        Kept::Empty => BrowserLabel::KeptEmpty,
        Kept::Cut(_) => BrowserLabel::KeptCut,
        Kept::Different => BrowserLabel::KeptDifferent,
    };
    (browser_label(label), true)
}

/// The notes a cut earns besides its sentence: a character broken in two, and
/// half of a pair kept without the other half.
#[must_use]
pub fn cut_notes(cut: &Cut) -> Vec<&'static str> {
    let mut notes = Vec::new();
    if cut.inside_grapheme {
        notes.push(browser_label(BrowserLabel::CutInsideCharacter));
    }
    if cut.splits_pair {
        notes.push(browser_label(BrowserLabel::CutSplitsPair));
    }
    notes
}

/// The note of a page whose style shows the field's letters otherwise than
/// it holds them, from the `text-transform` the page gives it. `None` for
/// `none`, and for nothing read.
#[must_use]
pub fn transformed(transform: &str) -> Option<String> {
    (!transform.is_empty() && transform != "none").then(|| {
        fill(
            pattern_browser_label(BrowserLabel::Transformed),
            &[("transform", &page_text(transform))],
        )
    })
}

/// What the page declares about the field, as one note: `The page declares:
/// maxlength 50, required`. `items` are the declarations, each already
/// written as the page's attribute and its value.
#[must_use]
pub fn declares(items: &[String]) -> String {
    fill(
        pattern_browser_label(BrowserLabel::Declares),
        &[("list", &items.join(", "))],
    )
}

/// A field as the panel names it, from its kind: `an email field`.
///
/// `kind` is the word the extension's script gives: the `type` of an `input`,
/// `textarea`, or `editable` for an element a page made editable.
#[must_use]
pub fn field_kind(kind: &str) -> String {
    let label = match kind {
        "text" => BrowserLabel::KindText,
        "search" => BrowserLabel::KindSearch,
        "email" => BrowserLabel::KindEmail,
        "url" => BrowserLabel::KindUrl,
        "tel" => BrowserLabel::KindTel,
        "password" => BrowserLabel::KindPassword,
        "number" => BrowserLabel::KindNumber,
        "textarea" => BrowserLabel::KindTextarea,
        "editable" => BrowserLabel::KindEditable,
        "date" => BrowserLabel::KindDate,
        "time" => BrowserLabel::KindTime,
        "datetime-local" => BrowserLabel::KindDateTimeLocal,
        "month" => BrowserLabel::KindMonth,
        "week" => BrowserLabel::KindWeek,
        "color" => BrowserLabel::KindColor,
        "range" => BrowserLabel::KindRange,
        "" => BrowserLabel::KindUnknown,
        other => {
            return fill(
                pattern_browser_label(BrowserLabel::KindOther),
                &[("kind", &page_text(other))],
            );
        }
    };
    browser_label(label).to_owned()
}

/// Where the value that went out last was typed: `into an email field
/// "Email" on shop.example/checkout`. `label` is the field's label as the page
/// gives it, empty where it gives none. `page` is the origin and the path of
/// the page, with nothing after the path, and empty where the browser gave
/// none.
#[must_use]
pub fn typed_into(kind: &str, label: &str, page: &str) -> String {
    let field = if label.is_empty() {
        field_kind(kind)
    } else {
        fill(
            pattern_browser_label(BrowserLabel::KindLabelled),
            &[("field", &field_kind(kind)), ("label", &page_text(label))],
        )
    };
    if page.is_empty() {
        fill(
            pattern_browser_label(BrowserLabel::TypedIntoNoPage),
            &[("field", &field)],
        )
    } else {
        fill(
            pattern_browser_label(BrowserLabel::TypedInto),
            &[("field", &field), ("page", &page_text(page))],
        )
    }
}

/// The pack the panel remembered is not offered, or - `broken` - is in the
/// imported folder and does not load there.
#[must_use]
pub fn pack_gone(id: &str, broken: bool) -> String {
    fill(
        pattern_browser_label(if broken {
            BrowserLabel::PackBroken
        } else {
            BrowserLabel::PackGone
        }),
        &[("id", &page_text(id))],
    )
}

/// What the panel says about one of the program's messages.
///
/// The program's sentence where it is true in a browser, and the browser's
/// own where the program's names a shortcut of the program or a remedy only
/// the program has: the panel never names the program's chords, which are
/// not the browser's.
#[must_use]
pub fn said(message: &Message) -> String {
    let own = |label| pattern_browser_label(label);
    match message {
        Message::Unhandled { action } => fill(
            own(BrowserLabel::Unhandled),
            &[("action", action_name(*action))],
        ),
        Message::NoPack => own(BrowserLabel::NoPack).to_owned(),
        Message::CounterKept { done, total } => fill(
            own(BrowserLabel::CounterKept),
            &[("done", &done.to_string()), ("total", &total.to_string())],
        ),
        Message::ReportFailed { detail, .. } | Message::ClipboardFailed { detail } => {
            report_not_copied(detail)
        }
        Message::CopyFailed { detail, .. } => value_not_copied(detail),
        // Every other sentence names no shortcut of the program, so the
        // table it is read against does not matter.
        other => super::message(other, &Bindings::defaults(Convention::Windows)),
    }
}

/// The browser did not take the report block, in its own words.
#[must_use]
pub fn report_not_copied(detail: &str) -> String {
    fill(
        pattern_browser_label(BrowserLabel::ReportFailed),
        &[("detail", &failure(detail))],
    )
}

/// The browser did not take a value a Copy button of the panel copies.
#[must_use]
pub fn value_not_copied(detail: &str) -> String {
    fill(
        pattern_browser_label(BrowserLabel::CopyFailed),
        &[("detail", &failure(detail))],
    )
}

/// The browser's words for a failure, as a sentence of the panel repeats
/// them: the browser ends them with a period, and the sentence has its own.
fn failure(detail: &str) -> String {
    page_text(detail.trim_end_matches('.'))
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use nkb_app::advance_sequence::ValueSource;
    use nkb_core::hotkeys::HotkeyAction;
    use nkb_core::inspect::items_of_utf16;

    /// Every sentence built from a pattern with a placeholder, filled.
    fn filled() -> Vec<String> {
        let mut all = vec![
            declares(&["maxlength 50".to_owned()]),
            fails(&[Check::TooLong], "").unwrap_or_default(),
            fails(&[Check::TooLong], "Too long.").unwrap_or_default(),
            field_kind("checkbox"),
            typed_into("email", "", "a.example/form"),
            typed_into("email", "", ""),
            typed_into("email", "Email", "a.example/form"),
            transformed("uppercase").unwrap_or_default(),
            next_heading(1, 2, Some("Alt+Shift+N")),
            next_heading(1, 2, None),
            next_end_heading(2, Some("Alt+Shift+N")),
            next_end_heading(2, None),
            previous_line(1, "Alt+Shift+P"),
            repeat_line(1, "Alt+Shift+R"),
            no_value_yet(Some("Alt+Shift+N"), None),
            no_value_yet(None, None),
            no_value_yet(None, Some("Alt+Shift+N")),
            menus_taken(&["Alt+Shift+N".to_owned()]),
            menus_taken(&["Alt+Shift+N".to_owned(), "Alt+Shift+Z".to_owned()]),
            pack_gone("gone", false),
            pack_gone("gone", true),
            kept_sentence(&cut("abc", "ab", Some(2))),
            kept_sentence(&cut("abc", "ab", None)),
        ];
        for (invalid, error, after) in [
            (Invalid::Yes, "Too short", Some(500)),
            (Invalid::Yes, "", None),
            (Invalid::No, "Too short", None),
        ] {
            all.extend(page_note(&PageSaid {
                invalid,
                error: error.to_owned(),
                described: String::new(),
                after,
            }));
        }
        for refusal in [
            FieldRefusal::NoField,
            FieldRefusal::NotText {
                kind: "checkbox".to_owned(),
            },
            FieldRefusal::Disabled,
            FieldRefusal::ReadOnly,
            FieldRefusal::OtherOriginFrame {
                origin: "https://pay.example".to_owned(),
            },
            FieldRefusal::NoAccess,
            FieldRefusal::NotGranted,
            FieldRefusal::Module {
                detail: "blocked".to_owned(),
            },
            FieldRefusal::NoTab,
            FieldRefusal::PageSilent,
        ] {
            all.push(field_refusal(&refusal));
        }
        for message in [
            Message::NoPack,
            Message::CounterKept { done: 2, total: 9 },
            Message::Unhandled {
                action: HotkeyAction::MarkOk,
            },
            Message::ReportFailed {
                detail: "no focus".to_owned(),
                source: ValueSource::Pack("whitespace".to_owned()),
            },
            Message::CopyFailed {
                detail: "no focus".to_owned(),
                source: ValueSource::Pack("whitespace".to_owned()),
            },
        ] {
            all.push(said(&message));
        }
        all
    }

    #[test]
    fn no_sentence_leaves_a_placeholder_behind() {
        for sentence in filled() {
            assert!(
                !sentence.contains('{') && !sentence.contains('}'),
                "{sentence}"
            );
        }
    }

    fn cut(sent: &str, kept: &str, limit: Option<usize>) -> Kept {
        let units = |text: &str| text.encode_utf16().collect::<Vec<u16>>();
        nkb_core::kept::kept(
            &items_of_utf16(&units(sent)),
            &items_of_utf16(&units(kept)),
            limit,
        )
    }

    #[test]
    fn a_cut_says_how_much_the_field_kept_and_only_a_whole_value_is_not_a_risk() {
        let at_limit = cut("Kowalski ", "Kowalski", Some(8));
        assert_eq!(
            kept_sentence(&at_limit),
            "The field kept 8 of 9 UTF-16 units: its limit cut the value."
        );
        assert_eq!(kept_pill(&at_limit), ("cut at its limit", true));
        assert_eq!(kept_pill(&Kept::Identical), ("kept whole", false));
        let unexplained = cut("abcdef", "abc", None);
        assert!(kept_sentence(&unexplained).contains("no limit the page declares"));
    }

    #[test]
    fn half_a_pair_and_half_a_character_are_both_said() {
        let units: Vec<u16> = "ab\u{1F600}".encode_utf16().collect();
        let kept = nkb_core::kept::kept(
            &items_of_utf16(&units),
            &items_of_utf16(&units[..3]),
            Some(3),
        );
        let Kept::CutAtLimit(cut) = kept else {
            panic!("{kept:?}");
        };
        assert_eq!(
            cut_notes(&cut),
            [
                browser_label(BrowserLabel::CutInsideCharacter),
                browser_label(BrowserLabel::CutSplitsPair)
            ]
        );
    }

    #[test]
    fn every_check_reads_back_from_the_browsers_name_and_is_said_in_order() {
        for check in Check::ALL {
            assert_eq!(Check::from_name(check.name()), Some(check));
        }
        assert_eq!(Check::from_name("valid"), None);
        assert_eq!(fails(&[], "anything"), None);
        assert_eq!(
            fails(&[Check::TooLong, Check::PatternMismatch], "").as_deref(),
            Some("The browser's own check fails: too long, not matching the pattern.")
        );
        assert_eq!(
            fails(&[Check::ValueMissing], "Fill in this field.").as_deref(),
            Some(
                "The browser's own check fails: empty but required. It says: \"Fill in this field.\""
            )
        );
    }

    #[test]
    fn a_page_s_text_is_escaped_and_cut_before_the_panel_repeats_it() {
        // A line break in a page's word would start a line of its own in the
        // panel, and a page can make any word as long as it likes.
        assert_eq!(field_kind("x\ny"), "a field of type \"x\\u000Ay\"");
        let long = "a".repeat(500);
        let refused = field_refusal(&FieldRefusal::OtherOriginFrame { origin: long });
        assert!(refused.contains('\u{2026}'), "{refused}");
        assert!(refused.chars().count() < 300, "{refused}");
    }

    #[test]
    fn where_the_value_went_names_the_field_and_the_page() {
        assert_eq!(
            typed_into("email", "", "shop.example/checkout"),
            "into an email field on shop.example/checkout"
        );
        assert_eq!(
            typed_into("email", "Email\naddress", "shop.example/checkout"),
            "into an email field \"Email\\u000Aaddress\" on shop.example/checkout",
            "the label is the page's text, escaped"
        );
        assert_eq!(typed_into("textarea", "", ""), "into a text area");
    }

    #[test]
    fn a_style_that_changes_no_letter_says_nothing() {
        assert_eq!(transformed("none"), None);
        assert_eq!(transformed(""), None);
        assert_eq!(
            transformed("uppercase").as_deref(),
            Some(
                "The page's style shows this field with text-transform: uppercase, so the letters on screen may differ from what it holds."
            )
        );
    }

    #[test]
    fn the_band_of_the_next_value_names_the_browser_s_shortcut_or_none() {
        assert_eq!(
            next_heading(4, 12, Some("Alt+Shift+N")),
            "Alt+Shift+N types: value 4 of 12"
        );
        assert_eq!(next_heading(4, 12, None), "Next to type: value 4 of 12");
        assert_eq!(
            next_end_heading(12, Some("Alt+Shift+N")),
            "Alt+Shift+N: end of pack (12/12)"
        );
        assert_eq!(
            previous_line(3, "Alt+Shift+P"),
            "Alt+Shift+P goes back and types value 3"
        );
        assert_eq!(
            repeat_line(3, "Alt+Shift+R"),
            "Alt+Shift+R types value 3 again"
        );
        assert!(no_value_yet(None, None).contains("\"Type the value shown\""));
        assert!(no_value_yet(None, None).ends_with("press it."));
        assert!(no_value_yet(None, Some("Alt+Shift+N")).ends_with("may open a new tab."));
        assert!(no_value_yet(Some("Alt+Shift+N"), None).ends_with("press Alt+Shift+N."));
        assert!(menus_taken(&["Alt+Shift+N".to_owned()]).starts_with("Alt+Shift+N opens a menu"));
    }

    #[test]
    fn the_panel_never_names_a_shortcut_of_the_program() {
        let program = Bindings::defaults(Convention::Windows);
        for message in [
            Message::NoPack,
            Message::CounterKept { done: 2, total: 9 },
            Message::Unhandled {
                action: HotkeyAction::MarkOk,
            },
            Message::ReportFailed {
                detail: "no focus".to_owned(),
                source: ValueSource::Pack("whitespace".to_owned()),
            },
        ] {
            let sentence = said(&message);
            for (_, chord) in program.as_slice() {
                let chord = super::super::chord(*chord);
                assert!(!sentence.contains(&chord), "{sentence} names {chord}");
            }
        }
        assert_eq!(
            said(&Message::EndOfPack { total: 34 }),
            "End of pack (34/34). Press again to start over."
        );
        assert_eq!(
            said(&Message::PressedWhileBusy {
                action: HotkeyAction::NextValue
            }),
            super::super::message(
                &Message::PressedWhileBusy {
                    action: HotkeyAction::NextValue
                },
                &program
            )
        );
    }
}
