//! What the palette says after one action (`ux-spec.md` 6 A): a sentence for
//! every [`Message`], and the three that name an action where the desktop gave no
//! shortcut to name.

use nkb_app::advance_sequence::Message;
use nkb_core::hotkeys::{Bindings, HotkeyAction};
use nkb_core::text::{SHOWN_NAME, shown_prose};

use super::foreign::code_point;
use super::generator::{Printed, printed_by};
use super::palette::{PaletteLabel, label, pattern_palette_label};
use super::stop::stop_reason;
use super::{action_name, causes, chord_text, fill, substitutions};
use crate::language::said;

/// The pattern for one message key. `ux-spec.md` 6, section A, byte for byte.
///
/// 🔴 The two sentences that enter clipboard mode say the tester's clipboard is
/// replaced, and they are the only place that says it: `ux-spec.md` 12 item 2
/// warns once and never restores. They arrived with the clipboard route itself
/// (`D71`) and not a day before - a sentence telling a tester to press paste,
/// written while nothing put a value on the clipboard, would have pasted
/// whatever was there before.
fn pattern_message(message: &Message) -> &'static str {
    said!(match message {
        Message::NoDirectRoute { .. } => {
            "This version cannot type into other applications on {system}, so values now go to your clipboard, replacing what you had copied. Press your paste shortcut to insert each one."
        }
        // `D138`, ux-spec.md 6 A. The macOS permission, named as the person finds it.
        Message::NeedsPermission => {
            "macOS has not allowed Naughty Keyboard to type for you, so values now go to your clipboard, replacing what you had copied. Press your paste shortcut to insert each one, or turn Naughty Keyboard on in System Settings, Privacy and Security, Accessibility so it can type."
        }
        Message::ClipboardMode => {
            "Clipboard mode: each value goes to your clipboard, replacing what you had copied. Press your paste shortcut to insert each one."
        }
        Message::ClipboardModeOff => {
            "Clipboard mode is off: from the next press, each value is typed into the field."
        }
        Message::HigherPrivileges => {
            "This window runs with higher privileges than Naughty Keyboard, so the system blocks typing into it - values for it now go to your clipboard, replacing what you had copied. Press your paste shortcut to insert each one, or start Naughty Keyboard with the same privileges."
        }
        Message::NoTextField => {
            "The system says that the keyboard is not in a text field, so nothing was sent - keys there could press buttons or act on list items. Click into the field and press the shortcut again."
        }
        Message::ClearingSkipped => {
            "Not cleared first: the system does not say that this is a text field, and outside one the clearing keys could change something else. The value was added to what was already there."
        }
        Message::ClearingSkippedInTerminal => {
            "Not cleared first: this is a terminal, where the clearing keys go to the program running in it and could do more than clear the line. The value was added to what was already there."
        }
        // `D125`, `D139`, ux-spec.md 6 A. `{cause}` is the program's own, per system.
        Message::ClearingSkippedNoKeys => {
            "Not cleared first: this version cannot press the clearing keys on this system yet, so the value was added to what was already there."
        }
        Message::ClearingSkippedClosedToAccessibility => {
            "Not cleared first: this window does not tell the system what is inside it, so the clearing keys could change more than the field, and the value was added to what was already there. {cause}"
        }
        // `OBS-258`, ux-spec.md 6 A. The cause is time, so the sentence says a later press may do.
        Message::ClearingSkippedUnanswered => {
            "Not cleared first: the system did not say in time where the keyboard is, so the clearing keys could change more than the field, and the value was added to what was already there. An application that is busy, or has just opened a page, answers late, so the next press may find it ready."
        }
        // `D139`, ux-spec.md 6 A. The settings are macOS's own, named as the person finds them.
        Message::MayBeAltered(_) => {
            "The system's text substitutions may have changed what went in: {what}. To type exactly what is shown, switch them off in System Settings, Keyboard, Text Input, Edit."
        }
        Message::ClipboardBusy => {
            "Another application is holding the clipboard, so the value was not placed on it. Press the shortcut again in a moment."
        }
        // `D157`. On X11 one send at a time types on a display.
        Message::TypingBusy => {
            "Another Naughty Keyboard send is still typing on this display, so the value was not typed. Press the shortcut again once it has finished."
        }
        Message::ClipboardFailed { .. } => {
            "The value was not placed on the clipboard: {detail}. The counter did not move, so the same shortcut tries this value again."
        }
        Message::NotForClipboard { .. } => {
            "Value \"{name}\" contains {character}, where clipboard text would be cut short, so it was not placed on the clipboard. It arrives whole only when it is sent by keyboard."
        }
        // `OBS-236`. The keys and the input method of Linux refuse it by name.
        Message::CannotType { .. } => {
            "Value \"{name}\" contains {character}, which this system cannot type, so nothing was typed."
        }
        Message::NoTarget => "The target window is gone. Click into a field and try again.",
        Message::Interrupted { .. } => {
            "Stopped after {sent} of {expected} UTF-16 units: {reason}. The field holds a partial value - clear it before the next test."
        }
        // `D158`. The count is a floor: keys were still on their way.
        Message::InFlight { .. } => {
            "Stopped after {sent} of {expected} UTF-16 units: {reason}. More of the value may still arrive, so check the field and clear it before the next test."
        }
        Message::NothingArrived { .. } => {
            "Nothing reached the field: {reason}. The counter did not move, so the same shortcut tries this value again."
        }
        Message::ClearedThenNothingArrived { .. } => {
            "The field was cleared, but none of the value reached it: {reason}. The counter did not move, so the same shortcut tries this value again."
        }
        Message::NotPaced => {
            "It is not known how fast this application takes keys, so characters may be missing if it was busy. Check the field before testing."
        }
        Message::HandedOver => {
            "The value was handed to the desktop's input method, which gives it to whatever has the keyboard focus. Check the field before testing."
        }
        Message::NotepadSpellCheck => {
            "Notepad drops or changes some characters typed by a program while its Spell check is on. Check the field, or turn off Spell check in Notepad's settings before testing."
        }
        Message::EndOfPack { .. } => "End of pack ({total}/{total}). Press again to start over.",
        Message::AtFirstValue { .. } => "Already at the first value (1/{total}).",
        Message::NothingBefore => "Nothing to go back to: value 1 is the first of this pack.",
        Message::NothingToRepeat => "Nothing to repeat: value 1 of this pack is the next one.",
        Message::CounterKept { .. } => {
            "New field - the counter is still at {done}/{total}. Press {shortcut} to start this pack from the beginning."
        }
        Message::NoPack => {
            "No pack is chosen, so there is nothing to send. Press {shortcut} to choose one."
        }
        Message::ModifierHeld { .. } => {
            "{key} is still held down, so nothing was sent. Release it and press the shortcut again."
        }
        Message::CapsLockOn => {
            "Caps Lock is on, so nothing was sent - many applications would turn the letters into capitals. Turn it off and press the shortcut again."
        }
        Message::ClearingFailed => {
            "The field could not be cleared, so nothing was sent. It may hold part of its old content - check it before trying again."
        }
        Message::ValueTooLarge { .. } => {
            "Value \"{name}\" describes more text than the program can hold, so it was not sent. This is a fault in the program, not in the pack."
        }
        Message::Unhandled { .. } => {
            "\"{action}\" is not part of this version yet, so nothing happened. The palette keeps its shortcut, so another application cannot take it."
        }
        Message::PressedWhileBusy { .. } => {
            "\"{action}\" was pressed while the previous value was still being sent, so it was ignored. Press it again."
        }
        Message::ReportCopied { .. } => {
            "Report block for \"{name}\" copied. Paste it into the ticket."
        }
        Message::NothingToReport => {
            "Nothing has been sent yet, so there is no report block to copy. Send a value first."
        }
        Message::ReportBusy => {
            "Another application is holding the clipboard, so the report block was not copied. Press {shortcut} again in a moment."
        }
        Message::ReportFailed { .. } => {
            "The report block was not copied: {detail}. The same facts are printed by: {command}"
        }
        Message::ValueCopied { .. } => {
            "Value \"{name}\" is on the clipboard. Paste it where you need it - the counter did not move."
        }
        Message::CopyBusy => {
            "Another application is holding the clipboard, so the value was not copied. Click {button} again in a moment."
        }
        Message::CopyFailed { .. } => {
            "The value was not copied: {detail}. The same value is printed by: {command}"
        }
        Message::CopyGone => {
            "That value is not in the pack in use any more, so nothing was copied. Click {button} beside the value on screen now."
        }
    })
}

/// What the palette says about one message, ready to show.
///
/// `bindings` are the shortcuts in effect, for the sentences that name one. A
/// value is named by its name, the one every window shows, and never by its
/// identifier, which the tester meets only in the report block (`UX-GUI-105`).
#[must_use]
pub fn message(message: &Message, bindings: &Bindings) -> String {
    if let Some(line) = message_without_key(message, bindings) {
        return line;
    }
    let pattern = pattern_message(message);
    match message {
        Message::ClipboardMode
        | Message::ClipboardModeOff
        | Message::NeedsPermission
        | Message::HigherPrivileges
        | Message::NoTextField
        | Message::CapsLockOn
        | Message::ClearingSkipped
        | Message::ClearingSkippedInTerminal
        | Message::ClearingSkippedNoKeys
        | Message::ClearingSkippedUnanswered
        | Message::ClipboardBusy
        | Message::TypingBusy
        | Message::NoTarget
        | Message::ClearingFailed
        | Message::NotPaced
        | Message::HandedOver
        | Message::NotepadSpellCheck
        | Message::NothingBefore
        | Message::NothingToRepeat
        | Message::NothingToReport => pattern.to_owned(),
        Message::NoDirectRoute { system } => fill(pattern, &[("system", system)]),
        Message::MayBeAltered(services) => substitutions::sentence(pattern, *services),
        Message::ClearingSkippedClosedToAccessibility => {
            fill(pattern, &[("cause", causes::closed_window())])
        }
        Message::ClipboardFailed { detail } => fill(pattern, &[("detail", detail)]),
        Message::NotForClipboard { name, character } | Message::CannotType { name, character } => {
            fill(
                pattern,
                &[
                    ("name", &shown_prose(name, SHOWN_NAME)),
                    // As a code point, never the character itself: the one these
                    // name today is U+0000, and a NUL in the palette's own
                    // sentence would cut the sentence short the same way.
                    ("character", &code_point(*character)),
                ],
            )
        }
        Message::Interrupted {
            units_sent,
            units_expected,
            reason,
        }
        | Message::InFlight {
            units_sent,
            units_expected,
            reason,
        } => fill(
            pattern,
            &[
                ("sent", &units_sent.to_string()),
                ("expected", &units_expected.to_string()),
                ("reason", &stop_reason(*reason)),
            ],
        ),
        Message::NothingArrived { reason } | Message::ClearedThenNothingArrived { reason } => {
            fill(pattern, &[("reason", &stop_reason(*reason))])
        }
        Message::EndOfPack { total } | Message::AtFirstValue { total } => {
            fill(pattern, &[("total", &total.to_string())])
        }
        Message::CounterKept { done, total } => fill(
            pattern,
            &[
                ("done", &done.to_string()),
                ("total", &total.to_string()),
                ("shortcut", &chord_text(bindings, HotkeyAction::RestartPack)),
            ],
        ),
        // `UX-GUI-014`: the main window, by its shortcut in effect, where a
        // pack is chosen since K3 - not a restart with a name the tester at
        // the desktop has no command line to type.
        Message::NoPack => fill(
            pattern,
            &[("shortcut", &chord_text(bindings, HotkeyAction::OpenPacks))],
        ),
        Message::ModifierHeld { key } => fill(pattern, &[("key", key)]),
        // A name is a pack's prose, and a pack may come from a stranger's
        // folder: shown as the windows show it, escaped and cut.
        Message::ValueTooLarge { name }
        | Message::ReportCopied { name }
        | Message::ValueCopied { name } => {
            fill(pattern, &[("name", &shown_prose(name, SHOWN_NAME))])
        }
        Message::Unhandled { action } | Message::PressedWhileBusy { action } => {
            fill(pattern, &[("action", action_name(*action))])
        }
        Message::ReportBusy => fill(
            pattern,
            &[("shortcut", &chord_text(bindings, HotkeyAction::CopyReport))],
        ),
        Message::ReportFailed { detail, source } => fill(
            pattern,
            &[
                ("detail", detail),
                ("command", &printed_by(source, Printed::Facts)),
            ],
        ),
        // The button's own words, so the sentence and the button cannot drift.
        Message::CopyBusy | Message::CopyGone => {
            fill(pattern, &[("button", label(PaletteLabel::Copy))])
        }
        Message::CopyFailed { detail, source } => fill(
            pattern,
            &[
                ("detail", detail),
                ("command", &printed_by(source, Printed::Value)),
            ],
        ),
    }
}

/// The sentence of `message` that names a shortcut, for the one case where the
/// table cannot name it: the desktop that chooses the chords gave none for the
/// action, or gave it in words the palette does not read (`D145` point 69,
/// `OBS-225`). The sentence then names the action and claims no key. `None` for
/// every other message, and for these three while their shortcut can be named - the
/// caller says it as it always did.
fn message_without_key(message: &Message, bindings: &Bindings) -> Option<String> {
    let (label, action, counter) = match message {
        Message::CounterKept { done, total } => (
            PaletteLabel::CounterKeptUnnamed,
            HotkeyAction::RestartPack,
            (done.to_string(), total.to_string()),
        ),
        Message::NoPack => (
            PaletteLabel::NoPackUnnamed,
            HotkeyAction::OpenPacks,
            (String::new(), String::new()),
        ),
        Message::ReportBusy => (
            PaletteLabel::ReportBusyUnnamed,
            HotkeyAction::CopyReport,
            (String::new(), String::new()),
        ),
        _ => return None,
    };
    if bindings.named(action).is_some() {
        return None;
    }
    Some(fill(
        pattern_palette_label(label),
        &[
            ("done", &counter.0),
            ("total", &counter.1),
            ("action", action_name(action)),
        ],
    ))
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::i18n::substitutions::substitution_names;
    use crate::shortcuts::default_bindings as defaults;
    use nkb_app::advance_sequence::ValueSource;
    use nkb_app::ports::StopReason;
    use nkb_core::substitutions::Substitutions;
    use nkb_core::text::is_unseen;

    /// The sentence of every message, for the rules that hold for all sentences:
    /// with every shortcut named, and for a palette that can name none.
    pub(in crate::i18n) fn every_sentence() -> Vec<String> {
        [defaults(), defaults().unnamed(&HotkeyAction::ALL)]
            .iter()
            .flat_map(|bindings| {
                every_message()
                    .into_iter()
                    .map(|key| message(&key, bindings))
            })
            .collect()
    }

    /// One of every message, with arguments chosen so the test can check the
    /// substitution as well as the sentence.
    ///
    /// The COMPLETENESS of this list is not what makes the module complete - the
    /// compiler does that, by refusing a `pattern_message` that misses a
    /// variant. This list exists so the CONTENT of each sentence is checked, and
    /// it is kept honest by `every_message_variant_is_listed_here` below.
    fn every_message() -> Vec<Message> {
        vec![
            Message::NoDirectRoute {
                system: "macOS".to_owned(),
            },
            Message::ClipboardMode,
            Message::ClipboardModeOff,
            Message::NeedsPermission,
            Message::HigherPrivileges,
            Message::NoTextField,
            Message::ClearingSkipped,
            Message::ClearingSkippedInTerminal,
            Message::ClearingSkippedNoKeys,
            Message::ClearingSkippedClosedToAccessibility,
            Message::ClearingSkippedUnanswered,
            Message::MayBeAltered(Substitutions {
                capitalization: true,
                period: true,
                ..Substitutions::NONE
            }),
            Message::ClipboardBusy,
            Message::TypingBusy,
            Message::ClipboardFailed {
                detail: "the display went away".to_owned(),
            },
            Message::NotForClipboard {
                name: "Zero byte in text".to_owned(),
                character: '\0',
            },
            Message::CannotType {
                name: "Zero byte in text".to_owned(),
                character: '\0',
            },
            Message::NoTarget,
            Message::Interrupted {
                units_sent: 12480,
                units_expected: 100_000,
                reason: StopReason::NotTaking,
            },
            Message::InFlight {
                units_sent: 0,
                units_expected: 64,
                reason: StopReason::NotTaking,
            },
            Message::NothingArrived {
                reason: StopReason::Dropped,
            },
            Message::ClearedThenNothingArrived {
                reason: StopReason::FocusMoved,
            },
            Message::NotPaced,
            Message::HandedOver,
            Message::NotepadSpellCheck,
            Message::EndOfPack { total: 34 },
            Message::AtFirstValue { total: 34 },
            Message::NothingBefore,
            Message::NothingToRepeat,
            Message::CounterKept { done: 7, total: 34 },
            Message::NoPack,
            Message::ModifierHeld {
                key: "Ctrl".to_owned(),
            },
            Message::ClearingFailed,
            Message::CapsLockOn,
            Message::ValueTooLarge {
                name: "100000 characters".to_owned(),
            },
            Message::Unhandled {
                action: HotkeyAction::CopyReport,
            },
            Message::PressedWhileBusy {
                action: HotkeyAction::NextValue,
            },
            Message::ReportCopied {
                name: "No-break space".to_owned(),
            },
            Message::NothingToReport,
            Message::ReportBusy,
            Message::ReportFailed {
                detail: "the clipboard is not available".to_owned(),
                source: ValueSource::Pack("whitespace".to_owned()),
            },
            Message::ValueCopied {
                name: "No-break space".to_owned(),
            },
            Message::CopyBusy,
            Message::CopyFailed {
                detail: "the clipboard is not available".to_owned(),
                source: ValueSource::Pack("whitespace".to_owned()),
            },
            Message::CopyGone,
        ]
    }

    /// Each variant's slot in [`every_message`].
    ///
    /// 🔴 Exhaustive on purpose - no `_` arm - and that is the whole guard. Until
    /// 2026-09-23 the test below compared the list's length with a number
    /// written beside it, and four new variants went in with both unchanged and
    /// the test green: it counted its own list, never the variants. Now a new
    /// variant stops this file compiling until it has a slot, and the test then
    /// demands the list fill that slot.
    fn slot(message: &Message) -> usize {
        match message {
            Message::NoDirectRoute { .. } => 0,
            Message::ClipboardMode => 15,
            Message::ClipboardBusy => 16,
            Message::ClipboardFailed { .. } => 17,
            Message::NotForClipboard { .. } => 18,
            Message::HigherPrivileges => 19,
            Message::NoTextField => 20,
            Message::ClearingSkipped => 21,
            Message::ClearingSkippedInTerminal => 22,
            Message::NoTarget => 1,
            Message::Interrupted { .. } => 2,
            Message::EndOfPack { .. } => 3,
            Message::CounterKept { .. } => 4,
            Message::NoPack => 5,
            Message::ModifierHeld { .. } => 6,
            Message::ClearingFailed => 7,
            Message::ValueTooLarge { .. } => 8,
            Message::Unhandled { .. } => 9,
            Message::PressedWhileBusy { .. } => 10,
            Message::ReportCopied { .. } => 11,
            Message::NothingToReport => 12,
            Message::ReportBusy => 13,
            Message::ReportFailed { .. } => 14,
            Message::NothingArrived { .. } => 23,
            Message::ClearedThenNothingArrived { .. } => 24,
            Message::NotPaced => 25,
            Message::ValueCopied { .. } => 26,
            Message::CopyBusy => 27,
            Message::CopyFailed { .. } => 28,
            Message::CopyGone => 29,
            Message::ClipboardModeOff => 30,
            Message::AtFirstValue { .. } => 31,
            Message::ClearingSkippedClosedToAccessibility => 32,
            Message::NothingBefore => 33,
            Message::NeedsPermission => 34,
            Message::MayBeAltered(_) => 35,
            Message::CapsLockOn => 36,
            Message::HandedOver => 37,
            Message::ClearingSkippedNoKeys => 38,
            Message::TypingBusy => 39,
            Message::InFlight { .. } => 40,
            Message::CannotType { .. } => 41,
            Message::ClearingSkippedUnanswered => 42,
            Message::NothingToRepeat => 43,
            Message::NotepadSpellCheck => 44,
        }
    }

    const SLOTS: usize = 45;

    #[test]
    fn every_message_variant_is_listed_here() {
        // The compiler guarantees `pattern_message` covers every variant. What
        // it cannot guarantee is that the LIST above grew with it, and a content
        // check over a stale list passes for the wrong reason.
        let mut listed = [false; SLOTS];
        for message in every_message() {
            listed[slot(&message)] = true;
        }
        for (slot, present) in listed.iter().enumerate() {
            assert!(
                present,
                "the Message variant in slot {slot} is missing from every_message()"
            );
        }
    }

    #[test]
    fn the_text_service_sentence_names_exactly_the_services_that_could_have_acted() {
        // `D139`: the person is told WHICH substitution may have touched the
        // value, in words they can look for in the keyboard settings.
        let said = |services: Substitutions| message(&Message::MayBeAltered(services), &defaults());
        let capital = Substitutions {
            capitalization: true,
            ..Substitutions::NONE
        };
        assert!(
            said(capital).contains(
                "may have changed what went in: the first letter of a sentence made a capital."
            ),
            "{}",
            said(capital)
        );
        let two = Substitutions {
            capitalization: true,
            period: true,
            ..Substitutions::NONE
        };
        assert!(
            said(two).contains(
                "the first letter of a sentence made a capital and a period added after two spaces."
            ),
            "{}",
            said(two)
        );
        let all = Substitutions {
            capitalization: true,
            period: true,
            quotes: true,
        };
        assert!(
            said(all).contains(
                "the first letter of a sentence made a capital, a period added after two spaces and straight quotes made curly."
            ),
            "{}",
            said(all)
        );
        assert!(said(all).ends_with("System Settings, Keyboard, Text Input, Edit."));
        assert_eq!(substitution_names(Substitutions::NONE), "");
    }

    #[test]
    fn the_copy_sentences_name_the_value_the_button_and_the_way_round_it() {
        // `D98`: the button's word is fetched, never written into a sentence, so
        // a translated button and the sentence sending the tester to it agree.
        let said = |what: Message| message(&what, &defaults());
        assert_eq!(
            said(Message::ValueCopied {
                name: "No-break space".to_owned()
            }),
            "Value \"No-break space\" is on the clipboard. Paste it where you need it - the counter did not move."
        );
        assert_eq!(
            said(Message::ReportCopied {
                name: "No-break space".to_owned()
            }),
            "Report block for \"No-break space\" copied. Paste it into the ticket."
        );
        assert!(
            said(Message::CopyBusy).ends_with("Click Copy again in a moment."),
            "{}",
            said(Message::CopyBusy)
        );
        assert!(
            said(Message::CopyGone).ends_with("Click Copy beside the value on screen now."),
            "{}",
            said(Message::CopyGone)
        );
        assert!(
            said(Message::CopyFailed {
                detail: "the display went away".to_owned(),
                source: ValueSource::Pack("whitespace".to_owned()),
            })
            .ends_with("printed by: nkb emit whitespace")
        );
    }

    /// A pack from a folder may carry any name: a line break in it would end the
    /// sentence halfway, and three megabytes of it would freeze the window.
    #[test]
    fn a_name_from_a_stranger_is_escaped_and_cut_in_a_sentence() {
        let out = message(
            &Message::ReportCopied {
                name: format!("Line\nbreak {}", "x".repeat(SHOWN_NAME)),
            },
            &defaults(),
        );
        assert!(!out.contains('\n'), "{out}");
        assert!(out.contains("000Abreak"), "{out}");
        assert!(
            out.ends_with("\u{2026}\" copied. Paste it into the ticket."),
            "{out}"
        );
    }

    /// What a sentence that names a value must keep, whatever the name holds:
    /// one line, nothing a reader would not see, its own words around the name
    /// and a length a window can lay out.
    fn keeps_its_shape(out: &str, before: &str, after: &str) -> bool {
        let longest = before.len() + after.len() + (SHOWN_NAME + 1) * "\\U0010FFFF".len();
        out.starts_with(before)
            && out.ends_with(after)
            && out.len() <= longest
            && !out.contains(is_unseen)
            && !out.contains(['\n', '\r', '\u{2028}', '\u{2029}'])
    }

    /// Fuzzing: a name is text somebody else wrote into a pack, so ten thousand
    /// of them, from characters drawn at random and from the ones that end a
    /// line, turn the direction, close the quote or look like a placeholder. The
    /// draw is the same in every run, so a red one can be run again.
    #[test]
    #[allow(
        clippy::expect_used,
        reason = "a failed expectation in a test is a failed test"
    )]
    fn no_name_breaks_the_sentence_that_names_it() {
        const NASTY: [&str; 14] = [
            "\n",
            "\r\n",
            "\0",
            "\u{1b}[31m",
            "\u{202E}",
            "\u{2066}",
            "\u{200B}",
            "\u{2028}",
            "\u{FEFF}",
            "\u{FE0F}",
            "\"",
            "{name}",
            "}",
            "\\u0041",
        ];
        let mut seed: u64 = 0x2545_F491_4F6C_DD1D;
        let mut below = |bound: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % bound
        };
        let sentence = |name: &str| {
            let copied = Message::ReportCopied {
                name: name.to_owned(),
            };
            message(&copied, &defaults())
        };
        let whole = sentence("|");
        let (before, after) = whole.split_once('|').expect("the name stands in it");
        for _ in 0..10_000 {
            let mut name = String::new();
            for _ in 0..below(2 * SHOWN_NAME as u64) {
                match below(4) {
                    0 => name.push_str(NASTY[below(NASTY.len() as u64) as usize]),
                    1 => name.extend(char::from_u32(below(0x11_0000) as u32)),
                    _ => name.push(char::from(b' ' + below(95) as u8)),
                }
            }
            let out = sentence(&name);
            assert!(
                keeps_its_shape(&out, before, after),
                "{name:?} gave {out:?}"
            );
        }
        // The check itself: what a name put in as it stands would look like.
        for raw in ["a\nb", "a\u{202E}b", "a\u{2028}b"] {
            assert!(!keeps_its_shape(
                &format!("{before}{raw}{after}"),
                before,
                after
            ));
        }
    }

    #[test]
    fn the_counter_sentence_names_the_shortcut_it_asks_for() {
        // The one sentence that quotes a shortcut it did not receive as an
        // argument. It must name RestartPack, not whatever is first in the
        // table - the document says "press this to start the pack again".
        let out = message(&Message::CounterKept { done: 7, total: 34 }, &defaults());
        assert_eq!(
            out,
            format!(
                "New field - the counter is still at 7/34. Press {} to start this pack from the beginning.",
                chord_text(&defaults(), HotkeyAction::RestartPack)
            )
        );
        assert_ne!(
            chord_text(&defaults(), HotkeyAction::RestartPack),
            chord_text(&defaults(), HotkeyAction::NextValue),
            "the check above would not tell RestartPack from the first entry"
        );
        let without = defaults().unnamed(&[HotkeyAction::OpenPacks]);
        assert!(message(&Message::NoPack, &without).contains("Find a value"));
    }

    #[test]
    fn the_character_the_clipboard_refuses_is_named_as_a_code_point() {
        // The character itself would do in the palette what it does in the
        // clipboard: a NUL cuts the sentence short.
        let out = message(
            &Message::NotForClipboard {
                name: "Zero byte in text".to_owned(),
                character: '\0',
            },
            &defaults(),
        );
        assert_eq!(
            out,
            "Value \"Zero byte in text\" contains U+0000, where clipboard text would be cut short, so it was not placed on the clipboard. It arrives whole only when it is sent by keyboard."
        );
        assert!(!out.contains('\0'));
        // The keys of Linux refuse the same character, and say nothing of a clipboard.
        let typed = message(
            &Message::CannotType {
                name: "Zero byte in text".to_owned(),
                character: '\0',
            },
            &defaults(),
        );
        assert_eq!(
            typed,
            "Value \"Zero byte in text\" contains U+0000, which this system cannot type, so nothing was typed."
        );
    }

    #[test]
    fn a_degenerate_but_legal_argument_still_reads_as_a_sentence() {
        // Zero of zero, an empty modifier name, an empty value name: none of
        // these should occur, and all of them are reachable by a caller. The
        // sentence must not fall apart or go empty.
        for message in [
            Message::Interrupted {
                units_sent: 0,
                units_expected: 0,
                reason: StopReason::Dropped,
            },
            Message::InFlight {
                units_sent: 0,
                units_expected: 0,
                reason: StopReason::Halted,
            },
            Message::EndOfPack { total: 0 },
            Message::ModifierHeld { key: String::new() },
            Message::ValueTooLarge {
                name: String::new(),
            },
        ] {
            let out = super::message(&message, &defaults());
            assert!(!out.is_empty(), "{message:?} produced nothing");
            assert!(!out.contains('{'), "{message:?} left a placeholder: {out}");
        }
    }

    /// The clause of a reason stands after the colon of its sentence
    /// (`stop.rs` holds the clauses).
    #[test]
    fn a_reason_a_send_stopped_stands_inside_its_sentence() {
        assert_eq!(
            super::message(
                &Message::Interrupted {
                    units_sent: 12480,
                    units_expected: 100_000,
                    reason: StopReason::Escape,
                },
                &defaults(),
            ),
            "Stopped after 12480 of 100000 UTF-16 units: Escape was pressed. The field holds a partial value - clear it before the next test."
        );
        // A floor does not promise a fragment of that length: it asks to look.
        assert_eq!(
            super::message(
                &Message::InFlight {
                    units_sent: 0,
                    units_expected: 64,
                    reason: StopReason::NotTaking,
                },
                &defaults(),
            ),
            "Stopped after 0 of 64 UTF-16 units: the application stopped taking keys. More of the value may still arrive, so check the field and clear it before the next test."
        );
    }

    fn counter_kept() -> Message {
        Message::CounterKept { done: 3, total: 12 }
    }

    /// The three sentences that name a restart, find or copy shortcut say what they
    /// always said while there is one to name (`OBS-225`).
    #[test]
    fn a_sentence_with_a_key_to_name_is_left_to_the_ordinary_pattern() {
        for message in [counter_kept(), Message::NoPack, Message::ReportBusy] {
            assert_eq!(message_without_key(&message, &defaults()), None);
        }
    }

    /// And name the action, with no key, once the table marks it unnamed. Another
    /// action unnamed changes nothing, and a message that names no key is never
    /// touched.
    #[test]
    fn a_sentence_whose_shortcut_cannot_be_named_names_the_action_and_claims_no_key() {
        let unnamed = |action| defaults().unnamed(&[action]);
        assert_eq!(
            message_without_key(&counter_kept(), &unnamed(HotkeyAction::RestartPack)).as_deref(),
            Some(
                "New field - the counter is still at 3/12. Use the desktop's shortcut for \"Start the pack again\" to start this pack from the beginning, if it has one."
            )
        );
        assert_eq!(
            message_without_key(&Message::NoPack, &unnamed(HotkeyAction::OpenPacks)).as_deref(),
            Some(
                "No pack is chosen, so there is nothing to send. Use the desktop's shortcut for \"Find a value\" to choose one, if it has one."
            )
        );
        assert_eq!(
            message_without_key(&Message::ReportBusy, &unnamed(HotkeyAction::CopyReport))
                .as_deref(),
            Some(
                "Another application is holding the clipboard, so the report block was not copied. Use the desktop's shortcut for \"Copy a report of the last value\" again in a moment, if it has one."
            )
        );
        assert_eq!(
            message_without_key(&Message::NoPack, &unnamed(HotkeyAction::RestartPack)),
            None
        );
        assert_eq!(
            message_without_key(
                &Message::NothingBefore,
                &defaults().unnamed(&HotkeyAction::ALL)
            ),
            None
        );
    }
}
