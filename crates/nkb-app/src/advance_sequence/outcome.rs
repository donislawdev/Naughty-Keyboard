//! What the palette shows after one action: the value that went out, the one that
//! comes next, and what has to be said about either.
//!
//! Facts and keys, never words. Untouchable rule 9 keeps the sentences one layer
//! further out, in `nkb_adapters::i18n`.

use nkb_core::boundary::{FieldRule, Generator, Side};
use nkb_core::hotkeys::HotkeyAction;
use nkb_core::identity::ValueKey;
use nkb_core::pack::PairHalf;
use nkb_core::preview::ValuePreview;
use nkb_core::report::{Arrival, Target};
use nkb_core::sequence::Sequence;
use nkb_core::substitutions::Substitutions;

use crate::ports::StopReason;
use crate::send_value::ValueFacts;

/// What the palette shows after one action. Holds no toolkit and no sentence -
/// the sequence for the counter, the value that went out, and message KEYS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub sequence: Sequence,
    /// The value that just reached the field, whole or in part, when one did.
    pub sent: Option<Sent>,
    /// What the palette must say, in order. Keys and numbers, never words.
    pub messages: Vec<Message>,
    /// Whether this action went as far as the field - the machine asked for a
    /// send and the send was attempted, landed or not. A caller draining
    /// presses that queued in the meantime keys on this: presses queued behind
    /// an attempt were pressed while the tool was busy (`W1`). Presses queued
    /// behind an instant answer, such as an end-of-pack warning, were not.
    pub attempted_send: bool,
    /// Whether values for the window in front go to the clipboard because it
    /// runs with higher privileges (`D72`). Beside `sequence.delivery`, not in
    /// it: the bar says so for as long as that window stays in front, and the
    /// sequence is not in clipboard mode (`ux-spec.md` 8).
    pub clipboard_for_window: bool,
    /// What the next press of "next value" will do, AFTER this action - the
    /// palette shows it before the tester presses (`UX-GUI-001`).
    pub upcoming: Option<UpcomingValue>,
}

/// What the next press of "next value" will send, as the palette shows it
/// before it goes (`UX-GUI-001`). Read from the pack held in memory, so it is
/// the very value the press sends (`W5`), and built from the core's
/// [`Sequence::upcoming`], so it cannot name another one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpcomingValue {
    /// Value `index` of `total`.
    Value {
        index: usize,
        total: usize,
        /// The value by identifiers - its own is what the value window marks,
        /// and both are what the Copy button beside it copies (`D98`).
        key: ValueKey,
        name: String,
        /// The same preview the value band shows once the value is in - from
        /// the recipe, so a million-character value is not built to show it.
        preview: ValuePreview,
        /// The effective risk, as a [`Sent`] carries it.
        offensive: bool,
        /// What the value breaks, as the pack says it - so the tester knows
        /// before typing it (the owner's point 2, 2026-11-16). As written: the
        /// caller escapes and cuts it like any prose of a pack (`D173`).
        breaks: Option<Box<str>>,
        /// Which half of a pair the value is, once for each pair it stands in
        /// and in the order of the pairs in the file - usually none or one.
        /// `pack-format.md` 9 has the palette say which half is next.
        halves: Vec<PairHalf>,
        /// What a field that keeps to the rule the value was made for does
        /// with it - `None` for a value of a pack, which was made for no rule
        /// (`D178`).
        side: Option<RuleSide>,
    },
    /// The press only says the pack is finished.
    EndOfPack { total: usize },
}

/// What the palette shows about the value that just went out - whole, or cut
/// short part-way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sent {
    /// The value by identifiers - what the Copy button beside it copies
    /// (`D98`), so a click copies this value and not the one the sequence
    /// moved to since.
    pub key: ValueKey,
    /// Which value, what it looks like and how large it is - the same facts
    /// `nkb send` reports. Its preview is a fragment when `elided_total` is
    /// `Some`, and 🔴 the palette must then say the total: a preview that
    /// silently showed a fragment would claim to answer "what did I send"
    /// while hiding most of it.
    pub facts: ValueFacts,
    /// The value's size in UTF-16 units - what crossed the wire when it arrived
    /// whole, and the whole value's size when it did not ([`Sent::arrival`]
    /// says how much of it crossed then).
    pub utf16_units: usize,
    /// Whether the value is offensive - the effective risk, the value's own if
    /// it declares one and otherwise the pack's. The palette marks it before a
    /// tester can wonder, `product-spec.md` 10.2.
    pub offensive: bool,
    /// Whether the field was cleared before the value went in.
    pub cleared: bool,
    /// How the value reached the field: typed whole (and how far that could be
    /// followed), cut short, or put on the clipboard for the tester to paste.
    /// The SAME answer the report block
    /// gives, from the same function - until `OBS-126` the palette had a flag
    /// for the clipboard and nothing for a fragment, so it showed the value
    /// before beside a sentence about the one cut short.
    pub arrival: Arrival,
    /// The program and the kind of control it was typed into, read at the
    /// press (UX8, `UX-GUI-013`, `D104`) - the same answer the report block
    /// gives. `None` when it went to the clipboard: it is wherever the tester
    /// pastes it.
    pub target: Option<Target>,
    /// The report block of this value, word for word what the report shortcut
    /// copies while it is the last value sent (`D121`, the owner's point 8):
    /// built at the press from the same block and the same text port, so the
    /// block the palette shows is the block a ticket gets. `None` only where
    /// the block cannot be built, which a value that just went out never is.
    pub report: Option<String>,
    /// What a field that keeps to the rule the value was made for does with
    /// it, as [`UpcomingValue::Value`] said before it went (`D178`).
    pub side: Option<RuleSide>,
    /// What the value breaks, as the pack says it - for the welcome window,
    /// which names the value that has just gone into its box (`UX-GUI-104`).
    /// As written, like [`UpcomingValue::Value`]'s.
    pub breaks: Option<Box<str>>,
}

/// Which side of its rule a made value is on (`D178`, `D217`). The kind of
/// the rule comes with the side because the words differ: a text is inside a
/// limit, and a day is allowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleSide {
    pub generator: Generator,
    pub side: Side,
}

/// Where a value comes from, for a sentence that names the command printing it
/// again: a pack by its identifier, or the rule the tool made it for (`D178`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueSource {
    Pack(String),
    Rule(FieldRule),
}

/// A thing the palette must say. A key with its numbers - untouchable rule 9
/// keeps the words one layer further out, in the text module the GUI owns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// The pack is finished. The next press starts over.
    EndOfPack { total: usize },
    /// A step back found the first value already next - nothing moved
    /// (`D120`).
    AtFirstValue { total: usize },
    /// The target moved but the counter did not, quoting both numbers.
    CounterKept { done: usize, total: usize },
    /// A step back that types found nothing behind: nothing typed yet, or
    /// only the first value (the owner's point 6, 2026-10-14).
    NothingBefore,
    /// A repeat found no value of this pack before the next one: nothing typed
    /// from it yet, or the first value next after a restart or a walk.
    NothingToRepeat,
    /// No pack has been chosen yet.
    NoPack,
    /// Nothing holds the keyboard focus, so nothing was sent.
    NoTarget,
    /// A modifier is physically held, so nothing was sent - release it and try
    /// again. Names which one.
    ModifierHeld { key: String },
    /// Caps Lock is on, so nothing was sent - turn it off and try again.
    CapsLockOn,
    /// The field could not be cleared, so the value was not sent. The field is
    /// in an unknown state between its old content and empty.
    ClearingFailed,
    /// The value was left half-written in the field: how far it got, of how
    /// much, and why it stopped (`D95`).
    Interrupted {
        units_sent: usize,
        units_expected: usize,
        reason: StopReason,
    },
    /// The send stopped while keys were still on their way (`D158`): how much
    /// arrived for certain, of how much, and why it stopped. More may still
    /// arrive, so the tester checks the field rather than trusting the count -
    /// and does not press again for the same value.
    InFlight {
        units_sent: usize,
        units_expected: usize,
        reason: StopReason,
    },
    /// The keys stopped before any of them reached the field, so it is as the
    /// tester left it and the counter stays (`OBS-157`): said with why.
    NothingArrived { reason: StopReason },
    /// The field was cleared, and then the value's keys stopped before any of
    /// them reached it - the field is EMPTY, not as the tester left it, and the
    /// counter stays (`OBS-157`).
    ClearedThenNothingArrived { reason: StopReason },
    /// The value went in, but the route could not follow the application's
    /// queue, so characters may be missing if it was busy (`D95`, `OBS-158`).
    /// Said on every such send - silence here is the loss `D95` closes.
    NotPaced,
    /// The value went in, every key taken by Notepad from the Store, which drops
    /// or changes characters it has taken while its spell check is on
    /// (`OBS-272`). Whether it is on is not read, so this says what it does and
    /// where to turn it off. Said on every send into it.
    NotepadSpellCheck,
    /// The value was handed to the desktop's input method, which gives it to
    /// whatever has the keyboard focus (Wayland, `D145`). Nothing after that can
    /// be followed, not even whether a field had the focus, so it is never said
    /// to be IN the field. Said on every such send.
    HandedOver,
    /// The value went in, and a text service the system has switched on could
    /// have changed it on the way: the first letter made a capital, two spaces a
    /// period, a straight quote a curly one (`D139`). Names which. The field may
    /// hold something else than the value shown, and nothing in it says so.
    MayBeAltered(Substitutions),
    /// This build has no direct route on `system`, so values go to the
    /// clipboard from now on, replacing what the tester had copied. Said when
    /// the palette starts on such a system, or when a send finds out.
    ///
    /// 🔴 Names the cause the tool KNOWS. Until `D71` this was `Degraded`,
    /// whose sentence blamed the application for ignoring simulated input - a
    /// cause the tool cannot detect before the input oracle (`OBS-42`).
    NoDirectRoute { system: String },
    /// The system will not let this program type until the person allows it -
    /// the accessibility permission on macOS - so values go to the clipboard
    /// from now on, replacing what the tester had copied. Said when the palette
    /// starts without the permission, or when a send finds it gone. Unlike
    /// [`Message::NoDirectRoute`] the tester can change this one, and the
    /// sentence says where (`D138`, `OBS-70`).
    NeedsPermission,
    /// The window in front runs with higher privileges than the tool, so its
    /// values go to the clipboard, replacing what the tester had copied. Said
    /// once per window, when its first value goes there (`D72`). A cause the
    /// tool READ - the integrity level of the window's process - never a guess:
    /// a level it could not read sends as before and says nothing.
    HigherPrivileges,
    /// The keyboard focus is surely not in a text field, so nothing was sent
    /// and nothing was cleared (`D73`). A cause the tool READ - the control
    /// type of the focused element - never a guess: a focus it could not read
    /// sends as before and says nothing.
    NoTextField,
    /// The value went in, but the field was NOT cleared first, because the
    /// focus could not be confirmed as a text field and the clearing keys could
    /// reach beyond it there (`D76`). Said on every such send: the value sits
    /// on top of whatever the field held, and the tester has to know that.
    ClearingSkipped,
    /// The value went in, but the field was NOT cleared first, because the
    /// focus is a terminal: the clearing keys would go to the program running
    /// in it, which may act beyond the line (`OBS-141`). A separate sentence
    /// from [`Message::ClearingSkipped`], because here the system DOES report a
    /// field - saying it does not would be false.
    ClearingSkippedInTerminal,
    /// The value went in, but the field was NOT cleared first, because the
    /// window shows the system nothing inside it - Firefox while it keeps
    /// accessibility services out (`D125`). A separate sentence from
    /// [`Message::ClearingSkipped`], because this cause is known and the
    /// tester can change it: the sentence names the setting.
    ClearingSkippedClosedToAccessibility,
    /// The value went in, but the field was NOT cleared first, because the
    /// system did not identify the focus in time - the application did not
    /// answer within the limit of the question (`OBS-258`). A separate sentence
    /// from [`Message::ClearingSkipped`], because the cause is time, not what
    /// the focus is, and the next press may find the application ready.
    ClearingSkippedUnanswered,
    /// The value went in, but the field was NOT cleared first, because this build cannot
    /// press the clearing keys on this system, though it types. A separate sentence from
    /// [`Message::ClearingSkipped`], because the focus may well be a field and saying the
    /// system does not report one would be false.
    ClearingSkippedNoKeys,
    /// Clipboard mode is on because the tester asked for it: values go to the
    /// clipboard, replacing what was there. Once, at the start, and again each
    /// time the tester turns the mode on in the palette (`D99`).
    ClipboardMode,
    /// The tester turned clipboard mode off: values are typed into the field
    /// from the next press (`D99`).
    ClipboardModeOff,
    /// Another application held the clipboard, and the value was not placed
    /// on it. Passing, so the tester is told to press again.
    ClipboardBusy,
    /// Another send of this program was typing on the same display for longer
    /// than one is waited for, so the value was not typed (`D157`). Passing, so
    /// the tester is told to press again once it has finished.
    TypingBusy,
    /// The clipboard refused the value, in the library's own words.
    ClipboardFailed { detail: String },
    /// The value holds a character the clipboard does not carry whole, so it
    /// was refused by name rather than pasted cut short. `U+0000` today.
    NotForClipboard { name: String, character: char },
    /// The value holds a character this system cannot type, so it was refused
    /// by name rather than typed without it (`OBS-236`). `U+0000` on Linux.
    CannotType { name: String, character: char },
    /// The recipe describes more text than the format allows. Should not reach
    /// here for a validated pack, and said plainly rather than swallowed.
    ValueTooLarge { name: String },
    /// The shortcut is not wired in this build. Said, never ignored.
    Unhandled { action: HotkeyAction },
    /// The shortcut arrived while the previous one was still being handled -
    /// a send in flight, or the wait for a held modifier - and was dropped, not
    /// queued. `W1`: replaying it afterwards would be exactly the queueing that
    /// `ux-spec.md` 3 rejects, and dropping it in silence would break rule 1.
    PressedWhileBusy { action: HotkeyAction },
    /// The report block of the last value is on the clipboard.
    ReportCopied { name: String },
    /// Nothing has gone out yet, so there is no value to describe.
    NothingToReport,
    /// Another application held the clipboard, and nothing was copied. Passing,
    /// so the tester is told to press again.
    ReportBusy,
    /// The clipboard refused outright, and nothing was copied. The library's
    /// own words travel with it, because they are what a ticket about the tool
    /// needs. The value's source gives the command that prints the same facts.
    ReportFailed { detail: String, source: ValueSource },
    /// The value the tester copied with a Copy button is on the clipboard
    /// (`UX-GUI-003`, `D98`). Nothing reached a field, so the counter did not
    /// move.
    ValueCopied { name: String },
    /// Another application held the clipboard, and the value was not copied.
    /// Passing, so the tester is told to click again.
    CopyBusy,
    /// The clipboard refused the value outright, in the library's own words.
    CopyFailed { detail: String, source: ValueSource },
    /// The value a Copy button named is not in the pack in use any more:
    /// another pack was opened between the click and its turn. Nothing was
    /// copied, because copying another value than the one on screen would be
    /// worse than copying none. It has no name to say: only its identifiers
    /// came with the click.
    CopyGone,
}

impl Message {
    /// Whether the press did nothing of what it was for, or left it half done -
    /// told apart from news about a press that went through. A palette minimized
    /// to the taskbar comes back for the first and stays there for the second
    /// (`UX-GUI-101`): without it, the tester sees a field that did not change
    /// and has nowhere to read why.
    ///
    /// The move to the clipboard counts as the first: the field got nothing, and
    /// only the sentence says that the value waits to be pasted.
    ///
    /// Every message is listed, so a new one has to choose its side.
    #[must_use]
    pub const fn stopped_the_press(&self) -> bool {
        match self {
            Self::EndOfPack { .. }
            | Self::AtFirstValue { .. }
            | Self::NothingBefore
            | Self::NothingToRepeat
            | Self::NoPack
            | Self::NoTarget
            | Self::ModifierHeld { .. }
            | Self::CapsLockOn
            | Self::ClearingFailed
            | Self::Interrupted { .. }
            | Self::InFlight { .. }
            | Self::NothingArrived { .. }
            | Self::ClearedThenNothingArrived { .. }
            | Self::NoDirectRoute { .. }
            | Self::NeedsPermission
            | Self::HigherPrivileges
            | Self::NoTextField
            | Self::ClipboardBusy
            | Self::TypingBusy
            | Self::ClipboardFailed { .. }
            | Self::NotForClipboard { .. }
            | Self::CannotType { .. }
            | Self::ValueTooLarge { .. }
            | Self::Unhandled { .. }
            | Self::PressedWhileBusy { .. }
            | Self::NothingToReport
            | Self::ReportBusy
            | Self::ReportFailed { .. }
            | Self::CopyBusy
            | Self::CopyFailed { .. }
            | Self::CopyGone => true,
            Self::CounterKept { .. }
            | Self::NotPaced
            | Self::NotepadSpellCheck
            | Self::HandedOver
            | Self::MayBeAltered(_)
            | Self::ClearingSkipped
            | Self::ClearingSkippedInTerminal
            | Self::ClearingSkippedClosedToAccessibility
            | Self::ClearingSkippedUnanswered
            | Self::ClearingSkippedNoKeys
            | Self::ClipboardMode
            | Self::ClipboardModeOff
            | Self::ReportCopied { .. }
            | Self::ValueCopied { .. } => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::advance_sequence::{RouteRequest, Sent};
    use crate::ports::DeliveryError;
    use crate::test_support::*;
    use nkb_core::pack::Risk;

    /// Whether a palette minimized to the taskbar would come back for `outcome`.
    fn stopped(outcome: &Outcome) -> bool {
        outcome.messages.iter().any(Message::stopped_the_press)
    }

    /// `UX-GUI-101`: the two sides on real presses, not on a list of messages. A
    /// value that went in says nothing that stops a press, also when it has
    /// something to say, and every press that put nothing in the field does.
    #[test]
    fn a_press_that_put_nothing_in_the_field_is_told_from_one_that_did() {
        let next =
            |kit: &Kit| chosen(Risk::Normal).on_action(HotkeyAction::NextValue, &kit.ports());

        let landed = next(&Kit::ready());
        assert!(landed.sent.is_some());
        assert!(!stopped(&landed), "{:?}", landed.messages);

        for refusal in [
            FakeDelivery::without_target(),
            FakeDelivery::failing(DeliveryError::Busy),
            FakeDelivery::failing(DeliveryError::CannotCarry { character: '\0' }),
            FakeDelivery::failing(DeliveryError::Partial {
                units_sent: 2,
                units_expected: 4,
                reason: StopReason::NotTaking,
            }),
        ] {
            let outcome = next(&Kit::with_delivery(refusal));
            assert!(stopped(&outcome), "{:?}", outcome.messages);
        }

        // The end of the pack, after the last value went in.
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::ready();
        for _ in 0..3 {
            let sent: Option<Sent> = advance
                .on_action(HotkeyAction::NextValue, &kit.ports())
                .sent;
            assert!(sent.is_some());
        }
        let end = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert!(end.sent.is_none());
        assert!(stopped(&end), "{:?}", end.messages);
    }

    /// A value on the clipboard was put there because the tester chose that
    /// mode: the press did what it is for.
    #[test]
    fn a_value_put_on_the_clipboard_in_clipboard_mode_did_not_stop_the_press() {
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::ready();
        let entered = advance.choose_route(RouteRequest::Clipboard, &kit.ports());
        assert!(!entered.iter().any(Message::stopped_the_press));
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert!(outcome.sent.is_some());
        assert!(!stopped(&outcome), "{:?}", outcome.messages);
    }
}
