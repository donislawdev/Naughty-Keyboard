use super::*;

/// The code units of `text`, as the browser gives them with a paste.
fn units(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn window() -> ToolsWindow {
    ToolsWindow::new("chromium", "linux")
}

/// The window comparing `first` with `second`, both pasted.
fn comparing(first: &str, second: &str) -> ToolsWindow {
    let mut made = window();
    made.click("tool", 1);
    made.paste(&units(first));
    made.click("second", 0);
    made.paste(&units(second));
    made
}

fn holds(model: &str, said: &str) {
    assert!(model.contains(said), "{said} is not in {model}");
}

#[test]
fn it_opens_on_the_inspector_with_its_facts_and_what_to_do() {
    let model = window().model();
    for said in [
        r#""heading":"Tools","close":"Close""#,
        r#""label":"Inspect a text","detail":"Every character, even the hidden ones","on":true"#,
        r#""label":"Compare two texts""#,
        r#""part":"text","label":"Text","pieces":[],"placeholder":"Type here, or paste with Ctrl+V","clear":"Clear","empty":true,"keyboard":true"#,
        r#""verdict":null,"count":0,"empty":"Type or paste a text to see its characters.""#,
        r#""does":"Scroll the list""#,
    ] {
        holds(&model, said);
    }
    holds(
        &ToolsWindow::new("chromium", "mac").model(),
        "Type here, or paste with Command+V",
    );
}

/// What a text field of the browser would lose (`tools.rs`): each line end as
/// it was, a surrogate without its partner, and a character nobody sees.
#[test]
fn a_paste_reaches_the_list_one_code_unit_as_it_was() {
    let mut made = window();
    let mut pasted = units("a\r\n\u{200B}");
    pasted.push(0xD800);
    made.paste(&pasted);
    let rows = made.rows(0, 10);
    for said in [
        r#"{"shown":"a","mark":false,"codePoint":"U+0061","name":"LATIN SMALL LETTER A","broken":false,"detail":"grapheme 1 · category Ll · UTF-8 61"}"#,
        r#""codePoint":"U+000D""#,
        r#""codePoint":"U+000A""#,
        r#""codePoint":"U+200B","name":"ZERO WIDTH SPACE""#,
        r#"{"shown":"-","mark":false,"codePoint":"U+D800","name":"<surrogate-D800> (a lone surrogate)","broken":true,"detail":"category Cs"}"#,
    ] {
        holds(&rows, said);
    }
    holds(&made.model(), "lone surrogates: 1");
    // The mark that continues a grapheme names the grapheme too.
    let mut marked = window();
    marked.paste(&units("ae\u{301}"));
    holds(&marked.rows(2, 1), r#""detail":"grapheme 2 "#);
}

#[test]
fn keys_type_and_take_back_and_the_rest_is_the_browser_s() {
    let mut made = window();
    let none = Vec::new;
    for key in ["a", "\u{105}", "Enter"] {
        assert_eq!(made.key(key, none()), r#"{"taken":true,"close":false}"#);
    }
    holds(&made.model(), r#""count":3"#);
    assert_eq!(
        made.key("Backspace", none()),
        r#"{"taken":true,"close":false}"#
    );
    holds(&made.model(), r#""count":2"#);
    for (key, held) in [("v", "control"), ("v", "meta"), ("c", "control")] {
        assert_eq!(
            made.key(key, vec![held.to_owned()]),
            r#"{"taken":false,"close":false}"#,
            "{held}+{key} is the browser's"
        );
    }
    for key in ["Tab", "ArrowDown", "PageUp", "F5", "Dead"] {
        assert_eq!(made.key(key, none()), r#"{"taken":false,"close":false}"#);
    }
    holds(&made.model(), r#""count":2"#);
    assert_eq!(made.key("Escape", none()), r#"{"taken":true,"close":true}"#);
}

#[test]
fn the_comparison_waits_for_both_texts_and_then_judges() {
    let mut made = window();
    made.click("tool", 1);
    holds(
        &made.model(),
        r#""verdict":{"sentence":"Type or paste two texts to compare them."}"#,
    );
    let same = comparing("caf\u{E9}", "caf\u{E9}").model();
    holds(&same, r#""pill":{"text":"identical","tone":"ok"}"#);
    holds(&same, r#""count":0"#);

    let other = comparing("caf\u{E9}", "cafe\u{301}");
    let model = other.model();
    holds(&model, r#""pill":{"text":"same after NFC","tone":"risk"}"#);
    let rows = other.rows(0, 10);
    holds(
        &rows,
        r#"{"heading":true,"name":"From character 4 in the first text and 4 in the second"}"#,
    );
    holds(
        &rows,
        r#""detail":"First text · category Ll · UTF-8 C3 A9""#,
    );
    holds(
        &rows,
        r#""detail":"Second text · category Mn · UTF-8 CC 81""#,
    );
}

#[test]
fn each_tool_keeps_its_texts_and_clear_empties_one_box() {
    let mut made = comparing("one", "two");
    made.click("tool", 0);
    made.paste(&units("three"));
    made.click("tool", 1);
    holds(&made.model(), r#""pieces":[{"text":"one"}]"#);
    made.click("clear", 0);
    let model = made.model();
    holds(&model, r#""part":"first","label":"First text","pieces":[]"#);
    holds(&model, "Type or paste the first text to compare the two.");
    // The keyboard is in the box just cleared: what is typed goes there.
    made.key("x", Vec::new());
    holds(&made.model(), r#""pieces":[{"text":"x"}]"#);
    made.click("tool", 0);
    holds(&made.model(), r#""pieces":[{"text":"three"}]"#);
}

#[test]
fn a_paste_that_puts_nothing_in_says_why_until_the_text_changes() {
    let mut made = window();
    made.paste(&[]);
    holds(
        &made.model(),
        "The clipboard holds no text, so nothing was pasted.",
    );
    made.key("a", Vec::new());
    holds(&made.model(), r#""note":"""#);
    made.paste(&vec![u16::from(b'x'); BOX_LIMIT]);
    holds(&made.model(), "Nothing was pasted: with the text in");
    holds(&made.model(), r#""count":1"#);
    made.click("clear", 0);
    made.paste(&vec![u16::from(b'x'); BOX_LIMIT]);
    holds(&made.model(), &format!(r#""count":{BOX_LIMIT}"#));
    made.key("y", Vec::new());
    holds(&made.model(), "The box is full: it holds 65536");
    made.paste(&units("y"));
    holds(&made.model(), "The box is full: it holds 65536");
}

/// A text too long for a box is refused by its start alone: the units past
/// [`ToolsWindow::paste_reach`] never decide anything, whatever they hold.
#[test]
fn what_is_past_the_reach_of_a_paste_would_never_have_fit() {
    let pairs: Vec<u16> = [0xD83D, 0xDE00]
        .into_iter()
        .cycle()
        .take(ToolsWindow::paste_reach())
        .collect();
    let mut made = window();
    made.paste(&pairs);
    holds(&made.model(), "Nothing was pasted: with the text in");
    holds(&made.model(), r#""count":0"#);
}

/// Firefox on Windows and macOS hands over LF for every line end of the clipboard, so
/// the box says it for as long as it holds one, and no other browser does.
#[test]
fn a_paste_whose_line_ends_the_browser_changed_says_so() {
    let said = "Firefox on Windows and macOS makes every line end of a paste an LF";
    let mut made = ToolsWindow::new("firefox", "win");
    made.paste(&units("one line"));
    made.key("Enter", Vec::new());
    assert!(
        !made.model().contains(said),
        "a typed LF is the tester's own"
    );
    made.paste(&units("a\nb"));
    made.key("c", Vec::new());
    holds(&made.model(), said);
    made.click("clear", 0);
    assert!(!made.model().contains(said));
    for (browser, system) in [
        ("firefox", "linux"),
        ("chromium", "mac"),
        ("chromium", "win"),
    ] {
        let mut other = ToolsWindow::new(browser, system);
        other.paste(&units("a\nb"));
        assert!(!other.model().contains(said), "{browser} on {system}");
    }
}

/// Numbers that look random and are the same in every run, so a failure can
/// be run again.
struct Numbers(u64);

impl Numbers {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, most: u64) -> u32 {
        u32::try_from(self.next() % most).unwrap_or(0)
    }

    /// One of the code units that break a reader most easily: the two kinds
    /// of surrogate, controls, marks and joiners, and plain letters.
    fn unit(&mut self) -> u16 {
        const HARD: [u16; 12] = [
            0xD800, 0xDBFF, 0xDC00, 0xDFFF, 0x0000, 0x000D, 0x000A, 0x0301, 0x200D, 0x202E, 0xFFFD,
            0x0022,
        ];
        match self.below(3) {
            0 => HARD[self.below(12) as usize],
            1 => u16::try_from(self.below(0x1_0000)).unwrap_or(0),
            _ => u16::try_from(0x61 + self.below(26)).unwrap_or(0),
        }
    }
}

/// Whether `text` is one JSON value as far as brackets and strings go: every
/// string closed, every bracket closed by its own kind, no raw control
/// character. `JSON.parse` reads the same texts in the browser's test.
fn reads_as_json(text: &str) -> bool {
    let mut open = Vec::new();
    let mut quoted = false;
    let mut escaped = false;
    for character in text.chars() {
        if u32::from(character) < 0x20 {
            return false;
        }
        if quoted {
            match character {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => quoted = false,
                _ => {}
            }
            continue;
        }
        match character {
            '"' => quoted = true,
            '{' => open.push('}'),
            '[' => open.push(']'),
            '}' | ']' if open.pop() != Some(character) => return false,
            _ => {}
        }
    }
    !quoted && open.is_empty()
}

#[test]
fn the_reader_of_json_in_this_test_refuses_what_is_broken() {
    assert!(reads_as_json(r#"{"a":["\"]",{}]}"#));
    for broken in [r#"{"a":1"#, r#"["a]"#, r#"[}"#, "[\"\n\"]"] {
        assert!(!reads_as_json(broken), "{broken}");
    }
}

#[test]
fn no_key_paste_or_click_breaks_the_window() {
    const KEYS: [&str; 14] = [
        "a",
        "\u{301}",
        "\u{1F468}",
        "Enter",
        "Backspace",
        "Tab",
        "ArrowLeft",
        "Dead",
        "",
        "\u{0}",
        "\"",
        "\\",
        "Unidentified",
        "\u{202E}",
    ];
    const PARTS: [&str; 7] = ["text", "first", "second", "tool", "clear", "", "row"];
    let mut numbers = Numbers(0x9E37_79B9_7F4A_7C15);
    for _ in 0..60 {
        let mut made = window();
        for _ in 0..40 {
            match numbers.below(4) {
                0 => {
                    let many = numbers.below(40);
                    let pasted: Vec<u16> = (0..many).map(|_| numbers.unit()).collect();
                    made.paste(&pasted);
                }
                1 => {
                    let at = [0, 1, 2, u32::MAX][numbers.below(4) as usize];
                    made.click(PARTS[numbers.below(7) as usize], at);
                }
                _ => {
                    let held = match numbers.below(8) {
                        0 => vec!["control".to_owned()],
                        1 => vec!["alt".to_owned(), "nonsense".to_owned()],
                        _ => Vec::new(),
                    };
                    let answer = made.key(KEYS[numbers.below(14) as usize], held);
                    assert!(reads_as_json(&answer), "{answer}");
                }
            }
            let model = made.model();
            assert!(reads_as_json(&model), "{model}");
            let first = [0, 3, numbers.below(200), u32::MAX][numbers.below(4) as usize];
            let rows = made.rows(first, [0, 1, 100, u32::MAX][numbers.below(4) as usize]);
            assert!(reads_as_json(&rows), "{rows}");
        }
    }
}
