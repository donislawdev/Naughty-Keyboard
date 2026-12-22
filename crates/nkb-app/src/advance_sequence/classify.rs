//! What a delivery outcome means to the sequence and to the tester: the event the
//! machine is given and the sentences the palette says.
//!
//! # Bridging four delivery outcomes onto the machine
//!
//! The sequence machine models four ends to a send, and this is where a real
//! [`SendOutcome`] is sorted onto them:
//!
//! | delivery outcome | event | why |
//! |---|---|---|
//! | the value landed, or was put on the clipboard | `InsertionFinished` | it is done |
//! | no route on this system, from the send OR from the clearing before it | `InsertionFailed` | direct delivery cannot work. The same value goes to the clipboard now |
//! | part of it landed | `Cancelled` | a fragment was left in the field |
//! | nothing was sent (no target, held modifier, clear failed, clipboard busy or refusing, a character the clipboard cannot carry) | `InsertionRefused` | try again, and do NOT switch routes for a passing hiccup |
//!
//! The last row is why `InsertionRefused` exists: folding it into
//! `InsertionFailed` would turn a held Ctrl+Alt into a permanent clipboard mode.
//! The machine returns the STATE for each. The MESSAGE that says which and with
//! what numbers is built here, because the numbers are facts about delivery.

use nkb_core::report::Arrival;
use nkb_core::sequence::Event;
use nkb_core::substitutions::Substitutions;

use super::{Message, Sent, ValueKey};
use crate::ports::{DeliveryError, Following, KeystrokeError, StopReason};
use crate::send_value::{ClearingOutcome, SendOutcome, SkipReason};

/// The value an outcome is about: by identifiers for the program, by its name
/// for the tester, who reads that name in every window (`UX-GUI-105`).
#[derive(Clone, Copy)]
pub(super) struct Named<'a> {
    pub(super) key: &'a ValueKey,
    pub(super) name: &'a str,
}

/// Sorts a delivery outcome onto a sequence event and the message that goes with
/// it. `offensive` rides along so a landed value can be marked, `on_clipboard`
/// so it can say which route it took, and `value` so a refusal can name it and
/// a value that went out carries the identifiers a Copy button needs (`D98`).
pub(super) fn classify(
    outcome: SendOutcome,
    offensive: bool,
    on_clipboard: bool,
    value: Named<'_>,
) -> (Event, Option<Sent>, Vec<Message>) {
    // The one answer to "how did it get there", shared with the report block.
    // `Some` for the three outcomes that carry a value, so the fallbacks below
    // name the case it already gave and are never what the palette shows.
    let arrival = arrival_of(&outcome, on_clipboard);
    match outcome {
        SendOutcome::Sent {
            facts,
            utf16_units,
            clearing,
            following,
            may_alter,
        } => (
            Event::InsertionFinished,
            Some(Sent {
                key: value.key.clone(),
                facts,
                utf16_units,
                offensive,
                cleared: clearing == ClearingOutcome::Done,
                arrival: arrival.unwrap_or(Arrival::Whole),
                // Filled by `attempt`, which read it at the press - and the
                // block, which it builds once the value is the last one.
                target: None,
                report: None,
                within: None,
                breaks: None,
            }),
            notes_after_landing(following, may_alter, clearing),
        ),
        // A fragment was left, or may be on its way (`D158`): interrupted, with
        // how far it got - and WHICH value, so the palette shows the value the
        // report block describes rather than the one before it (`OBS-126`). The
        // interruption is said first, because it is the worse news.
        SendOutcome::Interrupted {
            facts,
            units_sent,
            units_expected,
            clearing,
            reason,
        }
        | SendOutcome::InFlight {
            facts,
            units_sent,
            units_expected,
            clearing,
            reason,
        } => {
            let arrival = arrival.unwrap_or(Arrival::Interrupted {
                units_sent,
                units_expected,
            });
            (
                Event::Cancelled,
                Some(Sent {
                    key: value.key.clone(),
                    facts,
                    utf16_units: units_expected,
                    offensive,
                    cleared: clearing == ClearingOutcome::Done,
                    arrival,
                    target: None,
                    report: None,
                    within: None,
                    breaks: None,
                }),
                std::iter::once(cut_short(arrival, units_sent, units_expected, reason))
                    .chain(skipped_clearing(clearing))
                    .collect(),
            )
        }
        SendOutcome::NotDelivered { error, clearing } => {
            let (event, message) = not_delivered(error, clearing, on_clipboard, value.name);
            (event, None, vec![message])
        }
        // Clearing failed, so the value never went. The reason names both the
        // event and the message.
        SendOutcome::NotCleared { error } => {
            let (event, message) = after_clearing(error);
            (event, None, vec![message])
        }
        // A validated pack cannot describe a value this large, but if one did,
        // nothing was sent and it is said plainly.
        SendOutcome::ValueTooLarge { .. } => (
            Event::InsertionRefused,
            None,
            vec![Message::ValueTooLarge {
                name: value.name.to_owned(),
            }],
        ),
        // deliver_value returns only the five families above. The load-path
        // outcomes cannot arise from an already-loaded value. If one somehow
        // did, nothing is known to have been sent, so refuse and stay quiet
        // rather than invent a message.
        SendOutcome::NotFound
        | SendOutcome::Unreadable { .. }
        | SendOutcome::Refused { .. }
        | SendOutcome::NoSuchIndex { .. }
        | SendOutcome::RouteUnavailable { .. } => (Event::InsertionRefused, None, Vec::new()),
    }
}

/// How the value reached the field, when any of it did.
///
/// `None` for every refusal: nothing new is in the field, so the report block
/// keeps describing the value before.
pub(super) fn arrival_of(outcome: &SendOutcome, on_clipboard: bool) -> Option<Arrival> {
    match outcome {
        SendOutcome::Sent { .. } if on_clipboard => Some(Arrival::OnClipboard),
        // How far the keys could be followed is part of how the value got in:
        // the palette warns of the two that stop short of the application, and
        // the block has to say the same (`D95`, `D145`).
        SendOutcome::Sent { following, .. } => Some(match following {
            Following::Application => Arrival::Whole,
            Following::System => Arrival::TakenBySystem,
            Following::HandedOver => Arrival::HandedOver,
            Following::NotepadSpellCheck => Arrival::NotepadSpellCheck,
        }),
        SendOutcome::Interrupted {
            units_sent,
            units_expected,
            ..
        } => Some(Arrival::Interrupted {
            units_sent: *units_sent,
            units_expected: *units_expected,
        }),
        // `deliver_value` reports a fragment as `Interrupted`, so this is
        // reached only if a route ever reports one another way - and the block
        // still describes the value the fragment belongs to.
        SendOutcome::NotDelivered {
            error:
                DeliveryError::Partial {
                    units_sent,
                    units_expected,
                    ..
                },
            ..
        } => Some(Arrival::Interrupted {
            units_sent: *units_sent,
            units_expected: *units_expected,
        }),
        // The same two ways for a count that is a floor (`D158`).
        SendOutcome::InFlight {
            units_sent,
            units_expected,
            ..
        }
        | SendOutcome::NotDelivered {
            error:
                DeliveryError::InFlight {
                    units_sent,
                    units_expected,
                    ..
                },
            ..
        } => Some(Arrival::InFlight {
            units_sent: *units_sent,
            units_expected: *units_expected,
        }),
        _ => None,
    }
}

/// The sentence of a value cut short, as the block says it: an exact count, or a
/// floor with more of the value perhaps still on its way (`D158`).
fn cut_short(
    arrival: Arrival,
    units_sent: usize,
    units_expected: usize,
    reason: StopReason,
) -> Message {
    if matches!(arrival, Arrival::InFlight { .. }) {
        Message::InFlight {
            units_sent,
            units_expected,
            reason,
        }
    } else {
        Message::Interrupted {
            units_sent,
            units_expected,
            reason,
        }
    }
}

/// What a value that did not go into the field means: the event the machine is
/// given, and the sentence. `name` is of a value the clipboard cannot carry.
fn not_delivered(
    error: DeliveryError,
    clearing: ClearingOutcome,
    on_clipboard: bool,
    name: &str,
) -> (Event, Message) {
    match error {
        // No route at all: the one outcome that moves to the clipboard, and the
        // machine asks for the same value there in the same press.
        DeliveryError::Unsupported { system } => {
            (Event::InsertionFailed, Message::NoDirectRoute { system })
        }
        // The same move for a route the system holds shut until the person allows
        // it: clipboard mode, and the value goes there in the same press.
        DeliveryError::NeedsPermission => (Event::InsertionFailed, Message::NeedsPermission),
        // `deliver_value` reports a fragment as `Interrupted` and keys on their
        // way as `InFlight`, with their value. Reached only if a route ever
        // reports one another way: still said, with how far it got.
        DeliveryError::Partial {
            units_sent,
            units_expected,
            reason,
        } => (
            Event::Cancelled,
            Message::Interrupted {
                units_sent,
                units_expected,
                reason,
            },
        ),
        DeliveryError::InFlight {
            units_sent,
            units_expected,
            reason,
        } => (
            Event::Cancelled,
            Message::InFlight {
                units_sent,
                units_expected,
                reason,
            },
        ),
        // `OBS-157`: the keys stopped before any reached the field. Nothing of
        // the value is in it, so this is a refusal - the counter stays and the
        // same press tries the same value - and NOT a fragment. A field cleared
        // first is empty now, and the tester has to know that.
        DeliveryError::NothingArrived { reason } => (
            Event::InsertionRefused,
            if clearing == ClearingOutcome::Done {
                Message::ClearedThenNothingArrived { reason }
            } else {
                Message::NothingArrived { reason }
            },
        ),
        // Nothing was sent - the field is untouched. Refuse, do NOT degrade.
        DeliveryError::NoTarget => (Event::InsertionRefused, Message::NoTarget),
        DeliveryError::ModifierHeld { which } => (
            Event::InsertionRefused,
            Message::ModifierHeld { key: which },
        ),
        // A state left on, not a key held. Nothing was sent: refuse, and say it.
        DeliveryError::CapsLockOn => (Event::InsertionRefused, Message::CapsLockOn),
        // `attempt` sends this value to the clipboard before classifying, so
        // this arm is reached only if a route other than the direct one ever
        // reported it. Nothing was pressed: refuse, and say why.
        DeliveryError::HigherPrivileges => (Event::InsertionRefused, Message::HigherPrivileges),
        // `D73`: the focus is on a button, a link, a list item - nothing was
        // pressed. Not a window problem, so no clipboard: the tester clicks into
        // a field and the same value goes on the next press.
        DeliveryError::NoTextField => (Event::InsertionRefused, Message::NoTextField),
        // A route held by somebody else. Nothing went out, so the counter stays.
        DeliveryError::Busy => (Event::InsertionRefused, busy(on_clipboard)),
        // Reported by the clipboard route alone - the direct one presses keys
        // and has no clipboard to refuse. A direct route that began to report it
        // would need a sentence of its own. Nothing reached the clipboard, so
        // the counter stays.
        DeliveryError::Refused { detail } => {
            (Event::InsertionRefused, Message::ClipboardFailed { detail })
        }
        // Both routes refuse a character by name rather than lose it: the
        // clipboard, and on Linux the keys and the input method (`OBS-236`).
        // Nothing went out, so the counter stays.
        DeliveryError::CannotCarry { character } => (
            Event::InsertionRefused,
            cannot_carry(on_clipboard, name, character),
        ),
    }
}

/// What a character a route cannot carry tells the tester: that the clipboard
/// would cut the value short, or that the system cannot type it (`OBS-236`).
fn cannot_carry(on_clipboard: bool, name: &str, character: char) -> Message {
    let name = name.to_owned();
    if on_clipboard {
        Message::NotForClipboard { name, character }
    } else {
        Message::CannotType { name, character }
    }
}

/// What a route held by somebody else tells the tester: the clipboard by another
/// application, or the keys of a display by another send of this program (`D157`).
fn busy(on_clipboard: bool) -> Message {
    if on_clipboard {
        Message::ClipboardBusy
    } else {
        Message::TypingBusy
    }
}

/// What a value that went in tells the tester, worse news first (`D95`, `D139`,
/// `D76`, `OBS-141`, `D145`, `OBS-272`): that it may be missing characters
/// because the application could not be followed or is Notepad with its spell
/// check, or that it was only handed to the input method, that a text service of
/// the system may have changed it, and that it landed uncleared, with why.
fn notes_after_landing(
    following: Following,
    may_alter: Substitutions,
    clearing: ClearingOutcome,
) -> Vec<Message> {
    let followed = match following {
        Following::Application => None,
        Following::System => Some(Message::NotPaced),
        Following::HandedOver => Some(Message::HandedOver),
        Following::NotepadSpellCheck => Some(Message::NotepadSpellCheck),
    };
    followed
        .into_iter()
        .chain((!may_alter.is_empty()).then_some(Message::MayBeAltered(may_alter)))
        .chain(skipped_clearing(clearing))
        .collect()
}

/// The sentence a value that went in UNCLEARED carries, if it did (`D76`,
/// `OBS-141`, `D125`, `OBS-258`) - whole or cut short, the field held something
/// before it.
fn skipped_clearing(clearing: ClearingOutcome) -> Option<Message> {
    match clearing {
        ClearingOutcome::Skipped(SkipReason::Unconfirmed) => Some(Message::ClearingSkipped),
        ClearingOutcome::Skipped(SkipReason::Terminal) => Some(Message::ClearingSkippedInTerminal),
        ClearingOutcome::Skipped(SkipReason::ClosedToAccessibility) => {
            Some(Message::ClearingSkippedClosedToAccessibility)
        }
        ClearingOutcome::Skipped(SkipReason::Unanswered) => {
            Some(Message::ClearingSkippedUnanswered)
        }
        ClearingOutcome::Skipped(SkipReason::NoClearingKeys) => {
            Some(Message::ClearingSkippedNoKeys)
        }
        ClearingOutcome::Done | ClearingOutcome::NotAsked => None,
    }
}

/// What a clearing that did not go through means. Nothing was sent either way.
/// The reason tells the machine where to go and the tester what to do.
fn after_clearing(error: KeystrokeError) -> (Event, Message) {
    match error {
        // 🔴 No route to press keys is no route at all - the SAME fact a send
        // would have reported one step later, and the same answer: clipboard
        // mode, with the value going there now. Until `D71` it was sorted as a
        // failed clear, "the field may hold part of its old content", about a
        // field nothing had touched - and it never reached clipboard mode,
        // because the clear goes first (`OBS-129`).
        KeystrokeError::Unsupported { system } => {
            (Event::InsertionFailed, Message::NoDirectRoute { system })
        }
        // The same for a route the system holds shut until the person allows it.
        KeystrokeError::NeedsPermission => (Event::InsertionFailed, Message::NeedsPermission),
        KeystrokeError::NoTarget => (Event::InsertionRefused, Message::NoTarget),
        KeystrokeError::ModifierHeld { which } => (
            Event::InsertionRefused,
            Message::ModifierHeld { key: which },
        ),
        // A partial clear leaves the field in an unknown state: it cannot be
        // trusted to be clear, and nothing goes on top of it.
        KeystrokeError::Partial { .. } => (Event::InsertionRefused, Message::ClearingFailed),
        // `OBS-157`: no clearing key acted, so the field is exactly as it was.
        // "It may hold part of its old content" would be the wrong worry.
        KeystrokeError::NothingArrived { reason } => {
            (Event::InsertionRefused, Message::NothingArrived { reason })
        }
        // Rerouted to the clipboard in `attempt` before it gets here. Reached
        // only if that ever stops. No key was pressed and the field is intact.
        KeystrokeError::HigherPrivileges => (Event::InsertionRefused, Message::HigherPrivileges),
        // `D73`, `OBS-135`: the clearing goes first, so this is where a focus on
        // a list of files is caught - before `Home`, `Shift+End`, `Delete`.
        KeystrokeError::NoTextField => (Event::InsertionRefused, Message::NoTextField),
        // `deliver_value` treats this one as a skip and sends the value, so it
        // does not arrive here. If that ever stops, nothing was pressed and
        // nothing was sent - the careful sentence, which asks to check the field.
        KeystrokeError::FieldUnconfirmed
        | KeystrokeError::InTerminal
        | KeystrokeError::ClosedToAccessibility
        | KeystrokeError::FocusUnanswered
        | KeystrokeError::NoClearingKeys => (Event::InsertionRefused, Message::ClearingFailed),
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
    use crate::advance_sequence::RouteRequest;
    use crate::test_support::*;
    use nkb_core::hotkeys::HotkeyAction;
    use nkb_core::pack::Risk;
    use nkb_core::sequence::{Delivery, Position};

    #[test]
    fn a_partial_send_reports_a_fragment_and_does_not_degrade() {
        let mut advance = chosen(Risk::Normal);
        let outcome = advance.on_action(
            HotkeyAction::NextValue,
            &Kit::with_delivery(FakeDelivery::failing(DeliveryError::Partial {
                units_sent: 3,
                units_expected: 5,
                reason: StopReason::NotTaking,
            }))
            .ports(),
        );
        assert_eq!(
            outcome.messages,
            vec![Message::Interrupted {
                units_sent: 3,
                units_expected: 5,
                reason: StopReason::NotTaking,
            }]
        );
        assert_eq!(advance.sequence().delivery, Delivery::Direct);
    }

    #[test]
    fn an_interrupted_send_shows_the_value_it_cut_short_and_the_block_agrees() {
        // The palette used to keep value ONE on screen beside a sentence about
        // value TWO being half-written, while the block described value two.
        // Now both answer from the same function, and this holds them to it.
        let mut advance = chosen(Risk::Normal);
        let _ = advance.on_action(HotkeyAction::NextValue, &Kit::ready().ports());
        let outcome = advance.on_action(
            HotkeyAction::NextValue,
            &Kit::with_delivery(FakeDelivery::failing(DeliveryError::Partial {
                units_sent: 2,
                units_expected: 4,
                reason: StopReason::NotTaking,
            }))
            .ports(),
        );
        let shown = outcome.sent.expect("the value cut short is shown");
        assert_eq!(shown.facts.reference, "sample/two");
        let cut = Arrival::Interrupted {
            units_sent: 2,
            units_expected: 4,
        };
        assert_eq!(shown.arrival, cut);
        assert_eq!(
            advance.counter(),
            Some((1, 3)),
            "a value cut short is shown, and it is still not a value sent"
        );

        let kit = Kit::ready();
        let _ = advance.on_action(HotkeyAction::CopyReport, &kit.ports());
        let blocks = kit.text.blocks.borrow();
        assert_eq!(blocks[0].reference, shown.facts.reference);
        assert_eq!(blocks[0].arrival, shown.arrival);
    }

    #[test]
    fn an_interrupted_send_on_an_uncleared_field_says_both_worst_first() {
        // The field held something before, the clearing kept its keys out, and
        // then the value stopped part-way: two true things, and the fragment is
        // the worse one. Until `OBS-126` the second was not said at all.
        let mut advance = chosen(Risk::Normal);
        let kit = Kit {
            direct: FakeDelivery::failing(DeliveryError::Partial {
                units_sent: 1,
                units_expected: 5,
                reason: StopReason::NotTaking,
            }),
            keys: FakeKeys::failing(KeystrokeError::FieldUnconfirmed),
            ..Kit::ready()
        };
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert_eq!(
            outcome.messages,
            vec![
                Message::Interrupted {
                    units_sent: 1,
                    units_expected: 5,
                    reason: StopReason::NotTaking,
                },
                Message::ClearingSkipped,
            ]
        );
        let shown = outcome.sent.expect("the value cut short is shown");
        assert!(!shown.cleared);
        assert_eq!(
            shown.utf16_units, 5,
            "the size of the whole value, not of the fragment"
        );
    }

    #[test]
    fn keys_still_on_their_way_name_the_value_keep_the_counter_and_ask_to_look() {
        // `D158`, R18: none is known to have arrived, and the application holds
        // keys it will type when it reads them. "Nothing reached the field, the
        // same shortcut tries again" would put the value in twice.
        let mut advance = chosen(Risk::Normal);
        let _ = advance.on_action(HotkeyAction::NextValue, &Kit::ready().ports());
        let outcome = advance.on_action(
            HotkeyAction::NextValue,
            &Kit::with_delivery(FakeDelivery::failing(DeliveryError::InFlight {
                units_sent: 0,
                units_expected: 4,
                reason: StopReason::Escape,
            }))
            .ports(),
        );
        assert_eq!(
            outcome.messages,
            vec![Message::InFlight {
                units_sent: 0,
                units_expected: 4,
                reason: StopReason::Escape,
            }]
        );
        let shown = outcome.sent.expect("the value on its way is shown");
        assert_eq!(shown.facts.reference, "sample/two");
        assert_eq!(
            shown.arrival,
            Arrival::InFlight {
                units_sent: 0,
                units_expected: 4,
            }
        );
        assert_eq!(advance.counter(), Some((1, 3)), "not a value sent");

        let kit = Kit::ready();
        let _ = advance.on_action(HotkeyAction::CopyReport, &kit.ports());
        assert_eq!(kit.text.blocks.borrow()[0].arrival, shown.arrival);
    }

    #[test]
    fn a_held_modifier_refuses_and_names_it_without_degrading() {
        let mut advance = chosen(Risk::Normal);
        let outcome = advance.on_action(
            HotkeyAction::NextValue,
            &Kit::with_delivery(FakeDelivery::failing(DeliveryError::ModifierHeld {
                which: "Ctrl".to_owned(),
            }))
            .ports(),
        );
        assert_eq!(
            outcome.messages,
            vec![Message::ModifierHeld {
                key: "Ctrl".to_owned()
            }]
        );
        assert_eq!(advance.sequence().delivery, Delivery::Direct);
        assert_eq!(advance.sequence().position, Position::Ready { total: 3 });
    }

    #[test]
    fn caps_lock_on_refuses_without_degrading_and_the_same_value_waits() {
        // A state somebody left on: nothing was sent, the route stays direct and
        // the counter stays, so the press after Caps Lock is off sends this value.
        let mut advance = chosen(Risk::Normal);
        let outcome = advance.on_action(
            HotkeyAction::NextValue,
            &Kit::with_delivery(FakeDelivery::failing(DeliveryError::CapsLockOn)).ports(),
        );
        assert_eq!(outcome.messages, vec![Message::CapsLockOn]);
        assert!(outcome.sent.is_none());
        assert_eq!(advance.sequence().delivery, Delivery::Direct);
        assert_eq!(advance.sequence().position, Position::Ready { total: 3 });
    }

    #[test]
    fn a_failure_to_clear_refuses_the_value() {
        let mut advance = chosen(Risk::Normal);
        let outcome = advance.on_action(
            HotkeyAction::NextValue,
            &Kit::with_keys(FakeKeys::failing(KeystrokeError::ModifierHeld {
                which: "Alt".to_owned(),
            }))
            .ports(),
        );
        assert_eq!(
            outcome.messages,
            vec![Message::ModifierHeld {
                key: "Alt".to_owned()
            }]
        );
        assert!(outcome.sent.is_none());
        assert_eq!(advance.sequence().delivery, Delivery::Direct);
    }

    #[test]
    fn a_busy_route_refuses_the_value_in_its_own_words_and_keeps_the_counter() {
        let mut advance = chosen(Risk::Normal);
        // The keys of the display, held by another send of this program (`D157`).
        let typing = Kit::with_delivery(FakeDelivery::failing(DeliveryError::Busy));
        let outcome = advance.on_action(HotkeyAction::NextValue, &typing.ports());
        assert_eq!(outcome.messages, vec![Message::TypingBusy]);
        assert_eq!(
            advance.sequence().delivery,
            Delivery::Direct,
            "no clipboard"
        );
        assert_eq!(advance.counter(), Some((0, 3)));
        // The clipboard, held by another application.
        let kit = Kit::with_by_clipboard(FakeDelivery::failing(DeliveryError::Busy));
        let _ = advance.choose_route(RouteRequest::Clipboard, &kit.ports());
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert_eq!(outcome.messages, vec![Message::ClipboardBusy]);
        assert!(outcome.sent.is_none());
        assert_eq!(advance.sequence().position, Position::Ready { total: 3 });
        assert_eq!(advance.sequence().delivery, Delivery::ClipboardMode);
    }

    #[test]
    fn a_refusing_clipboard_passes_its_words_on_for_a_value_too() {
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::with_by_clipboard(FakeDelivery::failing(DeliveryError::Refused {
            detail: "no display".to_owned(),
        }));
        let _ = advance.choose_route(RouteRequest::Clipboard, &kit.ports());
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert_eq!(
            outcome.messages,
            vec![Message::ClipboardFailed {
                detail: "no display".to_owned()
            }]
        );
        assert_eq!(advance.counter(), Some((0, 3)));
    }

    #[test]
    fn a_value_a_route_cannot_carry_is_refused_by_name_in_the_words_of_the_route() {
        let mut advance = chosen(Risk::Normal);
        let refusal = || DeliveryError::CannotCarry { character: '\0' };
        // The keys and the input method of Linux (`OBS-236`): no word of a clipboard.
        let typing = Kit::with_delivery(FakeDelivery::failing(refusal()));
        let outcome = advance.on_action(HotkeyAction::NextValue, &typing.ports());
        assert_eq!(
            outcome.messages,
            vec![Message::CannotType {
                name: "Value one".to_owned(),
                character: '\0'
            }]
        );
        assert_eq!(advance.sequence().delivery, Delivery::Direct);
        assert_eq!(advance.counter(), Some((0, 3)));
        let kit = Kit::with_by_clipboard(FakeDelivery::failing(refusal()));
        let _ = advance.choose_route(RouteRequest::Clipboard, &kit.ports());
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert_eq!(
            outcome.messages,
            vec![Message::NotForClipboard {
                name: "Value one".to_owned(),
                character: '\0'
            }]
        );
        assert_eq!(advance.counter(), Some((0, 3)), "OBS-130: it stays put");
    }

    #[test]
    fn a_focus_outside_a_field_refuses_before_the_clearing_and_keeps_the_counter() {
        // The clearing goes first, so on a list of files this is where
        // `Home`, `Shift+End`, `Delete` are stopped (`OBS-135`).
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::with_keys(FakeKeys::failing(KeystrokeError::NoTextField));
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());

        assert!(
            kit.direct.handed.borrow().is_empty(),
            "nothing may be typed when the focus is on a button or a list item"
        );
        assert!(
            kit.by_clipboard.handed.borrow().is_empty(),
            "not a window problem, so not the clipboard either - the tester clicks into a field"
        );
        assert_eq!(outcome.messages, vec![Message::NoTextField]);
        assert!(outcome.sent.is_none());
        assert_eq!(
            advance.counter(),
            Some((0, 3)),
            "nothing went out, so the counter stays and the same value goes next"
        );
        assert!(!outcome.clipboard_for_window);
    }

    #[test]
    fn an_unconfirmed_field_gets_the_value_uncleared_the_counter_moves_and_it_is_said() {
        // The door pressed nothing: an application that does not say what holds
        // its focus may be a grid, where the recipe emptied a whole row. The
        // value is not refused - it lands where the tester put it, on top of
        // what was there, and the palette says so.
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::with_keys(FakeKeys::failing(KeystrokeError::FieldUnconfirmed));
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());

        assert_eq!(*kit.direct.handed.borrow(), vec!["alpha"]);
        assert!(kit.by_clipboard.handed.borrow().is_empty());
        assert_eq!(outcome.messages, vec![Message::ClearingSkipped]);
        let sent = outcome.sent.expect("the value went in");
        assert!(
            !sent.cleared,
            "the marker must not say the field was cleared"
        );
        assert_eq!(advance.counter(), Some((1, 3)));
    }

    #[test]
    fn a_terminal_gets_the_value_uncleared_the_counter_moves_and_the_terminal_is_named() {
        // The door pressed nothing: in a terminal the clearing keys go to the
        // program running in it. The value lands, and the sentence names the
        // terminal - the unconfirmed-field one would say the system does not
        // report a field, which here it does.
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::with_keys(FakeKeys::failing(KeystrokeError::InTerminal));
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());

        assert_eq!(*kit.direct.handed.borrow(), vec!["alpha"]);
        assert!(kit.by_clipboard.handed.borrow().is_empty());
        assert_eq!(outcome.messages, vec![Message::ClearingSkippedInTerminal]);
        let sent = outcome.sent.expect("the value went in");
        assert!(!sent.cleared);
        assert_eq!(advance.counter(), Some((1, 3)));
    }

    #[test]
    fn a_window_closed_to_accessibility_gets_the_value_uncleared_and_its_setting_is_named() {
        // The door pressed nothing, for the reason of an unconfirmed field: the
        // window shows nothing inside it. The value lands as it does there, and
        // the sentence is the one that names the setting - not the general one,
        // which a tester took for a fault of the tool (`OBS-175`).
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::with_keys(FakeKeys::failing(KeystrokeError::ClosedToAccessibility));
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());

        assert_eq!(*kit.direct.handed.borrow(), vec!["alpha"]);
        assert!(kit.by_clipboard.handed.borrow().is_empty());
        assert_eq!(
            outcome.messages,
            vec![Message::ClearingSkippedClosedToAccessibility]
        );
        let sent = outcome.sent.expect("the value went in");
        assert!(!sent.cleared);
        assert_eq!(advance.counter(), Some((1, 3)));
    }

    #[test]
    fn a_focus_not_identified_in_time_gets_the_value_uncleared_and_says_the_time_is_why() {
        // `OBS-258`: a page Firefox had just opened did not answer the look in
        // time, and the general sentence told the tester the focus is no field.
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::with_keys(FakeKeys::failing(KeystrokeError::FocusUnanswered));
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());

        assert_eq!(*kit.direct.handed.borrow(), vec!["alpha"]);
        assert!(kit.by_clipboard.handed.borrow().is_empty());
        assert_eq!(outcome.messages, vec![Message::ClearingSkippedUnanswered]);
        let sent = outcome.sent.expect("the value went in");
        assert!(!sent.cleared);
        assert_eq!(advance.counter(), Some((1, 3)));
    }

    #[test]
    fn a_system_that_cannot_press_the_clearing_keys_gets_the_value_uncleared_and_says_why() {
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::with_keys(FakeKeys::failing(KeystrokeError::NoClearingKeys));
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());

        assert_eq!(*kit.direct.handed.borrow(), vec!["alpha"]);
        assert!(kit.by_clipboard.handed.borrow().is_empty());
        assert_eq!(outcome.messages, vec![Message::ClearingSkippedNoKeys]);
        assert!(!outcome.sent.expect("the value went in").cleared);
        assert_eq!(advance.counter(), Some((1, 3)));
    }

    #[test]
    fn a_cleared_field_whose_value_reached_nothing_is_said_empty_and_the_counter_stays() {
        // Measured: a hook swallowing only characters let the clearing through
        // and none of the value. The field is EMPTY - not as the tester left
        // it, and not holding a fragment - and the same press tries again.
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::with_delivery(FakeDelivery::failing(DeliveryError::NothingArrived {
            reason: StopReason::Dropped,
        }));
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert_eq!(
            outcome.messages,
            vec![Message::ClearedThenNothingArrived {
                reason: StopReason::Dropped
            }]
        );
        assert!(
            outcome.sent.is_none(),
            "nothing of the value is in the field"
        );
        assert_eq!(advance.counter(), Some((0, 3)), "the counter stays");
        assert_eq!(advance.sequence().delivery, Delivery::Direct);
    }

    #[test]
    fn an_uncleared_field_whose_value_reached_nothing_is_as_it_was() {
        let mut advance = chosen(Risk::Normal);
        let kit = Kit {
            direct: FakeDelivery::failing(DeliveryError::NothingArrived {
                reason: StopReason::FocusMoved,
            }),
            keys: FakeKeys::failing(KeystrokeError::FieldUnconfirmed),
            ..Kit::ready()
        };
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        // Not "Not cleared first ... the value went in on top": nothing went in.
        assert_eq!(
            outcome.messages,
            vec![Message::NothingArrived {
                reason: StopReason::FocusMoved
            }]
        );
        assert_eq!(advance.counter(), Some((0, 3)));
    }

    #[test]
    fn clearing_keys_that_reached_nothing_leave_the_field_as_it_was_and_send_nothing() {
        // Measured under another program's `BlockInput`: the field kept its own
        // content, and "it may hold part of its old content" was the wrong worry.
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::with_keys(FakeKeys::failing(KeystrokeError::NothingArrived {
            reason: StopReason::Dropped,
        }));
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert!(kit.direct.handed.borrow().is_empty(), "no value on top");
        assert!(kit.by_clipboard.handed.borrow().is_empty());
        assert_eq!(
            outcome.messages,
            vec![Message::NothingArrived {
                reason: StopReason::Dropped
            }]
        );
        assert_eq!(advance.counter(), Some((0, 3)));
    }

    #[test]
    fn a_value_sent_without_following_the_application_says_characters_may_be_missing() {
        // `D95` point 2: the route could not join the focused queue, so it typed as
        // before `D95` - which is when characters vanish (`OBS-158`). And `OBS-272`:
        // Notepad took every key, and its spell check may have dropped or changed
        // some. Either way the value counts as sent, the tester is told to check
        // it, and the ticket is told the same rather than "typed whole".
        for (delivery, said, arrival) in [
            (
                FakeDelivery::unpaced(),
                Message::NotPaced,
                Arrival::TakenBySystem,
            ),
            (
                FakeDelivery::into_notepad(),
                Message::NotepadSpellCheck,
                Arrival::NotepadSpellCheck,
            ),
        ] {
            let mut advance = chosen(Risk::Normal);
            let kit = Kit::with_delivery(delivery);
            let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
            assert_eq!(outcome.messages, vec![said]);
            assert!(outcome.sent.is_some());
            assert_eq!(advance.counter(), Some((1, 3)));
            assert_eq!(kit.text.blocks.borrow()[0].arrival, arrival);
        }

        let mut paced = chosen(Risk::Normal);
        let ready = Kit::ready();
        let quiet = paced.on_action(HotkeyAction::NextValue, &ready.ports());
        assert!(quiet.messages.is_empty(), "a paced send says nothing extra");
        assert_eq!(ready.text.blocks.borrow()[0].arrival, Arrival::Whole);
        assert!(ready.text.blocks.borrow()[0].may_alter.is_empty());
    }

    #[test]
    fn a_value_handed_to_the_input_method_is_sent_and_never_said_to_be_in_the_field() {
        // `D145`: on Wayland the text is committed from an input method engine, and
        // not even whether a field had the focus can be followed afterwards. The value
        // counts as sent, and the tester is told that it was handed over.
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::with_delivery(FakeDelivery::handing_over());
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert_eq!(outcome.messages, vec![Message::HandedOver]);
        assert!(outcome.sent.is_some());
        assert_eq!(advance.counter(), Some((1, 3)));
        // Nor does the block say "typed whole" of it.
        assert_eq!(kit.text.blocks.borrow()[0].arrival, Arrival::HandedOver);
    }

    #[test]
    fn a_value_the_system_may_have_changed_says_which_services_could_have_acted() {
        // `D139`: the value went in and counts as sent, and the tester is told
        // that a text service of the system could have changed it - which ones.
        let mut advance = chosen(Risk::Normal);
        let services = Substitutions {
            capitalization: true,
            period: true,
            ..Substitutions::NONE
        };
        let kit = Kit::with_delivery(FakeDelivery::altering(services));
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert_eq!(outcome.messages, vec![Message::MayBeAltered(services)]);
        assert!(outcome.sent.is_some());
        assert_eq!(advance.counter(), Some((1, 3)));
        // The ticket is told the same, and the shortcut's block later on too.
        assert_eq!(kit.text.blocks.borrow()[0].may_alter, services);
        let copied = advance.on_action(HotkeyAction::CopyReport, &kit.ports());
        assert!(matches!(
            copied.messages[..],
            [Message::ReportCopied { .. }]
        ));
        assert_eq!(kit.text.blocks.borrow()[1].may_alter, services);

        // Nothing on, or nothing that could act: nothing said.
        let mut quiet = chosen(Risk::Normal);
        let none = quiet.on_action(
            HotkeyAction::NextValue,
            &Kit::with_delivery(FakeDelivery::altering(Substitutions::NONE)).ports(),
        );
        assert!(none.messages.is_empty());
    }

    #[test]
    fn a_refusal_from_the_send_itself_says_the_same_and_the_value_waits() {
        // Without clearing - or when the focus moved between the clearing and
        // the value - the send refuses on its own.
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::with_delivery(FakeDelivery::failing(DeliveryError::NoTextField));
        let first = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert_eq!(first.messages, vec![Message::NoTextField]);
        assert!(kit.by_clipboard.handed.borrow().is_empty());

        // The tester clicks into a field: the next press sends the SAME value.
        let ordinary = Kit::ready();
        let second = advance.on_action(HotkeyAction::NextValue, &ordinary.ports());
        assert_eq!(*ordinary.direct.handed.borrow(), vec!["alpha"]);
        assert!(second.messages.is_empty());
        assert_eq!(advance.counter(), Some((1, 3)));
    }
}
