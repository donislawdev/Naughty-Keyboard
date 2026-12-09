//! Every state the gallery draws (`super`), each made by the presses and
//! the clicks the extension runs, and the words each is there for.

use nkb_adapters::i18n::browser::{Check, Invalid, PageSaid};
use nkb_core::boundary::{Limit, Unit};
use nkb_core::hotkeys::HotkeyAction;
use nkb_core::identity::ValueKey;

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

fn state(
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
        limit: None,
        folder: None,
    }
}

/// The copy of a folder `team-packs` holding `files`, each by its name and
/// its text, as the panel's import makes it.
fn copy_of(files: &[(&str, &str)]) -> String {
    let paths: Vec<String> = files
        .iter()
        .map(|(name, _)| format!("team-packs/{name}"))
        .collect();
    let sizes: Vec<f64> = files.iter().map(|(_, text)| text.len() as f64).collect();
    let read = crate::imported::plan(&paths, &sizes).expect("a plan").read;
    let bytes: Vec<u8> = read.iter().flat_map(|at| files[*at].1.bytes()).collect();
    let lengths: Vec<u32> = read
        .iter()
        .map(|at| u32::try_from(files[*at].1.len()).expect("a short text"))
        .collect();
    crate::imported::copy(&paths, &sizes, &bytes, &lengths, crate::day(TODAY))
        .expect("imported")
        .write()
}

/// A folder of the tester's packs: one of their own, one that takes the
/// place of the built-in `whitespace` and does not load, and a file named
/// in a way no pack is.
fn team_packs() -> String {
    let (_, whitespace) = nkb_adapters::BUILT_IN_PACKS[0];
    let names = whitespace
        .replacen("\"whitespace\"", "\"checkout-names\"", 1)
        .replacen("\"Whitespace\"", "\"Checkout names\"", 1);
    copy_of(&[
        ("checkout-names.toml", &names),
        (
            "whitespace.toml",
            "format = 1\n\n[pack]\nid = \"whitespace\"\n",
        ),
        ("Release notes.toml", ""),
    ])
}

/// A state with the pack folder window open over "Find a value", over the
/// copy `packs`, saying `news` - the module's JSON of what came of the last
/// click, or `null`.
fn folder(name: &'static str, packs: &str, news: &str, shows: &'static str) -> State {
    State {
        packs: packs.to_owned(),
        find: Some(String::new()),
        folder: Some(news.to_owned()),
        ..state(name, Browser::Chrome, ("", ""), &[], shows)
    }
}

/// The states of the tester's own packs: the window that imports them, and
/// the panel and "Find a value" with them imported.
fn own_packs() -> [State; 5] {
    let packs = team_packs();
    let mine = Settings {
        pack: Some("checkout-names".to_owned()),
        way: Way::Replace,
        ..Settings::default()
    }
    .write();
    [
        folder("folder-none", "", "null", "No folder is imported"),
        folder(
            "folder-imported",
            &packs,
            &crate::folder_news("imported", "team-packs", ""),
            "whitespace, does not load",
        ),
        folder(
            "folder-refused",
            "",
            &crate::import_plan(
                (0..=nkb_adapters::pack_folder::FOLDER_FILES_LIMIT)
                    .map(|at| format!("downloads/pack-{at}.toml"))
                    .collect(),
                vec![1.0; nkb_adapters::pack_folder::FOLDER_FILES_LIMIT + 1],
            ),
            "Is it the right folder?",
        ),
        State {
            packs: packs.clone(),
            ..state(
                "own-pack-in-use",
                Browser::Firefox,
                (&mine, ""),
                &[],
                "Checkout names",
            )
        },
        State {
            packs,
            ..state(
                "own-pack-broken",
                Browser::Firefox,
                ("", ""),
                &[],
                "does not load, so another pack is in use",
            )
        },
    ]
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

/// A state with the length limit window open over the panel, as the row of
/// the limit opens it on `field` - the limit of the field the window was
/// opened in, if any - after `keys` pressed in it. A key named after a number
/// is the click its line makes when it gets the keyboard.
fn limiting(
    name: &'static str,
    browser: Browser,
    field: Option<Limit>,
    keys: &[&str],
    shows: &'static str,
) -> State {
    let window = keys.iter().fold(
        crate::limit::Window::read(&crate::limit::opened(field)),
        |window, &key| match key {
            "most" | "least" => window.click(key, 0).window,
            key => window.key(key, &[]).window,
        },
    );
    State {
        limit: Some(window.write()),
        ..state(name, browser, ("", ""), &[], shows)
    }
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
    // What a field with `maxlength="50"` declares.
    let declared = Limit::new(Unit::Utf16, None, Some(50)).expect("a limit");
    let (chrome, firefox) = (Browser::Chrome, Browser::Firefox);
    let mut all = vec![
        state(
            "first-run-chrome",
            chrome,
            (fresh, fresh),
            &[],
            "Set a shortcut for",
        ),
        state(
            "first-run-firefox",
            firefox,
            (fresh, fresh),
            &[],
            "Nothing sent yet",
        ),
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
            r#""value":null,"lines":["Alt+Shift+P goes back and types value 11","Alt+Shift+R types value 12 again"]"#,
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
            &["ArrowUp", "ArrowRight"],
            "\"fold\":true",
        ),
        // Opened in a field that declares `maxlength`: the row of the limit
        // offers that limit, and opens its window on it.
        State {
            find: Some(crate::find::write(&crate::find::Finding {
                field: Some(declared),
                ..crate::find::Finding::default()
            })),
            ..state(
                "find-field-limit",
                chrome,
                (fresh, &first),
                &[],
                "The limit the field in the page declares",
            )
        },
        limiting(
            "limit-from-field",
            chrome,
            Some(declared),
            &["ArrowDown", "ArrowDown"],
            "UTF-16 units",
        ),
        limiting("limit-empty", firefox, None, &[], "\"usable\":false"),
        // The least above the most: no limit, and the number at fault says so.
        limiting(
            "limit-at-fault",
            firefox,
            None,
            &["5", "least", "9"],
            "\"fault\":true",
        ),
    ];
    all.extend(page_answers(&whole.about));
    all.extend(own_packs());
    all
}
