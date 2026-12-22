//! Which way values travel: straight into the field, or onto the clipboard for the
//! tester to paste - for the whole sequence (`D71`) or for one window (`D72`).
//!
//! # Two routes, one choice (`D71`)
//!
//! Values reach the field straight, or through the clipboard for the tester to
//! paste. Both are implementations of `ValueDelivery`, and [`AdvanceSequence`]
//! picks one by the sequence's delivery axis in exactly one place. Everything
//! after that choice - building the value, counting it, reporting it - is the
//! same code. On the clipboard route nothing clears the field and NOTHING is
//! pressed: the tester selects and pastes.
//!
//! # The clipboard for one window (`D72`, step 5b)
//!
//! A window running with higher privileges than the tool takes no typing: the
//! system drops every keystroke and reports success (`OBS-128`). The direct
//! route asks before pressing anything and refuses with `HigherPrivileges`. That
//! refusal is not "try again" and not "clipboard for good": `ux-spec.md` 8 asks
//! for clipboard mode FOR THAT WINDOW. So the same value goes to the clipboard in
//! the same press, the tester is told once per window, and the view shows the
//! bar until another window comes to the front - [`AdvanceSequence::on_idle`]
//! notices that. The machine's delivery axis does not move: this is not a mode
//! the sequence is in, it is a fact about the window in front, and the direct
//! route is asked again at every press, so a closed window whose handle comes
//! back on another process cannot keep a value away from a field that takes it.

use nkb_core::sequence::{Delivery, Effect, Event};

use super::{AdvanceSequence, Message, Outcome, Ports, announce};
use crate::ports::Availability;

/// How the palette was asked to deliver values, before the first press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteRequest {
    /// Straight into the field, where this system has a way to.
    Direct,
    /// Through the clipboard - `nkb-gui --clipboard`.
    Clipboard,
}

impl AdvanceSequence {
    /// Settles how values will travel, before the first press, and says what
    /// the tester has to know about it.
    ///
    /// Called once at start, after the shortcuts are known to work - a palette
    /// that nothing can drive must not tell the tester to paste each value.
    ///
    /// Direct delivery with no route on this system starts in clipboard mode AT
    /// ONCE: failing the first press to discover what `availability` already
    /// knew would be the pretending `ux-spec.md` 8 forbids.
    #[must_use]
    pub fn choose_route(&mut self, request: RouteRequest, ports: &Ports<'_>) -> Vec<Message> {
        let announcement = match request {
            RouteRequest::Clipboard => Message::ClipboardMode,
            RouteRequest::Direct => match ports.direct.availability() {
                Availability::Ready => return Vec::new(),
                Availability::Unavailable { reason } => Message::NoDirectRoute { system: reason },
                Availability::NeedsPermission => Message::NeedsPermission,
            },
        };
        let step = self.sequence.apply(Event::UseClipboard);
        self.sequence = step.sequence;
        // Said only when the machine actually entered the mode: a second
        // request finds it on already, and the warning is owed once.
        if step.effects.contains(&Effect::AnnounceClipboardMode) {
            vec![announcement]
        } else {
            step.effects.iter().filter_map(announce).collect()
        }
    }

    /// Turns clipboard mode off - the tester's click in the palette (`D99`).
    ///
    /// Only where the direct route is there to take the values: a system
    /// without one keeps the mode and says why, in the sentence that put it
    /// there. Turning on goes through [`Self::choose_route`] with
    /// [`RouteRequest::Clipboard`], which already warns that the clipboard is
    /// replaced.
    #[must_use]
    pub fn leave_clipboard(&mut self, ports: &Ports<'_>) -> Vec<Message> {
        if self.sequence.delivery == Delivery::Direct {
            return Vec::new();
        }
        match ports.direct.availability() {
            Availability::Ready => {}
            Availability::Unavailable { reason } => {
                return vec![Message::NoDirectRoute { system: reason }];
            }
            Availability::NeedsPermission => return vec![Message::NeedsPermission],
        }
        let step = self.sequence.apply(Event::UseDirect);
        self.sequence = step.sequence;
        if step.effects.contains(&Effect::AnnounceDirect) {
            vec![Message::ClipboardModeOff]
        } else {
            step.effects.iter().filter_map(announce).collect()
        }
    }

    /// Whether values for the window in front go to the clipboard because it
    /// runs with higher privileges - see [`Outcome::clipboard_for_window`].
    #[must_use]
    pub fn clipboard_for_window(&self) -> bool {
        self.window_on_clipboard.is_some()
    }

    /// Between presses: notices that the window whose values went to the
    /// clipboard is no longer in front, so the bar can go (`ux-spec.md` 8).
    ///
    /// Asks for the window in front only while that state holds, and asks for
    /// nothing else - the tool does not watch which windows the tester visits.
    /// `None` when nothing changed, so the caller draws nothing.
    pub fn on_idle(&mut self, ports: &Ports<'_>) -> Option<Outcome> {
        let window = self.window_on_clipboard?;
        if ports.direct.target() == Some(window) {
            return None;
        }
        self.window_on_clipboard = None;
        Some(self.settled(None, Vec::new(), false))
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
    use crate::ports::{DeliveryError, KeystrokeError, TargetRef};
    use crate::test_support::*;
    use nkb_core::hotkeys::HotkeyAction;
    use nkb_core::pack::Risk;
    use nkb_core::report::Arrival;

    #[test]
    fn no_route_switches_to_the_clipboard_and_puts_that_same_value_there() {
        // D71, product-spec.md 9.3: "switching to clipboard mode, press paste
        // now" - in the same press, with the value that did not arrive.
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::with_delivery(FakeDelivery::failing(DeliveryError::Unsupported {
            system: "macOS".to_owned(),
        }));
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert_eq!(
            outcome.messages,
            vec![Message::NoDirectRoute {
                system: "macOS".to_owned()
            }]
        );
        assert_eq!(advance.sequence().delivery, Delivery::ClipboardMode);
        assert_eq!(*kit.by_clipboard.handed.borrow(), vec!["alpha"]);
        let sent = outcome.sent.expect("value one went to the clipboard");
        assert_eq!(sent.facts.reference, "sample/one");
        assert!(sent.arrival == Arrival::OnClipboard);
        assert!(!sent.cleared, "the clipboard route clears nothing");
        assert_eq!(
            advance.counter(),
            Some((1, 3)),
            "placed on the clipboard counts as sent - ux-spec.md 8"
        );
        assert!(outcome.attempted_send);
    }

    #[test]
    fn no_route_found_by_the_clearing_is_no_route_not_a_failed_clear() {
        // OBS-129: the clearing goes first, so on a system with no route the
        // keys answer before the value can. It used to say the field "may hold
        // part of its old content" about a field nothing had touched.
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::with_keys(FakeKeys::failing(KeystrokeError::Unsupported {
            system: "Linux".to_owned(),
        }));
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert_eq!(
            outcome.messages,
            vec![Message::NoDirectRoute {
                system: "Linux".to_owned()
            }]
        );
        assert!(!outcome.messages.contains(&Message::ClearingFailed));
        assert_eq!(advance.sequence().delivery, Delivery::ClipboardMode);
        assert!(
            kit.direct.handed.borrow().is_empty(),
            "the value never went direct"
        );
        assert_eq!(*kit.by_clipboard.handed.borrow(), vec!["alpha"]);
    }

    #[test]
    fn in_clipboard_mode_nothing_is_pressed_and_every_value_goes_to_the_clipboard() {
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::ready();
        assert_eq!(
            advance.choose_route(RouteRequest::Clipboard, &kit.ports()),
            vec![Message::ClipboardMode]
        );
        let _ = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        let _ = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        let outcome = advance.on_action(HotkeyAction::PreviousValue, &kit.ports());

        assert_eq!(
            *kit.keys.requests.borrow(),
            0,
            "clipboard mode presses NOTHING - the tester pastes (D71)"
        );
        assert!(kit.direct.handed.borrow().is_empty());
        assert_eq!(
            *kit.by_clipboard.handed.borrow(),
            vec!["alpha", "beta", "alpha"]
        );
        let sent = outcome.sent.expect("value one went to the clipboard again");
        assert!(sent.arrival == Arrival::OnClipboard && !sent.cleared);
        assert!(
            outcome.messages.is_empty(),
            "the bar says it, not every press"
        );
    }

    #[test]
    fn a_system_without_a_route_starts_in_clipboard_mode_and_says_why() {
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::with_delivery(FakeDelivery::unavailable("macOS"));
        assert_eq!(
            advance.choose_route(RouteRequest::Direct, &kit.ports()),
            vec![Message::NoDirectRoute {
                system: "macOS".to_owned()
            }]
        );
        assert_eq!(advance.sequence().delivery, Delivery::ClipboardMode);
        assert_eq!(
            advance.counter(),
            Some((0, 3)),
            "choosing a route sends nothing"
        );
        assert!(kit.by_clipboard.handed.borrow().is_empty());
    }

    #[test]
    fn a_system_with_a_route_stays_direct_and_says_nothing() {
        let mut advance = chosen(Risk::Normal);
        assert!(
            advance
                .choose_route(RouteRequest::Direct, &Kit::ready().ports())
                .is_empty()
        );
        assert_eq!(advance.sequence().delivery, Delivery::Direct);
    }

    #[test]
    fn asking_for_clipboard_mode_twice_warns_once() {
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::ready();
        let _ = advance.choose_route(RouteRequest::Clipboard, &kit.ports());
        assert!(
            advance
                .choose_route(RouteRequest::Clipboard, &kit.ports())
                .is_empty()
        );
    }

    #[test]
    fn turning_clipboard_mode_off_types_the_next_value_into_the_field() {
        // D99: the tester's click. The value after it is typed, the one before
        // it stays where it went, and the place in the pack carries on.
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::ready();
        let _ = advance.choose_route(RouteRequest::Clipboard, &kit.ports());
        let _ = advance.on_action(HotkeyAction::NextValue, &kit.ports());

        assert_eq!(
            advance.leave_clipboard(&kit.ports()),
            vec![Message::ClipboardModeOff]
        );
        assert_eq!(advance.sequence().delivery, Delivery::Direct);
        assert_eq!(advance.counter(), Some((1, 3)), "turning off sends nothing");

        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert_eq!(*kit.direct.handed.borrow(), vec!["beta"]);
        assert_eq!(*kit.by_clipboard.handed.borrow(), vec!["alpha"]);
        assert_eq!(advance.counter(), Some((2, 3)));
        assert!(
            outcome.messages.is_empty(),
            "a typed value after the switch is an ordinary send"
        );
    }

    #[test]
    fn turning_off_clipboard_mode_that_is_not_on_says_nothing() {
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::ready();
        assert!(advance.leave_clipboard(&kit.ports()).is_empty());
        assert_eq!(advance.sequence().delivery, Delivery::Direct);

        let _ = advance.choose_route(RouteRequest::Clipboard, &kit.ports());
        let _ = advance.leave_clipboard(&kit.ports());
        assert!(
            advance.leave_clipboard(&kit.ports()).is_empty(),
            "a second click on a mode already off said something"
        );

        // Not in the mode on a system without a route - before the start route
        // is chosen. Asking about the route there would say values now go to
        // the clipboard, which they do not.
        let mut not_yet = chosen(Risk::Normal);
        let without = Kit::with_delivery(FakeDelivery::unavailable("macOS"));
        assert!(not_yet.leave_clipboard(&without.ports()).is_empty());
        assert_eq!(not_yet.sequence().delivery, Delivery::Direct);
    }

    #[test]
    fn a_system_without_a_route_keeps_clipboard_mode_and_says_why() {
        // Leaving would promise typing this build cannot do: the mode stays and
        // the sentence is the one that put it there.
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::with_delivery(FakeDelivery::unavailable("macOS"));
        let _ = advance.choose_route(RouteRequest::Direct, &kit.ports());
        assert_eq!(
            advance.leave_clipboard(&kit.ports()),
            vec![Message::NoDirectRoute {
                system: "macOS".to_owned()
            }]
        );
        assert_eq!(advance.sequence().delivery, Delivery::ClipboardMode);
    }

    #[test]
    fn a_route_the_system_holds_shut_starts_in_clipboard_mode_and_says_how_to_open_it() {
        // `D138`: the permission is the tester's to give, so the sentence is not
        // the one for a build that cannot type, and the click that would leave
        // the mode finds the same door shut and says the same thing.
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::with_delivery(FakeDelivery::needs_permission());
        assert_eq!(
            advance.choose_route(RouteRequest::Direct, &kit.ports()),
            vec![Message::NeedsPermission]
        );
        assert_eq!(advance.sequence().delivery, Delivery::ClipboardMode);
        assert_eq!(
            advance.leave_clipboard(&kit.ports()),
            vec![Message::NeedsPermission]
        );
        assert_eq!(advance.sequence().delivery, Delivery::ClipboardMode);
    }

    #[test]
    fn a_permission_taken_back_while_running_moves_the_value_to_the_clipboard() {
        // The route was open at the start and the system refuses now: the press
        // that found out is not lost, the same value goes to the clipboard.
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::with_delivery(FakeDelivery::failing(DeliveryError::NeedsPermission));
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert_eq!(outcome.messages, vec![Message::NeedsPermission]);
        assert_eq!(advance.sequence().delivery, Delivery::ClipboardMode);
        assert_eq!(*kit.by_clipboard.handed.borrow(), vec!["alpha"]);
        assert!(
            outcome
                .sent
                .is_some_and(|sent| sent.arrival == Arrival::OnClipboard)
        );
        assert_eq!(advance.counter(), Some((1, 3)));
    }

    #[test]
    fn a_permission_found_missing_by_the_clearing_is_the_same_move() {
        // The clearing goes first, so on a machine that holds the route shut the
        // keys answer before the value can - and it is no failed clear.
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::with_keys(FakeKeys::failing(KeystrokeError::NeedsPermission));
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert_eq!(outcome.messages, vec![Message::NeedsPermission]);
        assert!(!outcome.messages.contains(&Message::ClearingFailed));
        assert_eq!(advance.sequence().delivery, Delivery::ClipboardMode);
        assert!(kit.direct.handed.borrow().is_empty());
    }

    #[test]
    fn a_failing_clipboard_after_the_switch_is_said_after_the_switch() {
        // Both halves reach the tester, in order: why the mode changed, then
        // why this value is not on the clipboard either.
        let mut advance = chosen(Risk::Normal);
        let kit = Kit {
            direct: FakeDelivery::failing(DeliveryError::Unsupported {
                system: "macOS".to_owned(),
            }),
            by_clipboard: FakeDelivery::failing(DeliveryError::Busy),
            ..Kit::ready()
        };
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert_eq!(
            outcome.messages,
            vec![
                Message::NoDirectRoute {
                    system: "macOS".to_owned()
                },
                Message::ClipboardBusy
            ]
        );
        assert!(!advance.sequence().is_inserting(), "nothing left in flight");
        assert_eq!(advance.sequence().delivery, Delivery::ClipboardMode);
        assert_eq!(advance.counter(), Some((0, 3)));
    }

    #[test]
    fn a_window_with_higher_privileges_gets_the_same_value_on_the_clipboard_in_the_same_press() {
        let mut advance = chosen(Risk::Normal);
        let kit = a_higher_window();
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());

        assert!(
            kit.direct.handed.borrow().is_empty(),
            "nothing may be typed at a window that drops typing"
        );
        assert_eq!(*kit.by_clipboard.handed.borrow(), vec!["alpha"]);
        assert_eq!(outcome.messages, vec![Message::HigherPrivileges]);
        let sent = outcome.sent.expect("value one went to the clipboard");
        assert!(sent.arrival == Arrival::OnClipboard && !sent.cleared);
        assert_eq!(
            advance.counter(),
            Some((1, 3)),
            "the value went out, so the counter moves"
        );
        assert!(
            outcome.clipboard_for_window,
            "the bar says so for this window"
        );
        assert_eq!(
            outcome.sequence.delivery,
            Delivery::Direct,
            "a window is not a mode: the sequence stays on direct delivery (ux-spec.md 8)"
        );
    }

    #[test]
    fn the_window_is_named_once_and_its_next_values_go_the_same_way() {
        let mut advance = chosen(Risk::Normal);
        let kit = a_higher_window();
        let _ = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        let second = advance.on_action(HotkeyAction::NextValue, &kit.ports());

        assert!(
            second.messages.is_empty(),
            "the bar says it, not every press"
        );
        assert!(second.sent.expect("value two went out").arrival == Arrival::OnClipboard);
        assert!(second.clipboard_for_window);
        assert_eq!(*kit.by_clipboard.handed.borrow(), vec!["alpha", "beta"]);
    }

    #[test]
    fn another_window_in_front_takes_typing_again_and_the_bar_goes() {
        let mut advance = chosen(Risk::Normal);
        let higher = a_higher_window();
        let _ = advance.on_action(HotkeyAction::NextValue, &higher.ports());

        let ordinary = Kit::ready();
        ordinary.direct.set_target(Some(TargetRef(8)));
        let outcome = advance.on_action(HotkeyAction::NextValue, &ordinary.ports());

        assert_eq!(*ordinary.direct.handed.borrow(), vec!["beta"]);
        assert!(ordinary.by_clipboard.handed.borrow().is_empty());
        assert!(outcome.sent.expect("typed").arrival != Arrival::OnClipboard);
        assert!(!outcome.clipboard_for_window);
        assert!(outcome.messages.is_empty());
    }

    #[test]
    fn coming_back_to_the_higher_window_names_it_again() {
        // "Once per window" is once per VISIT: the tester left and came back, and
        // the reason the value is on the clipboard is news again.
        let mut advance = chosen(Risk::Normal);
        let higher = a_higher_window();
        let _ = advance.on_action(HotkeyAction::NextValue, &higher.ports());
        let ordinary = Kit::ready();
        ordinary.direct.set_target(Some(TargetRef(8)));
        let _ = advance.on_action(HotkeyAction::NextValue, &ordinary.ports());
        let back = advance.on_action(HotkeyAction::NextValue, &higher.ports());
        assert_eq!(back.messages, vec![Message::HigherPrivileges]);
    }

    #[test]
    fn a_refusal_from_the_send_itself_takes_the_same_way() {
        // The clearing went through and the window changed before the value:
        // the send refuses on its own, and the value still reaches the clipboard
        // rather than nowhere.
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::with_delivery(FakeDelivery::failing(DeliveryError::HigherPrivileges));
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());

        assert_eq!(*kit.by_clipboard.handed.borrow(), vec!["alpha"]);
        assert_eq!(outcome.messages, vec![Message::HigherPrivileges]);
        assert!(outcome.sent.expect("on the clipboard").arrival == Arrival::OnClipboard);
    }

    #[test]
    fn clipboard_mode_never_asks_about_the_window() {
        // In clipboard mode nothing is typed, so there is nothing a window could
        // refuse - and no second bar beside the first.
        let mut advance = chosen(Risk::Normal);
        let kit = a_higher_window();
        let _ = advance.choose_route(RouteRequest::Clipboard, &kit.ports());
        let outcome = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        assert!(outcome.messages.is_empty());
        assert!(!outcome.clipboard_for_window);
        assert_eq!(*kit.keys.requests.borrow(), 0);
    }

    #[test]
    fn idling_lets_the_bar_go_only_when_another_window_comes_forward() {
        let mut advance = chosen(Risk::Normal);
        let kit = a_higher_window();
        let _ = advance.on_action(HotkeyAction::NextValue, &kit.ports());

        assert_eq!(
            advance.on_idle(&kit.ports()),
            None,
            "the same window is still in front"
        );
        kit.direct.set_target(Some(TargetRef(8)));
        let outcome = advance
            .on_idle(&kit.ports())
            .expect("the window left, so the bar goes");
        assert!(!outcome.clipboard_for_window);
        assert!(outcome.sent.is_none() && outcome.messages.is_empty());
        assert!(!outcome.attempted_send);
        assert_eq!(
            advance.on_idle(&kit.ports()),
            None,
            "said once, not every tick"
        );
    }

    #[test]
    fn idling_without_the_bar_changes_nothing() {
        let mut advance = chosen(Risk::Normal);
        let kit = Kit::ready();
        let _ = advance.on_action(HotkeyAction::NextValue, &kit.ports());
        kit.direct.set_target(Some(TargetRef(9)));
        assert_eq!(advance.on_idle(&kit.ports()), None);
    }
}
