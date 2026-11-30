//! Delivering a value by pretending to be a keyboard.
//!
//! This is the whole of `DirectInjection` from architektura.md section 3, and it
//! is deliberately thin: it turns one port into one call and translates the
//! result. Everything that requires `unsafe` lives in `nkb-sys`, behind a safe
//! function, so nothing in this package needs it.

use nkb_app::ports::{
    Availability, Delivered, DeliveryError, Following, KeystrokeError, KeystrokeSender, Progress,
    StopReason, TargetInspector, TargetRef, ValueDelivery, Waiting,
};
use nkb_core::keys::{Key, KeyChord};
use nkb_core::report::{ControlKind, Target};
use nkb_core::substitutions::{Substitutions, could_act_on};
use std::sync::atomic::AtomicBool;

/// Sends the value as synthetic keystrokes, straight to the focused field.
///
/// # Why this carries no state
///
/// architektura.md 6a puts every piece of mutable state in one place in `app`.
/// An adapter holding a handle, a cached target or a "currently sending" flag is
/// where the five named races come from - so this one holds nothing and can be
/// created wherever it is needed.
#[derive(Debug, Default, Clone, Copy)]
pub struct DirectInjection;

impl ValueDelivery for DirectInjection {
    fn availability(&self) -> Availability {
        if !nkb_sys::can_send() {
            // Asked from nkb-sys rather than decided here, so the answer to
            // "which systems can do this" lives in one place.
            let never = AtomicBool::new(false);
            return match nkb_sys::send_text("", nkb_sys::UNNAMED_WINDOW, &never, &mut |_| {}) {
                Err(nkb_sys::SendError::Unsupported { system }) => Availability::Unavailable {
                    reason: system.to_owned(),
                },
                _ => Availability::Unavailable {
                    reason: "this system".to_owned(),
                },
            };
        }
        // A route exists in principle and is shut for this session: on Linux, a
        // Wayland session or a display that is not on this machine (`D145`). The
        // refusal names what is in the way, and the caller acts on it as on any
        // system with no route at all.
        if let Some(reason) = nkb_sys::route_refusal() {
            return Availability::Unavailable {
                reason: reason.to_owned(),
            };
        }
        // A route exists, and the system may still hold it shut until the person
        // allows it (the accessibility permission on macOS). Asked every time, not
        // once: it can be granted or taken back while the program runs, and the
        // answer decides between typing and the clipboard (`D138`).
        if !nkb_sys::send_allowed() {
            return Availability::NeedsPermission;
        }
        // A route exists, but there may be nothing in front of it. That is a
        // different answer from "this system cannot", and the caller acts on it
        // differently - so it is reported by `deliver`, not folded in here.
        Availability::Ready
    }

    fn target(&self) -> Option<TargetRef> {
        nkb_sys::send_target().map(|window| TargetRef(window.0))
    }

    fn deliver(
        &self,
        text: &str,
        target: TargetRef,
        halt: &AtomicBool,
        progress: &mut dyn FnMut(Progress),
    ) -> Result<Delivered, DeliveryError> {
        if nkb_sys::foreground_window().is_none() {
            return Err(DeliveryError::NoTarget);
        }
        // Every question below is about the window the send was meant for, and the
        // route types into it or into nothing (`D148`).
        let window = nkb_sys::WindowRef(target.0);
        if !text.is_empty() && blocked_by_privileges(window) {
            return Err(DeliveryError::HigherPrivileges);
        }
        if !text.is_empty() && focus_outside_a_text_field(window) {
            return Err(DeliveryError::NoTextField);
        }
        // The route's own words for how far it got, mirrored one to one - the
        // two crates do not depend on each other (`OBS-160`).
        let mut told = |step: nkb_sys::SendProgress| {
            progress(Progress {
                units_arrived: step.units_arrived,
                units_total: step.units_total,
            });
        };
        match nkb_sys::send_text(text, window, halt, &mut told) {
            Ok(outcome) => Ok(Delivered {
                utf16_units: outcome.units,
                following: following(outcome.following),
            }),
            Err(nkb_sys::SendError::Unsupported { system }) => Err(DeliveryError::Unsupported {
                system: system.to_owned(),
            }),
            Err(nkb_sys::SendError::NeedsPermission) => Err(DeliveryError::NeedsPermission),
            Err(nkb_sys::SendError::Truncated {
                units_sent,
                units_expected,
                reason,
            }) => Err(value_stopped(units_sent, units_expected, reason)),
            // Zero included: the count is a floor, and "nothing arrived" would be
            // the one false answer (`D158`).
            Err(nkb_sys::SendError::InFlight {
                units_sent,
                units_expected,
                reason,
            }) => Err(DeliveryError::InFlight {
                units_sent,
                units_expected,
                reason: stop_reason(reason),
            }),
            Err(nkb_sys::SendError::ModifierHeld { key }) => Err(DeliveryError::ModifierHeld {
                which: key.to_owned(),
            }),
            Err(nkb_sys::SendError::CapsLockOn) => Err(DeliveryError::CapsLockOn),
            Err(nkb_sys::SendError::CannotCarry { character }) => {
                Err(DeliveryError::CannotCarry { character })
            }
            Err(nkb_sys::SendError::Busy) => Err(DeliveryError::Busy),
            // `send_text` never reports in chords. If it ever did, the honest
            // translation is "nothing is known to have arrived".
            Err(nkb_sys::SendError::ChordsTruncated { reason, .. }) => {
                Err(DeliveryError::NothingArrived {
                    reason: stop_reason(reason),
                })
            }
        }
    }

    fn may_alter(&self, text: &str) -> Substitutions {
        services_in_effect(nkb_sys::text_services::text_services()).both(could_act_on(text))
    }
}

/// The text services the system reports on, in the words of the core - one to
/// one, the two crates do not depend on each other (`D139`).
fn services_in_effect(services: nkb_sys::text_services::TextServices) -> Substitutions {
    Substitutions {
        capitalization: services.capitalization,
        period: services.period,
        quotes: services.quotes,
    }
}

/// The program and the kind of control a typed value goes to (UX8, `D104`) -
/// the same adapter as the route, so it names the window the route types into.
///
/// Two reads, both from `nkb-sys`: the program's file name
/// (`nkb_sys::program`, folder cut off there) and the kind of the focused
/// control (`nkb_sys::field`, the classifier of `D73`). The second runs again
/// in `deliver` for its own refusal - two looks a few milliseconds apart rather
/// than an answer carried between two ports.
impl TargetInspector for DirectInjection {
    fn inspect(&self, target: TargetRef) -> Target {
        let window = nkb_sys::WindowRef(target.0);
        Target {
            program: nkb_sys::program::program_name(window),
            field: control_kind(nkb_sys::field::focused_input(window)),
        }
    }
}

/// The classifier's answer in the words of the core - one to one, the two
/// crates do not depend on each other.
fn control_kind(focus: nkb_sys::field::FocusedInput) -> ControlKind {
    match focus {
        nkb_sys::field::FocusedInput::TextField => ControlKind::TextField,
        nkb_sys::field::FocusedInput::Terminal => ControlKind::Terminal,
        nkb_sys::field::FocusedInput::Unknown => ControlKind::Unconfirmed,
        nkb_sys::field::FocusedInput::NotTextField => ControlKind::NotTextField,
        nkb_sys::field::FocusedInput::ClosedToAccessibility => ControlKind::ClosedToAccessibility,
        nkb_sys::field::FocusedInput::Unanswered => ControlKind::Unanswered,
    }
}

/// Whether the window in front runs with higher privileges than this process.
///
/// Asked right before anything is pressed, by both doors of this adapter - the
/// value and the clearing - because the system drops such input while reporting
/// success, so after the fact a blocked send cannot be told from a delivered one
/// (`OBS-128`, `D72`). Asked HERE rather than by the caller, so no caller can
/// forget it and the answer is as fresh as the send (`W2`). A level that could
/// not be read (`InputReach::Unknown`) presses as before - never a guess.
///
/// Nothing is pressed when there is nothing to press, so an empty value or an
/// empty recipe is not refused: refusing would report a blocked send that was
/// never going to happen.
fn blocked_by_privileges(window: nkb_sys::WindowRef) -> bool {
    nkb_sys::privilege::input_reach(window) == nkb_sys::privilege::InputReach::HigherPrivileges
}

/// Whether the keyboard focus in the window in front is surely NOT a text field
/// - a button, a link, a list item, a page that is not editable (`D73`).
///
/// The clearing recipe keeps "never beyond the field" only inside a field: on a
/// list of files `Home`, `Shift+End`, `Delete` select them all and delete them
/// (`OBS-135`), and on a button a space from the value presses it. Asked by
/// the value's door, after the privilege check - a window that takes no typing
/// at all is the stronger answer - and asked HERE for the same reasons as that
/// one. `FocusedInput::Unknown` sends the value as before: only a type that
/// takes no text by definition stops a send, never a guess. The clearing door
/// asks the stricter [`clearing_verdict`].
fn focus_outside_a_text_field(window: nkb_sys::WindowRef) -> bool {
    nkb_sys::field::focused_input(window) == nkb_sys::field::FocusedInput::NotTextField
}

/// Whether the clearing recipe may be pressed on this focus (`D76`).
///
/// Stricter than the value's door, and deliberately so. A value typed into a
/// focus nobody recognised lands where the tester put it. The recipe does not:
/// `Home`, `Shift+End`, `Delete` keep "never beyond the field" only inside a
/// field, and an application that does not say what holds its focus may be a
/// grid. Measured 2026-09-24 in LibreOffice Calc, which reports only its frame
/// window: the recipe on cell A1 emptied all five cells of the row. So only a
/// CONFIRMED text field is cleared, and the unknown is left as it is.
fn clearing_verdict(focus: nkb_sys::field::FocusedInput) -> Result<(), KeystrokeError> {
    match focus {
        // A field on a system whose clearing keys this build cannot press (Linux, `D145`).
        nkb_sys::field::FocusedInput::TextField if !nkb_sys::can_press_chords() => {
            Err(KeystrokeError::NoClearingKeys)
        }
        nkb_sys::field::FocusedInput::TextField => Ok(()),
        nkb_sys::field::FocusedInput::NotTextField => Err(KeystrokeError::NoTextField),
        nkb_sys::field::FocusedInput::Unknown => Err(KeystrokeError::FieldUnconfirmed),
        // `OBS-141`: a terminal is a field for the value, and never for the
        // recipe - what the keys do there is the program's choice, not ours.
        nkb_sys::field::FocusedInput::Terminal => Err(KeystrokeError::InTerminal),
        // `D125`: no view of the field, for `Unknown`'s reason - and a known
        // cause, which the caller names.
        nkb_sys::field::FocusedInput::ClosedToAccessibility => {
            Err(KeystrokeError::ClosedToAccessibility)
        }
        // `OBS-258`: no view of the field in time, for `Unknown`'s reason - and
        // the cause is time, which the caller names.
        nkb_sys::field::FocusedInput::Unanswered => Err(KeystrokeError::FocusUnanswered),
    }
}

/// How far the route could follow what it sent, in the words of `app`. Mirrors the
/// enum of `nkb-sys` one to one - the two crates do not depend on each other (`D95`).
fn following(following: nkb_sys::Following) -> Following {
    match following {
        nkb_sys::Following::Application => Following::Application,
        nkb_sys::Following::System => Following::System,
        nkb_sys::Following::HandedOver => Following::HandedOver,
        nkb_sys::Following::NotepadSpellCheck => Following::NotepadSpellCheck,
    }
}

/// Why the route stopped, in the words of `app`. Mirrors the enum of `nkb-sys`
/// one to one - the two crates do not depend on each other (`D95`).
fn stop_reason(reason: nkb_sys::StopReason) -> StopReason {
    match reason {
        nkb_sys::StopReason::Dropped => StopReason::Dropped,
        nkb_sys::StopReason::FocusMoved => StopReason::FocusMoved,
        nkb_sys::StopReason::NotTaking => StopReason::NotTaking,
        nkb_sys::StopReason::Escape => StopReason::Escape,
        nkb_sys::StopReason::KeyPressed { key } => StopReason::KeyPressed { key },
        nkb_sys::StopReason::Halted => StopReason::Halted,
        nkb_sys::StopReason::FieldLeft => StopReason::FieldLeft,
        nkb_sys::StopReason::NoField => StopReason::NoField,
        nkb_sys::StopReason::LayoutChanged => StopReason::LayoutChanged,
    }
}

/// A value that stopped part way. Zero units is NOT a fragment: the field holds
/// none of the value, and saying "partial" there is what `OBS-157` caught.
fn value_stopped(
    units_sent: usize,
    units_expected: usize,
    reason: nkb_sys::StopReason,
) -> DeliveryError {
    let reason = stop_reason(reason);
    if units_sent == 0 {
        DeliveryError::NothingArrived { reason }
    } else {
        DeliveryError::Partial {
            units_sent,
            units_expected,
            reason,
        }
    }
}

/// What the route waits for, in the words of `app`. Mirrors the enum of `nkb-sys` one to one -
/// the two crates do not depend on each other (`D145` point 76).
const fn waiting_of(waiting: nkb_sys::Waiting) -> Waiting {
    match waiting {
        nkb_sys::Waiting::Asking => Waiting::Asking,
        nkb_sys::Waiting::ForConsent => Waiting::ForConsent,
        nkb_sys::Waiting::Answered => Waiting::Answered,
    }
}

/// Clearing keys that stopped part way. Zero chords acted means the field is
/// exactly as it was - no key that could change it went down (`D95` point 5).
fn chords_stopped(
    chords_sent: usize,
    chords_expected: usize,
    reason: nkb_sys::StopReason,
) -> KeystrokeError {
    let reason = stop_reason(reason);
    if chords_sent == 0 {
        KeystrokeError::NothingArrived { reason }
    } else {
        KeystrokeError::Partial {
            chords_sent,
            chords_expected,
            reason,
        }
    }
}

/// The one-line mapping between the vocabulary `app` speaks and the one
/// `nkb-sys` speaks. Two enums rather than one shared type, because `nkb-sys`
/// depends on nothing of ours and `nkb-core` knows nothing about systems.
fn chord_for(chord: &KeyChord) -> nkb_sys::Chord {
    nkb_sys::Chord {
        key: match chord.key {
            Key::Home => nkb_sys::NavKey::Home,
            Key::End => nkb_sys::NavKey::End,
            Key::Delete => nkb_sys::NavKey::Delete,
        },
        shift: chord.shift,
    }
}

impl KeystrokeSender for DirectInjection {
    fn send_keystrokes(
        &self,
        chords: &[KeyChord],
        target: TargetRef,
        halt: &AtomicBool,
        waiting: &mut dyn FnMut(Waiting),
    ) -> Result<(), KeystrokeError> {
        if nkb_sys::foreground_window().is_none() {
            return Err(KeystrokeError::NoTarget);
        }
        // The field the recipe may be pressed in is the one of the window the send was
        // meant for, and the route presses in that window or in none (`D148`).
        let window = nkb_sys::WindowRef(target.0);
        if !chords.is_empty() && blocked_by_privileges(window) {
            return Err(KeystrokeError::HigherPrivileges);
        }
        if !chords.is_empty() {
            clearing_verdict(nkb_sys::field::focused_input(window))?;
        }
        let mapped: Vec<nkb_sys::Chord> = chords.iter().map(chord_for).collect();
        // The route's own words for what it waits for, mirrored one to one - the two crates
        // do not depend on each other (`D145` point 76).
        let mut told = |step: nkb_sys::Waiting| waiting(waiting_of(step));
        match nkb_sys::send_chords(&mapped, window, halt, &mut told) {
            Ok(_) => Ok(()),
            Err(nkb_sys::SendError::Unsupported { system }) => Err(KeystrokeError::Unsupported {
                system: system.to_owned(),
            }),
            Err(nkb_sys::SendError::NeedsPermission) => Err(KeystrokeError::NeedsPermission),
            Err(nkb_sys::SendError::ModifierHeld { key }) => Err(KeystrokeError::ModifierHeld {
                which: key.to_owned(),
            }),
            // The clearing keys are not letters and Caps Lock does not change them,
            // and they are not characters either. They are keys of the layout, which
            // no send rewrites, so clearing waits for no other send (`D157`).
            // `send_chords` never reports these. If it ever did, nothing is known to
            // have acted.
            Err(
                nkb_sys::SendError::CapsLockOn
                | nkb_sys::SendError::CannotCarry { .. }
                | nkb_sys::SendError::Busy,
            ) => Err(KeystrokeError::NothingArrived {
                reason: StopReason::Dropped,
            }),
            Err(nkb_sys::SendError::ChordsTruncated {
                chords_sent,
                chords_expected,
                reason,
            }) => Err(chords_stopped(chords_sent, chords_expected, reason)),
            // `send_chords` never reports in UTF-16 units. If it ever did, the
            // honest translation is "nothing is known to have acted", not success.
            Err(
                nkb_sys::SendError::Truncated { reason, .. }
                | nkb_sys::SendError::InFlight { reason, .. },
            ) => Err(KeystrokeError::NothingArrived {
                reason: stop_reason(reason),
            }),
        }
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

    #[test]
    fn every_key_of_the_vocabulary_maps_to_a_navigation_key_and_shift_survives() {
        // The mapping is the only place the two vocabularies meet. A key that
        // fell through to a wrong neighbour would clear the wrong thing.
        assert_eq!(
            chord_for(&KeyChord::plain(Key::Home)),
            nkb_sys::Chord {
                key: nkb_sys::NavKey::Home,
                shift: false
            }
        );
        assert_eq!(
            chord_for(&KeyChord::shifted(Key::End)),
            nkb_sys::Chord {
                key: nkb_sys::NavKey::End,
                shift: true
            }
        );
        assert_eq!(
            chord_for(&KeyChord::plain(Key::Delete)),
            nkb_sys::Chord {
                key: nkb_sys::NavKey::Delete,
                shift: false
            }
        );
    }

    #[test]
    fn zero_is_nothing_arrived_and_anything_more_is_a_fragment_with_its_reason() {
        // `OBS-157`: under another program's `BlockInput` the field kept its own
        // content while the tool said it held a partial value.
        assert_eq!(
            value_stopped(0, 255, nkb_sys::StopReason::Dropped),
            DeliveryError::NothingArrived {
                reason: StopReason::Dropped
            }
        );
        assert_eq!(
            value_stopped(3, 255, nkb_sys::StopReason::NotTaking),
            DeliveryError::Partial {
                units_sent: 3,
                units_expected: 255,
                reason: StopReason::NotTaking
            }
        );
        assert_eq!(
            chords_stopped(0, 3, nkb_sys::StopReason::FocusMoved),
            KeystrokeError::NothingArrived {
                reason: StopReason::FocusMoved
            }
        );
        assert_eq!(
            chords_stopped(1, 3, nkb_sys::StopReason::Dropped),
            KeystrokeError::Partial {
                chords_sent: 1,
                chords_expected: 3,
                reason: StopReason::Dropped
            }
        );
    }

    #[test]
    fn every_wait_of_the_system_maps_to_its_own_wait() {
        assert_eq!(
            [
                waiting_of(nkb_sys::Waiting::Asking),
                waiting_of(nkb_sys::Waiting::ForConsent),
                waiting_of(nkb_sys::Waiting::Answered)
            ],
            [Waiting::Asking, Waiting::ForConsent, Waiting::Answered]
        );
    }

    #[test]
    fn every_reason_of_the_system_maps_to_its_own_reason() {
        let mapped = [
            stop_reason(nkb_sys::StopReason::Dropped),
            stop_reason(nkb_sys::StopReason::FocusMoved),
            stop_reason(nkb_sys::StopReason::NotTaking),
            stop_reason(nkb_sys::StopReason::Escape),
            stop_reason(nkb_sys::StopReason::KeyPressed { key: "Alt" }),
            stop_reason(nkb_sys::StopReason::Halted),
            stop_reason(nkb_sys::StopReason::FieldLeft),
            stop_reason(nkb_sys::StopReason::NoField),
            stop_reason(nkb_sys::StopReason::LayoutChanged),
        ];
        assert_eq!(
            mapped,
            [
                StopReason::Dropped,
                StopReason::FocusMoved,
                StopReason::NotTaking,
                StopReason::Escape,
                StopReason::KeyPressed { key: "Alt" },
                StopReason::Halted,
                StopReason::FieldLeft,
                StopReason::NoField,
                StopReason::LayoutChanged
            ]
        );
    }

    #[test]
    fn the_services_the_system_reports_become_the_ones_of_the_core() {
        use nkb_sys::text_services::TextServices;
        let on = TextServices {
            capitalization: true,
            period: false,
            quotes: true,
        };
        assert_eq!(
            services_in_effect(on),
            Substitutions {
                capitalization: true,
                period: false,
                quotes: true
            }
        );
        assert!(services_in_effect(TextServices::default()).is_empty());
    }

    #[test]
    fn only_a_confirmed_text_field_is_cleared() {
        use nkb_sys::field::FocusedInput;
        // A field is cleared where the keys can be pressed, and says why not where they
        // cannot (Linux, `D145`): the value still goes in, on top of what was there.
        let field = clearing_verdict(FocusedInput::TextField);
        if nkb_sys::can_press_chords() {
            assert_eq!(field, Ok(()));
        } else {
            assert_eq!(field, Err(KeystrokeError::NoClearingKeys));
        }
        assert_eq!(
            clearing_verdict(FocusedInput::NotTextField),
            Err(KeystrokeError::NoTextField)
        );
        // `D76`: the answer a spreadsheet gives. Clearing there emptied a row.
        assert_eq!(
            clearing_verdict(FocusedInput::Unknown),
            Err(KeystrokeError::FieldUnconfirmed)
        );
        // `OBS-141`: the same reading with a prompt and with a file manager in it.
        assert_eq!(
            clearing_verdict(FocusedInput::Terminal),
            Err(KeystrokeError::InTerminal)
        );
        // `D125`: Firefox keeping accessibility services out shows no field.
        assert_eq!(
            clearing_verdict(FocusedInput::ClosedToAccessibility),
            Err(KeystrokeError::ClosedToAccessibility)
        );
        // `OBS-258`: a page Firefox had just opened did not answer in time.
        assert_eq!(
            clearing_verdict(FocusedInput::Unanswered),
            Err(KeystrokeError::FocusUnanswered)
        );
    }

    #[test]
    fn the_classifier_answers_reach_the_core_one_to_one() {
        // `D104`: what the palette and the block call the control is what the
        // classifier answered - a guess named "a text field" would be a lie.
        use nkb_sys::field::FocusedInput;
        assert_eq!(
            control_kind(FocusedInput::TextField),
            ControlKind::TextField
        );
        assert_eq!(control_kind(FocusedInput::Terminal), ControlKind::Terminal);
        assert_eq!(
            control_kind(FocusedInput::Unknown),
            ControlKind::Unconfirmed
        );
        assert_eq!(
            control_kind(FocusedInput::NotTextField),
            ControlKind::NotTextField
        );
        assert_eq!(
            control_kind(FocusedInput::ClosedToAccessibility),
            ControlKind::ClosedToAccessibility
        );
        assert_eq!(
            control_kind(FocusedInput::Unanswered),
            ControlKind::Unanswered
        );
    }

    #[test]
    fn no_keystrokes_press_nothing_where_a_route_exists() {
        if !nkb_sys::can_send() {
            return;
        }
        match DirectInjection.send_keystrokes(
            &[],
            TargetRef::UNNAMED,
            &AtomicBool::new(false),
            &mut |_| {},
        ) {
            Ok(()) | Err(KeystrokeError::NoTarget) => {}
            Err(other) => panic!("an empty sequence must not fail this way: {other}"),
        }
    }

    #[test]
    fn the_unnamed_window_means_the_same_thing_to_both_crates() {
        // The two crates do not depend on each other, so the handle of "whatever has the
        // keyboard focus" is written once in each, and this is what keeps them one.
        assert_eq!(TargetRef::UNNAMED.0, nkb_sys::UNNAMED_WINDOW.0);
        assert!(TargetRef(nkb_sys::UNNAMED_WINDOW.0).is_unnamed());
    }

    #[test]
    fn what_the_route_says_about_following_is_carried_over_one_to_one() {
        assert_eq!(
            following(nkb_sys::Following::Application),
            Following::Application
        );
        assert_eq!(following(nkb_sys::Following::System), Following::System);
        assert_eq!(
            following(nkb_sys::Following::HandedOver),
            Following::HandedOver
        );
        assert_eq!(
            following(nkb_sys::Following::NotepadSpellCheck),
            Following::NotepadSpellCheck
        );
    }

    #[test]
    fn availability_agrees_with_what_nkb_sys_says_about_this_build() {
        let availability = DirectInjection.availability();
        if let Some(reason) = nkb_sys::route_refusal() {
            // A route that is shut for this session (Linux under Wayland, or with
            // no local display) is reported as having no route, named.
            assert_eq!(
                availability,
                Availability::Unavailable {
                    reason: reason.to_owned()
                }
            );
        } else if nkb_sys::can_send() {
            // Ready, unless the system holds the route shut until the person
            // allows it: then it says so, and that is not a failure of this code.
            let expected = if nkb_sys::send_allowed() {
                Availability::Ready
            } else {
                Availability::NeedsPermission
            };
            assert_eq!(availability, expected);
        } else {
            let Availability::Unavailable { reason } = availability else {
                panic!("a build that cannot send must not report itself ready");
            };
            assert!(
                !reason.is_empty(),
                "untouchable rule 1: the reason has to name something"
            );
        }
    }

    #[test]
    fn an_empty_value_is_not_an_error_where_a_route_exists() {
        // Sending nothing is a legitimate thing to ask for: `len-0` is a real
        // value in the shipped catalogue.
        if !nkb_sys::can_send() {
            return;
        }
        // No assertion on the target here - on a machine with no focused window
        // this is `NoTarget`, which is correct and not a failure of this code.
        match DirectInjection.deliver("", TargetRef::UNNAMED, &AtomicBool::new(false), &mut |_| {})
        {
            Ok(delivered) => assert_eq!(delivered.utf16_units, 0),
            Err(DeliveryError::NoTarget) => {}
            Err(other) => panic!("an empty value must not fail this way: {other}"),
        }
    }
}
