//! The slot the main window reads: which pack is in use, which value the next
//! press sends, and which values were chosen last. The worker writes it and
//! the main thread reads it.

use std::sync::{Arc, Mutex};

use nkb_app::{AdvanceSequence, UpcomingValue, ValueKey};
use nkb_core::boundary::FieldRule;
use nkb_core::hotkeys::{Bindings, HotkeyAction, HotkeyChord};
use nkb_core::text::{SHOWN_NAME, shown_prose};

/// The pack in use and the value its next press sends, by identifier,
/// published by the worker for the main window, which marks both and opens on
/// the second (UX2).
///
/// A shared slot rather than a message, for the reason [`Standing`](crate::focus::Standing) gives: the
/// window reads it whenever it opens, which may be long after the last change.
/// The worker is the one writer, because the sequence that knows the answer
/// lives there.
pub type InUse = Arc<Mutex<InUseNow>>;

/// What the slot holds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InUseNow {
    pub pack: Option<String>,
    /// What `pack` is called, as a window shows it: for a sentence that names
    /// it to the tester, who reads the name in every list (`UX-GUI-105`).
    pub pack_name: Option<String>,
    /// `None` when the next press sends no value: the end of a pack, or no pack.
    pub next: Option<String>,
    /// The shortcuts in effect, for the words that name one. Here because the
    /// table lives with the worker and changes when a person chooses another one.
    /// `None` until the worker has said them.
    pub shortcuts: Option<Bindings>,
    /// The values chosen last in the main window, from any pack, the most
    /// recent first (`UX-GUI-016`, `D106`) - the list itself, not a copy:
    /// the worker keeps it here, for the window to read when it opens, and
    /// saves it from here when the palette closes.
    pub recent: Vec<ValueKey>,
    /// The rule the values in use were made for (`D178`). `pack` is `None`
    /// then: the values are no pack of the catalogue, whatever they are called.
    pub made: Option<FieldRule>,
}

impl InUseNow {
    /// The shortcut of `action`, where it can be named: a desktop that chose the
    /// chords may have left it out, or given it in other words (`OBS-225`).
    #[must_use]
    pub fn keys_of(&self, action: HotkeyAction) -> Option<HotkeyChord> {
        self.shortcuts.and_then(|table| table.named(action))
    }
}

/// A fresh slot, empty until the worker opens a pack.
#[must_use]
pub fn in_use() -> InUse {
    Arc::new(Mutex::new(InUseNow::default()))
}

/// The pack in use and the next value, as last published. A poisoned lock
/// answers nothing - the window then marks no row, which is a smaller failure
/// than a crash.
#[must_use]
pub fn in_use_now(in_use: &InUse) -> InUseNow {
    in_use.lock().map(|held| held.clone()).unwrap_or_default()
}

/// What the main window reads when it opens: the pack in use and the value
/// the next press sends - or, in place of the pack, the rule the values in
/// use were made for.
pub(super) fn publish(in_use: &InUse, sequence: &AdvanceSequence, bindings: &Bindings) {
    if let Ok(mut held) = in_use.lock() {
        held.made = sequence.made_for();
        held.pack = match held.made {
            Some(_) => None,
            None => sequence.pack_id().map(str::to_owned),
        };
        held.pack_name = match held.made {
            Some(_) => None,
            None => sequence
                .pack_name()
                .map(|name| shown_prose(name, SHOWN_NAME)),
        };
        held.next = next_id(sequence.upcoming().as_ref());
        held.shortcuts = Some(*bindings);
    }
}

/// After a press: the pack is the same, the next value may have moved.
pub(super) fn publish_next(in_use: &InUse, upcoming: Option<&UpcomingValue>) {
    if let Ok(mut held) = in_use.lock() {
        held.next = next_id(upcoming);
    }
}

pub(super) fn next_id(upcoming: Option<&UpcomingValue>) -> Option<String> {
    match upcoming {
        Some(UpcomingValue::Value { key, .. }) => Some(key.value.clone()),
        Some(UpcomingValue::EndOfPack { .. }) | None => None,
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
    use crate::live::test_kit::{chord, on};

    /// The main window opens on what this slot says (UX2): the pack in use and
    /// its next value once a pack opens, the next value moved by a press with
    /// the pack kept, and no value named at the end of a pack - and the shortcut
    /// that types it, from the table it was given.
    #[test]
    fn the_slot_says_the_pack_in_use_and_the_value_its_next_press_sends() {
        let slot = in_use();
        let (mine, refused) = nkb_adapters::default_bindings()
            .with(&[(HotkeyAction::NextValue, chord("Alt+Shift+F9"))]);
        assert!(refused.is_empty(), "{refused:?}");
        publish(&slot, &on("whitespace"), &mine);
        assert_eq!(
            in_use_now(&slot),
            InUseNow {
                pack: Some(String::from("whitespace")),
                pack_name: Some(String::from("Whitespace")),
                next: Some(String::from("trailing-space")),
                shortcuts: Some(mine),
                recent: Vec::new(),
                made: None,
            }
        );
        assert_eq!(
            in_use_now(&slot).keys_of(HotkeyAction::NextValue),
            Some(chord("Alt+Shift+F9"))
        );
        let mut later = on("whitespace");
        assert!(later.choose_next("leading-space"));
        publish_next(&slot, later.upcoming().as_ref());
        let now = in_use_now(&slot);
        assert_eq!(now.next.as_deref(), Some("leading-space"));
        assert_eq!(
            now.pack.as_deref(),
            Some("whitespace"),
            "a press keeps the pack"
        );
        publish_next(
            &slot,
            Some(&nkb_app::UpcomingValue::EndOfPack { total: 12 }),
        );
        assert_eq!(in_use_now(&slot).next, None);

        // `OBS-225`: a shortcut the table cannot name is not named by the window.
        publish(
            &slot,
            &on("whitespace"),
            &mine.unnamed(&[HotkeyAction::NextValue]),
        );
        assert_eq!(in_use_now(&slot).keys_of(HotkeyAction::NextValue), None);
    }
}
