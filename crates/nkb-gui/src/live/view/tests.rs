//! What a view holds, and that every field of it reaches the window.

#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]

use super::*;
use crate::live::copy::copy_command;
use crate::live::test_kit::{
    a_palette, a_sent, an_outcome, on, quiet, quiet_sent, sent_of, value_key,
};
use nkb_app::advance_sequence::{Message, RuleSide};
use nkb_core::boundary::{Generator, Side};
use nkb_core::pack::PairHalf;
use nkb_core::report::Arrival;
use slint::Model;

/// 🔴 The reason this module exists at all, and why it is ONE test.
///
/// One test, because the Slint backend starts once per PROCESS and Rust runs
/// tests on several threads: a second test asking for a window answers
/// "EventLoop can't be recreated". Measured here rather than worked around
/// with a mutex, which would only hide the shape.
///
/// What it is for: `apply` copies six strings onto six properties. Two of
/// them swapped would put the reference where the size goes and the size
/// where the reference goes - both are short grey monospaced lines one above
/// the other, so the render test would draw it happily and nobody would see
/// it. Every number below is different on purpose, so a swap cannot hide
/// behind a coincidence.
#[test]
fn a_view_reaches_the_window_field_by_field() {
    let palette = a_palette();

    // ---- a value went out --------------------------------------------
    apply(
        &palette,
        view_of(
            &an_outcome(Some(a_sent()), Vec::new()),
            "Unicode & text",
            &quiet(),
            &nkb_adapters::default_bindings(),
        ),
    );
    assert_eq!(palette.get_pack(), "Unicode & text");
    assert_eq!(palette.get_counter(), "7 / 34");
    // With the word that says what it counts (`UX-GUI-103`).
    assert_eq!(palette.get_counter_word(), "done");
    assert_eq!(palette.get_sent_value().name, "Three zero-width spaces");
    // Where it was typed, read at the press (UX8, `D104`).
    assert!(palette.get_sent_value().has_sent_to);
    assert_eq!(
        palette.get_sent_value().sent_to,
        "to notepad.exe, a text field"
    );
    assert_eq!(
        palette.get_sent_value().reference,
        "unicode-text/zero-width"
    );
    assert_eq!(
        palette.get_sent_value().counts,
        "graphemes: 7, code points: 7, bytes: 13, UTF-16 units: 7"
    );
    // The preview and the shape, checked against the sketch in `ux-spec.md` 2
    // rather than against whatever the code happens to produce.
    assert_eq!(
        palette.get_sent_value().preview,
        "ab\u{2423}\u{2423}\u{2423}cd"
    );
    assert_eq!(palette.get_sent_value().shape, "zero-width \u{D7} 3");
    assert_eq!(
        palette.get_sent_value().elided,
        "",
        "a short value is shown whole, so nothing is said about eliding"
    );
    // The marker is inside the guarantee, so a value made of Latin letters
    // and invisible characters has nothing to confess.
    assert_eq!(palette.get_sent_value().not_guaranteed, "");
    assert!(!palette.get_sent_value().has_not_guaranteed);
    assert_eq!(
        slint::Model::row_count(&palette.get_markers()),
        3,
        "offensive, warnings and cleared all reach the window"
    );
    assert!(
        palette.get_has_value(),
        "a value went out, so the band shows"
    );
    assert!(
        !palette.get_compact(),
        "an outcome never collapses the palette - only the tester does (D83)"
    );
    assert!(
        !palette.get_clipboard_mode(),
        "direct delivery is not clipboard mode"
    );
    // The next value (UX-GUI-001) - its own lines, not the value band's.
    // The heading names the shortcut that types it, whose words
    // `live::view::tests` hold (the owner's point 4).
    assert!(palette.get_has_next());
    assert!(palette.get_next_has_value());
    assert!(palette.get_next_heading().contains("value 8 of 34"));
    assert_eq!(palette.get_next_name(), "Trailing no-break space");
    assert_eq!(palette.get_next_preview(), "Kowalski\u{2423}");
    assert_eq!(
        slint::Model::row_count(&palette.get_next_markers()),
        1,
        "the one risk known before a send - offensive - and nothing about a delivery"
    );
    // `D98`: each Copy button's key arrives with its band, and a click
    // asks for the value drawn there - the next one beside the next band,
    // the one sent beside the value band, never the other way round.
    assert_eq!(
        copy_command(&palette.get_next_key(), CopyButton::Next),
        Some(Command::Copy(
            value_key("unicode-text", "trailing-nbsp"),
            CopyButton::Next
        ))
    );
    assert_eq!(
        copy_command(&palette.get_last_key(), CopyButton::Last),
        Some(Command::Copy(
            value_key("unicode-text", "zero-width"),
            CopyButton::Last
        ))
    );

    // ---- the next press only says the pack is finished ----------------
    let mut ending = an_outcome(None, Vec::new());
    ending.upcoming = Some(UpcomingValue::EndOfPack { total: 34 });
    apply(
        &palette,
        view_of(&ending, "p", &quiet(), &nkb_adapters::default_bindings()),
    );
    assert!(palette.get_has_next());
    assert!(
        !palette.get_next_has_value(),
        "no value goes out at the end"
    );
    assert!(palette.get_next_heading().contains("pack (34/34)"));

    // ---- nothing upcoming: the band goes ------------------------------
    let mut nothing = an_outcome(None, Vec::new());
    nothing.upcoming = None;
    apply(
        &palette,
        view_of(&nothing, "p", &quiet(), &nkb_adapters::default_bindings()),
    );
    assert!(!palette.get_has_next());

    // ---- a turn that produced no value --------------------------------
    // The previous value STAYS. Blanking it would take away the value the
    // message is about: "End of pack" beside the value that ended it reads,
    // beside nothing it does not.
    apply(
        &palette,
        view_of(
            &an_outcome(None, vec![Message::EndOfPack { total: 34 }]),
            "p",
            &quiet(),
            &nkb_adapters::default_bindings(),
        ),
    );
    assert!(palette.get_has_value(), "the previous value was blanked");
    assert_eq!(palette.get_sent_value().name, "Three zero-width spaces");
    assert_eq!(
        slint::Model::row_count(&palette.get_messages()),
        1,
        "the message is shown"
    );

    // ---- the preview draws what the shipped typeface does not ----------
    // Two ideographs and an emoji from the shipped packs, none of which
    // DejaVu Sans Mono carries. Named as code points, in reading order.
    apply(
        &palette,
        view_of(
            &an_outcome(Some(sent_of("\u{540D}\u{524D} \u{1F600}")), Vec::new()),
            "p",
            &quiet(),
            &nkb_adapters::default_bindings(),
        ),
    );
    assert_eq!(
        palette.get_sent_value().not_guaranteed,
        "may not show in the palette's font: U+540D U+524D U+1F600"
    );
    assert!(palette.get_sent_value().has_not_guaranteed);

    // ---- ... but only what the preview actually DRAWS ------------------
    // The emoji sits in the middle of a value long enough to be elided, so
    // it never reaches the screen and the typeface is never asked for it.
    // A note about it would describe a character nobody can see.
    let mut long = "a".repeat(120);
    long.insert(60, '\u{1F600}');
    apply(
        &palette,
        view_of(
            &an_outcome(Some(sent_of(&long)), Vec::new()),
            "p",
            &quiet(),
            &nkb_adapters::default_bindings(),
        ),
    );
    assert_eq!(palette.get_sent_value().not_guaranteed, "");
    assert!(!palette.get_sent_value().has_not_guaranteed);

    // ---- a generated value shows its recipe ----------------------------
    // `length-bombs/emoji-truncation`, as the core previews it. The recipe
    // IS the preview, so nothing is elided - and the note is measured on
    // the recipe line, whose unit the shipped typeface does not carry.
    let mut generated = a_sent();
    generated.facts.preview = nkb_core::preview::preview_of(&nkb_core::ValueBody::Repeat {
        unit: nkb_core::LiteralText::new("\u{1F600}"),
        count: 64,
    });
    apply(
        &palette,
        view_of(
            &an_outcome(Some(generated), Vec::new()),
            "p",
            &quiet(),
            &nkb_adapters::default_bindings(),
        ),
    );
    assert_eq!(palette.get_sent_value().preview, "64 \u{D7} \"\u{1F600}\"");
    assert_eq!(palette.get_sent_value().elided, "");
    assert!(!palette.get_sent_value().has_elided);
    assert_eq!(
        palette.get_sent_value().not_guaranteed,
        "may not show in the palette's font: U+1F600"
    );

    // ---- the second axis reaches the standing bar ---------------------
    let mut by_clipboard = an_outcome(Some(a_sent()), Vec::new());
    by_clipboard.sequence.delivery = Delivery::ClipboardMode;
    apply(
        &palette,
        view_of(
            &by_clipboard,
            "p",
            &quiet(),
            &nkb_adapters::default_bindings(),
        ),
    );
    assert!(palette.get_clipboard_mode());
    assert_eq!(palette.get_clipboard_mode_label(), "clipboard mode");
    assert!(
        palette.get_clipboard_mode_on(),
        "the mode is the tester's, so the bar carries its way out (D99)"
    );
    assert_eq!(
        palette.get_route_selected(),
        1,
        "the route switch does not fill Clipboard in clipboard mode"
    );

    // ---- and so does the window in front (`D72`), in its own words ---
    let for_window = Outcome {
        clipboard_for_window: true,
        ..an_outcome(Some(a_sent()), Vec::new())
    };
    apply(
        &palette,
        view_of(
            &for_window,
            "p",
            &quiet(),
            &nkb_adapters::default_bindings(),
        ),
    );
    assert!(palette.get_clipboard_mode());
    assert_eq!(
        palette.get_clipboard_mode_label(),
        "clipboard mode for this window"
    );
    assert!(
        !palette.get_clipboard_mode_on(),
        "a window the tester is looking at is not a mode a click could end (D99)"
    );
    assert_eq!(
        palette.get_route_selected(),
        0,
        "the route switch fills Clipboard for a window the tester did not choose it for"
    );
    apply(
        &palette,
        view_of(
            &an_outcome(None, Vec::new()),
            "p",
            &quiet(),
            &nkb_adapters::default_bindings(),
        ),
    );
    assert!(
        !palette.get_clipboard_mode(),
        "the window left the front, so the bar goes"
    );

    // ---- how a typed value meets the field (`D101`) ----------------------
    // A view between presses carries the way, a press never changes it.
    let mut at_cursor = on("whitespace");
    at_cursor.set_clearing(Clearing::Keep);
    apply(
        &palette,
        view_between(
            &at_cursor,
            "whitespace",
            Vec::new(),
            ValueBand::Keep,
            &quiet(),
            Vec::new(),
        ),
    );
    // The switch's words, once, and the way in effect filled: the second
    // way is the cursor (the owner's point 2).
    label_switches(&palette);
    let words = |model: slint::ModelRc<slint::SharedString>| {
        model
            .iter()
            .map(|word| word.to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        words(palette.get_clearing_options()),
        ["Clear line first", "Insert at cursor"]
    );
    assert_eq!(
        words(palette.get_route_options()),
        ["Keyboard", "Clipboard"]
    );
    assert_eq!(
        palette.get_clearing_selected(),
        1,
        "the cursor way is not filled"
    );
    apply(
        &palette,
        view_of(
            &an_outcome(None, Vec::new()),
            "p",
            &quiet(),
            &nkb_adapters::default_bindings(),
        ),
    );
    assert_eq!(
        palette.get_clearing_selected(),
        1,
        "a press changed the way of clearing the switch shows"
    );
    show_clearing(&palette, Clearing::Line);
    assert_eq!(palette.get_clearing_selected(), 0);
    // A click on each way asks for that way, never for "the other one" -
    // and an index the switch does not show asks for nothing.
    assert_eq!(
        [0, 1, 2, -1].map(clearing_command),
        [
            Some(Command::SetClearing(Clearing::Line)),
            Some(Command::SetClearing(Clearing::Keep)),
            None,
            None,
        ]
    );
    assert_eq!(
        [0, 1, 2, -1].map(route_command),
        [
            Some(Command::TurnOffClipboard),
            Some(Command::UseClipboard),
            None,
            None,
        ]
    );

    // ---- the tester collapses it, and only the tester expands it -------
    set_compact(&palette, true);
    assert!(palette.get_compact());
    apply(
        &palette,
        view_of(
            &an_outcome(Some(sent_of("b")), Vec::new()),
            "p",
            &quiet(),
            &nkb_adapters::default_bindings(),
        ),
    );
    assert!(
        palette.get_compact(),
        "a value expanded what the tester collapsed"
    );
    set_compact(&palette, false);
    assert!(!palette.get_compact());

    // ---- another pack takes the value away -----------------------------
    // The value on screen came from the pack before. Under the new pack's
    // name it would say something false, so the band goes back to "nothing
    // sent yet" - and a view with nothing to show keeps that, too.
    assert!(palette.get_has_value(), "the band holds a value before");
    let another = on("unicode-text");
    apply(
        &palette,
        view_between(
            &another,
            "unicode-text",
            Vec::new(),
            ValueBand::Clear,
            &quiet(),
            Vec::new(),
        ),
    );
    assert_eq!(palette.get_pack(), "Unicode and text");
    assert!(
        !palette.get_has_value(),
        "the old value stayed under the new pack"
    );
    apply(
        &palette,
        view_between(
            &another,
            "unicode-text",
            Vec::new(),
            ValueBand::Keep,
            &quiet(),
            Vec::new(),
        ),
    );
    assert!(!palette.get_has_value(), "keeping nothing showed something");

    // ---- a value on its way, then its outcome (`OBS-160`) ---------------
    the_value_on_its_way_reaches_the_window(&palette);
    apply(
        &palette,
        view_of(
            &an_outcome(Some(a_sent()), Vec::new()),
            "Unicode & text",
            &quiet(),
            &nkb_adapters::default_bindings(),
        ),
    );
    assert!(
        !palette.get_sending(),
        "the outcome took the send band away"
    );
    assert_eq!(
        palette.get_last_key().value,
        "zero-width",
        "and the value that went out is the one its Copy button names now"
    );
}

/// The send band and the value band from one report, every field where it belongs
/// (`OBS-160`). Out of the one windowed test below, which stood at the ceiling of
/// `D113`: a second test cannot ask for a window (`a_palette`), so the parts of it
/// are functions.
fn the_value_on_its_way_reaches_the_window(palette: &Palette) {
    // The send band and the value band from one report, every field where
    // it belongs. Then any view of the worker's takes the band away.
    // Any sentence of the product's will do: what matters is that it goes.
    palette.set_messages(ModelRc::new(VecModel::from(vec![SharedString::from(
        i18n::label(nkb_adapters::i18n::PaletteLabel::ShortcutsPaused),
    )])));
    let in_flight = InFlight {
        facts: a_sent().facts,
        offensive: true,
        progress: Progress {
            units_arrived: 3,
            units_total: 12,
        },
    };
    let sent_before = ShownKey {
        pack: "unicode-text".into(),
        value: "nbsp".into(),
    };
    palette.set_last_key(sent_before.clone());
    apply_in_flight(palette, in_flight_view(&in_flight, &quiet()));
    assert!(palette.get_sending(), "the send band is up");
    // `D98`: the value on its way has not been sent, so the Copy button of
    // the value band keeps naming the last one that was - and the band
    // fades it while the send runs.
    assert_eq!(palette.get_last_key(), sent_before);
    assert_eq!(palette.get_sending_counter(), "3 / 12 units");
    assert_eq!(palette.get_sending_label(), "Typing");
    assert_eq!(palette.get_sending_hint(), "Press Esc to stop.");
    assert!((palette.get_sending_fraction() - 0.25).abs() < f32::EPSILON);
    assert!(palette.get_has_value());
    assert_eq!(palette.get_sent_value().name, "Three zero-width spaces");
    assert_eq!(
        palette.get_sent_value().reference,
        "unicode-text/zero-width"
    );
    assert!(
        palette.get_sent_value().counts.contains("UTF-16 units: 12"),
        "the counts name the whole value's size: {}",
        palette.get_sent_value().counts
    );
    assert_eq!(
        palette.get_messages().row_count(),
        0,
        "the sentence about the value before is stale once another goes"
    );
}

#[test]
fn the_share_of_a_send_is_clamped_and_a_value_on_its_way_earns_only_its_own_markers() {
    assert!((share(1, 4) - 0.25).abs() < f32::EPSILON);
    assert!(share(0, 0).abs() < f32::EPSILON, "no total, no share");
    assert!(
        (share(9, 4) - 1.0).abs() < f32::EPSILON,
        "never past the end"
    );
    let mut in_flight = InFlight {
        facts: a_sent().facts,
        offensive: true,
        progress: Progress {
            units_arrived: 1,
            units_total: 7,
        },
    };
    // Offensive and warnings are facts about the value. `cleared first`,
    // `interrupted` and `on the clipboard` are about a delivery not over.
    assert_eq!(
        markers_in_flight(&in_flight),
        vec![
            ("offensive".to_owned(), true),
            ("pack warnings: 2".to_owned(), true)
        ]
    );
    in_flight.offensive = false;
    in_flight.facts.warnings = 0;
    assert!(markers_in_flight(&in_flight).is_empty());
}

/// The palette starts with the way the tester last chose, and with the
/// line when the file says nothing.
#[test]
fn the_palette_starts_with_the_remembered_way_of_clearing_or_the_line() {
    assert_eq!(starts_clearing(&Settings::default()), Clearing::Line);
    assert_eq!(
        starts_clearing(&Settings {
            clearing: Some(Clearing::Keep),
            ..Settings::default()
        }),
        Clearing::Keep
    );
}

/// Two conditions share one bar. The mode wins, because in clipboard mode
/// every value goes there and "for this window" would suggest otherwise.
#[test]
fn the_clipboard_bar_names_the_mode_before_the_window() {
    assert_eq!(clipboard_bar(Delivery::Direct, false), None);
    assert_eq!(
        clipboard_bar(Delivery::Direct, true),
        Some("clipboard mode for this window")
    );
    assert_eq!(
        clipboard_bar(Delivery::ClipboardMode, false),
        Some("clipboard mode")
    );
    assert_eq!(
        clipboard_bar(Delivery::ClipboardMode, true),
        Some("clipboard mode")
    );
}

/// The markers are facts about the value, and every one of them shows.
#[test]
fn a_risky_value_carries_all_three_markers_with_risk_first() {
    let markers = markers_of(&a_sent());
    assert_eq!(
        markers.len(),
        3,
        "offensive, warnings and cleared: {markers:?}"
    );
    assert!(markers[0].1, "the risk comes first - product-spec.md 10.2");
    assert!(!markers[2].1, "clearing the field is not a risk");
}

/// The standing sentence goes in FRONT of this view's own, and survives a
/// view that has messages of its own.
///
/// 🔴 The order is the point. What the standing sentence says is that the
/// tool could not keep a promise - the palette taking the focus, say - and a
/// tester reading top to bottom has to meet that before "end of pack".
#[test]
fn a_standing_sentence_leads_every_message_band() {
    let standing = quiet();
    assert_eq!(
        with_standing(vec![String::from("own")], &standing),
        vec![String::from("own")],
        "nothing standing means nothing added"
    );
    *standing.lock().expect("a fresh lock is not poisoned") = Some(String::from("kept"));
    assert_eq!(
        with_standing(vec![String::from("own")], &standing),
        vec![String::from("kept"), String::from("own")]
    );
    assert_eq!(
        with_standing(Vec::new(), &standing),
        vec![String::from("kept")],
        "a view with nothing to say still carries it"
    );
}

/// A value with nothing worth saying about it says nothing.
#[test]
fn an_ordinary_value_carries_no_marker() {
    assert!(markers_of(&quiet_sent()).is_empty());
}

/// A value cut short says so, as a risk: the preview above it is the whole
/// value and the field holds a piece of it (`OBS-126`).
#[test]
fn a_value_cut_short_is_marked_interrupted_as_a_risk() {
    let cut = Sent {
        arrival: Arrival::Interrupted {
            units_sent: 2,
            units_expected: 7,
        },
        ..quiet_sent()
    };
    assert_eq!(markers_of(&cut), vec![(String::from("interrupted"), true)]);
}

/// A value that went to the clipboard says so, where `cleared first` would
/// stand - never both, because the clipboard route presses nothing.
#[test]
fn a_value_on_the_clipboard_is_marked_so_in_place_of_cleared() {
    let pasted = Sent {
        arrival: Arrival::OnClipboard,
        ..quiet_sent()
    };
    assert_eq!(
        markers_of(&pasted),
        vec![(String::from("on the clipboard"), false)]
    );
}

/// `D178`: a value made for a rule says which side of the rule it is on -
/// after the risk, before the pair, and never as a risk itself. Of a limit the
/// words are about the length, and of a range about what the field does.
#[test]
fn a_value_made_for_a_rule_says_which_side_of_the_rule_it_is_on() {
    let of = |generator, side| Some(RuleSide { generator, side });
    let said = |text: &str, risky| (text.to_owned(), risky);
    assert_eq!(
        next_markers(false, of(Generator::Length, Side::Accepted), &[]),
        [said("inside the limit", false)]
    );
    assert_eq!(
        next_markers(
            true,
            of(Generator::Length, Side::Refused),
            &[PairHalf::First]
        ),
        [
            said("offensive", true),
            said("outside the limit", false),
            said("pair 1 of 2", false)
        ]
    );
    for (side, words) in [
        (Side::Accepted, "allowed"),
        (Side::Refused, "not allowed"),
        (Side::Depends, "depends on the field"),
    ] {
        assert_eq!(
            next_markers(false, of(Generator::Number, side), &[]),
            [said(words, false)]
        );
    }
    assert_eq!(next_markers(false, None, &[]), []);

    // The value that went out says what it said before it went.
    let outside = Sent {
        side: of(Generator::Length, Side::Refused),
        ..quiet_sent()
    };
    assert!(markers_of(&outside).contains(&said("outside the limit", false)));
    let of_a_pack = markers_of(&quiet_sent());
    assert!(
        of_a_pack.iter().all(|(text, _)| !text.contains("limit")),
        "{of_a_pack:?}"
    );
}

/// Keys still on their way are a value cut short too, and a risk: the field
/// holds an unknown part of it (`D158`).
#[test]
fn a_value_with_keys_still_on_their_way_is_marked_interrupted_as_a_risk() {
    let on_its_way = Sent {
        arrival: Arrival::InFlight {
            units_sent: 0,
            units_expected: 7,
        },
        ..quiet_sent()
    };
    assert_eq!(
        markers_of(&on_its_way),
        vec![(String::from("interrupted"), true)]
    );
}

/// `D145` point 76: the sentence of a press that waits for the person goes up in the band
/// alone and comes down when the question is answered.
#[test]
fn the_wait_for_the_person_goes_up_in_the_band_and_comes_down_when_it_is_answered() {
    let palette = a_palette();
    apply_waiting(
        &palette,
        waiting_messages(Waiting::ForConsent, false, &quiet()),
    );
    assert_eq!(palette.get_messages().row_count(), 1);
    assert_eq!(
        palette.get_messages().row_data(0).unwrap_or_default(),
        i18n::label(PaletteLabel::WaitingForConsent)
    );
    apply_waiting(
        &palette,
        waiting_messages(Waiting::Answered, false, &quiet()),
    );
    assert_eq!(
        palette.get_messages().row_count(),
        0,
        "answered, the sentence is not there"
    );
}

#[test]
fn the_wait_for_the_person_is_said_behind_the_standing_sentence_and_taken_down_when_answered() {
    let standing = quiet();
    let sentence = i18n::label(PaletteLabel::WaitingForConsent).to_owned();
    assert_eq!(
        waiting_messages(Waiting::ForConsent, false, &standing),
        vec![sentence.clone()]
    );
    assert!(waiting_messages(Waiting::Answered, false, &standing).is_empty());
    assert!(
        standing
            .lock()
            .map(|mut held| *held = Some(String::from("standing")))
            .is_ok()
    );
    // The standing sentence is the tool saying it cannot keep a promise: it outranks.
    assert_eq!(
        waiting_messages(Waiting::ForConsent, false, &standing),
        vec![String::from("standing"), sentence]
    );
    assert_eq!(
        waiting_messages(Waiting::Answered, false, &standing),
        vec![String::from("standing")]
    );
}

/// `D145` point 77: a palette that could not step aside says where it goes, in the place of
/// the plain sentence. The word that the question is about to be put changes nothing in the
/// band, because it is the palette that moves and not what it says.
#[test]
fn a_palette_that_could_not_step_aside_says_so_in_the_place_of_the_plain_sentence() {
    let standing = quiet();
    let covered = i18n::label(PaletteLabel::WaitingForConsentCovered).to_owned();
    assert_eq!(
        waiting_messages(Waiting::ForConsent, true, &standing),
        vec![covered.clone()]
    );
    assert_ne!(
        covered,
        i18n::label(PaletteLabel::WaitingForConsent),
        "two different sentences"
    );
    assert!(covered.contains("drag"), "it says what to do: {covered}");
    for covers in [false, true] {
        assert!(waiting_messages(Waiting::Asking, covers, &standing).is_empty());
        assert!(waiting_messages(Waiting::Answered, covers, &standing).is_empty());
    }
}

/// The legend of a table alone has the way to the page of the shortcuts and no more:
/// what the desktop wants is the worker's to add once the desktop has answered.
#[test]
fn the_plain_legend_offers_the_page_of_the_shortcuts_and_nothing_else() {
    let table = nkb_adapters::default_bindings();
    assert_eq!(legend(&table).links, vec![ShortcutLink::Page]);
}

/// The owner's point 1 (2026-10-14): each arrow carries the number of the
/// value it steps to, and none where it moves nothing or reaches the end
/// of the pack - the core's walk (`D120`).
/// The hint bar names every shortcut that does something, in the order a
/// person reads them (`D120`), and none that does not (`UX-GUI-007`) - and
/// the empty value band
/// names the one that sends a value.
#[test]
fn the_legend_names_every_working_shortcut_of_the_table_in_effect() {
    let defaults = nkb_adapters::default_bindings();
    let words = legend(&defaults);
    // Worded through `i18n::chord`, because the table is this system's
    // own and macOS names its modifiers differently.
    let hint = |action| {
        (
            i18n::chord(defaults.chord(action)),
            i18n::action_name(action).to_owned(),
        )
    };
    assert_eq!(
        words.hints,
        vec![
            hint(HotkeyAction::NextValue),
            hint(HotkeyAction::PreviousValue),
            hint(HotkeyAction::RepeatLast),
            hint(HotkeyAction::SkipValue),
            hint(HotkeyAction::BackOneValue),
            hint(HotkeyAction::RestartPack),
            hint(HotkeyAction::NextPack),
            hint(HotkeyAction::PreviousPack),
            hint(HotkeyAction::OpenPacks),
            hint(HotkeyAction::CopyReport),
            hint(HotkeyAction::ToggleVisibility),
        ]
    );
    assert_eq!(
        words.no_value,
        i18n::no_value_yet(Some(defaults.chord(HotkeyAction::NextValue)))
    );
}

#[test]
fn each_arrow_carries_the_value_it_steps_to() {
    assert_eq!(arrow_targets(Some(4), 12, true), (Some(3), Some(5)));
    assert_eq!(arrow_targets(Some(1), 12, false), (None, Some(2)));
    assert_eq!(arrow_targets(Some(12), 12, true), (Some(11), None));
    assert_eq!(arrow_targets(None, 12, true), (Some(12), Some(1)));
    assert_eq!(arrow_targets(None, 0, false), (None, None));
}

/// The owner's points 4 and 6: the band names the shortcut that types the
/// value and the one that steps back, with the values each types, and the
/// line about the second stands empty with nothing behind.
#[test]
fn the_next_band_names_both_shortcuts_and_numbers_both_arrows() {
    let palette = a_palette();
    let at = |index, previous, repeat| NextView {
        index: Some(index),
        total: 12,
        previous,
        repeat,
        value: None,
        can_go_back: index > 1,
    };
    show_next(&palette, Some(at(4, Some(2), Some(3))));
    let defaults = nkb_adapters::default_bindings();
    let types = defaults.chord(HotkeyAction::NextValue);
    let steps_back = defaults.chord(HotkeyAction::PreviousValue);
    let repeats = defaults.chord(HotkeyAction::RepeatLast);
    assert_eq!(
        named(),
        Named {
            types: Some(types),
            steps_back: Some(steps_back),
            repeats: Some(repeats),
        },
        "no legend yet"
    );
    assert_eq!(
        palette.get_next_heading(),
        format!("{} types: value 4 of 12", i18n::chord(types))
    );
    assert_eq!(
        palette.get_key_lines().previous,
        format!("{} goes back and types value 2", i18n::chord(steps_back))
    );
    assert_eq!(
        palette.get_key_lines().repeat,
        format!("{} types value 3 again", i18n::chord(repeats))
    );
    assert_eq!(palette.get_back().text, "3");
    assert_eq!(palette.get_skip().text, "5");
    // And what a click does, naming the same values (`UX-GUI-103`).
    assert_eq!(
        palette.get_back().action,
        "Back to value 3, without typing it"
    );
    assert_eq!(
        palette.get_skip().action,
        "Skip to value 5, without typing it"
    );
    // From the last value the forward arrow steps to the end of the pack.
    show_next(&palette, Some(at(12, Some(10), Some(11))));
    assert_eq!(palette.get_skip().text, "");
    assert_eq!(
        palette.get_skip().action,
        "Skip to the end of the pack, without typing it"
    );
    show_next(&palette, Some(at(1, None, None)));
    assert_eq!(palette.get_key_lines().previous, "", "nothing behind");
    assert_eq!(palette.get_key_lines().repeat, "", "nothing to repeat");
    assert_eq!(palette.get_back().text, "", "nothing before value 1");
}

/// A shortcut the desktop gave in words of its own is listed as it came, one
/// it gave none of is not listed, and the rest of the bar is as it was.
#[test]
fn the_hint_bar_lists_a_worded_shortcut_as_it_came_and_leaves_out_one_not_given() {
    let defaults = nkb_adapters::default_bindings();
    let plain = legend(&defaults);
    let words = String::from("Press <Control><Alt>Return");
    let apart = [
        (HotkeyAction::PreviousValue, Apart::Worded(words.clone())),
        (HotkeyAction::RestartPack, Apart::Left),
    ];

    let shown = legend_of(&defaults, &apart);

    let rows = |legend: &Legend| legend.hints.clone();
    let mut expected = rows(&plain);
    let previous = i18n::action_name(HotkeyAction::PreviousValue);
    let restart = i18n::action_name(HotkeyAction::RestartPack);
    expected.retain(|(_, action)| action != restart);
    for (key, action) in &mut expected {
        if action == previous {
            key.clone_from(&words);
        }
    }
    assert_eq!(rows(&shown), expected);
    assert_eq!(shown.next, plain.next, "typing the value is still named");
    assert_eq!(shown.previous, None, "worded, so no chord to name");
    assert_eq!(shown.repeat, plain.repeat, "repeating is still named");
    assert_eq!(legend_of(&defaults, &[]), plain);
}

/// The bands name no key where the palette cannot: the heading names the
/// value, the line about the way back stands empty, and the sentence of the
/// empty band names the action.
#[test]
fn the_bands_name_no_key_for_a_shortcut_that_is_apart() {
    let palette = a_palette();
    let defaults = nkb_adapters::default_bindings();
    let at = |index, total| NextView {
        index,
        total,
        previous: Some(2),
        repeat: Some(3),
        value: None,
        can_go_back: true,
    };
    show_legend(
        &palette,
        legend_of(
            &defaults,
            &[
                (HotkeyAction::NextValue, Apart::Left),
                (
                    HotkeyAction::PreviousValue,
                    Apart::Worded(String::from("Press <Control><Alt>Return")),
                ),
                (HotkeyAction::RepeatLast, Apart::Left),
            ],
        ),
    );

    show_next(&palette, Some(at(Some(4), 12)));
    assert_eq!(palette.get_next_heading(), i18n::next_value(4, 12, None));
    assert_eq!(palette.get_key_lines().previous, "", "no key to name");
    assert_eq!(palette.get_key_lines().repeat, "", "no key to name");
    show_next(&palette, Some(at(None, 12)));
    assert_eq!(palette.get_next_heading(), i18n::next_end_of_pack(12, None));
    assert_eq!(palette.get_no_value(), i18n::no_value_yet(None));
}

/// Testing starts after the welcome window (`ValueBand::Clear`): the band goes
/// back to its first frame on the WINDOW, line by line, not only behind its
/// switch - the folded band's heading names the value while faded (`D107`),
/// and a name left there would still be read (measured on the live window,
/// 2026-10-14).
#[test]
fn starting_to_test_takes_every_line_of_the_tried_value_off_the_window() {
    let palette = a_palette();
    show_value(&palette, value_view(&a_sent()));
    assert!(!palette.get_sent_value().name.is_empty());
    assert!(!palette.get_sent_value().preview.is_empty());
    assert!(palette.get_has_report());

    let mut view = view_of(
        &an_outcome(None, Vec::new()),
        "Whitespace",
        &quiet(),
        &nkb_adapters::default_bindings(),
    );
    view.value = ValueBand::Clear;
    apply(&palette, view);

    assert!(!palette.get_has_value());
    for (line, what) in [
        (palette.get_sent_value().name, "name"),
        (palette.get_sent_value().sent_to, "where it went"),
        (palette.get_sent_value().reference, "reference"),
        (palette.get_sent_value().counts, "counts"),
        (palette.get_sent_value().preview, "preview"),
        (palette.get_sent_value().elided, "elision"),
        (palette.get_sent_value().not_guaranteed, "typeface note"),
        (palette.get_sent_value().shape, "shape"),
        (palette.get_report(), "report block"),
    ] {
        assert!(line.is_empty(), "the tried value's {what} stayed: {line:?}");
    }
    assert!(!palette.get_sent_value().has_sent_to);
    assert!(!palette.get_sent_value().has_shape);
    assert!(!palette.get_has_report(), "the tried value's block stayed");
    assert_eq!(slint::Model::row_count(&palette.get_markers()), 0);
}

/// `OBS-181`: the band of the next value says which half of a pair it is,
/// after the risk and not as one, once for each pair it stands in.
#[test]
fn the_next_value_names_its_half_of_each_pair_after_its_risk() {
    let upcoming = |offensive, halves| UpcomingValue::Value {
        index: 1,
        total: 12,
        key: ValueKey {
            pack: "look-alike-pairs".to_owned(),
            value: "latin-small-a".to_owned(),
        },
        name: "Name with a Latin a".to_owned(),
        preview: nkb_core::preview::ValuePreview::Text(nkb_core::preview::preview("pawel")),
        offensive,
        breaks: None,
        halves,
        side: None,
    };
    // `None` would be a band with no value - compared, not unwrapped.
    let markers = |offensive, halves| {
        next_view(Some(&upcoming(offensive, halves)), &Sequence::default())
            .and_then(|view| view.value)
            .map(|value| value.markers)
    };
    assert_eq!(
        markers(false, vec![PairHalf::First]),
        Some(vec![("pair 1 of 2".to_owned(), false)])
    );
    assert_eq!(
        markers(true, vec![PairHalf::Second, PairHalf::First]),
        Some(vec![
            ("offensive".to_owned(), true),
            ("pair 2 of 2".to_owned(), false),
            ("pair 1 of 2".to_owned(), false),
        ])
    );
    assert_eq!(markers(false, Vec::new()), Some(Vec::new()));
}

/// `D121`: the report block arrives with the value it describes, and a
/// value on its way has none - its block does not exist yet.
#[test]
fn the_report_block_arrives_with_its_value_and_not_before() {
    let palette = a_palette();
    let sent = a_sent();
    show_value(&palette, value_view(&sent));
    assert!(palette.get_has_report());
    assert_eq!(
        palette.get_report(),
        "Value:    unicode-text/zero-width @ pack 1.0"
    );
    show_value(
        &palette,
        facts_view(&sent.facts, sent.utf16_units, Vec::new()),
    );
    assert!(
        !palette.get_has_report(),
        "a value on its way showed a block"
    );
}

/// `D90`: the sentence that says the shortcuts are held back stands first
/// among a view's own lines and behind the standing sentence, so a pack
/// chosen during the pause says its own lines under it.
#[test]
fn the_held_back_sentence_leads_the_lines_of_a_view_and_follows_the_standing_one() {
    let sequence = on("whitespace");
    let standing = quiet();
    let view_with = |standing: &Standing| {
        view_between(
            &sequence,
            "whitespace",
            vec![String::from("own")],
            ValueBand::Keep,
            standing,
            vec![String::from("held back")],
        )
        .messages
    };
    assert_eq!(
        view_with(&standing),
        vec![String::from("held back"), String::from("own")]
    );
    assert!(
        standing
            .lock()
            .map(|mut held| *held = Some(String::from("standing")))
            .is_ok()
    );
    assert_eq!(
        view_with(&standing),
        vec![
            String::from("standing"),
            String::from("held back"),
            String::from("own")
        ]
    );
}
