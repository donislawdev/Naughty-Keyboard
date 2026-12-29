//! The Copy buttons (`D98`): a value on the clipboard for the tester to paste
//! by hand. The small window copies a value of the pack in use, and the main
//! window the value it shows, whatever its pack ([`ShownValue`]).
//!
//! # Which day a copied date is of (`D133` 5)
//!
//! A value of type `next-date` names another date once its rule has moved on.
//! The button beside the next value copies what a press would type now, so the
//! date of today. The one beside the value sent last copies what went out, so
//! the date of the day it went out - the date its report block quotes, also
//! after midnight. Until 2026-10-15 both copied the date of today.
//!
//! Identifiers alone cannot tell the two apart: one value is the next one and
//! the last one sent at once in a pack of one value, or once it is chosen again
//! in the main window. So the button says which band it stands beside.

use std::sync::atomic::AtomicBool;

use nkb_core::calendar::Day;
use nkb_core::identity::ValueKey;
use nkb_core::value::Definition;

use super::{AdvanceSequence, Message, Ports, ValueSource};
use crate::ports::{DeliveryError, TargetRef};

/// Which band a Copy button stands beside - what decides the day a value of
/// type `next-date` names when it is copied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyFrom {
    /// The next value: what a press would type now.
    Upcoming,
    /// The value sent last: what went out, on the day it went out.
    LastSent,
}

/// A value a window shows, handed over whole: its pack need not be the one in
/// use, so there is nothing to look it up in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownValue {
    pub key: ValueKey,
    pub name: String,
    pub definition: Definition,
    /// The day a value of type `next-date` was shown for.
    pub on: Day,
}

impl ShownValue {
    /// Puts the value on the clipboard, as [`AdvanceSequence::copy_value`]
    /// does with one of the pack in use, through the same route.
    #[must_use]
    pub fn copy(&self, ports: &Ports<'_>) -> Message {
        put_there(
            Copied {
                name: &self.name,
                definition: &self.definition,
                on: self.on,
                source: ValueSource::Pack(self.key.pack.clone()),
            },
            ports,
        )
    }
}

impl AdvanceSequence {
    /// Puts value `value` of pack `pack` on the clipboard, for the tester to
    /// paste by hand - the Copy buttons beside the next value and the last one
    /// sent (`UX-GUI-003`, `D98`). What the palette says about it comes back.
    ///
    /// Moves nothing: the counter, the next value and the value a report block
    /// describes stay as they were, because nothing reached a field.
    ///
    /// By identifiers, as [`Self::choose_next`] takes them, and for a sharper
    /// reason here: the button copies what the tester SAW, and a press handled
    /// between the click and this call may have moved the sequence since. An
    /// identifier names that value or none. A value that is neither in the pack
    /// in use nor the last one sent is named by none, and nothing is copied
    /// rather than another value.
    ///
    /// 🔴 Through the clipboard ROUTE, never a door of its own (untouchable rule
    /// 17, `tests/clipboard_has_named_doors.rs`): the value stays out of the
    /// system's clipboard history and off the cloud like every value of
    /// clipboard mode (`D71`), and a value the clipboard cannot carry whole is
    /// refused by name before the clipboard is touched.
    ///
    /// `from` names the band the button stands beside, which decides the day
    /// a value of type `next-date` names (`D133` 5, the module's text).
    #[must_use]
    pub fn copy_value(
        &self,
        pack: &str,
        value: &str,
        from: CopyFrom,
        ports: &Ports<'_>,
    ) -> Message {
        let last = match from {
            CopyFrom::LastSent => self.last_copied(pack, value),
            CopyFrom::Upcoming => None,
        };
        last.or_else(|| self.held_copied(pack, value))
            .map_or(Message::CopyGone, |held| put_there(held, ports))
    }

    /// The value sent last, as it went out and on the day it did - also once
    /// another pack is in use (`UX-GUI-106`). `None` once another one went out
    /// since, by a press handled between the click and the copy: the value is
    /// then looked up in the pack in use, as of today, like any other.
    fn last_copied(&self, pack: &str, value: &str) -> Option<Copied<'_>> {
        self.last
            .as_ref()
            .filter(|last| last.key.pack == pack && last.key.value == value)
            .map(|last| Copied {
                name: &last.name,
                definition: &last.definition,
                on: last.on,
                source: last.source.clone(),
            })
    }

    /// Value `value` of the pack in use, as of today - when that pack is `pack`.
    fn held_copied(&self, pack: &str, value: &str) -> Option<Copied<'_>> {
        let loaded = self.loaded.as_ref().filter(|held| held.pack.id == pack)?;
        let held = loaded.pack.values.iter().find(|held| held.id == value)?;
        Some(Copied {
            name: &held.name,
            definition: &held.definition,
            on: self.clock.today(),
            source: loaded.source(),
        })
    }
}

/// Puts a value on the clipboard, and what is said about it.
fn put_there(held: Copied<'_>, ports: &Ports<'_>) -> Message {
    let name = held.name.to_owned();
    // Measured from the recipe before anything is built, as a send measures
    // it. Unreachable for a pack that loaded, and the send's own sentence if
    // it ever is: the same recipe could not be sent either.
    let body = held.definition.on(held.on);
    let built = body.metrics().map(|_| body.materialise());
    let Some(Ok(text)) = built else {
        return Message::ValueTooLarge { name };
    };
    // Meant for no window: the clipboard takes the value whatever the
    // target says, and the tester pastes it wherever they choose.
    match ports.by_clipboard.deliver(
        &text,
        TargetRef::UNNAMED,
        &AtomicBool::new(false),
        &mut |_| {},
    ) {
        Ok(_) => Message::ValueCopied { name },
        Err(DeliveryError::Busy) => Message::CopyBusy,
        Err(DeliveryError::CannotCarry { character }) => {
            Message::NotForClipboard { name, character }
        }
        Err(DeliveryError::Refused { detail }) => Message::CopyFailed {
            detail,
            source: held.source,
        },
        // The clipboard route answers none of the others. Said in its own
        // words rather than swallowed, if it ever does.
        Err(other) => Message::CopyFailed {
            detail: other.to_string(),
            source: held.source,
        },
    }
}

/// A value a Copy button asks for, found: what it is, and of which day.
struct Copied<'a> {
    name: &'a str,
    definition: &'a Definition,
    on: Day,
    source: ValueSource,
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
    use nkb_core::hotkeys::HotkeyAction;
    use nkb_core::pack::Risk;
    use nkb_core::text::LiteralText;
    use nkb_core::value::ValueBody;

    #[test]
    fn a_copy_takes_the_clipboard_route_with_the_value_named_and_moves_nothing() {
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::ready();
        let _ = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        let before = advance.sequence();
        let upcoming = advance.upcoming();

        // Value three, while value two is the next one: a copy names its value
        // and does not follow the sequence.
        let said = advance.copy_value("sample", "three", CopyFrom::Upcoming, &kit.ports());

        assert_eq!(
            said,
            Message::ValueCopied {
                name: "Value three".to_owned()
            }
        );
        assert_eq!(
            *kit.by_clipboard.handed.borrow(),
            vec!["gamma"],
            "the clipboard ROUTE took it - out of the history, like clipboard mode (D71)"
        );
        assert!(
            kit.clipboard.puts.borrow().is_empty(),
            "no door of its own to the clipboard"
        );
        assert_eq!(
            *kit.direct.handed.borrow(),
            vec!["alpha"],
            "nothing typed but the press before"
        );
        assert_eq!(
            *kit.keys.requests.borrow(),
            1,
            "only the clearing of the press before"
        );
        assert_eq!(advance.sequence(), before, "the counter did not move");
        assert_eq!(advance.upcoming(), upcoming, "nor did the next value");
        let report = advance.on_action(HotkeyAction::CopyReport, &kit.ports());
        assert_eq!(
            report.messages,
            vec![Message::ReportCopied {
                name: "Value one".to_owned()
            }],
            "the report block is still about the value that went out"
        );
    }

    /// The value the main window shows is copied whatever pack it is of, by
    /// the same route as every other copy.
    #[test]
    fn a_shown_value_is_copied_from_a_pack_that_is_not_in_use() {
        let kit = Kit::ready();
        let shown = ShownValue {
            key: ValueKey {
                pack: "another".to_owned(),
                value: "one".to_owned(),
            },
            name: "From another pack".to_owned(),
            definition: ValueBody::Literal(LiteralText::new("omega".to_owned())).into(),
            on: WRITTEN_ON,
        };
        assert_eq!(
            shown.copy(&kit.ports()),
            Message::ValueCopied {
                name: "From another pack".to_owned()
            }
        );
        assert_eq!(*kit.by_clipboard.handed.borrow(), vec!["omega"]);
        assert!(kit.direct.handed.borrow().is_empty(), "nothing was typed");
    }

    #[test]
    fn a_copy_is_not_a_send_so_there_is_still_nothing_to_report() {
        // The next value is on screen before the first press (UX1), so it can
        // be copied then - and that does not make it a value that went out.
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::ready();
        assert_eq!(
            advance.copy_value("sample", "one", CopyFrom::Upcoming, &kit.ports()),
            Message::ValueCopied {
                name: "Value one".to_owned()
            }
        );
        let outcome = advance.on_action(HotkeyAction::CopyReport, &kit.ports());
        assert_eq!(outcome.messages, vec![Message::NothingToReport]);
        assert_eq!(advance.counter(), Some((0, 3)));
    }

    #[test]
    fn a_value_not_in_the_pack_in_use_is_not_copied_and_no_other_is() {
        let advance = chosen(Risk::Normal);
        let kit = Kit::ready();
        assert_eq!(
            advance.copy_value("another", "one", CopyFrom::Upcoming, &kit.ports()),
            Message::CopyGone,
            "a value of the same name in the pack in use is not the value on screen"
        );
        assert_eq!(
            advance.copy_value("sample", "four", CopyFrom::Upcoming, &kit.ports()),
            Message::CopyGone
        );
        assert_eq!(
            AdvanceSequence::new(Box::new(StoppedClock::default())).copy_value(
                "sample",
                "one",
                CopyFrom::Upcoming,
                &kit.ports()
            ),
            Message::CopyGone,
            "no pack at all"
        );
        assert!(kit.by_clipboard.handed.borrow().is_empty());
        assert!(kit.clipboard.puts.borrow().is_empty());
    }

    #[test]
    fn a_copy_the_clipboard_refuses_is_said_in_the_words_of_a_copy() {
        let advance = chosen(Risk::Normal);
        for (error, said) in [
            (DeliveryError::Busy, Message::CopyBusy),
            (
                DeliveryError::Refused {
                    detail: "no display".to_owned(),
                },
                Message::CopyFailed {
                    detail: "no display".to_owned(),
                    source: ValueSource::Pack("sample".to_owned()),
                },
            ),
            (
                DeliveryError::CannotCarry { character: '\0' },
                Message::NotForClipboard {
                    name: "Value two".to_owned(),
                    character: '\0',
                },
            ),
            (
                DeliveryError::NoTarget,
                Message::CopyFailed {
                    detail: "no-target".to_owned(),
                    source: ValueSource::Pack("sample".to_owned()),
                },
            ),
        ] {
            let kit = Kit::with_by_clipboard(FakeDelivery::failing(error));
            assert_eq!(
                advance.copy_value("sample", "two", CopyFrom::Upcoming, &kit.ports()),
                said
            );
        }
    }

    #[test]
    fn a_next_date_value_copied_beside_the_next_is_the_date_of_the_day_it_is_copied() {
        let mut advance = AdvanceSequence::new(Box::new(StoppedClock(on_day(2027, 1, 4))));
        let pack = a_pack(vec![a_clock_change("dst-ambiguous")], Risk::Normal);
        advance
            .choose_pack(&FakeSource, &FakeFormat::of(pack), "sample")
            .expect("a scripted pack with no errors loads");
        let kit = Kit::ready();
        let _ = advance.copy_value("sample", "dst-ambiguous", CopyFrom::Upcoming, &kit.ports());
        assert_eq!(*kit.by_clipboard.handed.borrow(), vec!["2027-10-31 02:30"]);
    }

    /// `UX-GUI-106`: Copy beside the value sent last copies that value once
    /// another pack is in use, and the button beside the next value - which
    /// belongs to the pack in use - still finds it gone.
    #[test]
    fn the_last_value_is_copied_after_another_pack_opened() {
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::ready();
        let _ = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        open_another(&mut advance);

        assert_eq!(
            advance.copy_value("sample", "one", CopyFrom::LastSent, &kit.ports()),
            Message::ValueCopied {
                name: "Value one".to_owned()
            }
        );
        assert_eq!(*kit.by_clipboard.handed.borrow(), vec!["alpha"]);
        assert_eq!(
            advance.copy_value("sample", "one", CopyFrom::Upcoming, &kit.ports()),
            Message::CopyGone
        );
        assert_eq!(kit.by_clipboard.handed.borrow().len(), 1);
    }

    /// `D133` 5: one value of type `next-date`, copied beside both bands on the
    /// day its rule moved on - beside the value sent last the date that went
    /// out, beside the next value the date a press would type now.
    #[test]
    fn a_next_date_value_copied_beside_the_last_sent_is_the_date_that_went_out() {
        let clock = MovingClock::on(on_day(2026, 10, 15));
        let mut advance = AdvanceSequence::new(Box::new(clock.clone()));
        let pack = a_pack(vec![a_clock_change("dst-ambiguous")], Risk::Normal);
        advance
            .choose_pack(&FakeSource, &FakeFormat::of(pack), "sample")
            .expect("a scripted pack with no errors loads");
        let kit = Kit::ready();
        let _ = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert_eq!(*kit.direct.handed.borrow(), vec!["2026-10-25 02:30"]);

        // From 24 October in UTC the change of 2026 is today somewhere, and
        // the date ahead is next year's.
        clock.set(on_day(2026, 10, 24));
        for from in [CopyFrom::LastSent, CopyFrom::Upcoming] {
            let _ = advance.copy_value("sample", "dst-ambiguous", from, &kit.ports());
        }
        assert_eq!(
            *kit.by_clipboard.handed.borrow(),
            vec!["2026-10-25 02:30", "2027-10-31 02:30"],
            "beside the last sent what went out, beside the next what goes out now"
        );
    }

    /// A press handled between the click and the copy sent another value: the
    /// day of the one clicked is not held any more, and it is copied as of
    /// today rather than with the day of the value that went out since.
    #[test]
    fn a_value_no_longer_the_last_sent_is_copied_as_of_today() {
        let clock = MovingClock::on(on_day(2026, 10, 15));
        let mut advance = AdvanceSequence::new(Box::new(clock.clone()));
        let pack = a_pack(
            vec![
                a_clock_change("dst-ambiguous"),
                a_value("plain", "text", None),
            ],
            Risk::Normal,
        );
        advance
            .choose_pack(&FakeSource, &FakeFormat::of(pack), "sample")
            .expect("a scripted pack with no errors loads");
        let kit = Kit::ready();
        let _ = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        let _ = advance.on_action(HotkeyAction::NextValue, &kit.ports());

        clock.set(on_day(2026, 10, 24));
        let _ = advance.copy_value("sample", "dst-ambiguous", CopyFrom::LastSent, &kit.ports());
        let _ = advance.copy_value("sample", "plain", CopyFrom::LastSent, &kit.ports());
        assert_eq!(
            *kit.by_clipboard.handed.borrow(),
            vec!["2027-10-31 02:30", "text"]
        );
    }
}
