//! The words of the page of the shortcuts, and what a change made there came to.

use nkb_app::keep_settings::ShortcutChange;
use nkb_core::hotkeys::{ChordRisk, HotkeyAction, HotkeyChord, Refusal};

use super::typing::{character_taken, command_modifiers};
use super::{action_name, chord, fill};
use crate::language::said;

/// The words of the page.
///
/// The sentences about a change are keys here too, rather than arms matched on
/// `ShortcutChange` and `Refusal`: those two types already key the sentences
/// about the settings file (`ux-spec.md` 6 J), and one key may name one
/// sentence. The completeness the compiler guards is kept all the same -
/// [`shortcut_answer`] matches both types exhaustively, so a new variant does
/// not compile without a sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutsLabel {
    /// How a shortcut is changed: here, in the settings file where the system
    /// does not say which key was pressed, or in the settings of the desktop
    /// that chooses them (`OBS-217` point 5).
    Intro,
    IntroFile,
    IntroDesktop,
    /// The parts of the list.
    GroupType,
    GroupChoose,
    GroupReport,
    /// Actions of a later version, whose shortcuts are held already so that no
    /// other program takes them (`UX-GUI-006`).
    GroupLater,
    LaterAbout,
    /// What the button with a shortcut does, for a screen reader.
    Change,
    /// On that button while it waits for the new one, and under it.
    Press,
    Keep,
    /// The button that gives one of them its default back, and the one for all.
    Restore,
    RestoreAll,
    RestoredAll,
    /// Under a shortcut that does nothing here, and why.
    Taken,
    NotRegistered,
    NotGiven,
    /// A new shortcut was kept.
    Recorded,
    /// The default was given back.
    Restored,
    /// The action answers the shortcut already.
    AlreadySo,
    /// Another action moved onto the shortcut the settings file wishes for it.
    Also,
    /// Kept, but whether another application holds it could not be asked.
    Unchecked,
    /// In use, and holding no `Ctrl`, `Alt` or `Win` (`D189`).
    RiskNoModifier,
    /// In use, and a keyboard layout types a character on it as `AltGr`.
    RiskTypesCharacter,
    /// In use, and a keyboard layout types a character on it with `Option`
    /// (macOS).
    RiskOptionTypesCharacter,
    /// Refused: another action answers it.
    HeldBy,
    /// Refused: another application holds it.
    TakenElsewhere,
    /// Refused by the system for another reason.
    NotRegisteredCode,
    /// The key pressed cannot end a shortcut.
    NotAKey,
    /// Two keys of the vocabulary were held.
    SeveralKeys,
}

fn pattern_shortcuts_label(label: ShortcutsLabel) -> &'static str {
    said!(match label {
        ShortcutsLabel::Intro => "Click a shortcut, then press the new keys.",
        ShortcutsLabel::IntroFile => {
            "This system does not say which keys are pressed, so you change these shortcuts in the settings file, under [shortcuts]."
        }
        ShortcutsLabel::IntroDesktop => {
            "Your desktop gives out these shortcuts, and you change them in its settings. A shortcut listed here may still not work, so try it in the app you test."
        }
        ShortcutsLabel::GroupType => "Type",
        ShortcutsLabel::GroupChoose => "Choose without typing",
        ShortcutsLabel::GroupReport => "Report and window",
        ShortcutsLabel::GroupLater => "Not available yet",
        ShortcutsLabel::LaterAbout => {
            "These do nothing in this version, but no other app can use them while Naughty Keyboard runs. If one is in your way, give it other keys."
        }
        ShortcutsLabel::Change => "Change the shortcut for \"{action}\", now {shortcut}",
        ShortcutsLabel::Press => "Press the new keys",
        ShortcutsLabel::Keep => "Esc keeps {shortcut}.",
        ShortcutsLabel::Restore => "Restore the default, {shortcut}",
        ShortcutsLabel::RestoreAll => "Restore the default shortcuts",
        ShortcutsLabel::RestoredAll => "All shortcuts are the default ones again.",
        ShortcutsLabel::Taken => {
            "Another app uses this shortcut, so it does nothing here. Choose other keys, or close that app."
        }
        ShortcutsLabel::NotRegistered => {
            "The system did not accept this shortcut, so it does nothing here. Choose other keys."
        }
        ShortcutsLabel::NotGiven => "Your desktop gave no shortcut for this.",
        ShortcutsLabel::Recorded => "{shortcut} is now the shortcut for \"{action}\".",
        ShortcutsLabel::Restored => "{shortcut} is the shortcut for \"{action}\" again.",
        ShortcutsLabel::AlreadySo => "{shortcut} is already the shortcut for \"{action}\".",
        ShortcutsLabel::Also => "\"{action}\" moves to {shortcut}, as the settings file asks.",
        ShortcutsLabel::Unchecked => {
            "Whether another app uses {shortcut} could not be checked: {reason}."
        }
        ShortcutsLabel::RiskNoModifier => {
            "{shortcut} has no {modifiers}, so no other app gets this key while Naughty Keyboard runs."
        }
        ShortcutsLabel::RiskTypesCharacter => {
            "One of your keyboard layouts types \"{character}\" with {shortcut} (AltGr). You cannot type it that way while Naughty Keyboard runs."
        }
        ShortcutsLabel::RiskOptionTypesCharacter => {
            "One of your keyboard layouts types \"{character}\" with {shortcut} (Option). You cannot type it that way while Naughty Keyboard runs."
        }
        ShortcutsLabel::HeldBy => {
            "{shortcut} is already the shortcut for \"{other}\". Give \"{other}\" other keys first."
        }
        ShortcutsLabel::TakenElsewhere => {
            "Another app uses {shortcut}, so nothing changed. Choose other keys, or close that app."
        }
        ShortcutsLabel::NotRegisteredCode => {
            "The system did not accept {shortcut} (code {code}), so nothing changed. Choose other keys."
        }
        ShortcutsLabel::NotAKey => {
            "A shortcut ends with a letter, a digit, F1 to F24 or Space. Press other keys, or Esc to keep the old ones."
        }
        ShortcutsLabel::SeveralKeys => {
            "That was more than one key. Press a single one together with {modifiers}."
        }
    })
}

/// A label that carries nothing, ready to show.
///
/// The same division as [`label`](super::label): a pattern with a placeholder
/// has a typed function below, and the test at the bottom refuses one reached
/// from here.
#[must_use]
pub fn shortcuts_label(label: ShortcutsLabel) -> &'static str {
    pattern_shortcuts_label(label)
}

/// A label about one shortcut.
fn about_chord(label: ShortcutsLabel, held: HotkeyChord) -> String {
    fill(
        pattern_shortcuts_label(label),
        &[("shortcut", &chord(held))],
    )
}

/// How to leave the shortcut as it is, while the new one is waited for.
#[must_use]
pub fn shortcut_keep(held: HotkeyChord) -> String {
    about_chord(ShortcutsLabel::Keep, held)
}

/// The button that gives an action its default back.
#[must_use]
pub fn shortcut_restore(default: HotkeyChord) -> String {
    about_chord(ShortcutsLabel::Restore, default)
}

/// What a click on the shortcut of `action` does, for a screen reader.
#[must_use]
pub fn shortcut_change(action: HotkeyAction, held: HotkeyChord) -> String {
    about(ShortcutsLabel::Change, action, held)
}

/// What to press instead, when more than one key was held.
#[must_use]
pub fn shortcut_several_keys() -> String {
    fill(
        pattern_shortcuts_label(ShortcutsLabel::SeveralKeys),
        &[("modifiers", command_modifiers())],
    )
}

/// A sentence that names an action and a shortcut.
fn about(label: ShortcutsLabel, action: HotkeyAction, held: HotkeyChord) -> String {
    fill(
        pattern_shortcuts_label(label),
        &[("action", action_name(action)), ("shortcut", &chord(held))],
    )
}

/// What changing `action` came to, a line per fact.
///
/// `asked` is what was asked for - a chord recorded, or `None` for the
/// default back - and `answers` the chord the action answers now, which the
/// page knows and `AlreadySo` does not carry.
///
/// Matches `ShortcutChange` and `Refusal` exhaustively, so a new answer does
/// not compile without its sentence (the reason keys are types, see the top
/// of this file).
#[must_use]
pub fn shortcut_answer(
    action: HotkeyAction,
    asked: Option<HotkeyChord>,
    change: &ShortcutChange,
    answers: HotkeyChord,
) -> Vec<String> {
    match change {
        ShortcutChange::AlreadySo => vec![about(ShortcutsLabel::AlreadySo, action, answers)],
        ShortcutChange::Changed {
            bindings,
            also,
            unchecked,
            ..
        } => {
            let now = bindings.chord(action);
            let kept = if asked.is_some() {
                ShortcutsLabel::Recorded
            } else {
                ShortcutsLabel::Restored
            };
            let mut lines = vec![about(kept, action, now)];
            lines.extend(
                also.iter()
                    .map(|other| about(ShortcutsLabel::Also, *other, bindings.chord(*other))),
            );
            if let Some(why) = unchecked {
                lines.push(fill(
                    pattern_shortcuts_label(ShortcutsLabel::Unchecked),
                    &[("shortcut", &chord(now)), ("reason", &why.to_string())],
                ));
            }
            lines
        }
        ShortcutChange::Refused(refused) => {
            let Refusal::SameAs(other) = refused.why;
            vec![fill(
                pattern_shortcuts_label(ShortcutsLabel::HeldBy),
                &[
                    ("shortcut", &chord(refused.chord)),
                    ("other", action_name(other)),
                ],
            )]
        }
        ShortcutChange::Taken { chord: held } => {
            vec![about_chord(ShortcutsLabel::TakenElsewhere, *held)]
        }
        ShortcutChange::NotRegistered { chord: held, code } => vec![fill(
            pattern_shortcuts_label(ShortcutsLabel::NotRegisteredCode),
            &[("shortcut", &chord(*held)), ("code", &code.to_string())],
        )],
    }
}

/// What a shortcut in use, `held`, takes from every application (`D189`).
#[must_use]
pub fn shortcut_risk(held: HotkeyChord, risk: ChordRisk) -> String {
    let label = match risk {
        ChordRisk::NoCommandModifier => ShortcutsLabel::RiskNoModifier,
        ChordRisk::TypesCharacter(_) => ShortcutsLabel::RiskTypesCharacter,
        ChordRisk::OptionTypesCharacter(_) => ShortcutsLabel::RiskOptionTypesCharacter,
    };
    fill(
        pattern_shortcuts_label(label),
        &[
            ("shortcut", &chord(held)),
            ("character", &character_taken(risk)),
            ("modifiers", command_modifiers()),
        ],
    )
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use crate::shortcuts::CONVENTION;
    use nkb_app::ports::ShortcutsUnavailable;
    use nkb_core::hotkeys::{Bindings, Refused};

    fn parsed(text: &str) -> HotkeyChord {
        HotkeyChord::parse(text).expect("a chord the test writes reads")
    }

    /// The labels the page shows as they are. One with a value in it would show
    /// its braces.
    #[test]
    fn a_label_shown_as_it_is_carries_no_value() {
        use ShortcutsLabel as L;
        for label in [
            L::Intro,
            L::IntroFile,
            L::IntroDesktop,
            L::GroupType,
            L::GroupChoose,
            L::GroupReport,
            L::GroupLater,
            L::LaterAbout,
            L::Press,
            L::RestoreAll,
            L::RestoredAll,
            L::Taken,
            L::NotRegistered,
            L::NotGiven,
            L::NotAKey,
        ] {
            assert!(!shortcuts_label(label).contains('{'), "{label:?}");
        }
        let n = parsed("Alt+Shift+N");
        for filled in [
            shortcut_keep(n),
            shortcut_restore(n),
            shortcut_change(HotkeyAction::NextValue, n),
            shortcut_several_keys(),
        ] {
            assert!(!filled.contains('{'), "{filled}");
        }
    }

    /// Where nothing can be changed on the page, it says where it can.
    #[test]
    fn the_words_over_shortcuts_changed_elsewhere_send_a_person_there() {
        for label in [ShortcutsLabel::IntroDesktop, ShortcutsLabel::IntroFile] {
            assert!(shortcuts_label(label).contains("settings"), "{label:?}");
            assert!(!shortcuts_label(label).contains("Click"), "{label:?}");
        }
    }

    #[test]
    fn a_change_is_told_with_the_action_the_shortcut_and_every_other_that_moved() {
        let recorded = shortcut_answer(
            HotkeyAction::NextValue,
            Some(parsed("Alt+Shift+M")),
            &ShortcutChange::Changed {
                bindings: Bindings::defaults(CONVENTION)
                    .with(&[
                        (HotkeyAction::NextValue, parsed("Alt+Shift+M")),
                        (HotkeyAction::PreviousValue, parsed("Alt+Shift+N")),
                    ])
                    .0,
                also: vec![HotkeyAction::PreviousValue],
                unchecked: Some(ShortcutsUnavailable::CouldNotStart),
                risk: None,
            },
            parsed("Alt+Shift+N"),
        );
        let next = action_name(HotkeyAction::NextValue);
        let previous = action_name(HotkeyAction::PreviousValue);
        let m = chord(parsed("Alt+Shift+M"));
        let n = chord(parsed("Alt+Shift+N"));
        assert_eq!(
            recorded,
            vec![
                format!("{m} is now the shortcut for \"{next}\"."),
                format!("\"{previous}\" moves to {n}, as the settings file asks."),
                format!(
                    "Whether another app uses {m} could not be checked: the shortcut listener \
                     could not be started."
                ),
            ]
        );
    }

    #[test]
    fn a_restore_already_so_and_every_refusal_have_their_own_words() {
        let n = parsed("Alt+Shift+N");
        let shown = chord(n);
        let next = action_name(HotkeyAction::NextValue);
        let repeat = action_name(HotkeyAction::RepeatLast);
        let answer = |asked: Option<HotkeyChord>, change: &ShortcutChange| {
            shortcut_answer(HotkeyAction::NextValue, asked, change, n).join("|")
        };
        let default = Bindings::defaults(CONVENTION);
        let restored = ShortcutChange::Changed {
            bindings: default,
            also: Vec::new(),
            unchecked: None,
            risk: None,
        };
        assert_eq!(
            answer(None, &restored),
            format!(
                "{} is the shortcut for \"{next}\" again.",
                chord(default.chord(HotkeyAction::NextValue))
            )
        );
        assert_eq!(
            answer(Some(n), &ShortcutChange::AlreadySo),
            format!("{shown} is already the shortcut for \"{next}\".")
        );
        let held_by = ShortcutChange::Refused(Refused {
            action: HotkeyAction::NextValue,
            chord: n,
            why: Refusal::SameAs(HotkeyAction::RepeatLast),
        });
        assert_eq!(
            answer(Some(n), &held_by),
            format!(
                "{shown} is already the shortcut for \"{repeat}\". Give \"{repeat}\" other keys \
                 first."
            )
        );
        assert_eq!(
            answer(Some(n), &ShortcutChange::Taken { chord: n }),
            format!(
                "Another app uses {shown}, so nothing changed. Choose other keys, or close that \
                 app."
            )
        );
        let refused = ShortcutChange::NotRegistered {
            chord: n,
            code: 1409,
        };
        assert_eq!(
            answer(Some(n), &refused),
            format!(
                "The system did not accept {shown} (code 1409), so nothing changed. Choose other \
                 keys."
            )
        );
    }

    #[test]
    fn what_a_shortcut_takes_from_every_app_is_named() {
        let z = parsed("Z");
        assert_eq!(
            shortcut_risk(z, ChordRisk::NoCommandModifier),
            format!(
                "Z has no {}, so no other app gets this key while Naughty Keyboard runs.",
                command_modifiers()
            )
        );
        let n = parsed("Alt+Shift+N");
        for (risk, how) in [
            (ChordRisk::TypesCharacter('\u{105}'), "(AltGr)"),
            (ChordRisk::OptionTypesCharacter('\u{105}'), "(Option)"),
        ] {
            let said = shortcut_risk(n, risk);
            assert!(said.contains("types \"\u{105}\" with"), "{said}");
            assert!(said.contains(how), "{said}");
        }
    }
}
