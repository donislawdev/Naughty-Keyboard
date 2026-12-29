//! The palette's core loop: a shortcut moves the tester through a pack.
//!
//! This is the use case behind "next value", and it holds the one piece of
//! mutable state the whole product has - the [`Sequence`] - which
//! `architektura.md` 6a puts in `app`, behind one gate, and nowhere else. The
//! sequence machine in the core decides WHAT a keystroke means. This decides
//! what to DO about it: load the pack once, deliver a value from memory, and
//! feed the result back to the machine.
//!
//! # Loaded once, delivered from memory - `W5`
//!
//! The pack is read and parsed a single time, when it is chosen, and every send
//! comes from that in-memory copy through `deliver_value`. `send_value`, which
//! re-reads the file each time, is right for the one-shot `nkb send` and wrong
//! here: `W5` requires the value shown to the tester to be the very value that
//! was sent, and a re-read between the two could differ if the file changed
//! underneath. The sequence never sees the pack - it holds only a count - so a
//! file changing on disk cannot redefine what `7/34` means mid-walk.
//!
//! # What this leaves to others
//!
//! - the shortcuts that open another pack, the main window or the palette itself
//!   are the palette's business. An action this module does not carry out is
//!   answered with [`Message::Unhandled`] rather than with silence, and
//!   [`AdvanceSequence::handles`] says which ones it does.
//! - a send blocks the thread that asked for it. What happens between two of its
//!   keys - `Escape`, another window coming to the front, how far the value got -
//!   is the route's to notice, and comes back here as the outcome.
//!
//! # Where the parts stand
//!
//! This file holds the state and what one press means. `choose.rs` and `made.rs`
//! fill the sequence, `next.rs` names the value to come, `attempt.rs` sends it,
//! `classify.rs` says what the outcome means, `route.rs` picks the field or the
//! clipboard, `report.rs` and `copy.rs` write the clipboard when asked, and
//! `resume.rs` puts a place back. The tests of each stand beside it.

use nkb_core::hotkeys::HotkeyAction;
use nkb_core::pack::Pack;
use nkb_core::sequence::{Effect, Event, Sequence};

use crate::ports::{
    Clipboard, Clock, KeystrokeSender, PackOrigin, Progress, ReportText, TargetInspector,
    TargetRef, ValueDelivery, Waiting,
};
use crate::send_value::{Clearing, ValueFacts};

mod attempt;
mod choose;
mod classify;
mod copy;
mod made;
mod next;
mod outcome;
mod report;
mod resume;
mod route;

use attempt::send_index;
use report::LastSent;

pub use crate::made_set::MADE_SET_ID;
pub use choose::ChooseError;
pub use copy::{CopyFrom, ShownValue};
pub use outcome::{Message, Outcome, RuleSide, Sent, UpcomingValue, ValueSource};
pub use route::RouteRequest;

/// A value named by identifiers: its pack's and its own (`D98`).
///
/// What a Copy button holds rather than a position, because the sequence may
/// move between a click and its turn - an identifier still names the value
/// the tester saw, or none. [`AdvanceSequence::copy_value`] takes the two.
/// Defined in the core since the settings remember values by it too
/// (`[find] recent`, `UX-GUI-016`) and its written form is one function.
pub use nkb_core::identity::ValueKey;

/// Everything an action may reach outside the sequence, one port each.
///
/// A struct rather than loose parameters, because the list grows with the plan:
/// the report copy brought the clipboard and its text, and clipboard mode
/// brought the second route. Loose references would also let two call sites
/// pass them in a different order and still compile, since several of them are
/// the same adapter.
#[derive(Clone, Copy)]
pub struct Ports<'a> {
    /// Straight into the focused field - `DirectInjection`.
    pub direct: &'a dyn ValueDelivery,
    /// Onto the clipboard, for the tester to paste - `ClipboardDelivery`. The
    /// second implementation of the same port, chosen in [`AdvanceSequence`]
    /// by the delivery axis and nowhere else (`D71`).
    pub by_clipboard: &'a dyn ValueDelivery,
    pub keys: &'a dyn KeystrokeSender,
    /// The program and the kind of control a typed value goes to, read at
    /// the press (UX8, `D104`) - `DirectInjection` again, so it reads the
    /// window the direct route types into.
    pub inspector: &'a dyn TargetInspector,
    pub clipboard: &'a dyn Clipboard,
    pub report_text: &'a dyn ReportText,
    /// Hears a value on its way into the field, between two keys of a send
    /// that runs longer than the route's first report (`OBS-160`) - the
    /// palette draws it. Called on the thread that sends, so it must return
    /// quickly: the next key waits for it.
    pub progress: &'a dyn Fn(InFlight),
    /// Hears what the press stands on besides the keys, before the first one: the
    /// window in which the person allows the keys, on a Wayland desktop (`D145`
    /// point 76). Called on the thread that sends, so it must return quickly.
    pub waiting: &'a dyn Fn(Waiting),
    /// Set from another thread to stop a send that is going, before its next key
    /// (R03): the palette sets it when it closes, so a long value does not type
    /// on into a window nobody watches while the process waits for it.
    pub halt: &'a std::sync::atomic::AtomicBool,
}

/// A value on its way into the field, as the palette shows it while it goes
/// (`OBS-160`): which value, whether it is offensive, and how far it got. Owned,
/// because the palette draws it on another thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InFlight {
    pub facts: ValueFacts,
    /// The risk the value band marks first (`product-spec.md` 10.2) - the same
    /// fact a [`Sent`] carries once the value is in.
    pub offensive: bool,
    pub progress: Progress,
}

/// The core loop and its one piece of state.
#[derive(Debug)]
pub struct AdvanceSequence {
    sequence: Sequence,
    loaded: Option<Loaded>,
    /// The last value that went out, whole or in part - what a report block
    /// describes. A refusal leaves it alone, because nothing new reached the
    /// field, and the palette keeps showing the same value for the same reason.
    last: Option<LastSent>,
    /// The window whose values go to the clipboard because it runs with higher
    /// privileges (`D72`). Set when the direct route refuses it, cleared by the
    /// next press that the direct route takes and by [`Self::on_idle`] when
    /// another window comes to the front. A number, never a name.
    window_on_clipboard: Option<TargetRef>,
    /// How a TYPED value meets what the field holds - the tester's choice
    /// (`UX-GUI-005`, `D101`). The line by default, which is what the sequence
    /// needs to put one value in a field at a time. The clipboard route clears
    /// nothing whatever this says: it presses nothing (`D71`).
    clearing: Clearing,
    /// Where today comes from. Asked at every press and every view, never
    /// once at the start: a palette stays open for days, and a `next-date`
    /// value has to name the date that is next on the day it is typed.
    clock: Box<dyn Clock + Send>,
}

/// A pack held in memory for the length of the sequence.
#[derive(Debug)]
struct Loaded {
    pack: Pack,
    /// Warnings the pack carried. It loaded anyway - warnings never block - but
    /// a send should not hide them, so they travel out with each `Sent`.
    warnings: usize,
    /// Where the pack came from and what it overrides (`D173`): the report
    /// block names a folder, and the palette says what a pack overrides.
    origin: PackOrigin,
    /// What the tool made this "pack" for, when no file holds it (`D178`) -
    /// see `made.rs`. `None` for a pack of the catalogue.
    made: Option<made::Made>,
}

impl AdvanceSequence {
    /// A sequence with no pack yet, reading today from `clock`.
    #[must_use]
    pub fn new(clock: Box<dyn Clock + Send>) -> Self {
        Self {
            sequence: Sequence::default(),
            loaded: None,
            last: None,
            window_on_clipboard: None,
            clearing: Clearing::Line,
            clock,
        }
    }

    /// The counter the palette shows, `n / total`, or `None` before a pack.
    #[must_use]
    pub fn counter(&self) -> Option<(usize, usize)> {
        self.sequence.counter()
    }

    /// The chosen pack's display name, if a pack is chosen.
    #[must_use]
    pub fn pack_name(&self) -> Option<&str> {
        self.loaded.as_ref().map(|loaded| loaded.pack.name.as_str())
    }

    /// The chosen pack's identifier, if a pack is chosen - the name a pack is
    /// asked for by, where [`Self::pack_name`] is the one it is shown by.
    #[must_use]
    pub fn pack_id(&self) -> Option<&str> {
        self.loaded.as_ref().map(|loaded| loaded.pack.id.as_str())
    }

    /// The current sequence, for a caller that renders both of its axes.
    #[must_use]
    pub fn sequence(&self) -> Sequence {
        self.sequence
    }

    /// How a typed value meets what the field holds (`D101`).
    #[must_use]
    pub const fn clearing(&self) -> Clearing {
        self.clearing
    }

    /// Chooses how the next typed values meet what the field holds: the line
    /// cleared first, or the value at the cursor (`UX-GUI-005`, `D101`).
    ///
    /// Nothing is sent and nothing is said - the palette shows the choice.
    /// Called between presses, like every choice of the tester's, so a value
    /// in flight keeps the way it started with. `Keep` presses fewer keys than
    /// `Line`, never more: the promise that clearing never reaches beyond the
    /// field (untouchable rule 17) holds either way.
    pub fn set_clearing(&mut self, clearing: Clearing) {
        self.clearing = clearing;
    }

    /// Whether [`Self::on_action`] carries `action` out in this build, rather
    /// than answering [`Message::Unhandled`].
    ///
    /// Asked by whoever shows the tester which shortcuts do something - the
    /// palette's hint bar names every one of them and no other (`UX-GUI-007`).
    /// A question here rather than a list there: the list would be a second
    /// copy of the match below, free to drift from it, and a test holds this
    /// answer to what `on_action` really does for every action.
    ///
    /// `NextPack` and `PreviousPack` are not among them, and that is not a gap:
    /// a pack is opened where the settings remember it, which is the palette's
    /// business (`D120`) - the same path the main window takes.
    #[must_use]
    pub const fn handles(action: HotkeyAction) -> bool {
        matches!(
            action,
            HotkeyAction::NextValue
                | HotkeyAction::PreviousValue
                | HotkeyAction::RepeatLast
                | HotkeyAction::RestartPack
                | HotkeyAction::CopyReport
                | HotkeyAction::SkipValue
                | HotkeyAction::BackOneValue
        )
    }

    /// Applies one shortcut and, if it means sending, does the send.
    ///
    /// The target is checked ONCE before a send: nothing focused means the value
    /// would go into the window the palette was launched from, so the send is
    /// refused before a single key leaves.
    #[must_use]
    pub fn on_action(&mut self, action: HotkeyAction, ports: &Ports<'_>) -> Outcome {
        let event = match action {
            HotkeyAction::NextValue => Event::Next,
            HotkeyAction::PreviousValue => Event::Previous,
            HotkeyAction::RepeatLast => Event::Repeat,
            HotkeyAction::RestartPack => Event::Restart,
            // Walking the pack without typing (`D120`): the next value moves,
            // nothing is sent, so the path below that sends is never taken.
            HotkeyAction::SkipValue => Event::Skip,
            HotkeyAction::BackOneValue => Event::Back,
            HotkeyAction::CopyReport => return self.copy_report(ports),
            other => {
                return self.settled(None, vec![Message::Unhandled { action: other }], false);
            }
        };

        let step = self.sequence.apply(event);
        let Some(index) = send_index(&step) else {
            // Nothing to send - a warning, an end-of-pack, a no-op. The state
            // moves and the machine's own effects become the messages.
            self.sequence = step.sequence;
            return self.settled(
                None,
                step.effects.iter().filter_map(announce).collect(),
                false,
            );
        };

        // The machine has put us in `Inserting` and asked for value `index`.
        self.sequence = step.sequence;
        self.send(index, ports)
    }

    /// Wraps the current state with what the send produced.
    ///
    /// `attempted` is true only when [`deliver_value`](crate::send_value::deliver_value) actually ran. The
    /// refusals before it (no pack, no target, an index the pack does not hold)
    /// answer instantly, so a press queued behind them was not pressed while
    /// the tool was busy and must not be reported as if it were.
    fn settled(&self, sent: Option<Sent>, messages: Vec<Message>, attempted: bool) -> Outcome {
        Outcome {
            sequence: self.sequence,
            sent,
            messages,
            attempted_send: attempted,
            clipboard_for_window: self.clipboard_for_window(),
            upcoming: self.upcoming(),
        }
    }
}

/// The message a machine effect stands for, for the effects that reach a caller
/// outside a send. `SendValue` is handled by delivering, not by a message, and
/// the announce effects that only appear during a send are supplied from the
/// delivery outcome instead.
fn announce(effect: &Effect) -> Option<Message> {
    match effect {
        Effect::AnnounceEndOfPack { total } => Some(Message::EndOfPack { total: *total }),
        Effect::AnnounceAtFirst { total } => Some(Message::AtFirstValue { total: *total }),
        Effect::AnnounceCounterKept { done, total } => Some(Message::CounterKept {
            done: *done,
            total: *total,
        }),
        Effect::AnnounceNothingBefore => Some(Message::NothingBefore),
        Effect::AnnounceNothingToRepeat => Some(Message::NothingToRepeat),
        Effect::AnnounceNoPack => Some(Message::NoPack),
        Effect::AnnounceNoTarget => Some(Message::NoTarget),
        // These arise only while sending, and the send path builds a richer
        // message from the delivery outcome. Seeing one here would mean a send
        // effect leaked onto the no-send path, so it is dropped rather than
        // shown half-formed. Entering clipboard mode is said by the caller that
        // knows WHY it was entered - the tester's request or a missing route -
        // because the two sentences differ and the machine knows neither.
        // Leaving it is said by `leave_clipboard`, the one caller that asks.
        Effect::SendValue { .. }
        | Effect::AnnounceStillInserting
        | Effect::AnnounceInterrupted { .. }
        | Effect::AnnounceClipboardMode
        | Effect::AnnounceDirect => None,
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
    use crate::test_support::*;
    use nkb_core::pack::Risk;

    #[test]
    fn the_first_next_sends_value_one_and_advances_the_counter() {
        let mut advance = chosen(Risk::Normal);
        let outcome = advance.on_action(HotkeyAction::NextValue, &Kit::ready().ports());
        let sent = outcome.sent.expect("value one must have been sent");
        assert_eq!(sent.facts.reference, "sample/one");
        assert_eq!(sent.facts.name, "Value one");
        assert!(sent.cleared, "the palette clears by default");
        assert_eq!(advance.counter(), Some((1, 3)));
        assert!(outcome.messages.is_empty());
    }

    #[test]
    fn walking_the_whole_pack_ends_exhausted() {
        let mut advance = chosen(Risk::Normal);
        for _ in 0..3 {
            let _ = advance.on_action(HotkeyAction::NextValue, &Kit::ready().ports());
        }
        assert_eq!(advance.counter(), Some((3, 3)));
        let outcome = advance.on_action(HotkeyAction::NextValue, &Kit::ready().ports());
        assert_eq!(outcome.messages, vec![Message::EndOfPack { total: 3 }]);
        assert!(outcome.sent.is_none());
    }

    /// Nothing behind: the press types nothing and says so - not the sentence
    /// about a new field, which it said until the owner's point 6 (`D127`).
    #[test]
    fn previous_at_the_start_types_nothing_and_says_there_is_nothing_behind() {
        let mut advance = chosen(Risk::Normal);
        let outcome = advance.on_action(HotkeyAction::PreviousValue, &Kit::ready().ports());
        assert_eq!(outcome.messages, vec![Message::NothingBefore]);
        assert!(outcome.sent.is_none());
    }

    /// The owner's point 1 (2026-11-16): the same value in field after field.
    /// Each repeat types the value the last press typed, the counter stays, and
    /// "next" then types the value it would have typed. Before any value there
    /// is nothing to repeat, and the press says so.
    #[test]
    fn a_repeat_types_the_last_value_again_and_leaves_the_counter() {
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::ready();
        let nothing = advance.on_action(HotkeyAction::RepeatLast, &kit.ports());
        assert_eq!(nothing.messages, vec![Message::NothingToRepeat]);
        assert!(nothing.sent.is_none());
        let first = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        let typed = first.sent.expect("the first value goes out").key;
        for _ in 0..2 {
            let again = advance.on_action(HotkeyAction::RepeatLast, &kit.ports());
            assert_eq!(again.sent.expect("a repeat goes out").key, typed);
            assert_eq!(advance.counter(), Some((1, 3)));
        }
        let next = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert_ne!(next.sent.expect("the next value goes out").key, typed);
        assert_eq!(advance.counter(), Some((2, 3)));
    }

    #[test]
    fn a_step_moves_the_next_value_and_types_nothing() {
        // `D120`: the band shows a different value and the field is untouched -
        // no key leaves for a skip or a step back, on either route.
        let kit = Kit::ready();
        let mut advance = chosen(Risk::Normal);
        let skipped = advance.on_action(HotkeyAction::SkipValue, &kit.ports());
        assert!(skipped.sent.is_none());
        assert!(skipped.messages.is_empty(), "{:?}", skipped.messages);
        assert!(
            matches!(
                skipped.upcoming,
                Some(UpcomingValue::Value { index: 2, .. })
            ),
            "{:?}",
            skipped.upcoming
        );
        let back = advance.on_action(HotkeyAction::BackOneValue, &kit.ports());
        assert!(matches!(
            back.upcoming,
            Some(UpcomingValue::Value { index: 1, .. })
        ));
        let first = advance.on_action(HotkeyAction::BackOneValue, &kit.ports());
        assert!(first.sent.is_none());
        assert!(
            matches!(first.messages.as_slice(), [Message::AtFirstValue { .. }]),
            "{:?}",
            first.messages
        );
        assert!(
            kit.direct.handed.borrow().is_empty(),
            "a step typed a value"
        );
        assert!(
            kit.by_clipboard.handed.borrow().is_empty(),
            "a step copied a value"
        );
        assert_eq!(*kit.keys.requests.borrow(), 0, "a step pressed a key");
    }

    #[test]
    fn next_with_no_pack_chosen_says_no_pack() {
        let mut advance = AdvanceSequence::new(Box::new(StoppedClock::default()));
        let outcome = advance.on_action(HotkeyAction::NextValue, &Kit::ready().ports());
        assert_eq!(outcome.messages, vec![Message::NoPack]);
        assert!(outcome.sent.is_none());
    }

    #[test]
    fn an_unwired_action_says_so_rather_than_doing_nothing() {
        let mut advance = chosen(Risk::Normal);
        let outcome = advance.on_action(HotkeyAction::MarkProblem, &Kit::ready().ports());
        assert_eq!(
            outcome.messages,
            vec![Message::Unhandled {
                action: HotkeyAction::MarkProblem
            }]
        );
        assert_eq!(advance.counter(), Some((0, 3)));
    }

    /// 🔴 `handles` is what the palette shows the tester as working, so it is
    /// held to what a press really does - for every action, both ways: an
    /// action it claims is never answered `Unhandled`, and one it does not
    /// claim always is. Through fakes, so a send here types into nothing.
    ///
    /// 🔴 So is `HotkeyAction::types_a_value`, which the palette asks before a
    /// press, to close a window of its own that holds the keyboard first
    /// (`OBS-269`) - after two values went, so going back and repeating have
    /// something to send.
    #[test]
    fn handles_and_types_a_value_say_exactly_what_a_press_does() {
        let (kit, next) = (Kit::ready(), HotkeyAction::NextValue);
        for action in HotkeyAction::ALL {
            let mut advance = chosen(Risk::Normal);
            let went = [(); 2].map(|()| advance.on_action(next, &kit.ports()).attempted_send);
            assert_eq!(went, [true; 2], "two values went first");
            let outcome = advance.on_action(action, &kit.ports());
            assert_eq!(action.types_a_value(), outcome.attempted_send, "{action:?}");
            let unhandled = outcome.messages.contains(&Message::Unhandled { action });
            assert_eq!(
                AdvanceSequence::handles(action),
                !unhandled,
                "{action:?}: handles() says {}, the press answered {:?}",
                AdvanceSequence::handles(action),
                outcome.messages
            );
        }
    }
}
