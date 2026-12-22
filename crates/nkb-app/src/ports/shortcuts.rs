//! Global shortcuts: registering them, how each one fared, and the presses that arrive.

use nkb_core::hotkeys::{HotkeyAction, HotkeyChord};
use std::fmt;
use std::time::Duration;

/// What became of registering one global shortcut. Three answers, not two -
/// `ux-spec.md` 3 and `D55`.
///
/// The third way a registration can go wrong - accepted by the system, but the
/// event never arrives because something higher intercepts it - is NOT here,
/// because no register call can know it. It is discovered live, by the
/// shortcut-test field, and a value that claimed to know it would be a guess
/// dressed as a fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutRegistration {
    /// The system accepted it. Whether a press actually arrives is the separate
    /// question above.
    Registered,
    /// The combination is already held - by this tool or by another
    /// application. The one failure that means "pick a different shortcut".
    Taken,
    /// Refused for some other reason, carrying the raw system code. Not every
    /// code can be enumerated, so the truthful thing is the number.
    Failed { code: u32 },
    /// The system was asked and did not give this one. Where the desktop
    /// chooses the chords (its portal), the person may leave a shortcut out,
    /// and the desktop never says that a chord is taken, so this is all that
    /// can be told. It is no `Taken`: nobody is known to hold anything.
    NotGiven,
}

/// Why the desktop's own way to give global shortcuts did not give them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesktopRefusal {
    /// The desktop does not know this program yet, because nothing names it
    /// to the desktop. The person can allow that, and nothing does by itself.
    NeedsEntry,
    /// The desktop offers no way to give global shortcuts to a program, or
    /// does not answer when asked.
    NoPortal,
    /// The person closed the window of the system without choosing.
    Closed,
    /// The desktop took the request and did not answer it in time. Told apart from
    /// [`DesktopRefusal::NoPortal`] because the desktop does offer the way, and the
    /// person may simply not have chosen yet.
    NoAnswer,
    /// The desktop ended the request, with the code it gave.
    Ended { code: u32 },
    /// The desktop answered and gave none of the shortcuts asked for.
    NothingGiven,
}

/// Why no shortcut could be registered at all - named, never a shrug.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShortcutsUnavailable {
    /// This build has no route to a global shortcut on the named system.
    Unsupported { system: String },
    /// A route exists, but the thread that would hold the shortcuts could not
    /// be started. Separate from `Unsupported` because it is not about the
    /// platform and can pass on a retry.
    CouldNotStart,
    /// The route is the desktop's own, and the desktop gave nothing.
    Desktop(DesktopRefusal),
}

impl fmt::Display for DesktopRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NeedsEntry => f.write_str("the desktop does not know this program yet"),
            Self::NoPortal => f.write_str("the desktop did not offer global shortcuts to programs"),
            Self::Closed => f.write_str("the window of the system was closed without choosing"),
            Self::NoAnswer => f.write_str("the desktop did not answer the request in time"),
            Self::Ended { code } => write!(f, "the desktop ended the request with code {code}"),
            Self::NothingGiven => f.write_str("the desktop gave none of the shortcuts asked for"),
        }
    }
}

impl fmt::Display for ShortcutsUnavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported { system } => {
                write!(f, "global shortcuts are not implemented on {system} yet")
            }
            Self::CouldNotStart => f.write_str("the shortcut listener could not be started"),
            Self::Desktop(refusal) => refusal.fmt(f),
        }
    }
}

/// A shortcut the system gave, as the system names it. Only a route on which
/// the desktop and the person choose the chords has any: where the program names
/// the chord and the system holds it or refuses it, the chord is the one asked
/// for and there is nothing to add.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GivenShortcut {
    /// The words the desktop gave for the chord, as they came, in the language
    /// of the person. Always there, and all that can be shown when `chord` is not.
    pub words: String,
    /// The chord in those words, when it is one the palette has a name for.
    pub chord: Option<HotkeyChord>,
}

/// What waiting for a press produced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wait {
    /// A shortcut was pressed, and this is the action bound to it.
    Pressed(HotkeyAction),
    /// The wait ran out with nothing pressed. Not an error: the caller asked to
    /// be woken so it could check whether it should still be running.
    Nothing,
    /// The shortcuts are no longer held - the thread behind them has gone. No
    /// press will ever arrive again, so a caller must not wait for one.
    Gone,
}

/// A set of registered shortcuts, alive for as long as this handle is.
///
/// Dropping the handle releases every shortcut it holds. That is the whole of
/// the release mechanism, on purpose: a tool that pretends to be a keyboard must
/// never leave `Ctrl+Alt+N` taken after it has gone, and a release that had to
/// be remembered would be forgotten on the one exit path nobody tested.
///
/// # Why presses are pulled, not pushed
///
/// The handle yields presses on request rather than calling back. A callback
/// would run on the thread that owns the shortcuts - the one that
/// `architektura.md` 6.5 says must do nothing but hand the event on - and it
/// would leave the app with no say over what happens to a press that arrives
/// while the previous one is still being delivered (`W1`). Pulling puts both
/// decisions where the state is: in `app`.
pub trait LiveShortcuts {
    /// How each requested binding fared, in the order the bindings were given.
    fn outcomes(&self) -> &[(HotkeyAction, ShortcutRegistration)];

    /// Waits up to `wait` for the next press.
    ///
    /// A zero wait asks only for what is already queued, which is how a caller
    /// drains presses that arrived while it was busy. A caller that wants to
    /// stop on its own terms waits in short slices and checks between them.
    /// Nothing here blocks for longer than it was asked to.
    fn next(&self, wait: Duration) -> Wait;

    /// What the system gave for each action it holds a shortcut for, when the
    /// system chose the chord and the program only asked (the desktop's portal).
    /// Empty where the chord is the one asked for, which is every other route.
    fn given(&self) -> &[(HotkeyAction, GivenShortcut)] {
        &[]
    }

    /// Whether any binding took.
    ///
    /// A set in which none did can never be pressed, whatever stands behind
    /// it, so a caller has nothing to wait on. An implementation may have
    /// nothing behind it at all then: the Windows listener ends its thread at
    /// once rather than pump for no shortcut, and waiting on that set answers
    /// [`Wait::Gone`], which a caller would read as the listener lost while
    /// the cause is the shortcuts being taken (`OBS-176`).
    fn holds_any(&self) -> bool {
        self.outcomes()
            .iter()
            .any(|(_, outcome)| *outcome == ShortcutRegistration::Registered)
    }
}

/// Registers the tool's global shortcuts with the system.
///
/// All bindings go in at once and come back with one outcome each, so a
/// shortcut that is taken is reported beside the ones that are not, rather than
/// aborting the set. What to do about a taken shortcut is the caller's to
/// decide - the palette says so and keeps running. This port only answers
/// truthfully.
///
/// The bindings are `HotkeyAction` with `HotkeyChord`, the core's vocabulary.
/// The mapping to a platform key code belongs to the implementation, exactly as
/// the clearing keys are mapped by the keyboard adapter. The handle is `Send`
/// because the presses are consumed on a worker thread, never on the thread
/// that draws (`architektura.md` 6.5).
pub trait HotkeyRegistrar {
    /// Registers every binding and hands back the live set.
    ///
    /// # Errors
    ///
    /// [`ShortcutsUnavailable`] when nothing could be registered at all - a
    /// system with no route, or a listener that could not start. A binding that
    /// is merely taken is not an error here: it is an outcome on the handle.
    fn register(
        &self,
        bindings: &[(HotkeyAction, HotkeyChord)],
    ) -> Result<Box<dyn LiveShortcuts + Send>, ShortcutsUnavailable>;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A set answering what it was given, and never pressed.
    struct Outcomes(Vec<(HotkeyAction, ShortcutRegistration)>);

    impl LiveShortcuts for Outcomes {
        fn outcomes(&self) -> &[(HotkeyAction, ShortcutRegistration)] {
            &self.0
        }
        fn next(&self, _: Duration) -> Wait {
            Wait::Nothing
        }
    }

    /// One shortcut that took is enough to hold a set, and nothing else is:
    /// taken, refused, or no binding at all.
    #[test]
    fn a_set_holds_something_only_when_a_shortcut_took() {
        let taken = (HotkeyAction::NextValue, ShortcutRegistration::Taken);
        let failed = (
            HotkeyAction::PreviousValue,
            ShortcutRegistration::Failed { code: 1409 },
        );
        let took = (HotkeyAction::RestartPack, ShortcutRegistration::Registered);

        let not_given = (HotkeyAction::NextPack, ShortcutRegistration::NotGiven);

        assert!(!Outcomes(Vec::new()).holds_any());
        assert!(!Outcomes(vec![taken, failed, not_given]).holds_any());
        assert!(Outcomes(vec![taken, failed, not_given, took]).holds_any());
        assert!(Outcomes(vec![took]).holds_any());
    }

    /// A route on which the program names the chord has nothing to add to it,
    /// and says so by being empty rather than by repeating the chord.
    #[test]
    fn a_set_gives_nothing_of_its_own_unless_it_says_so() {
        assert!(Outcomes(Vec::new()).given().is_empty());
    }

    /// Every refusal of the desktop has words of its own, and the code of an
    /// ended request is in them. Two refusals in the same words would be one.
    #[test]
    fn every_refusal_of_the_desktop_has_words_of_its_own() {
        let refusals = [
            DesktopRefusal::NeedsEntry,
            DesktopRefusal::NoPortal,
            DesktopRefusal::Closed,
            DesktopRefusal::NoAnswer,
            DesktopRefusal::Ended { code: 2 },
            DesktopRefusal::NothingGiven,
        ];
        let words: Vec<String> = refusals.iter().map(ToString::to_string).collect();
        for (index, one) in words.iter().enumerate() {
            assert!(!one.is_empty());
            for other in &words[index + 1..] {
                assert_ne!(one, other);
            }
        }
        assert!(
            DesktopRefusal::Ended { code: 77 }
                .to_string()
                .contains("77")
        );
        assert_eq!(
            ShortcutsUnavailable::Desktop(DesktopRefusal::Closed).to_string(),
            DesktopRefusal::Closed.to_string(),
            "a refusal of the desktop is said in its own words, not wrapped"
        );
    }
}
