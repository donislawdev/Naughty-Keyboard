//! A whole form checked by the browser extension, as text for a ticket
//! (`D221`): a head that says which form and which check, then a few lines for
//! each field a value went into.
//!
//! A block for each value, as one press writes it (`written`), would be ten
//! lines a field and hide the answer: what each field kept. So a field here has
//! the lines a developer looks for - the field, the value, what was typed, what
//! was kept and what the page said - in the words of the block, and the value's
//! own explanation stands where its reference leads.

use nkb_core::report::ReportBlock;
use nkb_core::text::escaped_prose;

use super::browser::{InBrowser, field_line, kept, page_line};
use super::{LINE_FEED, ReportLabel, ReportPhrase, columns, pattern_report_label};
use super::{pattern_report_phrase, reference, typed, value_words};
use crate::i18n::browser::page_text;
use crate::i18n::fill;
use crate::language::in_english;

/// The labels only a checked form has. English for good, like the block's
/// (`D68`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FormReportLabel {
    Form,
    Browser,
    Fields,
    Values,
    Field,
}

const fn pattern_form_report_label(label: FormReportLabel) -> &'static str {
    match label {
        FormReportLabel::Form => "Form check:",
        FormReportLabel::Browser => "Browser:",
        FormReportLabel::Fields => "Fields:",
        FormReportLabel::Values => "Values:",
        FormReportLabel::Field => "Field:",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FormReportPhrase {
    NotNamed,
    TypedInto,
    Gone,
    NotReached,
    Left,
    Round,
}

const fn pattern_form_report_phrase(phrase: FormReportPhrase) -> &'static str {
    match phrase {
        FormReportPhrase::NotNamed => "not named by the browser",
        FormReportPhrase::TypedInto => "{count} typed into",
        FormReportPhrase::Gone => "{count} gone before their turn",
        FormReportPhrase::NotReached => "{count} not reached, the check stopped",
        FormReportPhrase::Left => "{count} left as they were",
        FormReportPhrase::Round => "set {number}, one value for each field",
    }
}

/// What the head of the ticket says of the check.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FormReport<'a> {
    /// The page's origin and path.
    pub page: &'a str,
    /// The browser and its major version.
    pub browser: &'a str,
    /// Which values the fields got, counted from 1.
    pub round: usize,
    pub typed: usize,
    pub gone: usize,
    pub not_reached: usize,
    pub left: usize,
}

/// The lines about one field: which it is, the value that went in, and what
/// came of it. They end with a line feed, whatever the system
/// ([`super::with_line_ends`]).
#[must_use]
pub fn form_field_text(block: &ReportBlock, in_browser: &InBrowser) -> String {
    in_english(|| field_in_english(block, in_browser))
}

fn field_in_english(block: &ReportBlock, in_browser: &InBrowser) -> String {
    columns(&[
        (
            pattern_form_report_label(FormReportLabel::Field),
            field_line(&in_browser.element),
        ),
        (
            pattern_report_label(ReportLabel::Value),
            format!(
                "{} · {}",
                reference(block),
                escaped_prose(&value_words(block).name)
            ),
        ),
        (
            pattern_report_label(ReportLabel::Typed),
            typed(&block.typed),
        ),
        (pattern_report_label(ReportLabel::Kept), kept(in_browser)),
        (
            pattern_report_label(ReportLabel::PageSaid),
            page_line(in_browser),
        ),
    ])
    .join(LINE_FEED)
}

/// The whole ticket: the head, then the lines of each field, apart by an empty
/// line.
#[must_use]
pub fn form_text<'a>(head: &FormReport<'_>, fields: impl IntoIterator<Item = &'a str>) -> String {
    let named = |text: &str| {
        if text.is_empty() {
            pattern_form_report_phrase(FormReportPhrase::NotNamed).to_owned()
        } else {
            page_text(text)
        }
    };
    let counted: Vec<String> = [
        (FormReportPhrase::TypedInto, head.typed),
        (FormReportPhrase::Gone, head.gone),
        (FormReportPhrase::NotReached, head.not_reached),
        (FormReportPhrase::Left, head.left),
    ]
    .into_iter()
    .filter(|(phrase, count)| *phrase == FormReportPhrase::TypedInto || *count > 0)
    .map(|(phrase, count)| {
        fill(
            pattern_form_report_phrase(phrase),
            &[("count", &count.to_string())],
        )
    })
    .collect();
    let head = columns(&[
        (
            pattern_form_report_label(FormReportLabel::Form),
            named(head.page),
        ),
        (
            pattern_form_report_label(FormReportLabel::Browser),
            named(head.browser),
        ),
        (
            pattern_form_report_label(FormReportLabel::Fields),
            counted.join(" · "),
        ),
        (
            pattern_form_report_label(FormReportLabel::Values),
            fill(
                pattern_form_report_phrase(FormReportPhrase::Round),
                &[("number", &head.round.to_string())],
            ),
        ),
        (
            pattern_report_label(ReportLabel::Tool),
            fill(
                pattern_report_phrase(ReportPhrase::ToolExtension),
                &[("version", env!("CARGO_PKG_VERSION"))],
            ),
        ),
    ])
    .join(LINE_FEED);
    std::iter::once(head)
        .chain(fields.into_iter().map(str::to_owned))
        .collect::<Vec<_>>()
        .join(&LINE_FEED.repeat(2))
}
