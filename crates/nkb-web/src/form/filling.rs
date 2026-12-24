//! A check of a form as it runs in the page: which field gets which value, what
//! came of each, and the second look at all of them.
//!
//! [`Filling`] knows fields as the traits a press knows them by, so a test runs
//! a whole check without a browser. [`FormCheck`] is the same with the page's
//! own fields, as the extension's script holds it.

use nkb_adapters::i18n::browser::{Invalid, LeftAlone};
use nkb_adapters::report_text::form_field_text;
use nkb_core::calendar::Day;
use wasm_bindgen::prelude::wasm_bindgen;

use super::values::{Planned, Values};
use super::{Check, Outcome, Row, Stage, WHOLE_PAGE, window};
use crate::field::{Asked, Field, PageField, Revisited, Typed, judged};
use crate::imported::Packs;
use crate::press::{FieldResult, Went, in_browser, shown};
use crate::state::Way;

/// A check of the form the tester is in, made by the extension's script in the
/// page and asked for one field at a time. Every answer is the whole check as
/// the extension keeps it, so whatever comes after - a page that hangs, a
/// browser that ends the extension - the last answer says all there is.
#[wasm_bindgen]
pub struct FormCheck {
    fields: Vec<PageField>,
    filling: Filling,
}

#[wasm_bindgen]
impl FormCheck {
    /// Plans a check of `fields`, which the script found. `kept` is the copy of
    /// the tester's folder and the check before this one, `mode` the word
    /// `again` for the values of that check once more, and another word for the
    /// next ones, and `at` the page and the browser, as [`crate::press`] takes
    /// them, then whose fields these are and which were left alone, both in the
    /// script's words.
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(
        kept: Vec<String>,
        mode: &str,
        at: Vec<String>,
        today: i32,
        fields: Vec<PageField>,
    ) -> Self {
        fn part(texts: &[String], place: usize) -> &str {
            texts.get(place).map_or("", String::as_str)
        }
        // A field that is gone already gets a value like any other, and its
        // row says what became of it when its turn comes.
        let asked: Vec<Asked> = fields
            .iter()
            .map(|field| Asked::of(field).unwrap_or_default())
            .collect();
        let filling = Filling::new(
            &Packs::read(part(&kept, 0)),
            &Check::read(part(&kept, 1)),
            mode == "again",
            Found {
                page: part(&at, 0),
                browser: part(&at, 1),
                scope: part(&at, 2),
                left: part(&at, 3),
            },
            &asked,
            crate::day(today),
        );
        Self { fields, filling }
    }

    /// How many fields get a value.
    #[must_use]
    pub fn count(&self) -> u32 {
        u32::try_from(self.filling.fields.len()).unwrap_or(u32::MAX)
    }

    /// The check as it stands.
    #[must_use]
    pub fn text(&self) -> String {
        self.filling.check.write()
    }

    /// Types the value of the field `at` of [`Self::count`] into it: the check
    /// after that.
    #[must_use]
    pub fn fill(&mut self, at: u32) -> String {
        if let Some((at, field)) = self.field(at) {
            self.filling.fill(at, &self.fields[field]);
        }
        self.text()
    }

    /// Reads the field `at` once more, `after` milliseconds after its value
    /// went in.
    pub fn read_again(&mut self, at: u32, after: u32) {
        if let Some((at, field)) = self.field(at) {
            self.filling.read_again(at, &self.fields[field], after);
        }
    }

    /// Ends the check, in which the page tried to submit the form `sent` times:
    /// the check to keep.
    #[must_use]
    pub fn end(&mut self, sent: u32) -> String {
        self.filling
            .end(usize::try_from(sent).unwrap_or(usize::MAX));
        self.text()
    }

    /// The place of the field `at` among those with a value, and its place
    /// among those of the script.
    fn field(&self, at: u32) -> Option<(usize, usize)> {
        let at = usize::try_from(at).ok()?;
        let place = self.filling.fields.get(at)?.place;
        (place < self.fields.len()).then_some((at, place))
    }
}

/// A check of a form as it runs in the page.
pub(super) struct Filling {
    pub(super) check: Check,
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
pub(super) struct Found<'a> {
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
            (true, false) => previous.round.saturating_add(1),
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
    for [why, count] in words.as_chunks::<2>().0 {
        let why = LeftAlone::from_word(why).unwrap_or(LeftAlone::NoValue);
        add(&mut left, why, count.parse().unwrap_or(1));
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

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests;
