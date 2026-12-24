//! "Check the form" (`D221`): one test value into every field of the form the
//! tester is in, each field left again as a person leaves it, and what each one
//! kept.
//!
//! # Where it runs
//!
//! The extension's script in the page finds the fields (`extension/src/form.js`)
//! and hands them over ([`crate::FormCheck`]). The values are chosen here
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

use nkb_adapters::i18n::browser::{Invalid, LeftAlone};
use nkb_adapters::report_text::{FormReport, form_field_text, form_text, with_line_ends};
use nkb_core::calendar::Day;
use nkb_core::kept::Kept;

use crate::field::{Asked, Field, Revisited, Typed, judged};
use crate::imported::Packs;
use crate::model::SentValue;
use crate::press::{FieldResult, Went, in_browser, shown};
use crate::state::{Way, Writer, read_shown, records, write_shown};

mod values;
mod window;

pub use window::model;

use values::{Planned, Values};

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
                    check.rows.extend(Outcome::from_word(outcome).map(|outcome| Row {
                        label: (*label).to_owned(),
                        outcome,
                        rejected: !rejected.is_empty(),
                        marked: !marked.is_empty(),
                        shown: SentValue::default(),
                        report: String::new(),
                    }));
                }
                ["report", text] => {
                    if let Some(row) = check.rows.last_mut() {
                        (*text).clone_into(&mut row.report);
                    }
                }
                fields => {
                    if let Some(row) = check.rows.last_mut() {
                        read_shown(&mut row.shown, fields);
                    }
                }
            }
        }
        check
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

/// A check of a form as it runs in the page.
pub struct Filling {
    check: Check,
    /// The fields a value was found for, in the order of the rows.
    fields: Vec<Filled>,
}

/// A field with its value, and what came of it.
struct Filled {
    /// The place of the field among those the script found.
    place: usize,
    planned: Planned,
    result: FieldResult,
}

/// Where a check runs, as the background and the page's script say.
#[derive(Debug, Clone, Copy)]
pub struct Found<'a> {
    pub page: &'a str,
    pub browser: &'a str,
    /// `form` or `page`: whose fields these are.
    pub scope: &'a str,
    /// The fields left as they are: a word of [`LeftAlone`] and a count, and
    /// so on, apart by spaces.
    pub left: &'a str,
}

impl Filling {
    /// Plans a check of the fields `asked`, in the order of the page: the
    /// values after those of `previous` where it was a check of this page - or
    /// the same ones, where `again` - and otherwise the first ones.
    pub fn new(
        packs: &Packs,
        previous: &Check,
        again: bool,
        found: Found<'_>,
        asked: &[Asked],
        today: Day,
    ) -> Self {
        let same_page = previous.stage != Stage::NotStarted && previous.page == found.page;
        let round = match (same_page, again) {
            (false, _) => 0,
            (true, true) => previous.round,
            (true, false) => previous.round + 1,
        };
        let mut left = left_alone(found.left);
        let fields: Vec<Filled> = Values::read(packs, today)
            .plan(asked, round)
            .into_iter()
            .enumerate()
            .filter_map(|(place, planned)| {
                let asked = &asked[place];
                Some(Filled {
                    place,
                    planned: planned?,
                    result: FieldResult {
                        typed: Typed {
                            kind: asked.kind.clone(),
                            declared: asked.declared.clone(),
                            about: asked.about.clone(),
                            no_answer: true,
                            ..Typed::default()
                        },
                        kept: None,
                    },
                })
            })
            .collect();
        if fields.len() < asked.len() {
            add(&mut left, LeftAlone::NoValue, asked.len() - fields.len());
        }
        let mut check = Check {
            stage: Stage::Running,
            page: found.page.to_owned(),
            browser: found.browser.to_owned(),
            round,
            whole_page: found.scope == WHOLE_PAGE,
            left,
            ..Check::default()
        };
        check.rows = fields
            .iter()
            .map(|field| row(field, Outcome::Waiting, &check))
            .collect();
        Self { check, fields }
    }

    /// How many fields get a value.
    pub fn count(&self) -> usize {
        self.fields.len()
    }

    /// The place, among the fields the script found, of the field `at` of
    /// those that get a value.
    pub fn place(&self, at: usize) -> Option<usize> {
        self.fields.get(at).map(|field| field.place)
    }

    /// Types the value of the field `at` into `field`.
    pub fn fill(&mut self, at: usize, field: &dyn Field) {
        let Some(filled) = self.fields.get_mut(at) else {
            return;
        };
        if field.focus().is_err() {
            self.check.rows[at].outcome = Outcome::Gone;
            return;
        }
        let text = &filled.planned.text;
        let mut typed = field.type_text(text, Way::Replace);
        let kept = judged(text, &typed);
        // Compared once and dropped, as after a press.
        typed.held = None;
        filled.result = FieldResult { typed, kept };
        self.check.rows[at] = row(filled, Outcome::of(kept.as_ref()), &self.check);
    }

    /// Reads the field `at` again, `after` milliseconds after its value went
    /// in: a page answers when its code has the time, and one field may change
    /// another.
    pub fn read_again(&mut self, at: usize, field: &dyn Revisited, after: u32) {
        let Some(filled) = self.fields.get_mut(at) else {
            return;
        };
        if !self.check.rows[at].outcome.typed() {
            return;
        }
        let Some(now) = field.read_again(after) else {
            return;
        };
        let typed = &mut filled.result.typed;
        typed.held = now.held;
        let kept = judged(&filled.planned.text, typed);
        typed.held = None;
        typed.failed = now.failed;
        typed.message = now.message;
        typed.said = now.said;
        let changed = kept != filled.result.kept;
        filled.result.kept = kept;
        self.check.rows[at] = row(filled, Outcome::of(kept.as_ref()), &self.check);
        if changed {
            window::changed_later(&mut self.check.rows[at]);
        }
    }

    /// Ends the check, in which the page tried to submit the form `sent`
    /// times.
    pub fn end(&mut self, sent: usize) {
        self.check.sent = sent;
        self.check.stage = Stage::Done;
    }

    /// The check as the extension keeps it.
    pub fn text(&self) -> String {
        self.check.write()
    }
}

/// The row of `field` in `check`.
fn row(field: &Filled, outcome: Outcome, check: &Check) -> Row {
    let Filled {
        planned, result, ..
    } = field;
    let about = &result.typed.about;
    let label = [&about.label, &about.name, &about.id]
        .into_iter()
        .find(|name| !name.is_empty())
        .cloned()
        .unwrap_or_default();
    Row {
        label,
        outcome,
        rejected: !result.typed.failed.is_empty(),
        marked: result.typed.said.invalid != Invalid::No,
        shown: shown(
            &Went {
                facts: &planned.facts,
                offensive: false,
                side: planned.side,
                utf16_units: planned.text.encode_utf16().count(),
            },
            result,
            String::new(),
            false,
        ),
        report: form_field_text(
            &planned.block,
            &in_browser(result, Way::Replace, (&check.page, &check.browser)),
        ),
    }
}

/// The fields left alone, from the words of the page's script, each reason
/// once and in the order the panel says them. A word this module does not know
/// is counted among those no value is written for: a field left alone is never
/// passed over in silence.
fn left_alone(words: &str) -> Vec<(LeftAlone, usize)> {
    let words: Vec<&str> = words.split_whitespace().collect();
    let mut left = Vec::new();
    for pair in words.chunks_exact(2) {
        let why = LeftAlone::from_word(pair[0]).unwrap_or(LeftAlone::NoValue);
        add(&mut left, why, pair[1].parse().unwrap_or(1));
    }
    left
}

fn add(left: &mut Vec<(LeftAlone, usize)>, why: LeftAlone, count: usize) {
    match left.iter_mut().find(|(found, _)| *found == why) {
        Some((_, found)) => *found = found.saturating_add(count),
        None => {
            left.push((why, count));
            left.sort_unstable();
        }
    }
}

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
            round: check.round + 1,
            typed,
            gone: check.count(Outcome::Gone),
            not_reached: if check.stage == Stage::Running {
                0
            } else {
                waiting
            },
            left: check.left.iter().map(|(_, count)| count).sum(),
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
