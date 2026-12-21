use super::*;
use crate::fake_field::FakeField;
use crate::field::{About, Declared};
use nkb_adapters::BUILT_IN_PACKS;
use nkb_core::sequence::Position;

/// 2026-12-03.
const TODAY: Day = Day::from_days_since_1970(20_790);

fn whitespace(way: Way) -> Settings {
    Settings {
        pack: Some("whitespace".to_owned()),
        way,
        ..Settings::default()
    }
}

fn press_on(field: &FakeField, action: HotkeyAction, session: Session) -> Session {
    press_in_way(field, action, session, Way::Replace)
}

fn press_in_way(field: &FakeField, action: HotkeyAction, session: Session, way: Way) -> Session {
    press(
        &whitespace(way),
        session,
        &Pressed {
            action,
            field,
            page: "a.example/form",
            browser: "Firefox 161",
            packs: &Packs::read(""),
            today: TODAY,
        },
    )
}

fn position(session: &Session) -> Option<Position> {
    session.place.as_ref().map(|place| place.position)
}

#[test]
fn a_press_types_the_first_value_and_keeps_its_place_and_its_band() {
    let field = FakeField::keeping_all();
    let session = press_on(&field, HotkeyAction::NextValue, Session::default());
    assert_eq!(field.texts(), ["Kowalski "]);
    let place = session.place.clone().expect("a place");
    assert_eq!(
        (place.pack.as_str(), place.version.as_str()),
        ("whitespace", "1.0")
    );
    assert!(matches!(place.position, Position::Running { done: 1, .. }));
    assert!(session.said.is_empty(), "{:?}", session.said);

    let last = session.last.expect("the value that went out");
    assert_eq!(last.reference, "whitespace/trailing-space");
    assert_eq!(last.day, 20_790);
    assert_eq!(last.shown.name, "Trailing space");
    assert_eq!(last.shown.target, "into a text field on a.example/form");
    assert_eq!(last.shown.lines[0], "whitespace/trailing-space");
    let kept = last.shown.kept.expect("a verdict");
    assert_eq!(kept.pill, Pill::new("kept whole", Tone::Ok));
    assert!(kept.notes.is_empty(), "{:?}", kept.notes);
    assert!(
        last.shown
            .pills
            .contains(&Pill::new("field replaced", Tone::Plain)),
        "{:?}",
        last.shown.pills
    );
    // The block the shortcut copies is the program's, with the browser, the
    // page and the field where the program names a window.
    let report = &last.report;
    assert!(report.starts_with("Value:"), "{report}");
    for line in [
        "Delivery:  typed as one edit in place of everything the field held · one input event and no key events",
        "Kept:      the whole value",
        "Target:    Firefox 161 · a.example/form · input type=\"text\"",
    ] {
        assert!(report.lines().any(|got| got == line), "{line}\n{report}");
    }
}

/// A form's field the way a page names it: a label, an `id`, a `name`, a
/// limit, and a style that shows it in capitals.
fn email_field() -> FakeField {
    FakeField {
        kind: "email",
        declared: Declared::from(|name| (name == "maxlength").then(|| "5".to_owned())),
        about: About {
            tag: "input".to_owned(),
            label: "Email address".to_owned(),
            id: "email".to_owned(),
            name: "user_email".to_owned(),
            transform: "uppercase".to_owned(),
        },
        keeps: |text| Some(text.chars().take(5).collect()),
        ..FakeField::keeping_all()
    }
}

#[test]
fn the_block_and_the_band_name_the_field_as_the_page_does() {
    let field = email_field();
    let session = press_on(&field, HotkeyAction::NextValue, Session::default());
    let last = session.last.expect("a value");
    assert_eq!(
        last.shown.target,
        "into an email field \"Email address\" on a.example/form"
    );
    let notes = last.shown.kept.expect("a verdict").notes;
    assert!(
        notes
            .iter()
            .any(|note| note.contains("text-transform: uppercase")),
        "{notes:?}"
    );
    let report = &last.report;
    for line in [
        "Target:    Firefox 161 · a.example/form · field \"Email address\" · input type=\"email\" id=\"email\" name=\"user_email\" maxlength=\"5\"",
        "Kept:      5 of 9 UTF-16 units - cut at the limit the field declares · shown with text-transform: uppercase, so the letters on screen may differ from what the field holds",
    ] {
        assert!(report.lines().any(|got| got == line), "{line}\n{report}");
    }
}

#[test]
fn a_value_set_rather_than_typed_says_so_in_the_block_and_earns_no_replaced_pill() {
    let field = FakeField {
        kind: "date",
        set: true,
        ..FakeField::keeping_all()
    };
    let last = press_on(&field, HotkeyAction::NextValue, Session::default())
        .last
        .expect("a value");
    assert!(
        last.report.lines().any(|line| line
            == "Delivery:  set the way a page's own code sets it, with input and change events - the field takes no typing"),
        "{}",
        last.report
    );
    assert!(
        !last
            .shown
            .pills
            .contains(&Pill::new("field replaced", Tone::Plain)),
        "a set value replaced nothing by typing: {:?}",
        last.shown.pills
    );
}

#[test]
fn the_next_press_goes_on_from_the_kept_place_across_a_new_page() {
    let first = FakeField::keeping_all();
    let session = press_on(&first, HotkeyAction::NextValue, Session::default());
    // The script of the first page is gone: only the text of the session goes on.
    let session = Session::read(&session.write());
    let second = FakeField::keeping_all();
    let session = press_on(&second, HotkeyAction::NextValue, session);
    assert_eq!(second.texts(), [" Kowalski"]);
    let again = FakeField::keeping_all();
    let _ = press_on(&again, HotkeyAction::RepeatLast, session);
    assert_eq!(again.texts(), [" Kowalski"]);
}

#[test]
fn a_place_kept_for_another_version_of_the_pack_starts_it_over() {
    let session = Session {
        place: Some(Place {
            pack: "whitespace".to_owned(),
            version: "0.9".to_owned(),
            position: Position::Running { done: 2, total: 99 },
            made: None,
        }),
        ..Session::default()
    };
    let field = FakeField::keeping_all();
    let _ = press_on(&field, HotkeyAction::NextValue, session);
    assert_eq!(field.texts(), ["Kowalski "]);
}

#[test]
fn a_field_that_refuses_is_said_and_nothing_moves() {
    let field = FakeField::keeping_all();
    let before = press_on(&field, HotkeyAction::NextValue, Session::default());
    let refusing = FakeField::refusing(FieldRefusal::OtherOriginFrame {
        origin: "https://pay.example".to_owned(),
    });
    let after = press_on(&refusing, HotkeyAction::NextValue, before.clone());
    assert!(refusing.texts().is_empty());
    assert_eq!(position(&after), position(&before));
    assert_eq!(after.last, before.last);
    assert_eq!(
        after.said,
        [Said::plain(
            "The field is in a frame from https://pay.example, which the extension may not enter, so nothing was typed."
                .to_owned()
        )]
    );
}

#[test]
fn a_cut_names_its_limit_and_what_the_page_declares() {
    let field = FakeField {
        keeps: |text| Some(text.chars().take(3).collect()),
        declared: Declared::from(|name| match name {
            "maxlength" => Some("3".to_owned()),
            "required" => Some(String::new()),
            _ => None,
        }),
        ..FakeField::keeping_all()
    };
    let session = press_on(&field, HotkeyAction::NextValue, Session::default());
    let kept = session
        .last
        .and_then(|last| last.shown.kept)
        .expect("a verdict");
    assert_eq!(kept.pill, Pill::new("cut at its limit", Tone::Risk));
    assert_eq!(
        kept.sentence,
        "The field kept 3 of 9 UTF-16 units: its limit cut the value."
    );
    assert_eq!(kept.notes, ["The page declares: maxlength 3, required"]);
}

#[test]
fn a_value_typed_at_the_cursor_is_judged_apart_from_the_field_s_own_text() {
    let verdict = |field: &FakeField| {
        let session = press_in_way(
            field,
            HotkeyAction::NextValue,
            Session::default(),
            Way::Insert,
        );
        let kept = session
            .last
            .and_then(|last| last.shown.kept)
            .expect("a verdict");
        (kept.pill, kept.sentence)
    };
    let whole = FakeField {
        before: Some("ab"),
        keeps: |text| Some(format!("a{text}b")),
        ..FakeField::keeping_all()
    };
    assert_eq!(verdict(&whole).0, Pill::new("kept whole", Tone::Ok));
    // The two letters of the field take two of its five units: the value had
    // three, and its limit cut it there.
    let limited = FakeField {
        before: Some("ab"),
        keeps: |text| Some(format!("a{}b", text.chars().take(3).collect::<String>())),
        declared: Declared::from(|name| (name == "maxlength").then(|| "5".to_owned())),
        ..FakeField::keeping_all()
    };
    assert_eq!(
        verdict(&limited),
        (
            Pill::new("cut at its limit", Tone::Risk),
            "The field kept 3 of 9 UTF-16 units: its limit cut the value.".to_owned()
        )
    );
}

#[test]
fn a_field_that_is_never_read_says_so_and_holds_no_verdict() {
    let field = FakeField {
        kind: "password",
        keeps: |_| None,
        ..FakeField::keeping_all()
    };
    let session = press_on(&field, HotkeyAction::NextValue, Session::default());
    let last = session.last.expect("the value went out");
    assert_eq!(last.shown.target, "into a password field on a.example/form");
    let kept = last.shown.kept.expect("a band");
    assert_eq!(kept.pill, Pill::new("not read", Tone::Plain));
    assert!(kept.sentence.contains("never read"), "{}", kept.sentence);
}

#[test]
fn the_end_of_a_pack_is_said_before_it_starts_over_and_nothing_is_typed() {
    let session = Session {
        place: Some(Place {
            pack: "whitespace".to_owned(),
            version: "1.0".to_owned(),
            position: Position::Exhausted {
                total: total_of("whitespace"),
                warned: false,
            },
            made: None,
        }),
        ..Session::default()
    };
    let field = FakeField::keeping_all();
    let session = press_on(&field, HotkeyAction::NextValue, session);
    assert!(field.texts().is_empty());
    let total = total_of("whitespace");
    assert_eq!(
        session.said,
        [Said::plain(format!(
            "End of pack ({total}/{total}). Press again to start over."
        ))]
    );
    let _ = press_on(&field, HotkeyAction::NextValue, session);
    assert_eq!(field.texts(), ["Kowalski "]);
}

fn total_of(pack: &str) -> usize {
    held(
        &Settings {
            pack: Some(pack.to_owned()),
            way: Way::Replace,
            ..Settings::default()
        },
        Packs::read("").catalogue(),
        None,
        TODAY,
    )
    .and_then(|held| held.advance.counter())
    .map(|(_, total)| total)
    .expect("a built-in pack")
}

#[test]
fn walking_the_pack_needs_no_field() {
    let nowhere = FakeField::refusing(FieldRefusal::NotGranted);
    let session = press_on(&nowhere, HotkeyAction::SkipValue, Session::default());
    let session = press_on(&nowhere, HotkeyAction::SkipValue, session);
    assert!(session.said.is_empty(), "{:?}", session.said);
    let session = press_on(&nowhere, HotkeyAction::BackOneValue, session);
    let field = FakeField::keeping_all();
    let _ = press_on(&field, HotkeyAction::NextValue, session);
    assert_eq!(field.texts(), [" Kowalski"]);
    // Typing is what needs a page the extension may enter.
    let refused = press_on(&nowhere, HotkeyAction::NextValue, Session::default());
    assert_eq!(
        refused.said,
        [Said::plain(field_refusal(&FieldRefusal::NotGranted))]
    );
}

#[test]
fn the_way_of_each_value_reaches_the_field() {
    let field = FakeField::keeping_all();
    let session = press(
        &whitespace(Way::Insert),
        Session::default(),
        &Pressed {
            action: HotkeyAction::NextValue,
            field: &field,
            page: "",
            browser: "",
            packs: &Packs::read(""),
            today: TODAY,
        },
    );
    assert_eq!(field.typed.borrow()[0].1, Way::Insert);
    let last = session.last.expect("a value");
    assert!(
        !last
            .shown
            .pills
            .iter()
            .any(|pill| pill.text == "cleared first")
    );
    assert_eq!(last.shown.target, "into a text field");
}

#[test]
fn the_report_block_goes_to_the_clipboard_with_the_line_ends_of_the_browsers_system() {
    let sent = press_on(
        &FakeField::keeping_all(),
        HotkeyAction::NextValue,
        Session::default(),
    );
    let kept = report_to_copy(&sent).map(str::to_owned).unwrap_or_default();
    // The session keeps line feeds whatever the module was built for, so the
    // panel drawn by a test on Windows is the panel the browser draws.
    assert!(!kept.contains('\r'), "the session kept a CR:\n{kept:?}");
    let breaks = kept.lines().count().saturating_sub(1);
    assert!(breaks >= 9, "a block of {} lines:\n{kept}", breaks + 1);
    let written = sent.write();
    let windows = crate::report_to_copy(&written, "win").unwrap_or_default();
    assert_eq!(windows.matches("\r\n").count(), breaks, "CR LF on Windows");
    assert_eq!(
        windows.matches('\n').count(),
        breaks,
        "and no line feed alone"
    );
    for other in ["linux", "mac", "cros", ""] {
        let copied = crate::report_to_copy(&written, other).unwrap_or_default();
        assert!(!copied.contains('\r'), "a line feed alone on {other:?}");
        assert_eq!(
            copied.lines().collect::<Vec<_>>(),
            windows.lines().collect::<Vec<_>>()
        );
    }
    assert_eq!(
        crate::report_to_copy(&Session::default().write(), "win"),
        None
    );
}

#[test]
fn the_report_block_is_said_copied_or_absent_and_its_text_is_the_kept_one() {
    let nothing = press_on(
        &FakeField::keeping_all(),
        HotkeyAction::CopyReport,
        Session::default(),
    );
    assert_eq!(report_to_copy(&nothing), None);
    assert_eq!(
        nothing.said,
        [Said::plain(browser::said(&Message::NothingToReport))]
    );

    let field = FakeField::keeping_all();
    let sent = press_on(&field, HotkeyAction::NextValue, Session::default());
    let copied = press_on(&field, HotkeyAction::CopyReport, sent.clone());
    assert_eq!(
        report_to_copy(&copied),
        sent.last.as_ref().map(|last| last.report.as_str())
    );
    assert_eq!(
        copied.said,
        [Said::plain(
            "Report block for whitespace/trailing-space copied. Paste it into the ticket."
                .to_owned()
        )]
    );
    assert_eq!(position(&copied), position(&sent));
    let failed = report_failed(copied, "Document is not focused.");
    assert_eq!(
        failed.said,
        [Said::plain(
            "The report block was not copied: Document is not focused.".to_owned()
        )]
    );
}

#[test]
fn a_copy_that_finds_its_value_gone_names_it_and_moves_nothing() {
    let sent = press_on(
        &FakeField::keeping_all(),
        HotkeyAction::NextValue,
        Session::default(),
    );
    let gone = copy_gone(sent.clone(), "whitespace/trailing-space");
    assert_eq!(
        gone.said,
        [Said::plain(
            "whitespace/trailing-space is not in the pack in use any more, so nothing was \
             copied. Click Copy beside the value on screen now."
                .to_owned()
        )]
    );
    assert_eq!(position(&gone), position(&sent));
    assert_eq!(gone.last, sent.last);
}

#[test]
fn an_action_the_extension_does_not_carry_out_says_so() {
    let session = press_on(
        &FakeField::keeping_all(),
        HotkeyAction::MarkOk,
        Session::default(),
    );
    assert_eq!(
        session.said,
        [Said::plain(
            "\"Mark as working\" does nothing in the extension yet.".to_owned()
        )]
    );
}

#[test]
fn a_pack_this_extension_does_not_carry_gives_way_to_the_first() {
    let settings = Settings {
        pack: Some("no-such-pack".to_owned()),
        way: Way::Replace,
        ..Settings::default()
    };
    let none = Packs::read("");
    let held = held(&settings, none.catalogue(), None, TODAY).expect("the first pack");
    assert_eq!(held.gone, Some(("no-such-pack".to_owned(), false)));
    assert_eq!(
        Some(held.pack.as_str()),
        BUILT_IN_PACKS.first().map(|(id, _)| *id)
    );
}

/// The text of a copy of a folder `mine` holding the pack files `files`,
/// each by its identifier and its text.
fn copy_of(files: &[(&str, &str)]) -> String {
    let paths: Vec<String> = files
        .iter()
        .map(|(id, _)| format!("mine/{id}.toml"))
        .collect();
    let sizes: Vec<f64> = files.iter().map(|(_, text)| text.len() as f64).collect();
    let bytes: Vec<u8> = files.iter().flat_map(|(_, text)| text.bytes()).collect();
    let lengths: Vec<u32> = files
        .iter()
        .map(|(_, text)| u32::try_from(text.len()).expect("a short text"))
        .collect();
    crate::imported::copy(&paths, &sizes, &bytes, &lengths, TODAY)
        .expect("imported")
        .write()
}

#[test]
fn an_imported_pack_is_typed_and_one_that_does_not_load_is_said() {
    let (_, whitespace) = BUILT_IN_PACKS[0];
    let mine = whitespace.replacen(&format!("\"{}\"", BUILT_IN_PACKS[0].0), "\"mine\"", 1);
    assert_ne!(mine, whitespace, "the first pack names its id");
    let packs = Packs::read(&copy_of(&[("mine", &mine)]));
    let settings = Settings {
        pack: Some("mine".to_owned()),
        ..Settings::default()
    };
    let chosen = held(&settings, packs.catalogue(), None, TODAY).expect("a pack");
    assert_eq!(chosen.pack, "mine");
    assert_eq!(chosen.gone, None);

    // The same pack, broken: the first pack stands in, and the panel says
    // the pack is there and does not load.
    let broken = Packs::read(&copy_of(&[("mine", "[pack]\n")]));
    let chosen = held(&settings, broken.catalogue(), None, TODAY).expect("a pack");
    assert_eq!(chosen.gone, Some(("mine".to_owned(), true)));
    assert_eq!(chosen.pack, BUILT_IN_PACKS[0].0);

    // A broken copy of the first pack: it is the first pack, it does not
    // load, and the built-in one behind it is not taken (`D173`).
    let first = BUILT_IN_PACKS[0].0;
    let shadowed = Packs::read(&copy_of(&[(first, "[pack]\n")]));
    let chosen = held(&Settings::default(), shadowed.catalogue(), None, TODAY).expect("a pack");
    assert_eq!(chosen.gone, Some((first.to_owned(), true)));
    assert_eq!(chosen.pack, BUILT_IN_PACKS[1].0);
}
