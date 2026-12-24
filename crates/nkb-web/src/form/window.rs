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
use nkb_adapters::json::{Object, array, texts};
use nkb_core::hotkeys::HotkeyAction;

use super::{Back, Check, Outcome, Row, Stage};
use crate::model::{Button, KeptShown, Piece, Pill, Said, Tone};
use crate::view::Shortcuts;

/// The background's word for a page no shortcut of the extension was pressed in.
const NOT_GRANTED: &str = "not-granted";

/// What the window waits for, or what came of the last click in it, where the
/// check itself does not say it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Doing {
    Nothing,
    /// The page was asked and has not answered.
    Starting,
    PuttingBack,
    /// The browser took the text for the clipboard a moment ago.
    Copied,
    NotCopied(String),
    /// The extension's background was ended before it answered.
    Unanswered,
}

impl Doing {
    /// From the words of the panel's script: one of these, and the browser's
    /// own where it did not copy.
    pub fn read(words: &[String]) -> Self {
        match words.first().map(String::as_str) {
            Some("starting") => Self::Starting,
            Some("putting-back") => Self::PuttingBack,
            Some("copied") => Self::Copied,
            Some("not-copied") => Self::NotCopied(words.get(1).cloned().unwrap_or_default()),
            Some("unanswered") => Self::Unanswered,
            _ => Self::Nothing,
        }
    }

    const fn waits(&self) -> bool {
        matches!(self, Self::Starting | Self::PuttingBack)
    }

    /// What the window has to say of it, before what it says of the check.
    fn refusal(&self) -> Option<FormRefusal> {
        match self {
            Self::NotCopied(detail) => Some(FormRefusal::NotCopied {
                detail: detail.clone(),
            }),
            Self::Unanswered => Some(FormRefusal::Unanswered),
            Self::Nothing | Self::Starting | Self::PuttingBack | Self::Copied => None,
        }
    }
}

/// The line of the panel that offers the check, and its button.
pub fn offer() -> String {
    let open = Button::new(
        form_label(FormLabel::Title),
        "form-open",
        form_label(FormLabel::OpenAction),
    );
    Object::new()
        .text("text", form_label(FormLabel::Offer))
        .raw("open", &open.json())
        .close()
}

/// The window on the check `check`.
pub fn model(check: &Check, shortcuts: &Shortcuts, doing: &Doing) -> String {
    let started = check.stage != Stage::NotStarted;
    let lead: Vec<String> = if started {
        Vec::new()
    } else {
        [FormLabel::Lead, FormLabel::Sending, FormLabel::Memory]
            .map(|label| form_label(label).to_owned())
            .to_vec()
    };
    let mut said = said(check, shortcuts);
    if let Some(refusal) = doing.refusal() {
        said.insert(0, risk(form_refusal(&refusal)));
    }
    Object::new()
        .text("heading", form_label(FormLabel::Title))
        .text("close", form_label(FormLabel::CloseAction))
        .raw("lead", &texts(&lead))
        .raw(
            "buttons",
            &array(buttons(check, doing).iter().map(Button::json)),
        )
        .text("page", &page_text(&check.page))
        .text("live", &live(check, doing))
        .raw("counts", &array(counts(check).iter().map(Pill::json)))
        .raw("said", &array(said.iter().map(Said::json)))
        .text("fields", form_label(FormLabel::Fields))
        .or_null(
            "copy",
            copy_button(check, *doing == Doing::Copied).map(|copy| copy.json()),
        )
        .raw(
            "rows",
            &array(check.rows.iter().map(|row| row_json(row, check.stage))),
        )
        .flag("asksPress", asks_press(check) && !doing.waits())
        .close()
}

/// Whether the window asked the tester to press the extension's shortcut in the
/// page: the panel starts the check on that press (`extension/src/panel.js`).
fn asks_press(check: &Check) -> bool {
    check
        .refused
        .as_ref()
        .is_some_and(|(word, _)| word == NOT_GRANTED)
}

/// The actions, the one to take next first. Where nothing was typed yet there
/// is nothing to go on from, to do again or to put back.
fn buttons(check: &Check, doing: &Doing) -> Vec<Button> {
    let make = |label, does, action| Button::new(form_label(label), does, form_label(action));
    let mut buttons = if check.rows.is_empty() {
        vec![make(FormLabel::Title, "form-next", FormLabel::CheckAction)]
    } else {
        vec![
            make(FormLabel::Next, "form-next", FormLabel::NextAction),
            make(FormLabel::Again, "form-again", FormLabel::AgainAction),
            make(FormLabel::PutBack, "form-back", FormLabel::PutBackAction),
        ]
    };
    for button in &mut buttons {
        button.enabled = check.stage != Stage::Running
            && !doing.waits()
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
fn live(check: &Check, doing: &Doing) -> String {
    match doing {
        Doing::Starting => return form_label(FormLabel::Starting).to_owned(),
        Doing::PuttingBack => return form_label(FormLabel::PuttingBack).to_owned(),
        Doing::Nothing | Doing::Copied | Doing::NotCopied(_) | Doing::Unanswered => {}
    }
    match check.stage {
        Stage::NotStarted => String::new(),
        _ if check.rows.is_empty() => String::new(),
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
        // The one shortcut that reaches a page and changes nothing.
        NOT_GRANTED => FormRefusal::NotGranted {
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

/// One field: what the page calls it, the value it got and what it kept. A
/// field that kept the value whole, with nothing said against it, needs no more
/// than its pill, so the fields with more to say stand out in a long form.
fn row_json(row: &Row, stage: Stage) -> String {
    let field = if row.label.is_empty() {
        form_label(FormLabel::Unnamed).to_owned()
    } else {
        page_text(&row.label)
    };
    let plain = |pill, sentence: &str| KeptShown {
        pill: Pill::new(form_label(pill), Tone::Plain),
        sentence: sentence.to_owned(),
        notes: Vec::new(),
        page: String::new(),
    };
    // The row was written as if the page had not answered, which is only said
    // where that came true.
    let mut kept = match row.outcome {
        Outcome::Waiting if stage == Stage::Running => Some(plain(FormLabel::Waiting, "")),
        Outcome::Waiting => Some(plain(FormLabel::Gone, form_label(FormLabel::NotReached))),
        Outcome::Gone => Some(plain(FormLabel::Gone, form_label(FormLabel::GoneSentence))),
        Outcome::Silent
        | Outcome::Whole
        | Outcome::Cut
        | Outcome::Emptied
        | Outcome::Changed
        | Outcome::Unread => row.shown.kept.clone(),
    };
    if row.outcome == Outcome::Whole && !row.rejected && !row.marked {
        kept = kept.map(|kept| KeptShown {
            sentence: String::new(),
            ..kept
        });
    }
    let said = kept.as_ref();
    let more = said.is_some_and(|kept| !kept.sentence.is_empty());
    let marks = [
        (row.rejected, FormLabel::Rejected),
        (row.marked, FormLabel::Marked),
    ];
    Object::new()
        .text("field", &field)
        .or_null("pill", said.map(|kept| kept.pill.json()))
        .raw(
            "marks",
            &array(
                marks
                    .into_iter()
                    .filter(|(is, _)| *is)
                    .map(|(_, mark)| Pill::new(form_label(mark), Tone::Plain).json()),
            ),
        )
        .text("value", &row.shown.name)
        .raw("preview", &array(row.shown.preview.iter().map(Piece::json)))
        .raw(
            "facts",
            &texts(if more {
                row.shown.facts.as_slice()
            } else {
                &[]
            }),
        )
        .text("sentence", said.map_or("", |kept| &kept.sentence))
        .raw(
            "notes",
            &texts(said.map_or(&[][..], |kept| kept.notes.as_slice())),
        )
        .text("page", said.map_or("", |kept| &kept.page))
        .close()
}
