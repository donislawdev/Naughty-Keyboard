//! Every state the gallery draws (`super`), each made by the presses and
//! the clicks the extension runs, and the words each is there for.

use nkb_adapters::generator_form::Opening;
use nkb_adapters::i18n::browser::{Check, Invalid, PageSaid};
use nkb_core::boundary::{Decimal, FieldRule, Generator, Limit, NumberRange, Separator, Unit};
use nkb_core::hotkeys::HotkeyAction;
use nkb_core::identity::ValueKey;

use super::form_checks::form_checks;
use super::own_packs::own_packs;
use super::tool_texts::tool_texts;
use super::{BROWSER, Browser, PAGE, State, TODAY};
use crate::fake_field::FakeField;
use crate::field::{About, Declared};
use crate::state::{Session, Settings, Way};

fn press(settings: &str, session: &str, action: HotkeyAction, field: &FakeField) -> String {
    crate::press_with(
        (settings, "", session),
        action.id(),
        field,
        (PAGE, BROWSER),
        TODAY,
    )
}

/// The session `count` presses of "type the value shown" leave, from the start.
fn typed(settings: &str, count: usize, field: &FakeField) -> String {
    (0..count).fold(String::new(), |session, _| {
        press(settings, &session, HotkeyAction::NextValue, field)
    })
}

pub(super) fn state(
    name: &'static str,
    browser: Browser,
    (settings, session): (&str, &str),
    open: &'static [&'static str],
    shows: &'static str,
) -> State {
    State {
        name,
        browser,
        settings: settings.to_owned(),
        packs: String::new(),
        session: session.to_owned(),
        open,
        shows,
        find: None,
        generator: None,
        folder: None,
        about: false,
        tools: None,
        check: None,
    }
}

/// A state with "Find a value" open over the panel, after `keys` pressed in it,
/// named as the browser names them.
fn finding(
    name: &'static str,
    browser: Browser,
    (settings, session): (&str, &str),
    keys: &[&str],
    shows: &'static str,
) -> State {
    let kept = crate::state::Kept::read(settings, "", session);
    let finding = keys
        .iter()
        .fold(crate::find::Finding::default(), |finding, key| {
            crate::find::key(&kept, &finding, key, &[], crate::day(TODAY)).finding
        });
    State {
        find: Some(crate::find::write(&finding)),
        ..state(name, browser, (settings, session), &[], shows)
    }
}

/// A state with the generator window open over the panel on `opening`, after
/// `keys` pressed in it. `line 1` is the click the second line makes when it
/// gets the keyboard, and `choice 0` a step along the first choice.
fn generating(
    name: &'static str,
    browser: Browser,
    opening: Opening,
    keys: &[&str],
    shows: &'static str,
) -> State {
    let window = keys.iter().fold(
        crate::generator::Window::read(&crate::generator::opened(opening)),
        |window, &key| {
            let place = |digits: &str| digits.parse().expect("a place");
            if let Some(line) = key.strip_prefix("line ") {
                window.click("line", place(line), 0).window
            } else if let Some(choice) = key.strip_prefix("choice ") {
                window.key("ArrowRight", &[], Some(place(choice))).window
            } else {
                window.key(key, &[], None).window
            }
        },
    );
    State {
        generator: Some(window.write()),
        ..state(name, browser, ("", ""), &[], shows)
    }
}

/// The generators: the rows that offer the rule of the field the window was
/// opened in, and the window of each, typed into, empty and at fault.
fn generators(settings: &str, session: &str) -> Vec<State> {
    // What a field with `maxlength="50"` and one with `min="1" max="10"`
    // declare.
    let fifty = FieldRule::Length(Limit::new(Unit::Utf16, None, Some(50)).expect("a limit"));
    let number = |text| Some(Decimal::parse(text).expect("a number"));
    let ten = FieldRule::Number(
        NumberRange::new(number("1"), number("10"), number("1"), Separator::Dot).expect("a range"),
    );
    let (chrome, firefox) = (Browser::Chrome, Browser::Firefox);
    let offered = |name, rule, shows| State {
        find: Some(crate::find::write(&crate::find::Finding {
            field: Some(rule),
            ..crate::find::Finding::default()
        })),
        ..state(name, chrome, (settings, session), &[], shows)
    };
    let on = |rule| Opening {
        generator: Generator::of(rule),
        rule: Some(rule),
    };
    let empty = |generator| Opening {
        generator,
        rule: None,
    };
    vec![
        offered(
            "find-field-limit",
            fifty,
            "The limit the field in the page declares",
        ),
        offered(
            "find-field-range",
            ten,
            "The range the field in the page declares",
        ),
        generating(
            "generator-from-field",
            chrome,
            on(fifty),
            &["ArrowDown", "ArrowDown"],
            "UTF-16 units",
        ),
        // The same limit of a field that takes e-mail addresses.
        generating(
            "generator-email",
            firefox,
            on(fifty),
            &["choice 1"],
            "E-mail address of 50",
        ),
        generating(
            "generator-number",
            firefox,
            on(ten),
            &["line 2"],
            "Just over the most",
        ),
        generating(
            "generator-date",
            chrome,
            empty(Generator::Date),
            &[
                "2", "0", "2", "6", "0", "1", "0", "1", "line 1", "2", "0", "2", "6", "1", "2",
                "3", "1", "choice 0", "choice 0", "choice 0",
            ],
            "The day after the last",
        ),
        generating(
            "generator-empty",
            firefox,
            empty(Generator::Length),
            &[],
            "\"usable\":false",
        ),
        // The least above the most: no limit, and the line at fault says so.
        generating(
            "generator-at-fault",
            firefox,
            empty(Generator::Length),
            &["5", "line 1", "9"],
            "\"fault\":true",
        ),
    ]
}

/// What a page says of the field a value went into: marked invalid as the
/// value goes in, with its message beside the field, and - once its own check
/// has waited - read later, with the field's description and no mark.
fn page_answers(about: &About) -> [State; 2] {
    let marked = FakeField {
        about: about.clone(),
        said: PageSaid {
            invalid: Invalid::Yes,
            error: "Use letters only.".to_owned(),
            ..PageSaid::default()
        },
        ..FakeField::keeping_all()
    };
    let first = typed(
        "",
        1,
        &FakeField {
            about: about.clone(),
            ..FakeField::keeping_all()
        },
    );
    let later = crate::answer::answered(
        Session::read(&first),
        &PageSaid {
            described: "Between 2 and 40 letters.".to_owned(),
            after: Some(1200),
            ..PageSaid::default()
        },
    )
    .expect("a value went out")
    .write();
    [
        state(
            "page-marked",
            Browser::Chrome,
            ("", &typed("", 1, &marked)),
            &["last"],
            "The page marks the field invalid",
        ),
        state(
            "page-later",
            Browser::Firefox,
            ("", &later),
            &["last", "report"],
            "read 1.2 s after the value went in",
        ),
    ]
}

/// A value that went to a page which gave no answer, and the next press on
/// that page while it is still silent.
fn silent_page() -> [State; 2] {
    let left = crate::press_unanswered(
        Vec::new(),
        HotkeyAction::NextValue.id(),
        vec![PAGE.to_owned(), BROWSER.to_owned()],
        TODAY,
    );
    [
        state(
            "page-no-answer",
            Browser::Chrome,
            ("", &left),
            &["last", "report"],
            "The page gave no answer after this value was sent",
        ),
        state(
            "refused-page-silent",
            Browser::Firefox,
            ("", &crate::refused(&left, "page-silent", "")),
            &["last"],
            "The page is not answering, so nothing was typed",
        ),
    ]
}

/// Settings that remember the values chosen last in "Find a value": one of the
/// pack in use and two of others, the most recent first.
fn recent_settings() -> String {
    Settings {
        recent: [
            "unicode-text/rtl-override",
            "whitespace/leading-space",
            "injections/single-quote",
        ]
        .iter()
        .filter_map(|reference| ValueKey::parse(reference))
        .collect(),
        ..Settings::default()
    }
    .write()
}

/// What the panel says of the shortcuts: none set, all set, and some that open
/// menus of the browser. `third` is the session after three values.
fn about_shortcuts(fresh: &str, third: &str) -> Vec<State> {
    vec![
        state(
            "first-run-chrome",
            Browser::Chrome,
            (fresh, fresh),
            &[],
            "Set a shortcut for",
        ),
        state(
            "first-run-firefox",
            Browser::Firefox,
            (fresh, fresh),
            &[],
            "Nothing sent yet",
        ),
        state(
            "menus-take-shortcuts",
            Browser::FirefoxTurnedPolish,
            (fresh, third),
            &[],
            "Alt+Shift+N, Alt+Shift+Z open menus of the browser",
        ),
    ]
}

/// Every state the gallery draws, in the order it draws them.
pub(super) fn states() -> Vec<State> {
    let fresh = "";
    // A form's field as a page names it, so the band and the block show a
    // label and the attributes a developer finds it by.
    let whole = FakeField {
        about: About {
            tag: "input".to_owned(),
            label: "Last name".to_owned(),
            id: "last-name".to_owned(),
            name: "lastName".to_owned(),
            transform: String::new(),
        },
        ..FakeField::keeping_all()
    };
    let first = typed(fresh, 1, &whole);
    let third = typed(fresh, 3, &whole);
    let recent = recent_settings();
    let cut = FakeField {
        keeps: |text| Some(text.chars().take(5).collect()),
        declared: Declared::from(|name| match name {
            "maxlength" => Some("5".to_owned()),
            "required" => Some(String::new()),
            _ => None,
        }),
        about: About {
            transform: "uppercase".to_owned(),
            ..whole.about.clone()
        },
        ..FakeField::keeping_all()
    };
    let password = FakeField {
        kind: "password",
        keeps: |_| None,
        failed: vec![Check::TooShort],
        ..FakeField::keeping_all()
    };
    let date = FakeField {
        kind: "date",
        set: true,
        keeps: |_| Some(String::new()),
        ..FakeField::keeping_all()
    };
    let email = FakeField {
        kind: "email",
        failed: vec![Check::TypeMismatch],
        message: "Please include an \"@\" in the email address.",
        ..FakeField::keeping_all()
    };
    let around = FakeField {
        before: Some("Dear "),
        keeps: |text| Some(format!("Dear {text}")),
        ..FakeField::keeping_all()
    };
    let insert = crate::settings_with_way(fresh, "insert");
    // A pack whose first value the bundled typeface does not draw by itself.
    let emoji = Settings {
        pack: Some("emoji-complex".to_owned()),
        way: Way::Replace,
        ..Settings::default()
    }
    .write();
    let copied = crate::press_in_panel(
        vec![fresh.to_owned(), String::new(), first.clone()],
        "copy-report",
        TODAY,
    );
    let gone = Settings {
        pack: Some("a-pack-of-another-version".to_owned()),
        way: Way::Replace,
        ..Settings::default()
    }
    .write();
    let (chrome, firefox) = (Browser::Chrome, Browser::Firefox);
    let mut all = about_shortcuts(fresh, &third);
    all.extend([
        state(
            "next-and-folded",
            firefox,
            (fresh, &third),
            &[],
            "value 4 of 12",
        ),
        state(
            "last-whole",
            firefox,
            (fresh, &first),
            &["last"],
            "kept whole",
        ),
        state(
            "last-cut",
            firefox,
            (fresh, &typed(fresh, 1, &cut)),
            &["last"],
            "cut at its limit",
        ),
        state(
            "report-open",
            firefox,
            (fresh, &first),
            &["last", "report"],
            "Value:     whitespace/trailing-space",
        ),
        state(
            "report-copied",
            firefox,
            (fresh, &copied),
            &["last", "report", "copy-report"],
            "Copied",
        ),
        state(
            "report-failed",
            firefox,
            (
                fresh,
                &crate::report_failed(
                    &copied,
                    "the browser did not let the extension write to the clipboard",
                ),
            ),
            &["last"],
            "was not copied",
        ),
        state(
            "password",
            firefox,
            (fresh, &typed(fresh, 1, &password)),
            &["last"],
            "never read",
        ),
        state(
            "date-set",
            firefox,
            (fresh, &typed(fresh, 1, &date)),
            &["last"],
            "takes no typing",
        ),
        state(
            "browser-check",
            firefox,
            (fresh, &typed(fresh, 1, &email)),
            &["last"],
            "Please include",
        ),
        state(
            "insert-at-cursor",
            firefox,
            (&insert, &typed(&insert, 1, &around)),
            &["last"],
            "\"chosen\":1",
        ),
        state(
            "typeface-note",
            firefox,
            (&emoji, &typed(&emoji, 1, &whole)),
            &["last"],
            "not guaranteed by the bundled font: U+1F468",
        ),
        state(
            "end-of-pack",
            firefox,
            (fresh, &typed(fresh, 12, &whole)),
            &[],
            // No value at the end, and still the lines of stepping back and
            // repeating.
            r#""value":null,"lines":["Alt+Shift+Comma goes back and types value 11","Alt+Shift+R types value 12 again"]"#,
        ),
        state(
            "end-of-pack-said",
            firefox,
            (fresh, &typed(fresh, 13, &whole)),
            &[],
            "Press again to start over",
        ),
        state(
            "refused-frame",
            firefox,
            (
                fresh,
                &crate::refused(&first, "other-origin-frame", "https://pay.example"),
            ),
            &[],
            "pay.example",
        ),
        state(
            "refused-no-access",
            chrome,
            (fresh, &crate::refused(fresh, "no-access", "")),
            &[],
            "nothing was typed",
        ),
        state(
            "pressed-while-busy",
            firefox,
            (fresh, &crate::pressed_while_busy(&first, "next-value")),
            &[],
            "still",
        ),
        state(
            "pack-gone",
            firefox,
            (&gone, fresh),
            &[],
            "is not offered any more",
        ),
        finding(
            "find-opened",
            firefox,
            (fresh, &first),
            &[],
            "Search values and packs",
        ),
        finding(
            "find-pack-open",
            firefox,
            (fresh, &first),
            &["ArrowRight", "ArrowDown", "ArrowDown"],
            "\"kind\":\"restart\"",
        ),
        finding(
            "find-query",
            chrome,
            (fresh, &first),
            &["b", "o", "m"],
            "in its",
        ),
        finding(
            "find-nothing",
            chrome,
            (fresh, &first),
            &["q", "q", "q"],
            "Nothing matches",
        ),
        // The values chosen last in the window, opened above the packs: one of
        // the pack in use and two of others, the most recent first.
        finding(
            "find-recent",
            firefox,
            (&recent, &first),
            &["ArrowUp", "ArrowUp", "ArrowRight"],
            "\"fold\":true",
        ),
    ]);
    all.extend(generators(fresh, &first));
    all.extend(page_answers(&whole.about));
    all.extend(silent_page());
    all.extend(own_packs());
    all.extend(form_checks());
    all.extend(tool_texts());
    // The About window, opened from its link at the panel's foot.
    all.push(State {
        about: true,
        ..state(
            "about",
            Browser::Chrome,
            ("", ""),
            &[],
            "The licence's full text is in the LICENSE file",
        )
    });
    all
}
