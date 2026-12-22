//! The report block of the value that went out last, and the shortcut that copies it.

use nkb_core::calendar::Day;
use nkb_core::report::{Arrival, PackFolder, ReportBlock, Target};
use nkb_core::substitutions::Substitutions;

use super::{AdvanceSequence, Message, Outcome, Ports};
use crate::ports::{CatalogueSource, ClipboardError, History};

/// Which value a report block would describe, and how much of it arrived.
///
/// An index into the held pack rather than a copy of the block: the pack is
/// loaded once and never re-read under the sequence (`W5`), so the block built
/// from it on `Ctrl+Alt+B` is the value that went out - and the send itself pays
/// nothing for a report that is usually never asked for.
#[derive(Debug, Clone)]
pub(super) struct LastSent {
    /// One-based, like the machine's positions.
    pub(super) index: usize,
    pub(super) arrival: Arrival,
    /// The text services that could have changed it on its way in (`D139`), so
    /// that the block says what the palette said.
    pub(super) may_alter: Substitutions,
    /// Where it was typed, read at the press (`D104`) - `None` when it went to
    /// the clipboard.
    pub(super) target: Option<Target>,
    /// The day it went out on, so that the block quotes the date that was
    /// typed even when it is asked for after midnight (`D133`).
    pub(super) on: Day,
}

impl AdvanceSequence {
    /// Copies the report block of the last value that went out.
    ///
    /// Answers at once and moves nothing: the sequence has no event for a
    /// report, and a press queued behind this one was not pressed while busy.
    ///
    /// 🔴 One of the THREE places the tool writes the clipboard - untouchable rule
    /// 17 and `tests/clipboard_has_named_doors.rs` - and the only one with a
    /// door of its own: clipboard mode and the Copy buttons take the clipboard
    /// route. Nothing is written unless the tester asked, and nothing is
    /// reported as copied that the clipboard did not take. The block stays in
    /// the system's clipboard history on purpose (`D68`). Values do not (`D71`).
    pub(super) fn copy_report(&self, ports: &Ports<'_>) -> Outcome {
        let message = match self.last_block() {
            None => Message::NothingToReport,
            Some(Err(id)) => Message::ValueTooLarge { id },
            Some(Ok(block)) => {
                let text = ports.report_text.report_text(&block);
                match ports.clipboard.put_text(&text, History::Keep) {
                    Ok(()) => Message::ReportCopied {
                        reference: block.reference,
                    },
                    Err(ClipboardError::Busy) => Message::ReportBusy,
                    Err(ClipboardError::Failed { detail }) => Message::ReportFailed { detail },
                }
            }
        };
        self.settled(None, vec![message], false)
    }

    /// The block for the last value that went out, if one did.
    ///
    /// `Err` carries the value's identifier when the recipe cannot be built -
    /// unreachable for a value that was just sent, and said rather than
    /// swallowed if it ever is.
    pub(super) fn last_block(&self) -> Option<Result<ReportBlock, String>> {
        let last = self.last.as_ref()?;
        let loaded = self.loaded.as_ref()?;
        let value = loaded.pack.values.get(last.index.checked_sub(1)?)?;
        Some(
            ReportBlock::describe(&loaded.pack, value, last.on, last.arrival)
                .map(|block| ReportBlock {
                    target: last.target.clone(),
                    may_alter: last.may_alter,
                    folder: match loaded.origin.source {
                        CatalogueSource::BuiltIn => None,
                        CatalogueSource::Team => Some(PackFolder::Team),
                        CatalogueSource::Own => Some(PackFolder::Own),
                    },
                    made_for: loaded.made.as_ref().map(|made| made.limit),
                    ..block
                })
                .map_err(|_| value.id.clone()),
        )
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
    use crate::advance_sequence::{RouteRequest, UpcomingValue};
    use crate::ports::{DeliveryError, StopReason};
    use crate::test_support::*;
    use nkb_core::hotkeys::HotkeyAction;
    use nkb_core::pack::Risk;
    use nkb_core::preview::preview_of;

    #[test]
    fn a_report_before_anything_went_out_writes_nothing_and_says_so() {
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::ready();

        let outcome = advance.on_action(HotkeyAction::CopyReport, &kit.ports());

        assert_eq!(outcome.messages, vec![Message::NothingToReport]);
        assert!(
            kit.clipboard.puts.borrow().is_empty(),
            "nothing was asked for, so nothing touches the clipboard"
        );
        assert!(!outcome.attempted_send, "a report answers at once");
    }

    #[test]
    fn a_report_after_a_send_copies_the_block_of_that_value_once() {
        let mut advance = chosen(Risk::Normal);
        // The sends on their own kit: each builds its block for the palette
        // (`D121`), and this test counts the report's.
        let _ = advance.on_action(HotkeyAction::NextValue, &Kit::ready().ports());
        let _ = advance.on_action(HotkeyAction::NextValue, &Kit::ready().ports());
        let kit = Kit::ready();

        let outcome = advance.on_action(HotkeyAction::CopyReport, &kit.ports());

        assert_eq!(
            outcome.messages,
            vec![Message::ReportCopied {
                reference: "sample/two".to_owned()
            }]
        );
        assert_eq!(*kit.clipboard.puts.borrow(), vec!["report of sample/two"]);
        assert_eq!(
            *kit.clipboard.histories.borrow(),
            vec![History::Keep],
            "the block stays in the clipboard history on purpose (D68)"
        );
        let blocks = kit.text.blocks.borrow();
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].pack_version, "1.0");
        assert_eq!(blocks[0].arrival, Arrival::Whole);
        assert!(
            outcome.sent.is_none(),
            "the palette keeps the value it shows"
        );
        assert_eq!(advance.counter(), Some((2, 3)), "a report moves nothing");
    }

    /// `D121`: the block the palette shows with a value is the block the
    /// report shortcut copies while that value is the last one - the same
    /// block, through the same text port.
    #[test]
    fn the_block_shown_with_a_value_is_the_block_the_report_copies() {
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::ready();
        let _ = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        let sent = advance
            .on_action(HotkeyAction::NextValue, &kit.ports())
            .sent
            .expect("value two went out");
        let _ = advance.on_action(HotkeyAction::CopyReport, &kit.ports());

        assert_eq!(sent.report.as_deref(), Some("report of sample/two"));
        assert_eq!(*kit.clipboard.puts.borrow(), vec!["report of sample/two"]);
        let blocks = kit.text.blocks.borrow();
        assert_eq!(
            blocks.len(),
            3,
            "one block per value sent, and the report's"
        );
        assert_eq!(
            blocks[1], blocks[2],
            "the report copied the block shown with value two"
        );
    }

    #[test]
    fn a_refused_send_leaves_the_report_on_the_value_before_it() {
        // Nothing new reached the field, so the block describes what is there -
        // the same value the palette keeps on screen after a refusal.
        let mut advance = chosen(Risk::Normal);
        let _ = advance.on_action(HotkeyAction::NextValue, &Kit::ready().ports());
        let _ = advance.on_action(
            HotkeyAction::NextValue,
            &Kit::with_delivery(FakeDelivery::without_target()).ports(),
        );
        let kit = Kit::ready();

        let outcome = advance.on_action(HotkeyAction::CopyReport, &kit.ports());

        assert_eq!(
            outcome.messages,
            vec![Message::ReportCopied {
                reference: "sample/one".to_owned()
            }]
        );
    }

    #[test]
    fn an_interrupted_send_is_reported_as_interrupted_not_skipped() {
        // Part of the value is in the field. A block that described the value
        // before would be about something the application no longer holds.
        let mut advance = chosen(Risk::Normal);
        let _ = advance.on_action(HotkeyAction::NextValue, &Kit::ready().ports());
        let _ = advance.on_action(
            HotkeyAction::NextValue,
            &Kit::with_delivery(FakeDelivery::failing(DeliveryError::Partial {
                units_sent: 2,
                units_expected: 4,
                reason: StopReason::NotTaking,
            }))
            .ports(),
        );
        let kit = Kit::ready();

        let _ = advance.on_action(HotkeyAction::CopyReport, &kit.ports());

        let blocks = kit.text.blocks.borrow();
        assert_eq!(blocks[0].reference, "sample/two");
        assert_eq!(
            blocks[0].arrival,
            Arrival::Interrupted {
                units_sent: 2,
                units_expected: 4
            }
        );
    }

    #[test]
    fn the_report_of_a_pasted_value_says_it_went_by_the_clipboard() {
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::ready();
        let _ = advance.choose_route(RouteRequest::Clipboard, &kit.ports());
        let _ = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        let _ = advance.on_action(HotkeyAction::CopyReport, &kit.ports());
        assert_eq!(kit.text.blocks.borrow()[0].arrival, Arrival::OnClipboard);
    }

    #[test]
    fn the_report_block_says_the_tester_pasted_it() {
        let mut advance = chosen(Risk::Normal);
        let kit = a_higher_window();
        let _ = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        let _ = advance.on_action(HotkeyAction::CopyReport, &kit.ports());
        let blocks = kit.text.blocks.borrow();
        let block = blocks.first().expect("a block was written");
        assert_eq!(block.arrival, Arrival::OnClipboard);
    }

    #[test]
    fn a_busy_clipboard_is_named_and_nothing_is_claimed_copied() {
        let mut advance = chosen(Risk::Normal);
        let _ = advance.on_action(HotkeyAction::NextValue, &Kit::ready().ports());

        let outcome = advance.on_action(
            HotkeyAction::CopyReport,
            &Kit::with_clipboard(FakeClipboard::failing(ClipboardError::Busy)).ports(),
        );

        assert_eq!(outcome.messages, vec![Message::ReportBusy]);
    }

    #[test]
    fn a_refusing_clipboard_passes_its_own_words_on() {
        let mut advance = chosen(Risk::Normal);
        let _ = advance.on_action(HotkeyAction::NextValue, &Kit::ready().ports());

        let outcome = advance.on_action(
            HotkeyAction::CopyReport,
            &Kit::with_clipboard(FakeClipboard::failing(ClipboardError::Failed {
                detail: "no display".to_owned(),
            }))
            .ports(),
        );

        assert_eq!(
            outcome.messages,
            vec![Message::ReportFailed {
                detail: "no display".to_owned()
            }]
        );
    }

    #[test]
    fn sending_never_touches_the_clipboard() {
        // The other half of the promise: a whole walk through the pack, with
        // every refusal in between, writes nothing until the tester asks.
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::ready();
        for _ in 0..5 {
            let _ = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        }
        let _ = advance.on_action(HotkeyAction::PreviousValue, &kit.ports());
        let _ = advance.on_action(HotkeyAction::RestartPack, &kit.ports());

        // The blocks ARE built - one per value that went out, for the palette
        // to show (`D121`) - and none of them reaches the clipboard.
        assert!(kit.clipboard.puts.borrow().is_empty());
        assert!(
            kit.by_clipboard.handed.borrow().is_empty(),
            "in direct mode the clipboard route is never taken for a window that takes typing (D71, D72)"
        );
    }

    #[test]
    fn a_next_date_value_is_the_date_ahead_on_the_day_it_is_typed_and_its_block_keeps_that_day() {
        // `D133`. The palette stays open for days, so the date is worked out at
        // every view and every press - and the block quotes the date that was
        // TYPED, even when it is asked for once the rule has moved on.
        let clock = MovingClock::on(on_day(2026, 10, 15));
        let mut advance = AdvanceSequence::new(Box::new(clock.clone()));
        let pack = a_pack(vec![a_clock_change("dst-ambiguous")], Risk::Normal);
        advance
            .choose_pack(&FakeSource, &FakeFormat::of(pack), "sample")
            .expect("a scripted pack with no errors loads");
        let kit = Kit::ready();
        let typed = |text: &str| {
            nkb_core::value::ValueBody::Literal(nkb_core::text::LiteralText::new(text))
        };
        let shown = |advance: &AdvanceSequence| match advance.upcoming() {
            Some(UpcomingValue::Value { preview, .. }) => preview,
            other => panic!("expected a value to come, got {other:?}"),
        };

        assert_eq!(shown(&advance), preview_of(&typed("2026-10-25 02:30")));
        let _ = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert_eq!(*kit.direct.handed.borrow(), vec!["2026-10-25 02:30"]);

        // From 24 October in UTC, the change of 2026 is today somewhere, and
        // the date ahead is next year's.
        clock.set(on_day(2026, 10, 24));
        let _ = advance.on_action(HotkeyAction::CopyReport, &kit.ports());
        // The last block is the copied one: the view after the send asked for
        // one too, before the clock moved.
        assert_eq!(
            kit.text.blocks.borrow().last().map(|block| &block.typed),
            Some(&nkb_core::report::typed_of(&typed("2026-10-25 02:30"))),
            "the block quotes what went out, not what would go out now"
        );
        assert!(advance.start_over());
        assert_eq!(shown(&advance), preview_of(&typed("2027-10-31 02:30")));
        let _ = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert_eq!(
            *kit.direct.handed.borrow(),
            vec!["2026-10-25 02:30", "2027-10-31 02:30"]
        );
    }
}
