//! One press that sends a value: the window read once, the route chosen once, the value
//! delivered, and the sequence told how it ended.

use nkb_core::sequence::{Delivery, Effect, Event, Sequence};
use nkb_core::substitutions::Substitutions;

use super::next::offensive;
use super::report::{AsSent, LastSent};
use super::{AdvanceSequence, InFlight, Message, Outcome, Ports, Sent, ValueKey, classify};
use crate::ports::{DeliveryError, KeystrokeError};
use crate::send_value::{Chosen, Clearing, OnTheWay, SendOutcome, deliver_value};

impl AdvanceSequence {
    /// Delivers value `index` from the held pack and settles the sequence.
    ///
    /// # At most two attempts, and why there is a second
    ///
    /// A direct send that finds no route switches the sequence to clipboard
    /// mode, and the machine asks for the SAME value again in the same press -
    /// "switching to clipboard mode, press paste now" (`product-spec.md` 9.3,
    /// `D71`). The machine asks that once by construction. Were it ever to ask
    /// a second time, the flight is ended here instead of repeated: a value must
    /// never be left in flight, and a route must never be asked forever.
    pub(super) fn send(&mut self, index: usize, ports: &Ports<'_>) -> Outcome {
        let first = self.attempt(index, ports);
        let Some(again) = first.again else {
            return self.settled(first.sent, first.messages, first.attempted);
        };
        let second = self.attempt(again, ports);
        if second.again.is_some() {
            self.sequence = self.sequence.apply(Event::InsertionRefused).sequence;
        }
        let mut messages = first.messages;
        messages.extend(second.messages);
        // The first attempt reached the route, so a press queued behind this
        // one was pressed while the tool was busy - whatever the second did.
        self.settled(second.sent, messages, true)
    }

    /// One try at value `index`, by the route the delivery axis names.
    fn attempt(&mut self, index: usize, ports: &Ports<'_>) -> Attempt {
        // 🔴 THE choice between the two implementations, and the only one
        // (`D71`, `ports::ValueDelivery`). The clipboard route clears
        // nothing, because it presses nothing: the tester selects and pastes.
        let (route, clearing) = match self.sequence.delivery {
            Delivery::Direct => (ports.direct, self.clearing),
            Delivery::ClipboardMode => (ports.by_clipboard, Clearing::Keep),
        };
        let on_clipboard = self.sequence.delivery == Delivery::ClipboardMode;

        // A SendValue effect only comes from a chosen pack, so this is present.
        // If it somehow is not, say so rather than reach into a `None`.
        let Some(loaded) = self.loaded.as_ref() else {
            return refuse(&mut self.sequence, vec![Message::NoPack]);
        };

        // Refuse before touching the field if nothing is focused: the value
        // would otherwise land in the launching window. Measured as real in the
        // step-2 probe, not hypothetical. The clipboard route always has a
        // target, because its value does not go to the focused window at all.
        //
        // 🔴 Read ONCE (`D148`). What the tester is told, the field the
        // clearing is allowed in and the keys of the value are all about this
        // window. A window that comes to the front later - during the wait for
        // a held modifier, or between the clearing and the value - gets nothing.
        let Some(target) = route.target() else {
            return refuse(&mut self.sequence, vec![Message::NoTarget]);
        };

        let Some(value) = index
            .checked_sub(1)
            .and_then(|at| loaded.pack.values.get(at))
        else {
            // The machine asked for an index the pack does not hold, which would
            // be a machine/pack disagreement rather than a delivery problem.
            return refuse(&mut self.sequence, Vec::new());
        };
        let offensive = offensive(&loaded.pack, value);
        let within = loaded.within(index);
        let key = ValueKey {
            pack: loaded.pack.id.clone(),
            value: value.id.clone(),
        };
        // Where a typed value goes, read at the press and before any key
        // (UX8, `D104`): the program and the kind of control. Never for the
        // clipboard route - its value goes wherever the tester pastes it.
        let inspected = if on_clipboard {
            None
        } else {
            Some(ports.inspector.inspect(target))
        };
        let mut on_clipboard = on_clipboard;
        let mut tell = telling(ports, offensive);
        let chosen = Chosen {
            pack: &loaded.pack,
            value,
            warnings: loaded.warnings,
            on: self.clock.today(),
        };
        let means = |delivery| crate::send_value::Means {
            delivery,
            keys: ports.keys,
            halt: ports.halt,
        };
        let mut outcome = deliver_value(chosen, target, means(route), clearing, &mut tell);

        // `D72`: the direct route refused a window with higher privileges before
        // pressing a single key. Not a hiccup to retry and not a system without
        // a route: THIS window takes no typing, so the same value goes to the
        // clipboard now, and the tester hears why once per window.
        let mut messages = Vec::new();
        if !on_clipboard && refused_for_privileges(&outcome) {
            if self.window_on_clipboard != Some(target) {
                messages.push(Message::HigherPrivileges);
            }
            self.window_on_clipboard = Some(target);
            on_clipboard = true;
            // Meant for the same window: the clipboard takes it whatever the
            // target says, and the tester carries it there.
            outcome = deliver_value(
                chosen,
                target,
                means(ports.by_clipboard),
                Clearing::Keep,
                &mut tell,
            );
        } else {
            // The direct route took this window, or the sequence is in clipboard
            // mode anyway: no window of ours is waiting on the clipboard.
            self.window_on_clipboard = None;
        }

        // The `D72` detour above went to the clipboard: the window that was read
        // received nothing.
        let target = if on_clipboard { None } else { inspected };
        let arrival = classify::arrival_of(&outcome, on_clipboard);
        let last = arrival.map(|arrival| {
            let as_sent = AsSent {
                arrival,
                may_alter: may_alter_of(&outcome),
                target: target.clone(),
                on: chosen.on,
            };
            LastSent::new(loaded, value, as_sent)
        });
        // Only when THIS value became the last one: otherwise the block would
        // describe the value before it.
        let report = last.as_ref().and_then(|last| last.text(ports));
        let named = classify::Named {
            key: &key,
            name: &value.name,
        };
        let (event, sent, classified) = classify::classify(outcome, offensive, on_clipboard, named);
        let sent = sent.map(|sent| Sent {
            target,
            report,
            within,
            breaks: value.breaks.as_deref().map(Box::from),
            ..sent
        });
        if last.is_some() {
            self.last = last;
        }
        messages.extend(classified);
        let step = self.sequence.apply(event);
        self.sequence = step.sequence;
        Attempt {
            sent,
            messages,
            attempted: true,
            again: send_index(&step),
        }
    }
}

/// What the palette hears while a value is on its way: how far it got, and a
/// wait for the person to allow the keys.
fn telling(ports: &Ports<'_>, offensive: bool) -> impl FnMut(OnTheWay<'_>) {
    move |way| match way {
        OnTheWay::Typing(sending) => (ports.progress)(InFlight {
            facts: sending.facts.clone(),
            offensive,
            progress: sending.progress,
        }),
        OnTheWay::Waiting(waiting) => (ports.waiting)(waiting),
    }
}

/// What one attempt at a value produced, before the sequence is settled.
struct Attempt {
    sent: Option<Sent>,
    messages: Vec<Message>,
    /// Whether the route was reached at all - see [`Outcome::attempted_send`].
    attempted: bool,
    /// The value the machine asks for once more, by index - only after a
    /// direct send found no route and the sequence moved to the clipboard.
    again: Option<usize>,
}

/// Refuses before the route was reached: the sequence goes back to where it
/// stood, and nothing new is in the field.
///
/// Takes the sequence rather than `self`, because the caller still holds the
/// pack borrowed and the two fields are separate.
fn refuse(sequence: &mut Sequence, messages: Vec<Message>) -> Attempt {
    *sequence = sequence.apply(Event::InsertionRefused).sequence;
    Attempt {
        sent: None,
        messages,
        attempted: false,
        again: None,
    }
}

/// The text services that could have changed the value on its way in, for the
/// block - the set the palette names (`D139`). Only a value that went in whole
/// has them: the route does not ask for a fragment, whose cut is the worse news.
fn may_alter_of(outcome: &SendOutcome) -> Substitutions {
    match outcome {
        SendOutcome::Sent { may_alter, .. } => *may_alter,
        _ => Substitutions::NONE,
    }
}

/// Whether the direct route refused because the window in front runs with
/// higher privileges - from the clearing, which goes first, or from the send.
/// Either way no key was pressed (`D72`).
fn refused_for_privileges(outcome: &SendOutcome) -> bool {
    matches!(
        outcome,
        SendOutcome::NotCleared {
            error: KeystrokeError::HigherPrivileges
        } | SendOutcome::NotDelivered {
            error: DeliveryError::HigherPrivileges,
            ..
        }
    )
}

/// The `index` a step asks to send, if it asks at all.
pub(super) fn send_index(step: &nkb_core::sequence::Step) -> Option<usize> {
    step.effects.iter().find_map(|effect| match effect {
        Effect::SendValue { index } => Some(*index),
        _ => None,
    })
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
    use crate::ports::{Progress, TargetRef, Waiting};
    use crate::test_support::*;
    use nkb_core::hotkeys::HotkeyAction;
    use nkb_core::pack::Risk;
    use nkb_core::report::{Arrival, ControlKind, Target};
    use nkb_core::sequence::Position;

    #[test]
    fn a_value_on_its_way_is_heard_with_its_risk_in_the_order_the_route_said() {
        // `OBS-160`: the palette draws the value while it goes. It hears the
        // value the machine asked for, whether it is offensive, and how far it
        // got - every report, in order - and it is the value that went out.
        let mut advance = chosen(Risk::Offensive);
        let steps = [
            Progress {
                units_arrived: 2,
                units_total: 5,
            },
            Progress {
                units_arrived: 4,
                units_total: 5,
            },
        ];
        let kit = Kit::with_delivery(FakeDelivery::ready().reporting(&steps));
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        let sent = outcome.sent.expect("the value went out");
        let heard = kit.heard.borrow();
        assert_eq!(
            heard.iter().map(|h| h.progress).collect::<Vec<_>>(),
            steps.to_vec()
        );
        assert!(heard.iter().all(|h| h.offensive), "the risk travels too");
        assert!(
            heard.iter().all(|h| h.facts == sent.facts),
            "the value heard on the way is the value sent"
        );
    }

    #[test]
    fn a_send_too_short_to_report_is_heard_not_at_all() {
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::ready();
        let _ = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert!(kit.heard.borrow().is_empty());
    }

    /// `D101`: at the cursor, a press types the value and presses NO other key -
    /// the clearing recipe never reaches the keyboard port - and the value is
    /// not marked cleared. Back to the line, the next press clears again. The
    /// sequence moves the same either way.
    #[test]
    fn at_the_cursor_a_value_goes_in_with_no_clearing_and_the_line_comes_back() {
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::ready();
        assert_eq!(advance.clearing(), Clearing::Line, "the line by default");
        advance.set_clearing(Clearing::Keep);
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        let sent = outcome.sent.expect("value one went in at the cursor");
        assert!(!sent.cleared, "nothing was cleared, and the value says so");
        assert_eq!(
            *kit.keys.requests.borrow(),
            0,
            "a key other than the value's"
        );
        assert!(outcome.messages.is_empty(), "{:?}", outcome.messages);
        assert_eq!(advance.counter(), Some((1, 3)));

        advance.set_clearing(Clearing::Line);
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert!(outcome.sent.expect("value two").cleared);
        assert_eq!(*kit.keys.requests.borrow(), 1, "the line is cleared again");
        assert_eq!(advance.counter(), Some((2, 3)));
    }

    /// `D145` point 76: the clearing is the first thing a press does, and on a Wayland
    /// desktop the first one waits for the person. The palette hears the wait through the
    /// ports, in order, and the value still goes in once it is over. At the cursor nothing
    /// is pressed, so nothing is waited for.
    #[test]
    fn a_press_that_waits_for_the_person_to_allow_the_keys_is_heard_through_the_ports() {
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::with_keys(FakeKeys::asking_the_person());
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert!(outcome.sent.expect("the value went in").cleared);
        assert_eq!(
            *kit.waited.borrow(),
            [Waiting::Asking, Waiting::ForConsent, Waiting::Answered]
        );

        advance.set_clearing(Clearing::Keep);
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert!(outcome.sent.is_some());
        assert_eq!(
            kit.waited.borrow().len(),
            3,
            "a press at the cursor waited for no one"
        );
    }

    #[test]
    fn no_target_refuses_the_send_without_degrading() {
        let mut advance = chosen(Risk::Normal);
        let outcome = advance.on_action(
            HotkeyAction::NextValue,
            &Kit::with_delivery(FakeDelivery::without_target()).ports(),
        );
        assert_eq!(outcome.messages, vec![Message::NoTarget]);
        assert!(outcome.sent.is_none());
        assert_eq!(advance.sequence().position, Position::Ready { total: 3 });
        assert_eq!(advance.sequence().delivery, Delivery::Direct);
    }

    #[test]
    fn an_offensive_value_is_marked_from_the_pack_default() {
        let mut advance = chosen(Risk::Offensive);
        let outcome = advance.on_action(HotkeyAction::NextValue, &Kit::ready().ports());
        let sent = outcome.sent.expect("sent");
        assert!(sent.offensive, "an offensive pack marks its values");
    }

    fn in_a_terminal() -> Target {
        Target {
            program: Some(String::from("WindowsTerminal.exe")),
            field: ControlKind::Terminal,
        }
    }

    #[test]
    fn a_typed_value_says_where_it_went_as_read_once_at_the_press() {
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::with_inspector(in_a_terminal());
        kit.direct.set_target(Some(TargetRef(42)));

        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        let _ = advance.on_action(HotkeyAction::CopyReport, &kit.ports());

        assert_eq!(
            outcome.sent.and_then(|sent| sent.target),
            Some(in_a_terminal())
        );
        assert_eq!(
            *kit.inspector.asked.borrow(),
            vec![TargetRef(42)],
            "asked once, about the window of the press"
        );
        let blocks = kit.text.blocks.borrow();
        assert_eq!(
            blocks.first().and_then(|block| block.target.clone()),
            Some(in_a_terminal()),
            "the block says what the palette said"
        );
    }

    #[test]
    fn one_press_reads_its_window_once_and_aims_the_clearing_and_the_value_at_it() {
        // `D148`: read again for each step, a window that came to the front
        // between them would get keys meant for the field confirmed in the first.
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::ready();
        kit.direct.set_target(Some(TargetRef(42)));

        let _ = advance.on_action(HotkeyAction::NextValue, &kit.ports());

        assert_eq!(kit.direct.targets_asked.get(), 1, "read once, at the press");
        assert_eq!(*kit.inspector.asked.borrow(), vec![TargetRef(42)]);
        assert_eq!(
            *kit.keys.aimed.borrow(),
            vec![TargetRef(42)],
            "the clearing"
        );
        assert_eq!(*kit.direct.aimed.borrow(), vec![TargetRef(42)], "the value");
    }

    #[test]
    fn the_palettes_flag_to_stop_reaches_the_clearing_and_the_value() {
        // R03: the route reads the flag between keys. A port that was handed
        // another flag, or none, would type on after the palette closed.
        let kit = Kit::ready();
        kit.halt.store(true, std::sync::atomic::Ordering::Relaxed);
        let _ = chosen(Risk::Normal).on_action(HotkeyAction::NextValue, &kit.ports());
        // The clearing, then the value.
        let handed = (kit.keys.halted.take(), kit.direct.halted.take());
        assert_eq!(handed, (vec![true], vec![true]));
    }

    #[test]
    fn a_value_put_on_the_clipboard_names_no_target_and_asks_nothing() {
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::with_inspector(in_a_terminal());
        let _ = advance.choose_route(RouteRequest::Clipboard, &kit.ports());

        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        let _ = advance.on_action(HotkeyAction::CopyReport, &kit.ports());

        assert_eq!(outcome.sent.and_then(|sent| sent.target), None);
        assert!(kit.inspector.asked.borrow().is_empty());
        let blocks = kit.text.blocks.borrow();
        assert_eq!(blocks.first().and_then(|block| block.target.clone()), None);
    }

    #[test]
    fn a_value_sent_to_the_clipboard_for_a_window_with_higher_privileges_names_no_target() {
        // `D72`: the window was read at the press, and then received nothing -
        // the value went to the clipboard for the tester to paste.
        let mut advance = chosen(Risk::Normal);
        let kit = a_higher_window();

        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        let _ = advance.on_action(HotkeyAction::CopyReport, &kit.ports());

        let sent = outcome.sent.expect("the value went to the clipboard");
        assert_eq!(sent.arrival, Arrival::OnClipboard);
        assert_eq!(sent.target, None);
        let blocks = kit.text.blocks.borrow();
        assert_eq!(blocks.first().and_then(|block| block.target.clone()), None);
    }
}
