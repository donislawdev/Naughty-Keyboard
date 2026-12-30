//! What each command changes, and what comes back of it.

#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]

use super::*;
use crate::live::test_kit::{Registrar, a_store, paused_line, with_worker};
use nkb_app::UpcomingValue;
use nkb_app::advance_sequence::ChooseError;
use nkb_app::ports::{Availability, ValueDelivery};
use nkb_core::sequence::Delivery;

/// 🔴 The pack the tester picked opens and is remembered, and the value sent
/// last stays on the screen.
#[test]
fn choosing_another_pack_opens_it_remembers_it_and_keeps_the_value() {
    let store = a_store(false);
    with_worker(&store, &Registrar::default(), true, |worker, _| {
        let view = worker
            .choose("unicode-text")
            .expect("another pack is drawn");

        assert_eq!(
            worker.pack, "unicode-text",
            "the messages are about the new pack"
        );
        assert_eq!(worker.sequence.pack_id(), Some("unicode-text"));
        assert_eq!(view.pack, "Unicode and text");
        let (done, total) = worker.sequence.counter().expect("a pack is open");
        assert_eq!(done, 0, "a new pack starts at its beginning");
        assert_eq!(view.counter, i18n::counter(0, total));
        assert!(
            matches!(view.value, ValueBand::Keep),
            "the value sent last stays on screen (UX-GUI-106)"
        );
        assert!(view.messages.is_empty(), "{:?}", view.messages);
        assert!(
            !view.comes_back,
            "a minimized palette came back for a pack that opened"
        );
    });
    assert_eq!(
        *store.saved.borrow(),
        vec![SettingChange::Pack(String::from("unicode-text"))]
    );
}

/// A pack that will not open changes nothing, and the sentence names the
/// pack that was asked for - not the one still in use.
#[test]
fn a_pack_that_cannot_be_opened_changes_nothing_and_says_which() {
    let store = a_store(false);
    with_worker(&store, &Registrar::default(), true, |worker, _| {
        let view = worker.choose("no-such-pack").expect("the refusal is drawn");

        assert_eq!(worker.pack, "whitespace");
        assert_eq!(worker.sequence.pack_id(), Some("whitespace"));
        assert_eq!(view.pack, "Whitespace");
        assert!(
            matches!(view.value, ValueBand::Keep),
            "the value on screen still belongs to the pack in use"
        );
        assert_eq!(
            view.messages,
            vec![i18n::choose_error(
                &ChooseError::NotFound,
                "no-such-pack",
                &nkb_adapters::PackFolders::none()
            )]
        );
        assert!(
            view.comes_back,
            "a minimized palette kept the refusal to itself"
        );
    });
    assert!(
        store.saved.borrow().is_empty(),
        "a pack that did not open was remembered"
    );
}

/// The pack in use, asked for again, is left where it is - its place in
/// it included. The main window never asks, but it works from a snapshot.
#[test]
fn choosing_the_pack_in_use_changes_nothing_and_draws_nothing() {
    let store = a_store(false);
    with_worker(&store, &Registrar::default(), true, |worker, _| {
        assert!(worker.choose("whitespace").is_none());
    });
    assert!(
        store.saved.borrow().is_empty(),
        "nothing changed, nothing is saved"
    );
}

/// The new pack opens even when it cannot be remembered, and the reason
/// stands beside it.
#[test]
fn a_pack_that_cannot_be_remembered_still_opens_and_says_so() {
    let store = a_store(true);
    with_worker(&store, &Registrar::default(), true, |worker, _| {
        let view = worker
            .choose("unicode-text")
            .expect("another pack is drawn");

        assert_eq!(view.pack, "Unicode and text");
        assert!(
            view.messages
                .iter()
                .any(|line| line.contains("could not be saved to f")),
            "{:?}",
            view.messages
        );
    });
}

/// The button in the pack band reaches the same switch as the shortcut
/// (`UX-GUI-004`): each click flips it, hands the state on to draw and
/// saves exactly that state - and changes nothing else on the palette.
#[test]
fn a_click_on_the_collapse_button_flips_the_one_switch_and_saves_it() {
    let store = a_store(false);
    let registrar = Registrar::default();
    with_worker(&store, &registrar, true, |worker, _| {
        let first = worker.carry_out(Command::ToggleCompact);
        assert_eq!(first.toggled, Some((true, None)));
        assert!(
            first.view.is_none() && first.told.is_none(),
            "a collapse redrew the palette's bands or told another window"
        );
        let second = worker.carry_out(Command::ToggleCompact);
        assert_eq!(second.toggled, Some((false, None)));
    });
    assert_eq!(
        *store.saved.borrow(),
        vec![SettingChange::Compact(true), SettingChange::Compact(false)]
    );
}

/// `D109`: leaving the start page starts the pack over - values tried
/// in its box do not eat the first ones of the real field - and draws the
/// palette that now appears, and remembers that the page was left.
#[test]
fn leaving_the_start_page_starts_the_pack_over_and_remembers_it() {
    let store = a_store(false);
    let registrar = Registrar::default();
    with_worker(&store, &registrar, true, |worker, _| {
        // Where two values tried in the box leave the sequence.
        assert!(worker.sequence.choose_next("space-only"));
        assert!(matches!(
            worker.sequence.upcoming(),
            Some(UpcomingValue::Value { index: 3, .. })
        ));
        let carried = worker.carry_out(Command::WelcomeDone);
        assert!(
            matches!(
                worker.sequence.upcoming(),
                Some(UpcomingValue::Value { index: 1, .. })
            ),
            "testing starts at the first value"
        );
        let view = carried.view.expect("the palette appearing is drawn");
        assert!(view.messages.is_empty(), "{:?}", view.messages);
    });
    assert_eq!(*store.saved.borrow(), vec![SettingChange::WelcomeDone]);
}

/// `D101`: a click on a way of the clearing switch sets how typed values
/// meet the field - the sequence's own choice, so the next press uses it -
/// draws the switch with that way filled and saves exactly that way, and
/// moves nothing in the pack. A click on the way in effect already, which
/// two quick clicks before a redraw produce, changes and saves nothing -
/// where the toggle before the switch would have undone the first click.
#[test]
fn a_click_on_a_way_of_clearing_sets_that_way_and_saves_it_once() {
    let store = a_store(false);
    let registrar = Registrar::default();
    with_worker(&store, &registrar, true, |worker, _| {
        let before = worker.sequence.upcoming();
        assert_eq!(worker.sequence.clearing(), Clearing::Line);
        let carried = worker.carry_out(Command::SetClearing(Clearing::Keep));
        assert_eq!(worker.sequence.clearing(), Clearing::Keep);
        let view = carried.view.expect("the palette shows the new way");
        assert_eq!(view.clearing, Some(Clearing::Keep));
        assert!(view.messages.is_empty(), "{:?}", view.messages);
        assert_eq!(worker.sequence.upcoming(), before, "the pack moved");
        let again = worker.carry_out(Command::SetClearing(Clearing::Keep));
        assert_eq!(worker.sequence.clearing(), Clearing::Keep);
        assert!(
            again.view.is_none() && again.told.is_none(),
            "asking for the way in effect redrew the palette"
        );
        let back = worker.carry_out(Command::SetClearing(Clearing::Line));
        assert_eq!(worker.sequence.clearing(), Clearing::Line);
        assert_eq!(back.view.expect("drawn").clearing, Some(Clearing::Line));
    });
    assert_eq!(
        *store.saved.borrow(),
        vec![
            SettingChange::Clearing(Clearing::Keep),
            SettingChange::Clearing(Clearing::Line)
        ]
    );
}

/// `D99`: the two clicks reach the sequence and come back as the bar, the
/// button that stands and the sentence - with the value band kept and the
/// place in the pack unmoved. Neither writes the clipboard: only a press in
/// the mode does, and nothing here presses.
#[test]
fn clipboard_mode_turns_on_and_off_from_the_palette_and_says_so() {
    let store = a_store(false);
    let registrar = Registrar::default();
    with_worker(&store, &registrar, true, |worker, _| {
        let before = worker.sequence.sequence();
        assert_eq!(before.delivery, Delivery::Direct);

        let on = worker.carry_out(Command::UseClipboard);
        let view = on.view.expect("turning on is answered");
        assert_eq!(
            view.messages,
            vec![String::from(
                "Clipboard mode: each value goes to your clipboard, replacing what you had \
                 copied. Press your paste shortcut to insert each one."
            )]
        );
        assert_eq!(view.clipboard_bar, Some("clipboard mode"));
        assert!(view.clipboard_mode_on);
        assert!(matches!(view.value, ValueBand::Keep));
        assert!(on.told.is_none());
        assert_eq!(worker.sequence.sequence().position, before.position);

        let off = worker
            .carry_out(Command::TurnOffClipboard)
            .view
            .expect("turning off is answered");
        // Only where the direct route is open. Where it is not there is no
        // way to leave the mode for, and the palette says why rather than
        // pretending (`OBS-70`): no route at all, or - on macOS, asked of
        // the real route, because a machine that has granted the permission
        // does leave the mode - the permission the tester has to give
        // (`D138`). This test assumed Windows until the first full run on
        // macOS (2026-10-07) and then assumed no permission could be given.
        let shut = match nkb_adapters::DirectInjection.availability() {
            Availability::Ready => "",
            Availability::NeedsPermission => "macOS has not allowed",
            Availability::Unavailable { .. } => "This version cannot type into",
        };
        if !shut.is_empty() {
            assert_eq!(off.messages.len(), 1, "{:?}", off.messages);
            assert!(off.messages[0].starts_with(shut), "{:?}", off.messages);
            assert_eq!(off.clipboard_bar, Some("clipboard mode"));
            assert!(off.clipboard_mode_on);
            return;
        }
        assert_eq!(
            off.messages,
            vec![String::from(
                "Clipboard mode is off: from the next press, each value is typed into the field."
            )]
        );
        assert_eq!(off.clipboard_bar, None);
        assert!(!off.clipboard_mode_on);
        assert_eq!(worker.sequence.sequence(), before);

        let again = worker
            .carry_out(Command::TurnOffClipboard)
            .view
            .expect("a second click is answered with the palette as it is");
        assert!(
            again.messages.is_empty(),
            "a click on a mode already off said something: {:?}",
            again.messages
        );
    });
}

/// `D99`: paused is not lost. The shortcuts are taken again as soon as the new
/// one is chosen, so a click meanwhile turns the mode on at once, and the
/// palette shows it at once.
#[test]
fn clipboard_mode_asked_for_while_the_shortcuts_are_paused_is_on_at_once() {
    let store = a_store(false);
    let registrar = Registrar::default();
    with_worker(&store, &registrar, true, |worker, _| {
        worker.carry_out(Command::Pause);
        let view = worker
            .carry_out(Command::UseClipboard)
            .view
            .expect("a paused palette still answers the click");
        assert_eq!(worker.sequence.sequence().delivery, Delivery::ClipboardMode);
        assert!(view.clipboard_mode_on);
        assert_eq!(
            view.messages.first(),
            Some(&paused_line()),
            "the pause is still said, first"
        );
    });
}

/// `D99` under the rule of `D71`: with no shortcuts held, nothing drives
/// the palette, so turning clipboard mode on waits - like `--clipboard` at
/// start - and is kept, with its warning, the moment they are held.
#[test]
fn clipboard_mode_asked_for_with_no_shortcuts_waits_for_them() {
    let store = a_store(false);
    let registrar = Registrar::default();
    with_worker(&store, &registrar, false, |worker, _| {
        assert!(
            worker.hold.live().is_none(),
            "the test needs no shortcuts held"
        );
        let asked = worker.carry_out(Command::UseClipboard);
        assert!(
            asked.view.is_none(),
            "a palette nothing drives was told to paste each value"
        );
        assert_eq!(worker.sequence.sequence().delivery, Delivery::Direct);

        let held = worker
            .carry_out(Command::Resume)
            .view
            .expect("taking the shortcuts is drawn");
        assert_eq!(registrar.alive(), 1);
        assert_eq!(
            worker.sequence.sequence().delivery,
            Delivery::ClipboardMode,
            "the click was forgotten when the shortcuts came"
        );
        assert!(
            held.messages
                .iter()
                .any(|line| line.starts_with("Clipboard mode: each value goes")),
            "the mode came without its warning: {:?}",
            held.messages
        );
        assert!(held.clipboard_mode_on);
    });
}

/// The place of the next value and the size of its pack, as the band says them.
fn heading(view: &View) -> Option<(Option<usize>, usize)> {
    view.next.as_ref().map(|next| (next.index, next.total))
}

/// UX2: a value chosen in the main window becomes the next one - in the
/// pack in use as it is, in another pack after that pack opens and is
/// remembered.
#[test]
fn a_value_chosen_in_the_window_becomes_the_next_and_its_pack_opens_first() {
    let store = a_store(false);
    let registrar = Registrar::default();
    with_worker(&store, &registrar, false, |worker, _| {
        let same = worker
            .carry_out(Command::ChooseValue {
                pack: String::from("whitespace"),
                value: String::from("leading-space"),
            })
            .view
            .expect("the palette shows the new next value");
        assert_eq!(heading(&same), Some((Some(2), 12)));
        assert!(same.messages.is_empty(), "{:?}", same.messages);
        assert!(matches!(same.value, ValueBand::Keep));
        assert!(
            store.saved.borrow().is_empty(),
            "the same pack is not saved again"
        );

        let other = worker
            .carry_out(Command::ChooseValue {
                pack: String::from("locale-pl"),
                value: String::from("pesel-bad-checksum"),
            })
            .view
            .expect("the palette shows the other pack");
        assert_eq!(worker.sequence.pack_id(), Some("locale-pl"));
        assert!(
            heading(&other).is_some_and(|(index, _)| index == Some(2)),
            "{:?}",
            heading(&other)
        );
        assert!(
            matches!(other.value, ValueBand::Keep),
            "the value sent last stays on screen (UX-GUI-106)"
        );
        assert_eq!(
            *store.saved.borrow(),
            vec![SettingChange::Pack(String::from("locale-pl"))]
        );
    });
}

/// An identifier the pack does not hold changes nothing and is said rather than
/// dropped.
#[test]
fn a_value_that_is_gone_is_said_and_the_next_one_stays() {
    let store = a_store(false);
    let registrar = Registrar::default();
    with_worker(&store, &registrar, false, |worker, _| {
        let choose = |value: &str| Command::ChooseValue {
            pack: String::from("locale-pl"),
            value: value.to_owned(),
        };
        let other = worker
            .carry_out(choose("pesel-bad-checksum"))
            .view
            .expect("the palette shows the other pack");
        let gone = worker
            .carry_out(choose("no-such-value"))
            .view
            .expect("the palette says why nothing changed");
        assert_eq!(
            gone.messages,
            vec![i18n::value_gone("no-such-value", "Polish locale")]
        );
        assert!(
            gone.comes_back,
            "a minimized palette kept the reason to itself"
        );
        assert_eq!(heading(&gone), heading(&other), "the next value stayed");
    });
}
