//! The palette, rendered in every state it has, and the resting rule MEASURED.
//!
//! # Why this is its own binary
//!
//! `slint::platform::set_platform` may be called once per process, so a second
//! rendering test in `appearance.rs` would draw into the gallery's window. One
//! file, one process, one platform.
//!
//! # What this proves that reading the screen cannot
//!
//! D53 forbids `text-muted` in the resting state: at the resting alpha it holds
//! only 4.55:1 over a white window lying under the palette, and would need 0.96.
//! `tools/kontrast.py` checks the arithmetic of the dictionary. It cannot check
//! that the palette actually keeps those roles out of the resting state, because
//! that is a fact about the PIXELS.
//!
//! So this measures the pixels - document 13 section 10 and GUI rule 10, look at
//! the effect and never at whether the property is written down. And it carries
//! its own positive control: the same palette, shown, MUST contain muted pixels.
//! Without that, hiding every band or breaking the render would turn the rule
//! green, which is the exact failure this project has already measured twice.

#![allow(clippy::panic, clippy::expect_used)]

#[allow(dead_code)]
mod offscreen;

use std::cell::Cell;
use std::rc::Rc;

use nkb_adapters::i18n::{self, PaletteLabel};
use nkb_app::Message;
use nkb_core::hotkeys::HotkeyAction;
use nkb_core::report::{ControlKind, Target};
use nkb_gui::{Marker, Palette, SentValue};
use slint::platform::WindowEvent;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

const WIDTH: u32 = offscreen::PALETTE_WIDTH;
/// Taller than any state below draws. 460 until the next band (UX-GUI-001): the
/// palette with both value bands and the longest counters outgrew it, every edge
/// measured the buffer's floor instead of the palette's, and "the counters wrap"
/// failed on a palette that wrapped them fine. A buffer that clips is a check
/// that cannot see. 720 until `D120`, whose four shortcuts made the hint bar
/// four rows taller and the same thing happened again. 900 until the report
/// block (`D121`), which opened reaches the floor of that buffer.
const HEIGHT: u32 = 1100;

/// A report block of the length a shipped value gives (`D121`): ten lines, the
/// last of them long enough to wrap.
const REPORT: &str = "Value:    unicode-text/zero-width-spaces @ pack 1.0\nName:     Three zero-width spaces\nTyped:    ab\\u200B\\u200B\\u200Bcd\nShape:    zero-width x 3\nSize:     7 graphemes, 7 code points, 13 bytes\nBreaks:   Counters disagree.\nExpected: not given in the pack\nTarget:   notepad.exe, text field\nSession:  not recorded - this version does not save sessions\nTool:     Naughty Keyboard 0.1.0";

/// `text-muted`, the one role the resting state may not show. Written here
/// rather than read from the dictionary on purpose: two independent copies of a
/// value disagree loudly, whereas a test that reads the value it checks can
/// never fail. `typeface.rs` uses the same reasoning for the font family.
const TEXT_MUTED: (u8, u8, u8) = (0x7E, 0x87, 0x97);

/// `text-primary` from the dictionary, for the same reason as the role above.
const TEXT_PRIMARY: (u8, u8, u8) = (0xE6, 0xE9, 0xEF);

/// `text-secondary`, the role of the value band's empty state.
const TEXT_SECONDARY: (u8, u8, u8) = (0x9A, 0xA4, 0xB4);

/// `accent` and `risk` from the dictionary, copied for the same reason: the
/// clipboard-mode bar must wear the first and never the second (D71).
const ACCENT: (u8, u8, u8) = (0x7A, 0xA2, 0xF7);
const RISK: (u8, u8, u8) = (0xE0, 0xAF, 0x68);

/// Nothing but the substitution marker, so its own ink can be measured apart
/// from the rest of the value.
const MARKER_ONLY: &str = "\u{2423}\u{2423}\u{2423}\u{2423}";

/// A value from the shipped `cjk-mixed` and `emoji-in-name`, which the shipped
/// typeface does not carry - and the note the product writes for it, as
/// `i18n::not_guaranteed` composes it. The test's own copy, for the reason the
/// colours above are copies.
const NOT_GUARANTEED_PREVIEW: &str = "\u{540D}\u{524D} \u{30C6}\u{30B9}\u{30C8} \u{1F600}";
const NOT_GUARANTEED_NOTE: &str =
    "may not show in the palette's font: U+540D U+524D U+30C6 U+30B9 U+30C8 U+1F600";

/// The counters at the format's ceiling: a million code points, four bytes and
/// two UTF-16 units each - the longest line `i18n::counts` can compose from a
/// value the format accepts.
///
/// Composed by the product rather than written out: until 2026-09-24 this was a
/// literal, and the pattern changed under it (`D80`) - a copy of the text would
/// have kept testing a line the palette no longer shows.
fn longest_counts() -> String {
    nkb_adapters::i18n::counts(1_000_000, 1_000_000, 4_000_000, 2_000_000)
}

/// A reference at the identifier limits of `pack-format.md` 7: forty characters
/// of pack, forty-eight of value, and no space anywhere to break at.
const LONGEST_REFERENCE: &str = "abcdefghijklmnopqrstuvwxyzabcdefghijklmn/\
                                 abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuv";
/// Changes the value that went out last the way Rust hands it to the palette:
/// one struct (`SentValue`), read, changed and written back.
fn sent(palette: &Palette, change: impl FnOnce(&mut SentValue)) {
    let mut value = palette.get_sent_value();
    change(&mut value);
    palette.set_sent_value(value);
}

/// Specimen data. The value is the test's own, a sample to look at. The words
/// around it are the product's, from `nkb-adapters::i18n`, so the picture is
/// the palette of whichever language the run is in (`NKB_RENDER_LANGUAGE`).
fn fill(palette: &Palette) {
    let label = |label: PaletteLabel| SharedString::from(i18n::label(label));
    let bindings = nkb_adapters::default_bindings();
    palette.set_window_title("Naughty Keyboard".into());
    palette.set_pack("unicode-text".into());
    palette.set_counter("7 / 34".into());
    // What the counter counts (`UX-GUI-103`).
    palette.set_counter_word(label(PaletteLabel::CounterWord));
    palette.set_sent_value(SentValue {
        name: "Three zero-width spaces".into(),
        // Where it was typed, read at the press (UX8, D104).
        sent_to: i18n::sent_to(&Target {
            program: Some("chrome.exe".into()),
            field: ControlKind::TextField,
        })
        .into(),
        has_sent_to: true,
        reference: "unicode-text/zero-width-spaces".into(),
        counts: i18n::counts(7, 7, 13, 7).into(),
        // The preview and the shape, exactly as the sketch in `ux-spec.md` 2
        // draws them. The marker is U+2423, whose glyph is IN the shipped
        // typeface - measured from the file's `cmap`, so the marker cannot
        // itself render as the empty rectangle it exists to prevent.
        preview: "ab\u{2423}\u{2423}\u{2423}cd".into(),
        shape: "zero-width \u{D7} 3".into(),
        has_shape: true,
        // No elision for a seven-code-point value, and the render proves the
        // band does not draw an empty line for it. Latin letters and the
        // marker are all inside the typeface guarantee, so the specimen of the
        // sketch has no note - the note is measured on its own below, with a
        // value that earns one.
        ..SentValue::default()
    });
    palette.set_clipboard_mode_label(label(PaletteLabel::ClipboardMode));
    // The way out of clipboard mode on its bar (D99).
    palette.set_turn_off_label(label(PaletteLabel::TurnOff));
    // There IS a value, so the value band is gated by `compact` alone - which is
    // what the compact rule below is about, and what mutation M52 flips.
    palette.set_has_value(true);
    palette.set_last_sent_label(label(PaletteLabel::LastSent));
    // Open, so every line of the value band below is drawn and measured. The
    // folded band, the product's start (the owner's point 7), has its own
    // measurement further down.
    palette.set_last_sent_open(true);
    palette.set_copy_label(label(PaletteLabel::Copy));
    // The next value (UX-GUI-001): a different value from the one above, so the
    // picture shows both bands telling two values apart.
    palette.set_has_next(true);
    palette.set_next_has_value(true);
    palette.set_next_heading(
        i18n::next_value(8, 34, Some(bindings.chord(HotkeyAction::NextValue))).into(),
    );
    // The arrows that walk the pack (D120), each with the value it steps to
    // (the owner's point 1), and Back able to move - value 8 is not the first.
    palette.set_back(nkb_gui::ArrowWords {
        text: "7".into(),
        action: i18n::back_action(Some(7)).into(),
    });
    palette.set_skip(nkb_gui::ArrowWords {
        text: "9".into(),
        action: i18n::skip_action(Some(9)).into(),
    });
    palette.set_can_go_back(true);
    // What the shortcut that steps back types (the owner's point 6).
    // And what the shortcut that repeats types (the owner's point 1,
    // 2026-11-16).
    palette.set_key_lines(nkb_gui::KeyLines {
        previous: i18n::previous_types(6, bindings.chord(HotkeyAction::PreviousValue)).into(),
        repeat: i18n::repeat_types(7, bindings.chord(HotkeyAction::RepeatLast)).into(),
    });
    // The links in the header (the owner's points of 2026-10-14).
    nkb_gui::header_links::show(palette);
    palette.set_next_name("Trailing no-break space".into());
    palette.set_next_preview("Kowalski\u{2423}".into());
    // What it breaks, before it is typed (the owner's point 2, 2026-11-16): a
    // sentence of the median length of the shipped catalogue's, two lines.
    palette.set_next_breaks(
        "A no-break space at the end survives the trim of most forms, so the name is saved with it and no search finds it.".into(),
    );
    palette.set_next_markers(ModelRc::new(VecModel::from(vec![Marker {
        text: label(PaletteLabel::Offensive),
        risky: true,
    }])));

    palette.set_markers(ModelRc::new(VecModel::from(vec![
        Marker {
            text: label(PaletteLabel::Offensive),
            risky: true,
        },
        Marker {
            text: label(PaletteLabel::Cleared),
            risky: false,
        },
        Marker {
            text: i18n::warnings(2).into(),
            risky: true,
        },
    ])));

    palette.set_messages(ModelRc::new(VecModel::from(vec![SharedString::from(
        i18n::message(&Message::EndOfPack { total: 34 }, &bindings),
    )])));

    // The button in the pack band, both words (UX-GUI-004), and the link under
    // the hint bar, so the picture shows the palette as the product fills it.
    palette.set_collapse_label(label(PaletteLabel::Collapse));
    palette.set_expand_label(label(PaletteLabel::Expand));
    palette.set_shortcuts_links(words(&[i18n::label(PaletteLabel::ShortcutsLink)]));
    // The two switches under the hint bar (the owner's point 2): values typed,
    // the line cleared first.
    nkb_gui::live::label_switches(palette);
    palette.set_route_selected(0);
    palette.set_clearing_selected(0);

    // Every action the build carries out (UX-GUI-007), from `live::legend` for
    // the default table: the rows the palette really shows, rather than a copy
    // of them that fell behind when `D120` added four.
    nkb_gui::live::show_legend(
        palette,
        nkb_gui::live::legend(&nkb_adapters::default_bindings()),
    );
}

/// Words as the view's model of them.
fn words(list: &[&str]) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(
        list.iter()
            .map(|word| SharedString::from(*word))
            .collect::<Vec<_>>(),
    ))
}

fn render(
    window: &std::rc::Rc<slint::platform::software_renderer::MinimalSoftwareWindow>,
) -> Vec<offscreen::Pixel> {
    offscreen::draw(window, WIDTH, HEIGHT)
}

/// The last row the palette draws anything on. The buffer is taller than the
/// palette and keeps its initial value below it, so this is where the window
/// ends - `offscreen::save_cropped` finds the same edge for the picture.
fn bottom_edge(buffer: &[offscreen::Pixel]) -> usize {
    let empty = offscreen::Pixel::default();
    buffer
        .chunks(WIDTH as usize)
        .rposition(|row| row.iter().any(|pixel| *pixel != empty))
        .unwrap_or(0)
}

/// The last row the palette's SURFACE covers, read in the right margin, where
/// no text ever stands.
fn surface_edge(buffer: &[offscreen::Pixel]) -> usize {
    let empty = offscreen::Pixel::default();
    let column = (WIDTH - SURFACE_PROBE_INSET) as usize;
    buffer
        .chunks(WIDTH as usize)
        .rposition(|row| row[column] != empty)
        .unwrap_or(0)
}

/// How far in from the right edge the surface is read: inside the gutter, so
/// no text and no control reaches it.
const SURFACE_PROBE_INSET: u32 = 6;

/// The tallest run of rows down to the surface's edge on which nothing is
/// drawn between the gutters: no text, no control, one colour across. A window
/// taller than its content (`D110`) keeps its room as such a run, wherever the
/// layout puts it.
fn tallest_blank_run(buffer: &[offscreen::Pixel]) -> usize {
    let inset = SURFACE_PROBE_INSET as usize;
    let (mut tallest, mut run) = (0, 0);
    for row in buffer.chunks(WIDTH as usize).take(surface_edge(buffer) + 1) {
        let inner = &row[inset..WIDTH as usize - inset];
        run = if inner.iter().all(|pixel| *pixel == inner[0]) {
            run + 1
        } else {
            0
        };
        tallest = tallest.max(run);
    }
    tallest
}

/// The tallest blank run the compact palette may have: a band of one row of
/// text and a button, as `PACK_BAND` in `palette_collapse.rs`. Measured
/// 2026-11-17: 25 rows, the gaps between its rows.
const COMPACT_BLANK_LIMIT: usize = 48;

/// Saves the compact palette's picture and checks that the window is as tall
/// as what it shows. The shortest state is where a floor under the window
/// shows first: the expanded palette is taller than any floor one might pick,
/// the compact one is a header and a status line (`D110`).
fn saved_compact(resting: &[offscreen::Pixel]) -> std::path::PathBuf {
    let path = offscreen::save_cropped(resting, WIDTH, HEIGHT, "palette-resting.png");
    let blank = tallest_blank_run(resting);
    assert!(
        blank < COMPACT_BLANK_LIMIT,
        "the compact palette has {blank} blank rows in a row, so the window is taller than \
         what it shows - the floor D110 removed. Look at {}",
        path.display()
    );
    path
}

/// `surface` and `surface-raised`: the content's ground, and the ground of the
/// header, the footer and the status line - copied, for the reason the colours
/// above are copies.
const SURFACE: (u8, u8, u8) = (0x14, 0x16, 0x1A);
const RAISED: (u8, u8, u8) = (0x1C, 0x1F, 0x26);

/// The first row of the footer: the first raised row down the probe column
/// AFTER the content's own ground has been reached - the header above the
/// content is raised too.
///
/// The landmark for "nothing above the footer moved" (`D110`): every band the
/// tester clicks in stands above it, so if any of them changed height, or a
/// band appeared above them, this row moves. The status line is below it and
/// may come and go freely.
fn footer_top(buffer: &[offscreen::Pixel]) -> Option<usize> {
    let pixel = |rgb: (u8, u8, u8)| offscreen::Pixel {
        r: rgb.0,
        g: rgb.1,
        b: rgb.2,
    };
    let column = (WIDTH - SURFACE_PROBE_INSET) as usize;
    let mut in_content = false;
    for (y, row) in buffer.chunks(WIDTH as usize).enumerate() {
        if row[column] == pixel(SURFACE) {
            in_content = true;
        } else if in_content && row[column] == pixel(RAISED) {
            return Some(y);
        }
    }
    None
}

/// Fails when anything is drawn below the palette's own surface.
///
/// 🔴 The failure this exists for, measured 2026-09-23 on Slint 1.18.1: a band
/// behind an `if` whose text wrapped reported one line per wrapped text, the
/// palette sized itself from that, and everything after the wrap was drawn
/// below the surface - on a live window, cut off. `bottom_edge` alone cannot see
/// it: spilled text still moves the bottom edge. The surface is what stops short.
fn assert_nothing_escapes_the_surface(buffer: &[offscreen::Pixel], state: &str, picture: &str) {
    let drawn = bottom_edge(buffer);
    let surface = surface_edge(buffer);
    assert!(
        drawn <= surface,
        "{state}: the palette draws down to row {drawn} but its surface ends at row \
         {surface}, so the bottom of the palette spills out of it. Look at {picture}"
    );
}

#[test]
fn the_palette_renders_every_state_and_keeps_muted_text_out_of_the_resting_one() {
    let window = offscreen::start(WIDTH, HEIGHT);
    let palette = Palette::new().expect("the palette must build");
    fill(&palette);
    palette.show().expect("the palette must show");

    // ---- resting: the state the rule is about ------------------------------
    // In clipboard mode as well, because that is the WORST resting case: the
    // standing bar is the only extra thing the dimmed palette ever shows, so if
    // any role in it were muted this is where it would appear - its Turn off
    // button included (D99), which stands in both states.
    palette.set_compact(true);
    palette.set_clipboard_mode(true);
    palette.set_clipboard_mode_on(true);
    let resting = render(&window);
    let resting_again = render(&window);
    assert!(
        resting == resting_again,
        "two renders of an unchanged palette differ, so comparing appearance between \
         runs is impossible and the loop this test supports does not work"
    );
    let resting_path = saved_compact(&resting);

    // ---- showing: the positive control, and the rest of the window ---------
    palette.set_compact(false);
    palette.set_clipboard_mode(false);
    palette.set_clipboard_mode_on(false);
    let showing = render(&window);
    let showing_path = offscreen::save_cropped(&showing, WIDTH, HEIGHT, "palette-showing.png");

    // ---- the preview really draws, measured rather than assumed ------------
    // 🔴 Zasada GUI 10: a property written into a view can be silently ignored by
    // the toolkit and looks identical to a working one. So the check is a
    // DIFFERENCE between two renders: blanking the preview and the shape must
    // take ink away. Measuring the presence of `text-primary` alone would not
    // work - the value's name is that colour too, so the count would stay
    // non-zero with the preview gone.
    let with_preview = offscreen::count_exactly(&showing, TEXT_PRIMARY);
    sent(&palette, |v| v.preview = "".into());
    sent(&palette, |v| v.shape = "".into());
    sent(&palette, |v| v.has_shape = false);
    let without_preview = offscreen::count_exactly(&render(&window), TEXT_PRIMARY);
    assert!(
        with_preview > without_preview,
        "blanking the preview and the shape changed nothing on screen ({with_preview} vs \
         {without_preview} pixels of text-primary), so the value band is not drawing them"
    );
    // The marker is the point: U+2423 must leave ink of its own, or the preview
    // shows a value with a hole where the invisible character was.
    sent(&palette, |v| v.preview = MARKER_ONLY.into());
    let marker_only = offscreen::count_exactly(&render(&window), TEXT_PRIMARY);
    assert!(
        marker_only > without_preview,
        "the substitution marker left no ink, so it has no glyph in the shipped \
         typeface and the preview would show nothing where an invisible character sits"
    );
    // ---- the typeface note draws, measured rather than assumed ------------
    // `D66`: a value with characters the shipped typeface does not carry gets a
    // note under the preview. It is a muted line, so switching it on must ADD
    // muted ink - the same difference-of-two-renders shape as above, because a
    // line that the view silently drops looks exactly like a line never asked for.
    sent(&palette, |v| v.preview = NOT_GUARANTEED_PREVIEW.into());
    sent(&palette, |v| v.not_guaranteed = NOT_GUARANTEED_NOTE.into());
    sent(&palette, |v| v.has_not_guaranteed = false);
    let muted_without_note = offscreen::count_exactly(&render(&window), TEXT_MUTED);
    sent(&palette, |v| v.has_not_guaranteed = true);
    let with_note = render(&window);
    let muted_with_note = offscreen::count_exactly(&with_note, TEXT_MUTED);
    let note_path =
        offscreen::save_cropped(&with_note, WIDTH, HEIGHT, "palette-not-guaranteed.png");
    // The note wraps onto a second line, which is exactly the case that used to
    // push the hint bar out of the palette.
    assert_nothing_escapes_the_surface(
        &with_note,
        "with the typeface note",
        &note_path.display().to_string(),
    );
    assert!(
        muted_with_note > muted_without_note,
        "switching the typeface note on added no muted ink ({muted_without_note} vs \
         {muted_with_note}), so the palette does not draw it. Look at {}",
        note_path.display()
    );

    // ---- long lines wrap rather than run off the window -------------------
    // Measured 2026-09-23 on the shipped `len-100000`: the counters ran past the
    // right edge and were cut mid-word. The specimen above uses small numbers and
    // never tried. A line that wraps pushes the palette's bottom edge down, and a
    // line that is cut leaves it where it was - so the edge is the measurement.
    fill(&palette);
    palette.set_compact(false);
    // One line, so the longest counters have a line to add: at the scale's
    // smallest step (12 px since 2026-10-07) the specimen's own counters
    // already take two.
    sent(&palette, |v| v.counts = "graphemes: 7".into());
    let edge_short = bottom_edge(&render(&window));
    sent(&palette, |v| v.counts = longest_counts().into());
    let edge_counts = bottom_edge(&render(&window));
    sent(&palette, |v| v.reference = LONGEST_REFERENCE.into());
    let long_lines = render(&window);
    let edge_reference = bottom_edge(&long_lines);
    let long_path = offscreen::save_cropped(&long_lines, WIDTH, HEIGHT, "palette-long-lines.png");
    assert_nothing_escapes_the_surface(
        &long_lines,
        "with the longest counters and reference",
        &long_path.display().to_string(),
    );
    assert!(
        edge_counts > edge_short,
        "the longest counters did not move the palette's bottom edge ({edge_short} -> \
         {edge_counts}), so they are cut off rather than wrapped. Look at {}",
        long_path.display()
    );
    assert!(
        edge_reference > edge_counts,
        "the longest reference did not move the palette's bottom edge ({edge_counts} -> \
         {edge_reference}), so it is cut off rather than wrapped. Look at {}",
        long_path.display()
    );

    // ---- the next value: drawn, one line per field, gone while a send runs --
    // UX-GUI-001. Before the floor of the section below exists, because a held
    // height would hide the first measurement. Each a difference of two renders
    // or of two edges, never the presence of a colour (GUI rule 10).
    fill(&palette);
    palette.set_compact(false);
    palette.set_has_next(false);
    let edge_without_next = bottom_edge(&render(&window));
    palette.set_has_next(true);
    let with_next = render(&window);
    let edge_with_next = bottom_edge(&with_next);
    let next_path = offscreen::save_cropped(&with_next, WIDTH, HEIGHT, "palette-next.png");
    assert_nothing_escapes_the_surface(
        &with_next,
        "with the next value",
        &next_path.display().to_string(),
    );
    assert!(
        edge_with_next > edge_without_next,
        "switching the next band on added no height ({edge_without_next} -> {edge_with_next}), \
         so the palette does not draw it. Look at {}",
        next_path.display()
    );
    // ELIDED, not wrapped: the band changes with every press, and a band that
    // grew with the value would move everything below it (D83).
    palette.set_next_preview("\u{2423}x".repeat(150).into());
    palette.set_next_name(
        "A name long enough to need two lines in a palette this wide, \
                           and then some more words after that"
            .into(),
    );
    let long_next = render(&window);
    let long_next_path =
        offscreen::save_cropped(&long_next, WIDTH, HEIGHT, "palette-next-long.png");
    assert_eq!(
        bottom_edge(&long_next),
        edge_with_next,
        "a long next value moved the palette's bottom edge, so the band wraps rather than \
         elides and the window grows and shrinks with every press. Look at {}",
        long_next_path.display()
    );
    // While a send runs, which value comes next depends on how the one in
    // flight ends - so the band FADES in place (`D110`) rather than going away
    // and moving every band below it. Faded, its name and preview are no
    // longer exactly `text-primary`.
    fill(&palette);
    palette.set_compact(false);
    let primary_idle = offscreen::count_exactly(&render(&window), TEXT_PRIMARY);
    palette.set_sending_label("Typing".into());
    palette.set_sending_counter("1784 / 65535".into());
    palette.set_sending_hint("Press Esc to stop.".into());
    palette.set_sending(true);
    let primary_sending = offscreen::count_exactly(&render(&window), TEXT_PRIMARY);
    assert!(
        primary_sending < primary_idle,
        "the next band kept its full ink while a send was running ({primary_idle} vs \
         {primary_sending}), so it promises a value the press in flight has not settled yet"
    );
    palette.set_sending(false);
    fill(&palette);

    // ---- nothing above the footer moves, and the window follows (D110) ----
    // The owner's points 1 and 2 (2026-10-07). A click on "Clipboard" put the
    // standing bar and a three-line sentence ABOVE the switch, a click on
    // "Change shortcuts" a sentence above the link, and both jumped away from
    // under the pointer. The room a sentence left stayed empty at the bottom,
    // and grew with every sentence. Each change below is one that used to move
    // a band: the footer's first row must stay where it is, and once the
    // sentence goes the window must be exactly as tall as before.
    fill(&palette);
    palette.set_compact(false);
    // Folded, as every run starts (point 7): opened, the band is the tester's
    // own to grow and shrink with each value.
    palette.set_last_sent_open(false);
    palette.set_messages(ModelRc::new(VecModel::from(Vec::<SharedString>::new())));
    let quiet = render(&window);
    let footer_quiet = footer_top(&quiet).expect("the expanded palette must draw a footer");
    let edge_quiet = surface_edge(&quiet);
    let stays = |what: &str, buffer: &[offscreen::Pixel], picture: &str| {
        assert_eq!(
            footer_top(buffer),
            Some(footer_quiet),
            "{what} moved the bands above the footer - the switches, the link and the values \
             jump under the tester's eyes. Look at {picture}"
        );
    };
    // "Clipboard": the mode on, and the sentence it says.
    palette.set_clipboard_mode(true);
    palette.set_clipboard_mode_on(true);
    palette.set_route_selected(1);
    palette.set_messages(ModelRc::new(VecModel::from(vec![SharedString::from(
        "Clipboard mode: each value goes to your clipboard, replacing what you had copied. \
         Press your paste shortcut to insert each one.",
    )])));
    let clicked = render(&window);
    let clicked_path =
        offscreen::save_cropped(&clicked, WIDTH, HEIGHT, "palette-clipboard-clicked.png");
    stays(
        "a click on Clipboard",
        &clicked,
        &clicked_path.display().to_string(),
    );
    assert!(
        surface_edge(&clicked) > edge_quiet,
        "the sentence a click on Clipboard says moved no edge, so it is not drawn. Look at {}",
        clicked_path.display()
    );
    // The switch says the mode, so the standing bar is not said again below:
    // the same sentence with the mode off draws the same height.
    let edge_clicked = surface_edge(&clicked);
    palette.set_clipboard_mode(false);
    palette.set_clipboard_mode_on(false);
    assert_eq!(
        surface_edge(&render(&window)),
        edge_clicked,
        "the expanded palette in the tester's own clipboard mode draws a standing bar \
         under the switch that already says it. Look at {}",
        clicked_path.display()
    );
    // "Keyboard", and the sentence goes: the window is as tall as before.
    palette.set_route_selected(0);
    palette.set_messages(ModelRc::new(VecModel::from(Vec::<SharedString>::new())));
    let after = render(&window);
    let after_path = offscreen::save_cropped(&after, WIDTH, HEIGHT, "palette-height-follows.png");
    assert_eq!(
        surface_edge(&after),
        edge_quiet,
        "the room the sentence left stayed under the content - the floor D110 removed. Look \
         at {}",
        after_path.display()
    );
    // "Change shortcuts": the sentence about the pause, then none.
    palette.set_messages(ModelRc::new(VecModel::from(vec![SharedString::from(
        "Shortcuts are paused while the Shortcuts window is open.",
    )])));
    let paused = render(&window);
    let paused_path = offscreen::save_cropped(&paused, WIDTH, HEIGHT, "palette-paused.png");
    stays(
        "the sentence about the pause",
        &paused,
        &paused_path.display().to_string(),
    );
    palette.set_messages(ModelRc::new(VecModel::from(Vec::<SharedString>::new())));
    assert_eq!(
        surface_edge(&render(&window)),
        edge_quiet,
        "closing the shortcuts window left the room of its sentence behind. Look at {}",
        paused_path.display()
    );
    // Before the first value: the folded row stands, faded, and the first
    // press fills it rather than putting a band in.
    palette.set_has_value(false);
    let before_first = render(&window);
    let before_path =
        offscreen::save_cropped(&before_first, WIDTH, HEIGHT, "palette-before-first.png");
    stays(
        "the first value",
        &before_first,
        &before_path.display().to_string(),
    );
    palette.set_has_value(true);
    // The end of a pack: the next band keeps its lines.
    palette.set_next_has_value(false);
    let end = render(&window);
    let end_path = offscreen::save_cropped(&end, WIDTH, HEIGHT, "palette-next-end.png");
    stays("the end of the pack", &end, &end_path.display().to_string());
    palette.set_next_has_value(true);
    // A send in progress: its band is in the status line, below the footer.
    palette.set_sending_label("Typing".into());
    palette.set_sending_counter("1784 / 65535".into());
    palette.set_sending_hint("Press Esc to stop.".into());
    palette.set_sending(true);
    let in_flight = render(&window);
    stays("a send in progress", &in_flight, "palette-sending.png");
    palette.set_sending(false);
    fill(&palette);

    // ---- the last value sent, folded: how the palette starts (point 7) ----
    // A difference of two renders, like everything above. Folded, the band is
    // its heading row and nothing more: the bottom edge moves up, and the
    // preview's ink - `text-primary` at preview size, which the folded row
    // never draws - is gone. Through the product's own switch.
    fill(&palette);
    palette.set_compact(false);
    let open = render(&window);
    let edge_open = surface_edge(&open);
    nkb_gui::live::set_last_sent_open(&palette, false);
    render(&window);
    let folded = render(&window);
    let folded_path =
        offscreen::save_cropped(&folded, WIDTH, HEIGHT, "palette-last-sent-folded.png");
    assert_nothing_escapes_the_surface(
        &folded,
        "with the last value folded",
        &folded_path.display().to_string(),
    );
    assert!(
        surface_edge(&folded) + 60 < edge_open,
        "folding the last value did not make the palette shorter by the band's lines ({} vs \
         {edge_open}), so the fold draws the whole value anyway. Look at {}",
        surface_edge(&folded),
        folded_path.display()
    );
    sent(&palette, |v| v.preview = "".into());
    assert!(
        render(&window) == folded,
        "blanking the preview changed the folded palette, so the folded band still draws the \
         value. Look at {}",
        folded_path.display()
    );
    nkb_gui::live::set_last_sent_open(&palette, true);

    // Put the specimen back, so the renders saved below are the ones the gallery
    // and the calibration tool compare against.
    fill(&palette);
    palette.set_compact(false);

    // ---- clipboard mode: the standing bar wears the accent, never risk -----
    // D71. Measured as a DIFFERENCE of two renders, like the preview above:
    // switching the mode on must ADD accent ink and must add NO risk ink. A bar
    // in the risk colour - the colour `offensive` wears - would tell the tester
    // without a word that the mode is a failure, which `ux-spec.md` 8 forbids.
    // In this mode the field is not cleared, so the value carries the marker
    // that it went to the clipboard instead of `cleared first`.
    palette.set_markers(ModelRc::new(VecModel::from(vec![
        Marker {
            text: "offensive".into(),
            risky: true,
        },
        Marker {
            text: "on the clipboard".into(),
            risky: false,
        },
    ])));
    let direct = render(&window);
    palette.set_clipboard_mode(true);
    let clipboard = render(&window);
    let clipboard_path =
        offscreen::save_cropped(&clipboard, WIDTH, HEIGHT, "palette-clipboard-mode.png");
    assert_nothing_escapes_the_surface(
        &clipboard,
        "in clipboard mode",
        &clipboard_path.display().to_string(),
    );
    let accent_gained = offscreen::count_exactly(&clipboard, ACCENT)
        .saturating_sub(offscreen::count_exactly(&direct, ACCENT));
    assert!(
        accent_gained > 0,
        "switching clipboard mode on added no accent ink, so the standing bar is not drawn \
         in the accent. Look at {}",
        clipboard_path.display()
    );
    assert_eq!(
        offscreen::count_exactly(&clipboard, RISK),
        offscreen::count_exactly(&direct, RISK),
        "switching clipboard mode on changed the amount of risk ink, so the standing bar \
         wears the colour of `offensive` - `ux-spec.md` 8 says the mode is not a failure. \
         Look at {}",
        clipboard_path.display()
    );

    // ---- a send in progress: the band draws, in both states (OBS-160) -------
    // Measured as a difference of two renders: switching the band on must ADD
    // accent ink - the counter and the filled part of the bar - and a bar that
    // grows with the share must add more at a larger share. Compact, the band
    // stays, and the resting rule (D53) holds for it as for everything else.
    palette.set_clipboard_mode(false);
    palette.set_sending_label("Typing".into());
    palette.set_sending_counter("1784 / 65535".into());
    palette.set_sending_hint("Press Esc to stop.".into());
    palette.set_sending_fraction(0.25);
    palette.set_sending(true);
    let sending = render(&window);
    let sending_path = offscreen::save_cropped(&sending, WIDTH, HEIGHT, "palette-sending.png");
    assert_nothing_escapes_the_surface(
        &sending,
        "while a value is being typed",
        &sending_path.display().to_string(),
    );
    // The bar follows the share. Counted in the compact palette, where the
    // status line is the only band besides the header: expanded, the
    // switches wear the accent on the way in effect and fade while a value
    // goes, so a count over the whole window would add the bar's accent and
    // take the switches' away at once - measured, 2444 at rest against 407
    // sending, the first run after the switches came in (2026-10-07).
    palette.set_compact(true);
    palette.set_sending_fraction(0.25);
    let accent_quarter = offscreen::count_exactly(&render(&window), ACCENT);
    palette.set_sending_fraction(0.75);
    let accent_three_quarters = offscreen::count_exactly(&render(&window), ACCENT);
    assert!(
        accent_three_quarters > accent_quarter,
        "three quarters of the bar drew no more accent than one quarter ({accent_quarter} vs \
         {accent_three_quarters}), so the bar does not follow the share. Look at {}",
        sending_path.display()
    );
    palette.set_sending_fraction(0.25);
    // A difference of two renders again, and for a measured reason: the pack
    // band's counter wears the accent too, so "some accent in the compact
    // palette" held with the band hidden - mutation M392 passed against it.
    // And with no line in the message band, for the rest of the test: a line
    // keeps the status band up whatever the send does, so with "End of pack"
    // standing there M392 passed again (2026-10-29).
    palette.set_messages(ModelRc::new(VecModel::from(Vec::<SharedString>::new())));
    palette.set_sending(false);
    let accent_compact_idle = offscreen::count_exactly(&render(&window), ACCENT);
    palette.set_sending(true);
    let sending_compact = render(&window);
    let sending_compact_path = offscreen::save_cropped(
        &sending_compact,
        WIDTH,
        HEIGHT,
        "palette-sending-compact.png",
    );
    assert!(
        offscreen::count_exactly(&sending_compact, ACCENT) > accent_compact_idle,
        "the compact palette hides the send band, so a tester who made it small is not told \
         that a send runs or how to stop it. Look at {}",
        sending_compact_path.display()
    );
    assert_eq!(
        offscreen::count_exactly(&sending_compact, TEXT_MUTED),
        0,
        "the compact palette with a send in progress shows `text-muted` - D53 keeps that \
         role out of the resting state. Look at {}",
        sending_compact_path.display()
    );
    palette.set_compact(false);
    palette.set_sending(false);

    // ---- before the first value: the empty state draws (D83) ---------------
    // GUI rule 3: the value band has an empty state and it is on screen from
    // the first frame. Measured as a difference of two renders, like everything
    // above: the sentence must ADD ink in its own role, `text-secondary`.
    palette.set_clipboard_mode(false);
    palette.set_has_value(false);
    palette.set_no_value("".into());
    let secondary_without = offscreen::count_exactly(&render(&window), TEXT_SECONDARY);
    palette.set_no_value(
        "Nothing sent yet. Put the cursor in any field and press Alt+Shift+N.".into(),
    );
    let empty_state = render(&window);
    let empty_path = offscreen::save_cropped(&empty_state, WIDTH, HEIGHT, "palette-empty.png");
    assert_nothing_escapes_the_surface(
        &empty_state,
        "before the first value",
        &empty_path.display().to_string(),
    );
    assert!(
        offscreen::count_exactly(&empty_state, TEXT_SECONDARY) > secondary_without,
        "the empty-state sentence left no ink, so the value band shows nothing before the \
         first value. Look at {}",
        empty_path.display()
    );
    fill(&palette);
    palette.set_compact(false);

    // ---- anti-vacuity ------------------------------------------------------
    // An empty buffer compares equal to itself and holds no muted pixel either,
    // so without this every assertion below would pass on a palette that drew
    // nothing at all.
    let background = resting[0];
    let ink = resting.iter().filter(|p| **p != background).count();
    assert!(
        ink > (WIDTH * HEIGHT) as usize / 100,
        "only {ink} of {} pixels differ from the corner colour - the resting palette drew \
         (almost) nothing",
        WIDTH * HEIGHT
    );

    // ---- the positive control for the rule itself --------------------------
    let muted_when_showing = offscreen::count_exactly(&showing, TEXT_MUTED);
    assert!(
        muted_when_showing > 0,
        "the shown palette holds no pixel of `text-muted` at all, so the resting check \
         below cannot distinguish a palette that obeys D53 from one that simply has no \
         muted role anywhere - see this file's header"
    );

    // ---- the rule ----------------------------------------------------------
    let muted_when_resting = offscreen::count_exactly(&resting, TEXT_MUTED);
    assert_eq!(
        muted_when_resting,
        0,
        "the resting palette shows {muted_when_resting} pixels of `text-muted`. At the \
         resting alpha that role holds 4.55:1 over a white window under the palette and \
         needs 0.96 - D53 keeps it out of this state entirely. Look at {}",
        resting_path.display()
    );

    // ---- the states have to differ from each other -------------------------
    // Three properties that change nothing would render three identical
    // pictures, and every assertion above would still hold.
    assert!(
        resting != showing,
        "compact and expanded rendered identically, so `compact` gates nothing"
    );
    assert!(
        direct != clipboard,
        "the standing bar changed no pixel, so `clipboard-mode` gates nothing"
    );

    println!(
        "palette rendered to {}, {}, {}",
        resting_path.display(),
        showing_path.display(),
        clipboard_path.display()
    );
}

/// The report block (`D121`, the owner's point 8), folded and then opened.
/// Folded it adds its heading row and no text. Opened, every line of the
/// block, and the palette grows to hold it - nothing below its surface. Each
/// a difference of two edges, never the presence of a colour (GUI rule 10).
/// A half of a pair (`OBS-181`): the pill stands beside the name and the band
/// keeps its height. The longest name of a paired value in the catalogue, the
/// words from `i18n` rather than a copy of them, and two pills, which a value
/// standing in two pairs earns - the most this line ever has to hold beside the
/// Copy button. A test of its own: the one above is at the length ceiling of
/// `D113`, and this needs nothing of its states.
#[test]
fn a_half_of_a_pair_stands_beside_the_name_and_the_band_keeps_its_height() {
    let window = offscreen::start(WIDTH, HEIGHT);
    let palette = Palette::new().expect("the palette must build");
    fill(&palette);
    palette.set_compact(false);
    palette.show().expect("the palette must show");
    let edge_with_next = bottom_edge(&render(&window));

    palette.set_next_name("Name with a non-breaking space".into());
    palette.set_next_preview("Jan\u{2423}Kowalski".into());
    let half = |half| Marker {
        text: nkb_adapters::i18n::pair_half(half).into(),
        risky: false,
    };
    palette.set_next_markers(ModelRc::new(VecModel::from(vec![
        half(nkb_core::PairHalf::Second),
        half(nkb_core::PairHalf::First),
    ])));
    let pair = render(&window);
    let pair_path = offscreen::save_cropped(&pair, WIDTH, HEIGHT, "palette-next-pair.png");
    assert_nothing_escapes_the_surface(
        &pair,
        "with a half of a pair",
        &pair_path.display().to_string(),
    );
    assert_eq!(
        bottom_edge(&pair),
        edge_with_next,
        "two pills beside the name moved the palette's bottom edge, so the line wraps \
         rather than letting the name give way. Look at {}",
        pair_path.display()
    );
}

#[test]
fn the_report_block_folds_and_opens_inside_the_palette() {
    let window = offscreen::start(WIDTH, HEIGHT);
    let palette = Palette::new().expect("the palette must build");
    fill(&palette);
    palette.set_compact(false);
    palette.show().expect("the palette must show");
    palette.set_report_label("Report block".into());
    palette.set_copied_label("Copied".into());
    palette.set_report(REPORT.into());
    palette.set_has_report(false);
    let edge_without_report = bottom_edge(&render(&window));
    palette.set_has_report(true);
    palette.set_report_open(false);
    let edge_folded = bottom_edge(&render(&window));
    palette.set_report_open(true);
    let opened = render(&window);
    let edge_opened = bottom_edge(&opened);
    let report_path = offscreen::save_cropped(&opened, WIDTH, HEIGHT, "palette-report.png");
    assert_nothing_escapes_the_surface(
        &opened,
        "with the report block open",
        &report_path.display().to_string(),
    );
    assert!(
        edge_folded > edge_without_report,
        "the folded report block added no row ({edge_without_report} -> {edge_folded}). Look at {}",
        report_path.display()
    );
    assert!(
        edge_opened > edge_folded + 100,
        "the opened report block did not draw its ten lines ({edge_folded} -> {edge_opened}). Look at {}",
        report_path.display()
    );
}

/// The owner's point 5 (2026-11-16): a text the band cut short shows its whole
/// in a tip while the pointer rests on it - the name of the next value and
/// what it breaks alike - and a text that fits shows none. Measured on the
/// render, through the toolkit's own pointer and timers: a tip written in the
/// view and never drawn looks exactly like one that works (GUI rule 10).
#[test]
fn a_text_cut_short_shows_its_whole_on_hover_and_one_that_fits_does_not() {
    let window = offscreen::start(WIDTH, HEIGHT);
    let palette = Palette::new().expect("the palette must build");
    fill(&palette);
    palette.show().expect("the palette must show");
    let away = slint::LogicalPosition::new(WIDTH as f32 - 2.0, HEIGHT as f32 - 2.0);
    let rest_on = |at: slint::LogicalPosition| {
        offscreen::point(palette.window(), away);
        let before = render(&window);
        offscreen::point(palette.window(), at);
        // Slint's tip waits half a second after the pointer stops.
        std::thread::sleep(std::time::Duration::from_millis(700));
        slint::platform::update_timers_and_animations();
        let after = render(&window);
        offscreen::point(palette.window(), away);
        (before, after)
    };
    // Where a text of the band is drawn: the ink it takes away when emptied.
    let ink_of = |empty: &dyn Fn()| {
        let full = render(&window);
        empty();
        let without = render(&window);
        fill(&palette);
        offscreen::added(&full, &without, WIDTH, HEIGHT).expect("the text is not drawn")
    };

    let long_name =
        "A name long enough to be cut short in a palette this wide, and then some more words";
    let long_breaks = "Four characters that String.length in JavaScript, .NET and Java counts as eight, \
        because each takes two UTF-16 units, while Python, PostgreSQL and NIST SP 800-63B count \
        four. A page and a server written in different languages disagree about the minimum length.";
    // What a value breaks reads from its first line when it is cut: a long
    // sentence starts where its own first words alone do. Centred, as the
    // role draws text, the long one lost its first line instead of its last.
    let first_line_top = |sentence: &str| {
        fill(&palette);
        palette.set_next_breaks(sentence.into());
        let full = render(&window);
        palette.set_next_breaks("".into());
        let without = render(&window);
        offscreen::added(&full, &without, WIDTH, HEIGHT)
            .expect("what the value breaks is not drawn")
            .top
    };
    assert_eq!(
        first_line_top(long_breaks),
        first_line_top("Four characters"),
        "a sentence cut short does not start from its first line"
    );

    // The text, how to set it, how to empty it, and whether the band cuts it.
    type Case<'a> = (&'a str, &'a dyn Fn(&str), &'a dyn Fn(), bool);
    let cases: [Case<'_>; 3] = [
        (
            long_name,
            &|text: &str| palette.set_next_name(text.into()),
            &|| palette.set_next_name("".into()),
            true,
        ),
        (
            long_breaks,
            &|text: &str| palette.set_next_breaks(text.into()),
            &|| palette.set_next_breaks("".into()),
            true,
        ),
        (
            "Trailing no-break space",
            &|text: &str| palette.set_next_name(text.into()),
            &|| palette.set_next_name("".into()),
            false,
        ),
    ];
    for (case, (text, set, empty, cut)) in cases.into_iter().enumerate() {
        fill(&palette);
        set(text);
        let text_ink = ink_of(&|| {
            set(text);
            empty();
        });
        set(text);
        let (before, after) = rest_on(text_ink.centre());
        let path =
            offscreen::save_cropped(&after, WIDTH, HEIGHT, &format!("palette-tip-{case}.png"));
        let tip = offscreen::added(&after, &before, WIDTH, HEIGHT);
        if !cut {
            assert!(
                tip.is_none(),
                "{text:?} fits, and still a tip came: {tip:?}. Look at {}",
                path.display()
            );
            continue;
        }
        let tip = tip.unwrap_or_else(|| {
            panic!(
                "no tip over {text:?}, cut short. Look at {}",
                path.display()
            )
        });
        assert!(
            tip.top > text_ink.top && tip.bottom > text_ink.bottom,
            "the tip over {text:?} does not stand under the pointer: {tip:?} against \
             {text_ink:?}. Look at {}",
            path.display()
        );
        assert!(
            tip.bottom - tip.top > text_ink.bottom - text_ink.top,
            "the tip over {text:?} is no taller than the text it should show whole: {tip:?} \
             against {text_ink:?}. Look at {}",
            path.display()
        );
    }
}

/// `UX-GUI-103`: the arrows beside the next value carry only the number of the
/// value each steps to, so each shows what a click does in a tip while the
/// pointer rests on it. Measured on the render through the toolkit's own
/// pointer and timers, as the tip of a cut text is above: a tip written in the
/// view and never drawn looks exactly like one that works (GUI rule 10). The
/// arrow is found by what fading it changes, and the place beside it, where no
/// element stands, is the control that shows none.
#[test]
fn an_arrow_shows_what_a_click_does_on_hover() {
    let window = offscreen::start(WIDTH, HEIGHT);
    let palette = Palette::new().expect("the palette must build");
    fill(&palette);
    palette.show().expect("the palette must show");
    let away = slint::LogicalPosition::new(WIDTH as f32 - 2.0, HEIGHT as f32 - 2.0);
    let rest_on = |at: slint::LogicalPosition| {
        offscreen::point(palette.window(), away);
        let before = render(&window);
        offscreen::point(palette.window(), at);
        // Slint's tip waits half a second after the pointer stops.
        std::thread::sleep(std::time::Duration::from_millis(700));
        slint::platform::update_timers_and_animations();
        let after = render(&window);
        offscreen::point(palette.window(), away);
        (before, after)
    };
    // The arrow that steps back: what changes when it fades.
    let able = render(&window);
    palette.set_can_go_back(false);
    let faded = render(&window);
    palette.set_can_go_back(true);
    let arrow = offscreen::added(&able, &faded, WIDTH, HEIGHT).expect("the arrow is not drawn");

    let (before, after) = rest_on(arrow.centre());
    let path = offscreen::save_cropped(&after, WIDTH, HEIGHT, "palette-tip-arrow.png");
    let tip = offscreen::added(&after, &before, WIDTH, HEIGHT)
        .unwrap_or_else(|| panic!("no tip over the arrow. Look at {}", path.display()));
    assert!(
        tip.bottom > arrow.bottom,
        "the tip over the arrow does not stand under the pointer: {tip:?} against {arrow:?}. \
         Look at {}",
        path.display()
    );
    assert!(
        tip.right - tip.left > 3 * (arrow.right - arrow.left),
        "the tip is no wider than the arrow, so it cannot hold the sentence of what a click \
         does: {tip:?} against {arrow:?}. Look at {}",
        path.display()
    );

    // Left of the arrow, in the heading's empty stretch: nothing there to tip.
    let beside = slint::LogicalPosition::new(
        arrow.left.saturating_sub(60) as f32,
        ((arrow.top + arrow.bottom) / 2) as f32,
    );
    let (before, after) = rest_on(beside);
    assert!(
        offscreen::added(&after, &before, WIDTH, HEIGHT).is_none(),
        "a tip came where no element stands, so the one over the arrow proves nothing"
    );
}

/// The room a small laptop leaves above its taskbar, give or take
/// (`frame.slint`): less than the palette with the last value opened, more than
/// what never scrolls.
const SHORT_ROOM: f32 = 560.0;

/// More room than the palette with the last value folded needs: the whole
/// buffer, which no state drawn here outgrows. Not a number of its own, because
/// the palette is as tall as its prose in the system's typeface, so a number
/// that is enough on one machine falls short on another.
const ROOM_ENOUGH: f32 = HEIGHT as f32;

/// Less room than what never scrolls - a palette put low on its screen.
const NO_ROOM: f32 = 100.0;

/// `border` and `border-strong`: the rule that opens a band, and the scroll
/// thumb - copied for the reason the colours above are copies.
const BORDER: (u8, u8, u8) = (0x2A, 0x2F, 0x3A);
const THUMB: (u8, u8, u8) = (0x45, 0x4C, 0x5C);

/// Rows at each end of the thumb that its rounding blends: half its width.
const THUMB_ROUNDING: usize = 2;

/// How far a scroll asks to go - further than any content reaches, so the
/// view stops at the end.
const FAR: f32 = 10_000.0;

fn rgb(pixel: offscreen::Pixel) -> (u8, u8, u8) {
    (pixel.r, pixel.g, pixel.b)
}

/// The rows the scroll thumb is drawn on, in the strip it stands in at the
/// right edge.
fn thumb_rows(buffer: &[offscreen::Pixel]) -> Vec<usize> {
    let strip = (WIDTH - 4) as usize..WIDTH as usize;
    buffer
        .chunks(WIDTH as usize)
        .enumerate()
        .filter(|(_, row)| row[strip.clone()].iter().any(|pixel| rgb(*pixel) == THUMB))
        .map(|(y, _)| y)
        .collect()
}

/// How many rows the status line takes at the bottom of the surface: its
/// raised ground in the probe column, and the rule above it.
fn status_rows(buffer: &[offscreen::Pixel]) -> usize {
    let column = (WIDTH - SURFACE_PROBE_INSET) as usize;
    let edge = surface_edge(buffer);
    let raised = buffer
        .chunks(WIDTH as usize)
        .take(edge + 1)
        .rev()
        .take_while(|row| rgb(row[column]) == RAISED)
        .count();
    raised + 1
}

/// Rows `from..to` of one buffer against rows starting at `at` of another,
/// left of the thumb's strip - the first that differs, if any.
fn first_difference(
    one: &[offscreen::Pixel],
    from: usize,
    to: usize,
    other: &[offscreen::Pixel],
    at: usize,
) -> Option<usize> {
    let row = |buffer: &[offscreen::Pixel], y: usize| {
        let start = y * WIDTH as usize;
        buffer[start..start + (WIDTH - 4) as usize].to_vec()
    };
    (from..to).find(|&y| row(one, y) != row(other, at + y - from))
}

/// 🔴 The palette on a screen shorter than it (`frame.slint`, `palette.slint`):
/// bound to the room, the next value and the status line where they were, and
/// the rest scrolling under the wheel to its very end. Then the scrolled part
/// folding back in bounds, and a room too small for what never scrolls.
#[test]
fn on_a_screen_too_short_the_next_value_and_the_status_stay_and_the_rest_scrolls() {
    let window = offscreen::start(WIDTH, HEIGHT);
    let palette = Palette::new().expect("the palette must build");
    fill(&palette);
    let asked = Rc::new(Cell::new(0));
    palette.on_content_resized({
        let asked = Rc::clone(&asked);
        move || asked.set(asked.get() + 1)
    });
    palette.show().expect("the palette must show");

    // ---- the palette as tall as its content, folded and opened -------------
    palette.set_last_sent_open(false);
    let folded = render(&window);
    palette.set_last_sent_open(true);
    let whole = render(&window);
    assert!(
        thumb_rows(&whole).is_empty(),
        "with no room given the palette scrolls"
    );
    let asked_before = asked.get();
    assert!(
        asked_before > 0,
        "the palette's content changed height and nobody was told - the room \
         would not be asked again"
    );

    // ---- bound to the room: a thumb, the top and the bottom kept -----------
    palette.set_room(SHORT_ROOM);
    let short = render(&window);
    let path = offscreen::save_cropped(&short, WIDTH, HEIGHT, "palette-short.png");
    let picture = path.display();
    assert_eq!(
        surface_edge(&short) + 1,
        SHORT_ROOM as usize,
        "the palette is not as tall as the room it was given. Look at {picture}"
    );
    assert_nothing_escapes_the_surface(&short, "short", &picture.to_string());
    let thumb = thumb_rows(&short);
    let Some(&first) = thumb.first() else {
        panic!("the palette is shorter than its content and shows no thumb. Look at {picture}");
    };
    // The scrolled part starts where the last value's band does: its rule.
    // The thumb's rounded end blends its first rows, so the rule is looked for
    // within that rounding above the first row in the thumb's own colour.
    let is_rule = |y: usize| {
        whole[y * WIDTH as usize..(y + 1) * WIDTH as usize]
            .iter()
            .all(|pixel| rgb(*pixel) == BORDER)
    };
    let Some(rule) = (first.saturating_sub(THUMB_ROUNDING)..=first).find(|&y| is_rule(y)) else {
        panic!(
            "the thumb starts at row {first}, and no rule above the last value stands there - \
             the next value scrolls too, or the last value's band does not. Look at {picture}"
        );
    };
    // Everything down to the rule stays, and the view that scrolls starts
    // under it.
    let top = rule + 1;
    assert_eq!(
        first_difference(&short, 0, top, &whole, 0),
        None,
        "the header or the next value changed when the room ran out. Look at {picture}"
    );
    let status = status_rows(&whole);
    assert_eq!(
        status_rows(&short),
        status,
        "the status line changed. Look at {picture}"
    );
    let (short_status, whole_status) = (
        surface_edge(&short) + 1 - status,
        surface_edge(&whole) + 1 - status,
    );
    assert_eq!(
        first_difference(
            &short,
            short_status,
            short_status + status,
            &whole,
            whole_status
        ),
        None,
        "the status line is not the one the whole palette shows. Look at {picture}"
    );

    // ---- the wheel moves the middle, to its very end -----------------------
    let middle = slint::LogicalPosition::new(WIDTH as f32 / 2.0, (top + 40) as f32);
    palette
        .window()
        .dispatch_event(WindowEvent::PointerScrolled {
            position: middle,
            delta_x: 0.0,
            delta_y: -FAR,
        });
    // The wheel leaves the pointer over the palette, and what stands under it
    // once scrolled depends on the typeface: in SF on macOS it is a band's fold
    // mark, drawn hovered (measured 2026-11-18). The renders compared below
    // have no pointer, so it leaves before the picture is taken.
    palette.window().dispatch_event(WindowEvent::PointerExited);
    let scrolled = render(&window);
    let path = offscreen::save_cropped(&scrolled, WIDTH, HEIGHT, "palette-short-scrolled.png");
    let picture = path.display();
    assert_eq!(
        first_difference(&scrolled, 0, top, &whole, 0),
        None,
        "the wheel moved the header, the next value or the rule under it - what scrolled up \
         stands cut against the next value with nothing between. Look at {picture}"
    );
    assert_ne!(
        first_difference(&scrolled, top, short_status, &short, top),
        None,
        "the wheel did not move the scrolled part. Look at {picture}"
    );
    // What stands just above the status line, scrolled to the end, is the
    // end of the keys - the same rows the whole palette has there.
    let end = short_status - top;
    assert_eq!(
        first_difference(&scrolled, top, short_status, &whole, whole_status - end),
        None,
        "scrolled to the end, the palette does not show the end of its content above the \
         status line. Look at {picture}"
    );

    // ---- a band folded while scrolled: back in bounds, no room opens ------
    palette.set_last_sent_open(false);
    let refolded = render(&window);
    let path = offscreen::save_cropped(&refolded, WIDTH, HEIGHT, "palette-short-folded.png");
    let picture = path.display();
    assert!(
        asked.get() > asked_before,
        "the last value folded and nobody was told the content's height changed"
    );
    let folded_status = surface_edge(&folded) + 1 - status;
    assert_eq!(
        first_difference(&refolded, top, short_status, &folded, folded_status - end),
        None,
        "folded while scrolled, the palette does not end where its content ends - room \
         opened under the keys. Look at {picture}"
    );
    palette.set_room(ROOM_ENOUGH);
    let fits = render(&window);
    assert_eq!(
        fits,
        folded,
        "with room for all of it the palette is not the palette as tall as its content - \
         the scrolled part kept an offset or a thumb. Look at {}",
        offscreen::save_cropped(&fits, WIDTH, HEIGHT, "palette-short-fits.png").display()
    );

    // ---- less room than what never scrolls: that much stays whole ----------
    palette.set_last_sent_open(true);
    palette.set_room(NO_ROOM);
    let cramped = render(&window);
    let path = offscreen::save_cropped(&cramped, WIDTH, HEIGHT, "palette-no-room.png");
    let picture = path.display();
    assert_eq!(
        surface_edge(&cramped) + 1,
        top + status,
        "with less room than the header, the next value and the status line, the palette is \
         not exactly those. Look at {picture}"
    );
    assert_eq!(
        first_difference(&cramped, 0, top, &whole, 0),
        None,
        "with no room the next value is cut. Look at {picture}"
    );
}

/// The width every palette test draws into is the palette's own: the number in
/// `offscreen` and the token in `tokens.slint` are one width written twice,
/// and a test cannot read a token, so this holds the two together.
#[test]
fn the_tests_draw_the_palette_as_wide_as_the_token_makes_it() {
    let tokens = include_str!("../ui/tokens.slint");
    let line = tokens
        .lines()
        .find(|line| line.contains("property <length> palette-width:"))
        .expect("tokens.slint names the palette's width");
    let written = format!("palette-width: {}px;", offscreen::PALETTE_WIDTH);
    assert!(
        line.contains(&written),
        "offscreen::PALETTE_WIDTH is {} but the token says {:?} - change both",
        offscreen::PALETTE_WIDTH,
        line.trim()
    );
}
