//! The pack in use, changed by the shortcuts "next pack" and "previous pack":
//! one step along the list of packs, as the program takes it (`D120`).
//!
//! A step changes what the extension remembers - the settings name the pack -
//! as well as the session, so it answers with both, and the background writes
//! both.

use nkb_adapters::TomlPackFormat;
use nkb_adapters::i18n::{PaletteLabel, label};
use nkb_app::browse_packs::{Direction, neighbour};
use nkb_core::calendar::Day;
use nkb_core::hotkeys::HotkeyAction;

use crate::imported::Packs;
use crate::model::Said;
use crate::press::held;
use crate::state::{Session, Settings};

/// Which way `action` steps through the packs, if it is one that does.
pub const fn direction(action: HotkeyAction) -> Option<Direction> {
    match action {
        HotkeyAction::NextPack => Some(Direction::Next),
        HotkeyAction::PreviousPack => Some(Direction::Previous),
        _ => None,
    }
}

/// The settings and the session one step through the packs leaves.
///
/// The step goes from the pack in use - the one the panel shows, which is the
/// first pack where the remembered one is not carried - to its neighbour on
/// the program's list, wrapping at either end. That pack opens from its first
/// value and is remembered, as a choice in the program's value window opens
/// it. The value that went out last goes with the pack it came from: the
/// program clears its band, because under the new pack's name it would say
/// something false, and the report block goes with it.
///
/// With no other pack that opens, the session says so and nothing else
/// changes. The built-in packs never leave it so, but a step must not
/// pretend it moved.
pub fn step(
    settings: Settings,
    packs: &Packs,
    session: Session,
    direction: Direction,
    today: Day,
) -> (Settings, Session) {
    // From values made for a limit, which stand above the packs, the step
    // goes to the first pack or the last, as the program's does (`D178`).
    let current = held(&settings, packs.catalogue(), session.place.as_ref(), today)
        .filter(|held| held.made.is_none())
        .map(|held| held.pack);
    let other = neighbour(
        packs.catalogue(),
        &TomlPackFormat,
        current.as_deref().unwrap_or_default(),
        direction,
    );
    match other {
        Some(pack) => (
            Settings {
                pack: Some(pack),
                ..settings
            },
            Session::default(),
        ),
        None => {
            let said = vec![Said::plain(label(PaletteLabel::NoOtherPack).to_owned())];
            (settings, Session { said, ..session })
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

    /// The packs with no folder imported: the built-in ones.
    fn no_copy() -> crate::imported::Packs {
        crate::imported::Packs::read("")
    }
    use crate::fake_field::FakeField;
    use crate::state::Way;
    use nkb_adapters::BUILT_IN_PACKS;

    const TODAY: Day = Day::from_days_since_1970(20_790);

    fn pack_at(at: usize) -> String {
        BUILT_IN_PACKS[at].0.to_owned()
    }

    /// The session two presses of "type the value shown" leave on a field.
    fn typed_twice(settings: &Settings) -> Session {
        let settings = settings.write();
        let field = FakeField::keeping_all();
        let once = crate::press_with((&settings, "", ""), "next-value", &field, ("", ""), 20_790);
        Session::read(&crate::press_with(
            (&settings, "", &once),
            "next-value",
            &field,
            ("", ""),
            20_790,
        ))
    }

    #[test]
    fn a_step_opens_the_neighbouring_pack_from_its_first_value_and_remembers_it() {
        let settings = Settings {
            pack: None,
            way: Way::Insert,
            ..Settings::default()
        };
        let session = typed_twice(&settings);
        assert!(session.last.is_some() && session.place.is_some());

        let (next, left) = step(
            settings.clone(),
            &no_copy(),
            session.clone(),
            Direction::Next,
            TODAY,
        );
        assert_eq!(next.pack, Some(pack_at(1)), "the second pack on the list");
        assert_eq!(next.way, Way::Insert, "how values go in stays");
        // From its first value, with no band of a value from another pack.
        assert_eq!(left, Session::default());

        // Back again: the first pack opens from its first value too, not
        // where it was left.
        let (back, again) = step(next, &no_copy(), left, Direction::Previous, TODAY);
        assert_eq!(back.pack, Some(pack_at(0)));
        assert_eq!(again, Session::default());
        let held = held(&back, no_copy().catalogue(), again.place.as_ref(), TODAY).expect("a pack");
        assert_eq!(held.advance.counter().map(|(done, _)| done), Some(0));
    }

    #[test]
    fn a_step_wraps_at_either_end_of_the_list() {
        let first = Settings::default();
        let (back, _) = step(
            first,
            &no_copy(),
            Session::default(),
            Direction::Previous,
            TODAY,
        );
        assert_eq!(back.pack, Some(pack_at(BUILT_IN_PACKS.len() - 1)));
        let (round, _) = step(back, &no_copy(), Session::default(), Direction::Next, TODAY);
        assert_eq!(round.pack, Some(pack_at(0)));
    }

    #[test]
    fn a_step_from_a_pack_this_extension_does_not_carry_goes_from_the_one_shown() {
        // The first pack stands in for a pack that is not carried, so the step
        // goes from it, as the panel shows it.
        let gone = Settings {
            pack: Some("no-such-pack".to_owned()),
            way: Way::Replace,
            ..Settings::default()
        };
        let (next, _) = step(gone, &no_copy(), Session::default(), Direction::Next, TODAY);
        assert_eq!(next.pack, Some(pack_at(1)));
    }

    #[test]
    fn only_the_two_pack_shortcuts_step() {
        let stepping: Vec<HotkeyAction> = HotkeyAction::ALL
            .iter()
            .copied()
            .filter(|action| direction(*action).is_some())
            .collect();
        assert_eq!(
            stepping,
            [HotkeyAction::NextPack, HotkeyAction::PreviousPack]
        );
    }
}
