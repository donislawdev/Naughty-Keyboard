//! The lines of a report block only the browser extension writes: where in a
//! page a value went, how it went in, and what the field kept of it (`D209`,
//! plan 3.1).
//!
//! The extension reads what the page declares about the field the tester
//! pressed in, and what the field holds once, after the value went in. A
//! ticket must never say less than the panel did, so the block carries the
//! panel's verdict - in words of its own, because the block is English for
//! good (`D68`) and the panel's words are translated.
//!
//! # The page's words are somebody else's prose
//!
//! A label, an `id`, a path come from the page, and a page is as untrusted as a
//! pack (untouchable rule 24). Each is escaped and cut the way the panel
//! repeats a page's text, so a label holding a line break cannot forge a line
//! of the ticket, and a label of a megabyte does not become one.
//!
//! # What the page says, read more than once
//!
//! A page answers a value when its code has the time - at once, after a pause
//! in the typing, when the focus leaves the field - so the extension asks it
//! again after the block is written, and when the block is copied. The block
//! keeps the column of its `Page said:` line, and [`with_page_said`] writes
//! that one line again.

use nkb_core::kept::Kept;

use super::{ReportLabel, ReportPhrase, pattern_report_label, pattern_report_phrase};
use crate::i18n::browser::{Check, Invalid, PageSaid, in_seconds, page_text};
use crate::i18n::fill;

/// What the extension knows of a value it typed into a field of a page.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InBrowser {
    /// The browser and its major version, `Firefox 161`. Empty where the
    /// browser did not say.
    pub browser: String,
    /// The page's origin and path, with nothing after the path. Empty where
    /// the browser named no address.
    pub page: String,
    pub element: PageElement,
    pub put: Put,
    /// Whether the page heard the edit as input.
    pub heard: bool,
    /// What the field kept of the value - `None` for a field never read.
    pub kept: Option<Kept>,
    /// The browser's own checks that fail on what the field holds.
    pub failed: Vec<Check>,
    /// The `text-transform` the page's style gives the field. `none`, or
    /// empty, where it changes no letter.
    pub transform: String,
    /// What the page says of the field, read as the value went in.
    pub said: PageSaid,
    /// Whether the page gave no answer after the value was sent: then only
    /// `browser`, `page` and `put` are known, and every line says so.
    pub no_answer: bool,
}

/// The field as a developer finds it in the page - its element and the
/// attributes that name and limit it - and its label as the tester reads it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PageElement {
    /// The element's name in HTML: `input`, `textarea`, or the element a page
    /// made editable.
    pub tag: String,
    /// The `type` of an `input`. Empty for any other element.
    pub kind: String,
    /// Whether the page made the element editable, rather than it being a
    /// form field.
    pub editable: bool,
    /// Attributes by their names in HTML, with their values as the page wrote
    /// them: `id`, `name` and what the field declares, in that order. Empty
    /// for an attribute that has no value (`required`).
    pub attributes: Vec<(&'static str, String)>,
    /// The field's label, as the page gives it. Empty where it gives none.
    pub label: String,
}

/// How the value went in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Put {
    /// Typed in place of everything the field held.
    #[default]
    InPlaceOfAll,
    /// Typed at the cursor, beside what the field held.
    AtCursor,
    /// Set the way a page's own code sets it, in a field that takes no typing.
    Set,
}

fn phrase(phrase: ReportPhrase) -> String {
    pattern_report_phrase(phrase).to_owned()
}

/// The `Target:` line: the browser, the page, the field's label and the field
/// as its element - `Firefox 161 · http://shop.example/checkout · field "Email"
/// · input type="email" name="email" maxlength="50"`.
pub(super) fn target(in_browser: &InBrowser) -> String {
    let mut parts = Vec::new();
    if !in_browser.browser.is_empty() {
        parts.push(page_text(&in_browser.browser));
    }
    parts.push(if in_browser.page.is_empty() {
        phrase(ReportPhrase::BrowserPageUnnamed)
    } else {
        page_text(&in_browser.page)
    });
    if in_browser.no_answer {
        parts.push(phrase(ReportPhrase::BrowserFieldUnknown));
        return parts.join(" · ");
    }
    parts.push(field_line(&in_browser.element));
    parts.join(" · ")
}

/// The field: its label as the tester reads it, then its element.
pub(super) fn field_line(element: &PageElement) -> String {
    let labelled = (!element.label.is_empty()).then(|| {
        fill(
            pattern_report_phrase(ReportPhrase::BrowserLabelled),
            &[("label", &page_text(&element.label))],
        )
    });
    labelled
        .into_iter()
        .chain([as_written(element)])
        .collect::<Vec<_>>()
        .join(" · ")
}

/// The element as HTML writes it, without the angle brackets a tracker would
/// take for markup.
fn as_written(element: &PageElement) -> String {
    let mut written = page_text(&element.tag);
    if !element.kind.is_empty() {
        written.push_str(&format!(" type=\"{}\"", page_text(&element.kind)));
    }
    if element.editable {
        written.push_str(" contenteditable");
    }
    for (name, value) in &element.attributes {
        if value.is_empty() {
            written.push_str(&format!(" {name}"));
        } else {
            written.push_str(&format!(" {name}=\"{}\"", page_text(value)));
        }
    }
    written
}

/// The `Delivery:` line: one edit of the browser and the events the page
/// heard, or a value set the way a page's own code sets one.
pub(super) fn delivery(in_browser: &InBrowser) -> String {
    let way = match in_browser.put {
        Put::InPlaceOfAll => ReportPhrase::BrowserInPlaceOfAll,
        Put::AtCursor => ReportPhrase::BrowserAtCursor,
        Put::Set => return phrase(ReportPhrase::BrowserSet),
    };
    let events = if in_browser.no_answer {
        ReportPhrase::BrowserNoAnswer
    } else if in_browser.heard {
        ReportPhrase::BrowserHeard
    } else {
        ReportPhrase::BrowserNotHeard
    };
    [phrase(way), phrase(events)].join(" · ")
}

/// The `Kept:` line: the verdict on what the field holds, what a cut broke,
/// the browser's own checks that fail and a style that shows other letters.
pub(super) fn kept(in_browser: &InBrowser) -> String {
    if in_browser.no_answer {
        return phrase(ReportPhrase::KeptNoAnswer);
    }
    let mut parts = vec![
        in_browser
            .kept
            .map_or_else(|| phrase(ReportPhrase::KeptNotRead), |kept| verdict(&kept)),
    ];
    if let Some(Kept::CutAtLimit(cut) | Kept::Cut(cut)) = in_browser.kept {
        if cut.inside_grapheme {
            parts.push(phrase(ReportPhrase::KeptInsideCharacter));
        }
        if cut.splits_pair {
            parts.push(phrase(ReportPhrase::KeptSplitsPair));
        }
    }
    if !in_browser.failed.is_empty() {
        // The flags' own names: what a developer finds in the browser's
        // documentation and in the page's code, in any language.
        let checks: Vec<&str> = in_browser.failed.iter().map(|check| check.name()).collect();
        parts.push(fill(
            pattern_report_phrase(ReportPhrase::KeptFails),
            &[("checks", &checks.join(", "))],
        ));
    }
    let transform = in_browser.transform.as_str();
    if !transform.is_empty() && transform != "none" {
        parts.push(fill(
            pattern_report_phrase(ReportPhrase::KeptTransformed),
            &[("transform", &page_text(transform))],
        ));
    }
    parts.join(" · ")
}

/// What the `Page said:` line is made of. Its words are the block's, English
/// for good (`D68`), so they are not the panel's (`page_note`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PagePhrase {
    Invalid,
    InvalidGrammar,
    InvalidSpelling,
    ErrorMessage,
    Description,
    /// The page marks nothing and names no text: not a proof that the value
    /// is fine, so the line says what was found.
    Nothing,
    ReadAsTyped,
    ReadAfter,
}

const fn pattern_page_phrase(phrase: PagePhrase) -> &'static str {
    match phrase {
        PagePhrase::Invalid => "marked invalid",
        PagePhrase::InvalidGrammar => "marked invalid: grammar",
        PagePhrase::InvalidSpelling => "marked invalid: spelling",
        PagePhrase::ErrorMessage => "error message \"{text}\"",
        PagePhrase::Description => "description \"{text}\"",
        PagePhrase::Nothing => {
            "nothing - the field is not marked invalid and has no error message or description"
        }
        PagePhrase::ReadAsTyped => "read as the value went in",
        PagePhrase::ReadAfter => "read {time} after the value went in",
    }
}

/// The `Page said:` line of a block just written: what the page said as the
/// value went in, or that it gave no answer.
pub(super) fn page_line(in_browser: &InBrowser) -> String {
    if in_browser.no_answer {
        return phrase(ReportPhrase::PageNoAnswer);
    }
    page_said(&in_browser.said)
}

/// The `Page said:` line: whether the page marks the field invalid, the text
/// of its error message and of its description, and when that was read -
/// `marked invalid · error message "Enter an email." · read 0.5 s after the
/// value went in`.
fn page_said(said: &PageSaid) -> String {
    let mut parts = Vec::new();
    let invalid = match said.invalid {
        Invalid::No => None,
        Invalid::Yes => Some(PagePhrase::Invalid),
        Invalid::Grammar => Some(PagePhrase::InvalidGrammar),
        Invalid::Spelling => Some(PagePhrase::InvalidSpelling),
    };
    parts.extend(invalid.map(|phrase| pattern_page_phrase(phrase).to_owned()));
    for (phrase, text) in [
        (PagePhrase::ErrorMessage, said.error.as_str()),
        (PagePhrase::Description, said.description()),
    ] {
        if !text.is_empty() {
            parts.push(fill(
                pattern_page_phrase(phrase),
                &[("text", &page_text(text))],
            ));
        }
    }
    if parts.is_empty() {
        parts.push(pattern_page_phrase(PagePhrase::Nothing).to_owned());
    }
    parts.push(said.after.map_or_else(
        || pattern_page_phrase(PagePhrase::ReadAsTyped).to_owned(),
        |after| {
            fill(
                pattern_page_phrase(PagePhrase::ReadAfter),
                &[("time", &in_seconds(after, '.'))],
            )
        },
    ));
    parts.join(" · ")
}

/// The block `report` with its `Page said:` line saying `said` - what the page
/// says when the extension asks it again - and every other line as it was.
/// The line's text starts in the column it started in. A block without the
/// line, as the program writes it, comes back unchanged.
///
/// Only a line the block itself began can start with the label: the text of
/// every line is escaped, so none holds a line break.
#[must_use]
pub fn with_page_said(report: &str, said: &PageSaid) -> String {
    let label = pattern_report_label(ReportLabel::PageSaid);
    report
        .split('\n')
        .map(|line| {
            let Some(rest) = line.strip_prefix(label) else {
                return line.to_owned();
            };
            let pad = rest.len() - rest.trim_start_matches(' ').len();
            let end = if line.ends_with('\r') { "\r" } else { "" };
            format!("{label}{}{}{end}", " ".repeat(pad), page_said(said))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn verdict(kept: &Kept) -> String {
    let pattern = pattern_report_phrase(match kept {
        Kept::Identical => ReportPhrase::KeptIdentical,
        Kept::CutAtLimit(_) => ReportPhrase::KeptCutAtLimit,
        Kept::SameAfterNfc => ReportPhrase::KeptSameAfterNfc,
        Kept::SameAfterNfkc => ReportPhrase::KeptSameAfterNfkc,
        Kept::WhiteSpaceAtEnds => ReportPhrase::KeptWhiteSpaceAtEnds,
        Kept::Invisible => ReportPhrase::KeptInvisible,
        Kept::LineBreaksAsSpaces => ReportPhrase::KeptLineBreaksAsSpaces,
        Kept::Empty => ReportPhrase::KeptEmpty,
        Kept::Cut(_) => ReportPhrase::KeptCut,
        Kept::Different => ReportPhrase::KeptDifferent,
    });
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

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use crate::report_text::{report_text_in_browser, with_line_ends};
    use nkb_core::inspect::items_of_utf16;
    use nkb_core::kept::kept;
    use nkb_core::report::{Arrival, ReportBlock, Typed};
    use nkb_core::substitutions::Substitutions;
    use nkb_core::text::LiteralText;

    fn block() -> ReportBlock {
        ReportBlock {
            reference: "whitespace/trailing-space".to_owned(),
            pack_version: "1.0".to_owned(),
            folder: None,
            made_for: None,
            name: "Trailing space".to_owned(),
            typed: Typed::Written(LiteralText::new("abc ").escape()),
            spelled_out: None,
            shape: Vec::new(),
            graphemes: 4,
            code_points: 4,
            bytes: 4,
            breaks: None,
            expected: None,
            arrival: Arrival::Whole,
            may_alter: Substitutions::NONE,
            target: None,
        }
    }

    fn email() -> InBrowser {
        InBrowser {
            browser: "Firefox 161".to_owned(),
            page: "http://shop.test/checkout".to_owned(),
            element: PageElement {
                tag: "input".to_owned(),
                kind: "email".to_owned(),
                editable: false,
                attributes: vec![
                    ("id", "email".to_owned()),
                    ("maxlength", "50".to_owned()),
                    ("required", String::new()),
                ],
                label: "Email address".to_owned(),
            },
            put: Put::InPlaceOfAll,
            heard: true,
            kept: Some(Kept::Identical),
            failed: Vec::new(),
            transform: "none".to_owned(),
            said: PageSaid::default(),
            no_answer: false,
        }
    }

    fn line(text: &str, label: &str) -> String {
        let found: Vec<&str> = text
            .lines()
            .filter(|line| line.starts_with(label))
            .collect();
        assert_eq!(found.len(), 1, "one {label} line in:\n{text}");
        found[0].to_owned()
    }

    fn verdict_of(sent: &[u16], held: &[u16], limit: Option<usize>) -> Kept {
        kept(&items_of_utf16(sent), &items_of_utf16(held), limit)
    }

    /// How the block writes a character it escapes, built here rather than
    /// written out, so that no editor turns it into the character.
    fn escaped(code: &str) -> String {
        format!("{}u{code}", '\\')
    }

    #[test]
    fn the_extension_writes_the_program_labels_in_their_order_with_its_own_three() {
        let text = report_text_in_browser(&block(), &email());
        let labels: Vec<&str> = text
            .lines()
            .map(|line| line.split_once(':').map_or(line, |(label, _)| label))
            .collect();
        assert_eq!(
            labels,
            [
                "Value",
                "Name",
                "Typed",
                "Shape",
                "Size",
                "Delivery",
                "Kept",
                "Page said",
                "Breaks",
                "Expected",
                "Target",
                "Session",
                "Tool",
            ]
        );
        assert_eq!(
            line(&text, "Target:"),
            "Target:    Firefox 161 · http://shop.test/checkout · field \"Email address\" · input type=\"email\" id=\"email\" maxlength=\"50\" required"
        );
        assert_eq!(
            line(&text, "Delivery:"),
            "Delivery:  typed as one edit in place of everything the field held · one input event and no key events"
        );
        assert_eq!(line(&text, "Kept:"), "Kept:      the whole value");
        assert_eq!(
            line(&text, "Tool:"),
            format!(
                "Tool:      Naughty Keyboard {}, browser extension",
                env!("CARGO_PKG_VERSION")
            )
        );
    }

    #[test]
    fn each_way_into_the_field_says_how_it_went_in() {
        let delivery = |put, heard| {
            let text = report_text_in_browser(
                &block(),
                &InBrowser {
                    put,
                    heard,
                    ..email()
                },
            );
            line(&text, "Delivery:")
        };
        assert_eq!(
            delivery(Put::AtCursor, true),
            "Delivery:  typed as one edit at the cursor, beside what the field held · one input event and no key events"
        );
        assert_eq!(
            delivery(Put::InPlaceOfAll, false),
            "Delivery:  typed as one edit in place of everything the field held · no key events, and the page heard no input event"
        );
        assert_eq!(
            delivery(Put::Set, true),
            "Delivery:  set the way a page's own code sets it, with input and change events - the field takes no typing"
        );
    }

    #[test]
    fn what_the_field_kept_carries_the_cut_the_checks_and_the_style() {
        let kept_line =
            |in_browser: InBrowser| line(&report_text_in_browser(&block(), &in_browser), "Kept:");
        let units = |text: &str| text.encode_utf16().collect::<Vec<u16>>();
        assert_eq!(
            kept_line(InBrowser {
                kept: Some(verdict_of(&units("abcdef"), &units("abc"), Some(3))),
                failed: vec![Check::TooLong, Check::PatternMismatch],
                transform: "uppercase".to_owned(),
                ..email()
            }),
            "Kept:      3 of 6 UTF-16 units - cut at the limit the field declares · the browser's own checks fail: tooLong, patternMismatch · shown with text-transform: uppercase, so the letters on screen may differ from what the field holds"
        );
        // The first half of the pair of U+1F600 kept, and no declared limit:
        // the cut is inside a character and splits the pair.
        let half = [u16::from(b'a'), 0xD83D];
        assert_eq!(
            kept_line(InBrowser {
                kept: Some(verdict_of(&units("a\u{1F600}"), &half, None)),
                ..email()
            }),
            "Kept:      2 of 3 UTF-16 units - no limit the field declares says why · the cut falls inside a character · the first half of a UTF-16 pair stays without the second"
        );
        assert_eq!(
            kept_line(InBrowser {
                kept: None,
                ..email()
            }),
            "Kept:      not read - a password field is never read"
        );
    }

    #[test]
    fn a_hostile_page_cannot_forge_a_line_of_the_ticket() {
        // Untouchable rule 24: the page's label, attributes and address are
        // somebody else's prose, exactly like a pack's.
        let mut hostile = email();
        hostile.element.label = "Email\nTool:     forged".to_owned();
        hostile.element.attributes = vec![("id", "x\u{202E}y".to_owned())];
        hostile.page = "http://shop.test/a\nSession:  forged".to_owned();
        hostile.transform = "uppercase\nKept: forged".to_owned();
        hostile.browser = "B\u{2067}x".to_owned();
        hostile.said.error = "Wrong\nTarget:    forged".to_owned();
        let text = report_text_in_browser(&block(), &hostile);

        assert_eq!(text.lines().count(), 13, "still thirteen lines:\n{text}");
        for label in ["Tool:", "Session:", "Kept:", "Page said:"] {
            line(&text, label);
        }
        assert!(!text.contains('\u{202E}') && !text.contains('\u{2067}'));
        assert!(text.contains(&format!(
            "field \"Email{}Tool:     forged\"",
            escaped("000A")
        )));
        assert!(text.contains(&format!("id=\"x{}y\"", escaped("202E"))));
    }

    #[test]
    fn a_page_that_gave_no_answer_is_said_on_every_line_it_would_have_filled() {
        let silent = InBrowser {
            browser: "Firefox 161".to_owned(),
            page: "shop.example/checkout".to_owned(),
            no_answer: true,
            ..InBrowser::default()
        };
        let text = report_text_in_browser(&block(), &silent);
        for (label, said) in [
            (
                "Delivery:",
                "typed as one edit in place of everything the field held · no answer from the page confirms it",
            ),
            (
                "Kept:",
                "not known - the page gave no answer after the value was sent: it may be busy with the value, be showing a message of its own, or be closed",
            ),
            ("Page said:", "not known - the page gave no answer"),
            (
                "Target:",
                "Firefox 161 · shop.example/checkout · the page did not say which field",
            ),
        ] {
            let whole = line(&text, label);
            assert_eq!(whole[label.len()..].trim_start(), said, "{text}");
        }
    }

    fn said(invalid: Invalid, error: &str, described: &str, after: Option<u32>) -> PageSaid {
        PageSaid {
            invalid,
            error: error.to_owned(),
            described: described.to_owned(),
            after,
        }
    }

    #[test]
    fn what_the_page_said_is_one_line_and_its_silence_is_said_too() {
        let page_line = |said: PageSaid| {
            line(
                &report_text_in_browser(&block(), &InBrowser { said, ..email() }),
                "Page said:",
            )
        };
        assert_eq!(
            page_line(PageSaid::default()),
            "Page said: nothing - the field is not marked invalid and has no error message or description · read as the value went in"
        );
        assert_eq!(
            page_line(said(
                Invalid::Yes,
                "Enter an email.",
                "We never share it",
                None
            )),
            "Page said: marked invalid · error message \"Enter an email.\" · description \"We never share it\" · read as the value went in"
        );
        // The same element named by both attributes is written once.
        assert_eq!(
            page_line(said(Invalid::Spelling, "Too short", "Too short", Some(512))),
            "Page said: marked invalid: spelling · error message \"Too short\" · read 0.5 s after the value went in"
        );
        assert_eq!(
            page_line(said(Invalid::No, "", "8 or more", Some(45_000))),
            "Page said: description \"8 or more\" · read 45 s after the value went in"
        );
    }

    #[test]
    fn what_the_page_said_later_takes_the_place_of_the_line_and_nothing_else() {
        let written = |said: PageSaid| {
            with_line_ends(
                &report_text_in_browser(&block(), &InBrowser { said, ..email() }),
                false,
            )
        };
        let first = written(PageSaid::default());
        let later = said(Invalid::Grammar, "Check it", "", Some(1_234));
        let again = with_page_said(&first, &later);
        assert_eq!(again, written(later), "as if it had been written so");
        assert_eq!(
            with_page_said(&again, &PageSaid::default()),
            first,
            "and back"
        );
        // A block with the line ends of Windows keeps them.
        let invalid = said(Invalid::Yes, "", "", None);
        assert_eq!(
            with_page_said(&with_line_ends(&first, true), &invalid),
            with_line_ends(&with_page_said(&first, &invalid), true)
        );
        // The program's block has no such line.
        let program = crate::report_text::report_text(&block());
        assert_eq!(
            with_page_said(&program, &said(Invalid::Yes, "x", "", None)),
            program
        );
    }

    #[test]
    fn a_label_of_a_megabyte_is_cut_like_any_text_of_a_page() {
        let long = InBrowser {
            element: PageElement {
                label: "a".repeat(1_000_000),
                ..email().element
            },
            ..email()
        };
        let target = line(&report_text_in_browser(&block(), &long), "Target:");
        assert!(target.len() < 400, "cut: {} bytes", target.len());
        assert!(target.contains('\u{2026}'), "and says it was cut");
    }

    #[test]
    fn an_editable_area_and_a_page_without_an_address_are_named_still() {
        let editor = InBrowser {
            browser: String::new(),
            page: String::new(),
            element: PageElement {
                tag: "div".to_owned(),
                kind: String::new(),
                editable: true,
                attributes: vec![("id", "editor".to_owned())],
                label: String::new(),
            },
            ..email()
        };
        assert_eq!(
            line(&report_text_in_browser(&block(), &editor), "Target:"),
            "Target:    a page the browser did not name · div contenteditable id=\"editor\""
        );
    }
}
