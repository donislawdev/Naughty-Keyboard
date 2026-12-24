//! The window "Check the form" as JSON for its view
//! (`extension/src/view/form.js`): one action, what the last check came to in a
//! line, and a row for every field.
//!
//! Every text is finished here. The sentences about a field are those of the
//! panel's band of the value that went out (`press::shown`), so a value reads
//! the same whether one press or a whole check typed it.

use nkb_adapters::i18n::browser::{
    FormCount, FormLabel, FormRefusal, form_count, form_done, form_label, form_left, form_progress,
    form_put_back, form_refusal, form_sent, page_text,
};
use nkb_adapters::i18n::{PaletteLabel, label};
use nkb_adapters::json::{Object, array};
use nkb_core::hotkeys::HotkeyAction;

use super::{Back, Check, Outcome, Row, Stage};
use crate::model::{Button, KeptShown, Pill, Said, Tone};
use crate::view::Shortcuts;

/// The window on the check `check`. `copy` is what came of the last Copy: an
/// empty text for a moment after the browser took it, and the browser's words
/// where it did not.
pub fn model(check: &Check, shortcuts: &Shortcuts, copy: Option<&str>) -> String {
    let started = check.stage != Stage::NotStarted;
    let running = check.stage == Stage::Running;
    let lead: Vec<String> = if started {
        Vec::new()
    } else {
        [FormLabel::Lead, FormLabel::Sending, FormLabel::Memory]
            .map(|label| form_label(label).to_owned())
            .to_vec()
    };
    let mut said = said(check, shortcuts);
    if let Some(detail) = copy.filter(|detail| !detail.is_empty()) {
        let detail = detail.to_owned();
        said.insert(0, risk(form_refusal(&FormRefusal::NotCopied { detail })));
    }
    Object::new()
        .text("heading", form_label(FormLabel::Title))
        .raw(
            "close",
            &Button::new(
                form_label(FormLabel::Close),
                "close",
                form_label(FormLabel::CloseAction),
            )
            .json(),
        )
        .raw("lead", &nkb_adapters::json::texts(&lead))
        .raw("buttons", &array(buttons(check).iter().map(Button::json)))
        .text("page", &page_text(&check.page))
        .flag("running", running)
        .text("live", &live(check))
        .raw("counts", &array(counts(check).iter().map(Pill::json)))
        .raw("said", &array(said.iter().map(Said::json)))
        .text("fields", form_label(FormLabel::Fields))
        .or_null(
            "copy",
            copy_button(check, copy == Some("")).map(|copy| copy.json()),
        )
        .raw("rows", &array(check.rows.iter().map(row_json)))
        .close()
}

/// The actions, the one to take next first and marked.
fn buttons(check: &Check) -> Vec<Button> {
    let make = |label, does, action| Button::new(form_label(label), does, form_label(action));
    let mut buttons = match check.stage {
        Stage::NotStarted => vec![make(FormLabel::Title, "form-next", FormLabel::CheckAction)],
        _ => vec![
            make(FormLabel::Next, "form-next", FormLabel::NextAction),
            make(FormLabel::Again, "form-again", FormLabel::AgainAction),
            make(FormLabel::PutBack, "form-back", FormLabel::PutBackAction),
        ],
    };
    for button in &mut buttons {
        button.enabled = check.stage != Stage::Running
            && (button.does != "form-back" || (check.back.is_none() && check.typed() > 0));
    }
    buttons
}

/// The Copy of the whole check, once there is something to copy.
fn copy_button(check: &Check, copied: bool) -> Option<Button> {
    (check.typed() > 0 && check.stage != Stage::Running).then(|| {
        let mut copy = Button::new(
            label(PaletteLabel::Copy),
            "form-copy",
            form_label(FormLabel::CopyAction),
        );
        copy.done = copied.then(|| label(PaletteLabel::Copied).to_owned());
        copy
    })
}

/// The line that says how far the check is, which a screen reader hears as it
/// changes.
fn live(check: &Check) -> String {
    match check.stage {
        Stage::NotStarted => String::new(),
        Stage::Running => {
            let done = check.rows.len() - check.count(Outcome::Waiting);
            form_progress((done + 1).min(check.rows.len()), check.rows.len())
        }
        Stage::Done | Stage::Silent | Stage::Left | Stage::Closed => form_done(check.typed()),
    }
}

/// What the fields came to, each answer once and only where there is one.
fn counts(check: &Check) -> Vec<Pill> {
    let marks = |of: fn(&Row) -> bool| check.rows.iter().filter(|row| of(row)).count();
    [
        (FormCount::Whole, check.count(Outcome::Whole), Tone::Ok),
        (FormCount::Cut, check.count(Outcome::Cut), Tone::Risk),
        (
            FormCount::Emptied,
            check.count(Outcome::Emptied),
            Tone::Risk,
        ),
        (
            FormCount::Changed,
            check.count(Outcome::Changed),
            Tone::Risk,
        ),
        (FormCount::Silent, check.count(Outcome::Silent), Tone::Risk),
        (FormCount::Gone, check.count(Outcome::Gone), Tone::Plain),
        (FormCount::Unread, check.count(Outcome::Unread), Tone::Plain),
        (FormCount::Rejected, marks(|row| row.rejected), Tone::Plain),
        (FormCount::Marked, marks(|row| row.marked), Tone::Plain),
    ]
    .into_iter()
    .filter(|(_, count, _)| *count > 0)
    .map(|(what, count, tone)| Pill::new(&form_count(what, count), tone))
    .collect()
}

fn risk(text: String) -> Said {
    Said {
        text,
        tone: Tone::Risk,
    }
}

/// The sentences under the counts: why nothing started, why the check stopped,
/// what was left alone, what putting back came to.
fn said(check: &Check, shortcuts: &Shortcuts) -> Vec<Said> {
    let mut said = Vec::new();
    if let Some((word, detail)) = &check.refused {
        said.push(risk(why_not(word, detail, shortcuts)));
    }
    if let Some(Back {
        back,
        changed,
        gone,
    }) = check.back
    {
        let passwords = check.count(Outcome::Unread) > 0;
        said.push(Said::plain(form_put_back(back, changed, gone, passwords)));
    }
    let stopped = match check.stage {
        Stage::Silent => Some(FormLabel::StoppedSilent),
        Stage::Left => Some(FormLabel::StoppedLeft),
        Stage::Closed => Some(FormLabel::StoppedClosed),
        Stage::Done if check.rows.is_empty() => Some(FormLabel::NoFields),
        Stage::NotStarted | Stage::Running | Stage::Done => None,
    };
    said.extend(stopped.map(|label| risk(form_label(label).to_owned())));
    if check.whole_page {
        said.push(Said::plain(form_label(FormLabel::WholePage).to_owned()));
    }
    said.extend(form_left(&check.left).map(Said::plain));
    said.extend(form_sent(check.sent).map(Said::plain));
    said
}

/// Why a check did not start or nothing was put back, by the word of the
/// background. A word this version does not know is a page it was kept out of.
fn why_not(word: &str, detail: &str, shortcuts: &Shortcuts) -> String {
    form_refusal(&match word {
        // The one shortcut that reaches a page and types nothing.
        "not-granted" => FormRefusal::NotGranted {
            shortcut: shortcuts.of(HotkeyAction::OpenPacks).map(str::to_owned),
        },
        "no-page" => FormRefusal::NoPage,
        "module" => FormRefusal::Module {
            detail: detail.to_owned(),
        },
        "page-silent" => FormRefusal::PageSilent,
        "back-silent" => FormRefusal::BackSilent,
        _ => FormRefusal::NoAccess,
    })
}

/// A field that held something else when it was read again says so.
pub(super) fn changed_later(row: &mut Row) {
    if let Some(kept) = row.shown.kept.as_mut() {
        kept.notes
            .insert(0, form_label(FormLabel::ChangedLater).to_owned());
    }
}

/// One field: what the page calls it, the value it got and what it kept.
fn row_json(row: &Row) -> String {
    let field = if row.label.is_empty() {
        form_label(FormLabel::Unnamed).to_owned()
    } else {
        page_text(&row.label)
    };
    let plain = |pill, sentence| KeptShown {
        pill: Pill::new(form_label(pill), Tone::Plain),
        sentence: form_label(sentence).to_owned(),
        notes: Vec::new(),
        page: String::new(),
    };
    let mut value = row.shown.clone();
    // The row was written as if the page had not answered, which is only said
    // where that came true.
    match row.outcome {
        Outcome::Waiting => {
            value.kept = Some(plain(FormLabel::Waiting, FormLabel::WaitingSentence));
        }
        Outcome::Gone => value.kept = Some(plain(FormLabel::Gone, FormLabel::GoneSentence)),
        Outcome::Silent
        | Outcome::Whole
        | Outcome::Cut
        | Outcome::Emptied
        | Outcome::Changed
        | Outcome::Unread => {}
    }
    let rejected = row
        .rejected
        .then(|| Pill::new(form_label(FormLabel::Rejected), Tone::Plain));
    let marked = row
        .marked
        .then(|| Pill::new(form_label(FormLabel::Marked), Tone::Plain));
    Object::new()
        .text("field", &field)
        .raw(
            "marks",
            &array(rejected.into_iter().chain(marked).map(|pill| pill.json())),
        )
        .raw("value", &value.json())
        .close()
}
