//! "Check the form" (`D221`): one test value into every field of the form the
//! tester is in, each field left again as a person leaves it, and what each one
//! kept.
//!
//! # Where it runs
//!
//! The extension's script in the page finds the fields (`extension/src/form.js`)
//! and hands them over ([`FormCheck`]). The values are chosen here
//! (`values.rs`), and one field is typed into at a time, asked for by the
//! background, so a page that hangs on a value stops the check at that field
//! and the panel can say at which.
//!
//! # What is kept, and for how long
//!
//! After every field the whole check goes out as a text this module writes and
//! reads ([`Check`]), like the session: its rows are finished sentences and the
//! lines of the ticket, never what a field holds. The background keeps it for
//! this browser session, so the panel can be closed and opened while the check
//! runs. What the fields held before stays in the page's script alone.
//!
//! # A row is true before its turn
//!
//! Each row is written first as if the page had not answered for its field.
//! When the page does hang there, nothing has to be made up afterwards: which
//! value went to which field is in the text already.

use nkb_adapters::i18n::browser::LeftAlone;
use nkb_adapters::report_text::{FormReport, form_text, with_line_ends};
use nkb_core::kept::Kept;

use crate::model::SentValue;
use crate::state::{Writer, read_shown, records, write_shown};

mod filling;
mod values;
mod window;

pub use filling::FormCheck;
#[cfg(test)]
pub use filling::{Filling, Found};
pub use window::{Doing, model, offer};

const FORM: &str = "nkb-form 1";

/// How far a check came.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Stage {
    /// None was started since the browser was.
    #[default]
    NotStarted,
    Running,
    Done,
    /// The page gave no answer after a value.
    Silent,
    /// The page went away: reloaded, closed, or on to another address.
    Left,
    /// The browser ended the extension's background in the middle of it.
    Closed,
}

impl Stage {
    const ALL: [Self; 6] = [
        Self::NotStarted,
        Self::Running,
        Self::Done,
        Self::Silent,
        Self::Left,
        Self::Closed,
    ];

    const fn word(self) -> &'static str {
        match self {
            Self::NotStarted => "",
            Self::Running => "running",
            Self::Done => "done",
            Self::Silent => "silent",
            Self::Left => "left",
            Self::Closed => "closed",
        }
    }

    fn from_word(word: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|stage| stage.word() == word)
            .unwrap_or_default()
    }
}

/// What became of the value of one field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Its turn has not come.
    Waiting,
    /// It was gone from the page before its turn.
    Gone,
    /// The page gave no answer after the value.
    Silent,
    Whole,
    Cut,
    Emptied,
    Changed,
    /// A password field, which is never read.
    Unread,
}

impl Outcome {
    const ALL: [Self; 8] = [
        Self::Waiting,
        Self::Gone,
        Self::Silent,
        Self::Whole,
        Self::Cut,
        Self::Emptied,
        Self::Changed,
        Self::Unread,
    ];

    const fn word(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Gone => "gone",
            Self::Silent => "silent",
            Self::Whole => "whole",
            Self::Cut => "cut",
            Self::Emptied => "emptied",
            Self::Changed => "changed",
            Self::Unread => "unread",
        }
    }

    fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|outcome| outcome.word() == word)
    }

    const fn of(kept: Option<&Kept>) -> Self {
        match kept {
            None => Self::Unread,
            Some(Kept::Identical) => Self::Whole,
            Some(Kept::CutAtLimit(_) | Kept::Cut(_)) => Self::Cut,
            Some(Kept::Empty) => Self::Emptied,
            Some(
                Kept::SameAfterNfc
                | Kept::SameAfterNfkc
                | Kept::WhiteSpaceAtEnds
                | Kept::Invisible
                | Kept::LineBreaksAsSpaces
                | Kept::Different,
            ) => Self::Changed,
        }
    }

    /// Whether a value went to the field, answered or not.
    const fn typed(self) -> bool {
        !matches!(self, Self::Waiting | Self::Gone)
    }
}

/// One field of the form, as the panel and the ticket say it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// What the page calls the field: its label, or else its `name` or `id`.
    /// Empty where it has none of the three.
    pub label: String,
    pub outcome: Outcome,
    /// One of the browser's own checks fails on what the field holds.
    pub rejected: bool,
    /// The page marks the field invalid.
    pub marked: bool,
    pub shown: SentValue,
    /// The lines of the ticket.
    pub report: String,
}

/// What putting back came to: how many fields hold what they held, how many
/// something else and how many are gone.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Back {
    pub back: usize,
    pub changed: usize,
    pub gone: usize,
}

/// A check of a form, as the extension keeps it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Check {
    pub stage: Stage,
    pub page: String,
    pub browser: String,
    /// Which values the fields got: 0 for the first ones.
    pub round: usize,
    /// The focus was in no form, so the fields are the page's.
    pub whole_page: bool,
    pub left: Vec<(LeftAlone, usize)>,
    pub rows: Vec<Row>,
    /// How often the page tried to submit the form while it was blocked.
    pub sent: usize,
    pub back: Option<Back>,
    /// Why the last try did not start, by the word of the background and what
    /// it carries.
    pub refused: Option<(String, String)>,
}

impl Check {
    /// The check `text` holds, and none started for a text of another form.
    pub fn read(text: &str) -> Self {
        let mut check = Self::default();
        let number = |word: &str| word.parse::<usize>().unwrap_or_default();
        for record in records(text, FORM) {
            let fields: Vec<&str> = record.iter().map(String::as_str).collect();
            match fields.as_slice() {
                ["check", stage, page, browser, round, scope] => {
                    check.stage = Stage::from_word(stage);
                    (*page).clone_into(&mut check.page);
                    (*browser).clone_into(&mut check.browser);
                    check.round = number(round);
                    check.whole_page = *scope == WHOLE_PAGE;
                }
                ["left", word, count] => {
                    check
                        .left
                        .extend(LeftAlone::from_word(word).map(|why| (why, number(count))));
                }
                ["sent", count] => check.sent = number(count),
                ["back", back, changed, gone] => {
                    check.back = Some(Back {
                        back: number(back),
                        changed: number(changed),
                        gone: number(gone),
                    });
                }
                ["refused", word, detail] => {
                    check.refused = Some(((*word).to_owned(), (*detail).to_owned()));
                }
                ["field", outcome, label, rejected, marked] => {
                    // A word this version does not know is a field it can say
                    // nothing of.
                    check
                        .rows
                        .extend(Outcome::from_word(outcome).map(|outcome| Row {
                            label: (*label).to_owned(),
                            outcome,
                            rejected: !rejected.is_empty(),
                            marked: !marked.is_empty(),
                            shown: SentValue::default(),
                            report: String::new(),
                        }));
                }
                fields => check.of_last_field(fields),
            }
        }
        check
    }

    /// A record about the field read last: its lines of the ticket, or one of
    /// the value that went into it.
    fn of_last_field(&mut self, fields: &[&str]) {
        let Some(row) = self.rows.last_mut() else {
            return;
        };
        match fields {
            ["report", text] => (*text).clone_into(&mut row.report),
            fields => read_shown(&mut row.shown, fields),
        }
    }

    pub fn write(&self) -> String {
        let mut out = Writer::new(FORM);
        out.record(&[
            "check",
            self.stage.word(),
            &self.page,
            &self.browser,
            &self.round.to_string(),
            if self.whole_page { WHOLE_PAGE } else { "form" },
        ]);
        for (why, count) in &self.left {
            out.record(&["left", why.word(), &count.to_string()]);
        }
        out.record(&["sent", &self.sent.to_string()]);
        if let Some(Back {
            back,
            changed,
            gone,
        }) = self.back
        {
            out.record(&[
                "back".to_owned(),
                back.to_string(),
                changed.to_string(),
                gone.to_string(),
            ]);
        }
        if let Some((word, detail)) = &self.refused {
            out.record(&["refused", word, detail]);
        }
        let flag = |on: bool, word: &'static str| if on { word } else { "" };
        for row in &self.rows {
            out.record(&[
                "field",
                row.outcome.word(),
                &row.label,
                flag(row.rejected, "rejected"),
                flag(row.marked, "marked"),
            ]);
            write_shown(&mut out, &row.shown);
            out.record(&["report", &row.report]);
        }
        out.done()
    }

    fn count(&self, outcome: Outcome) -> usize {
        self.rows
            .iter()
            .filter(|row| row.outcome == outcome)
            .count()
    }

    /// How many fields a value went to.
    fn typed(&self) -> usize {
        self.rows.iter().filter(|row| row.outcome.typed()).count()
    }
}

/// The word of a check that took the fields of the whole page.
const WHOLE_PAGE: &str = "page";

/// The check `text`, stopped: the page gave no answer for the field after the
/// last one that has it - `silent` - or went away, or the browser ended the
/// extension's background. A check that is not running stays as it is.
pub fn stopped(text: &str, word: &str) -> String {
    let mut check = Check::read(text);
    if check.stage != Stage::Running {
        return text.to_owned();
    }
    check.stage = match Stage::from_word(word) {
        stage @ (Stage::Silent | Stage::Left) => stage,
        Stage::NotStarted | Stage::Running | Stage::Done | Stage::Closed => Stage::Closed,
    };
    if check.stage == Stage::Silent
        && let Some(row) = check
            .rows
            .iter_mut()
            .find(|row| row.outcome == Outcome::Waiting)
    {
        row.outcome = Outcome::Silent;
    }
    check.write()
}

/// The check `text`, saying why the next one did not start.
pub fn refused(text: &str, word: &str, detail: &str) -> String {
    Check {
        refused: Some((word.to_owned(), detail.to_owned())),
        ..Check::read(text)
    }
    .write()
}

/// The check `text`, saying what putting back came to.
pub fn put_back(text: &str, back: Back) -> String {
    Check {
        back: Some(back),
        refused: None,
        ..Check::read(text)
    }
    .write()
}

/// The ticket of the check `text`, with the line ends of a system that is, or
/// is not, Windows. Nothing where no value went to a field.
pub fn ticket(text: &str, windows: bool) -> Option<String> {
    let check = Check::read(text);
    let typed = check.typed();
    let waiting = check.count(Outcome::Waiting);
    (typed > 0).then(|| {
        let head = FormReport {
            page: &check.page,
            browser: &check.browser,
            round: check.round.saturating_add(1),
            typed,
            gone: check.count(Outcome::Gone),
            not_reached: if check.stage == Stage::Running {
                0
            } else {
                waiting
            },
            left: check
                .left
                .iter()
                .fold(0, |sum, (_, count)| sum.saturating_add(*count)),
        };
        let fields = check
            .rows
            .iter()
            .filter(|row| row.outcome.typed())
            .map(|row| row.report.as_str());
        with_line_ends(&form_text(&head, fields), windows)
    })
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests;
