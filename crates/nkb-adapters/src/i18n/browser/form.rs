//! The words of "Check the form" in the extension's panel (`D221`): one test
//! value into every field of the form the tester is in, and what each kept.
//!
//! The sentences about one field are those of a press (`browser.rs`,
//! `page.rs`): a field answers the same way whether one value went out or
//! twenty. Here is what only a whole form has - which fields were left as they
//! were, how far the check came, and putting back what the fields held.
//!
//! A number stands after a colon, never before a noun, so one field and seven
//! read as well in every language the panel may speak (`OBS-120`).

use super::page_text;
use crate::i18n::fill;
use crate::language::said;

/// The fixed words of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormLabel {
    /// The window's heading, the button of the panel that opens it, and its
    /// main action.
    Title,
    /// The line of the panel beside that button, and what the button does, for
    /// its tooltip.
    Offer,
    OpenAction,
    /// What the check does, before the first one.
    Lead,
    /// What it holds back, and what it cannot.
    Sending,
    /// Where the old contents of the fields stay.
    Memory,
    CheckAction,
    Next,
    NextAction,
    Again,
    AgainAction,
    PutBack,
    PutBackAction,
    CopyAction,
    CloseAction,
    /// What the window says until the page answers a click.
    Starting,
    PuttingBack,
    /// The heading of the list of fields.
    Fields,
    /// The focus was in no form.
    WholePage,
    /// The page has no field the check types into.
    NoFields,
    /// A field the page did not name.
    Unnamed,
    /// The pill and the sentence of a field that was gone before its turn.
    Gone,
    GoneSentence,
    /// The pill of a field whose turn is still to come, and the sentence of
    /// one whose turn never came.
    Waiting,
    NotReached,
    /// The pills of a field the browser's own checks reject and of one the
    /// page marks invalid.
    Rejected,
    Marked,
    /// A field that held something else when it was read again at the end.
    ChangedLater,
    /// The check did not come to its end, and why.
    StoppedSilent,
    StoppedLeft,
    StoppedClosed,
    /// Putting back found nothing to put back.
    NothingToPutBack,
    /// Password fields are never read, so never put back.
    PasswordsStay,
}

fn pattern_form_label(label: FormLabel) -> &'static str {
    said!(match label {
        FormLabel::Title => "Check the form",
        FormLabel::Offer => "Every field of a form at once",
        FormLabel::OpenAction => {
            "Open the window that types a test value into every field of a form and lists what each one kept"
        }
        FormLabel::Lead => {
            "Types one test value into every field of the form you are in, leaves each field again, and lists what it kept."
        }
        FormLabel::Sending => {
            "The form is not submitted: submitting is blocked while the check runs. A page that sends data with code of its own cannot be blocked."
        }
        FormLabel::Memory => {
            "What the fields held before stays in the open page, and nowhere else, until you put it back or leave the page."
        }
        FormLabel::CheckAction => "Type a test value into every field of the form",
        FormLabel::Next => "Next values",
        FormLabel::NextAction => "Check the form again with the next values for each field",
        FormLabel::Again => "Same values",
        FormLabel::AgainAction => {
            "Check the form again with the same values, for example after a fix"
        }
        FormLabel::PutBack => "Put back",
        FormLabel::PutBackAction => "Put back what the fields held before the check",
        FormLabel::CopyAction => "Copy what each field kept, as text for a ticket",
        FormLabel::CloseAction => "Close this window. What the fields hold stays as it is.",
        FormLabel::Starting => "Looking for the fields of the form",
        FormLabel::PuttingBack => "Putting back what the fields held",
        FormLabel::Fields => "Fields",
        FormLabel::WholePage => {
            "You were in no form, so the check took every text field in sight on the page."
        }
        FormLabel::NoFields => {
            "Nothing was typed: no field here takes a test value. The check types into fields you can see, that are not read-only and not disabled."
        }
        FormLabel::Unnamed => "Field without a label",
        FormLabel::Gone => "not typed",
        FormLabel::GoneSentence => {
            "The page took this field away, hid it or switched it off before its turn, so nothing was typed into it."
        }
        FormLabel::Waiting => "waiting",
        FormLabel::NotReached => {
            "The check stopped before this field, so nothing was typed into it."
        }
        FormLabel::Rejected => "browser rejects",
        FormLabel::Marked => "page marks invalid",
        FormLabel::ChangedLater => {
            "The page changed it later: right after the value went in, the field held something else."
        }
        FormLabel::StoppedSilent => {
            "The check stopped: the page gave no answer after a value. It may be busy with the value or be showing a message of its own."
        }
        FormLabel::StoppedLeft => {
            "The check stopped: the page was reloaded, closed or went to another address."
        }
        FormLabel::StoppedClosed => {
            "The check stopped: the browser ended the extension's work before the last field."
        }
        FormLabel::NothingToPutBack => {
            "There is nothing to put back. The page may have been reloaded since the check, or the old contents are back already."
        }
        FormLabel::PasswordsStay => {
            "Password fields cannot be put back: the extension never reads what they held."
        }
    })
}

/// A fixed word of the window.
#[must_use]
pub fn form_label(label: FormLabel) -> &'static str {
    pattern_form_label(label)
}

/// Why a field of the form is left as it is, by the word the extension's
/// script gives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LeftAlone {
    /// A list, a box to tick, a button of a group.
    Picked,
    File,
    /// A colour, a slider, a month or a week, or a kind no value is written
    /// for.
    NoValue,
    Disabled,
    ReadOnly,
    Hidden,
    /// A frame of another site, whose fields nobody counted.
    Frame,
    /// An editor that holds text, whose look typing would not bring back.
    Editor,
    /// Past the most fields one check types into.
    More,
}

impl LeftAlone {
    pub const ALL: [Self; 9] = [
        Self::Picked,
        Self::File,
        Self::NoValue,
        Self::Disabled,
        Self::ReadOnly,
        Self::Hidden,
        Self::Frame,
        Self::Editor,
        Self::More,
    ];

    /// The word the script and the kept text have for it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Picked => "picked",
            Self::File => "file",
            Self::NoValue => "no-value",
            Self::Disabled => "disabled",
            Self::ReadOnly => "read-only",
            Self::Hidden => "hidden",
            Self::Frame => "frame",
            Self::Editor => "editor",
            Self::More => "more",
        }
    }

    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|why| why.word() == word)
    }
}

fn pattern_left_alone(why: LeftAlone) -> &'static str {
    said!(match why {
        LeftAlone::Picked => "lists, tick boxes and options: {count}",
        LeftAlone::File => "file fields: {count}",
        LeftAlone::NoValue => "colour, slider, month or week: {count}",
        LeftAlone::Disabled => "disabled: {count}",
        LeftAlone::ReadOnly => "read-only: {count}",
        LeftAlone::Hidden => "not visible: {count}",
        LeftAlone::Frame => "frames from another site: {count}",
        LeftAlone::Editor => "editors: {count}",
        LeftAlone::More => "over the limit of one check: {count}",
    })
}

/// What the fields of a checked form are counted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormCount {
    Whole,
    Cut,
    Emptied,
    Changed,
    Silent,
    Gone,
    Unread,
    /// One of the browser's own checks fails on what the field holds.
    Rejected,
    /// The page marks the field invalid.
    Marked,
}

fn pattern_form_count(what: FormCount) -> &'static str {
    said!(match what {
        FormCount::Whole => "kept whole: {count}",
        FormCount::Cut => "cut: {count}",
        FormCount::Emptied => "emptied: {count}",
        FormCount::Changed => "changed: {count}",
        FormCount::Silent => "no answer: {count}",
        FormCount::Gone => "not typed: {count}",
        FormCount::Unread => "not read: {count}",
        FormCount::Rejected => "browser rejects: {count}",
        FormCount::Marked => "page marks invalid: {count}",
    })
}

/// How many fields came to `what`.
#[must_use]
pub fn form_count(what: FormCount, count: usize) -> String {
    with_count(pattern_form_count(what), count)
}

/// The patterns with something in them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FormPattern {
    Progress,
    Done,
    Left,
    PutBack,
    PutBackChanged,
    PutBackGone,
    Sent,
}

fn pattern_form(pattern: FormPattern) -> &'static str {
    said!(match pattern {
        FormPattern::Progress => "Checking field {at} of {total}",
        FormPattern::Done => "Fields checked: {count}",
        FormPattern::Left => "Left as they were - {what}.",
        FormPattern::PutBack => "Put back: {count}.",
        FormPattern::PutBackChanged => "Changed by the page as it went back: {count}.",
        FormPattern::PutBackGone => "No longer on the page: {count}.",
        FormPattern::Sent => "Times the page tried to submit the form, blocked: {count}.",
    })
}

fn with_count(pattern: &str, count: usize) -> String {
    fill(pattern, &[("count", &count.to_string())])
}

/// How far the check is: it types into the field `at` of `total`.
#[must_use]
pub fn form_progress(at: usize, total: usize) -> String {
    fill(
        pattern_form(FormPattern::Progress),
        &[("at", &at.to_string()), ("total", &total.to_string())],
    )
}

/// How many fields a value went into.
#[must_use]
pub fn form_done(count: usize) -> String {
    with_count(pattern_form(FormPattern::Done), count)
}

/// Which fields were left as they were, or nothing where none was.
#[must_use]
pub fn form_left(left: &[(LeftAlone, usize)]) -> Option<String> {
    let what: Vec<String> = left
        .iter()
        .map(|(why, count)| with_count(pattern_left_alone(*why), *count))
        .collect();
    (!what.is_empty()).then(|| {
        fill(
            pattern_form(FormPattern::Left),
            &[("what", &what.join(" · "))],
        )
    })
}

/// How often the page tried to submit the form while it was blocked, or
/// nothing where it did not.
#[must_use]
pub fn form_sent(count: usize) -> Option<String> {
    (count > 0).then(|| with_count(pattern_form(FormPattern::Sent), count))
}

/// What putting back came to: how many fields hold what they held, how many
/// something else, how many are gone, and whether password fields are among
/// those checked.
#[must_use]
pub fn form_put_back(back: usize, changed: usize, gone: usize, passwords: bool) -> String {
    let mut said = vec![if back + changed + gone == 0 {
        pattern_form_label(FormLabel::NothingToPutBack).to_owned()
    } else {
        with_count(pattern_form(FormPattern::PutBack), back)
    }];
    for (pattern, count) in [
        (FormPattern::PutBackChanged, changed),
        (FormPattern::PutBackGone, gone),
    ] {
        if count > 0 {
            said.push(with_count(pattern_form(pattern), count));
        }
    }
    if passwords {
        said.push(pattern_form_label(FormLabel::PasswordsStay).to_owned());
    }
    said.join(" ")
}

/// Why a check did not start, or nothing was put back or copied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormRefusal {
    /// No shortcut of the extension was pressed on the page, which is what
    /// lets it in. With the shortcut that types nothing, where it has a key.
    NotGranted { shortcut: Option<String> },
    /// The browser keeps every extension out of the page.
    NoAccess,
    /// The browser names no page in front.
    NoPage,
    /// The page did not start the extension's module, in the browser's words.
    Module { detail: String },
    /// The page gave no answer before anything was typed.
    PageSilent,
    /// The page gave no answer to putting back.
    BackSilent,
    /// The browser did not take the text for the clipboard, in its words.
    NotCopied { detail: String },
    /// The browser ended the extension's work before it answered the panel.
    Unanswered,
}

fn pattern_form_refusal(refusal: &FormRefusal) -> &'static str {
    said!(match refusal {
        FormRefusal::NotGranted { shortcut: Some(_) } => {
            "The browser lets the extension into a page only after one of its shortcuts was pressed there. Click into the form and press {shortcut}. The check starts with that press."
        }
        FormRefusal::NotGranted { shortcut: None } => {
            "The browser lets the extension into a page only after one of its shortcuts was pressed there. Click into the form, press any of them, and check the form then."
        }
        FormRefusal::NoAccess => {
            "The browser keeps extensions out of this page, so nothing was typed."
        }
        FormRefusal::NoPage => "The browser named no page to check, so nothing was typed.",
        FormRefusal::Module { .. } => {
            "The extension could not start its module on this page: {detail}. Nothing was typed."
        }
        FormRefusal::PageSilent => {
            "The page is not answering, so nothing was typed. It may still be loading or be showing a message of its own. Check the form again once the page responds."
        }
        FormRefusal::BackSilent => {
            "The page is not answering, so the fields may hold the test values still. Look at the page: it may be showing a message of its own."
        }
        FormRefusal::NotCopied { .. } => "The browser did not copy the text: {detail}.",
        FormRefusal::Unanswered => {
            "The browser ended the extension's work before it was done, so this list may not hold all that was typed. Look at the fields on the page, then try again."
        }
    })
}

/// A refusal, as the window says it. The browser's words are escaped and cut
/// ([`page_text`]).
#[must_use]
pub fn form_refusal(refusal: &FormRefusal) -> String {
    let pattern = pattern_form_refusal(refusal);
    match refusal {
        FormRefusal::NotGranted {
            shortcut: Some(shortcut),
        } => fill(pattern, &[("shortcut", shortcut)]),
        FormRefusal::Module { detail } | FormRefusal::NotCopied { detail } => {
            fill(pattern, &[("detail", &page_text(detail))])
        }
        FormRefusal::NotGranted { shortcut: None }
        | FormRefusal::NoAccess
        | FormRefusal::NoPage
        | FormRefusal::PageSilent
        | FormRefusal::BackSilent
        | FormRefusal::Unanswered => pattern.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_reason_reads_back_from_its_word_and_none_from_another() {
        for why in LeftAlone::ALL {
            assert_eq!(LeftAlone::from_word(why.word()), Some(why));
        }
        assert_eq!(LeftAlone::from_word("gone"), None);
        assert_eq!(LeftAlone::from_word(""), None);
    }

    #[test]
    fn the_fields_left_alone_are_counted_by_reason_and_not_mentioned_where_none_was() {
        assert_eq!(form_left(&[]), None);
        assert_eq!(
            form_left(&[(LeftAlone::Picked, 2), (LeftAlone::ReadOnly, 1)]).as_deref(),
            Some("Left as they were - lists, tick boxes and options: 2 · read-only: 1.")
        );
    }

    #[test]
    fn putting_back_names_what_it_could_not_put_back() {
        assert_eq!(form_put_back(3, 0, 0, false), "Put back: 3.");
        assert_eq!(
            form_put_back(3, 1, 2, false),
            "Put back: 3. Changed by the page as it went back: 1. No longer on the page: 2."
        );
        // Password fields alone, or a page reloaded since: both sentences are
        // true of either.
        let none = form_put_back(0, 0, 0, true);
        assert!(none.starts_with("There is nothing to put back."), "{none}");
        assert!(
            none.contains("Password fields cannot be put back"),
            "{none}"
        );
        let some = form_put_back(2, 0, 0, true);
        assert!(
            some.starts_with("Put back: 2. Password fields cannot"),
            "{some}"
        );
    }

    #[test]
    fn no_sentence_leaves_a_placeholder_behind() {
        let mut said = vec![
            form_progress(3, 9),
            form_done(9),
            form_put_back(1, 1, 1, true),
        ];
        let detail = "blocked\nby the page".to_owned();
        for refusal in [
            FormRefusal::NotGranted {
                shortcut: Some("Alt+Shift+L".to_owned()),
            },
            FormRefusal::NotGranted { shortcut: None },
            FormRefusal::NoAccess,
            FormRefusal::NoPage,
            FormRefusal::Module {
                detail: detail.clone(),
            },
            FormRefusal::PageSilent,
            FormRefusal::BackSilent,
            FormRefusal::NotCopied { detail },
            FormRefusal::Unanswered,
        ] {
            said.push(form_refusal(&refusal));
        }
        said.extend(form_left(&LeftAlone::ALL.map(|why| (why, 1))));
        said.extend(form_sent(1));
        assert_eq!(form_sent(0), None);
        said.push(form_count(FormCount::Marked, 2));
        for sentence in said {
            assert!(!sentence.contains(['{', '}', '\n']), "{sentence}");
        }
    }
}
