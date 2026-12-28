//! The words of the "Tools" window (`D207`, `ux-spec.md` 6 R): the inspector
//! of a text and the comparison of two.
//!
//! # Shared with `nkb tool`
//!
//! The verdict of a comparison and what an item that is not a character is
//! called are said by both faces, so they stand here once: `nkb tool compare`
//! prints [`verdict_sentence`], and both write a byte that is not UTF-8 with
//! [`bad_byte_name`] (through `character_cells`). The rest of what the command
//! line prints stays its own (`OBS-14`).
//!
//! # A count stands after its label
//!
//! `code points: 18`, never "18 code points": the window has no mechanism for
//! plurals (`D80`).

use nkb_app::Tool;
use nkb_core::compare::Verdict;
use nkb_core::hotkeys::Convention;
use nkb_core::inspect::{Normalized, alike_forms};
use nkb_core::normalization::Form;

use super::fill::fill;
use crate::language::said;
use crate::shortcuts::CONVENTION;

/// The words of the window that carry nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolsLabel {
    /// The window's title, which the system shows in the task switcher.
    Title,
    /// The heading in the window's header.
    Heading,
    /// The link in the palette's header that opens the window.
    Link,
    /// The tools, as the list at the left names them, with a line each.
    InspectName,
    InspectDetail,
    CompareName,
    CompareDetail,
    /// The boxes: the inspector's one, and the two of the comparison.
    TextBox,
    FirstBox,
    SecondBox,
    Paste,
    Clear,
    /// The facts beside the boxes.
    Length,
    Shape,
    Normalization,
    /// The shape of a text with nothing hard to see in it.
    NothingHidden,
    /// The heads of the list's columns. The name's carries the version of
    /// the standard, so it is a line of the window (`ToolsLine`), not a label.
    ColumnGrapheme,
    ColumnText,
    ColumnShown,
    ColumnCodePoint,
    ColumnCategory,
    ColumnUtf8,
    /// Which text a row of a change comes from, in the first column.
    FirstSide,
    SecondSide,
    /// The verdict, as its pill says it.
    PillIdentical,
    PillSameAfterNfc,
    PillSameAfterNfkc,
    PillWhiteSpaceAtEnds,
    PillInvisible,
    PillDifferent,
    /// The keys, and what they do here: the paste key, which the empty box
    /// names, and the footer's. The paste key and the key of the next tool
    /// have their names on a Mac.
    KeyPaste,
    KeyPasteMacOs,
    KeyNextTool,
    KeyNextToolMacOs,
    NextTool,
    KeyTab,
    OtherBox,
    ScrollList,
}

fn pattern_tools_label(label: ToolsLabel) -> &'static str {
    said!(match label {
        ToolsLabel::Title => "Naughty Keyboard - Tools",
        ToolsLabel::Heading => "Tools",
        ToolsLabel::Link => "Tools",
        ToolsLabel::InspectName => "Inspect a text",
        ToolsLabel::InspectDetail => "Every character: code point, name, size",
        ToolsLabel::CompareName => "Compare two texts",
        ToolsLabel::CompareDetail => "Identical, the same after normalization, or where not",
        ToolsLabel::TextBox => "Text",
        ToolsLabel::FirstBox => "First text",
        ToolsLabel::SecondBox => "Second text",
        ToolsLabel::Paste => "Paste",
        ToolsLabel::Clear => "Clear",
        ToolsLabel::Length => "Length",
        ToolsLabel::Shape => "Shape",
        ToolsLabel::Normalization => "Normalization",
        ToolsLabel::NothingHidden => "no invisible characters, no controls, no space at an end",
        ToolsLabel::ColumnGrapheme => "grapheme",
        ToolsLabel::ColumnText => "text",
        ToolsLabel::ColumnShown => "shown",
        ToolsLabel::ColumnCodePoint => "code point",
        ToolsLabel::ColumnCategory => "category",
        ToolsLabel::ColumnUtf8 => "UTF-8",
        ToolsLabel::FirstSide => "first",
        ToolsLabel::SecondSide => "second",
        ToolsLabel::PillIdentical => "identical",
        ToolsLabel::PillSameAfterNfc => "same after NFC",
        ToolsLabel::PillSameAfterNfkc => "same after NFKC",
        ToolsLabel::PillWhiteSpaceAtEnds => "white space at the ends",
        ToolsLabel::PillInvisible => "invisible characters",
        ToolsLabel::PillDifferent => "different",
        ToolsLabel::KeyPaste => "Ctrl+V",
        ToolsLabel::KeyPasteMacOs => "Command+V",
        ToolsLabel::KeyNextTool => "Ctrl+Tab",
        ToolsLabel::KeyNextToolMacOs => "Control+Tab",
        ToolsLabel::NextTool => "Next tool",
        ToolsLabel::KeyTab => "Tab",
        ToolsLabel::OtherBox => "The other box",
        ToolsLabel::ScrollList => "Scroll the list",
    })
}

/// A label of the window, ready to show.
#[must_use]
pub fn tools_label(label: ToolsLabel) -> &'static str {
    pattern_tools_label(match label {
        ToolsLabel::KeyPaste | ToolsLabel::KeyPasteMacOs => paste_key(),
        ToolsLabel::KeyNextTool | ToolsLabel::KeyNextToolMacOs => next_tool_key(),
        other => other,
    })
}

/// The paste key as the keyboard of this system names it.
const fn paste_key() -> ToolsLabel {
    paste_key_on(CONVENTION)
}

const fn paste_key_on(convention: Convention) -> ToolsLabel {
    match convention {
        Convention::MacOs => ToolsLabel::KeyPasteMacOs,
        Convention::Windows | Convention::Linux => ToolsLabel::KeyPaste,
    }
}

/// The key of the next tool as the keyboard of this system names it. On a
/// Mac it is Control, not Command: Command+Tab is the system's.
const fn next_tool_key() -> ToolsLabel {
    match CONVENTION {
        Convention::MacOs => ToolsLabel::KeyNextToolMacOs,
        Convention::Windows | Convention::Linux => ToolsLabel::KeyNextTool,
    }
}

/// A tool as the list at the left names it, and its line.
#[must_use]
pub fn tool_words(tool: Tool) -> (&'static str, &'static str) {
    let (name, detail) = match tool {
        Tool::Inspect => (ToolsLabel::InspectName, ToolsLabel::InspectDetail),
        Tool::Compare => (ToolsLabel::CompareName, ToolsLabel::CompareDetail),
    };
    (pattern_tools_label(name), pattern_tools_label(detail))
}

/// The verdict, as its pill says it.
#[must_use]
pub fn verdict_pill(verdict: Verdict) -> &'static str {
    pattern_tools_label(match verdict {
        Verdict::Identical => ToolsLabel::PillIdentical,
        Verdict::SameAfterNfc => ToolsLabel::PillSameAfterNfc,
        Verdict::SameAfterNfkc => ToolsLabel::PillSameAfterNfkc,
        Verdict::WhiteSpaceAtEnds => ToolsLabel::PillWhiteSpaceAtEnds,
        Verdict::Invisible => ToolsLabel::PillInvisible,
        Verdict::Different => ToolsLabel::PillDifferent,
    })
}

/// The verdict in one sentence, for a person who has never heard of
/// normalization: what is the same, and what a system would do with it. The
/// window and `nkb tool compare` say it alike.
fn pattern_verdict(verdict: Verdict) -> &'static str {
    said!(match verdict {
        Verdict::Identical => "The texts are identical.",
        Verdict::SameAfterNfc => {
            "The texts differ, but are the same after NFC: the same characters, written with different code points. A system that normalizes to NFC or NFD stores them as one text."
        }
        Verdict::SameAfterNfkc => {
            "The texts differ, and are the same only after NFKC: one has compatibility characters, such as fullwidth letters, ligatures or superscripts, where the other has plain ones."
        }
        Verdict::WhiteSpaceAtEnds => {
            "The texts differ only in white space at the start or the end."
        }
        Verdict::Invisible => "The texts differ only in characters that cannot be seen.",
        Verdict::Different => "The texts are different.",
    })
}

/// The verdict in one sentence, ready to show.
#[must_use]
pub fn verdict_sentence(verdict: Verdict) -> &'static str {
    pattern_verdict(verdict)
}

/// A line of the window that carries something, or says what to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ToolsLine {
    /// What the empty box invites, with the paste key of this system.
    Placeholder,
    /// What the browser did to the line ends of a paste, in the extension.
    EvenedLineEnds,
    /// The head of the name column, with the version of the standard.
    ColumnName,
    BadBytes,
    LoneSurrogates,
    /// The forms that change the text, and how long it is in them.
    FormsChange,
    /// The forms that leave the text as it is.
    FormsKeep,
    /// Where the list stands while the inspector's box is empty.
    InspectEmpty,
    /// Where the verdict stands while a box of the comparison is empty.
    CompareEmpty,
    FirstMissing,
    SecondMissing,
    /// The head of a change: where it is in each text.
    BothAt,
    OnlyFirst,
    OnlySecond,
    TooManyChanges,
    /// What an item that is not a character is called in the name column.
    BadByteName,
    LoneSurrogateName,
    /// What came of a paste, in the status line.
    Reading,
    NoText,
    TooLong,
    Busy,
    NotUtf8,
    Failed,
    Stopped,
    /// A key typed into a full box.
    Full,
}

fn pattern_tools_line(line: ToolsLine) -> &'static str {
    said!(match line {
        ToolsLine::Placeholder => "Type here, or paste with {key}",
        ToolsLine::EvenedLineEnds => {
            "Firefox on Windows and macOS makes every line end of a paste an LF, so an LF here may have been a CR LF or a CR in the text you copied."
        }
        ToolsLine::ColumnName => "name, Unicode {version}",
        ToolsLine::BadBytes => "bytes that are not UTF-8: {count}",
        ToolsLine::LoneSurrogates => "lone surrogates: {count}",
        ToolsLine::FormsChange => "{forms}: changes it, code points: {code_points}",
        ToolsLine::FormsKeep => "{forms}: no change",
        ToolsLine::InspectEmpty => "Type or paste a text to see its characters.",
        ToolsLine::CompareEmpty => "Type or paste two texts to compare them.",
        ToolsLine::FirstMissing => "Type or paste the first text to compare the two.",
        ToolsLine::SecondMissing => "Type or paste the second text to compare the two.",
        ToolsLine::BothAt => "At {first} in the first text and {second} in the second",
        ToolsLine::OnlyFirst => "Only in the first text, at {position}",
        ToolsLine::OnlySecond => "Only in the second text, at {position}",
        ToolsLine::TooManyChanges => {
            "Too many differences to list. The first is at position {position}."
        }
        ToolsLine::BadByteName => "(a byte that is not UTF-8)",
        ToolsLine::LoneSurrogateName => "{label} (a lone surrogate)",
        ToolsLine::Reading => "Reading the clipboard.",
        ToolsLine::NoText => "The clipboard holds no text, so nothing was pasted.",
        ToolsLine::TooLong => {
            "Nothing was pasted: with the text in the clipboard, the box would hold more than {most} code points."
        }
        ToolsLine::Busy => {
            "Another program is using the clipboard, so nothing was pasted. Paste again in a moment."
        }
        ToolsLine::NotUtf8 => {
            "The text in the clipboard is not valid UTF-8, so nothing was pasted. To see its bytes, save it to a file and give the file to nkb tool inspect --file."
        }
        ToolsLine::Failed => "The clipboard could not be read: {detail}. Nothing was pasted.",
        ToolsLine::Stopped => {
            "Reading the clipboard stopped without an answer, so nothing was pasted."
        }
        ToolsLine::Full => "The box is full: it holds {most} code points at most.",
    })
}

/// What the empty box invites, with the paste key of this system.
#[must_use]
pub fn box_placeholder() -> String {
    box_placeholder_on(CONVENTION)
}

/// The same with the paste key of `convention`'s system: the extension's
/// module is one build for every system, and hears which one it runs on.
#[must_use]
pub fn box_placeholder_on(convention: Convention) -> String {
    fill(
        pattern_tools_line(ToolsLine::Placeholder),
        &[("key", pattern_tools_label(paste_key_on(convention)))],
    )
}

/// What stands under a box of the extension's window that holds a paste whose
/// line ends the browser changed before it handed the text over.
#[must_use]
pub fn evened_line_ends() -> &'static str {
    pattern_tools_line(ToolsLine::EvenedLineEnds)
}

/// The head of the name column: `name, Unicode 17.0.0`.
#[must_use]
pub fn name_column(version: &str) -> String {
    fill(
        pattern_tools_line(ToolsLine::ColumnName),
        &[("version", version)],
    )
}

/// What a text holds apart from its characters, one phrase each, nothing
/// when it holds neither.
#[must_use]
pub fn broken_items(bad_bytes: usize, lone_surrogates: usize) -> Vec<String> {
    [
        (ToolsLine::BadBytes, bad_bytes),
        (ToolsLine::LoneSurrogates, lone_surrogates),
    ]
    .into_iter()
    .filter(|(_, count)| *count > 0)
    .map(|(line, count)| fill(pattern_tools_line(line), &[("count", &count.to_string())]))
    .collect()
}

/// What the four normalization forms do to a text, the forms with the same
/// effect together: `NFC, NFKC: changes it, code points: 18 · NFD, NFKD: no
/// change`.
#[must_use]
pub fn normalization_line(normalization: &[Normalized; 4]) -> String {
    alike_forms(normalization)
        .into_iter()
        .map(|(done, forms)| {
            let forms = forms
                .into_iter()
                .map(Form::name)
                .collect::<Vec<_>>()
                .join(", ");
            if done.changes {
                fill(
                    pattern_tools_line(ToolsLine::FormsChange),
                    &[
                        ("forms", &forms),
                        ("code_points", &done.code_points.to_string()),
                    ],
                )
            } else {
                fill(
                    pattern_tools_line(ToolsLine::FormsKeep),
                    &[("forms", &forms)],
                )
            }
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

/// What stands where the list is while the inspector's box is empty.
#[must_use]
pub fn inspect_empty() -> &'static str {
    pattern_tools_line(ToolsLine::InspectEmpty)
}

/// What stands where the verdict is while a box of the comparison is empty:
/// what to do, for both boxes or for the one still empty.
#[must_use]
pub fn compare_waiting(first_empty: bool, second_empty: bool) -> &'static str {
    pattern_tools_line(match (first_empty, second_empty) {
        (true, false) => ToolsLine::FirstMissing,
        (false, true) => ToolsLine::SecondMissing,
        (true, true) | (false, false) => ToolsLine::CompareEmpty,
    })
}

/// The head of one change, by where it starts in each text, counting from 1.
/// `None` for a text the change puts nothing of.
#[must_use]
pub fn change_heading(first: Option<usize>, second: Option<usize>) -> String {
    let at = |position: usize| position.to_string();
    match (first, second) {
        (Some(first), Some(second)) => fill(
            pattern_tools_line(ToolsLine::BothAt),
            &[("first", &at(first)), ("second", &at(second))],
        ),
        (Some(position), None) => fill(
            pattern_tools_line(ToolsLine::OnlyFirst),
            &[("position", &at(position))],
        ),
        (None, Some(position)) => fill(
            pattern_tools_line(ToolsLine::OnlySecond),
            &[("position", &at(position))],
        ),
        (None, None) => String::new(),
    }
}

/// Where the list of changes stands when the texts differ too much to list
/// one: where the first difference is, counting from 1.
#[must_use]
pub fn too_many_changes(position: usize) -> String {
    fill(
        pattern_tools_line(ToolsLine::TooManyChanges),
        &[("position", &position.to_string())],
    )
}

/// What a byte that is not UTF-8 is called where a name would stand.
#[must_use]
pub fn bad_byte_name() -> &'static str {
    pattern_tools_line(ToolsLine::BadByteName)
}

/// What a lone surrogate is called where a name would stand, after its code
/// point label.
#[must_use]
pub fn lone_surrogate_name(label: &str) -> String {
    fill(
        pattern_tools_line(ToolsLine::LoneSurrogateName),
        &[("label", label)],
    )
}

/// What came of a paste that put nothing in the box.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PasteNote<'a> {
    /// The clipboard is being read, and that takes a while.
    Reading,
    NoText,
    /// The box would hold more than `most` items.
    TooLong {
        most: usize,
    },
    Busy,
    /// The text in the clipboard is not valid UTF-8, and this system gives it
    /// only as UTF-8.
    NotUtf8,
    Failed {
        detail: &'a str,
    },
    /// The read of the clipboard ended without an answer.
    Stopped,
    /// A key typed into a box that holds `most` items already.
    Full {
        most: usize,
    },
}

/// The line the status line says about a paste, or a key, that put nothing
/// in the box.
#[must_use]
pub fn paste_note(note: &PasteNote<'_>) -> String {
    match note {
        PasteNote::Reading => pattern_tools_line(ToolsLine::Reading).to_owned(),
        PasteNote::NoText => pattern_tools_line(ToolsLine::NoText).to_owned(),
        PasteNote::Busy => pattern_tools_line(ToolsLine::Busy).to_owned(),
        PasteNote::NotUtf8 => pattern_tools_line(ToolsLine::NotUtf8).to_owned(),
        PasteNote::Stopped => pattern_tools_line(ToolsLine::Stopped).to_owned(),
        PasteNote::TooLong { most } => fill(
            pattern_tools_line(ToolsLine::TooLong),
            &[("most", &most.to_string())],
        ),
        PasteNote::Full { most } => fill(
            pattern_tools_line(ToolsLine::Full),
            &[("most", &most.to_string())],
        ),
        PasteNote::Failed { detail } => {
            fill(pattern_tools_line(ToolsLine::Failed), &[("detail", detail)])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nkb_core::inspect::{items_of_utf8, summary};

    #[test]
    fn every_tool_has_a_name_and_a_line_of_its_own() {
        let words: Vec<(&str, &str)> = Tool::ALL.into_iter().map(tool_words).collect();
        assert_eq!(
            words,
            [
                ("Inspect a text", "Every character: code point, name, size"),
                (
                    "Compare two texts",
                    "Identical, the same after normalization, or where not"
                )
            ]
        );
    }

    #[test]
    fn the_keys_are_named_as_this_system_names_them() {
        let (paste, next) = match CONVENTION {
            Convention::MacOs => ("Command+V", "Control+Tab"),
            Convention::Windows | Convention::Linux => ("Ctrl+V", "Ctrl+Tab"),
        };
        assert_eq!(tools_label(ToolsLabel::KeyPaste), paste);
        assert_eq!(tools_label(ToolsLabel::KeyPasteMacOs), paste);
        assert_eq!(tools_label(ToolsLabel::KeyNextTool), next);
        assert_eq!(
            box_placeholder(),
            format!("Type here, or paste with {paste}")
        );
        assert_eq!(
            box_placeholder_on(Convention::MacOs),
            "Type here, or paste with Command+V"
        );
        assert_eq!(
            box_placeholder_on(Convention::Linux),
            "Type here, or paste with Ctrl+V"
        );
    }

    #[test]
    fn every_verdict_has_a_pill_and_a_sentence_of_its_own() {
        let verdicts = [
            Verdict::Identical,
            Verdict::SameAfterNfc,
            Verdict::SameAfterNfkc,
            Verdict::WhiteSpaceAtEnds,
            Verdict::Invisible,
            Verdict::Different,
        ];
        let pills: Vec<&str> = verdicts.into_iter().map(verdict_pill).collect();
        let sentences: Vec<&str> = verdicts.into_iter().map(verdict_sentence).collect();
        for (at, (pill, sentence)) in pills.iter().zip(&sentences).enumerate() {
            assert!(!pills[..at].contains(pill), "{pill}");
            assert!(!sentences[..at].contains(sentence), "{sentence}");
            assert!(sentence.ends_with('.'), "{sentence}");
        }
    }

    #[test]
    fn forms_with_the_same_effect_are_said_together() {
        let counted = summary(&items_of_utf8("e\u{301}\u{FF21}".as_bytes()));
        assert_eq!(
            normalization_line(&counted.normalization),
            "NFC, NFKC: changes it, code points: 2 \u{b7} NFD: no change \u{b7} NFKD: changes it, code points: 3"
        );
        let plain = summary(&items_of_utf8(b"abc"));
        assert_eq!(
            normalization_line(&plain.normalization),
            "NFC, NFD, NFKC, NFKD: no change"
        );
    }

    #[test]
    fn only_what_a_text_holds_apart_is_named() {
        assert!(broken_items(0, 0).is_empty());
        assert_eq!(
            broken_items(2, 0),
            ["bytes that are not UTF-8: 2".to_owned()]
        );
        assert_eq!(
            broken_items(1, 3),
            [
                "bytes that are not UTF-8: 1".to_owned(),
                "lone surrogates: 3".to_owned()
            ]
        );
    }

    #[test]
    fn a_change_is_headed_by_where_it_stands_in_each_text() {
        assert_eq!(
            change_heading(Some(4), Some(5)),
            "At 4 in the first text and 5 in the second"
        );
        assert_eq!(
            change_heading(Some(7), None),
            "Only in the first text, at 7"
        );
        assert_eq!(
            change_heading(None, Some(1)),
            "Only in the second text, at 1"
        );
    }

    #[test]
    fn the_comparison_says_which_box_still_waits() {
        let waiting: Vec<&str> = [(true, true), (true, false), (false, true)]
            .into_iter()
            .map(|(first, second)| compare_waiting(first, second))
            .collect();
        assert_eq!(
            waiting,
            [
                "Type or paste two texts to compare them.",
                "Type or paste the first text to compare the two.",
                "Type or paste the second text to compare the two."
            ]
        );
    }

    #[test]
    fn every_paste_note_has_a_sentence_with_every_place_filled() {
        let notes = [
            PasteNote::Reading,
            PasteNote::NoText,
            PasteNote::TooLong { most: 65_536 },
            PasteNote::Busy,
            PasteNote::NotUtf8,
            PasteNote::Failed {
                detail: "the display went away",
            },
            PasteNote::Stopped,
            PasteNote::Full { most: 65_536 },
        ];
        let said: Vec<String> = notes.iter().map(paste_note).collect();
        for (at, sentence) in said.iter().enumerate() {
            assert!(!sentence.contains(['{', '}']), "{sentence}");
            assert!(!said[..at].contains(sentence), "{sentence}");
        }
        assert_eq!(
            paste_note(&PasteNote::Failed {
                detail: "the display went away"
            }),
            "The clipboard could not be read: the display went away. Nothing was pasted."
        );
    }
}
