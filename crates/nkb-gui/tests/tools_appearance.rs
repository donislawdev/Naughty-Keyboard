//! The Tools window, rendered without a screen (`D207`), with specimen words
//! and rows - its look before its logic, and the picture to look at:
//! `target/tmp/appearance/tools-inspect.png` and `tools-compare.png`.
//!
//! Its own binary for the reason `palette_appearance.rs` gives: one platform
//! per process.

#![allow(clippy::panic, clippy::expect_used)]

#[allow(dead_code)]
mod offscreen;

use nkb_gui::{BoxText, BoxWords, CharacterRow, Fact, HintRow, PickRow, ToolsWindow};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

const WIDTH: u32 = 840;
const HEIGHT: u32 = 640;

fn model<T: Clone + 'static>(items: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(items))
}

fn tool(title: &str, detail: &str) -> PickRow {
    PickRow {
        title: title.into(),
        detail: detail.into(),
        enabled: true,
        detail_wraps: true,
        ..PickRow::default()
    }
}

fn fact(label: &str, value: &str) -> Fact {
    Fact {
        label: label.into(),
        value: value.into(),
    }
}

/// A row from its six cells, in the order the columns stand - one array, so a
/// specimen reads as the row it draws.
fn row([lead, shown, code, name, category, utf8]: [&str; 6]) -> CharacterRow {
    CharacterRow {
        lead: lead.into(),
        shown: shown.into(),
        invisible: false,
        code_point: code.into(),
        name: name.into(),
        category: category.into(),
        utf8: utf8.into(),
        broken: false,
        heading: false,
    }
}

fn invisible(mut row: CharacterRow) -> CharacterRow {
    row.invisible = true;
    row
}

fn broken(mut row: CharacterRow) -> CharacterRow {
    row.broken = true;
    row
}

fn heading(text: &str) -> CharacterRow {
    CharacterRow {
        name: text.into(),
        heading: true,
        ..CharacterRow::default()
    }
}

fn words(label: &str) -> BoxWords {
    BoxWords {
        label: label.into(),
        placeholder: "Type here, or paste with Ctrl+V".into(),
        paste: "Paste".into(),
        clear: "Clear".into(),
    }
}

fn hint(key: &str, text: &str) -> HintRow {
    HintRow {
        key: key.into(),
        action: text.into(),
    }
}

fn specimen(window: &ToolsWindow) {
    window.set_window_title("Naughty Keyboard - Tools".into());
    window.set_heading("Tools".into());
    window.set_tools(model(vec![
        tool("Inspect text", "Every character: code point, name, size"),
        tool(
            "Compare texts",
            "Identical, the same after normalization, or where not",
        ),
    ]));
    window.set_hints(model(vec![
        hint("Ctrl+V", "paste into the box"),
        hint("Ctrl+Tab", "the next tool"),
        hint("Esc", "close"),
    ]));
    let columns = CharacterRow {
        lead: "grapheme".into(),
        shown: "shown".into(),
        code_point: "code point".into(),
        name: "name, Unicode 17.0.0".into(),
        category: "category".into(),
        utf8: "UTF-8".into(),
        ..CharacterRow::default()
    };
    window.set_inspect_columns(columns.clone());
    window.set_compare_columns(CharacterRow {
        lead: "text".into(),
        ..columns
    });

    window.set_inspect_words(words("Text"));
    window.set_inspect_text(BoxText {
        shown: "Cafe\u{301} \u{2423}ab\u{2423}\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467} \u{5E9}\u{5DC}\u{5D5}\u{5DD}\u{2423}".into(),
        empty: false,
        note: SharedString::new(),
    });
    window.set_inspect_facts(model(vec![
        fact(
            "Length",
            "graphemes: 13, code points: 19, bytes: 44, UTF-16 units: 22",
        ),
        fact(
            "Shape",
            "1 zero-width character, 1 bidi control, trailing space",
        ),
        fact(
            "Normalization",
            "NFC, NFKC: changes it, code points: 18 \u{b7} NFD, NFKD: no change",
        ),
    ]));
    window.set_inspect_rows(model(vec![
        row(["1", "C", "U+0043", "LATIN CAPITAL LETTER C", "Lu", "43"]),
        row(["2", "a", "U+0061", "LATIN SMALL LETTER A", "Ll", "61"]),
        row(["3", "f", "U+0066", "LATIN SMALL LETTER F", "Ll", "66"]),
        row(["4", "e", "U+0065", "LATIN SMALL LETTER E", "Ll", "65"]),
        row([
            "",
            "\u{25CC}\u{301}",
            "U+0301",
            "COMBINING ACUTE ACCENT",
            "Mn",
            "CC 81",
        ]),
        invisible(row(["5", "\u{2423}", "U+0020", "SPACE", "Zs", "20"])),
        invisible(row([
            "6",
            "\u{2423}",
            "U+200B",
            "ZERO WIDTH SPACE",
            "Cf",
            "E2 80 8B",
        ])),
        row(["7", "a", "U+0061", "LATIN SMALL LETTER A", "Ll", "61"]),
        row(["8", "b", "U+0062", "LATIN SMALL LETTER B", "Ll", "62"]),
        invisible(row([
            "9",
            "\u{2423}",
            "U+202E",
            "RIGHT-TO-LEFT OVERRIDE",
            "Cf",
            "E2 80 AE",
        ])),
        row(["10", "\u{1F468}", "U+1F468", "MAN", "So", "F0 9F 91 A8"]),
        invisible(row([
            "",
            "\u{2423}",
            "U+200D",
            "ZERO WIDTH JOINER",
            "Cf",
            "E2 80 8D",
        ])),
        row(["", "\u{1F469}", "U+1F469", "WOMAN", "So", "F0 9F 91 A9"]),
        broken(row(["-", "-", "-", "a byte that is not UTF-8", "-", "FF"])),
        broken(row([
            "-",
            "-",
            "U+D800",
            "<surrogate-D800> a lone surrogate",
            "Cs",
            "-",
        ])),
        row([
            "11",
            "\u{FDFD}",
            "U+FDFD",
            "ARABIC LIGATURE BISMILLAH AR-RAHMAN AR-RAHEEM",
            "So",
            "EF B7 BD",
        ]),
    ]));
    window.set_inspect_first(0);
    window.set_inspect_count(16);
    window.set_inspect_empty("Type or paste a text to see its characters.".into());

    window.set_first_words(words("First text"));
    window.set_second_words(words("Second text"));
    window.set_first_text(BoxText {
        shown: "Caf\u{E9}".into(),
        empty: false,
        note: SharedString::new(),
    });
    window.set_second_text(BoxText {
        shown: "Cafe\u{301}".into(),
        empty: false,
        note: SharedString::new(),
    });
    window.set_has_verdict(true);
    window.set_verdict("same after NFC".into());
    window.set_verdict_sentence(
        "The texts differ, but are the same after NFC: the same characters, written with \
         different code points. A system that normalizes to NFC or NFD stores them as one text."
            .into(),
    );
    window.set_identical(false);
    window.set_compare_facts(model(vec![
        fact(
            "First text",
            "graphemes: 4, code points: 4, bytes: 5, UTF-16 units: 4",
        ),
        fact(
            "Second text",
            "graphemes: 4, code points: 5, bytes: 6, UTF-16 units: 5",
        ),
    ]));
    window.set_compare_rows(model(vec![
        heading("At 4 in the first text and 4 in the second"),
        row([
            "first",
            "\u{E9}",
            "U+00E9",
            "LATIN SMALL LETTER E WITH ACUTE",
            "Ll",
            "C3 A9",
        ]),
        row(["second", "e", "U+0065", "LATIN SMALL LETTER E", "Ll", "65"]),
        row([
            "second",
            "\u{25CC}\u{301}",
            "U+0301",
            "COMBINING ACUTE ACCENT",
            "Mn",
            "CC 81",
        ]),
    ]));
    window.set_compare_first(0);
    window.set_compare_count(4);
    window.set_compare_empty("Type or paste two texts to compare them.".into());
}

#[test]
fn the_tools_window_renders_both_tools() {
    let screen = offscreen::start(WIDTH, HEIGHT);
    let window = ToolsWindow::new().expect("the Tools window must build");
    specimen(&window);
    window.show().expect("the Tools window must show");

    window.set_tool(0);
    let inspect = offscreen::draw(&screen, WIDTH, HEIGHT);
    let path = offscreen::save(&inspect, WIDTH, HEIGHT, "tools-inspect.png");
    println!("A1 rendered to {}", path.display());

    window.set_tool(1);
    let compare = offscreen::draw(&screen, WIDTH, HEIGHT);
    let path = offscreen::save(&compare, WIDTH, HEIGHT, "tools-compare.png");
    println!("A2 rendered to {}", path.display());

    assert_ne!(
        inspect, compare,
        "choosing the other tool changes the picture"
    );

    // Both boxes empty: the verdict's place kept, the sentence saying what to do.
    window.set_first_text(BoxText {
        shown: SharedString::new(),
        empty: true,
        note: SharedString::new(),
    });
    window.set_second_text(BoxText {
        shown: SharedString::new(),
        empty: true,
        note: SharedString::new(),
    });
    window.set_has_verdict(false);
    window.set_verdict_sentence("Type or paste two texts to compare them.".into());
    window.set_compare_empty(SharedString::new());
    window.set_compare_facts(model(vec![
        fact(
            "First text",
            "graphemes: 0, code points: 0, bytes: 0, UTF-16 units: 0",
        ),
        fact(
            "Second text",
            "graphemes: 0, code points: 0, bytes: 0, UTF-16 units: 0",
        ),
    ]));
    window.set_compare_rows(model(Vec::new()));
    window.set_compare_count(0);
    let empty = offscreen::draw(&screen, WIDTH, HEIGHT);
    offscreen::save(&empty, WIDTH, HEIGHT, "tools-compare-empty.png");
}
